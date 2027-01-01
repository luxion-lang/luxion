//! Un proyecto: la página principal, las que alcanza con `ir a`, y los servidores que usa.
use crate::{compila, exportar, generar::{self, Programa}, parser::{Nodo, V}, puente, reporte, servidor::{Maquina, Receta, Sitio}, expr, Resultado};
use std::{collections::{hash_map::DefaultHasher, HashMap}, fs, hash::{Hash, Hasher}, path::{Path, PathBuf}, process::Command, sync::{Arc, Mutex}};

pub struct Proyecto { pub paginas: Vec<(String, String)>, pub servidores: Vec<Receta>, pub nombre: String, /** la carpeta archivos/, con imágenes y sonidos */ pub archivos: Vec<(String, Vec<u8>)>, /** alguna página sube fotos */ pub fotos: bool }

fn archivos(dir: &Path) -> Result<Vec<(String, Vec<u8>)>, String> {
    let mut v = vec![];
    for e in fs::read_dir(dir.join("archivos")).into_iter().flatten().flatten() { if e.path().is_file() { v.push((format!("archivos/{}", e.file_name().to_string_lossy()), fs::read(e.path()).map_err(|x| x.to_string())?)); } }
    if v.iter().map(|x| x.1.len()).sum::<usize>() > 100 << 20 { return Err("La carpeta archivos pesa más de 100 MB.\n".into()); }
    Ok(v)
}

fn recorre(v: &[Nodo], f: &mut dyn FnMut(&Nodo)) { for n in v { f(n); if let Some(V::Sen(s)) = n.get('s') { recorre(std::slice::from_ref(s), f); } recorre(&n.hijos, f); } }

pub fn abre(dir: &Path, archivo: &str, temp: f32, semilla: u64) -> Result<Resultado, String> {
    let src = fs::read_to_string(dir.join(archivo)).map_err(|_| format!("No encuentro el archivo {archivo}.\n"))?;
    let r = compila(archivo, &src, &|n| crate::paquetes::vecino(dir, n), temp, semilla);
    if r.ctx.fallos.is_empty() { Ok(r) } else { Err(reporte(archivo, &r.ctx.lineas, &r.ctx.fallos, r.ctx.idioma())) }
}
fn programa(archivo: &str, r: &mut Resultado) -> Result<Programa, String> { r.programa().ok_or(()).map_err(|_| reporte(archivo, &r.ctx.lineas, &r.ctx.fallos, r.ctx.idioma())) }

/// Compila calculos.rs a WASM con el Rust de esta computadora. Si no cambió, usa el ya hecho.
fn compila_puente(dir: &Path, m: &str) -> Result<Vec<u8>, String> {
    let src = fs::read_to_string(dir.join(format!("{m}.rs"))).map_err(|e| e.to_string())?;
    let mut h = DefaultHasher::new(); src.hash(&mut h); env!("CARGO_PKG_VERSION").hash(&mut h);
    let t = std::env::temp_dir().join(format!("luxion-puente-{:x}", h.finish()));
    if let Ok(b) = fs::read(t.with_extension("wasm")) { return Ok(b); }
    fs::write(t.with_extension("rs"), puente::envoltura(m, &src)).map_err(|e| e.to_string())?;
    let o = Command::new("rustc").args(["--target", "wasm32-unknown-unknown", "--crate-type", "cdylib", "--crate-name", "puente", "--edition", "2021", "-C", "opt-level=z", "-C", "panic=abort", "-C", "lto", "-C", "strip=symbols", "-o"])
        .arg(t.with_extension("wasm")).arg(t.with_extension("rs")).output().map_err(|_| "Para usar lpm-puente \"rust\" hace falta tener Rust instalado: https://rustup.rs\n".to_string())?;
    if !o.status.success() {
        let e = String::from_utf8_lossy(&o.stderr);
        if e.contains("target may not be installed") { return Err("Falta una pieza de Rust. Corre: rustup target add wasm32-unknown-unknown\n".into()); }
        return Err(format!("El archivo {m}.rs tiene un error de Rust:\n\n{e}"));
    }
    fs::read(t.with_extension("wasm")).map_err(|e| e.to_string())
}
fn puentes(dir: &Path, p: &Programa) -> Result<Vec<Vec<u8>>, String> {
    let mut v: Vec<&str> = p.puentes.iter().map(|f| f.archivo.as_str()).collect(); v.sort(); v.dedup();
    v.into_iter().map(|m| compila_puente(dir, m)).collect()
}

