//! LPM: instalar, buscar, empacar y aprobar. El índice es un repositorio público de texto.
use crate::{cifra, compila, fiebre::parecido, librerias::*, proyecto};
use std::{fs, io::Write, path::Path, process::{Command, Stdio}};

/// El único lugar donde vive el nombre del índice.
pub const INDICE: &str = "https://raw.githubusercontent.com/luxion-lang/paquetes/main/";

pub struct Entrada { pub nombre: String, pub version: String, pub huella: String, pub descripcion: String }

pub fn huella(t: &str) -> String { cifra::hex(&cifra::sha256(t.as_bytes())) }

/// LUXION_INDICE permite usar otro índice, o una carpeta, para pruebas o empresas.
fn trae(que: &str) -> Result<String, String> {
    let b = std::env::var("LUXION_INDICE").unwrap_or(INDICE.into());
    if !b.starts_with("https://") {
        if b.starts_with("http:") { return Err("El índice de paquetes tiene que ser https.\n".into()); }
        return fs::read_to_string(Path::new(&b).join(que)).map_err(|_| format!("No encuentro {que} en el índice {b}.\n"));
    }
    let falla = |_| "No se pudo usar curl, que hace falta para bajar paquetes.\n".to_string();
    let url = format!("{}/{que}", b.trim_end_matches('/'));
    let mut h = Command::new("curl").args(["-q", "-K", "-"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(falla)?;
    h.stdin.take().unwrap().write_all(format!("url = \"{}\"\nsilent\nfail\nlocation\nproto = \"=https\"\nproto-redir = \"=https\"\nmax-time = 60\nmax-filesize = 5000000\n", url.replace(['"', '\\', '\n'], "")).as_bytes()).map_err(falla)?;
    let o = h.wait_with_output().map_err(falla)?;
    if !o.status.success() { return Err(format!("No se pudo bajar {que}. Revisa tu conexión; el índice es {b}\n")); }
    String::from_utf8(o.stdout).map_err(|_| "El índice respondió algo que no es texto.\n".into())
}
fn numeros(v: &str) -> Option<[u32; 3]> { let n: Vec<u32> = v.split('.').map(|x| x.parse().ok()).collect::<Option<_>>()?; n.try_into().ok() }
fn lee_indice(t: &str) -> Vec<Entrada> {
    t.lines().filter(|l| !l.starts_with('#')).filter_map(|l| { let v: Vec<&str> = l.splitn(4, '\t').collect(); (v.len() == 4 && nombre_valido(v[0]) && numeros(v[1]).is_some() && v[2].len() == 64).then(|| Entrada { nombre: v[0].into(), version: v[1].into(), huella: v[2].into(), descripcion: v[3].into() }) }).collect()
}
pub fn buscar(que: &str) -> Result<Vec<Entrada>, String> {
    let q = crate::lexico::plano(que);
    let mut v: Vec<Entrada> = vec![];
    for e in lee_indice(&trae("indice.txt")?) {
        if !crate::lexico::plano(&format!("{} {}", e.nombre, e.descripcion)).contains(&q) { continue; }
        match v.iter_mut().find(|x| x.nombre == e.nombre) { Some(x) => if numeros(&e.version) > numeros(&x.version) { *x = e }, None => v.push(e) }
    }
    Ok(v)
}

// ── el candado: qué está instalado y con qué huella ──
fn candado(dir: &Path) -> Vec<(String, String, String)> {
    fs::read_to_string(dir.join("paquetes/candado.txt")).unwrap_or_default().lines().filter_map(|l| { let mut p = l.split(' '); Some((p.next()?.into(), p.next()?.into(), p.next()?.into())) }).collect()
}
fn cierra(dir: &Path, v: &[(String, String, String)]) -> Result<(), String> {
    fs::write(dir.join("paquetes/candado.txt"), v.iter().map(|(a, b, c)| format!("{a} {b} {c}\n")).collect::<String>()).map_err(|e| format!("No se pudo escribir el candado: {e}\n"))
}
/// Lee un archivo del proyecto. Un paquete que no coincide con el candado no se entrega.
pub fn vecino(dir: &Path, n: &str) -> Option<String> {
    let t = fs::read_to_string(dir.join(n)).ok()?;
    if let Some(p) = n.strip_prefix("paquetes/").and_then(|p| p.strip_suffix(".lpm")) {
        if !candado(dir).iter().any(|c| c.0 == p && c.2 == huella(&t)) { return Some(String::new()); }
    }
    Some(t)
}
fn necesita(p: &Paquete) -> Vec<String> {
    p.archivos.iter().flat_map(|(_, s)| s.lines()).filter_map(|l| { let w: Vec<&str> = l.split_whitespace().collect(); (w.len() >= 2 && ["usar", "use"].contains(&w[0])).then(|| w[1].to_string()) }).filter(|n| nombre_valido(n) && !p.archivos.iter().any(|a| a.0 == format!("{n}.lux"))).collect()
}
/// `que`: nombre o nombre@version. Sin nada, deja todo como dice el candado.
pub fn instalar(dir: &Path, que: &[&str]) -> Result<Vec<String>, String> {
    let ix = lee_indice(&trae("indice.txt")?);
    let mut c = candado(dir);
    let (mut cola, mut dice): (Vec<(String, Option<String>)>, Vec<String>) = (que.iter().map(|q| match q.split_once('@') { Some((n, v)) => (n.into(), Some(v.into())), None => (q.to_string(), None) }).collect(), vec![]);
    if que.is_empty() { cola = c.iter().map(|x| (x.0.clone(), Some(x.1.clone()))).collect(); }
    let mut vistos = vec![];
    while let Some((n, v)) = cola.pop() {
        if vistos.contains(&n) { continue; }
        vistos.push(n.clone());
        if !nombre_valido(&n) { return Err(format!("{n} no es un nombre de paquete válido.\n")); }
        let e = ix.iter().filter(|e| e.nombre == n && v.as_ref().map_or(true, |v| *v == e.version)).max_by_key(|e| numeros(&e.version));
        let Some(e) = e else {
            let otro = ix.iter().map(|e| &e.nombre).filter(|x| parecido(x, &n) >= 0.6).max_by(|a, b| parecido(a, &n).total_cmp(&parecido(b, &n)));
            return Err(format!("No existe el paquete {n}{}.{}\n", v.map_or(String::new(), |v| format!(" {v}")), otro.map_or(String::new(), |o| format!(" ¿Quisiste decir {o}?"))));
        };
        // si el candado ya conocía esta versión con otra huella, alguien cambió algo que no debía cambiar
        if c.iter().any(|x| x.0 == n && x.1 == e.version && x.2 != e.huella) { return Err(format!("La huella de {n} {} cambió desde que lo instalaste. Eso no debería pasar: no se instaló nada.\n", e.version)); }
        let t = trae(&format!("paquetes/{n}/{}.lpm", e.version))?;
        if huella(&t) != e.huella { return Err(format!("{n} {} no coincide con su huella. No se instaló.\n", e.version)); }
        let p = lee_paquete(&t).filter(|p| p.nombre == n && p.version == e.version).ok_or(format!("{n} {} está dañado. No se instaló.\n", e.version))?;
        fs::create_dir_all(dir.join("paquetes")).and_then(|_| fs::write(dir.join(format!("paquetes/{n}.lpm")), &t)).map_err(|x| format!("No se pudo guardar {n}: {x}\n"))?;
        c.retain(|x| x.0 != n); c.push((n.clone(), e.version.clone(), e.huella.clone())); c.sort();
        cierra(dir, &c)?;
        dice.push(format!("{n} {}: {}", e.version, p.descripcion));
        for m in necesita(&p) { if !c.iter().any(|x| x.0 == m) { cola.push((m, None)); } }
    }
    Ok(dice)
}
pub fn quitar(dir: &Path, n: &str) -> Result<(), String> {
    let mut c = candado(dir);
    if !c.iter().any(|x| x.0 == n) { return Err(format!("{n} no está instalado.\n")); }
    c.retain(|x| x.0 != n);
    fs::remove_file(dir.join(format!("paquetes/{n}.lpm"))).map_err(|e| e.to_string() + "\n")?;
    cierra(dir, &c)
}

/// Junta una carpeta en un .lpm. Los datos salen de proyecto.lxc.
pub fn empacar(dir: &Path) -> Result<(Paquete, String), String> {
    let c = fs::read_to_string(dir.join("proyecto.lxc")).map_err(|_| "Falta proyecto.lxc, con esto:\n\nnombre \"mi_paquete\"\nversion \"1.0.0\"\ndescripcion \"Qué hace, en una línea\"\nlicencia \"MIT\"\n")?;
    let dato = |k: &str| c.lines().filter_map(|l| l.trim().split_once(' ')).find(|x| x.0 == k).map(|x| x.1.trim().trim_matches('"').to_string()).filter(|s| !s.is_empty() && !s.contains(['\t', '\n'])).ok_or(format!("Falta {k} en proyecto.lxc.\n"));
    let mut p = Paquete { nombre: dato("nombre")?, version: dato("version")?, descripcion: dato("descripcion")?, licencia: dato("licencia")?, archivos: vec![] };
    if !nombre_valido(&p.nombre) { return Err(format!("{} no sirve de nombre: usa minúsculas, números y _, y empieza con letra.\n", p.nombre)); }
    if numeros(&p.version).is_none() { return Err("La versión son tres números, como 1.0.0.\n".into()); }
    let mut v: Vec<String> = fs::read_dir(dir).map_err(|e| e.to_string())?.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| n.ends_with(".lux")).collect();
    v.sort();
    if !v.contains(&format!("{}.lux", p.nombre)) { return Err(format!("Falta {0}.lux: es lo que se carga con \"usar {0}\".\n", p.nombre)); }
    for n in v {
        proyecto::abre(dir, &n, 0.0, 0)?;
        for (q, _, r) in proyecto::prueba(dir, &n)? { if let Err((l, m)) = r { return Err(format!("{n}, línea {l}: no pasó la prueba \"{q}\". {m}\n")); } }
        p.archivos.push((n.clone(), fs::read_to_string(dir.join(n)).map_err(|e| e.to_string())?.replace("\r\n", "\n")));
    }
    let t = escribe_paquete(&p);
    revisa(&t, &|n| vecino(dir, n))?;
    Ok((p, t))
}
/// ¿Se puede abrir y usar como lo haría cualquiera?
fn revisa(t: &str, otros: &dyn Fn(&str) -> Option<String>) -> Result<Paquete, String> {
    let p = lee_paquete(t).ok_or("El paquete no tiene la forma correcta.\n")?;
    let yo = format!("paquetes/{}.lpm", p.nombre);
    let r = compila("prueba.lux", &format!("usar {}", p.nombre), &|n| if n == yo { Some(t.into()) } else if n.starts_with("paquetes/") { otros(n) } else { None }, 0.0, 0);
    match r.ctx.fallos.first() { Some(f) => Err(f.msg.0[0].clone() + "\n"), None => Ok(p) }
}

/// Para quien cuida el índice, dentro de su carpeta: enseña qué trae un paquete y a qué se parece.
pub fn informe(repo: &Path, t: &str) -> Result<(Paquete, String), String> {
    let ix = lee_indice(&fs::read_to_string(repo.join("indice.txt")).map_err(|_| "Aquí no hay un indice.txt. Corre esto dentro de la carpeta del índice.\n")?);
    let otros = |n: &str| { let m = n.strip_prefix("paquetes/")?.strip_suffix(".lpm")?; let e = ix.iter().filter(|e| e.nombre == m).max_by_key(|e| numeros(&e.version))?; fs::read_to_string(repo.join(format!("paquetes/{m}/{}.lpm", e.version))).ok() };
    let p = revisa(t, &otros)?;
    if ix.iter().any(|e| e.nombre == p.nombre && numeros(&e.version) >= numeros(&p.version)) { return Err(format!("Ya hay una versión igual o más nueva de {}. Las versiones publicadas no se cambian.\n", p.nombre)); }
    let mut r = format!("{} {}\n  {}\n  Licencia: {}\n", p.nombre, p.version, p.descripcion, p.licencia);
    if ix.iter().any(|e| e.nombre == p.nombre) { r += "  Es una versión nueva de un paquete que ya existe: confirma que la manda su autor.\n"; }
    for e in &ix { if e.nombre != p.nombre && parecido(&e.nombre, &p.nombre) >= 0.75 { r += &format!("  OJO: el nombre se parece mucho a {}.\n", e.nombre); break; } }
    for (n, s) in &p.archivos {
        r += &format!("\n  {n}: {} líneas\n", s.lines().count());
        for (i, l) in s.lines().enumerate() { let x = crate::lexico::plano(l); if ["imagen ", "image ", "navegar ", "navigate ", "http:", "https:"].iter().any(|k| x.contains(k)) { r += &format!("    Línea {}: sale a internet o a otra página\n      {}\n", i + 1, l.trim()); } }
    }
    let n = necesita(&p); if !n.is_empty() { r += &format!("\n  Necesita: {}\n", n.join(", ")); }
    Ok((p, r))
}
pub fn aprueba(repo: &Path, p: &Paquete, t: &str) -> Result<(), String> {
    let e = |x: std::io::Error| format!("No se pudo escribir en el índice: {x}\n");
    fs::create_dir_all(repo.join(format!("paquetes/{}", p.nombre))).map_err(e)?;
    fs::write(repo.join(format!("paquetes/{}/{}.lpm", p.nombre, p.version)), t).map_err(e)?;
    let mut ix = fs::read_to_string(repo.join("indice.txt")).map_err(e)?;
    if !ix.ends_with('\n') && !ix.is_empty() { ix.push('\n'); }
    ix += &format!("{}\t{}\t{}\t{}\n", p.nombre, p.version, huella(t), p.descripcion);
    fs::write(repo.join("indice.txt"), ix).map_err(e)
}
