//! Un bloque `entrenar` corre aquí, en la computadora, no en la página.
use crate::{expr::{enteros, Ex}, parser::{Nodo, V}, respaldo::{Copia, Sitio}};
use entrenador::{carpeta, entrena, Receta};
use std::{path::Path, time::Instant};

fn txt(n: &Nodo, c: char) -> String { match n.get(c) { Some(V::Exp(Ex::Txt(s))) => s.clone(), Some(V::Exp(Ex::Num(s))) => s.clone(), _ => String::new() } }
pub fn hay(v: &[Nodo]) -> bool { v.iter().any(|n| n.id == "entrenar") }
pub fn corre(dir: &Path, v: &[Nodo], de_cero: bool) -> Result<(), String> {
    for n in v.iter().filter(|n| n.id == "entrenar") {
        let num = |id: &str| n.hijos.iter().find(|h| h.id == id).and_then(|h| h.exp()).and_then(enteros).unwrap_or_default();
        let uno = |id: &str, d| num(id).first().copied().unwrap_or(d);
        let r = Receta { nombre: txt(n, 't'), fuente: txt(n, 'e'), objetivo: txt(n, 'p'), vueltas: uno("vueltas", 60), neuronas: num("neuronas"), paciencia: uno("paciencia", 12) };
        let casa = carpeta(dir, &r.nombre);
        let mut dice = |s: &str| println!("{s}");
        let mut copias = vec![];
        for h in n.hijos.iter().filter(|h| h.id == "respaldar") {
            let s = match h.nom('w').unwrap_or("") { "huggingface" => Sitio::HuggingFace, "github" => Sitio::GitHub, _ => Sitio::Carpeta };
            let a = txt(h, 'e'); let a = if s == Sitio::Carpeta { dir.join(a).to_string_lossy().into_owned() } else { a };
            copias.push(Copia::nueva(s, &a, &r.nombre, &casa, de_cero, &mut dice)?);
        }
        let mut ultima = Instant::now();
        let cada = std::env::var("LUXION_CADA").ok().and_then(|s| s.parse().ok()).unwrap_or(60);
        let mut quedo: Vec<String> = vec![];
        let e = entrena(dir, &r, de_cero, &mut dice, &mut |fin| {
            if !fin && ultima.elapsed().as_secs() < cada { return; }
            for c in &copias { match c.sube() { Ok(()) => if fin { println!("Guardado y comprobado en {}", c.donde()) }, Err(e) => if fin { quedo.push(format!("No se pudo guardar en {}\n{e}", c.donde())) } else { eprintln!("Esta copia no se pudo guardar; el entrenamiento sigue y lo vuelve a intentar.\n{e}") } } }
            ultima = Instant::now();
        })?;
        println!("\n{}\n\nEl modelo es {}. Se usa así:\n\n{}\n\nEl registro está en {}\n", e.nota, e.modelo.display(), e.uso, casa.display());
        if !quedo.is_empty() { return Err(quedo.join("\n") + "\nEl modelo sí está completo en esta computadora. Vuelve a correr lo mismo para reintentar la copia."); }
    }
    Ok(())
}
