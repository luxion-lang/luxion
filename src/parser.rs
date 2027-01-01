//! Parser: líneas → árbol. No conoce ninguna palabra: todas viven en tabla.rs.
use crate::{expr::*, fiebre, lexico::{self, plano, Tok, T}, tabla::*, Ctx, Msg};
use std::collections::HashSet;

#[derive(Clone, Debug, PartialEq)]
pub enum V { Nom(String), Exp(Ex), Id(String), Crudo(String), Noms(Vec<String>), Sen(Box<Nodo>) }

#[derive(Clone, Debug, PartialEq)]
pub struct Nodo {
    pub id: &'static str,
    /// idioma en que se escribió; None si la frase es igual en los dos
    pub l: Option<usize>,
    pub var: usize,
    pub opt: bool,
    pub s: Vec<(char, V)>,
    pub lin: usize,
    pub hijos: Vec<Nodo>,
    pub abierto: bool,
}

impl Nodo {
    pub fn nuevo(id: &'static str, var: usize, s: Vec<(char, V)>, lin: usize) -> Nodo {
        Nodo { id, l: None, var, opt: false, s, lin, hijos: vec![], abierto: false }
    }
    pub fn b(&self) -> B { TABLA.iter().find(|f| f.id == self.id).map_or(B::No, |f| f.b) }
    pub fn get(&self, c: char) -> Option<&V> { self.s.iter().find(|x| x.0 == c).map(|x| &x.1) }
    pub fn nom(&self, c: char) -> Option<&str> { match self.get(c) { Some(V::Nom(s) | V::Id(s) | V::Crudo(s)) => Some(s), _ => None } }
    pub fn exp(&self) -> Option<&Ex> { match self.get('e') { Some(V::Exp(e)) => Some(e), _ => None } }
}

pub struct Falla { pub i: usize, pub msg: Option<Msg>, pub palabras: usize }

/// Lee un hueco del tipo `c` a partir de la pieza `i`.
pub fn hueco(c: char, k: &[Tok], i: &mut usize, fs: &HashSet<String>) -> Result<V, Option<Msg>> {
    let t = k.get(*i).map(|x| x.t.clone());
    let r = match (c, t) {
        ('e' | 'x' | 'p' | 'q' | 'r' | 'h', _) => {
            let mut l = Lector { k, i: *i };
            let r = l.expr();
            match r {
                Ok(e) => {
                    if c == 'x' && !(matches!(&e, Ex::Llama(..)) || matches!(&e, Ex::Var(n, _) if fs.contains(n))) { return Err(None); }
                    *i = l.i;
                    return Ok(V::Exp(e));
                }
                Err((j, m)) => { *i = j; return Err(Some(m)); }
            }
        }
        ('n', _) => {
            let mut v = vec![];
            loop {
                match k.get(*i).map(|x| &x.t) { Some(T::Pal(w)) => v.push(w.clone()), _ => return Err(None) }
                *i += 1;
                match k.get(*i).map(|x| &x.t) {
                    Some(T::Sim(",")) => *i += 1,
                    Some(T::Pal(w)) if ["y", "and"].contains(&plano(w).as_str()) => *i += 1,
                    _ => return Ok(V::Noms(v)),
                }
            }
        }
        ('s', Some(_)) => {
            let mut n = casar(&k[*i..], fs).map_err(|f| { *i += f.i; f.msg })?;
            if n.b() != B::No && n.b() != B::Sangria { return Err(Some(Msg::new("Aquí solo cabe una instrucción sencilla. Usa un bloque con fin.", "Only a simple instruction fits here. Use a block with end."))); }
            n.lin = 0;
            *i = k.len();
            return Ok(V::Sen(n.into()));
        }
        ('v' | 'f' | 'w', Some(T::Pal(w))) => {
            if ["fin", "end", "sino", "else", "N", "no", "not"].contains(&w.as_str()) { return Err(None); }
            V::Nom(w)
        }
        ('i', Some(T::Id(s))) => V::Id(s),
        ('t', Some(T::Txt(s))) => V::Exp(Ex::Txt(s)),
        ('k', Some(T::Num(s))) | ('m', Some(T::Num(s) | T::Med(s))) | ('c' | 'g', Some(T::Col(s))) => V::Crudo(s),
        ('c' | 'g', Some(T::Pal(w))) => { let w = plano(&w); if COLORES.iter().any(|x| x.0 == w || x.1 == w) { V::Crudo(w) } else { return Err(Some(Msg::new(format!("No conozco el color {w}."), format!("Unknown color {w}.")))); } }
        _ => return Err(None),
    };
    *i += 1;
    Ok(r)
}

