//! De Luxion a GLSL: lo que va dentro de `en gpu`. Solo números, porque la GPU solo sabe de eso.
use crate::{expr::*, lexico::plano, parser::{Nodo, V}, tabla::*, Msg};
use std::collections::BTreeSet;

type R<T> = Result<T, Msg>;
fn no(es: &str, en: &str) -> Msg { Msg::new(es, en) }
/// ñ y acentos no existen en GLSL.
pub fn nombre(n: &str) -> String { let n = match n { "time" => "tiempo", "red" => "rojo", "green" => "verde", "blue" => "azul", n => n }; format!("v_{}", n.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_string() } else if c == '_' { "_0".into() } else { format!("_u{:x}", c as u32) }).collect::<String>()) }

pub struct Sombra<'a> { pub globales: &'a dyn Fn(&str) -> bool, pub locales: Vec<BTreeSet<String>>, pub usa: BTreeSet<String>, pub lin: usize }
impl Sombra<'_> {
    fn local(&self, n: &str) -> bool { self.locales.iter().any(|l| l.contains(n)) }
    pub fn exp(&mut self, e: &Ex) -> R<String> {
        Ok(match e {
            Ex::Num(n) => if n.contains('.') { n.clone() } else { format!("{n}.0") },
            Ex::Var(v, _) => { if !self.local(v) { if (self.globales)(v) { self.usa.insert(v.clone()); } else { return Err(Msg::new(format!("La GPU no conoce {v}."), format!("The GPU does not know {v}."))); } } nombre(v) }
            Ex::Neg(a) => format!("(-{})", self.exp(a)?),
            Ex::No(a) => format!("(!{})", self.cond(a)?),
            Ex::Bin(op, a, b) => match op {
                Op::Y | Op::O => format!("({} {} {})", self.cond(a)?, if *op == Op::Y { "&&" } else { "||" }, self.cond(b)?),
                Op::Resto => format!("mod({}, {})", self.exp(a)?, self.exp(b)?),
                Op::Contiene => return Err(no("La GPU solo trabaja con números.", "The GPU only works with numbers.")),
                _ => { let s = match op { Op::Mas => "+", Op::Menos => "-", Op::Por => "*", Op::Entre => "/", Op::Es => "==", Op::NoEs => "!=", Op::Mayor => ">", Op::Menor => "<", Op::MayorI => ">=", _ => "<=" }; format!("({} {s} {})", self.exp(a)?, self.exp(b)?) }
            },
            Ex::Campo(c, a) => { let a = self.exp(a)?; match plano(c).as_str() { "raiz" | "root" => format!("sqrt({a})"), "absoluto" | "absolute" => format!("abs({a})"), "entero" | "floor" => format!("floor({a})"), "redondeo" | "rounded" => format!("floor({a} + 0.5)"), "seno" | "sine" => format!("sin({a})"), "coseno" | "cosine" => format!("cos({a})"), "exponencial" | "exponential" => format!("exp({a})"), _ => return Err(Msg::new(format!("La GPU no sabe sacar {c}."), format!("The GPU cannot compute {c}."))) } }
            _ => return Err(no("La GPU solo trabaja con números: aquí no hay textos, listas ni funciones.", "The GPU only works with numbers: no text, lists or functions here.")),
        })
    }
    fn cond(&mut self, e: &Ex) -> R<String> { match e { Ex::Bool(b) => Ok(b.to_string()), Ex::No(_) | Ex::Bin(Op::Y | Op::O | Op::Es | Op::NoEs | Op::Mayor | Op::Menor | Op::MayorI | Op::MenorI, ..) => self.exp(e), _ => Ok(format!("({} != 0.0)", self.exp(e)?)) } }
    fn define(&mut self, v: &str, e: String, r: &mut String) {
        if ["rojo", "verde", "azul", "red", "green", "blue"].contains(&v) { self.locales[0].insert(v.into()); *r += &format!("{} = {e};\n", nombre(v)); }
        else { self.locales.last_mut().unwrap().insert(v.into()); *r += &format!("float {} = {e};\n", nombre(v)); }
    }
    pub fn cuerpo(&mut self, v: &[Nodo], r: &mut String) -> R<()> {
        for n in v {
            if n.lin > 0 { self.lin = n.lin; }
            let k = n.nom('v').unwrap_or("").to_string();
            let cambia = |s: &Self| if s.local(&k) { Ok(nombre(&k)) } else { Err(Msg::new(format!("La GPU no puede cambiar {k}: solo lo que se crea ahí adentro."), format!("The GPU cannot change {k}: only what is created in there."))) };
            match n.id {
                "" | "#" => {}
                "fijo" | "suma" | "variable" => { let e = match n.exp() { Some(e) => self.exp(e)?, None => "0.0".into() }; self.define(&k, e, r) }
                "nuevo" => { let e = self.exp(n.exp().unwrap())?; *r += &format!("{} = {e};\n", cambia(self)?) }
                "incrementar" | "decrementar" => { let e = match n.exp() { Some(e) => self.exp(e)?, None => "1.0".into() }; *r += &format!("{} {}= {e};\n", cambia(self)?, if n.id == "incrementar" { "+" } else { "-" }) }
                "si" => {
                    let s: Vec<Nodo> = match n.get('s') { Some(V::Sen(s)) => vec![(**s).clone()], _ => vec![] };
                    *r += &format!("if ({}) {{\n", self.cond(n.exp().unwrap())?);
                    self.dentro(if s.is_empty() { &n.hijos } else { &s }, r)?;
                    for h in n.hijos.iter().filter(|h| h.b() == B::Rama) { *r += &match h.exp() { Some(e) => format!("}} else if ({}) {{\n", self.cond(e)?), None => "} else {\n".into() }; self.dentro(&h.hijos, r)?; }
                    *r += "}\n";
                }
                "repetir" => { let Some(Ex::Num(k)) = n.exp() else { return Err(no("En la GPU, repetir necesita un número escrito, como repetir 20 veces.", "On the GPU, repeat needs a written number, like repeat 20 times.")) }; let k: u32 = k.parse().ok().filter(|k| *k <= 500).ok_or(no("En la GPU se puede repetir hasta 500 veces.", "The GPU can repeat up to 500 times."))?; let i = format!("i{}", self.locales.len()); *r += &format!("for (int {i} = 0; {i} < {k}; {i}++) {{\n"); self.dentro(&n.hijos, r)?; *r += "}\n"; }
                "romper" => *r += "break;\n",
                _ if n.b() == B::Rama => {}
                _ => return Err(no("Esto no se puede hacer en la GPU. Ahí caben cuentas, si y repetir.", "This cannot be done on the GPU. It takes math, if and repeat.")),
            }
        }
        Ok(())
    }
    fn dentro(&mut self, v: &[Nodo], r: &mut String) -> R<()> { self.locales.push(BTreeSet::new()); let x = self.cuerpo(v, r); self.locales.pop(); x }
    fn datos(&self) -> String { self.usa.iter().map(|u| format!("uniform float {};\n", nombre(u))).collect() }
}
const CABEZA: &str = "#version 300 es\nprecision highp float;\n";
type Hecho = Result<(String, Vec<String>), (usize, Msg)>;
/// Un programa que pinta: x y y van de 0 a 1, tiempo en segundos.
pub fn pinta(v: &[Nodo], globales: &dyn Fn(&str) -> bool) -> Hecho {
    let base: BTreeSet<String> = ["x", "y", "tiempo", "time"].iter().map(|s| s.to_string()).collect();
    let mut s = Sombra { globales, locales: vec![base, BTreeSet::new()], usa: BTreeSet::new(), lin: 1 };
    let mut r = String::new();
    s.cuerpo(v, &mut r).map_err(|m| (s.lin, m))?;
    Ok((format!("{CABEZA}uniform vec2 lados;\nuniform float v_tiempo;\n{}out vec4 color;\nvoid main() {{\nfloat v_x = gl_FragCoord.x / lados.x, v_y = 1.0 - gl_FragCoord.y / lados.y, v_rojo = 0.0, v_verde = 0.0, v_azul = 0.0;\n{r}color = vec4(v_rojo, v_verde, v_azul, 1.0);\n}}", s.datos()), s.usa.into_iter().collect()))
}
/// Una cuenta para cada valor de una lista.
pub fn cuenta(n: &str, e: &Ex, globales: &dyn Fn(&str) -> bool) -> Result<(String, Vec<String>), Msg> {
    let mut s = Sombra { globales, locales: vec![[n.to_string()].into()], usa: BTreeSet::new(), lin: 1 };
    let c = s.exp(e)?;
    Ok((format!("{CABEZA}uniform sampler2D entra;\n{}out vec4 sale;\nvoid main() {{\nfloat {} = texelFetch(entra, ivec2(gl_FragCoord.xy), 0).r;\nsale = vec4({c}, 0.0, 0.0, 1.0);\n}}", s.datos(), nombre(n)), s.usa.into_iter().collect()))
}