pub fn receta(dir: &Path, m: &str, temp: f32, semilla: u64) -> Result<Receta, String> {
    let a = format!("{m}.lxp");
    let mut r = abre(dir, &a, temp, semilla)?;
    let p = programa(&a, &mut r)?;
    Ok(Receta { nombre: m.into(), puentes: puentes(dir, &p)?, wasm: p.wasm, rutas: p.rutas })
}

/// Corre los bloques `probar` de un archivo, cada uno con el programa recién nacido. (nombre, resultado)
pub fn prueba(dir: &Path, archivo: &str) -> Result<Vec<(String, usize, Result<(), (i32, String)>)>, String> {
    let mut r = abre(dir, archivo, 0.0, 0)?;
    r.ctx.pruebas = true;
    let v: Vec<(String, usize)> = r.arbol.iter().filter(|n| n.id == "probar").map(|n| (match n.get('t') { Some(V::Exp(expr::Ex::Txt(t))) => t.clone(), _ => String::new() }, n.lin)).collect();
    let p = programa(archivo, &mut r)?;
    let t = std::env::temp_dir().join(format!("luxion-prueba-{}", std::process::id()));
    fs::create_dir_all(&t).map_err(|e| e.to_string())?;
    let m = archivo.rsplit_once('.').map_or(archivo, |x| x.0);
    let rec = Receta { nombre: m.into(), puentes: puentes(dir, &p)?, wasm: p.wasm, rutas: p.rutas };
    let r = v.into_iter().map(|(n, l)| {
        let _ = fs::remove_file(t.join(format!("{m}.datos")));
        let mut q = Maquina::nueva(&rec, &t).map_err(|e| e.to_string())?;
        q.pruebas = true;
        Ok((n, l, q.prueba(l)))
    }).collect();
    let _ = fs::remove_dir_all(&t);
    r
}

/// Aplica las sugerencias del compilador mientras quiten errores. Devuelve el texto nuevo y (línea, antes, después).
pub fn arregla(dir: &Path, archivo: &str, src: &str) -> (String, Vec<(usize, String, String)>, usize) {
    let mira = |s: &str| compila(archivo, s, &|n| crate::paquetes::vecino(dir, n), 0.0, 0).ctx.fallos;
    let (mut lineas, mut hechos): (Vec<String>, Vec<(usize, String, String)>) = (src.lines().map(String::from).collect(), vec![]);
    let mut fallos = mira(&lineas.join("\n"));
    let mut probados = std::collections::HashSet::new();
    while let Some(f) = fallos.iter().find(|f| f.sug.is_some() && !probados.contains(&(f.lin, f.col, f.sug.clone()))).cloned() {
        let s = f.sug.clone().unwrap();
        probados.insert((f.lin, f.col, f.sug.clone()));
        if s.contains('\n') { continue; }
        let antes = lineas[f.lin - 1].clone();
        let sang: String = antes.chars().take_while(|c| c.is_whitespace()).collect();
        // el comentario de la línea se conserva
        let coment = antes.find(" //").filter(|i| !antes[*i..].contains('"')).map_or("", |i| &antes[i..]).to_string();
        let mut otra = lineas.clone();
        otra[f.lin - 1] = format!("{sang}{s}{}", if s.contains("//") { "" } else { &coment });
        let ahora = mira(&otra.join("\n"));
        // solo vale si esa línea quedó mejor y no rompió otra
        if ahora.len() < fallos.len() || (ahora.len() == fallos.len() && !ahora.iter().any(|x| x.lin == f.lin && x.col <= f.col)) {
            hechos.push((f.lin, antes.trim().into(), otra[f.lin - 1].trim().into()));
            lineas = otra; fallos = ahora;
        }
    }
    (lineas.join("\n") + if src.ends_with('\n') { "\n" } else { "" }, hechos, fallos.len())
}