pub fn literal(p: &str, t: Option<&Tok>) -> bool {
    match t.map(|x| &x.t) {
        Some(T::Pal(w)) => if p == "N" { w == "N" } else { plano(w) == plano(p) },
        Some(T::Sim(s)) => *s == p,
        _ => false,
    }
}

fn prueba(p: &str, k: &[Tok], fs: &HashSet<String>) -> Result<(Vec<(char, V)>, bool), Falla> {
    let (mut i, mut s, mut opt, mut palabras) = (0, vec![], false, 0);
    for w in p.split(' ') {
        if let Some(o) = w.strip_prefix('[') {
            if literal(o.trim_end_matches(']'), k.get(i)) { i += 1; opt = true; }
        } else if w.starts_with('{') {
            let c = w.as_bytes()[1] as char;
            match hueco(c, k, &mut i, fs) { Ok(v) => s.push((c, v)), Err(msg) => return Err(Falla { i, msg, palabras }) }
        } else if literal(w, k.get(i)) { i += 1; palabras += 1; } else { return Err(Falla { i, msg: None, palabras }); }
    }
    if i < k.len() { Err(Falla { i, msg: None, palabras }) } else { Ok((s, opt)) }
}

/// Busca la frase de la tabla que calza exacto con la línea.
pub fn casar(k: &[Tok], fs: &HashSet<String>) -> Result<Nodo, Falla> {
    let mut peor = Falla { i: 0, msg: None, palabras: 0 };
    for f in TABLA { for l in 0..2 { for (var, p) in f.f[l].iter().enumerate() {
        let sin = |q: &str| q.split(' ').filter(|w| !w.starts_with('[')).collect::<Vec<_>>().join(" ");
        let comun = f.f[1 - l].contains(p) || (p.starts_with('[') && f.f[1 - l].iter().any(|q| sin(q) == sin(p)));
        if l == 1 && f.f[0].contains(p) { continue; }
        match prueba(p, k, fs) {
            Ok((s, opt)) => return Ok(Nodo { l: if comun { None } else { Some(l) }, opt, ..Nodo::nuevo(f.id, var, s, 0) }),
            Err(e) => if e.palabras > 0 && (e.i, e.msg.is_some()) > (peor.i, peor.msg.is_some()) { peor = e },
        }
    } } }
    Err(peor)
}

fn sangria(s: &str) -> usize { s.chars().take_while(|c| c.is_whitespace()).map(|c| if c == '\t' { 4 } else { 1 }).sum() }
fn vacia(s: &str) -> bool { s.trim().is_empty() }
fn comentario(s: &str) -> bool { let t = s.trim(); t.starts_with("//") || t.starts_with("# ") || t == "#" }

/// Nombre, datos y si está compartida, de cada función o ficha del archivo.
pub fn firmas(src: &str) -> Vec<(String, usize, &'static str)> {
    let fs = HashSet::new();
    src.lines().filter(|l| !comentario(l)).filter_map(|l| {
        let n = casar(&lexico::leer(l).ok()?, &fs).ok()?;
        if !["funcion", "compartir", "ficha", "viva"].contains(&n.id) { return None; }
        if n.id == "viva" { return Some((n.nom('v')?.to_string(), (n.var < 2) as usize, n.id)); }
        Some((n.nom('f')?.to_string(), match n.get('n') { Some(V::Noms(v)) => v.len(), _ => 0 }, n.id))
    }).collect()
}

