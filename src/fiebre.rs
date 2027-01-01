//! La temperatura. Aquí se intenta entender lo que la gramática no entendió.
//! A 0 solo sirve para sugerir. Más arriba, lo aplica; muy arriba, tira los dados.
use crate::{expr::Ex, lexico::{plano, Tok, T}, parser::{hueco, literal, Falla, Nodo, V}, salida, tabla::*, Ctx, Msg};
use std::collections::HashSet;

/// Letras que se confunden al escribir de oído cuestan la mitad.
fn cambio(a: char, b: char) -> f32 {
    if a == b { return 0.0; }
    for g in ["bv", "szc", "gj", "yl", "kqc", "iy", "mn"] { if g.contains(a) && g.contains(b) { return 0.5; } }
    1.0
}

/// Parecido entre dos palabras, de 0 a 1.
pub fn parecido(a: &str, b: &str) -> f32 {
    let (a, b): (Vec<char>, Vec<char>) = (plano(a).chars().collect(), plano(b).chars().collect());
    let mut d = vec![vec![0f32; b.len() + 1]; a.len() + 1];
    for i in 0..=a.len() { for j in 0..=b.len() {
        d[i][j] = if i == 0 { j as f32 } else if j == 0 { i as f32 } else {
            let mut m = (d[i - 1][j] + 1.0).min(d[i][j - 1] + 1.0).min(d[i - 1][j - 1] + cambio(a[i - 1], b[j - 1]));
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] { m = m.min(d[i - 2][j - 2] + 1.0); }
            m
        };
    } }
    1.0 - d[a.len()][b.len()] / a.len().max(b.len()).max(1) as f32
}

pub fn mas_parecido<'a>(w: &str, op: impl Iterator<Item = &'a String>) -> Option<String> {
    op.map(|x| (parecido(w, x), x)).filter(|x| x.0 >= 0.6 && x.1 != w).max_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1.clone())
}

/// rojito, azulado, verdecito → rojo, azul, verde
fn color(w: &str) -> Option<&'static str> {
    let w = plano(w);
    COLORES.iter().flat_map(|c| [c.0, c.1]).find(|c| {
        let raiz = c.trim_end_matches(|x| "aeo".contains(x));
        parecido(&w, c) >= 0.8 || (raiz.len() >= 3 && w.starts_with(raiz) && w.len() <= raiz.len() + 5)
    })
}

#[derive(Clone)]
struct Intento { costo: f32, s: Vec<(char, V)>, opt: bool, sobras: Vec<String> }

fn difuso(p: &[&str], k: &[Tok], i: usize, primero: bool, sobras: usize, fs: &HashSet<String>) -> Option<Intento> {
    let mut mejor: Option<Intento> = None;
    let mut ve = |r: Option<Intento>, extra: f32, s: Option<(char, V)>, sobra: Option<String>| {
        if let Some(mut r) = r {
            r.costo += extra;
            if let Some(s) = s { r.s.insert(0, s); }
            if let Some(x) = sobra { r.sobras.insert(0, x); }
            if mejor.as_ref().map_or(true, |m| r.costo < m.costo) { mejor = Some(r); }
        }
    };
    let pal = |j: usize| match k.get(j).map(|t| &t.t) { Some(T::Pal(w)) => Some(w.clone()), _ => None };
    // una pieza que no viene al caso
    if !primero && sobras < 2 { if let Some(w) = pal(i) { ve(difuso(p, k, i + 1, false, sobras + 1, fs), 0.5, None, Some(w)); } }
    let Some(w) = p.first() else {
        if i == k.len() { ve(Some(Intento { costo: 0.0, s: vec![], opt: false, sobras: vec![] }), 0.0, None, None); }
        return mejor;
    };
    let r = &p[1..];
    if let Some(o) = w.strip_prefix('[') {
        let o = o.trim_end_matches(']');
        ve(difuso(r, k, i, primero, sobras, fs), 0.0, None, None);
        if let Some(q) = pal(i) {
            let x = parecido(&q, o);
            if x >= 0.6 { let mut d = difuso(r, k, i + 1, false, sobras, fs); if let Some(d) = &mut d { d.opt = true; } ve(d, (1.0 - x) * 1.5, None, None); }
        }
    } else if w.starts_with('{') {
        let c = w.as_bytes()[1] as char;
        if c == 's' {
            // la acción de adentro también puede venir chueca
            if i < k.len() { if let Some((costo, n)) = accion(&k[i..], fs) { { ve(Some(Intento { costo, s: vec![(c, V::Sen(n.into()))], opt: false, sobras: vec![] }), 0.0, None, None); } } }
            return mejor;
        }
        let mut j = i;
        if let Ok(v) = hueco(c, k, &mut j, fs) { ve(difuso(r, k, j, false, sobras, fs), 0.0, Some((c, v)), None); }
        match (c, pal(i)) {
            ('i', Some(q)) => ve(difuso(r, k, i + 1, false, sobras, fs), 0.4, Some((c, V::Id(q))), None),
            ('c' | 'g', Some(q)) => if let Some(x) = color(&q) { ve(difuso(r, k, i + 1, false, sobras, fs), 0.2, Some((c, V::Crudo(x.into()))), None) },
            ('e' | 't', Some(_)) => {
                // texto al que se le olvidaron las comillas
                let mut v = vec![];
                let mut j = i;
                while let Some(q) = pal(j) { v.push(q); j += 1; if v.len() > 1 || c == 't' { ve(difuso(r, k, j, false, sobras, fs), 0.7, Some((c, V::Exp(Ex::Txt(v.join(" "))))), None); } }
            }
            _ => {}
        }
    } else {
        if literal(w, k.get(i)) { ve(difuso(r, k, i + 1, false, sobras, fs), 0.0, None, None); }
        else if let Some(q) = pal(i) {
            let x = parecido(&q, w);
            if x >= 0.5 && w.len() > 1 { ve(difuso(r, k, i + 1, false, sobras, fs), (1.0 - x) * 1.5, None, None); }
        }
        if !primero { ve(difuso(r, k, i, false, sobras, fs), 0.6, None, None); }
    }
    mejor
}

