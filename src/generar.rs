//! Generador: del árbol a un módulo de WebAssembly, byte por byte.
use crate::{expr::*, parser::{Nodo, V}, tabla::*, Msg};
use std::{cell::Cell, collections::{HashMap, HashSet}};
use crate::{puente::Firma as Puente, Ctx};

pub static MOTOR: &[u8] = include_bytes!("motor.wasm");
/// Los mismos, comprimidos: así viajan en la página.
static MOTOR_GZ: &[u8] = include_bytes!("motor.wasm.gz");
static MOTOR_DATOS_GZ: &[u8] = include_bytes!("motor_datos.wasm.gz");
pub static MOTOR_DATOS: &[u8] = include_bytes!("motor_datos.wasm");
pub static HILO: &str = include_str!("hilo.js");
pub static JUEGO: &str = include_str!("juego.js");
pub static PUENTE: &str = include_str!("puente.js");

// tipos de WASM
const I: u8 = 0x7f; // i32
const L: u8 = 0x7e; // i64: un valor de Luxion
type Firma = (&'static [u8], &'static [u8]);

/// Lo que se le pide al motor (m) y al puente (h). El orden es su número.
const IMPORTA: [(&str, &str, Firma); 51] = [
    ("m", "reserva", (&[I, I], &[I])), ("m", "lista", (&[I], &[L])), ("m", "mete", (&[L, L], &[L])), ("m", "largo", (&[L], &[I])), ("m", "elem", (&[L, I], &[L])),
    ("m", "gget", (&[I], &[L])), ("m", "gset", (&[I, L], &[])), ("m", "guarda", (&[L], &[I])), ("m", "cget", (&[I, I], &[L])), ("m", "cset", (&[I, I, L], &[])),
    ("m", "sucio", (&[I], &[I])), ("m", "a_texto", (&[L], &[L])), ("m", "une", (&[L, L], &[L])), ("m", "cuenta", (&[L, L, I], &[L])), ("m", "compara", (&[L, L, I], &[L])),
    ("m", "cierto", (&[L], &[I])), ("m", "anade", (&[L, L], &[L])), ("m", "veces", (&[L], &[I])), ("m", "vuelta", (&[], &[])), ("m", "mal", (&[I], &[I])),
    ("m", "olvida", (&[], &[I])), ("m", "recuerda", (&[I], &[])),
    ("h", "crea", (&[I, I], &[I])), ("h", "pon", (&[I, I, I, I], &[])), ("h", "lee", (&[I], &[I])), ("h", "oye", (&[I, I, I, I], &[])), ("h", "ve", (&[I, I], &[])),
    ("h", "di", (&[I, I, I], &[])), ("h", "cada", (&[I, I, I], &[])),
    // solo con el motor completo
    ("m", "ficha", (&[L], &[L])), ("m", "campo", (&[L, L], &[L])), ("m", "pcampo", (&[L, L, L], &[])), ("m", "quita", (&[L, L], &[L])),
    ("m", "a_json", (&[L], &[L])), ("m", "de_json", (&[I], &[L])), ("m", "lanza", (&[L], &[])), ("m", "motivo", (&[], &[L])),
    ("h", "llama", (&[I, I], &[I])), ("h", "trae", (&[I], &[I])), ("h", "deja", (&[I, I], &[])), ("h", "ir", (&[I], &[])), ("h", "estado", (&[I], &[])), ("h", "cifra", (&[I, I, I], &[I])),
    ("h", "juega", (&[I, I], &[I])), ("h", "mundo", (&[I], &[I])), ("m", "propia", (&[I, L], &[L])),
    ("h", "puente", (&[I, I], &[I])), ("h", "hila", (&[I, I], &[I])),
    // estas tres las escribe el propio programa: texto a elemento y texto a mensaje
    ("", "$pon", (&[I, I, L], &[])), ("", "$di", (&[I, L], &[])), ("", "$fin", (&[], &[])),
];
const BASICAS: usize = 29;
const TODAS: usize = 48;
thread_local! { /// cuántas funciones se importan en este programa
    static AFUERA: Cell<usize> = const { Cell::new(BASICAS) }; }
fn afuera() -> usize { AFUERA.get() }
fn imp(n: &str) -> u64 { let i = IMPORTA.iter().position(|x| x.1 == n).unwrap(); (if i >= TODAS { i - TODAS + afuera() } else { i }) as u64 }

pub struct Programa {
    pub wasm: Vec<u8>,
    /// usa fichas, JSON o servidor: necesita el motor completo
    pub datos: bool,
    /// qué elementos usa, para mandar solo su estilo
    pub elementos: Vec<&'static str>,
    pub mueve: bool,
    pub suena: bool,
    /// teclas, cuentas en la GPU o mandar, aunque no haya lienzo
    pub juega: bool,
    pub hilos: bool,
    pub puentes: Vec<Puente>,
    /// rutas del servidor: (método, camino, lugar)
    pub rutas: Vec<(String, String, String)>,
}

const TXT: i64 = 0xFFF9 << 48;
const BOO: i64 = 0xFFFB << 48;
const NADA: i64 = 0xFFFC << 48;

fn leb(v: &mut Vec<u8>, mut n: u64) { loop { let b = (n & 127) as u8; n >>= 7; v.push(if n > 0 { b | 128 } else { b }); if n == 0 { break; } } }
fn sleb(v: &mut Vec<u8>, mut n: i64) { loop { let b = (n & 127) as u8; n >>= 7; let fin = (n == 0 && b & 64 == 0) || (n == -1 && b & 64 != 0); v.push(if fin { b } else { b | 128 }); if fin { break; } } }
fn nombre(v: &mut Vec<u8>, s: &str) { leb(v, s.len() as u64); v.extend(s.bytes()); }

#[derive(Clone, Copy)]
enum Donde { Local(u64), Global(u64), Captura(u64, u64) }

#[derive(Default)]
struct Fun {
    c: Vec<u8>,
    /// tipos de las variables locales, después de los parámetros
    loc: Vec<u8>,
    params: usize,
    amb: Vec<HashMap<String, Donde>>,
    capturas: Vec<String>,
    prof: u64,
    /// profundidad a la que se salta si algo falla
    salida: u64,
    /// (romper, continuar)
    vueltas: Vec<(u64, u64)>,
    en_final: bool,
    /// función compartida que contesta a quien la llamó; `tarde` si ya es lo que sigue de una espera
    rpc: bool,
    tarde: bool,
    /// sigue siendo el programa principal, después de una espera
    suelto: bool,
    /// caja donde caen los elementos si no hay otra más cerca
    caja: Option<u64>,
}
impl Fun {
    fn op(&mut self, b: u8) { self.c.push(b) }
    fn n(&mut self, b: u8, n: u64) { self.c.push(b); leb(&mut self.c, n) }
    fn call(&mut self, s: &str) { self.n(0x10, imp(s)) }
    fn i32(&mut self, n: i64) { self.c.push(0x41); sleb(&mut self.c, n) }
    fn i64(&mut self, n: i64) { self.c.push(0x42); sleb(&mut self.c, n) }
    fn nueva(&mut self, t: u8) -> u64 { self.loc.push(t); (self.params + self.loc.len() - 1) as u64 }
    fn lee(&mut self, l: u64) { self.n(0x20, l) }
    fn pon(&mut self, l: u64) { self.n(0x21, l) }
    fn abre(&mut self, b: u8, t: u8) { self.c.push(b); self.c.push(t); self.prof += 1 }
    fn cierra(&mut self) { self.op(0x0b); self.prof -= 1 }
    /// salta al final del bloque que quedó a esa profundidad
    fn salta(&mut self, a: u64, si: bool) { let d = self.prof - a; self.n(if si { 0x0d } else { 0x0c }, d) }
}

const BLOQUE: u8 = 0x02;
const BUCLE: u8 = 0x03;
const SI: u8 = 0x04;
const VACIO: u8 = 0x40;

struct Gen {
    pila: Vec<Fun>,
    hechas: Vec<(Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>)>, // params, resultado, locales, código
    funcs: HashMap<String, (u64, usize)>,
    tabla: Vec<u64>,
    globales: HashMap<String, u64>,
    /// $id → número de global de WASM
    ids: HashMap<String, u64>,
    ocultos: u64,
    datos: Vec<u8>,
    textos: HashMap<String, u64>,
    /// elementos que se repintan solos: (global, propiedad, expresión)
    vivos: Vec<(u64, i64, Ex, i32)>,
    falla: Option<(usize, Msg)>,
    lin: usize,
    en: usize,
    servidor: bool,
    pruebas: bool,
    mueve: bool,
    suena: bool,
    remotas: HashMap<String, String>,
    fichas: HashMap<String, Vec<String>>,
    puentes: Vec<Puente>,
    todos_puentes: HashMap<String, Puente>,
    /// (nombre de salida, número de función)
    salidas: Vec<(String, u64)>,
    rutas: Vec<(String, String, String)>,
    recuerda: Vec<(String, u64)>,
    pintan: HashSet<String>,
    puras: HashMap<String, bool>,
    /// pedazos de página que se vuelven a armar solos: (global, función, de qué dependen)
    zonas: Vec<(u64, u64, i32)>,
}

