//! Fichas, JSON y errores con mensaje.
use super::*;

/// Una ficha es una lista cuyo primer valor es su esquema: [nombre, dato, dato…]
#[no_mangle] pub unsafe extern "C" fn ficha(l: Val) -> Val { FIC | dir(l) as i64 }
unsafe fn lugar(v: Val, n: Val) -> Option<u32> {
    if tag(v) != FIC { return None; }
    let e = elem(v, 0);
    (1..r32(dir(e))).find(|i| bytes(elem(e, *i)) == bytes(n))
}
#[no_mangle] pub unsafe extern "C" fn campo(v: Val, n: Val) -> Val {
    if let Some(i) = lugar(v, n) { return elem(v, i); }
    let n = bytes(n);
    let es = |s: &[&str]| s.iter().any(|x| x.as_bytes() == n);
    let l = tag(v) == LIS;
    let largo = if l { r32(dir(v)) } else { 0 };
    if tag(v) == FIC || (l && largo == 0 && es(&["primero", "first", "último", "ultimo", "last", "mayor", "max", "menor", "min"])) { falla(7); return NADA; }
    if es(&["largo", "length"]) { return num(if l { largo as f64 } else { letras(v) as f64 }); }
    if es(&["primero", "first"]) { return if l { elem(v, 0) } else { tajo(v, 0, 1) }; }
    if es(&["último", "ultimo", "last"]) { return if l { elem(v, largo - 1) } else { let n = letras(v); tajo(v, n.max(1) - 1, n) }; }
    if es(&["revés", "reves", "reverse"]) {
        if l { let mut r = lista(largo); for i in 0..largo { r = mete(r, elem(v, largo - 1 - i)); } return r; }
        let mut r = de(b""); for i in 0..letras(v) { r = une(tajo(v, i, i + 1), r); } return r;
    }
    if l {
        if es(&["orden", "order"]) {
            let mut r = lista(largo);
            for i in 0..largo {
                let x = elem(v, i);
                r = mete(r, x);
                let mut j = i;
                while j > 0 && FALLO == 0 && cierto(compara(x, elem(r, j - 1), 3)) == 1 { pon(r, j, elem(r, j - 1)); j -= 1; }
                pon(r, j, x);
            }
            return r;
        }
        if es(&["suma", "sum"]) { let mut r = num(0.0); for i in 0..largo { r = cuenta(r, elem(v, i), 0); if tag(r) == TXT { falla(1); return NADA; } } return r; }
        if es(&["mayor", "max", "menor", "min"]) { let op = if es(&["mayor", "max"]) { 2 } else { 3 }; let mut r = elem(v, 0); for i in 1..largo { if cierto(compara(elem(v, i), r, op)) == 1 { r = elem(v, i) } } return r; }
    }
    if tag(v) == TXT || tag(v) == 0 {
        let s = a_texto(v);
        let (may, min) = (es(&["mayúsculas", "mayusculas", "uppercase"]), es(&["minúsculas", "minusculas", "lowercase"]));
        if may || min {
            let q = dir(de(bytes(s)));
            let mut antes = 0u8;
            for i in 0..r32(q) {
                let p = (q + 8 + i) as *mut u8;
                let c = *p;
                // las letras con acento son dos bytes: C3 y otro
                if antes == 0xC3 { if may && (0xA0..=0xBE).contains(&c) && c != 0xB7 { *p = c - 32 } if min && (0x80..=0x9E).contains(&c) && c != 0x97 { *p = c + 32 } }
                else if may && c.is_ascii_lowercase() { *p = c - 32 } else if min && c.is_ascii_uppercase() { *p = c + 32 }
                antes = c;
            }
            return TXT | q as i64;
        }
        if es(&["limpio", "trimmed"]) { let mut b = bytes(s); while let [b' ' | b'\n' | b'\t' | b'\r', r @ ..] | [r @ .., b' ' | b'\n' | b'\t' | b'\r'] = b { b = r; } return de(b); }
        if es(&["redondeo", "rounded", "entero", "floor", "absoluto", "absolute", "raíz", "raiz", "root", "seno", "sine", "coseno", "cosine", "exponencial", "exponential"]) {
            let Some(x) = numero(v) else { falla(1); return NADA };
            return num(if es(&["seno", "sine"]) { seno(x) } else if es(&["coseno", "cosine"]) { seno(x + 1.5707963267948966) } else if es(&["exponencial", "exponential"]) { exponencial(x) } else if es(&["redondeo", "rounded"]) { piso(x + 0.5) } else if es(&["entero", "floor"]) { piso(x) } else if es(&["absoluto", "absolute"]) { x.abs() } else { raiz(x) });
        }
    }
    falla(7); NADA
}
#[no_mangle] pub unsafe extern "C" fn pcampo(v: Val, n: Val, x: Val) {
    if FALLO != 0 { return; }
    match lugar(v, n) { Some(i) => { SUCIO = -1; pon(v, i, x) } None => falla(7) }
}
#[no_mangle] pub unsafe extern "C" fn quita(l: Val, v: Val) -> Val {
    if tag(l) != LIS { falla(3); return l; }
    let mut r = lista(r32(dir(l)));
    for i in 0..r32(dir(l)) { let x = elem(l, i); if cierto(compara(x, v, 0)) == 0 { r = mete(r, x); } }
    r
}