/// Páginas y servidores que alcanza un archivo.
fn alcanza(dir: &Path, principal: &str, temp: f32, semilla: u64) -> Result<(Vec<(String, Resultado)>, Vec<String>), String> {
    let (mut listas, mut faltan, mut ms) = (vec![], vec![principal.trim_end_matches(".lux").to_string()], vec![]);
    while let Some(n) = faltan.pop() {
        if listas.iter().any(|(x, _): &(String, Resultado)| *x == n) { continue; }
        let r = abre(dir, &format!("{n}.lux"), temp, semilla)?;
        recorre(&r.arbol, &mut |x| match x.id { "ir" => if let Some(w) = x.nom('w') { faltan.push(w.into()) }, "usar" => { let m = x.nom('f').unwrap().to_string(); if dir.join(format!("{m}.lxp")).exists() && !ms.contains(&m) { ms.push(m) } } _ => {} });
        listas.push((n, r));
    }
    Ok((listas, ms))
}
fn titulo(n: &str, r: &Resultado) -> String { r.arbol.iter().find(|n| n.id == "titulo").and_then(|n| match n.exp() { Some(expr::Ex::Txt(t)) if expr::huecos(t).is_empty() => Some(t.clone()), _ => None }).unwrap_or(n.into()) }

pub fn construye(dir: &Path, principal: &str, temp: f32, semilla: u64, extra: &str) -> Result<Proyecto, String> {
    if let Some(m) = principal.strip_suffix(".lxp") { return Ok(Proyecto { paginas: vec![], servidores: vec![receta(dir, m, temp, semilla)?], nombre: m.into(), archivos: archivos(dir)?, fotos: false }); }
    let (listas, ms) = alcanza(dir, principal, temp, semilla)?;
    let mut paginas = vec![];
    let mut fotos = false;
    let nombre = titulo(&listas[0].0, &listas[0].1);
    for (n, mut r) in listas {
        let p = programa(&format!("{n}.lux"), &mut r)?;
        fotos |= p.elementos.contains(&"foto");
        paginas.push((n.clone(), generar::pagina(&titulo(&n, &r), &p, r.ctx.idioma(), !r.ctx.remotas.is_empty() || !r.ctx.vivas.is_empty(), &puentes(dir, &p)?, extra)));
    }
    Ok(Proyecto { paginas, servidores: ms.iter().map(|m| receta(dir, m, temp, semilla)).collect::<Result<_, _>>()?, nombre, archivos: archivos(dir)?, fotos })
}

pub fn sitio(p: &Proyecto, datos: &Path) -> Result<Sitio, String> {
    let mut s = Sitio::default();
    for (i, (n, h)) in p.paginas.iter().enumerate() { if i == 0 { s.paginas.insert("/".into(), h.clone()); } s.paginas.insert(format!("/{n}.html"), h.clone()); }
    s.archivos = p.archivos.iter().map(|(n, b)| (n.clone(), Arc::new(b.clone()))).collect();
    if p.fotos { s.subidas = Some(datos.join("subidas")); }
    for r in &p.servidores { let m: Arc<Mutex<Maquina>> = crate::servidor::anda(Maquina::nueva(r, datos).map_err(|e| format!("{}.lxp: {e}\n", r.nombre))?); s.vivos.insert(r.nombre.clone(), m.lock().unwrap().vivos()); s.maquinas.insert(r.nombre.clone(), m); }
    Ok(s)
}

