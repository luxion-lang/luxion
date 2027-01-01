//! Expresiones: 2 + 3, "hola {x}", edad mayor que 17 y activo, saludar con $a y $b
use crate::{lexico::{plano, Tok, T}, Msg};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Op { O, Y, Es, NoEs, Mayor, Menor, MayorI, MenorI, Contiene, Mas, Menos, Por, Entre, Resto }

#[derive(Clone, Debug, PartialEq)]
pub enum Ex {
    Num(String),
    Txt(String),
    Bool(bool),
    Id(String, usize),
    Var(String, usize),
    Lista(Vec<Ex>),
    Bin(Op, Box<Ex>, Box<Ex>),
    No(Box<Ex>),
    Neg(Box<Ex>),
    Llama(String, usize, Vec<Ex>),
    /// titulo de tarea
    Campo(String, Box<Ex>),
}

/// Lo largo va antes que lo corto. La primera de cada operador es la forma oficial.
const COMPARA: [(&str, Op); 40] = [
    ("contiene", Op::Contiene), ("contains", Op::Contiene),
    ("no es igual a", Op::NoEs), ("no es igual", Op::NoEs), ("es diferente de", Op::NoEs), ("diferente de", Op::NoEs),
    ("es mayor o igual que", Op::MayorI), ("es mayor o igual a", Op::MayorI), ("mayor o igual que", Op::MayorI), ("mayor o igual a", Op::MayorI), ("mayor o igual", Op::MayorI),
    ("es menor o igual que", Op::MenorI), ("es menor o igual a", Op::MenorI), ("menor o igual que", Op::MenorI), ("menor o igual a", Op::MenorI), ("menor o igual", Op::MenorI),
    ("es mayor que", Op::Mayor), ("mayor que", Op::Mayor), ("mayor a", Op::Mayor), ("mayor", Op::Mayor),
    ("es menor que", Op::Menor), ("menor que", Op::Menor), ("menor a", Op::Menor), ("menor", Op::Menor),
    ("es igual a", Op::Es), ("es igual", Op::Es), ("no es", Op::NoEs), ("es", Op::Es),
    ("is not equal to", Op::NoEs), ("is equal to", Op::Es), ("is not", Op::NoEs),
    ("is greater than or equal to", Op::MayorI), ("is less than or equal to", Op::MenorI),
    ("is at least", Op::MayorI), ("is at most", Op::MenorI),
    ("is greater than", Op::Mayor), ("greater than", Op::Mayor), ("is less than", Op::Menor), ("less than", Op::Menor), ("is", Op::Es),
];

pub type Fallo = (usize, Msg); // índice de la pieza y qué pasó

pub struct Lector<'a> { pub k: &'a [Tok], pub i: usize }