static mut MENSAJE: Val = NADA;
#[no_mangle] pub unsafe extern "C" fn lanza(v: Val) { if FALLO == 0 { MENSAJE = a_texto(v); FALLO = 6; } }
#[no_mangle] pub unsafe extern "C" fn motivo() -> Val { MENSAJE }

// ── JSON ── se escribe directo al final de la memoria
unsafe fn b(c: u8) { let p = TOPE; let hay = memory_size(0) as u32 * 65536; if p + 1 >= hay { aloja(65536); TOPE = p; } *(p as *mut u8) = c; TOPE = p + 1; }
unsafe fn bs(s: &[u8]) { for c in s { b(*c) } }
unsafe fn cadena(s: &[u8]) {
    b(b'"');
    for c in s {
        match *c {
            b'"' | b'\\' => { b(b'\\'); b(*c) }
            c if c < 32 => { bs(b"\\u00"); b(b'0' + (c >> 4)); b(if c & 15 < 10 { b'0' + (c & 15) } else { b'a' + (c & 15) - 10 }) }
            c => b(c),
        }
    }
    b(b'"')
}
unsafe fn json(v: Val, d: u32) {
    match tag(v) {
        TXT => cadena(bytes(v)),
        BOO => bs(if v & 1 == 1 { b"true" } else { b"false" }),
        LIS if d < 60 => { b(b'['); for i in 0..r32(dir(v)) { if i > 0 { b(b',') } json(elem(v, i), d + 1) } b(b']') }
        FIC if d < 60 => {
            let e = elem(v, 0);
            // lo que vino de afuera no trae nombre, y así se va
            let con = !bytes(elem(e, 0)).is_empty();
            b(b'{'); if con { bs(b"\"_\":"); cadena(bytes(elem(e, 0))); }
            for i in 1..r32(dir(v)) { if con || i > 1 { b(b','); } cadena(bytes(elem(e, i))); b(b':'); json(elem(v, i), d + 1) }
            b(b'}')
        }
        0 => { let mut x = Bufer { b: [0; 40], n: 0 }; escribe(f64::from_bits(v as u64), &mut x); bs(x.b.get(..x.n).unwrap_or(b"0")) }
        _ => bs(b"null"),
    }
}
#[no_mangle] pub unsafe extern "C" fn a_json(v: Val) -> Val {
    let p = aloja(8);
    json(v, 0);
    w32(p, TOPE - p - 8); w32(p + 4, 0);
    TOPE = (TOPE + 7) & !7;
    TXT | p as i64
}