fn recorre(v: &[Nodo], f: &mut dyn FnMut(&Nodo)) { for n in v { f(n); if let Some(V::Sen(s)) = n.get('s') { recorre(std::slice::from_ref(s), f); } recorre(&n.hijos, f); } }
/// Cuántos números hay, si solo hay números.
fn cuantos(e: &Ex) -> usize { fn c(e: &Ex) -> Option<usize> { match e { Ex::Num(_) => Some(1), Ex::Neg(a) if matches!(**a, Ex::Num(_)) => Some(1), Ex::Lista(v) => v.iter().map(c).sum(), _ => None } } c(e).unwrap_or(0) }
fn crudo(e: &Ex) -> String { match e { Ex::Num(n) => n.clone(), Ex::Neg(a) => format!("-{}", crudo(a)), Ex::Lista(v) => format!("[{}]", v.iter().map(crudo).collect::<Vec<_>>().join(",")), _ => String::new() } }
fn hay_exp(e: &Ex, f: &dyn Fn(&Ex) -> bool) -> bool {
    f(e) || match e { Ex::Lista(v) | Ex::Llama(_, _, v) => v.iter().any(|x| hay_exp(x, f)), Ex::Bin(_, a, b) => hay_exp(a, f) || hay_exp(b, f), Ex::No(a) | Ex::Neg(a) | Ex::Campo(_, a) => hay_exp(a, f), _ => false }
}

pub fn genera(v: &[Nodo], c: &Ctx) -> Result<Programa, (usize, Msg)> {
    let idioma = c.idioma();
    let mut datos = !c.vivas.is_empty() || c.pruebas || c.servidor || !c.remotas.is_empty() || !c.puentes.is_empty();
    recorre(v, &mut |n| datos |= ["lienzo", "cuadro", "todos", "mandar", "lanza", "ficha", "nuevocampo", "quitar", "recordar", "ir", "error"].contains(&n.id) || n.s.iter().any(|x| matches!(&x.1, V::Exp(e) if hay_exp(e, &|e| matches!(e, Ex::Campo(..) | Ex::Llama(..) | Ex::Bin(Op::Contiene, ..))))));
    let mut hilos = false; recorre(v, &mut |n| hilos |= n.id == "lanza");
    AFUERA.set(if datos { TODAS } else { BASICAS });
    let mut g = Gen { pila: vec![], hechas: vec![], funcs: HashMap::new(), tabla: vec![], globales: HashMap::new(), ids: HashMap::new(), ocultos: 0, datos: vec![], textos: HashMap::new(), vivos: vec![], falla: None, lin: 0, en: idioma, servidor: c.servidor, pruebas: c.pruebas, mueve: false, suena: false, remotas: c.remotas.clone(), fichas: HashMap::new(), puentes: vec![], todos_puentes: c.puentes.clone(), salidas: vec![], rutas: vec![], recuerda: vec![], zonas: vec![], pintan: HashSet::new(), puras: HashMap::new() };
    (g.pintan, g.puras) = crate::librerias::pintoras(v);
    recorre(v, &mut |n| if n.id == "ficha" { if let Some(V::Noms(x)) = n.get('n') { g.fichas.insert(n.nom('f').unwrap().into(), x.clone()); } });
    for n in v { if ["variable", "fijo", "suma", "lista", "leer", "viva", "todos", "lanza", "espera"].contains(&n.id) && n.nom('v').is_some() { let k = g.globales.len() as u64; g.globales.entry(n.nom('v').unwrap().into()).or_insert(k); } }
    fn ids(v: &[Nodo], g: &mut Gen) { for n in v { if ELEMENTOS.contains(&n.id) { if let Some(i) = n.nom('i') { let k = g.ids.len() as u64 + 1; g.ids.insert(i.into(), k); } } ids(&n.hijos, g); } }
    ids(v, &mut g);
    for k in c.vivas.keys() { let i = g.globales.len() as u64; g.globales.entry(k.clone()).or_insert(i); }
    // números de las funciones con nombre: van primero
    fn fs(v: &[Nodo], g: &mut Gen) { for n in v { if ["funcion", "compartir"].contains(&n.id) { let k = ((afuera() + 3) + g.funcs.len()) as u64; let q = match n.get('n') { Some(V::Noms(x)) => x.len(), _ => 0 }; g.funcs.insert(n.nom('f').unwrap().into(), (k, q)); g.hechas.push((vec![], vec![], vec![], vec![])); } fs(&n.hijos, g); } }
    fs(v, &mut g);
    // inicio
    g.pila.push(Fun { amb: vec![HashMap::new()], ..Fun::default() });
    let mut vivas: Vec<_> = c.vivas.iter().collect(); vivas.sort();
    for (k, (m, lista)) in vivas {
        let i = g.globales[k];
        g.f().i32(i as i64); g.exp(&if *lista { Ex::Lista(vec![]) } else { Ex::Txt(String::new()) }); g.f().call("gset");
        let mut f = Fun::default();
        f.i32(i as i64); f.lee(0); f.call("de_json"); f.call("gset");
        g.hechas.push((vec![I], vec![], vec![], f.c));
        g.salidas.push((format!("x:{m}/{k}"), (afuera() + 3 + g.hechas.len() - 1) as u64));
    }
    g.cuerpo(v, None, true);
    let ini = g.pila.pop().unwrap();
    // repintado
    let mut p = Fun::default();
    std::mem::swap(&mut p.amb, &mut vec![HashMap::new()]);
    g.pila.push(p);
    for (h, k, m) in std::mem::take(&mut g.zonas) { g.f().i32(m as i64); g.f().call("sucio"); g.f().abre(SI, VACIO); g.f().n(0x23, h); g.f().abre(SI, VACIO); g.f().n(0x23, h); g.f().n(0x10, k); g.f().cierra(); g.f().cierra(); }
    for (h, q, e, m) in std::mem::take(&mut g.vivos) {
        g.f().i32(m as i64); g.f().call("sucio"); g.f().abre(SI, VACIO);
        g.f().n(0x23, h); g.f().i32(q); g.exp(&e); g.f().call("$pon");
        g.f().cierra();
    }
    for (n, k) in std::mem::take(&mut g.recuerda) {
        g.f().i32((1i32 << (k & 31)) as i64); g.f().call("sucio"); g.f().abre(SI, VACIO);
        g.literal(&n); g.f().op(0xa7); g.f().i32(k as i64); g.f().call("gget"); g.f().call("a_json"); g.f().op(0xa7); g.f().call("deja");
        g.f().cierra();
    }
    let pinta = g.pila.pop().unwrap();
    if let Some(f) = g.falla { return Err(f); }
    let total = g.ids.len() as u64 + g.ocultos + 1;
    let mut arranque = Fun { loc: ini.loc, ..Fun::default() };
    arranque.i32(g.datos.len() as i64); arranque.i32(g.globales.len() as i64); arranque.call("reserva"); arranque.n(0x24, 0);
    if !g.datos.is_empty() { arranque.n(0x23, 0); arranque.i32(0); arranque.i32(g.datos.len() as i64); arranque.c.extend([0xfc, 8, 0, 0]); }
    if hilos { // el hilo prepara la memoria, pero no corre el programa
        g.hechas.push((vec![], vec![], vec![], arranque.c.clone()));
        g.salidas.push(("hila".into(), (afuera() + 3 + g.hechas.len() - 1) as u64));
    }
    arranque.c.extend(ini.c);
    g.hechas.push((vec![], vec![], arranque.loc, arranque.c));
    g.hechas.push((vec![], vec![], pinta.loc, pinta.c));
    let wasm = modulo(&g.hechas, &g.tabla, total, &g.datos, &g.salidas);
    let mut elementos = vec![];
    recorre(v, &mut |n| if ELEMENTOS.contains(&n.id) && !elementos.contains(&n.id) { elementos.push(n.id) });
    let mut juega = false;
    recorre(v, &mut |n| juega |= ["todos", "cuadro", "mandar"].contains(&n.id) || n.s.iter().any(|x| matches!(&x.1, V::Exp(e) if hay_exp(e, &|e| matches!(e, Ex::Llama(f, ..) if general(f).is_some_and(|q| q >= 12 && q != 15))))));
    Ok(Programa { wasm, datos, juega, hilos, elementos, mueve: g.mueve, suena: g.suena, puentes: g.puentes, rutas: g.rutas })
}

