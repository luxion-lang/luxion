//! `usar textos`: junta otro archivo .lux, o un paquete .lpm, con el programa.
//! Lo de afuera solo ve lo que dice `compartir`; lo demás viaja con otro nombre y no choca con nada.
use crate::{expr::{huecos, Ex}, parser::{Nodo, V}, tabla::*};
use std::collections::{HashMap, HashSet};

/// Las líneas de una librería se distinguen de las del programa sumándoles esto.
pub const OTRO: usize = 1_000_000;

#[derive(Clone, Debug, Default)]
pub struct Paquete { pub nombre: String, pub version: String, pub descripcion: String, pub licencia: String, pub archivos: Vec<(String, String)> }

/// Un .lpm es texto: cabecera, y luego cada archivo después de `=== nombre bytes`.
pub fn lee_paquete(t: &str) -> Option<Paquete> {
    let mut p = Paquete::default();
    let mut r = t.strip_prefix("LPM 1\n")?;
    loop {
        let (l, resto) = r.split_once('\n')?;
        if l.starts_with("=== ") { break; }
        let (k, v) = l.split_once(' ')?;
        match k { "nombre" => p.nombre = v.into(), "version" => p.version = v.into(), "descripcion" => p.descripcion = v.into(), "licencia" => p.licencia = v.into(), _ => return None }
        r = resto;
    }
    while !r.is_empty() {
        let (l, resto) = r.split_once('\n')?;
        let (n, k) = l.strip_prefix("=== ")?.rsplit_once(' ')?;
        let k: usize = k.parse().ok()?;
        if !nombre_valido(n.strip_suffix(".lux")?) { return None; }
        p.archivos.push((n.into(), resto.get(..k)?.into()));
        r = resto.get(k..)?.strip_prefix('\n')?;
    }
    (nombre_valido(&p.nombre) && p.archivos.iter().any(|a| a.0 == format!("{}.lux", p.nombre))).then_some(p)
}
pub fn escribe_paquete(p: &Paquete) -> String {
    let mut r = format!("LPM 1\nnombre {}\nversion {}\ndescripcion {}\nlicencia {}\n", p.nombre, p.version, p.descripcion, p.licencia);
    for (n, c) in &p.archivos { r += &format!("=== {n} {}\n{c}\n", c.len()); }
    r
}
/// Minúsculas, números y _: así no hay dos nombres que se vean igual.
pub fn nombre_valido(n: &str) -> bool { n.len() < 40 && n.starts_with(|c: char| c.is_ascii_lowercase()) && n.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_') }

type Cambia<'a> = &'a dyn Fn(char, &str) -> Option<String>;
fn en_exp(e: &mut Ex, f: Cambia) {
    match e {
        Ex::Txt(s) => for h in huecos(s) { if let Some(n) = f('v', &h) { *s = s.replace(&format!("{{{h}}}"), &format!("{{{n}}}")); } },
        Ex::Id(n, _) => if let Some(x) = f('i', n) { *n = x },
        Ex::Var(n, _) => if let Some(x) = f('v', n) { *n = x },
        Ex::Llama(n, _, v) => { if let Some(x) = f('l', n) { *n = x } v.iter_mut().for_each(|x| en_exp(x, f)) }
        Ex::Lista(v) => v.iter_mut().for_each(|x| en_exp(x, f)),
        Ex::Bin(_, a, b) => { en_exp(a, f); en_exp(b, f) }
        Ex::No(a) | Ex::Neg(a) | Ex::Campo(_, a) => en_exp(a, f),
        _ => {}
    }
}
pub fn renombra(v: &mut [Nodo], f: Cambia, lin: usize) {
    for n in v {
        n.lin += lin;
        let define = ["funcion", "compartir", "ficha"].contains(&n.id);
        let ficha = n.id == "ficha";
        for (c, x) in n.s.iter_mut() {
            match x {
                V::Exp(e) => en_exp(e, f),
                V::Id(i) => if let Some(y) = f('i', i) { *i = y },
                V::Nom(s) if *c == 'v' => if let Some(y) = f('v', s) { *s = y },
                V::Nom(s) if *c == 'f' && define => if let Some(y) = f('l', s) { *s = y },
                V::Noms(ns) if !ficha => for s in ns { if let Some(y) = f('v', s) { *s = y } },
                V::Sen(s) => renombra(std::slice::from_mut(s), f, 0),
                _ => {}
            }
        }
        renombra(&mut n.hijos, f, lin);
    }
}
fn cada(v: &[Nodo], f: &mut dyn FnMut(&Nodo)) { for n in v { f(n); if let Some(V::Sen(s)) = n.get('s') { cada(std::slice::from_ref(s), f); } cada(&n.hijos, f); } }

/// Le pone el apellido de la librería a todo lo que define.
pub fn apellida(m: &str, v: &mut Vec<Nodo>, lin: usize) {
    v.retain(|n| !["probar", "", "#", "usar"].contains(&n.id));
    let (mut vars, mut funcs, mut ids) = (HashSet::new(), HashSet::new(), HashSet::new());
    for n in v.iter() { match n.id { "variable" | "fijo" | "suma" | "lista" => { vars.insert(n.nom('v').unwrap().to_string()); } "funcion" | "compartir" | "ficha" => { funcs.insert(n.nom('f').unwrap().to_string()); } _ => {} } }
    cada(v, &mut |n| if ELEMENTOS.contains(&n.id) { if let Some(i) = n.nom('i') { ids.insert(i.to_string()); } });
    renombra(v, &|c, n| { let s = match c { 'v' => &vars, 'l' => &funcs, _ => &ids }; s.contains(n).then(|| format!("{m}_{n}")) }, lin);
}

/// Funciones que dibujan, y de esas, las que no hacen nada más (con si leen variables del programa).
pub fn pintoras(v: &[Nodo]) -> (HashSet<String>, HashMap<String, bool>) {
    let mut fs: Vec<&Nodo> = vec![];
    fn junta<'a>(v: &'a [Nodo], fs: &mut Vec<&'a Nodo>) { for n in v { if ["funcion", "compartir"].contains(&n.id) { fs.push(n) } junta(&n.hijos, fs) } }
    junta(v, &mut fs);
    let globales: HashSet<&str> = v.iter().filter(|n| ["variable", "fijo", "suma", "lista", "leer"].contains(&n.id)).filter_map(|n| n.nom('v')).collect();
    let llama = |n: &Nodo| match n.get('x') { Some(V::Exp(Ex::Llama(f, ..))) => Some(f.clone()), _ => None };
    const EVENTO: [&str; 5] = ["tocar", "escribir", "cambio", "pasar", "enviar"];
    let mut pintan: HashSet<String> = HashSet::new();
    loop {
        let antes = pintan.len();
        for f in &fs {
            fn ve(v: &[Nodo], p: &HashSet<String>, ll: &dyn Fn(&Nodo) -> Option<String>) -> bool { v.iter().any(|n| !EVENTO.contains(&n.id) && (ELEMENTOS.contains(&n.id) || (n.id == "llamar" && ll(n).is_some_and(|f| p.contains(&f))) || matches!(n.get('s'), Some(V::Sen(s)) if ELEMENTOS.contains(&s.id)) || ve(&n.hijos, p, ll))) }
            if ve(&f.hijos, &pintan, &llama) { pintan.insert(f.nom('f').unwrap().into()); }
        }
        if pintan.len() == antes { break; }
    }
    let mut puras: HashMap<String, bool> = HashMap::new();
    for _ in 0..8 { for f in &fs {
        let n = f.nom('f').unwrap();
        if !pintan.contains(n) || puras.contains_key(n) { continue; }
        fn ok(v: &[Nodo], en: bool, p: &HashMap<String, bool>, ll: &dyn Fn(&Nodo) -> Option<String>) -> bool { v.iter().all(|n| {
            if EVENTO.contains(&n.id) { return true; }
            let el = ELEMENTOS.contains(&n.id);
            if n.id == "llamar" { return en || ll(n).is_some_and(|f| p.contains_key(&f)); }
            if !el && !["si", "sino", "sinosi", "paracada", "fijo", "", "#"].contains(&n.id) && !ESTILOS.contains(&n.id) { return en; }
            let en = el && !GRUPOS.contains(&n.id);
            (match n.get('s') { Some(V::Sen(s)) => ok(std::slice::from_ref(s), en, p, ll), _ => true }) && ok(&n.hijos, en, p, ll)
        }) }
        if ok(&f.hijos, false, &puras, &llama) {
            let mut lee = false;
            cada(&f.hijos, &mut |n| {
                if llama(n).is_some_and(|f| puras.get(&f) == Some(&true)) { lee = true }
                for (_, x) in &n.s { if let V::Exp(e) = x { let mut e = e.clone(); let c = std::cell::Cell::new(false); en_exp(&mut e, &|k, v| { if k == 'v' && globales.contains(v) { c.set(true) } None }); lee |= c.get(); } }
            });
            puras.insert(n.into(), lee);
        }
    } }
    (pintan, puras)
}