struct Lee { p: u32, fin: u32 }
impl Lee {
    unsafe fn ve(&self) -> u8 { if self.p < self.fin { *(self.p as *const u8) } else { 0 } }
    unsafe fn come(&mut self) -> u8 { let c = self.ve(); self.p += 1; c }
    unsafe fn aire(&mut self) { while matches!(self.ve(), b' ' | b'\n' | b'\t' | b'\r') { self.p += 1; } }
    unsafe fn es(&mut self, c: u8) -> bool { self.aire(); if self.ve() == c { self.p += 1; true } else { false } }
    unsafe fn hex(&mut self) -> u32 { let mut n = 0; for _ in 0..4 { let c = self.come(); n = n * 16 + match c { b'0'..=b'9' => c - b'0', b'a'..=b'f' => c - 87, b'A'..=b'F' => c - 55, _ => 0 } as u32; } n }
    unsafe fn texto(&mut self) -> Val {
        // el resultado nunca es más largo que lo que se lee
        let mut n = 0;
        let q = super::texto(self.fin.saturating_sub(self.p));
        let mut pon = |c: u8| { *((q + 8 + n) as *mut u8) = c; n += 1; };
        while self.p < self.fin {
            match self.come() {
                b'"' => break,
                b'\\' => match self.come() {
                    b'n' => pon(b'\n'), b't' => pon(b'\t'), b'r' => pon(b'\r'), b'b' => pon(8), b'f' => pon(12),
                    b'u' => {
                        let mut c = self.hex();
                        if c & 0xFC00 == 0xD800 && self.ve() == b'\\' { self.p += 2; c = 0x10000 + ((c & 0x3FF) << 10) + (self.hex() & 0x3FF); }
                        if c & 0xF800 == 0xD800 { c = 0xFFFD; }
                        if c < 0x80 { pon(c as u8) } else if c < 0x800 { pon(0xC0 | (c >> 6) as u8); pon(0x80 | (c & 63) as u8) }
                        else if c < 0x10000 { pon(0xE0 | (c >> 12) as u8); pon(0x80 | (c >> 6 & 63) as u8); pon(0x80 | (c & 63) as u8) }
                        else { pon(0xF0 | (c >> 18 & 7) as u8); pon(0x80 | (c >> 12 & 63) as u8); pon(0x80 | (c >> 6 & 63) as u8); pon(0x80 | (c & 63) as u8) }
                    }
                    c => pon(c),
                },
                c => pon(c),
            }
        }
        w32(q, n);
        TOPE = (q + 8 + n + 7) & !7;
        TXT | q as i64
    }
    unsafe fn valor(&mut self, d: u32) -> Val {
        self.aire();
        if d > 60 { self.p = self.fin; return NADA; }
        match self.ve() {
            b'"' => { self.p += 1; self.texto() }
            b't' => { self.p += 4; BOO | 1 }
            b'f' => { self.p += 5; BOO }
            b'[' => {
                self.p += 1;
                let mut l = lista(4);
                if self.es(b']') { return l; }
                loop { let v = self.valor(d + 1); l = mete(l, v); if !self.es(b',') { self.es(b']'); return l; } if self.p >= self.fin { return l; } }
            }
            b'{' => {
                self.p += 1;
                let mut e = mete(lista(6), de(b""));
                let mut l = mete(lista(6), NADA);
                if !self.es(b'}') {
                    while self.es(b'"') {
                        let k = self.texto();
                        self.es(b':');
                        let v = self.valor(d + 1);
                        if bytes(k) == b"_" && tag(v) == TXT { pon(e, 0, v); } else { e = mete(e, k); l = mete(l, v); }
                        if !self.es(b',') { break; }
                    }
                    self.es(b'}');
                }
                pon(l, 0, e);
                ficha(l)
            }
            b'-' | b'0'..=b'9' => {
                let ini = self.p;
                while matches!(self.ve(), b'-' | b'.' | b'0'..=b'9') { self.p += 1; }
                let t = texto(self.p - ini); copia(ini, t + 8, self.p - ini);
                let mut f = numero(TXT | t as i64).unwrap_or(0.0);
                if self.ve() | 32 == b'e' {
                    self.p += 1;
                    let neg = self.ve() == b'-'; if matches!(self.ve(), b'-' | b'+') { self.p += 1; }
                    let mut e = 0; while self.ve().is_ascii_digit() { e = (e * 10 + (self.come() - b'0') as u32).min(400); }
                    for _ in 0..e { if neg { f /= 10.0 } else { f *= 10.0 } }
                }
                num(f)
            }
            _ => { self.p += 4; NADA }
        }
    }
}
/// Lee JSON que pudo venir de cualquiera: si está mal, da lo que alcanzó a entender.
#[no_mangle] pub unsafe extern "C" fn de_json(p: u32) -> Val { let n = r32(p); Lee { p: p + 8, fin: p + 8 + n }.valor(0) }

