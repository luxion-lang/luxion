//! Luxion 5: lexer → parser → revisión → árbol. Sin dependencias.
pub mod expr; pub mod fiebre; pub mod generar; pub mod gpu; pub mod hilos; pub mod lexico; pub mod librerias; pub mod parser; pub mod puente; pub mod revisar; pub mod salida; pub mod tabla;
pub mod cifra;
pub mod web;
#[cfg(not(target_arch = "wasm32"))] pub mod servidor;
#[cfg(not(target_arch = "wasm32"))] pub mod afuera;
#[cfg(not(target_arch = "wasm32"))] pub mod proyecto;
#[cfg(not(target_arch = "wasm32"))] pub mod paquetes;
#[cfg(not(target_arch = "wasm32"))] pub mod qr;
#[cfg(not(target_arch = "wasm32"))] pub mod aprender; #[cfg(not(target_arch = "wasm32"))] pub mod entrenar; #[cfg(not(target_arch = "wasm32"))] pub mod respaldo; #[cfg(not(target_arch = "wasm32"))] pub mod subir;
pub mod exportar;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug)]
pub struct Msg(pub [String; 2]);
impl Msg { pub fn new(es: impl Into<String>, en: impl Into<String>) -> Msg { Msg([es.into(), en.into()]) } }

#[derive(Clone, Debug)]
pub struct Fallo { pub lin: usize, pub col: usize, pub len: usize, pub msg: Msg, pub sug: Option<String> }
#[derive(Clone, Debug)]
pub struct Nota { pub lin: usize, pub antes: String, pub despues: String }

pub struct Ctx {
    pub temp: f32,
    pub lineas: Vec<String>,
    pub servidor: bool,
    pub funcs: HashSet<String>,
    pub votos: [usize; 2],
    pub fallos: Vec<Fallo>,
    pub notas: Vec<Nota>,
    dado: u64,
    /// función del servidor → archivo donde vive
    pub remotas: HashMap<String, String>,
    /// función de un puente → (archivo, firma)
    pub puentes: HashMap<String, puente::Firma>,
    /// se compila para `luxion probar`
    pub pruebas: bool,
    /// librerías ya listas para juntarse, en orden
    pub librerias: Vec<(String, Vec<parser::Nodo>)>,
    /// nombre compartido por una librería → su nombre completo
    pub apellidos: HashMap<String, String>,
    /// lo que un servidor comparte en vivo: nombre → (archivo, si es lista)
    pub vivas: HashMap<String, (String, bool)>,
}

impl Ctx {
    pub fn idioma(&self) -> usize { (self.votos[1] > self.votos[0]) as usize }
    /// Cómo se le dice a un concepto en el idioma del archivo.
    pub fn palabra(&self, id: &str) -> String { tabla::frase(id).f[self.idioma()][0].split(' ').skip_while(|w| w.starts_with('[')).take_while(|w| w.chars().all(|c| c.is_alphabetic())).collect::<Vec<_>>().join(" ") }
    pub fn error(&mut self, lin: usize, col: usize, len: usize, msg: Msg, sug: Option<String>) {
        let l = &self.lineas[lin - 1];
        let (col, len) = if len == 0 { (l.chars().take_while(|c| c.is_whitespace()).count() + 1, l.trim().chars().count()) } else { (col, len) };
        if !self.fallos.iter().any(|f| f.lin == lin && f.col == col) { self.fallos.push(Fallo { lin, col, len, msg, sug }); }
    }
    fn posicion(&self, lin: usize, w: &str) -> Option<usize> {
        let l: Vec<char> = self.lineas[lin - 1].chars().collect();
        let p: Vec<char> = w.chars().collect();
        let borde = |c: Option<&char>| c.map_or(true, |c| !(c.is_alphanumeric() || *c == '_'));
        (0..(l.len() + 1).saturating_sub(p.len())).find(|&i| l[i..i + p.len()] == p[..] && borde(i.checked_sub(1).and_then(|j| l.get(j))) && borde(l.get(i + p.len())))
    }
    /// Error que señala una palabra concreta de la línea.
    pub fn en(&mut self, lin: usize, w: &str, msg: Msg, sug: Option<String>) {
        match self.posicion(lin, w) { Some(p) => self.error(lin, p + 1, w.chars().count(), msg, sug), None => self.error(lin, 0, 0, msg, sug) }
    }
    pub fn cambia_palabra(&self, lin: usize, w: &str, por: &str) -> String {
        let l = &self.lineas[lin - 1];
        match self.posicion(lin, w) { Some(p) => { let c: Vec<char> = l.chars().collect(); let a: String = c[..p].iter().collect(); let b: String = c[p + w.chars().count()..].iter().collect(); format!("{a}{por}{b}").trim().into() } None => l.trim().into() }
    }
    pub fn nota(&mut self, lin: usize, antes: &str, despues: &str) { self.notas.push(Nota { lin, antes: antes.into(), despues: despues.into() }); }
    pub fn azar(&mut self) -> f32 {
        self.dado = self.dado.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.dado;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 40) as f32 / (1u64 << 24) as f32
    }
}