impl<'a> Lector<'a> {
    fn pal(&self, j: usize) -> Option<String> { match self.k.get(j).map(|t| &t.t) { Some(T::Pal(w)) => Some(plano(w)), _ => None } }
    fn es(&self, op: &[&str]) -> bool { self.pal(self.i).map_or(false, |w| op.contains(&w.as_str())) }
    fn sim(&mut self, s: &str) -> bool { if matches!(self.k.get(self.i), Some(Tok { t: T::Sim(x), .. }) if *x == s) { self.i += 1; true } else { false } }
    fn exige(&mut self, s: &'static str) -> Result<(), Fallo> {
        if self.sim(s) { Ok(()) } else { Err((self.i, Msg::new(format!("Aquí falta {s}"), format!("Missing {s} here")))) }
    }
    pub fn expr(&mut self) -> Result<Ex, Fallo> {
        let mut a = self.ye()?;
        while self.es(&["o", "or"]) { self.i += 1; a = Ex::Bin(Op::O, a.into(), self.ye()?.into()); }
        Ok(a)
    }
    fn ye(&mut self) -> Result<Ex, Fallo> {
        let mut a = self.no()?;
        while self.es(&["y", "and"]) { self.i += 1; a = Ex::Bin(Op::Y, a.into(), self.no()?.into()); }
        Ok(a)
    }
    fn no(&mut self) -> Result<Ex, Fallo> {
        if self.es(&["no", "not"]) && self.i + 1 < self.k.len() { self.i += 1; return Ok(Ex::No(self.no()?.into())); }
        let a = self.suma()?;
        if self.es(&["no", "not"]) && matches!(self.pal(self.i + 1).as_deref(), Some("contiene" | "contains" | "contain")) { self.i += 2; return Ok(Ex::No(Ex::Bin(Op::Contiene, a.into(), self.suma()?.into()).into())); }
        if let Some(op) = self.compara() { return Ok(Ex::Bin(op, a.into(), self.suma()?.into())); }
        Ok(a)
    }
    fn compara(&mut self) -> Option<Op> {
        for (s, op) in [("==", Op::Es), ("!=", Op::NoEs), (">=", Op::MayorI), ("<=", Op::MenorI), (">", Op::Mayor), ("<", Op::Menor)] {
            if self.sim(s) { return Some(op); }
        }
        for (frase, op) in COMPARA {
            let n = frase.split(' ').count();
            if frase.split(' ').enumerate().all(|(d, w)| self.pal(self.i + d).as_deref() == Some(w)) && self.i + n < self.k.len() { self.i += n; return Some(op); }
        }
        None
    }
    fn suma(&mut self) -> Result<Ex, Fallo> {
        let mut a = self.mult()?;
        loop {
            let op = if self.sim("+") { Op::Mas } else if self.sim("-") { Op::Menos } else { return Ok(a) };
            a = Ex::Bin(op, a.into(), self.mult()?.into());
        }
    }
    fn mult(&mut self) -> Result<Ex, Fallo> {
        let mut a = self.base()?;
        loop {
            let op = if self.sim("*") { Op::Por } else if self.sim("/") { Op::Entre } else if self.sim("%") { Op::Resto } else { return Ok(a) };
            a = Ex::Bin(op, a.into(), self.base()?.into());
        }
    }
    fn lista(&mut self, fin: &'static str) -> Result<Vec<Ex>, Fallo> {
        let mut v = vec![];
        if self.sim(fin) { return Ok(v); }
        loop { v.push(self.expr()?); if !self.sim(",") { self.exige(fin)?; return Ok(v); } }
    }
    fn base(&mut self) -> Result<Ex, Fallo> {
        let falta = || Msg::new("Aquí falta un valor.", "A value is missing here.");
        let Some(k) = self.k.get(self.i) else { return Err((self.i, falta())) };
        let (t, col) = (k.t.clone(), k.col);
        self.i += 1;
        Ok(match t {
            T::Num(n) => Ex::Num(n),
            T::Txt(s) => Ex::Txt(s),
            T::Id(s) => Ex::Id(s, col),
            T::Sim("-") => Ex::Neg(self.base()?.into()),
            T::Sim("(") => { let e = self.expr()?; self.exige(")")?; e }
            T::Sim("[") => Ex::Lista(self.lista("]")?),
            T::Pal(w) => match plano(&w).as_str() {
                "verdadero" | "true" => Ex::Bool(true),
                "falso" | "false" => Ex::Bool(false),
                _ if matches!(self.k.get(self.i), Some(p) if p.t == T::Sim("(") && p.col == col + w.chars().count()) => { self.i += 1; Ex::Llama(w, col, self.lista(")")?) }
                "elemento" | "item" if matches!(self.k.get(self.i).map(|t| &t.t), Some(T::Num(_) | T::Pal(_) | T::Id(_))) && matches!(self.pal(self.i + 1).as_deref(), Some("de" | "of")) => {
                    let n = match &self.k[self.i].t { T::Num(n) => Ex::Num(n.clone()), T::Id(i) => Ex::Id(i.clone(), self.k[self.i].col), T::Pal(v) => Ex::Var(v.clone(), self.k[self.i].col), _ => unreachable!() };
                    self.i += 2;
                    Ex::Llama(w, col, vec![n, self.base()?])
                }
                "elemento" | "item" if self.k.get(self.i).is_some_and(|t| t.t == T::Sim("(")) => {
                    let n = self.base()?;
                    if !self.es(&["de", "of"]) { return Err((self.i, Msg::new("Falta decir de qué lista.", "Say which list it is from."))); }
                    self.i += 1;
                    Ex::Llama(w, col, vec![n, self.base()?])
                }
                "tecla" | "key_down" if matches!(self.k.get(self.i).map(|t| &t.t), Some(T::Txt(_))) => Ex::Llama(w, col, vec![self.base()?]),
                "pedir" | "request" if matches!(self.k.get(self.i).map(|t| &t.t), Some(T::Txt(_) | T::Pal(_))) && !self.es(&["con", "with", "es", "is", "y", "and", "o", "or"]) => {
                    let mut v = vec![self.base()?];
                    if self.es(&["con", "with"]) { self.i += 1; v.push(self.suma()?); }
                    if self.es(&["usando", "using"]) { self.i += 1; if v.len() == 1 { v.push(Ex::Txt(String::new())); } v.push(self.suma()?); }
                    Ex::Llama(w, col, v)
                }
                _ if self.es(&["con", "with"]) => {
                    self.i += 1;
                    let mut v = vec![self.suma()?];
                    // la "y" anuncia el último dato: "con a, b y c"
                    while self.sim(",") { v.push(self.suma()?); }
                    if self.es(&["y", "and"]) { self.i += 1; v.push(self.suma()?); }
                    Ex::Llama(w, col, v)
                }
                _ if self.es(&["de", "of"]) && matches!(self.k.get(self.i + 1).map(|t| &t.t), Some(T::Pal(_) | T::Txt(_) | T::Id(_) | T::Num(_) | T::Sim("(" | "[" | "-"))) => { self.i += 1; Ex::Campo(w, self.base()?.into()) }
                _ => Ex::Var(w, col),
            },
            _ => { self.i -= 1; return Err((self.i, falta())) }
        })
    }
}