fn modulo(fs: &[(Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>)], tabla: &[u64], globales: u64, datos: &[u8], salidas: &[(String, u64)]) -> Vec<u8> {
    let mut tipos: Vec<(Vec<u8>, Vec<u8>)> = vec![];
    let mut tipo = |p: &[u8], r: &[u8]| -> u64 { let t = (p.to_vec(), r.to_vec()); tipos.iter().position(|x| *x == t).unwrap_or_else(|| { tipos.push(t); tipos.len() - 1 }) as u64 };
    let mut usa = vec![];
    let mut im = vec![];
    leb(&mut im, afuera() as u64 + 1);
    for (i, (m, n, (p, r))) in IMPORTA.into_iter().enumerate() { if m.is_empty() { usa.push(tipo(p, r)); continue; } if i >= afuera() { continue; } nombre(&mut im, m); nombre(&mut im, n); im.push(0); leb(&mut im, tipo(p, r)); }
    nombre(&mut im, "m"); nombre(&mut im, "memory"); im.extend([2, 0, 1]);
    // $pon, $di y $fin
    let cola = |v: &mut Fun, l: u64| { v.lee(l); v.call("a_texto"); v.n(0x22, l); v.op(0xa7); v.i32(8); v.op(0x6a); v.lee(l); v.op(0xa7); v.c.extend([0x28, 2, 0]); };
    let sano = |v: &mut Fun| { v.i32(0); v.call("mal"); v.c.extend([SI, VACIO, 0x0f, 0x0b]); };
    let mut a = Fun::default(); sano(&mut a); a.lee(0); a.lee(1); cola(&mut a, 2); a.call("pon");
    let mut b = Fun::default(); sano(&mut b); b.lee(0); cola(&mut b, 1); b.call("di");
    let mut codigo = vec![];
    leb(&mut codigo, fs.len() as u64 + 3);
    let mut pone = |loc: &[u8], c: &[u8]| {
        let mut x = vec![];
        let mut g: Vec<(u64, u8)> = vec![];
        for t in loc { match g.last_mut() { Some(u) if u.1 == *t => u.0 += 1, _ => g.push((1, *t)) } }
        leb(&mut x, g.len() as u64);
        for (n, t) in g { leb(&mut x, n); x.push(t); }
        x.extend(c); x.push(0x0b);
        leb(&mut codigo, x.len() as u64); codigo.extend(x);
    };
    pone(&[], &a.c); pone(&[], &b.c); pone(&[], &[]);
    for f in fs { usa.push(tipo(&f.0, &f.1)); pone(&f.2, &f.3); }
    let ultima = (afuera() + usa.len()) as u64;
    let mut m = b"\0asm\x01\0\0\0".to_vec();
    let mut sec = |id: u8, c: Vec<u8>| { m.push(id); leb(&mut m, c.len() as u64); m.extend(c); };
    let mut t = vec![]; leb(&mut t, tipos.len() as u64);
    for (p, r) in &tipos { t.push(0x60); leb(&mut t, p.len() as u64); t.extend(p); leb(&mut t, r.len() as u64); t.extend(r); }
    sec(1, t); sec(2, im);
    let mut f = vec![]; leb(&mut f, usa.len() as u64); for u in &usa { leb(&mut f, *u); } sec(3, f);
    let mut t = vec![1, 0x70, 0]; leb(&mut t, tabla.len() as u64); sec(4, t);
    let mut g = vec![]; leb(&mut g, globales); for _ in 0..globales { g.extend([I, 1, 0x41, 0, 0x0b]); } sec(6, g);
    let mut e = vec![]; leb(&mut e, 3 + salidas.len() as u64); for (n, k) in salidas { nombre(&mut e, n); e.push(0); leb(&mut e, *k); } nombre(&mut e, "inicio"); e.push(0); leb(&mut e, ultima - 2); nombre(&mut e, "pinta"); e.push(0); leb(&mut e, ultima - 1); nombre(&mut e, "t"); e.extend([1, 0]); sec(7, e);
    if !tabla.is_empty() { let mut e = vec![1, 0, 0x41, 0, 0x0b]; leb(&mut e, tabla.len() as u64); for f in tabla { leb(&mut e, *f); } sec(9, e); }
    if !datos.is_empty() { sec(12, vec![1]); }
    sec(10, codigo);
    if !datos.is_empty() { let mut d = vec![1, 1]; leb(&mut d, datos.len() as u64); d.extend(datos); sec(11, d); }
    m
}

impl Gen {
    fn f(&mut self) -> &mut Fun { self.pila.last_mut().unwrap() }
    fn no(&mut self, es: &str, en: &str) { if self.falla.is_none() { self.falla = Some((self.lin.max(1), Msg::new(es, en))); } }

    fn busca(&mut self, n: &str, nivel: usize) -> Option<Donde> {
        if let Some(d) = self.pila[nivel].amb.iter().rev().find_map(|a| a.get(n)) { return Some(*d); }
        if nivel > 0 && self.busca(n, nivel - 1).map_or(false, |d| !matches!(d, Donde::Global(_))) {
            // viene de afuera: se guarda una copia cuando nace el evento
            let f = &mut self.pila[nivel];
            let l = f.nueva(L);
            f.capturas.push(n.into());
            let d = Donde::Captura(l, f.capturas.len() as u64 - 1);
            f.amb[0].insert(n.into(), d);
            return Some(d);
        }
        self.globales.get(n).map(|g| Donde::Global(*g))
    }
    fn lee_var(&mut self, n: &str) {
        match self.busca(n, self.pila.len() - 1) {
            Some(Donde::Local(l) | Donde::Captura(l, _)) => self.f().lee(l),
            Some(Donde::Global(g)) => { self.f().i32(g as i64); self.f().call("gget") }
            None => self.no("Este nombre no se puede usar desde aquí.", "This name cannot be used from here."),
        }
    }
    /// Guarda en `n` lo que deje `e`.
    /// ¿Aquí corre el programa principal, o lo que sigue de él tras una espera?
    fn principal(&self) -> bool { self.pila.len() == 1 || self.pila.last().unwrap().suelto }
    fn escribe_var(&mut self, n: &str, nueva: bool, e: impl FnOnce(&mut Gen)) {
        let u = self.pila.last().unwrap();
        let global = if u.suelto { u.amb.len() == 2 } else { self.pila.len() == 1 && u.amb.len() == 1 };
        let d = if nueva && !global { None } else { self.busca(n, self.pila.len() - 1) };
        match d {
            Some(Donde::Global(g)) => { self.f().i32(g as i64); e(self); self.f().call("gset") }
            Some(Donde::Local(l)) => { e(self); self.f().pon(l) }
            Some(Donde::Captura(l, i)) => { e(self); let f = self.f(); f.pon(l); f.lee(0); f.i32(i as i64); f.lee(l); f.call("cset") }
            None => { e(self); let f = self.f(); let l = f.nueva(L); f.pon(l); f.amb.last_mut().unwrap().insert(n.into(), Donde::Local(l)); }
        }
    }
    /// Un texto fijo vive en los datos del programa: [largo][0][bytes]
    fn literal(&mut self, s: &str) {
        let p = match self.textos.get(s) { Some(p) => *p, None => {
            while self.datos.len() % 8 != 0 { self.datos.push(0); }
            let p = self.datos.len() as u64;
            self.datos.extend((s.len() as u32).to_le_bytes()); self.datos.extend([0; 4]); self.datos.extend(s.bytes());
            self.textos.insert(s.into(), p); p } };
        let f = self.f();
        f.i64(TXT); f.n(0x23, 0); f.i32(p as i64); f.op(0x6a); f.op(0xad); f.op(0x84);
    }
    fn id(&mut self, n: &str) { let g = self.ids.get(n).copied().unwrap_or(0); self.f().n(0x23, g) }