fn piso(x: f64) -> f64 { if x.abs() > 9e15 { return x; } let t = x as i64 as f64; if t > x { t - 1.0 } else { t } }
fn raiz(x: f64) -> f64 {
    if x < 0.0 { return f64::NAN; }
    if x == 0.0 || x == f64::INFINITY { return x; }
    // un primer intento con la mitad del exponente, y Newton lo afina
    let mut r = f64::from_bits((x.to_bits() >> 1) + (1023u64 << 51));
    for _ in 0..6 { r = 0.5 * (r + x / r); }
    r
}
unsafe fn letras(v: Val) -> u32 { bytes(a_texto(v)).iter().filter(|b| **b & 0xC0 != 0x80).count() as u32 }
/// Las letras de `a` (incluida) a `b` (sin incluir), contando desde 0.
unsafe fn tajo(v: Val, a: u32, b: u32) -> Val {
    let s = bytes(a_texto(v));
    let (mut n, mut ini, mut fin) = (0, s.len(), s.len());
    for (i, c) in s.iter().enumerate() { if *c & 0xC0 != 0x80 { if n == a { ini = i } if n == b { fin = i } n += 1; } }
    de(s.get(ini..fin).unwrap_or(b""))
}
fn halla(s: &[u8], q: &[u8], mut i: usize) -> Option<usize> { while !q.is_empty() && i + q.len() <= s.len() { if s.get(i..i + q.len()) == Some(q) { return Some(i); } i += 1; } None }

/// Las funciones que ya vienen. `l` trae sus datos; el orden es el de GENERALES en tabla.rs.
#[no_mangle] pub unsafe extern "C" fn propia(op: i32, l: Val) -> Val {
    if FALLO != 0 { return NADA; }
    let (a, b, c) = (elem(l, 0), elem(l, 1), elem(l, 2));
    let es_l = tag(a) == LIS;
    let n = |v: Val| match numero(v) { Some(f) => f, None => { falla(1); 0.0 } };
    match op {
        0 | 2 => {
            let (s, q) = (a_texto(a), a_texto(b));
            let mut r = if op == 0 { lista(4) } else { de(b"") };
            if op == 0 && r32(dir(q)) == 0 { for i in 0..letras(s) { r = mete(r, tajo(s, i, i + 1)); } return r; }
            let mut i = 0;
            loop {
                let h = halla(bytes(s), bytes(q), i);
                let t = de(bytes(s).get(i..h.unwrap_or(bytes(s).len())).unwrap_or(b""));
                r = if op == 0 { mete(r, t) } else { une(r, t) };
                match h { Some(h) => { i = h + bytes(q).len(); if op == 2 { r = une(r, c) } } None => return r }
            }
        }
        1 => { let mut r = de(b""); for i in 0..largo(a) as u32 { if i > 0 { r = une(r, b) } r = une(r, elem(a, i)) } r }
        3 => { let (x, y) = (n(a), n(b)); let (x, y) = if x > y { (y, x) } else { (x, y) }; num(x + piso(n(c) * (y - x + 1.0))) }
        4 => { let k = largo(a); if k == 0 { falla(7) } elem(a, (n(b) * k as f64) as u32) }
        5 => { let mut p = 1.0; let mut k = n(b); while k >= 1.0 && p < 1e15 { p *= 10.0; k -= 1.0 } num(piso(n(a) * p + 0.5) / p) }
        7 => {
            if es_l { for i in 0..r32(dir(a)) { if cierto(compara(elem(a, i), b, 0)) == 1 { return num(i as f64 + 1.0); } } return num(0.0); }
            let s = a_texto(a);
            num(match halla(bytes(s), bytes(a_texto(b)), 0) { Some(i) => bytes(s).get(..i).unwrap_or(b"").iter().filter(|b| **b & 0xC0 != 0x80).count() as f64 + 1.0, None => 0.0 })
        }
        8 => {
            let (x, y) = (n(b).max(1.0) as u32 - 1, n(c).max(0.0) as u32);
            if !es_l { return tajo(a, x, y.max(x)); }
            let mut r = lista(4); for i in x..y.min(r32(dir(a))) { r = mete(r, elem(a, i)) } r
        }
        9 => { let x = n(a); let k = if tag(b) == LIS { r32(dir(b)) } else { letras(b) }; if x < 1.0 || x > k as f64 { falla(7); return NADA; } let i = x as u32 - 1; if tag(b) == LIS { elem(b, i) } else { tajo(b, i, i + 1) } }
        10 => BOO | chocan(a, b) as i64,
        15 => {
            let (Some(n), Some(m)) = (numero(a), numero(b)) else { falla(1); return NADA };
            let (n, m) = (n as u32, m as u32);
            if n as u64 * m as u64 > 1_000_000 { falla(8); return NADA; }
            let mut fila = lista(m); for _ in 0..m { fila = mete(fila, num(0.0)) }
            let mut r = lista(n); for _ in 0..n { r = mete(r, fila) } r
        }
        11 => {
            let (plana, sola) = (tag(elem(a, 0)) != LIS, tag(elem(b, 0)) != LIS);
            let (n, k) = (if plana { 1 } else { largo(a) as u32 }, largo(b) as u32);
            let m = if sola { 1 } else { largo(elem(b, 0)) as u32 };
            let mut r = lista(n);
            for f in 0..n {
                let fila = if plana { a } else { elem(a, f) };
                if largo(fila) as u32 != k { falla(8); return NADA; }
                let mut s = lista(m);
                for j in 0..m {
                    let mut t = 0.0;
                    for i in 0..k { let y = if sola { elem(b, i) } else { elem(elem(b, i), j) }; match (numero(elem(fila, i)), numero(y)) { (Some(p), Some(q)) => t += p * q, _ => { falla(1); return NADA } } }
                    if sola { r = mete(r, num(t)) } else { s = mete(s, num(t)) }
                }
                if !sola { r = mete(r, s) }
            }
            if plana { elem(r, 0) } else { r }
        }
        _ => {
            let si = if es_l { (0..r32(dir(a))).any(|i| cierto(compara(elem(a, i), b, 0)) == 1) } else { let q = a_texto(b); bytes(q).is_empty() || halla(bytes(a_texto(a)), bytes(q), 0).is_some() };
            BOO | si as i64
        }
    }
}