fn nivel(e: &Ex) -> u8 {
    match e {
        Ex::Bin(Op::O, ..) => 1, Ex::Bin(Op::Y, ..) => 2, Ex::No(_) => 3,
        Ex::Bin(Op::Mas | Op::Menos, ..) => 5, Ex::Bin(Op::Por | Op::Entre | Op::Resto, ..) => 6,
        Ex::Bin(..) => 4, Ex::Llama(_, _, a) if !a.is_empty() => 5, _ => 9,
    }
}

/// Escribe una expresión en el idioma pedido (0 español, 1 inglés).
pub fn escribe(e: &Ex, l: usize) -> String {
    let p = |x: &Ex, min: u8| if nivel(x) < min { format!("({})", escribe(x, l)) } else { escribe(x, l) };
    let w = |es: &str, en: &str| if l == 0 { es.to_string() } else { en.to_string() };
    match e {
        Ex::Num(n) => n.clone(),
        Ex::Txt(s) => format!("\"{s}\""),
        Ex::Bool(b) => if *b { w("verdadero", "true") } else { w("falso", "false") },
        Ex::Id(s, _) => format!("${s}"),
        Ex::Var(s, _) => s.clone(),
        Ex::Lista(v) => format!("[{}]", v.iter().map(|x| escribe(x, l)).collect::<Vec<_>>().join(", ")),
        Ex::No(x) => format!("{} {}", w("no", "not"), p(x, 3)),
        Ex::Neg(x) => format!("-{}", p(x, 9)),
        Ex::Campo(c, x) => format!("{c} {} {}", w("de", "of"), p(x, 9)),
        Ex::Llama(f, _, a) if a.len() == 2 && ["elemento", "item"].contains(&f.as_str()) && matches!(a[0], Ex::Num(_) | Ex::Id(..) | Ex::Var(..)) => format!("{} {} {} {}", w("elemento", "item"), escribe(&a[0], l), w("de", "of"), p(&a[1], 9)),
        Ex::Llama(f, _, a) if a.len() == 2 && ["elemento", "item"].contains(&f.as_str()) && matches!(a[0], Ex::Bin(..)) => format!("{} ({}) {} {}", w("elemento", "item"), escribe(&a[0], l), w("de", "of"), p(&a[1], 9)),
        Ex::Llama(f, _, a) if ["tecla", "key_down"].contains(&f.as_str()) && matches!(a[..], [Ex::Txt(_)]) => format!("{} {}", w("tecla", "key_down"), escribe(&a[0], l)),
        Ex::Llama(f, _, a) if ["pedir", "request"].contains(&f.as_str()) => {
            let mut r = format!("{} {}", w("pedir", "request"), p(&a[0], 9));
            if let Some(d) = a.get(1).filter(|d| **d != Ex::Txt(String::new())) { r += &format!(" {} {}", w("con", "with"), p(d, 5)); }
            if let Some(d) = a.get(2) { r += &format!(" {} {}", w("usando", "using"), p(d, 5)); }
            r
        }
        Ex::Llama(f, _, a) if a.is_empty() => format!("{f}()"),
        Ex::Llama(f, _, a) => {
            let a: Vec<String> = a.iter().map(|x| p(x, if matches!(x, Ex::Llama(..)) { 9 } else { 5 })).collect();
            let (u, r) = a.split_last().unwrap();
            if r.is_empty() { format!("{f} {} {u}", w("con", "with")) } else { format!("{f} {} {} {} {u}", w("con", "with"), r.join(", "), w("y", "and")) }
        }
        Ex::Bin(op, a, b) => {
            let n = nivel(e);
            let s = match op {
                Op::O => w("o", "or"), Op::Y => w("y", "and"), Op::Es => w("es", "is"), Op::NoEs => w("no es", "is not"),
                Op::Mayor => w("es mayor que", "is greater than"), Op::Menor => w("es menor que", "is less than"),
                Op::MayorI => w("es mayor o igual que", "is at least"), Op::MenorI => w("es menor o igual que", "is at most"),
                Op::Contiene => w("contiene", "contains"),
                Op::Mas => "+".into(), Op::Menos => "-".into(), Op::Por => "*".into(), Op::Entre => "/".into(), Op::Resto => "%".into(),
            };
            format!("{} {s} {}", p(a, if n == 4 { 5 } else { n }), p(b, n + 1))
        }
    }
}