    fn exp(&mut self, e: &Ex) {
        match e {
            Ex::Num(n) => { let x = n.parse::<f64>().unwrap_or(0.0).to_bits() as i64; self.f().i64(x) }
            Ex::Bool(b) => self.f().i64(BOO | *b as i64),
            Ex::Var(n, _) => self.lee_var(n),
            Ex::Id(n, _) => { self.f().i64(TXT); self.id(n); let f = self.f(); f.call("lee"); f.op(0xad); f.op(0x84); }
            Ex::Txt(s) => {
                let mut hay = false;
                for p in partes(s) {
                    match p { Ok(t) => self.literal(&t), Err(v) => { if !hay { self.lee_var(&v); self.f().call("a_texto") } else { self.lee_var(&v) } } }
                    if hay { self.f().call("une"); }
                    hay = true;
                }
                if !hay { self.literal(""); }
            }
            // una lista grande de puros números viaja como texto: pesa la mitad y se lee de un jalón
            Ex::Lista(v) if v.len() > 1 && cuantos(e) > 40 => { self.literal(&crudo(e)); let f = self.f(); f.op(0xa7); f.call("de_json"); }
            Ex::Lista(v) => { self.f().i32(v.len() as i64); self.f().call("lista"); for x in v { self.exp(x); self.f().call("mete"); } }
            Ex::Bin(Op::Y | Op::O, a, b) => {
                self.exp(a); self.f().call("cierto");
                self.f().abre(SI, L);
                let y = matches!(e, Ex::Bin(Op::Y, ..));
                if y { self.logico(b) } else { self.f().i64(BOO | 1) }
                self.f().op(0x05);
                if y { self.f().i64(BOO) } else { self.logico(b) }
                self.f().cierra();
            }
            Ex::Bin(Op::Contiene, a, b) => { self.f().i32(GENERALES.len() as i64); self.exp(&Ex::Lista(vec![(**a).clone(), (**b).clone()])); self.f().call("propia") }
            Ex::Bin(Op::Mas, a, b) if pega(e) => { self.exp(a); self.exp(b); self.f().call("une") }
            Ex::Bin(op, a, b) => {
                self.exp(a); self.exp(b);
                let (f, n) = match op { Op::Mas => ("cuenta", 0), Op::Menos => ("cuenta", 1), Op::Por => ("cuenta", 2), Op::Entre => ("cuenta", 3), Op::Resto => ("cuenta", 4),
                    Op::Es => ("compara", 0), Op::NoEs => ("compara", 1), Op::Mayor => ("compara", 2), Op::Menor => ("compara", 3), Op::MayorI => ("compara", 4), _ => ("compara", 5) };
                self.f().i32(n); self.f().call(f);
            }
            Ex::No(a) => { self.exp(a); let f = self.f(); f.call("cierto"); f.op(0x45); f.op(0xad); f.i64(BOO); f.op(0x84); }
            Ex::Neg(a) => { self.f().i64(0); self.exp(a); self.f().i32(1); self.f().call("cuenta"); }
            Ex::Llama(n, _, a) => match self.funcs.get(n).copied() {
                Some((k, _)) => { for x in a { self.exp(x); } self.f().n(0x10, k) }
                None if self.fichas.contains_key(n) => {
                    // [esquema, dato, dato…], con el esquema [nombre, campo, campo…]
                    let campos = self.fichas[n].clone();
                    self.f().i32(a.len() as i64 + 1); self.f().call("lista");
                    self.f().i32(campos.len() as i64 + 1); self.f().call("lista");
                    for x in std::iter::once(n).chain(&campos) { self.literal(x); self.f().call("mete"); }
                    self.f().call("mete");
                    for x in a { self.exp(x); self.f().call("mete"); }
                    self.f().call("ficha");
                }
                None if !self.remotas.contains_key(n) && !self.todos_puentes.contains_key(n) && general(n).is_some() => {
                    let q = general(n).unwrap();
                    if q == 12 || q == 13 { self.f().i32(q as i64 - 9); self.f().call("mundo"); self.f().call("de_json"); return; }
                    if q == 14 || q == 16 { self.f().i32(if q == 14 { 1 } else { 5 }); self.exp(&a[0]); let f = self.f(); f.call("a_json"); f.op(0xa7); f.call("juega"); f.call("de_json"); return; }
                    if q == 6 { self.f().i32(if n == "now" { 2 } else { 1 }); self.f().call("mundo"); self.f().call("de_json"); return; }
                    self.f().i32(q as i64);
                    self.exp(&Ex::Lista(a.clone()));
                    if q == 3 || q == 4 { let f = self.f(); f.i32(0); f.call("mundo"); f.call("de_json"); f.call("mete"); }
                    self.f().call("propia");
                }
                None if self.servidor && ["pedir", "request"].contains(&n.as_str()) => {
                    self.f().i32(PROPIAS.len() as i64);
                    self.exp(&a[0]); { let f = self.f(); f.call("a_texto"); f.op(0xa7) }
                    self.exp(&Ex::Lista(a[1..].to_vec())); let f = self.f(); f.call("a_json"); f.op(0xa7);
                    f.call("cifra"); f.call("de_json");
                }
                None if self.servidor && propia(n).is_some() => {
                    self.f().i32(propia(n).unwrap() as i64);
                    for i in 0..2 { match a.get(i) { Some(x) => { self.exp(x); let f = self.f(); f.call("a_texto"); f.op(0xa7) } None => self.f().i32(0) } }
                    self.f().call("cifra"); self.f().call("de_json");
                }
                None => {
                    // servidor o puente: van y vienen como texto
                    let puente = self.todos_puentes.get(n).cloned();
                    let lugar = match (&puente, self.remotas.get(n)) { (Some(_), _) => n.clone(), (_, Some(m)) => format!("{m}/{n}"), _ => { self.no("Esta función no se puede llamar desde aquí.", "This function cannot be called from here."); return } };
                    if let Some(p) = &puente { if !self.puentes.contains(p) { self.puentes.push(p.clone()); } }
                    self.literal(&lugar); self.f().op(0xa7);
                    self.exp(&Ex::Lista(a.clone())); self.f().call("a_json"); self.f().op(0xa7);
                    self.f().call(if puente.is_some() { "puente" } else { "llama" }); self.f().call("de_json");
                }
            },
            Ex::Campo(c, x) => { self.exp(x); self.literal(c); self.f().call("campo") }
        }
    }
    fn logico(&mut self, e: &Ex) { self.exp(e); let f = self.f(); f.call("cierto"); f.op(0xad); f.i64(BOO); f.op(0x84); }

    /// Si la instrucción falló, salta a donde se atienden los errores.
    fn revisa(&mut self) { let l = self.lin as i64; let f = self.f(); f.i32(l); f.call("mal"); let s = f.salida; f.salta(s, true); }

    /// Mete un cuerpo en su propia función y devuelve su lugar en la tabla.
    fn aparte(&mut self, s: Option<&Nodo>, h: &[Nodo]) -> (u64, Vec<String>) { self.tras(s, h, false, false) }
    fn tras(&mut self, s: Option<&Nodo>, h: &[Nodo], arriba: bool, rpc: bool) -> (u64, Vec<String>) {
        let mut f = Fun { params: 1, rpc, tarde: rpc, suelto: arriba, amb: vec![HashMap::new(), HashMap::new()], ..Fun::default() };
        f.abre(BLOQUE, VACIO);
        self.pila.push(f);
        if let Some(s) = s { self.nodo(s, None, false); }
        self.cuerpo(h, None, arriba);
        self.f().cierra();
        let f = self.pila.pop().unwrap();
        // primero se recuperan las variables de afuera
        let mut p = Fun::default();
        for (i, n) in f.capturas.iter().enumerate() { if let Some(Donde::Captura(l, _)) = f.amb[0].get(n) { p.lee(0); p.i32(i as i64); p.call("cget"); p.pon(*l); } }
        p.c.extend(f.c);
        self.hechas.push((vec![I], vec![], f.loc, p.c));
        self.tabla.push(((afuera() + 3) + self.hechas.len() - 1) as u64);
        (self.tabla.len() as u64 - 1, f.capturas)
    }
    fn entorno(&mut self, c: &[String]) {
        if c.is_empty() { self.f().i32(0); return; }
        self.f().i32(c.len() as i64); self.f().call("lista");
        for n in c { self.lee_var(n); self.f().call("mete"); }
        self.f().call("guarda");
    }
    fn cuerpo(&mut self, v: &[Nodo], padre: Option<u64>, arriba: bool) {
        if arriba { self.f().abre(BLOQUE, VACIO); }
        for (i, n) in v.iter().enumerate() {
            if n.id == "espera" { self.espera(n, &v[i + 1..], arriba); break; }
            if n.b() != B::Rama { self.nodo(n, padre, arriba); }
        }
        if arriba { self.f().cierra(); }
    }
    /// Lo que sigue de una espera es otra función: se llama cuando el hilo termina, y mientras tanto todo lo demás sigue.
    fn espera(&mut self, n: &Nodo, resto: &[Nodo], arriba: bool) {
        self.lin = n.lin;
        let h = Ex::Var(n.nom('f').unwrap().into(), 0);
        let mut r = vec![Nodo::nuevo("recibe", 0, n.s.clone(), n.lin)];
        r.extend(resto.iter().filter(|x| x.b() != B::Rama).cloned());
        let rpc = self.f().rpc;
        let l = self.lin; let (k, c) = self.tras(None, &r, arriba, rpc); self.lin = l;
        self.hila(9, &Ex::Lista(vec![h])); self.f().op(0x1a); self.revisa();
        self.f().i32(-2); self.f().i32(k as i64); self.entorno(&c); self.f().call("cada");
    }
    fn hila(&mut self, q: i64, e: &Ex) { self.f().i32(q); self.exp(e); let f = self.f(); f.call("a_json"); f.op(0xa7); f.call("hila"); }
    fn dentro(&mut self, v: &[Nodo]) { self.f().amb.push(HashMap::new()); self.cuerpo(v, None, false); self.f().amb.pop(); }

