//! De un CSV o una carpeta de dibujos a números.
use crate::png;
use std::{collections::BTreeMap, fs, path::Path};

pub const LADO: usize = 12;
#[derive(Clone, Debug, PartialEq)]
pub enum Columna { Numero, Texto(Vec<String>) }
#[derive(Clone, Debug)]
pub struct Entrada { pub nombre: String, pub tipo: Columna }
#[derive(Clone, Debug, PartialEq)]
pub enum Salida { /** adivina un número */ Numero, /** elige una opción */ Opciones(Vec<String>) }
pub struct Datos { pub entradas: Vec<Entrada>, pub salida: Salida, pub x: Vec<Vec<f32>>, pub y: Vec<f32>, pub saltados: usize, pub dibujos: bool }

fn lee_csv(t: &str) -> Vec<Vec<String>> {
    let t = t.trim_start_matches('\u{feff}');
    let l = t.lines().next().unwrap_or("");
    let sep = [',', ';', '\t'].into_iter().max_by_key(|c| (l.matches(*c).count(), *c == ',')).unwrap();
    let (mut r, mut f, mut c, mut q) = (vec![], vec![], String::new(), false);
    let mut i = t.chars().peekable();
    while let Some(x) = i.next() {
        match x {
            '"' if q && i.peek() == Some(&'"') => { c.push('"'); i.next(); }
            '"' if q || c.trim().is_empty() => { q = !q; if q { c.clear() } }
            '\n' if !q => { f.push(std::mem::take(&mut c).trim().to_string()); r.push(std::mem::take(&mut f)); }
            '\r' if !q => {}
            x if x == sep && !q => f.push(std::mem::take(&mut c).trim().to_string()),
            x => c.push(x),
        }
    }
    if !c.is_empty() || !f.is_empty() { f.push(c.trim().to_string()); r.push(f); }
    r.retain(|f| f.iter().any(|c| !c.is_empty())); r
}
fn numero(s: &str) -> Option<f32> { s.parse::<f32>().ok().filter(|n| n.is_finite() && !s.contains(|c: char| c.is_alphabetic() && c != 'e' && c != 'E')) }
/// Las opciones de una columna: números en orden si son números, y si no, alfabético.
fn opciones(v: &[&str]) -> Vec<String> { let mut o: Vec<String> = v.iter().map(|s| s.to_string()).collect(); o.sort(); o.dedup(); if o.iter().all(|s| numero(s).is_some()) { o.sort_by(|a, b| numero(a).unwrap().total_cmp(&numero(b).unwrap())); } o }

