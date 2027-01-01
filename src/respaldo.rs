//! upload2notlost: copias de un entrenamiento en Hugging Face, GitHub o una carpeta. Solo agrega y actualiza; nunca borra nada allá.
use crate::web::j;
use std::{fs, io::Write, path::{Path, PathBuf}, process::{Command, Stdio}};

const COSAS: [&str; 5] = ["receta.txt", "registro.csv", "registro.txt", "ultimo.txt", "modelo.lux"];
#[derive(Clone, Copy, PartialEq)]
pub enum Sitio { HuggingFace, GitHub, Carpeta }
pub struct Copia { sitio: Sitio, a: String, nombre: String, casa: PathBuf, clave: String, base: String }
type R<T> = Result<T, String>;

// ── claves ──
fn archivo_claves() -> Option<PathBuf> { std::env::var_os("APPDATA").or(std::env::var_os("XDG_CONFIG_HOME")).map(PathBuf::from).or(std::env::var_os("HOME").map(|h| Path::new(&h).join(".config"))).map(|d| d.join("luxion").join("clave-huggingface")) }
pub fn guarda_clave(k: &str) -> R<PathBuf> {
    let p = archivo_claves().ok_or("No encuentro tu carpeta de usuario.")?;
    let e = |x: std::io::Error| format!("No se pudo guardar la clave: {x}");
    fs::create_dir_all(p.parent().unwrap()).map_err(e)?;
    let mut o = fs::OpenOptions::new(); o.write(true).create(true).truncate(true);
    #[cfg(unix)] { use std::os::unix::fs::OpenOptionsExt; o.mode(0o600); }
    o.open(&p).and_then(|mut f| f.write_all(k.as_bytes())).map_err(e)?; Ok(p)
}
pub fn borra_clave() -> bool { archivo_claves().is_some_and(|p| fs::remove_file(p).is_ok()) }
fn clave() -> R<String> {
    let k = std::env::var("HF_TOKEN").ok().or_else(|| fs::read_to_string(archivo_claves()?).ok()).map(|k| k.trim().to_string()).filter(|k| !k.is_empty());
    k.filter(|k| k.chars().all(|c| c.is_ascii_graphic())).ok_or("Falta tu clave de Hugging Face. Se guarda una sola vez, con:\n  luxion clave huggingface".into())
}
/// Lee una línea sin que se vea en la pantalla.
pub fn lee_oculto(pide: &str) -> String {
    print!("{pide}"); let _ = std::io::stdout().flush();
    #[cfg(windows)] let antes = {
        extern "system" { fn GetStdHandle(n: u32) -> isize; fn GetConsoleMode(h: isize, m: *mut u32) -> i32; fn SetConsoleMode(h: isize, m: u32) -> i32; }
        unsafe { let h = GetStdHandle(-10i32 as u32); let mut m = 0; if GetConsoleMode(h, &mut m) != 0 { SetConsoleMode(h, m & !4); } move || { if m != 0 { SetConsoleMode(h, m); } } }
    };
    #[cfg(unix)] let antes = { let eco = |x: &str| { let _ = Command::new("stty").arg(x).stdin(Stdio::inherit()).stderr(Stdio::null()).status(); }; eco("-echo"); move || eco("echo") };
    let mut s = String::new(); let _ = std::io::stdin().read_line(&mut s);
    #[cfg(any(windows, unix))] antes();
    println!(); s.trim().into()
}