    /// ¿Depende de variables del programa? Entonces se repinta sola. Devuelve cuáles.
    fn mascara(&mut self, e: &Ex) -> Option<i32> {
        Some(match e {
            Ex::Num(_) | Ex::Bool(_) => 0,
            Ex::Var(n, _) => match self.busca(n, self.pila.len() - 1) { Some(Donde::Global(g)) => 1i32 << (g & 31), _ => return None },
            Ex::Txt(s) => { let mut m = 0; for h in huecos(s) { m |= self.mascara(&Ex::Var(h, 0))?; } m }
            Ex::Lista(v) => { let mut m = 0; for x in v { m |= self.mascara(x)?; } m }
            Ex::Bin(_, a, b) => self.mascara(a)? | self.mascara(b)?,
            Ex::No(a) | Ex::Neg(a) => self.mascara(a)?,
            Ex::Llama(_, _, a) => { for x in a { self.mascara(x)?; } -1 }
            Ex::Campo(_, a) => self.mascara(a)?,
            _ => return None,
        })
    }
    /// ¿Este bloque solo dibuja? Entonces puede volver a armarse cuando cambien sus datos.
    fn zona(&mut self, n: &Nodo) -> Option<i32> {
        const DIBUJA: [&str; 7] = ["si", "sino", "sinosi", "paracada", "fijo", "", "#"];
        const EVENTO: [&str; 5] = ["tocar", "escribir", "cambio", "pasar", "enviar"];
        fn ve(n: &Nodo, g: &mut Gen, m: &mut i32, hay: &mut bool, en: bool) -> bool {
            if EVENTO.contains(&n.id) { return true; }
            let el = ELEMENTOS.contains(&n.id);
            *hay |= el;
            if n.id == "llamar" && !en {
                let Some(V::Exp(Ex::Llama(f, _, a))) = n.get('x') else { return false };
                let Some(lee) = g.puras.get(f).copied() else { return false };
                *hay = true;
                if lee { *m = -1; }
                for x in a { *m |= g.mascara(x).unwrap_or(0); }
                return true;
            }
            if !el && !DIBUJA.contains(&n.id) && !ESTILOS.contains(&n.id) { return en; }
            if let Some(e) = n.exp() {
                // las llamadas al servidor no cuentan: si no, se pedirían en cada cambio
                fn junta(e: &Ex, g: &mut Gen, m: &mut i32) { match e {
                    Ex::Llama(f, _, a) => { if g.funcs.contains_key(f) { *m = -1 } a.iter().for_each(|x| junta(x, g, m)) }
                    Ex::Lista(v) => v.iter().for_each(|x| junta(x, g, m)), Ex::Bin(_, a, b) => { junta(a, g, m); junta(b, g, m) }
                    Ex::No(a) | Ex::Neg(a) | Ex::Campo(_, a) => junta(a, g, m),
                    Ex::Txt(s) => for h in huecos(s) { junta(&Ex::Var(h, 0), g, m) },
                    e => *m |= g.mascara(e).unwrap_or(0),
                } }
                junta(e, g, m);
            }
            if let Some(V::Sen(s)) = n.get('s') { if !ve(s, g, m, hay, el && !GRUPOS.contains(&n.id)) { return false; } }
            n.hijos.iter().all(|h| ve(h, g, m, hay, el && !GRUPOS.contains(&n.id)))
        }
        let (mut m, mut hay) = (0, false);
        (ve(n, self, &mut m, &mut hay, false) && hay && m != 0).then_some(m)
    }

