//! El motor: lo que un programa de Luxion necesita mientras corre.
//! Un valor es un i64: o es un número (f64), o lleva una etiqueta en los 16 bits de arriba.
#![no_std]
#![allow(static_mut_refs)]
use core::arch::wasm32::{memory_grow, memory_size};

#[panic_handler]
fn panico(_: &core::panic::PanicInfo) -> ! { core::arch::wasm32::unreachable() }

type Val = i64;
const TXT: i64 = 0xFFF9 << 48;
const LIS: i64 = 0xFFFA << 48;
const BOO: i64 = 0xFFFB << 48;
const NADA: i64 = 0xFFFC << 48;
const FIC: i64 = 0xFFFD << 48;
fn tag(v: Val) -> i64 { let t = v & (0xFFFF << 48); if (TXT..=FIC).contains(&t) { t } else { 0 } }
fn dir(v: Val) -> u32 { v as u32 }
fn num(f: f64) -> Val { if f.is_nan() { falla(1); NADA } else { f.to_bits() as i64 } }

extern "C" { static __heap_base: u8; }
static mut TOPE: u32 = 0;
static mut BASE: u32 = 0;
static mut VIVO: u32 = 0;
static mut GLOB: Val = NADA;
static mut ENVS: Val = NADA;
static mut FALLO: i32 = 0;
static mut LINEA: i32 = 0;
static mut SUCIO: i32 = 0;
static mut VUELTAS: u32 = 0;

unsafe fn r32(p: u32) -> u32 { *(p as *const u32) }
unsafe fn w32(p: u32, v: u32) { *(p as *mut u32) = v }
unsafe fn r64(p: u32) -> i64 { *(p as *const i64) }
unsafe fn w64(p: u32, v: i64) { *(p as *mut i64) = v }
unsafe fn copia(de: u32, a: u32, n: u32) { core::ptr::copy(de as *const u8, a as *mut u8, n as usize) }

unsafe fn aloja(n: u32) -> u32 {
    if TOPE == 0 { TOPE = (&__heap_base as *const u8 as u32 + 7) & !7; }
    let p = TOPE;
    TOPE = (TOPE + n + 7) & !7;
    let hay = memory_size(0) as u32 * 65536;
    if TOPE > hay && memory_grow(0, ((TOPE - hay + 65535) / 65536 + 1) as usize) == usize::MAX { core::arch::wasm32::unreachable() }
    p
}
fn falla(c: i32) { unsafe { if FALLO == 0 { FALLO = c; } } }

// Texto: [largo][destino][bytes…]   Lista: [largo][destino][datos]   Datos: [usados][caben][valores…]
unsafe fn texto(n: u32) -> u32 { let p = aloja(8 + n); w32(p, n); w32(p + 4, 0); p }

/// Lugar fijo para los textos del programa. Se llama una vez, al arrancar.
#[no_mangle] pub unsafe extern "C" fn reserva(n: u32, globales: u32) -> u32 {
    let p = aloja(n);
    BASE = TOPE;
    GLOB = lista(globales);
    ENVS = lista(0);
    for _ in 0..globales { GLOB = mete(GLOB, NADA); }
    p
}
#[no_mangle] pub unsafe extern "C" fn pide(n: u32) -> u32 { texto(n) }

#[no_mangle] pub unsafe extern "C" fn lista(caben: u32) -> Val {
    let c = caben.max(4);
    let d = aloja(8 + c * 8);
    w32(d, 0); w32(d + 4, c);
    let p = aloja(12);
    w32(p, 0); w32(p + 4, 0); w32(p + 8, d);
    LIS | p as i64
}
/// Agrega sin tocar la lista vieja: quien la tenga guardada la sigue viendo igual.
#[no_mangle] pub unsafe extern "C" fn mete(l: Val, v: Val) -> Val {
    let (n, mut d) = (r32(dir(l)), r32(dir(l) + 8));
    if r32(d) != n || r32(d + 4) == n {
        let c = n * 2 + 4;
        let nd = aloja(8 + c * 8);
        copia(d + 8, nd + 8, n * 8);
        w32(nd + 4, c);
        d = nd;
    }
    w64(d + 8 + n * 8, v);
    w32(d, n + 1);
    let p = aloja(12);
    w32(p, n + 1); w32(p + 4, 0); w32(p + 8, d);
    LIS | p as i64
}
#[no_mangle] pub unsafe extern "C" fn largo(l: Val) -> i32 { if tag(l) == LIS { r32(dir(l)) as i32 } else { falla(3); 0 } }
#[no_mangle] pub unsafe extern "C" fn elem(l: Val, i: u32) -> Val { if (tag(l) != LIS && tag(l) != FIC) || i >= r32(dir(l)) { return NADA; } r64(r32(dir(l) + 8) + 8 + i * 8) }
unsafe fn pon(l: Val, i: u32, v: Val) { w64(r32(dir(l) + 8) + 8 + i * 8, v) }

