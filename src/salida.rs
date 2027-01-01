//! Del árbol de vuelta a texto: congelar, traducir y explicar.
use crate::{expr::*, parser::{Nodo, V}, tabla::*};

fn valor(c: char, v: &V, l: usize) -> String {
    match v {
        V::Exp(e) => escribe(e, l),
        V::Id(s) => format!("${s}"),
        V::Crudo(s) if c == 'c' || c == 'g' => COLORES.iter().find(|x| x.0 == s || x.1 == s).map_or(s.clone(), |x| if l == 0 { x.0.into() } else { x.1.into() }),
        V::Nom(s) | V::Crudo(s) => s.clone(),
        V::Noms(n) => { let (u, r) = n.split_last().unwrap(); if r.is_empty() { u.clone() } else { format!("{} {} {u}", r.join(", "), if l == 0 { "y" } else { "and" }) } }
        V::Sen(n) => linea(n, l),
    }
}

pub fn linea(n: &Nodo, l: usize) -> String {
    if n.id == "#" { return n.nom('t').unwrap_or("").into(); }
    let Some(f) = TABLA.iter().find(|f| f.id == n.id) else { return String::new() };
    let de = |p: &str| { let mut v: Vec<char> = p.split(' ').filter(|w| w.starts_with('{')).map(|w| w.as_bytes()[1] as char).collect(); v.sort(); v };
    let mut mios: Vec<char> = n.s.iter().map(|x| x.0).collect();
    mios.sort();
    let p = match (f.f[l].get(n.var), n.l) {
        (Some(p), o) if (o == Some(l) || (o.is_none() && (l == 0 || f.f[0].get(n.var) == Some(p)))) && !["funcion", "entrada"].contains(&n.id) && de(p) == mios => p,
        _ => f.f[l].iter().find(|p| de(p) == mios).or(f.f[l].first()).unwrap(),
    };
    let mut r = String::new();
    for w in p.split(' ') {
        let t = if let Some(o) = w.strip_prefix('[') { if !n.opt { continue; } o.trim_end_matches(']').into() }
            else if w.starts_with('{') { let c = w.as_bytes()[1] as char; n.get(c).map_or(String::new(), |v| valor(c, v, l)) } else { w.to_string() };
        if !r.is_empty() && !r.ends_with('(') && w != "(" && w != ")" && w != "," { r.push(' '); }
        r.push_str(&t);
    }
    r
}

pub fn codigo(v: &[Nodo], l: usize) -> String {
    fn ve(v: &[Nodo], l: usize, d: usize, r: &mut String) {
        for n in v {
            let rama = n.b() == B::Rama;
            let d = if rama { d.saturating_sub(1) } else { d };
            let t = linea(n, l);
            if !t.is_empty() { r.push_str(&"  ".repeat(d)); r.push_str(&t); }
            r.push('\n');
            if n.abierto || !n.hijos.is_empty() {
                ve(&n.hijos, l, d + 1, r);
                if !rama { r.push_str(&"  ".repeat(d)); r.push_str(if l == 0 { "fin\n" } else { "end\n" }); }
            }
        }
    }
    let mut r = String::new();
    ve(v, l, 0, &mut r);
    r
}

/// (línea, profundidad, texto). Los valores van entre `comillas invertidas`.
pub fn explica(v: &[Nodo], l: usize) -> Vec<(usize, usize, String)> {
    fn frase1(n: &Nodo, l: usize) -> String {
        let f = frase(n.id);
        let x = f.x[l].replace("{x}", "{e}");
        let tiene = |t: &str| { let i = t.find('{'); i.map_or(true, |i| { let c = t[i + 1..].chars().next().unwrap(); n.get(c).is_some() || (c == 'e' && n.get('x').is_some()) }) };
        let mut r = String::new();
        for (i, trozo) in x.split('[').enumerate() {
            if i == 0 { r.push_str(trozo); continue; }
            let (a, b) = trozo.split_once(']').unwrap();
            if tiene(a) { r.push_str(a); }
            r.push_str(b);
        }
        for (c, v) in &n.s { r = r.replace(&format!("{{{}}}", if *c == 'x' { 'e' } else { *c }), &format!("`{}`", valor(*c, v, l))); }
        // en un evento pegado a su elemento no queda espacio doble
        r
    }
    fn ve(v: &[Nodo], l: usize, d: usize, r: &mut Vec<(usize, usize, String)>) {
        for n in v {
            if ["", "#", "?"].contains(&n.id) { continue; }
            let d = if n.b() == B::Rama { d.saturating_sub(1) } else { d };
            r.push((n.lin, d, frase1(n, l)));
            if let Some(V::Sen(s)) = n.get('s') { r.push((n.lin, d + 1, frase1(s, l))); }
            ve(&n.hijos, l, d + 1, r);
        }
    }
    let mut r = vec![];
    ve(v, l, 0, &mut r);
    r
}