thread_local! { /// la mejor lectura de cada final de línea, para no buscarla mil veces
    static VISTO: std::cell::RefCell<std::collections::HashMap<usize, Option<(f32, Nodo)>>> = Default::default(); }

fn accion(k: &[Tok], fs: &HashSet<String>) -> Option<(f32, Nodo)> {
    if let Some(r) = VISTO.with(|v| v.borrow().get(&k.len()).cloned()) { return r; }
    let r = candidatos(k, fs, false).into_iter().next();
    VISTO.with(|v| v.borrow_mut().insert(k.len(), r.clone()));
    r
}

/// Todo lo que la línea pudo querer decir, de lo más a lo menos probable.
fn candidatos(k: &[Tok], fs: &HashSet<String>, elementos: bool) -> Vec<(f32, Nodo)> {
    let mut v: Vec<(f32, Nodo)> = vec![];
    for f in TABLA { for l in 0..2 { for (var, p) in f.f[l].iter().enumerate() {
        if f.id == "llamar" || (!elementos && f.b != B::No) || p.starts_with('{') || p.starts_with('N') || (l == 1 && f.f[0].contains(p)) { continue; }
        let ps: Vec<&str> = p.split(' ').collect();
        // atajo: si la primera palabra ni se parece, no hay nada que buscar
        if let Some(T::Pal(w)) = k.first().map(|t| &t.t) { if !ps[0].starts_with('[') && parecido(w, ps[0]) < 0.5 { continue; } }
        let Some(r) = difuso(&ps, k, 0, true, 0, fs) else { continue };
        let mut n = Nodo { l: if f.f[1 - l].contains(p) { None } else { Some(l) }, opt: r.opt, ..Nodo::nuevo(f.id, var, r.s, 0) };
        let mut costo = r.costo;
        if elementos && ELEMENTOS.contains(&f.id) {
            for s in &r.sobras { if let Some(c) = color(s) { n.hijos.push(Nodo::nuevo("fondo", 0, vec![('c', V::Crudo(c.into()))], 0)); costo -= 0.2; } }
        }
        if !v.iter().any(|x| x.1.id == n.id && x.1.s == n.s) { v.push((costo, n)); }
    } } }
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    v
}

