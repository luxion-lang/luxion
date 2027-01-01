//! `luxion subir`: la página a GitHub, y de ahí a Vercel.
use crate::proyecto;
use std::{fs, path::{Path, PathBuf}, process::Command};

fn corre(d: &Path, p: &str, a: &[&str]) -> Result<String, String> {
    let o = Command::new(p).args(a).current_dir(d).output().map_err(|_| format!("Falta {p} en esta computadora."))?;
    if o.status.success() { Ok(String::from_utf8_lossy(&o.stdout).trim().into()) } else { Err(String::from_utf8_lossy(&o.stderr).trim().into()) }
}
/// Deja la página lista en `<nombre>-sitio/`, con su propio repositorio de git.
pub fn prepara(dir: &Path, archivo: &str) -> Result<(PathBuf, usize), String> {
    let p = proyecto::construye(dir, archivo, 0.0, 0, "")?;
    if !p.servidores.is_empty() || p.paginas.is_empty() { return Err("Este proyecto usa un servidor, y Vercel no sirve para eso: no guarda archivos ni mantiene conexiones abiertas.\nPara ponerlo en internet hace falta una computadora encendida o un servidor rentado: luxion crear servidor\n".into()); }
    let d = dir.join(format!("{}-sitio", archivo.trim_end_matches(".lux")));
    let e = |x: std::io::Error| format!("No se pudo escribir en {}: {x}\n", d.display());
    // se quita lo de antes, menos el historial de git
    for x in fs::read_dir(&d).into_iter().flatten().flatten() { if x.file_name() != ".git" { if x.path().is_dir() { fs::remove_dir_all(x.path()) } else { fs::remove_file(x.path()) }.map_err(e)?; } }
    fs::create_dir_all(&d).map_err(e)?;
    for (i, (n, h)) in p.paginas.iter().enumerate() { if i == 0 { fs::write(d.join("index.html"), h).map_err(e)?; } fs::write(d.join(format!("{n}.html")), h).map_err(e)?; }
    for (n, b) in &p.archivos { let f = d.join(n); fs::create_dir_all(f.parent().unwrap()).and_then(|_| fs::write(f, b)).map_err(e)?; }
    fs::write(d.join("README.md"), format!("# {}\n\nHecho con Luxion.\n", p.nombre)).map_err(e)?;
    if !d.join(".git").exists() { corre(&d, "git", &["init", "-q", "-b", "main"])?; }
    corre(&d, "git", &["add", "-A"])?;
    if !corre(&d, "git", &["status", "--porcelain"])?.is_empty() { corre(&d, "git", &["commit", "-q", "-m", "Publicar con luxion subir"]).map_err(|e| if e.contains("user.email") || e.contains("tell me who you are") { "Git no sabe quién eres. Corre esto una vez, con tus datos:\n  git config --global user.name \"Tu nombre\"\n  git config --global user.email \"tu@correo\"\n".into() } else { e })?; }
    Ok((d, p.paginas.len()))
}
pub fn destino(d: &Path) -> Option<String> { corre(d, "git", &["remote", "get-url", "origin"]).ok() }
/// Conecta con un repositorio que ya existe, o crea uno privado con gh.
pub fn conecta(d: &Path, repo: Option<&str>, nombre: &str) -> Result<(), String> {
    match repo {
        Some(r) => { if !(r.starts_with("https://") || r.starts_with("git@")) { return Err("El repositorio es una dirección, como https://github.com/tu-usuario/mi-pagina\n".into()); } let _ = corre(d, "git", &["remote", "remove", "origin"]); corre(d, "git", &["remote", "add", "origin", r]).map(|_| ()) }
        None => corre(d, "gh", &["repo", "create", nombre, "--private", "--source", ".", "--remote", "origin"]).map(|_| ()).map_err(|e| format!("{e}\n\nTienes dos caminos:\n  1. Instala gh (https://cli.github.com), corre \"gh auth login\" y vuelve a intentar.\n  2. Crea un repositorio vacío en https://github.com/new y pásalo así:\n     luxion subir pagina.lux --repo https://github.com/tu-usuario/mi-pagina\n")),
    }
}
pub fn empuja(d: &Path) -> Result<(), String> { corre(d, "git", &["push", "-u", "origin", "main"]).map(|_| ()).map_err(|e| format!("GitHub no aceptó la subida:\n{e}\n")) }
