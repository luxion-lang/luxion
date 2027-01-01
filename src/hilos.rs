//! Hilos y esperas. Antes de compilar, `hilo`, `al mismo tiempo` y `esperar` se vuelven tres piezas chicas:
//! una función aparte, `lanza` (la echa a andar con copias de lo que usa) y `espera` (lo que sigue, después).
use crate::{expr::*, parser::{Nodo, V}, tabla::B};
use std::collections::BTreeSet;

type Nombres = BTreeSet<String>;
/// Cada nombre, función y $elemento que aparece en una expresión.
pub fn de(e: &Ex, var: &mut dyn FnMut(&str), llama: &mut dyn FnMut(&str)) {
    match e {
        Ex::Var(v, _) => var(v), Ex::Txt(s) => huecos(s).iter().for_each(|h| var(h)),
        Ex::Lista(v) => v.iter().for_each(|x| de(x, var, llama)),
        Ex::Llama(f, _, v) => { llama(f); v.iter().for_each(|x| de(x, var, llama)) }
        Ex::Bin(_, a, b) => { de(a, var, llama); de(b, var, llama) }
        Ex::No(a) | Ex::Neg(a) | Ex::Campo(_, a) => de(a, var, llama),
        _ => {}
    }
}
pub fn recorre(v: &[Nodo], f: &mut dyn FnMut(&Nodo)) { for n in v { f(n); if let Some(V::Sen(s)) = n.get('s') { recorre(std::slice::from_ref(s), f); } recorre(&n.hijos, f); } }
pub fn usa_ids(v: &[Nodo]) -> bool { fn id(e: &Ex) -> bool { match e { Ex::Id(..) => true, Ex::Lista(v) | Ex::Llama(_, _, v) => v.iter().any(id), Ex::Bin(_, a, b) => id(a) || id(b), Ex::No(a) | Ex::Neg(a) | Ex::Campo(_, a) => id(a), _ => false } } let mut r = false; recorre(v, &mut |n| for x in &n.s { if let V::Exp(e) = &x.1 { r |= id(e) } }); r }
/// (lo que lee o cambia, lo que define, lo que llama)
pub fn nombres(v: &[Nodo]) -> (Nombres, Nombres, Nombres) {
    let (mut u, mut d, mut l) = (Nombres::new(), Nombres::new(), Nombres::new());
    recorre(v, &mut |n| {
        for x in &n.s { match &x.1 { V::Exp(e) => de(e, &mut |v| { u.insert(v.into()); }, &mut |f| { l.insert(f.into()); }), V::Noms(v) => d.extend(v.iter().cloned()), _ => {} } }
        if let Some(v) = n.nom('v') { if ["fijo", "variable", "suma", "lista", "leer", "paracada", "capturar", "hilo", "espera", "viva", "todos"].contains(&n.id) { d.insert(v.into()); } else { u.insert(v.into()); } }
        if n.id == "espera" { if let Some(f) = n.nom('f') { u.insert(f.into()); } }
    });
    (u, d, l)
}
pub const ESPERAN: [&str; 3] = ["espera", "pausa", "juntos"];
pub fn hay(v: &[Nodo]) -> bool { let mut r = false; recorre(v, &mut |n| r |= n.id == "hilo" || ESPERAN.contains(&n.id)); r }
/// El programa ya sin `hilo`, `pausa` ni `juntos`: solo quedan `lanza` y `espera`.
pub fn baja(v: Vec<Nodo>, vivas: &[String]) -> Vec<Nodo> {
    if !hay(&v) { return v; }
    let mut todos = nombres(&v).1; todos.extend(vivas.iter().cloned());
    let mut b = Baja { todos, n: 0, f: vec![] };
    let r = b.cuerpo(v);
    b.f.extend(r); b.f
}
struct Baja { todos: Nombres, n: usize, f: Vec<Nodo> }
impl Baja {
    fn nuevo(&mut self) -> String { self.n += 1; format!("hilo_{}_", self.n) }
    fn hilo(&mut self, como: String, h: Vec<Nodo>, lin: usize) -> Nodo {
        let (u, d, _) = nombres(&h);
        let ps: Vec<String> = u.into_iter().filter(|x| self.todos.contains(x) && !d.contains(x)).collect();
        let f = self.nuevo();
        let mut n = Nodo::nuevo("compartir", 0, vec![('f', V::Nom(f.clone())), ('n', V::Noms(ps.clone()))], lin); n.hijos = h; self.f.push(n);
        Nodo::nuevo("lanza", 0, vec![('v', V::Nom(como)), ('f', V::Nom(f)), ('e', V::Exp(Ex::Lista(ps.into_iter().map(|p| Ex::Var(p, 0)).collect())))], lin)
    }
    fn cuerpo(&mut self, v: Vec<Nodo>) -> Vec<Nodo> {
        let mut r: Vec<Nodo> = vec![];
        let mut i = v.into_iter();
        while let Some(mut n) = i.next() {
            let lin = n.lin;
            match n.id {
                "hilo" => { let h = std::mem::take(&mut n.hijos); r.push(self.hilo(n.nom('v').unwrap().into(), h, lin)) }
                "pausa" => { let t = self.nuevo(); r.push(Nodo::nuevo("lanza", 0, vec![('v', V::Nom(t.clone())), ('e', V::Exp(n.exp().unwrap().clone()))], lin)); r.push(Nodo::nuevo("espera", 0, vec![('f', V::Nom(t))], lin)) }
                "juntos" => {
                    let mut es = vec![];
                    for h in n.hijos { let Some(e) = h.exp() else { continue };
                        let t = self.nuevo(); let l = h.lin;
                        r.push(self.hilo(t.clone(), vec![Nodo::nuevo("responder", 0, vec![('e', V::Exp(e.clone()))], l)], l));
                        let v = h.nom('v').unwrap().to_string();
                        if h.id == "nuevo" { let q = self.nuevo(); es.push(Nodo::nuevo("espera", 0, vec![('v', V::Nom(q.clone())), ('f', V::Nom(t))], l)); es.push(Nodo::nuevo("nuevo", 0, vec![('v', V::Nom(v)), ('e', V::Exp(Ex::Var(q, 0)))], l)); }
                        else { es.push(Nodo::nuevo("espera", 0, vec![('v', V::Nom(v)), ('f', V::Nom(t))], l)); }
                    }
                    r.extend(es);
                }
                "si" if hay(std::slice::from_ref(&n)) => {
                    // lo que sigue después del si se va con cada camino, porque cada uno espera por su cuenta
                    if let Some(p) = n.s.iter().position(|x| x.0 == 's') { if let V::Sen(s) = n.s.remove(p).1 { let mut s = *s; s.lin = lin; n.hijos.insert(0, s); } }
                    let resto: Vec<Nodo> = i.collect();
                    let (ramas, mut h): (Vec<Nodo>, Vec<Nodo>) = std::mem::take(&mut n.hijos).into_iter().partition(|x| x.b() == B::Rama);
                    h.extend(resto.clone());
                    n.hijos = self.cuerpo(h);
                    let mut sino = false;
                    for mut q in ramas { sino |= q.id == "sino"; if let Some(p) = q.s.iter().position(|x| x.0 == 's') { if let V::Sen(s) = q.s.remove(p).1 { q.hijos.insert(0, *s); } } let mut h = std::mem::take(&mut q.hijos); h.extend(resto.clone()); q.hijos = self.cuerpo(h); n.hijos.push(q); }
                    if !sino { let mut q = Nodo::nuevo("sino", 0, vec![], lin); q.hijos = self.cuerpo(resto); n.hijos.push(q); }
                    r.push(n); return r;
                }
                _ => { if let Some(p) = n.s.iter().position(|x| x.0 == 's') { if matches!(&n.s[p].1, V::Sen(s) if hay(std::slice::from_ref(s))) { if let V::Sen(s) = n.s.remove(p).1 { let mut s = *s; s.lin = lin; n.hijos.insert(0, s); } } } n.hijos = self.cuerpo(std::mem::take(&mut n.hijos)); r.push(n) }
            }
        }
        r
    }
}