pub fn rescata(c: &mut Ctx, lin: usize, linea: &str, k: &[Tok], f: Falla) -> Option<Nodo> {
    VISTO.with(|v| v.borrow_mut().clear());
    let mut v = candidatos(k, &c.funcs, true);
    let mut compara = None;
    let limite = c.temp * 2.2;
    let l = c.idioma();
    // entre dos lecturas parecidas gana la del idioma del archivo
    for x in v.iter_mut() { if x.1.l == Some(1 - l) { x.0 += 0.25; } }
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    // `si x = 5`: quiso comparar
    if let (Some(T::Pal(w)), Some(j)) = (k.first().map(|t| &t.t), k.iter().position(|t| t.t == T::Sim("="))) {
        if ["si", "if", "mientras", "while", "sino", "else"].contains(&plano(w).as_str()) {
            let mut k2 = k.to_vec(); k2[j].t = T::Sim("==");
            if let Ok(n) = crate::parser::casar(&k2, &c.funcs) { v.insert(0, (0.1, n)); compara = Some(j); }
        }
    }
    if c.temp > 0.0 {
        let mut op: Vec<(f32, Nodo)> = v.iter().filter(|x| x.0 <= limite && !DELICADO.contains(&x.1.id)).cloned().collect();
        if v.first().map_or(false, |x| x.0 <= 0.6 && DELICADO.contains(&x.1.id)) { op.clear(); }
        else if c.temp >= 0.85 {
            let t = V::Exp(Ex::Txt(linea.trim().replace('"', "'").replace('\\', "")));
            let (e, ver) = if c.servidor { ("decir", "decir") } else { ("texto", "decir") };
            op.push((1.5, Nodo::nuevo(e, if e == "texto" { 2 } else { 0 }, vec![('e', t.clone())], 0)));
            op.push((1.7, Nodo::nuevo(ver, 0, vec![('e', t)], 0)));
            op.sort_by(|a, b| a.0.total_cmp(&b.0));
        }
        if !op.is_empty() {
            let mut cual = 0;
            if c.temp > 0.5 {
                let peso: Vec<f32> = op.iter().map(|x| (-(x.0 - op[0].0) / (c.temp * c.temp * 0.35)).exp()).collect();
                let mut d = c.azar() * peso.iter().sum::<f32>();
                while cual + 1 < op.len() && d > peso[cual] { d -= peso[cual]; cual += 1; }
            }
            let mut n = op.swap_remove(cual).1;
            if !n.hijos.is_empty() { n.abierto = true; }
            c.nota(lin, linea.trim(), &salida::codigo(&[n.clone()], n.l.unwrap_or(l)).trim_end().to_string());
            n.abierto = false;
            return Some(n);
        }
    }
    let buena = v.into_iter().next().filter(|x| x.0 <= 1.3);
    let mezcla = buena.as_ref().map_or(false, |b| mezcla(b.1.id, k));
    let donde = |i: usize| match k.get(i) { Some(t) => (t.col, t.len), None => k.last().map_or((1, 1), |t| (t.col + t.len, 1)) };
    let (mut p, mut m) = match f.msg {
        Some(m) => (donde(f.i), m),
        None if f.palabras > 0 => (donde(f.i), if f.i >= k.len() { Msg::new("Esta instrucción está incompleta.", "This instruction is incomplete.") } else { Msg::new("Aquí la instrucción dejó de entenderse.", "The instruction stops making sense here.") }),
        None => (donde(0), match &k[0].t { T::Pal(w) => Msg::new(format!("No existe la instrucción \"{w}\"."), format!("There is no instruction \"{w}\".")), _ => Msg::new("No se reconoce esta instrucción.", "This instruction is not recognized.") }),
    };
    if let Some(j) = compara { m = Msg::new("Para comparar se usa es, no =.", "Use is to compare, not =."); p = donde(j); }
    if mezcla { m = Msg::new("Esta frase mezcla español e inglés.", "This phrase mixes Spanish and English."); p = donde(f.i.min(k.len() - 1)); }
    let s = buena.as_ref().map(|b| { let mut n = b.1.clone(); n.abierto = !n.hijos.is_empty(); salida::codigo(&[n.clone()], n.l.unwrap_or(l)).trim_end().to_string() });
    c.error(lin, p.0, p.1, m, s);
    buena.map(|b| b.1)
}

/// ¿Usó palabras de los dos idiomas para el mismo concepto?
fn mezcla(id: &str, k: &[Tok]) -> bool {
    let f = frase(id);
    let de = |l: usize| -> HashSet<String> { f.f[l].iter().flat_map(|p| p.split(' ')).filter(|w| w.chars().all(|c| c.is_alphabetic()) && w.len() > 1).map(plano).collect() };
    let (a, b) = (de(0), de(1));
    let hay = |x: &HashSet<String>, y: &HashSet<String>| k.iter().any(|t| matches!(&t.t, T::Pal(w) if x.contains(&plano(w)) && !y.contains(&plano(w))));
    hay(&a, &b) && hay(&b, &a)
}