    fn nodo(&mut self, n: &Nodo, padre: Option<u64>, arriba: bool) {
        if ["", "#"].contains(&n.id) { return; }
        if n.lin > 0 { self.lin = n.lin; }
        let e = n.exp().cloned();
        let ex = |x: &Option<Ex>| x.clone().unwrap_or(Ex::Txt(String::new()));
        let v = n.nom('v').unwrap_or("").to_string();
        let sen = match n.get('s') { Some(V::Sen(s)) => Some(&**s), _ => None };
        if arriba && self.principal() && self.f().amb[1..].iter().all(|a| a.is_empty()) && ["si", "paracada"].contains(&n.id) {
            if let Some(m) = self.zona(n) {
                self.ocultos += 1;
                let g = self.ids.len() as u64 + self.ocultos;
                self.f().i32(6); match padre.or(self.f().caja) { Some(p) => self.f().lee(p), None => self.f().i32(0) } self.f().call("crea"); self.f().n(0x24, g);
                let mut f = Fun { params: 1, amb: vec![HashMap::new(), HashMap::new()], caja: Some(0), ..Fun::default() };
                f.abre(BLOQUE, VACIO);
                f.salida = f.prof;
                f.lee(0); f.i32(2); f.call("ve");
                self.pila.push(f);
                self.nodo(n, None, false);
                self.f().cierra();
                let f = self.pila.pop().unwrap();
                self.hechas.push((vec![I], vec![], f.loc, f.c));
                let k = (afuera() + 3 + self.hechas.len() - 1) as u64;
                self.f().n(0x23, g); self.f().n(0x10, k); self.revisa();
                self.zonas.push((g, k, m));
                return;
            }
        }
        match n.id {
            "nuevocampo" => { self.lee_var(&v); let c = n.nom('f').unwrap().to_string(); self.literal(&c); self.exp(&ex(&e)); self.f().call("pcampo"); self.revisa() }
            "quitar" => { let e = ex(&e); self.escribe_var(&v, false, |g| { g.lee_var(&v); g.exp(&e); g.f().call("quita") }); self.revisa() }
            "ficha" => {}
            "error" => {
                if self.servidor { let k = n.nom('k').and_then(|k| k.parse().ok()).unwrap_or(400); self.f().i32(k); self.f().call("estado"); }
                self.exp(&ex(&e)); self.f().call("lanza"); self.revisa()
            }
            "recordar" => {
                let g = self.globales.get(&v).copied().unwrap_or(0);
                self.recuerda.push((v.clone(), g));
                let l = self.f().nueva(I);
                self.literal(&v); let f = self.f(); f.op(0xa7); f.call("trae"); f.n(0x22, l);
                f.abre(SI, VACIO); f.i32(g as i64); f.lee(l); f.call("de_json"); f.call("gset"); f.cierra();
            }
            "ir" => {
                match n.nom('w') { Some(w) => { let w = format!("{w}.html"); self.literal(&w) } None => if let Some(V::Exp(x)) = n.get('t') { self.exp(x); self.f().call("a_texto") } }
                self.f().op(0xa7); self.f().call("ir")
            }
            "viva" => {
                let e = e.unwrap_or(Ex::Lista(vec![]));
                self.escribe_var(&v, true, |g| g.exp(&e)); self.revisa();
                let g = self.globales[&v];
                self.recuerda.push((format!("={v}"), g));
            }
            "cuadro" => { let l = self.lin; let (k, c) = self.aparte(None, &n.hijos); self.lin = l; self.f().i32(-1); self.f().i32(k as i64); self.entorno(&c); self.f().call("cada") }
            id if DIBUJOS.contains(&id) => {
                let q = |c: char| match n.get(c) { Some(V::Exp(e)) => e.clone(), _ => Ex::Num("0".into()) };
                let t = |s: &str| Ex::Txt(s.into());
                let v = vec![t(if id == "dibujo" { "foto" } else { id }), q('p'), q('q'), q('r'), q('h'), t(&n.nom('c').map_or(String::new(), tinte)), e.unwrap_or(t(""))];
                self.f().i32(0); self.exp(&Ex::Lista(v)); let f = self.f(); f.call("a_json"); f.op(0xa7); f.call("juega"); f.op(0x1a); self.revisa()
            }
            "mandar" => if let Some(V::Exp(Ex::Llama(f, _, a))) = n.get('x') {
                let lugar = format!("{}/{f}", self.remotas.get(f).cloned().unwrap_or_default());
                self.f().i32(3); self.exp(&Ex::Lista(vec![Ex::Txt(lugar), Ex::Lista(a.clone())])); let f = self.f(); f.call("a_json"); f.op(0xa7); f.call("juega"); f.op(0x1a); self.revisa()
            },
            "todos" => {
                let (x, Some(V::Exp(p))) = (n.nom('f').unwrap().to_string(), n.get('p')) else { return };
                let (lista, p) = (ex(&e), p.clone());
                let hay = { let gs: HashSet<String> = self.globales.keys().cloned().collect(); crate::gpu::cuenta(&x, &p, &|n| gs.contains(n)) };
                let (src, usa) = match hay { Ok(h) => h, Err(m) => { if self.falla.is_none() { self.falla = Some((self.lin.max(1), m)); } return } };
                // primero se le pide a la GPU; si no puede, se hace aquí con la misma cuenta
                let r = self.f().nueva(L); let l = self.f().nueva(L);
                self.exp(&lista); self.f().pon(l);
                self.f().lee(l); self.f().call("largo"); self.f().op(0x1a); self.revisa();
                self.f().i32(2); self.f().i32(3); self.f().call("lista"); self.literal(&src.replace('\\', "")); self.f().call("mete"); self.f().lee(l); self.f().call("mete");
                self.exp(&Ex::Lista(usa.iter().flat_map(|u| [Ex::Txt(crate::gpu::nombre(u)), Ex::Var(u.clone(), 0)]).collect())); self.f().call("mete");
                let f = self.f(); f.call("a_json"); f.op(0xa7); f.call("juega"); f.call("de_json"); f.n(0x22, r); f.i64(NADA); f.op(0x51); f.abre(SI, VACIO);
                let (i, t) = (f.nueva(I), f.nueva(I)); f.i32(0); f.call("lista"); f.pon(r); f.lee(l); f.call("largo"); f.pon(t); f.i32(0); f.pon(i);
                f.abre(BLOQUE, VACIO); let fin = f.prof; f.abre(BUCLE, VACIO); let otra = f.prof;
                f.lee(i); f.lee(t); f.op(0x4e); f.salta(fin, true);
                let y = f.nueva(L); f.lee(l); f.lee(i); f.call("elem"); f.pon(y);
                f.amb.push(HashMap::from([(x, Donde::Local(y))]));
                f.lee(r); self.exp(&p); let f = self.f(); f.call("mete"); f.pon(r); f.amb.pop();
                self.revisa(); let f = self.f(); f.lee(i); f.i32(1); f.op(0x6a); f.pon(i); f.salta(otra, false); f.cierra(); f.cierra(); f.cierra();
                self.escribe_var(&v, true, |g| g.f().lee(r)); self.revisa()
            }
            "engpu" => {
                let hay = { let gs: HashSet<String> = self.globales.keys().cloned().collect(); crate::gpu::pinta(&n.hijos, &|n| gs.contains(n)) };
                let (src, usa) = match hay { Ok(h) => h, Err(m) => { if self.falla.is_none() { self.falla = Some(m); } return } };
                let Some(h) = padre else { return };
                self.f().lee(h); self.f().i32(19); self.literal(&src); self.f().call("$pon");
                if !usa.is_empty() {
                    self.ocultos += 1; let g = self.ids.len() as u64 + self.ocultos;
                    self.f().lee(h); self.f().n(0x24, g);
                    for u in usa { let e = Ex::Txt(format!("{} {{{u}}}", crate::gpu::nombre(&u))); let m = self.mascara(&e).unwrap_or(0); self.f().lee(h); self.f().i32(20); self.exp(&e); self.f().call("$pon"); self.vivos.push((g, 20, e, m)); }
                }
            }
            "sonar" => { self.suena = true; self.f().i32(0); self.f().i32(17); self.exp(&ex(&e)); self.f().call("$pon"); self.revisa() }
            "variable" | "fijo" | "suma" => { let e = ex(&e); self.escribe_var(&v, true, |g| g.exp(&e)); self.revisa() }
            "lista" => { let e = e.unwrap_or(Ex::Lista(vec![])); self.escribe_var(&v, true, |g| g.exp(&e)); self.revisa() }
            "leer" => { let i = Ex::Id(n.nom('i').unwrap().into(), 0); self.escribe_var(&v, true, |g| g.exp(&i)) }
            "nuevo" => { let e = ex(&e); self.escribe_var(&v, false, |g| g.exp(&e)); self.revisa() }
            "agregar" => { let e = ex(&e); self.escribe_var(&v, false, |g| { g.lee_var(&v); g.exp(&e); g.f().call("anade") }); self.revisa() }
            "incrementar" | "decrementar" => {
                let e = e.unwrap_or(Ex::Num("1".into()));
                let e = Ex::Bin(if n.id == "incrementar" { Op::Mas } else { Op::Menos }, Ex::Var(v.clone(), 0).into(), e.into());
                self.escribe_var(&v, false, |g| g.exp(&e)); self.revisa()
            }
            "poner" => { self.id(n.nom('i').unwrap()); self.f().i32(0); self.exp(&ex(&e)); self.f().call("$pon"); self.revisa() }
            "mostrar" | "ocultar" | "vaciar" => { self.id(n.nom('i').unwrap()); self.f().i32(match n.id { "ocultar" => 0, "mostrar" => 1, _ => 2 }); self.f().call("ve") }
            "tema" => { let t = vars(n); self.f().i32(0); self.f().i32(15); self.literal(&t); self.f().call("$pon") }
            id if MUEVE.contains(&id) => {
                self.mueve = true;
                self.id(n.nom('i').unwrap()); self.f().i32(16);
                let px = n.nom('m').map_or(String::new(), |m| m.trim_end_matches(|c: char| !c.is_ascii_digit()).to_string());
                self.literal(&format!("{id} {px} ")); self.exp(&e.unwrap_or(Ex::Num("0.5".into()))); self.f().call("une"); self.f().call("$pon"); self.revisa()
            }
            "decir" | "alerta" => { self.f().i32((n.id == "alerta") as i64); self.exp(&ex(&e)); self.f().call("$di"); self.revisa() }
            "llamar" => if let Some(V::Exp(x)) = n.get('x') {
                // una función que dibuja lo hace donde la llaman
                let p = padre.or(self.f().caja).filter(|_| matches!(x, Ex::Llama(f, ..) if self.pintan.contains(f)));
                if let Some(p) = p { let f = self.f(); f.lee(p); f.i32(3); f.call("ve"); }
                self.exp(x); self.f().op(0x1a);
                if let Some(p) = p { let f = self.f(); f.lee(p); f.i32(4); f.call("ve"); }
                self.revisa()
            },
            "responder" => {
                if let Some(k) = n.nom('k').and_then(|k| k.parse().ok()) {
                    if self.servidor { self.f().i32(k); self.f().call("estado"); } else { self.no("El estado de una respuesta solo existe en el servidor.", "A response status only exists on the server."); }
                }
                if self.f().en_final { self.no("Responder dentro de un bloque con finalmente todavía no se puede.", "Responding inside a block with finally is not possible yet."); }
                if self.f().tarde { self.hila(10, &e.clone().unwrap_or(Ex::Lista(vec![]))); self.f().op(0x1a); self.revisa(); self.f().op(0x0f); return; }
                match &e { Some(x) => self.exp(x), None => self.f().i64(NADA) }
                self.f().op(0x0f)
            }
            "romper" | "continuar" => {
                if self.f().en_final { self.no("Esto todavía no se puede dentro de un bloque con finalmente.", "This is not possible yet inside a block with finally."); }
                if let Some((r, c)) = self.f().vueltas.last().copied() { self.f().salta(if n.id == "romper" { r } else { c }, false) }
            }
            "si" => {
                let mut ramas: Vec<&Nodo> = n.hijos.iter().filter(|x| x.b() == B::Rama).collect();
                ramas.insert(0, n);
                let mut abiertos = 0;
                for r in ramas {
                    if let Some(x) = r.exp() {
                        if r.lin > 0 { self.lin = r.lin; }
                        let x = x.clone();
                        self.exp(&x); self.revisa(); self.f().call("cierto"); self.f().abre(SI, VACIO); abiertos += 1;
                        if let Some(s) = sen { self.nodo(s, None, false); }
                        self.dentro(&r.hijos);
                        self.f().op(0x05);
                    } else { self.dentro(&r.hijos); }
                }
                for _ in 0..abiertos { self.f().cierra(); }
            }
            "mientras" | "repetir" | "paracada" => {
                let f = self.f();
                let (i, t, l) = (f.nueva(I), f.nueva(I), f.nueva(L));
                if n.id != "mientras" {
                    self.exp(&ex(&e));
                    if n.id == "repetir" { self.f().call("veces") } else { self.f().n(0x22, l); self.f().call("largo") }
                    self.f().pon(t); self.f().i32(0); self.f().pon(i); self.revisa();
                }
                self.f().abre(BLOQUE, VACIO); let fin = self.f().prof;
                self.f().abre(BUCLE, VACIO); let otra = self.f().prof;
                if n.id == "mientras" { self.exp(&ex(&e)); self.revisa(); let f = self.f(); f.call("cierto"); f.op(0x45); f.salta(fin, true); }
                else { let f = self.f(); f.lee(i); f.lee(t); f.op(0x4e); f.salta(fin, true); }
                self.f().abre(BLOQUE, VACIO); let sigue = self.f().prof;
                self.f().vueltas.push((fin, sigue));
                self.f().amb.push(HashMap::new());
                if n.id == "paracada" { let f = self.f(); f.lee(l); f.lee(i); f.call("elem"); let x = f.nueva(L); f.pon(x); f.amb.last_mut().unwrap().insert(v, Donde::Local(x)); }
                self.cuerpo(&n.hijos, None, false);
                self.f().amb.pop();
                self.f().vueltas.pop();
                self.f().cierra();
                self.lin = n.lin;
                self.f().call("vuelta"); self.revisa();
                let f = self.f(); f.lee(i); f.i32(1); f.op(0x6a); f.pon(i); f.salta(otra, false);
                f.cierra(); f.cierra();
            }
            "intentar" => {
                let rama = |x: &str| n.hijos.iter().find(|h| h.id == x);
                let (cap, fin) = (rama("capturar"), rama("finalmente"));
                let (antes, final_antes) = (self.f().salida, self.f().en_final);
                if fin.is_some() { self.f().en_final = true; }
                self.f().abre(BLOQUE, VACIO); let todo = self.f().prof;
                self.f().abre(BLOQUE, VACIO);
                self.f().salida = self.f().prof;
                self.dentro(&n.hijos);
                self.f().salta(todo, false);
                self.f().cierra();
                self.f().salida = todo;
                self.f().call("olvida");
                let c = self.f().nueva(I); self.f().pon(c);
                if let Some(cap) = cap {
                    self.f().amb.push(HashMap::new());
                    if let Some(x) = cap.nom('v') {
                        let m = if self.en == 0 { ["Se esperaba un número.", "No se puede dividir entre cero.", "Se esperaba una lista.", "No se le puede añadir eso.", "La repetición no termina."] } else { ["A number was expected.", "Cannot divide by zero.", "A list was expected.", "That cannot be added.", "The loop never ends."] };
                        let l = self.f().nueva(L);
                        for (k, t) in m.iter().enumerate() { self.f().lee(c); self.f().i32(k as i64 + 1); self.f().op(0x46); self.f().abre(SI, VACIO); self.literal(t); self.f().pon(l); self.f().cierra(); }
                        if afuera() > BASICAS { let f = self.f(); f.lee(c); f.i32(6); f.op(0x46); f.abre(SI, VACIO); f.call("motivo"); f.pon(l); f.cierra(); self.aviso_de(7, if self.en == 0 { "No existe ese dato." } else { "There is no such field." }, c, l); self.aviso_de(8, if self.en == 0 { "Las medidas de estas matrices no cuadran." } else { "These matrix sizes do not match." }, c, l); }
                        self.f().amb.last_mut().unwrap().insert(x.into(), Donde::Local(l));
                    }
                    self.cuerpo(&cap.hijos, None, false);
                    self.f().amb.pop();
                }
                self.f().cierra();
                self.f().salida = antes;
                self.f().en_final = final_antes;
                if let Some(fin) = fin {
                    self.f().call("olvida"); self.f().pon(c);
                    self.dentro(&fin.hijos);
                    self.f().lee(c); self.f().call("recuerda");
                }
                self.revisa();
            }
            "funcion" | "compartir" | "ruta" => {
                let mut ps: Vec<String> = match n.get('n') { Some(V::Noms(x)) => x.clone(), _ => vec![] };
                let camino = match n.get('t') { Some(V::Exp(Ex::Txt(t))) => t.clone(), _ => String::new() };
                if n.id == "ruta" { ps.push("cuerpo".into()); ps.extend(camino.split('/').filter_map(|p| p.strip_prefix(':')).map(String::from)); }
                let amb: HashMap<String, Donde> = ps.iter().enumerate().map(|(i, p)| (p.clone(), Donde::Local(i as u64))).collect();
                // una función solo ve lo suyo y lo de arriba del programa
                let pila = std::mem::take(&mut self.pila);
                let mut f = Fun { params: ps.len(), amb: vec![amb, HashMap::new()], ..Fun::default() };
                f.abre(BLOQUE, VACIO);
                f.salida = f.prof;
                f.rpc = n.id == "compartir";
                if n.id == "ruta" { f.amb[0].insert("body".into(), Donde::Local(0)); }
                self.pila.push(f);
                if let Some(s) = sen { self.nodo(s, None, false); }
                self.cuerpo(&n.hijos, None, false);
                self.f().cierra(); self.f().i64(NADA);
                let f = self.pila.pop().unwrap();
                self.pila = pila;
                let hecha = (vec![L; ps.len()], vec![L], f.loc, f.c);
                let k = if n.id == "ruta" { self.hechas.push(hecha); (afuera() + 3 + self.hechas.len() - 1) as u64 } else { let k = self.funcs[n.nom('f').unwrap()].0; self.hechas[k as usize - afuera() - 3] = hecha; k };
                if n.id != "funcion" {
                    // desde fuera se entra con una lista de datos y se sale con JSON
                    let mut f = Fun { params: 1, ..Fun::default() };
                    for i in 0..ps.len() { f.lee(0); f.i32(i as i64); f.call("elem"); }
                    f.n(0x10, k); f.call("a_json");
                    self.hechas.push((vec![L], vec![L], f.loc, f.c));
                    let s = if n.id == "ruta" { format!("r:{}", self.rutas.len()) } else { format!("s:{}", n.nom('f').unwrap()) };
                    if n.id == "ruta" { self.rutas.push((n.nom('w').unwrap_or("get").to_uppercase(), camino, s.clone())); }
                    self.salidas.push((s, (afuera() + 3 + self.hechas.len() - 1) as u64));
                }
            }
            "tocar" | "escribir" | "cambio" | "pasar" | "enviar" | "segundos" | "minutos" | "horas" => {
                let l = self.lin;
                let (k, c) = self.aparte(sen, &n.hijos);
                self.lin = l;
                let ev = ["tocar", "escribir", "cambio", "pasar", "enviar"].iter().position(|x| *x == n.id);
                if let Some(ev) = ev {
                    match n.nom('i') { Some(i) => self.id(i), None => { let p = padre.or(self.f().caja).unwrap_or(0); self.f().lee(p) } }
                    self.f().i32(ev as i64); self.f().i32(k as i64); self.entorno(&c); self.f().call("oye");
                } else {
                    let m = match n.id { "segundos" => "1000", "minutos" => "60000", _ => "3600000" };
                    self.exp(&Ex::Bin(Op::Por, ex(&e).into(), Ex::Num(m.into()).into())); self.f().call("veces"); self.f().i32(k as i64); self.entorno(&c); self.f().call("cada"); self.revisa();
                }
            }
            id if ELEMENTOS.contains(&id) => {
                let h = self.f().nueva(I);
                self.f().i32(ELEMENTOS.iter().position(|x| *x == id).map_or(0, |i| (i + (i > 5) as usize) as i64));
                match padre.or(self.f().caja) { Some(p) => self.f().lee(p), None => self.f().i32(0) }
                self.f().call("crea"); self.f().pon(h);
                let mut g = n.nom('i').and_then(|i| self.ids.get(i).copied());
                let prop = match id { "entrada" => 1, "imagen" => 2, _ => 0 };
                if let Some(e) = &e {
                    let m = if arriba && self.principal() && self.f().amb[1..].iter().all(|a| a.is_empty()) { self.mascara(e).unwrap_or(0) } else { 0 };
                    if m != 0 {
                        let k = g.unwrap_or_else(|| { self.ocultos += 1; self.ids.len() as u64 + self.ocultos });
                        g = Some(k);
                        self.vivos.push((k, prop, e.clone(), m));
                    }
                }
                if let (Some(V::Exp(p)), Some(V::Exp(q))) = (n.get('p'), n.get('q')) { let t = Ex::Bin(Op::Mas, Ex::Bin(Op::Mas, p.clone().into(), Ex::Txt(" ".into()).into()).into(), q.clone().into()); self.f().lee(h); self.f().i32(18); self.exp(&t); self.f().call("$pon"); self.revisa(); }
                if let Some(k) = g { self.f().lee(h); self.f().n(0x24, k); }
                if let Some(e) = &e { self.f().lee(h); self.f().i32(prop); self.exp(e); self.f().call("$pon"); self.revisa(); }
                self.cuerpo_elemento(&n.hijos, h, arriba, GRUPOS.contains(&id));
            }
            id if ESTILOS.contains(&id) => {
                let q = match id { "fondo" => 3, "color" => 4, "redondas" | "radio" => 5, "ancho" => 6, "alto" => 7, "tamano" => 8, "margen" => 9, "centrado" => 11, "sombra" => 12, "negrita" => 13, _ => 10 };
                let t = match n.nom('c').or(n.nom('m')) { Some(c) => tinte(c), None => match id { "centrado" => "center", "sombra" => "0 8px 24px #0003", "negrita" => "700", _ => "999px" }.into() };
                match n.nom('i') { Some(i) => self.id(i), None => { let p = padre.or(self.f().caja).unwrap_or(0); self.f().lee(p) } }
                self.f().i32(q); self.literal(&t); self.f().call("$pon");
                if let Some(g) = n.nom('g') {
                    match n.nom('i') { Some(i) => self.id(i), None => { let p = padre.or(self.f().caja).unwrap_or(0); self.f().lee(p) } }
                    self.f().i32(14); self.literal(&format!("linear-gradient(135deg,{t},{})", tinte(g))); self.f().call("$pon");
                }
            }
            "usar" => {}
            "probar" if self.pruebas => {
                let pila = std::mem::take(&mut self.pila);
                let mut f = Fun { params: 1, amb: vec![HashMap::new(), HashMap::new()], ..Fun::default() };
                f.abre(BLOQUE, VACIO); f.salida = f.prof;
                self.pila.push(f);
                self.cuerpo(&n.hijos, None, false);
                self.f().cierra(); self.literal("");
                let f = self.pila.pop().unwrap();
                self.pila = pila;
                self.hechas.push((vec![L], vec![L], f.loc, f.c));
                self.salidas.push((format!("p:{}", n.lin), (afuera() + 3 + self.hechas.len() - 1) as u64));
            }
            "probar" => {}
            "comprobar" => {
                let x = ex(&e);
                let dice = escribe(&x, self.en);
                self.exp(&x); self.revisa(); let f = self.f(); f.call("cierto"); f.op(0x45); f.abre(SI, VACIO);
                self.literal(&if self.en == 0 { format!("No se cumple: {dice}") } else { format!("Not true: {dice}") });
                if let Ex::Bin(op, a, _) = &x { if ![Op::Y, Op::O].contains(op) {
                    self.literal(if self.en == 0 { "\nDio: " } else { "\nGot: " }); self.f().call("une"); self.exp(a); self.f().call("une");
                } }
                self.f().call("lanza"); self.f().cierra(); self.revisa()
            }
            "puente" => {}
            "lanza" => {
                let x = ex(&e);
                let q = match n.nom('f') { Some(f) => (6, Ex::Lista(vec![Ex::Txt(f.into()), x])), None => (7, Ex::Lista(vec![x])) };
                let v = n.nom('v').unwrap().to_string();
                self.escribe_var(&v, true, |g| { g.hila(q.0, &q.1); g.f().call("de_json") }); self.revisa()
            }
            "recibe" => {
                self.hila(8, &Ex::Lista(vec![Ex::Var(n.nom('f').unwrap().into(), 0)]));
                match n.nom('v') { Some(v) => { let v = v.to_string(); let t = self.f().nueva(L); self.f().call("de_json"); self.f().pon(t); self.revisa(); self.escribe_var(&v, true, |g| g.f().lee(t)) } None => { self.f().op(0x1a); self.revisa() } }
            }
            "entrenar" => self.no("Entrenar corre en tu computadora, no en una página: luxion archivo.lux", "Training runs on your computer, not on a page: luxion file.lux"),
            _ => self.no("Esta instrucción todavía no se puede ejecutar en esta versión.", "This instruction cannot run in this version yet."),
        }
    }
    fn aviso_de(&mut self, k: i64, t: &str, c: u64, l: u64) { let f = self.f(); f.lee(c); f.i32(k); f.op(0x46); f.abre(SI, VACIO); self.literal(t); self.f().pon(l); self.f().cierra(); }
    fn cuerpo_elemento(&mut self, v: &[Nodo], h: u64, arriba: bool, es_caja: bool) {
        if es_caja {
            // una caja agrupa: lo de adentro se dibuja ahí mismo
            let antes = self.f().caja.replace(h);
            self.f().amb.push(HashMap::new());
            for n in v { if n.b() != B::Rama { self.nodo(n, Some(h), arriba); } }
            self.f().amb.pop();
            self.f().caja = antes;
            return;
        }
        const EN_ELEMENTO: [&str; 5] = ["tocar", "escribir", "cambio", "pasar", "enviar"];
        // en un botón, las acciones sueltas son lo que hace al tocarlo
        let suelta = |n: &Nodo| !EN_ELEMENTO.contains(&n.id) && !ELEMENTOS.contains(&n.id) && !ESTILOS.contains(&n.id) && !["", "#", "engpu"].contains(&n.id);
        let acciones: Vec<Nodo> = v.iter().filter(|n| suelta(n)).cloned().collect();
        for n in v.iter().filter(|n| !suelta(n)) { self.nodo(n, Some(h), arriba); }
        if !acciones.is_empty() {
            let (k, c) = self.aparte(None, &acciones);
            self.f().lee(h); self.f().i32(0); self.f().i32(k as i64); self.entorno(&c); self.f().call("oye");
        }
    }
}