pub struct Resultado { pub ctx: Ctx, pub arbol: Vec<parser::Nodo> }

/// `archivos` devuelve el contenido de un archivo vecino, si existe.
pub fn compila(nombre: &str, src: &str, archivos: &dyn Fn(&str) -> Option<String>, temp: f32, semilla: u64) -> Resultado {
    let mut c = Ctx { temp, lineas: src.lines().map(String::from).collect(), servidor: nombre.ends_with(".lxp"), funcs: HashSet::new(), votos: [0; 2], fallos: vec![], notas: vec![], dado: semilla, remotas: HashMap::new(), puentes: HashMap::new(), pruebas: false, librerias: vec![], apellidos: HashMap::new(), vivas: HashMap::new() };
    let mut f: HashMap<String, (usize, &'static str)> = HashMap::new();
    let mut faltan = vec![];
    for (i, l) in c.lineas.iter().enumerate() {
        let Some(n) = lexico::leer(l).ok().and_then(|k| parser::casar(&k, &c.funcs).ok()) else { continue };
        if n.id == "puente" {
            let (Some(parser::V::Exp(expr::Ex::Txt(t))), m) = (n.get('t'), n.nom('f').unwrap().to_string()) else { continue };
            if !["rust", "c++", "js", "javascript", "python"].contains(&t.to_lowercase().as_str()) { faltan.push((i + 1, format!("\"{t}\""), Msg::new(format!("No conozco el lenguaje {t}."), format!("Unknown language {t}.")))); continue; }
            if t.to_lowercase() != "rust" { faltan.push((i + 1, format!("\"{t}\""), Msg::new("Este puente todavía no está disponible. Por ahora solo Rust.", "This bridge is not available yet. Only Rust for now."))); continue; }
            match archivos(&format!("{m}.rs")) {
                Some(s) => for (g, r) in puente::firmas(&m, &s) { f.insert(g.clone(), (r.pide.len(), "puente")); c.puentes.insert(g, r); },
                None => faltan.push((i + 1, m.clone(), Msg::new(format!("No encuentro el archivo {m}.rs."), format!("Cannot find the file {m}.rs.")))),
            }
            continue;
        }
        if n.id != "usar" { continue; }
        let m = n.nom('f').unwrap();
        if tabla::OFICIALES.contains(&m) { continue; }
        match archivos(&format!("{m}.lxp")) {
            Some(_) if c.servidor => faltan.push((i + 1, m.to_string(), Msg::new("Un servidor no puede usar a otro servidor. Pon lo que comparten en un .lux.", "A server cannot use another server. Put what they share in a .lux file."))),
            Some(s) => for (g, q, id) in parser::firmas(&s) { if id == "ficha" { continue; } if id == "viva" { c.vivas.insert(g, (m.into(), q == 1)); continue; } if id == "compartir" { c.remotas.insert(g.clone(), m.into()); } f.insert(g, (q, if id == "funcion" { "privada" } else { "servidor" })); },
            None => match libreria(m, archivos) {
                Ok((r, firmas)) => {
                    for (g, q, id) in firmas {
                        if id == "viva" { continue; } if id == "compartir" { c.apellidos.insert(g.clone(), format!("{m}_{g}")); f.insert(g, (q, "libreria")); } else if id == "funcion" { f.entry(g).or_insert((q, "privada")); }
                    }
                    for l in r.ctx.librerias { if !c.librerias.iter().any(|x| x.0 == l.0) { c.librerias.push(l); } }
                    if !c.librerias.iter().any(|x| x.0 == m) { c.librerias.push((m.to_string(), r.arbol)); }
                }
                Err(e) => faltan.push((i + 1, m.to_string(), e)),
            },
        }
    }
    for (g, q, id) in parser::firmas(src) { if id == "viva" { continue; } c.remotas.remove(&g); c.apellidos.remove(&g); f.insert(g, (q, if id == "ficha" { "ficha" } else { "" })); }
    for (a, b, q) in tabla::GENERALES { for n in [a, b] { f.entry(n.into()).or_insert((q, "general")); } }
    if c.servidor { for n in ["pedir", "request"] { f.entry(n.into()).or_insert((9, "pedir")); } }
    if c.servidor { for (a, b, q) in tabla::PROPIAS { for n in [a, b] { f.entry(n.into()).or_insert((q, "propia")); } } }
    c.funcs = f.keys().cloned().collect();
    let mut arbol = parser::analiza(&mut c);
    for (l, w, m) in faltan { c.en(l, &w, m, None); }
    revisar::revisa(&mut c, f, &mut arbol);
    c.fallos.sort_by_key(|f| (f.lin, f.col));
    c.notas.sort_by_key(|n| n.lin);
    Resultado { ctx: c, arbol }
}

/// Un .lux que se usa desde otro: el archivo vecino o, si no hay, el paquete instalado.
fn libreria(m: &str, archivos: &dyn Fn(&str) -> Option<String>) -> Result<(Resultado, Vec<(String, usize, &'static str)>), Msg> {
    thread_local! { static CADENA: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(vec![]) }; }
    if CADENA.with(|c| c.borrow().iter().any(|x| x == m)) { return Err(Msg::new(format!("{m} se usa a sí mismo, en círculo."), format!("{m} uses itself, in a circle."))); }
    let paq = archivos(&format!("paquetes/{m}.lpm"));
    let (src, paq) = match archivos(&format!("{m}.lux")) {
        Some(s) => (s, None),
        None => {
            let t = paq.ok_or(Msg::new(format!("No encuentro {m}. Si es un paquete, instálalo con: luxion instalar {m}"), format!("Cannot find {m}. If it is a package, install it with: luxion instalar {m}")))?;
            let p = librerias::lee_paquete(&t).filter(|p| p.nombre == m).ok_or(Msg::new(format!("El paquete {m} está dañado o cambió desde que se instaló. Vuelve a instalarlo: luxion instalar {m}"), format!("The package {m} is damaged or changed since it was installed. Install it again: luxion instalar {m}")))?;
            (p.archivos.iter().find(|a| a.0 == format!("{m}.lux")).unwrap().1.clone(), Some(p))
        }
    };
    // un paquete ve sus propios archivos y otros paquetes, pero no los de tu proyecto
    let suyos = |n: &str| match &paq { Some(p) => p.archivos.iter().find(|a| a.0 == n).map(|a| a.1.clone()).or_else(|| n.starts_with("paquetes/").then(|| archivos(n)).flatten()), None => archivos(n) };
    CADENA.with(|c| c.borrow_mut().push(m.into()));
    let mut r = compila(&format!("{m}.lux"), &src, &suyos, 0.0, 0);
    CADENA.with(|c| c.borrow_mut().pop());
    if r.ctx.fallos.is_empty() {
        const DEFINE: [&str; 11] = ["funcion", "compartir", "ficha", "variable", "fijo", "suma", "lista", "probar", "usar", "", "#"];
        if let Some(n) = r.arbol.iter().find(|n| !DEFINE.contains(&n.id)) { let l = n.lin; r.ctx.error(l, 0, 0, Msg::new("un archivo que se usa desde otro solo puede definir cosas, no hacerlas.", "a file used from another one can only define things, not do them."), None); }
        if !r.ctx.remotas.is_empty() { r.ctx.error(1, 0, 0, Msg::new("una librería no puede usar un servidor.", "a library cannot use a server."), None); }
    }
    if let Some(f) = r.ctx.fallos.first() { return Err(Msg::new(format!("{m}.lux tiene un error en la línea {}: {}", f.lin, f.msg.0[0]), format!("{m}.lux has an error on line {}: {}", f.lin, f.msg.0[1]))); }
    r.arbol = r.propio();
    librerias::apellida(m, &mut r.arbol, librerias::OTRO);
    Ok((r, parser::firmas(&src)))
}

impl Resultado {
    /// Su árbol, con los nombres completos de lo que toma de librerías.
    fn propio(&self) -> Vec<parser::Nodo> {
        let mut v = self.arbol.clone();
        librerias::renombra(&mut v, &|c, n| if c == 'l' { self.ctx.apellidos.get(n).cloned() } else { None }, 0);
        if !self.ctx.servidor { for n in &mut v { if n.id == "compartir" { n.id = "funcion"; } } }
        v
    }
    /// Todo el programa: primero las librerías, luego lo suyo.
    pub fn completo(&self) -> Vec<parser::Nodo> { self.ctx.librerias.iter().flat_map(|l| l.1.clone()).chain(self.propio()).collect() }
    /// Lo mismo, con los hilos ya desarmados: así lo reciben quienes generan código.
    pub fn bajo(&self) -> Vec<parser::Nodo> { hilos::baja(self.completo(), &self.ctx.vivas.keys().cloned().collect::<Vec<_>>()) }
    /// El programa en WebAssembly. Lo que aún no se puede ejecutar queda como error normal.
    pub fn programa(&mut self) -> Option<generar::Programa> {
        if !self.ctx.fallos.is_empty() { return None; }
        match generar::genera(&self.bajo(), &self.ctx) { Ok(p) => Some(p), Err((l, m)) => { self.ctx.error(if l > librerias::OTRO { 1 } else { l }, 0, 0, m, None); None } }
    }
}

/// Lee proyecto.lxc. Siempre en serio: aquí no hay fiebre.
pub fn config(src: &str) -> Result<f32, Fallo> {
    let mut t = 0.0;
    for (i, l) in src.lines().enumerate() {
        let s = l.trim();
        let col = l.chars().take_while(|c| c.is_whitespace()).count() + 1;
        let falla = |col, len, es: String, en: String, sug: &str| Err(Fallo { lin: i + 1, col, len, msg: Msg::new(es, en), sug: Some(sug.into()).filter(|s: &String| !s.is_empty()) });
        if s.is_empty() || s.starts_with("//") || s.starts_with('#') { continue; }
        if let Some((k, v)) = s.split_once('=') {
            let (k, v) = (k.trim(), v.trim());
            if k != "lux.temperature.value" && k != "lux.temperatura.valor" {
                let sug = if fiebre::parecido(k, "lux.temperature.value") > 0.6 { format!("lux.temperature.value = {v}") } else { String::new() };
                return falla(col, k.chars().count(), format!("No existe la opción {k}."), format!("There is no option {k}."), &sug);
            }
            let p = l.chars().count() - l.trim_end().chars().rev().take_while(|c| !c.is_whitespace() && *c != '=').count() + 1;
            match v.parse::<f32>() {
                Ok(n) if (0.0..=1.0).contains(&n) => t = n,
                Ok(n) => return falla(p, v.len(), "La temperatura va de 0 a 1.".into(), "Temperature goes from 0 to 1.".into(), &format!("{k} = {}", if n > 1.0 { 1 } else { 0 })),
                _ => return falla(p, v.chars().count().max(1), "La temperatura es un número de 0 a 1.".into(), "Temperature is a number from 0 to 1.".into(), ""),
            }
        }
    }
    Ok(t)
}

/// El reporte en texto, serio: dónde está, qué pasó y cómo arreglarlo.
pub fn reporte(archivo: &str, lineas: &[String], f: &[Fallo], l: usize) -> String {
    let w = |es: &'static str, en: &'static str| if l == 0 { es } else { en };
    let mut r = if l == 0 { format!("Error en {archivo}: no se compiló.\n") } else { format!("Error in {archivo}: not compiled.\n") };
    for x in f {
        let cruda = &lineas[x.lin - 1];
        let sang = cruda.chars().take_while(|c| c.is_whitespace()).count();
        r += &format!("\n{} {}, {} {}\n    {}\n    {}{}\n{}\n", w("Línea", "Line"), x.lin, w("columna", "column"), x.col, cruda.trim(), " ".repeat(x.col.saturating_sub(sang + 1)), "^".repeat(x.len.max(1)), x.msg.0[l]);
        if let Some(s) = &x.sug { r += &format!("{}: {}\n", w("Sugerencia", "Suggestion"), if s.contains('\n') { format!("\n    {}", s.replace('\n', "\n    ")) } else { s.clone() }); }
    }
    let n = f.len();
    r + &if l == 0 { format!("\n{n} {}.\n", if n == 1 { "error encontrado" } else { "errores encontrados" }) } else { format!("\n{n} error{} found.\n", if n == 1 { "" } else { "s" }) }
}