/// Escribe el proyecto como JavaScript en una carpeta nueva.
pub fn exporta(dir: &Path, principal: &str, a: &Path) -> Result<Vec<PathBuf>, String> {
    let (listas, ms) = if principal.ends_with(".lxp") { (vec![], vec![principal.trim_end_matches(".lxp").to_string()]) } else { alcanza(dir, principal, 0.0, 0)? };
    let mut v: Vec<(PathBuf, String)> = vec![];
    let publico = if ms.is_empty() { a.to_path_buf() } else { a.join("publico") };
    let pasa = |n: &str, r: &mut Resultado| exportar::exporta(&r.bajo(), &r.ctx).map_err(|(l, m)| { r.ctx.error(l, 0, 0, m, None); reporte(n, &r.ctx.lineas, &r.ctx.fallos, r.ctx.idioma()) });
    if !listas.is_empty() { v.push((publico.join("lux.js"), exportar::AYUDA.to_string() + exportar::AYUDA_PAGINA + if listas.iter().any(|(_, r)| { let mut j = false; recorre(&r.completo(), &mut |n| j |= ["lienzo", "cuadro", "todos", "mandar"].contains(&n.id)); j }) { "\n" } else { "" } + generar::JUEGO + "const juego = luxJuego();\n")); v.push((publico.join("estilo.css"), generar::ESTILO.to_string())); }
    let primera = listas.first().map(|x| x.0.clone()).unwrap_or_default();
    for (n, mut r) in listas {
        let js = pasa(&format!("{n}.lux"), &mut r)?;
        v.push((publico.join(format!("{n}.js")), js));
        v.push((publico.join(format!("{n}.html")), format!("<!DOCTYPE html>\n<html lang=\"{}\">\n<head>\n  <meta charset=\"utf-8\">\n  <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n  <title>{}</title>\n  <link rel=\"stylesheet\" href=\"estilo.css\">\n</head>\n<body class=\"lux\">\n  <script src=\"lux.js\"></script>\n  <script src=\"{n}.js\"></script>\n</body>\n</html>\n", ["es", "en"][r.ctx.idioma()], titulo(&n, &r).replace('&', "&amp;").replace('<', "&lt;"))));
    }
    for m in ms {
        let mut r = abre(dir, &format!("{m}.lxp"), 0.0, 0)?;
        let js = pasa(&format!("{m}.lxp"), &mut r)?;
        v.push((a.join(format!("{m}.js")), exportar::AYUDA.to_string() + &exportar::AYUDA_SERVIDOR.replace("PRINCIPAL", &primera) + &format!("\n// ── {m}.lxp ──\n") + &js));
    }
    for (n, b) in archivos(dir)? { let d = publico.join(&n); fs::create_dir_all(d.parent().unwrap()).and_then(|_| fs::write(&d, b)).map_err(|e| e.to_string())?; }
    for (p, t) in &v { fs::create_dir_all(p.parent().unwrap()).and_then(|_| fs::write(p, t)).map_err(|e| format!("No se pudo escribir {}: {e}\n", p.display()))?; }
    Ok(v.into_iter().map(|x| x.0).collect())
}