/// Parte "Hola {x}" en texto fijo (Ok) y nombres (Err), y resuelve los escapes.
pub fn partes(s: &str) -> Vec<Result<String, String>> {
    let c: Vec<char> = s.chars().collect();
    let (mut v, mut t, mut i) = (vec![], String::new(), 0);
    while i < c.len() {
        if c[i] == '\\' && i + 1 < c.len() { t.push(if c[i + 1] == 'n' { '\n' } else { c[i + 1] }); i += 2; continue; }
        if c[i] == '{' {
            if let Some(d) = c[i..].iter().position(|x| *x == '}') {
                let n: String = c[i + 1..i + d].iter().collect();
                if !n.is_empty() && n.chars().all(|x| x.is_alphanumeric() || x == '_') {
                    if !t.is_empty() { v.push(Ok(std::mem::take(&mut t))); }
                    v.push(Err(n)); i += d + 1; continue;
                }
            }
        }
        t.push(c[i]); i += 1;
    }
    if !t.is_empty() { v.push(Ok(t)); }
    v
}

/// Las variables de un tema, con su color principal si lo pidieron.
pub fn vars(n: &Nodo) -> String { let t = tema(&crate::lexico::plano(n.nom('w').unwrap_or(""))).unwrap_or(""); n.nom('c').map_or(t.into(), |c| format!("{t};--a:{}", tinte(c))) }