#[no_mangle] pub unsafe extern "C" fn gget(i: u32) -> Val { elem(GLOB, i) }
#[no_mangle] pub unsafe extern "C" fn gset(i: u32, v: Val) { if FALLO != 0 { return; } SUCIO |= 1 << (i & 31); pon(GLOB, i, v) }
#[no_mangle] pub unsafe extern "C" fn guarda(l: Val) -> u32 { ENVS = mete(ENVS, l); r32(dir(ENVS)) - 1 }
#[no_mangle] pub unsafe extern "C" fn cget(e: u32, i: u32) -> Val { elem(elem(ENVS, e), i) }
#[no_mangle] pub unsafe extern "C" fn cset(e: u32, i: u32, v: Val) { pon(elem(ENVS, e), i, v) }
#[no_mangle] pub unsafe extern "C" fn sucio(m: i32) -> i32 { SUCIO & m }

// ── textos y números ──
struct Bufer { b: [u8; 40], n: usize }
impl Bufer { fn pon(&mut self, c: u8) { if let Some(x) = self.b.get_mut(self.n) { *x = c; self.n += 1; } } }
fn digitos(b: &mut Bufer, mut u: u64) {
    let mut d = [0u8; 20];
    let mut i = 0;
    loop { if let Some(x) = d.get_mut(i) { *x = b'0' + (u % 10) as u8; } i += 1; u /= 10; if u == 0 { break; } }
    while i > 0 { i -= 1; b.pon(*d.get(i).unwrap_or(&0)); }
}
fn escribe(mut f: f64, b: &mut Bufer) {
    if f < 0.0 { b.pon(b'-'); f = -f; }
    let mut e = 0;
    while f >= 1e15 && e < 400 { f /= 10.0; e += 1; }
    // la suma de 0.1 y 0.2 es 0.3, como espera cualquier persona
    let esc: u64 = if f < 1e4 { 10_000_000_000 } else { 1_000_000 };
    let mut ent = f as u64;
    let mut dec = ((f - ent as f64) * esc as f64 + 0.5) as u64;
    if dec >= esc { ent += 1; dec = 0; }
    if e > 0 { dec = 0; }
    digitos(b, ent);
    if dec > 0 {
        b.pon(b'.');
        let mut p = esc / 10;
        while dec > 0 && p > 0 { b.pon(b'0' + (dec / p) as u8); dec %= p; p /= 10; }
    }
    if e > 0 { b.pon(b'e'); digitos(b, e); }
}
unsafe fn de(s: &[u8]) -> Val { let p = texto(s.len() as u32); copia(s.as_ptr() as u32, p + 8, s.len() as u32); TXT | p as i64 }

#[no_mangle] pub unsafe extern "C" fn a_texto(v: Val) -> Val {
    match tag(v) {
        TXT => v,
        BOO => de(if v & 1 == 1 { b"verdadero" } else { b"falso" }),
        NADA => de(b""),
        LIS | FIC => {
            let (n, coma) = (r32(dir(v)), de(b", "));
            let mut r = de(b"");
            let ini = (tag(v) == FIC) as u32;
            for i in ini..n { if i > ini { r = une(r, coma); } r = une(r, elem(v, i)); }
            r
        }
        _ => { let mut b = Bufer { b: [0; 40], n: 0 }; escribe(f64::from_bits(v as u64), &mut b); de(b.b.get(..b.n).unwrap_or(b"")) }
    }
}
#[no_mangle] pub unsafe extern "C" fn une(a: Val, b: Val) -> Val {
    let (a, b) = (dir(a_texto(a)), dir(a_texto(b)));
    let (n, m) = (r32(a), r32(b));
    let p = texto(n + m);
    copia(a + 8, p + 8, n); copia(b + 8, p + 8 + n, m);
    TXT | p as i64
}
unsafe fn bytes<'a>(v: Val) -> &'a [u8] { core::slice::from_raw_parts((dir(v) + 8) as *const u8, r32(dir(v)) as usize) }

/// "5" es 5: un texto que parece número cuenta como número.
unsafe fn numero(v: Val) -> Option<f64> {
    match tag(v) { 0 => return Some(f64::from_bits(v as u64)), TXT => {}, _ => return None }
    let mut s = bytes(v);
    while let [b' ', r @ ..] | [r @ .., b' '] = s { s = r; }
    let neg = if let [b'-', r @ ..] = s { s = r; true } else { false };
    let (mut f, mut d, mut hay) = (0.0, 0.0, false);
    for c in s {
        match c {
            b'0'..=b'9' => { hay = true; f = f * 10.0 + (c - b'0') as f64; d *= 10.0; }
            b'.' if d == 0.0 => d = 1.0,
            _ => return None,
        }
    }
    if d > 1.0 { f /= d; }
    if hay { Some(if neg { -f } else { f }) } else { None }
}