pub fn tabla(t: &str, objetivo: &str) -> Result<Datos, String> {
    let mut f = lee_csv(t);
    if f.len() < 2 { return Err("La tabla está vacía. La primera fila lleva los nombres de las columnas, y abajo van los ejemplos.".into()); }
    let nombres = f.remove(0);
    let Some(ob) = nombres.iter().position(|n| n == objetivo).or_else(|| nombres.iter().position(|n| n.to_lowercase() == objetivo.to_lowercase())) else { return Err(format!("La tabla no tiene una columna llamada {objetivo}. Tiene: {}.", nombres.iter().take(20).cloned().collect::<Vec<_>>().join(", "))) };
    let antes = f.len();
    f.retain(|r| r.len() == nombres.len() && r.iter().all(|c| !c.is_empty()));
    let saltados = antes - f.len();
    if f.len() < 20 { return Err(format!("Solo hay {} ejemplos completos, y hacen falta por lo menos 20.", f.len())); }
    let col = |i: usize| -> Vec<&str> { f.iter().map(|r| r[i].as_str()).collect() };
    let mut entradas = vec![];
    let mut x: Vec<Vec<f32>> = vec![vec![]; f.len()];
    for (i, n) in nombres.iter().enumerate() {
        if i == ob { continue; }
        let c = col(i);
        if c.iter().all(|s| numero(s).is_some()) { for (r, s) in x.iter_mut().zip(&c) { r.push(numero(s).unwrap()); } entradas.push(Entrada { nombre: n.clone(), tipo: Columna::Numero }); continue; }
        let o = opciones(&c);
        if o.len() > 50 { return Err(format!("La columna {n} tiene {} textos distintos. Eso no es un dato que se pueda comparar, como un nombre o un comentario. Quítala de la tabla.", o.len())); }
        for (r, s) in x.iter_mut().zip(&c) { r.extend(o.iter().map(|q| (q == s) as u8 as f32)); }
        entradas.push(Entrada { nombre: n.clone(), tipo: Columna::Texto(o) });
    }
    if entradas.is_empty() { return Err("Hace falta al menos otra columna, además de la que se quiere adivinar.".into()); }
    let c = col(ob);
    let o = opciones(&c);
    let num = c.iter().all(|s| numero(s).is_some());
    let (salida, y) = if num && (o.len() > 20 || o.iter().any(|s| numero(s).unwrap().fract() != 0.0)) { (Salida::Numero, c.iter().map(|s| numero(s).unwrap()).collect()) } else {
        if o.len() < 2 { return Err(format!("La columna {objetivo} siempre dice lo mismo: no hay nada que adivinar.")); }
        if o.len() > 200 { return Err(format!("La columna {objetivo} tiene {} opciones distintas; el límite es 200.", o.len())); }
        let y = c.iter().map(|s| o.iter().position(|q| q == s).unwrap() as f32).collect(); (Salida::Opciones(o), y)
    };
    // p1, p2, p3… de 0 a 1 son los cuadros de un dibujo
    let l = (entradas.len() as f32).sqrt() as usize;
    let dibujos = l >= 5 && l * l == entradas.len() && salida != Salida::Numero && entradas.iter().enumerate().all(|(i, e)| e.tipo == Columna::Numero && e.nombre == format!("p{}", i + 1)) && x.iter().flatten().all(|v| (0.0..=1.0).contains(v));
    Ok(Datos { entradas, salida, x, y, saltados, dibujos })
}
/// Una carpeta por opción, con dibujos .png adentro.
pub fn dibujos(d: &Path) -> Result<Datos, String> {
    let mut m: BTreeMap<String, Vec<_>> = BTreeMap::new();
    for c in fs::read_dir(d).map_err(|e| e.to_string())?.flatten().filter(|c| c.path().is_dir()) {
        let mut v: Vec<_> = fs::read_dir(c.path()).into_iter().flatten().flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|x| x.to_string_lossy().to_lowercase() == "png")).collect(); v.sort();
        if !v.is_empty() { m.insert(c.file_name().to_string_lossy().into(), v); }
    }
    if m.len() < 2 { return Err(format!("En {} hacen falta al menos dos carpetas, una por cada opción, con dibujos .png adentro.", d.display())); }
    let o = opciones(&m.keys().map(|s| s.as_str()).collect::<Vec<_>>());
    let (mut x, mut y) = (vec![], vec![]);
    let mut saltados = 0;
    for (k, v) in &m { let i = o.iter().position(|q| q == k).unwrap() as f32; for p in v {
        let (w, h, t) = png::lee(&fs::read(p).map_err(|e| e.to_string())?).map_err(|e| format!("{}: {e}", p.display()))?;
        match png::trazo(w, h, &t, LADO) { Some(r) => { x.push(r); y.push(i); } None => saltados += 1 }
    } }
    if x.len() < 20 { return Err(format!("Solo hay {} dibujos, y hacen falta por lo menos 20.", x.len())); }
    Ok(Datos { entradas: (1..=LADO * LADO).map(|i| Entrada { nombre: format!("p{i}"), tipo: Columna::Numero }).collect(), salida: Salida::Opciones(o), x, y, saltados, dibujos: true })
}