/// ¿Es una suma con un texto escrito entre comillas? Entonces pega, no cuenta: "Van " + 3.
pub fn pega(e: &Ex) -> bool { match e { Ex::Txt(_) => true, Ex::Bin(Op::Mas, a, b) => pega(a) || pega(b), _ => false } }

/// Nombres dentro de "Hola {nombre}", con su posición en el texto.
pub fn huecos(s: &str) -> Vec<String> {
    let c: Vec<char> = s.chars().collect();
    let (mut v, mut i) = (vec![], 0);
    while i < c.len() {
        if c[i] == '\\' { i += 2; continue; }
        if c[i] == '{' {
            if let Some(d) = c[i..].iter().position(|x| *x == '}') {
                let n: String = c[i + 1..i + d].iter().collect();
                if !n.is_empty() && n.chars().all(|x| x.is_alphanumeric() || x == '_') { v.push(n); }
                i += d;
            }
        }
        i += 1;
    }
    v
}

/// `64 y 32`, escrito tal cual: una lista de números enteros.
pub fn enteros(e: &Ex) -> Option<Vec<usize>> {
    match e { Ex::Num(n) => Some(vec![n.parse().ok()?]), Ex::Bin(Op::Y, a, b) => { let mut v = enteros(a)?; v.extend(enteros(b)?); Some(v) } _ => None }
}