struct Pila { raiz: Vec<Nodo>, p: Vec<Nodo> }
impl Pila {
    fn pon(&mut self, n: Nodo) { match self.p.last_mut() { Some(x) => x.hijos.push(n), None => self.raiz.push(n) } }
    fn cierra(&mut self) { if let Some(n) = self.p.pop() { self.pon(n) } }
    fn cierra_rama(&mut self) { if self.p.last().map_or(false, |n| n.b() == B::Rama) { self.cierra() } }
}

pub fn analiza(c: &mut Ctx) -> Vec<Nodo> {
    let lineas = c.lineas.clone();
    let mut p = Pila { raiz: vec![], p: vec![] };
    for (ix, cruda) in lineas.iter().enumerate() {
        let lin = ix + 1;
        if vacia(cruda) || comentario(cruda) {
            p.pon(Nodo::nuevo(if vacia(cruda) { "" } else { "#" }, 0, vec![('t', V::Crudo(cruda.trim().into()))], lin));
            continue;
        }
        let mas_adentro = lineas[ix + 1..].iter().find(|l| !vacia(l) && !comentario(l)).map_or(false, |l| sangria(l) > sangria(cruda));
        let mut linea = cruda.clone();
        let k = match lexico::leer(&linea) {
            Ok(k) => k,
            Err((col, len, m)) => {
                linea.push('"');
                match lexico::leer(&linea) {
                    Ok(k) if c.temp >= 0.3 => { c.nota(lin, cruda.trim(), linea.trim()); k }
                    otra => { let s = otra.ok().map(|_| linea.trim().to_string()); c.error(lin, col, len, m, s); continue; }
                }
            }
        };
        if k.is_empty() { continue; }
        let n = match casar(&k, &c.funcs) {
            Ok(n) => Some(n),
            Err(f) => fiebre::rescata(c, lin, &linea, &k, f),
        };
        let mut n = match n {
            Some(n) => n,
            // línea rota sin arreglo: si abría un bloque, lo respetamos para no inventar más errores
            None => { if mas_adentro { p.p.push(Nodo { lin, ..Nodo::nuevo("?", 0, vec![], lin) }) } continue; }
        };
        n.lin = lin;
        if let Some(l) = n.l { c.votos[l] += 1; }
        match n.b() {
            B::Fin => {
                p.cierra_rama();
                if p.p.is_empty() {
                    if c.temp >= 0.3 { c.nota(lin, cruda.trim(), ""); } else { c.error(lin, 0, 0, Msg::new("Este fin sobra: no hay ningún bloque abierto.", "This end is extra: no block is open."), None); }
                } else { p.cierra(); }
            }
            B::Rama => {
                p.cierra_rama();
                let padre = if n.id.starts_with("sino") { "si" } else { "intentar" };
                if p.p.last().map_or(false, |x| x.id == padre || x.id == "?") { n.abierto = true; p.p.push(n); }
                else { let q = c.palabra(padre); c.error(lin, 0, 0, Msg::new(format!("Esto solo va dentro de un bloque \"{q}\"."), format!("This only goes inside an \"{q}\" block.")), None); }
            }
            B::Si if n.get('s').is_none() => { n.abierto = true; p.p.push(n); }
            // boton "Sumar" => incrementar x: lo mismo que ponerlo abajo, con su fin
            B::Sangria if n.get('s').is_some() => {
                let mut n = n;
                let i = n.s.iter().position(|x| x.0 == 's').unwrap();
                if let V::Sen(mut s) = n.s.remove(i).1 { s.lin = n.lin; n.hijos.push(*s); }
                n.abierto = true; p.pon(n)
            }
            B::Sangria if mas_adentro => { n.abierto = true; p.p.push(n); }
            _ => p.pon(n),
        }
    }
    while let Some(n) = p.p.last() {
        if n.b() != B::Rama && n.id != "?" {
            let (lin, q) = (n.lin, c.palabra(n.id));
            if c.temp >= 0.3 { c.nota(lin, "", if c.idioma() == 0 { "fin" } else { "end" }); }
            else { c.error(lin, 0, 0, Msg::new(format!("El bloque \"{q}\" que empieza aquí no se cierra. Agrega fin al terminarlo."), format!("The \"{q}\" block that starts here is never closed. Add end after it.")), None); }
        }
        p.cierra();
    }
    p.raiz
}
