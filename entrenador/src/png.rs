//! Leer un .png y quedarse con el trazo: recortado, centrado y chiquito. Igual que `trazo` en la página.
struct Bits<'a> { b: &'a [u8], i: usize, n: u32, v: u32 }
impl Bits<'_> {
    fn toma(&mut self, k: u32) -> Option<u32> { while self.n < k { self.v |= (*self.b.get(self.i)? as u32) << self.n; self.i += 1; self.n += 8; } let r = self.v & ((1u32 << k) - 1); self.v >>= k; self.n -= k; Some(r) }
    fn letra(&mut self, h: &([u16; 16], Vec<u16>)) -> Option<u16> {
        let (mut c, mut p, mut i) = (0i32, 0i32, 0i32);
        for l in 1..16 { c |= self.toma(1)? as i32; let k = h.0[l] as i32; if c - k < p { return h.1.get((i + c - p) as usize).copied(); } i += k; p = (p + k) << 1; c <<= 1; }
        None
    }
}
fn arbol(l: &[u8]) -> ([u16; 16], Vec<u16>) {
    let mut c = [0u16; 16]; for x in l { c[*x as usize] += 1 } c[0] = 0;
    let mut v = vec![]; for n in 1..16 { for (i, x) in l.iter().enumerate() { if *x == n { v.push(i as u16) } } }
    (c, v)
}
/// Descomprime zlib (2 bytes de cabecera, que no revisa).
pub fn infla(z: &[u8], tope: usize) -> Option<Vec<u8>> {
    const LB: [u16; 29] = [3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258];
    const LE: [u8; 29] = [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0];
    const DB: [u16; 30] = [1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577];
    let mut b = Bits { b: z.get(2..)?, i: 0, n: 0, v: 0 };
    let mut r: Vec<u8> = vec![];
    loop {
        let fin = b.toma(1)?;
        let (l, d) = match b.toma(2)? {
            0 => { b.v = 0; b.n = 0; let k = *b.b.get(b.i)? as usize | (*b.b.get(b.i + 1)? as usize) << 8; r.extend(b.b.get(b.i + 4..b.i + 4 + k)?); b.i += 4 + k; if fin == 1 { return Some(r); } continue; }
            1 => { let mut l = [8u8; 288]; l[144..256].fill(9); l[256..280].fill(7); (arbol(&l), arbol(&[5; 30])) }
            2 => {
                let (nl, nd, nc) = (b.toma(5)? as usize + 257, b.toma(5)? as usize + 1, b.toma(4)? as usize + 4);
                let mut c = [0u8; 19]; for i in [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15].into_iter().take(nc) { c[i] = b.toma(3)? as u8 }
                let h = arbol(&c); let mut l: Vec<u8> = vec![];
                while l.len() < nl + nd { match b.letra(&h)? { s @ 0..=15 => l.push(s as u8), 16 => { let x = *l.last()?; for _ in 0..3 + b.toma(2)? { l.push(x) } } 17 => for _ in 0..3 + b.toma(3)? { l.push(0) }, _ => for _ in 0..11 + b.toma(7)? { l.push(0) } } }
                (arbol(&l[..nl]), arbol(l.get(nl..nl + nd)?))
            }
            _ => return None,
        };
        loop {
            if r.len() > tope { return None; }
            match b.letra(&l)? { s @ 0..=255 => r.push(s as u8), 256 => break, s => {
                let s = s as usize - 257; let k = *LB.get(s)? as usize + b.toma(LE[s] as u32)? as usize;
                let q = b.letra(&d)? as usize; let e = if q < 4 { 0 } else { (q as u32 - 2) / 2 }; let p = *DB.get(q)? as usize + b.toma(e)? as usize;
                let i = r.len().checked_sub(p)?; for j in 0..k { r.push(r[i + j]) }
            } }
        }
        if fin == 1 { return Some(r); }
    }
}
/// Ancho, alto y cuánta tinta hay en cada punto, de 0 a 1.
pub fn lee(b: &[u8]) -> Result<(usize, usize, Vec<f32>), String> {
    if !b.starts_with(b"\x89PNG\r\n\x1a\n") { return Err("no es un .png de verdad.".into()); }
    let malo = || "este .png está dañado.".to_string();
    let u = |i: usize| b.get(i..i + 4).map(|x| u32::from_be_bytes(x.try_into().unwrap()) as usize).ok_or_else(malo);
    let (w, h) = (u(16)?, u(20)?);
    let (prof, tipo, trenza) = (*b.get(24).ok_or_else(malo)?, b[25], *b.get(28).ok_or_else(malo)?);
    if w == 0 || h == 0 || w * h > 4096 * 4096 { return Err("mide demasiado: el límite es 4096 por 4096.".into()); }
    let canales = match tipo { 0 | 3 => 1, 2 => 3, 4 => 2, 6 => 4, _ => return Err(malo()) };
    if trenza != 0 || prof == 16 || (prof < 8 && tipo != 0 && tipo != 3) { return Err("este tipo de .png no se puede leer. Guárdalo de nuevo como PNG normal, de 8 bits.".into()); }
    let (mut z, mut pal, mut tr, mut i) = (vec![], vec![], vec![], 8);
    while i + 12 <= b.len() { let k = u(i)?; let d = b.get(i + 8..i + 8 + k).ok_or_else(malo)?; match &b[i + 4..i + 8] { b"IDAT" => z.extend(d), b"PLTE" => pal = d.to_vec(), b"tRNS" => tr = d.to_vec(), b"IEND" => break, _ => {} } i += 12 + k; }
    let (fila, bpp) = ((w * canales * prof as usize).div_ceil(8), (canales * prof as usize / 8).max(1));
    let d = infla(&z, (fila + 1) * h + 300).filter(|d| d.len() >= (fila + 1) * h).ok_or_else(malo)?;
    let mut o = vec![0u8; fila * h];
    for y in 0..h { let f = d[y * (fila + 1)]; for x in 0..fila {
        let a = if x >= bpp { o[y * fila + x - bpp] as i32 } else { 0 }; let s = if y > 0 { o[(y - 1) * fila + x] as i32 } else { 0 }; let c = if x >= bpp && y > 0 { o[(y - 1) * fila + x - bpp] as i32 } else { 0 };
        let p = match f { 0 => 0, 1 => a, 2 => s, 3 => (a + s) / 2, 4 => { let q = a + s - c; let (pa, pb, pc) = ((q - a).abs(), (q - s).abs(), (q - c).abs()); if pa <= pb && pa <= pc { a } else if pb <= pc { s } else { c } } _ => return Err(malo()) };
        o[y * fila + x] = d[y * (fila + 1) + 1 + x].wrapping_add(p as u8);
    } }
    let gris = |r: u8, g: u8, b: u8, a: u8| { let l = (r as f32 * 0.299 + g as f32 * 0.587 + b as f32 * 0.114) / 255.0; let a = a as f32 / 255.0; (l, a) };
    let mut v = Vec::with_capacity(w * h);
    for y in 0..h { for x in 0..w {
        let q = &o[y * fila..(y + 1) * fila]; let k = x * canales;
        let n = if prof < 8 { let b = x * prof as usize; (q[b / 8] >> (8 - prof as usize - b % 8)) & ((1 << prof) - 1) } else { q[k] };
        v.push(match tipo { 0 => { let g = if prof < 8 { (n as u32 * 255 / ((1u32 << prof) - 1)) as u8 } else { n }; gris(g, g, g, 255) } 3 => { let i = n as usize; let p = pal.get(i * 3..i * 3 + 3).ok_or_else(malo)?; gris(p[0], p[1], p[2], tr.get(i).copied().unwrap_or(255)) } 4 => gris(n, n, n, q[k + 1]), 2 => gris(q[k], q[k + 1], q[k + 2], 255), _ => gris(q[k], q[k + 1], q[k + 2], q[k + 3]) });
    } }
    // con fondo transparente la tinta es lo que no se transparenta; si no, lo que no se parece a la esquina
    let fondo = v[0];
    Ok((w, h, v.into_iter().map(|(l, a)| if fondo.1 < 0.5 { a } else { ((l * a + 1.0 - a) - (fondo.0 * fondo.1 + 1.0 - fondo.1)).abs() }).collect()))
}
/// El mismo dibujo, como lo haría otra mano: más ancho, inclinado, con otro plumón. `r` son 5 números de 0 a 1.
pub fn otra_mano(v: &[f32], n: usize, r: [f32; 5]) -> Vec<f32> {
    let g = n * 6; let c = g as f32 / 2.0;
    let (a, b, inc, gr) = (0.8 + 0.35 * r[0], 0.8 + 0.35 * r[1], r[2] * 0.5 - 0.25, 0.5 + r[3]);
    let en = |x: i32, y: i32| if x < 0 || y < 0 || x >= n as i32 || y >= n as i32 { 0.0 } else { v[y as usize * n + x as usize] };
    let mut t = vec![0.0; g * g];
    for y in 0..g { for x in 0..g {
        let (dx, dy) = ((x as f32 + 0.5 - c) / a, (y as f32 + 0.5 - c) / b);
        let (p, q) = ((c + dx + inc * dy) / 6.0 - 0.5, (c + dy) / 6.0 - 0.5);
        let (i, j) = (p.floor(), q.floor()); let (f, h) = (p - i, q - j); let (i, j) = (i as i32, j as i32);
        let m = (en(i, j) * (1.0 - f) + en(i + 1, j) * f) * (1.0 - h) + (en(i, j + 1) * (1.0 - f) + en(i + 1, j + 1) * f) * h;
        if m > 0.0 { t[y * g + x] = m.powf(gr); }
    } }
    trazo(g, g, &t, n).unwrap_or_else(|| v.to_vec())
}
/// Recorta lo dibujado, lo centra y lo junta en n por n cuadros, de 0 a 1.
pub fn trazo(w: usize, h: usize, t: &[f32], n: usize) -> Option<Vec<f32>> {
    let (mut a, mut b, mut c, mut d) = (w, h, 0, 0);
    for y in 0..h { for x in 0..w { if t[y * w + x] > 0.16 { a = a.min(x); b = b.min(y); c = c.max(x + 1); d = d.max(y + 1); } } }
    if c == 0 { return None; }
    let l = (c - a).max(d - b) as f32 / n as f32;
    let (ox, oy) = ((a + c) as f32 / 2.0 - l * n as f32 / 2.0, (b + d) as f32 / 2.0 - l * n as f32 / 2.0);
    let mut r = vec![0.0; n * n];
    for (i, r) in r.iter_mut().enumerate() {
        // 6 por 6 muestras en cada cuadro
        for k in 0..36 { let x = (ox + l * ((i % n) as f32 + (k % 6) as f32 / 6.0 + 1.0 / 12.0)).floor(); let y = (oy + l * ((i / n) as f32 + (k / 6) as f32 / 6.0 + 1.0 / 12.0)).floor(); if x >= 0.0 && y >= 0.0 && (x as usize) < w && (y as usize) < h { *r += t[y as usize * w + x as usize].min(1.0); } }
        *r = (*r / 36.0 * 100.0 + 0.5).floor() / 100.0;
    }
    Some(r)
}