/// 0 + · 1 - · 2 * · 3 / · 4 %
#[no_mangle] pub unsafe extern "C" fn cuenta(a: Val, b: Val, op: i32) -> Val {
    if op == 0 && (tag(a) == TXT && (tag(b) == TXT || numero(a).is_none()) || tag(b) == TXT && numero(b).is_none()) { return une(a, b); }
    let (Some(x), Some(y)) = (numero(a), numero(b)) else { falla(1); return NADA };
    if op >= 3 && y == 0.0 { falla(2); return NADA; }
    num(match op { 0 => x + y, 1 => x - y, 2 => x * y, 3 => x / y, _ => { let q = x / y; if q.abs() < 9e18 { x - (q as i64) as f64 * y } else { 0.0 } } })
}
/// Listas y fichas son iguales si todo lo de adentro es igual.
unsafe fn igual(a: Val, b: Val) -> bool {
    if a == b { return true; }
    if tag(a) != tag(b) || (tag(a) != LIS && tag(a) != FIC) { return tag(a) == TXT && tag(b) == TXT && bytes(a) == bytes(b); }
    let n = r32(dir(a));
    n == r32(dir(b)) && (0..n).all(|i| igual(elem(a, i), elem(b, i)))
}
/// 0 es · 1 no es · 2 mayor · 3 menor · 4 mayor o igual · 5 menor o igual
#[no_mangle] pub unsafe extern "C" fn compara(a: Val, b: Val, op: i32) -> Val {
    let o = if tag(a) == TXT && tag(b) == TXT && (op < 2 || numero(a).is_none() || numero(b).is_none()) { bytes(a).cmp(bytes(b)) as i32 }
        else if let (Some(x), Some(y)) = (numero(a), numero(b)) { if x < y { -1 } else { (x > y) as i32 } }
        else if op < 2 { !igual(a, b) as i32 } else { falla(1); 0 };
    BOO | match op { 0 => o == 0, 1 => o != 0, 2 => o > 0, 3 => o < 0, 4 => o >= 0, _ => o <= 0 } as i64
}
#[no_mangle] pub unsafe extern "C" fn cierto(v: Val) -> i32 {
    (match tag(v) { BOO => v & 1 == 1, NADA => false, FIC => true, TXT | LIS => r32(dir(v)) > 0, _ => f64::from_bits(v as u64) != 0.0 }) as i32
}
/// añadir: suma al número, pega al texto, mete en la lista.
#[no_mangle] pub unsafe extern "C" fn anade(a: Val, v: Val) -> Val {
    match tag(a) { LIS => mete(a, v), TXT => une(a, v), 0 => if let Some(y) = numero(v) { num(f64::from_bits(a as u64) + y) } else { falla(4); a }, _ => { falla(4); a } }
}
#[no_mangle] pub unsafe extern "C" fn veces(v: Val) -> i32 { match numero(v) { Some(f) => f as i32, None => { falla(1); 0 } } }
#[no_mangle] pub unsafe extern "C" fn vuelta() { VUELTAS += 1; if VUELTAS > 30_000_000 { falla(5); } }

// ── errores ──
/// ¿Hay un error pendiente? Anota la línea donde pasó.
#[no_mangle] pub unsafe extern "C" fn mal(linea: i32) -> i32 { if FALLO != 0 && LINEA == 0 { LINEA = linea; } FALLO }
#[no_mangle] pub unsafe extern "C" fn olvida() -> i32 { let f = FALLO; FALLO = 0; LINEA = 0; f }
#[no_mangle] pub unsafe extern "C" fn recuerda(f: i32) { if f != 0 { FALLO = f; } }
#[no_mangle] pub unsafe extern "C" fn linea() -> i32 { LINEA }

// ── limpieza: al terminar cada evento lo único vivo cuelga de GLOB y ENVS ──
unsafe fn muda(v: Val, dif: u32) -> Val {
    let (t, p) = (tag(v), dir(v));
    if (t != TXT && t != LIS && t != FIC) || p < BASE { return v; }
    let f = r32(p + 4);
    if f != 0 { return t | f as i64; }
    let n = r32(p);
    let q = if t == TXT { let q = texto(n); copia(p + 8, q + 8, n); q } else {
        // cabecera y datos juntos, para poder recorrerlos en orden
        let q = aloja(12); let d = aloja(8 + n * 8);
        w32(q, n); w32(q + 4, 0); w32(q + 8, d - dif);
        w32(d, n); w32(d + 4, n);
        w32(p + 4, q - dif);
        let de = r32(p + 8);
        for i in 0..n { let x = muda(r64(de + 8 + i * 8), dif); w64(d + 8 + i * 8, x); }
        q
    };
    w32(p + 4, q - dif);
    t | (q - dif) as i64
}
#[no_mangle] pub unsafe extern "C" fn tope() -> u32 { TOPE }
#[no_mangle] pub unsafe extern "C" fn limpia() {
    SUCIO = 0; VUELTAS = 0;
    if TOPE - BASE < 262144 || TOPE - BASE < VIVO * 2 { return; }
    let ini = TOPE;
    let dif = ini - BASE;
    GLOB = muda(GLOB, dif);
    ENVS = muda(ENVS, dif);
    VIVO = TOPE - ini;
    copia(ini, BASE, VIVO);
    TOPE = BASE + VIVO;
}

#[cfg(feature = "datos")]
mod datos;
