//! Un código QR para la terminal: bytes, nivel L, versiones 1 a 9.
const DATOS: [usize; 9] = [19, 34, 55, 80, 108, 136, 156, 194, 232];
/// (correctores por bloque, bloques)
const BLOQUES: [(usize, usize); 9] = [(7, 1), (10, 1), (15, 1), (20, 1), (26, 1), (18, 2), (20, 2), (24, 2), (30, 2)];
const GUIAS: [&[usize]; 9] = [&[], &[6, 18], &[6, 22], &[6, 26], &[6, 30], &[6, 34], &[6, 22, 38], &[6, 24, 42], &[6, 26, 46]];

fn mult(a: u8, b: u8) -> u8 { let (mut r, mut a, mut b) = (0u8, a, b); while b > 0 { if b & 1 == 1 { r ^= a } a = (a << 1) ^ if a & 128 != 0 { 0x1d } else { 0 }; b >>= 1; } r }
fn corrige(d: &[u8], n: usize) -> Vec<u8> {
    let mut g = vec![0u8; n]; g[n - 1] = 1;
    let mut raiz = 1u8;
    for _ in 0..n { for j in 0..n { g[j] = mult(g[j], raiz) ^ if j + 1 < n { g[j + 1] } else { 0 }; } raiz = mult(raiz, 2); }
    let mut r = vec![0u8; n];
    for b in d { let f = b ^ r.remove(0); r.push(0); for (x, y) in r.iter_mut().zip(&g) { *x ^= mult(*y, f); } }
    r
}
/// Filas de cuadros: true es negro. None si no cabe.
pub fn hace(t: &str) -> Option<Vec<Vec<bool>>> {
    let b = t.as_bytes();
    let v = DATOS.iter().position(|d| b.len() + 2 <= *d)?;
    let mut bits: Vec<bool> = vec![];
    let mut mete = |n: usize, k: u32| for i in (0..k).rev() { bits.push(n >> i & 1 == 1) };
    mete(4, 4); mete(b.len(), 8); for x in b { mete(*x as usize, 8); }
    let cap = DATOS[v] * 8;
    for _ in 0..4.min(cap - bits.len()) { bits.push(false); }
    while bits.len() % 8 != 0 { bits.push(false); }
    let mut d: Vec<u8> = bits.chunks(8).map(|c| c.iter().fold(0, |a, b| a << 1 | *b as u8)).collect();
    for i in 0.. { if d.len() >= DATOS[v] { break; } d.push(if i % 2 == 0 { 0xEC } else { 0x11 }); }
    let (ec, nb) = BLOQUES[v];
    let largo = DATOS[v] / nb;
    let bl: Vec<&[u8]> = d.chunks(largo).collect();
    let es: Vec<Vec<u8>> = bl.iter().map(|b| corrige(b, ec)).collect();
    let mut todo = vec![];
    for i in 0..largo { for b in &bl { todo.push(b[i]); } }
    for i in 0..ec { for e in &es { todo.push(e[i]); } }
    // el tablero: None es libre
    let n = 21 + v * 4;
    let mut m: Vec<Vec<Option<bool>>> = vec![vec![None; n]; n];
    for (cy, cx) in [(3i32, 3i32), (3, n as i32 - 4), (n as i32 - 4, 3)] { for y in -4..=4 { for x in -4..=4 { let (a, b) = (cy + y, cx + x); if a >= 0 && b >= 0 && a < n as i32 && b < n as i32 { let k = y.abs().max(x.abs()); m[a as usize][b as usize] = Some(k != 2 && k != 4); } } } }
    for i in 8..n - 8 { m[6][i] = Some(i % 2 == 0); m[i][6] = Some(i % 2 == 0); }
    for &y in GUIAS[v] { for &x in GUIAS[v] { if (y == 6 && (x == 6 || x == n - 7)) || (y == n - 7 && x == 6) { continue; } for a in 0..5 { for b in 0..5 { m[y + a - 2][x + b - 2] = Some(a % 4 == 0 || b % 4 == 0 || (a == 2 && b == 2)); } } } }
    let formato = |m: &mut Vec<Vec<Option<bool>>>, masc: usize| {
        let d = 1 << 3 | masc;
        let mut r = d; for _ in 0..10 { r = (r << 1) ^ ((r >> 9) * 0x537); }
        let f = (d << 10 | r) ^ 0x5412;
        let bit = |i: usize| Some(f >> i & 1 == 1);
        for i in 0..6 { m[i][8] = bit(i); } m[7][8] = bit(6); m[8][8] = bit(7); m[8][7] = bit(8); for i in 9..15 { m[8][14 - i] = bit(i); }
        for i in 0..8 { m[8][n - 1 - i] = bit(i); } for i in 8..15 { m[n - 15 + i][8] = bit(i); }
        m[n - 8][8] = Some(true);
    };
    formato(&mut m, 0);
    if v >= 6 { let ver = v + 1; let mut r = ver; for _ in 0..12 { r = (r << 1) ^ ((r >> 11) * 0x1F25); } let f = ver << 12 | r; for i in 0..18 { let (a, b) = (n - 11 + i % 3, i / 3); let x = Some(f >> i & 1 == 1); m[a][b] = x; m[b][a] = x; } }
    let fijo: Vec<Vec<bool>> = m.iter().map(|f| f.iter().map(|x| x.is_some()).collect()).collect();
    let (mut i, mut x, mut sube) = (0, n as i32 - 1, true);
    while x > 0 { if x == 6 { x -= 1; } for k in 0..n { let y = if sube { n - 1 - k } else { k }; for c in 0..2 { let q = (x - c) as usize; if m[y][q].is_none() { m[y][q] = Some(i < todo.len() * 8 && todo[i / 8] >> (7 - i % 8) & 1 == 1); i += 1; } } } sube = !sube; x -= 2; }
    let mut mejor: Option<(usize, Vec<Vec<bool>>)> = None;
    for masc in 0..8 {
        let mut p = m.clone();
        for y in 0..n { for x in 0..n { if !fijo[y][x] { let q = match masc { 0 => (y + x) % 2, 1 => y % 2, 2 => x % 3, 3 => (y + x) % 3, 4 => (y / 2 + x / 3) % 2, 5 => y * x % 2 + y * x % 3, 6 => (y * x % 2 + y * x % 3) % 2, _ => ((y + x) % 2 + y * x % 3) % 2 } == 0; p[y][x] = Some(p[y][x].unwrap() ^ q); } } }
        formato(&mut p, masc);
        let p: Vec<Vec<bool>> = p.into_iter().map(|f| f.into_iter().map(|x| x.unwrap()).collect()).collect();
        // castigo: rachas, cuadros de 2x2 y desequilibrio
        let mut c = 0;
        for a in 0..n { for eje in 0..2 { let g = |b: usize| if eje == 0 { p[a][b] } else { p[b][a] }; let mut k = 1; for b in 1..=n { if b < n && g(b) == g(b - 1) { k += 1 } else { if k >= 5 { c += k - 2 } k = 1 } } } }
        for y in 1..n { for x in 1..n { if p[y][x] == p[y - 1][x] && p[y][x] == p[y][x - 1] && p[y][x] == p[y - 1][x - 1] { c += 3 } } }
        let negros = p.iter().flatten().filter(|x| **x).count() * 20 / (n * n);
        c += negros.abs_diff(10) * 10;
        if mejor.as_ref().map_or(true, |m| c < m.0) { mejor = Some((c, p)); }
    }
    mejor.map(|m| m.1)
}
/// Dos filas por renglón. Colores fijos, para que se lea en terminales claras y oscuras.
pub fn terminal(t: &str) -> Option<String> {
    let q = hace(t)?;
    let n = q.len() as i32;
    let negro = |y: i32, x: i32| y >= 0 && x >= 0 && y < n && x < n && q[y as usize][x as usize];
    let mut r = String::new();
    let mut y = -2;
    while y < n + 2 { r += "  \x1b[30;107m"; for x in -2..n + 2 { r += match (negro(y, x), negro(y + 1, x)) { (true, true) => "█", (true, false) => "▀", (false, true) => "▄", _ => " " }; } r += "\x1b[0m\n"; y += 2; }
    Some(r)
}