fn seno(x: f64) -> f64 {
    const PI: f64 = 3.141592653589793;
    let mut x = x - piso(x / (2.0 * PI)) * 2.0 * PI;
    if x > PI { x -= 2.0 * PI }
    if x > PI / 2.0 { x = PI - x } else if x < -PI / 2.0 { x = -PI - x }
    let (y, mut t, mut s, mut k) = (x * x, x, x, 1.0);
    while k < 23.0 { t *= -y / ((k + 1.0) * (k + 2.0)); s += t; k += 2.0; }
    s
}
fn exponencial(x: f64) -> f64 {
    if x > 709.0 { return f64::INFINITY; } if x < -745.0 { return 0.0; }
    let k = piso(x / 0.6931471805599453 + 0.5);
    let r = x - k * 0.6931471805599453;
    let (mut t, mut s, mut i) = (1.0, 1.0, 1.0);
    while i < 18.0 { t *= r / i; s += t; i += 1.0; }
    let mut n = k; while n > 0.0 { s *= 2.0; n -= 1.0 } while n < 0.0 { s *= 0.5; n += 1.0 }
    s
}
/// Fichas con x, y, y ancho y alto (desde la esquina), o radio (desde el centro).
unsafe fn chocan(a: Val, b: Val) -> bool {
    let q = |f: Val, es: &[u8], en: &[u8]| lugar(f, de(es)).or(lugar(f, de(en))).and_then(|i| numero(elem(f, i)));
    let mide = |f: Val| { let (x, y) = (q(f, b"x", b"x"), q(f, b"y", b"y")); if x.is_none() || y.is_none() { falla(7) } (x.unwrap_or(0.0), y.unwrap_or(0.0), q(f, b"ancho", b"width").unwrap_or(0.0), q(f, b"alto", b"height").unwrap_or(0.0), q(f, b"radio", b"radius").unwrap_or(0.0)) };
    let (p, k) = (mide(a), mide(b));
    if p.4 > 0.0 && k.4 > 0.0 { let (x, y, r) = (p.0 - k.0, p.1 - k.1, p.4 + k.4); return x * x + y * y < r * r; }
    if p.4 == 0.0 && k.4 == 0.0 { return p.0 < k.0 + k.2 && k.0 < p.0 + p.2 && p.1 < k.1 + k.3 && k.1 < p.1 + p.3; }
    let (c, k) = if p.4 > 0.0 { (p, k) } else { (k, p) };
    let (x, y) = (c.0 - c.0.max(k.0).min(k.0 + k.2), c.1 - c.1.max(k.1).min(k.1 + k.3));
    x * x + y * y < c.4 * c.4
}