pub fn base64(b: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    b.chunks(3).flat_map(|c| {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        (0..4).map(move |i| if i <= c.len() { A[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' })
    }).collect()
}

pub static ESTILO: &str = include_str!("pagina.css");

/// Una página completa en un archivo, que abre con doble clic.
/// `puentes`: WASM de los lpm-puente, ya compilados. `extra`: lo que agrega `luxion vivo`.
pub fn pagina(titulo: &str, p: &Programa, idioma: usize, remoto: bool, puentes: &[Vec<u8>], extra: &str) -> String {
    // el puente viaja sin comentarios ni sangría, y sin la parte que este programa no usa
    let corto = |s: &str| s.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with("//")).collect::<Vec<_>>().join("\n");
    let sin = |s: String, q: &str| { let (a, r) = s.split_once(&format!("/*{q}*/")).unwrap(); a.to_string() + r.split_once(&format!("/*fin {q}*/")).unwrap().1 };
    let mut puente = PUENTE.to_string();
    if !p.datos { puente = sin(puente, "datos"); }
    if !p.mueve { puente = sin(puente, "mueve"); }
    if !p.elementos.contains(&"lienzo") && !p.juega { puente = sin(puente, "juego"); } else { puente = JUEGO.to_string() + &puente; }
    if p.hilos { puente = HILO.to_string() + &puente; } else { puente = sin(puente, "hilos"); }
    if !p.suena { puente = sin(puente, "suena"); }
    if !p.elementos.contains(&"foto") { puente = sin(puente, "foto"); }
    if !remoto { puente = sin(puente, "vivo"); }
    let puente = corto(&puente);
    let sobra: Vec<&str> = [("entrada", ".lux-input"), ("imagen", ".lux-img"), ("caja", ".lux-div"), ("fila", "lux-fila"), ("rejilla", "lux-rejilla"), ("foto", ".lux-label"), ("lienzo", ".lux-canvas")].iter().filter(|x| !p.elementos.contains(&x.0)).map(|x| x.1).collect();
    let estilo: String = ESTILO.lines().filter(|l| !sobra.iter().any(|s| l.starts_with(s))).collect();
    let t: String = titulo.chars().map(|c| match c { '<' => "&lt;".into(), '&' => "&amp;".into(), c => c.to_string() }).collect();
    format!("<!DOCTYPE html>\n<html lang=\"{}\"><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\n<title>{t}</title>\n<style>{}</style>\n<body class=\"lux\"><script>\n{puente}\n{{const b=s=>Uint8Array.from(atob(s),c=>c.charCodeAt(0));\nPromise.all([new Response(new Blob([b(\"{}\")]).stream().pipeThrough(new DecompressionStream(\"gzip\"))).arrayBuffer(),...[{}].map(x=>WebAssembly.instantiate(b(x),{{}}))]).then(([m,...v])=>\nluxion(document.body,m,b(\"{}\"),{{es:{},remoto:{remoto},puente:Object.assign({{}},...v.map(x=>x.instance.exports))}}))}}\n{extra}</script></body></html>\n",
        ["es", "en"][idioma], estilo, base64(if p.datos { MOTOR_DATOS_GZ } else { MOTOR_GZ }), puentes.iter().map(|x| format!("\"{}\"", base64(x))).collect::<Vec<_>>().join(","), base64(&p.wasm), idioma == 0)
}