// ── Hugging Face ──
fn b64(b: &[u8]) -> String { crate::generar::base64(b) }
impl Copia {
    /// (estado, respuesta). La clave va por la entrada de curl, no en la lista de procesos.
    fn hf(&self, metodo: &str, camino: &str, cuerpo: Option<(&str, &str)>) -> R<(u32, Vec<u8>)> {
        let q = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
        let mut k = format!("url = \"{}{}\"\nrequest = \"{metodo}\"\nsilent\nlocation\nmax-time = 120\nproto = \"=http,https\"\ngloboff\nheader = \"Authorization: Bearer {}\"\nwrite-out = \"\\n%{{http_code}}\"\n", q(&self.base), q(camino), q(&self.clave));
        let t = self.casa.join("subida.nuevo");
        if let Some((tipo, c)) = cuerpo { fs::write(&t, c).map_err(|e| e.to_string())?; k += &format!("header = \"Content-Type: {tipo}\"\ndata-binary = \"@{}\"\n", q(&t.to_string_lossy())); }
        let r = (|| { let mut h = Command::new("curl").args(["-q", "-K", "-"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|_| "Falta curl en esta computadora.".to_string())?; h.stdin.take().unwrap().write_all(k.as_bytes()).map_err(|e| e.to_string())?; h.wait_with_output().map_err(|e| e.to_string()) })();
        let _ = fs::remove_file(&t);
        let o = r?;
        if !o.status.success() { return Err("No se pudo hablar con Hugging Face. ¿Hay internet?".into()); }
        let i = o.stdout.iter().rposition(|c| *c == b'\n').unwrap_or(0);
        Ok((String::from_utf8_lossy(&o.stdout[i..]).trim().parse().unwrap_or(0), o.stdout[..i].to_vec()))
    }
    fn falla(&self, k: u32, r: &[u8]) -> String {
        match k { 401 => "Hugging Face no aceptó tu clave. Haz otra en https://huggingface.co/settings/tokens y guárdala con: luxion clave huggingface".into(), 403 => format!("Tu clave de Hugging Face no tiene permiso para escribir en {}. Hace falta una de tipo Write.", self.a), _ => format!("Hugging Face respondió con un error {k}. {}", String::from_utf8_lossy(r).chars().take(200).collect::<String>()) }
    }
    // ── GitHub ──
    fn git(&self, a: &[&str]) -> R<String> { let o = Command::new("git").args(a).current_dir(self.repo()).output().map_err(|_| "Falta git en esta computadora.")?; if o.status.success() { Ok(String::from_utf8_lossy(&o.stdout).trim().into()) } else { Err(String::from_utf8_lossy(&o.stderr).trim().into()) } }
    fn repo(&self) -> PathBuf { self.casa.join("copia-github") }
    fn alla(&self) -> PathBuf { match self.sitio { Sitio::GitHub => self.repo().join(&self.nombre), _ => Path::new(&self.a).join(&self.nombre) } }

    /// Revisa que se pueda subir antes de empezar, y trae lo que ya haya si aquí no está.
    pub fn nueva(sitio: Sitio, a: &str, nombre: &str, casa: &Path, de_cero: bool, dice: &mut dyn FnMut(&str)) -> R<Copia> {
        let dos = a.split('/').count() == 2 && a.split('/').all(|p| !p.is_empty() && !p.starts_with(['.', '-']) && p.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c)));
        fs::create_dir_all(casa).map_err(|e| e.to_string())?;
        // git y las copias se corren desde otras carpetas: el camino tiene que ser completo
        let casa = std::path::absolute(casa).map_err(|e| e.to_string())?;
        let mut c = Copia { sitio, a: a.into(), nombre: nombre.into(), casa, clave: String::new(), base: std::env::var("HF_ENDPOINT").unwrap_or("https://huggingface.co".into()) };
        match sitio {
            Sitio::HuggingFace => {
                if !dos { return Err(format!("En Hugging Face el lugar se escribe \"tu_usuario/nombre\", no \"{a}\".")); }
                c.clave = clave()?;
                let (k, r) = c.hf("GET", &format!("/api/models/{a}"), None)?;
                match k {
                    200 => if String::from_utf8_lossy(&r).replace(' ', "").contains("\"private\":false") { dice(&format!("Aviso: {a} es público en Hugging Face. Cualquiera va a poder ver el modelo.")); },
                    // cuando no existe, a veces contesta 401 aunque la clave esté bien
                    401 | 404 => {
                        let (o, n) = a.split_once('/').unwrap();
                        let (k, r) = c.hf("GET", "/api/whoami-v2", None)?; if k != 200 { return Err(c.falla(k, &r)); }
                        let yo = String::from_utf8_lossy(&r).replace(' ', "").contains(&format!("\"type\":\"user\"")) && String::from_utf8_lossy(&r).split("\"orgs\"").next().unwrap_or("").replace(' ', "").contains(&format!("\"name\":\"{o}\""));
                        let org = if yo { String::new() } else { format!(",\"organization\":{}", j(o)) };
                        let (k, r) = c.hf("POST", "/api/repos/create", Some(("application/json", &format!("{{\"name\":{}{org},\"private\":true}}", j(n)))))?;
                        if !(200..300).contains(&k) { return Err(c.falla(k, &r)); }
                        dice(&format!("Se creó {a} en Hugging Face, privado."));
                    }
                    k => return Err(c.falla(k, &r)),
                }
            }
            Sitio::GitHub => {
                let url = if dos { format!("https://github.com/{a}.git") } else if a.starts_with("https://") || a.starts_with("git@") { a.to_string() } else { return Err(format!("En GitHub el lugar se escribe \"tu_usuario/repositorio\", no \"{a}\".")) };
                if !c.repo().join(".git").exists() {
                    let clona = || { let o = Command::new("git").args(["clone", "-q", &url]).arg(c.repo()).output().map_err(|_| "Falta git en esta computadora.".to_string())?; if o.status.success() { Ok(()) } else { Err(String::from_utf8_lossy(&o.stderr).trim().to_string()) } };
                    if let Err(e) = clona() {
                        let hecho = dos && Command::new("gh").args(["repo", "create", a, "--private"]).output().is_ok_and(|o| o.status.success());
                        if !hecho { return Err(format!("No se pudo abrir {a} en GitHub:\n{e}\n\nSi todavía no existe, créalo vacío y privado en https://github.com/new")); }
                        dice(&format!("Se creó {a} en GitHub, privado.")); clona()?;
                    }
                } else { if c.git(&["config", "remote.origin.url"])? != url { return Err(format!("Este entrenamiento ya se guarda en otro repositorio. Para cambiarlo, borra la carpeta {}.", c.repo().display())); } let _ = c.git(&["pull", "-q", "--rebase"]); }
            }
            Sitio::Carpeta => if !Path::new(a).is_dir() { return Err(format!("No existe la carpeta {a}.")); },
        }
        if !de_cero && !c.casa.join("ultimo.txt").exists() {
            let mut hubo = false;
            for f in COSAS { let b = match sitio { Sitio::HuggingFace => { let (k, r) = c.hf("GET", &format!("/{a}/resolve/main/{nombre}/{f}"), None)?; (k == 200).then_some(r) } _ => fs::read(c.alla().join(f)).ok() }; if let Some(b) = b { fs::write(c.casa.join(f), b).map_err(|e| e.to_string())?; hubo |= f == "ultimo.txt"; } }
            if hubo { dice(&format!("Se recuperó el entrenamiento guardado en {a}.")); }
        }
        Ok(c)
    }
    /// Sube todo y comprueba que llegó igual.
    pub fn sube(&self) -> R<()> {
        let v: Vec<(&str, Vec<u8>)> = COSAS.into_iter().filter_map(|f| Some((f, fs::read(self.casa.join(f)).ok()?))).collect();
        let distinto = |f: &str| format!("{f} no llegó igual a {}.", self.a);
        match self.sitio {
            Sitio::HuggingFace => {
                if let Some((f, _)) = v.iter().find(|(_, b)| b.len() > 9 << 20) { return Err(format!("{f} pesa más de 9 MB, y todavía no se pueden subir archivos así a Hugging Face. Usa GitHub o una carpeta.")); }
                let mut t = format!("{{\"key\":\"header\",\"value\":{{\"summary\":{},\"description\":\"\"}}}}\n", j(&format!("{}: copia de Luxion", self.nombre)));
                for (f, b) in &v { t += &format!("{{\"key\":\"file\",\"value\":{{\"content\":\"{}\",\"path\":{},\"encoding\":\"base64\"}}}}\n", b64(b), j(&format!("{}/{f}", self.nombre))); }
                let (k, r) = self.hf("POST", &format!("/api/models/{}/commit/main", self.a), Some(("application/x-ndjson", &t)))?;
                if !(200..300).contains(&k) { return Err(self.falla(k, &r)); }
                for (f, b) in &v { let (k, r) = self.hf("GET", &format!("/{}/resolve/main/{}/{f}", self.a, self.nombre), None)?; if k != 200 || r != *b { return Err(distinto(f)); } }
            }
            s => {
                let d = self.alla(); let e = |x: std::io::Error| format!("No se pudo escribir en {}: {x}", d.display());
                fs::create_dir_all(&d).map_err(e)?;
                // primero aparte y luego en su lugar, para no dejar una copia a medias
                for (f, b) in &v { let t = d.join(format!("{f}.nuevo")); fs::write(&t, b).and_then(|_| fs::rename(&t, d.join(f))).map_err(e)?; if fs::read(d.join(f)).map_err(e)? != *b { return Err(distinto(f)); } }
                if s == Sitio::GitHub {
                    self.git(&["add", "--", &self.nombre])?;
                    if !self.git(&["status", "--porcelain"])?.is_empty() { self.git(&["commit", "-q", "-m", &format!("{}: copia de Luxion", self.nombre)]).map_err(|e| if e.contains("user.email") || e.contains("tell me who you are") { "Git no sabe quién eres. Corre esto una vez, con tus datos:\n  git config --global user.name \"Tu nombre\"\n  git config --global user.email \"tu@correo.com\"".into() } else { e })?; }
                    if self.git(&["push", "-q", "-u", "origin", "HEAD"]).is_err() { self.git(&["pull", "-q", "--rebase"])?; self.git(&["push", "-q", "-u", "origin", "HEAD"]).map_err(|e| format!("GitHub no aceptó la copia:\n{e}"))?; }
                    let aqui = self.git(&["rev-parse", "HEAD"])?; let rama = self.git(&["rev-parse", "--abbrev-ref", "HEAD"])?;
                    if !self.git(&["ls-remote", "origin", &format!("refs/heads/{rama}")])?.starts_with(&aqui) { return Err(distinto("La copia")); }
                }
            }
        }
        Ok(())
    }
    pub fn donde(&self) -> String { match self.sitio { Sitio::HuggingFace => format!("Hugging Face: {}/{}", self.base, self.a), Sitio::GitHub => format!("GitHub: {}", self.a), Sitio::Carpeta => format!("la carpeta {}", self.alla().display()) } }
}