// ── ejecutables: una copia de luxion con el proyecto pegado al final ──
const MARCA: &[u8] = b"LUXION5\n";
fn junta(v: &[(String, Vec<u8>)]) -> Vec<u8> { let mut r = vec![]; for (n, b) in v { r.extend((n.len() as u32).to_le_bytes()); r.extend(n.bytes()); r.extend((b.len() as u32).to_le_bytes()); r.extend(b); } r }
fn separa(mut b: &[u8]) -> Option<Vec<(String, Vec<u8>)>> {
    let mut v = vec![];
    let toma = |b: &mut &[u8]| -> Option<Vec<u8>> { let n = u32::from_le_bytes(b.get(..4)?.try_into().ok()?) as usize; let r = b.get(4..4 + n)?.to_vec(); *b = &b[4 + n..]; Some(r) };
    while !b.is_empty() { let n = String::from_utf8(toma(&mut b)?).ok()?; v.push((n, toma(&mut b)?)); }
    Some(v)
}
/// `base`: el ejecutable de luxion a copiar. El de Windows sirve para crear apps de Windows desde Linux.
pub fn empaca(p: &Proyecto, modo: &str, base: &Path) -> Result<Vec<u8>, String> {
    let mut e = fs::read(base).map_err(|x| format!("No se pudo leer {}: {x}\n", base.display()))?;
    if e.ends_with(MARCA) { let n = u64::from_le_bytes(e[e.len() - 16..e.len() - 8].try_into().unwrap()) as usize; e.truncate(e.len() - 16 - n); }
    if modo == "app" && e.starts_with(b"MZ") {
        // en Windows, una app no abre la ventana negra de la consola
        let h = u32::from_le_bytes(e[0x3c..0x40].try_into().unwrap()) as usize;
        e[h + 0x5c] = 2;
    }
    let mut v = vec![("modo".into(), modo.as_bytes().to_vec()), ("nombre".into(), p.nombre.as_bytes().to_vec())];
    if p.fotos { v.push(("fotos".into(), vec![])); }
    for (n, b) in &p.archivos { v.push((format!("archivo:{n}"), b.clone())); }
    for (n, h) in &p.paginas { v.push((format!("pagina:{n}"), h.as_bytes().to_vec())); }
    for r in &p.servidores {
        v.push((format!("prog:{}", r.nombre), r.wasm.clone()));
        for (a, b, c) in &r.rutas { v.push((format!("ruta:{}", r.nombre), format!("{a}\n{b}\n{c}").into_bytes())); }
        for b in &r.puentes { v.push((format!("puente:{}", r.nombre), b.clone())); }
    }
    let b = junta(&v);
    e.extend(&b); e.extend((b.len() as u64).to_le_bytes()); e.extend(MARCA);
    Ok(e)
}
/// Si este ejecutable trae un proyecto pegado, lo devuelve con su modo.
pub fn propio() -> Option<(String, Proyecto)> {
    use std::io::{Read, Seek, SeekFrom};
    let mut f = fs::File::open(std::env::current_exe().ok()?).ok()?;
    f.seek(SeekFrom::End(-16)).ok()?;
    let mut c = [0u8; 16]; f.read_exact(&mut c).ok()?;
    if &c[8..] != MARCA { return None; }
    let n = u64::from_le_bytes(c[..8].try_into().unwrap());
    f.seek(SeekFrom::End(-16 - n as i64)).ok()?;
    let mut b = vec![0; n as usize]; f.read_exact(&mut b).ok()?;
    let (mut modo, mut p, mut ix) = (String::new(), Proyecto { paginas: vec![], servidores: vec![], nombre: String::new(), archivos: vec![], fotos: false }, HashMap::new());
    for (k, b) in separa(&b)? {
        let t = || String::from_utf8_lossy(&b).into_owned();
        match k.split_once(':') {
            None if k == "modo" => modo = t(),
            None if k == "fotos" => p.fotos = true,
            None => p.nombre = t(),
            Some(("archivo", n)) => p.archivos.push((n.into(), b)),
            Some(("pagina", n)) => p.paginas.push((n.into(), t())),
            Some(("prog", n)) => { ix.insert(n.to_string(), p.servidores.len()); p.servidores.push(Receta { nombre: n.into(), wasm: b, ..Receta::default() }) }
            Some(("ruta", n)) => { let t = t(); let v: Vec<&str> = t.split('\n').collect(); p.servidores[ix[n]].rutas.push((v[0].into(), v[1].into(), v[2].into())) }
            Some((_, n)) => p.servidores[ix[n]].puentes.push(b),
        }
    }
    Some((modo, p))
}
