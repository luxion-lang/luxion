//! Corre un .lxp fuera del navegador y atiende HTTP. wasmi ejecuta el WASM.
use crate::{cifra, generar::{MOTOR_DATOS}};
use std::{collections::HashMap, fs, io::{BufRead, BufReader, Read, Write}, net::{TcpListener, TcpStream}, path::PathBuf, sync::{Arc, Condvar, Mutex}, time::Duration};
use wasmi::{Caller, Engine, Instance, Linker, Memory, Module, Store, TypedFunc};

#[derive(Default)]
struct Casa {
    mem: Option<Memory>,
    pide: Option<TypedFunc<u32, u32>>,
    lanza: Option<TypedFunc<i64, ()>>,
    estado: i32,
    archivo: PathBuf,
    datos: HashMap<String, String>,
    sucio: bool,
    relojes: Vec<(u64, u32, i32)>,
    puentes: Vec<Instance>,
    vivos: Vivos,
    aviso: bool,
    receta: Arc<Receta>,
    hilos: HashMap<i64, Hilo>,
    van: i64,
    /// el hilo que toca esperar, y lo que sigue después
    prox: i64,
    espera: Option<(Hilo, u32, i32)>,
    tarde: Option<String>,
}
/// Lo que un hilo respondió, cuando termine.
#[derive(Clone, Default)]
struct Hilo(Arc<(Mutex<Option<Result<String, String>>>, Condvar)>);
static ANDAN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
impl Hilo {
    fn echa(f: impl FnOnce() -> Result<String, String> + Send + 'static) -> Hilo {
        use std::sync::atomic::Ordering::Relaxed;
        let h = Hilo::default(); let g = h.clone();
        if ANDAN.fetch_add(1, Relaxed) >= 200 { ANDAN.fetch_sub(1, Relaxed); *g.0.0.lock().unwrap() = Some(Err("Hay demasiados hilos trabajando. Intenta en un momento.".into())); return h; }
        std::thread::spawn(move || {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or(Err("El hilo falló.".into()));
            ANDAN.fetch_sub(1, Relaxed); *g.0.0.lock().unwrap() = Some(r); g.0.1.notify_all();
        });
        h
    }
    fn termina(&self) -> Result<String, String> { let g = self.0.0.lock().unwrap(); self.0.1.wait_while(g, |r| r.is_none()).unwrap().clone().unwrap() }
}
/// Llama a una función compartida. Mientras espera a un hilo, suelta la máquina para que pasen los demás.
pub fn atiende_llamada(q: &Mutex<Maquina>, f: &str, datos: &str) -> Result<(i32, String), (i32, String)> {
    let toma = || q.lock().unwrap_or_else(|e| e.into_inner());
    let mut g = toma();
    g.s.data_mut().espera = None;
    let mut r = g.llama(f, datos);
    while let (Ok(_), Some((h, f, c))) = (&r, g.s.data_mut().espera.take()) { drop(g); let _ = h.termina(); g = toma(); r = g.sigue(f, c); }
    r
}
/// Lo que se comparte en vivo: (versión, nombre → JSON). Versión 0: el servidor ya se fue.
#[derive(Clone, Default)]
pub struct Vivos(Arc<(Mutex<(u64, std::collections::BTreeMap<String, String>)>, Condvar)>);
impl Casa {
    /// Una línea por dato recordado: nombre, tabulador, JSON.
    fn guarda(&mut self) {
        if !std::mem::take(&mut self.sucio) { return; }
        let t: String = self.datos.iter().map(|(k, v)| format!("{k}\t{v}\n")).collect();
        let tmp = self.archivo.with_extension("tmp");
        if let Err(e) = fs::write(&tmp, t).and_then(|_| fs::rename(&tmp, &self.archivo)) { eprintln!("No se pudo guardar {}: {e}", self.archivo.display()); }
    }
}

/// Lo que se necesita para levantar un .lxp.
#[derive(Clone, Default)]
pub struct Receta { pub nombre: String, pub wasm: Vec<u8>, pub rutas: Vec<(String, String, String)>, pub puentes: Vec<Vec<u8>> }

pub struct Maquina { pub linea: i32, pub pruebas: bool, s: Store<Casa>, m: Instance, p: Instance, rutas: Vec<(String, String, String)>, nombre: String }

type R<T> = Result<T, wasmi::Error>;
fn txt(c: &impl wasmi::AsContext<Data = Casa>, p: u32) -> String {
    let Some(m) = c.as_context().data().mem else { return String::new() };
    let d = m.data(c);
    let p = p as usize;
    let n = d.get(p..p + 4).map_or(0, |b| u32::from_le_bytes(b.try_into().unwrap())) as usize;
    String::from_utf8_lossy(d.get(p + 8..p + 8 + n).unwrap_or(&[])).into_owned()
}
fn mete(mut c: impl wasmi::AsContextMut<Data = Casa>, s: &str) -> R<u32> {
    let (f, m) = { let d = c.as_context(); let d = d.data(); (d.pide.unwrap(), d.mem.unwrap()) };
    let p = f.call(&mut c, s.len() as u32)?;
    m.write(&mut c, p as usize + 8, s.as_bytes()).map_err(|e| wasmi::Error::new(e.to_string()))?;
    Ok(p)
}

impl Drop for Maquina { fn drop(&mut self) { let v = self.s.data().vivos.clone(); if let Ok(mut g) = v.0.0.lock() { g.0 = 0; } v.0.1.notify_all(); } }

impl Maquina {
    pub fn vivos(&self) -> Vivos { self.s.data().vivos.clone() }
    pub fn nueva(r: &Receta, carpeta: &std::path::Path) -> R<Maquina> { Self::levanta(&Arc::new(r.clone()), Some(carpeta)) }
    /// Sin carpeta es un hilo: prepara la memoria, pero no corre el programa ni toca los datos guardados.
    fn levanta(r: &Arc<Receta>, carpeta: Option<&std::path::Path>) -> R<Maquina> {
        let e = Engine::default();
        let archivo = carpeta.map_or(PathBuf::new(), |c| c.join(format!("{}.datos", r.nombre)));
        let datos = fs::read_to_string(&archivo).unwrap_or_default().lines().filter_map(|l| l.split_once('\t')).map(|(a, b)| (a.to_string(), b.to_string())).collect();
        let mut s = Store::new(&e, Casa { archivo, datos, receta: r.clone(), vivos: Vivos(Arc::new((Mutex::new((1, Default::default())), Condvar::new()))), ..Casa::default() });
        let mut l = <Linker<Casa>>::new(&e);
        let m = l.instantiate_and_start(&mut s, &Module::new(&e, MOTOR_DATOS)?)?;
        s.data_mut().mem = m.get_memory(&s, "memory");
        s.data_mut().pide = Some(m.get_typed_func(&s, "pide")?);
        s.data_mut().lanza = Some(m.get_typed_func(&s, "lanza")?);
        for b in &r.puentes { let i = l.instantiate_and_start(&mut s, &Module::new(&e, b)?)?; s.data_mut().puentes.push(i); }
        l.instance(&mut s, "m", m)?;
        // en el servidor no hay página: estas no hacen nada
        l.func_wrap("h", "crea", |_: i32, _: i32| 0i32)?;
        l.func_wrap("h", "pon", |_: i32, _: i32, _: i32, _: i32| {})?;
        l.func_wrap("h", "lee", |c: Caller<Casa>, _: i32| mete(c, ""))?;
        l.func_wrap("h", "oye", |_: i32, _: i32, _: i32, _: i32| {})?;
        l.func_wrap("h", "ve", |_: i32, _: i32| {})?;
        l.func_wrap("h", "ir", |_: i32| {})?;
        l.func_wrap("h", "llama", |c: Caller<Casa>, _: i32, _: i32| mete(c, "null"))?;
        l.func_wrap("h", "juega", |c: Caller<Casa>, _: i32, _: i32| mete(c, "null"))?;
        l.func_wrap("h", "di", |c: Caller<Casa>, _: i32, p: u32, _: i32| println!("{}", txt(&c, p - 8)))?;
        l.func_wrap("h", "estado", |mut c: Caller<Casa>, k: i32| c.data_mut().estado = k)?;
        l.func_wrap("h", "cada", |mut c: Caller<Casa>, ms: i32, f: u32, e: i32| { let d = c.data_mut(); if ms == -2 { d.espera = d.hilos.get(&d.prox).cloned().map(|h| (h, f, e)); return; } d.relojes.push((ms.max(25) as u64, f, e)) })?;
        l.func_wrap("h", "hila", |mut c: Caller<Casa>, q: i32, a: u32| -> R<u32> {
            let a = txt(&c, a);
            let n = |a: &str| a.trim_matches(['[', ']', '"']).parse::<f64>().unwrap_or(0.0);
            let r: Result<String, String> = match q {
                6 | 7 => {
                    let h = if q == 7 { let s = n(&a).clamp(0.0, 86400.0); Hilo::echa(move || { std::thread::sleep(Duration::from_secs_f64(s)); Ok("null".into()) }) } else {
                        let r = c.data().receta.clone();
                        let i = a.find("\",").unwrap_or(2); let (f, d) = (a[2..i].to_string(), a[i + 2..a.len() - 1].to_string());
                        Hilo::echa(move || { let mut m = Maquina::levanta(&r, None).map_err(|e| e.to_string())?; m.pruebas = true; m.llama(&f, &d).map(|r| r.1).map_err(|e| e.1) })
                    };
                    let d = c.data_mut(); d.van += 1; let v = d.van; d.hilos.insert(v, h); Ok(v.to_string())
                }
                9 => { let k = n(&a) as i64; let d = c.data_mut(); d.prox = k; if d.hilos.contains_key(&k) { Ok("null".into()) } else { Err("Aquí se esperaba un hilo.".into()) } }
                10 => { c.data_mut().tarde = Some(a); Ok("null".into()) }
                _ => match c.data().hilos.get(&(n(&a) as i64)).cloned() { Some(h) => h.termina(), None => Err("Ese hilo ya no existe.".into()) },
            };
            match r { Ok(t) => mete(&mut c, &t), Err(e) => { let p = mete(&mut c, &e)?; let f = c.data().lanza.unwrap(); f.call(&mut c, (0xFFF9i64 << 48) | p as i64)?; mete(&mut c, "null") } }
        })?;
        l.func_wrap("h", "trae", |mut c: Caller<Casa>, k: u32| -> R<u32> { let k = txt(&c, k); match c.data().datos.get(&k).cloned() { Some(v) => mete(&mut c, &v), None => Ok(0) } })?;
        l.func_wrap("h", "deja", |mut c: Caller<Casa>, k: u32, v: u32| { let (k, v) = (txt(&c, k), txt(&c, v)); let d = c.data_mut(); if let Some(k) = k.strip_prefix('=') { d.vivos.0.0.lock().unwrap().1.insert(k.into(), v); d.aviso = true; return; } if d.datos.get(&k) != Some(&v) { d.datos.insert(k, v); d.sucio = true; } })?;
        l.func_wrap("h", "mundo", |c: Caller<Casa>, q: i32| mete(c, &if q > 2 { "null".into() } else if q == 0 { crate::afuera::azar().to_string() } else { crate::afuera::fecha(q == 1) }))?;
        l.func_wrap("h", "cifra", |mut c: Caller<Casa>, q: i32, a: u32, b: u32| -> R<u32> {
            let r = match q { 0 => format!("\"{}\"", cifra::cifrar(&txt(&c, a))), 1 => cifra::coincide(&txt(&c, a), &txt(&c, b)).to_string(), 2 => format!("\"{}\"", cifra::hex(&cifra::azar())),
                n => {
                    let (a, b) = (txt(&c, a), txt(&c, b));
                    let r = if n == 3 { crate::afuera::secreto(&a).map(|s| crate::web::j(&s)) } else { crate::afuera::pedir(&a, &b) };
                    match r { Ok(r) => r, Err(m) => { let p = mete(&mut c, &m)?; let f = c.data().lanza.unwrap(); f.call(&mut c, (0xFFF9i64 << 48) | p as i64)?; "null".into() } }
                }
            };
            mete(&mut c, &r)
        })?;
        l.func_wrap("h", "puente", |mut c: Caller<Casa>, n: u32, a: u32| -> R<u32> {
            let (n, a) = (format!("lux_{}", txt(&c, n)), txt(&c, a));
            let v: Vec<wasmi::Val> = a.trim_matches(['[', ']']).split(',').filter(|x| !x.is_empty()).map(|x| wasmi::Val::from(match x.trim_matches('"') { "true" => 1.0, x => x.parse::<f64>().unwrap_or(0.0) })).collect();
            let f = c.data().puentes.clone().iter().find_map(|i| i.get_func(&c, &n));
            let mut r = [wasmi::Val::from(0.0f64)];
            if let Some(f) = f { f.call(&mut c, &v, &mut r)?; }
            let r = r[0].f64().map_or(0.0, f64::from);
            mete(&mut c, &if r.is_finite() { r.to_string() } else { "null".into() })
        })?;
        let p = l.instantiate_and_start(&mut s, &Module::new(&e, &r.wasm[..])?)?;
        let mut x = Maquina { linea: 0, pruebas: false, s, m, p, rutas: r.rutas.clone(), nombre: r.nombre.clone() };
        if carpeta.is_none() { x.p.get_typed_func::<(), ()>(&x.s, "hila")?.call(&mut x.s, ())?; return Ok(x); }
        let ini: TypedFunc<(), ()> = x.p.get_typed_func(&x.s, "inicio")?;
        let r = ini.call(&mut x.s, ());
        if let Err((_, e)) = x.termina(r.map(|_| String::new())) { eprintln!("{}.lxp: {e}", x.nombre); }
        Ok(x)
    }
    fn m<A: wasmi::WasmParams, B: wasmi::WasmResults>(&mut self, n: &str, a: A) -> R<B> { self.m.get_typed_func::<A, B>(&self.s, n)?.call(&mut self.s, a) }

    /// Revisa si falló, guarda lo recordado y limpia la memoria.
    fn termina(&mut self, r: R<String>) -> Result<String, (i32, String)> {
        let linea: i32 = self.m("linea", ()).unwrap_or(0);
        self.linea = linea;
        let c: i32 = self.m("olvida", ()).unwrap_or(0);
        let motivo = if c == 6 { self.m::<_, i64>("motivo", ()).map(|v| txt(&self.s, v as u32)).unwrap_or_default() } else { String::new() };
        if let Ok(f) = self.p.get_typed_func::<(), ()>(&self.s, "pinta") { let _ = f.call(&mut self.s, ()); }
        let _ = self.m::<_, ()>("limpia", ());
        self.s.data_mut().guarda();
        if std::mem::take(&mut self.s.data_mut().aviso) { let v = self.s.data().vivos.clone(); v.0.0.lock().unwrap().0 += 1; v.0.1.notify_all(); }
        match (r, c) {
            (Err(e), _) => { eprintln!("{}.lxp: {e}", self.nombre); Err((500, "El servidor falló.".into())) }
            (Ok(_), 6) => { let k = self.s.data().estado; if k < 400 && !self.pruebas { eprintln!("{}.lxp, línea {}: {motivo}", self.nombre, donde(linea)); } Err((if k < 400 { 502 } else { k }, motivo)) }
            (Ok(t), 0) => Ok(t),
            (_, c) => {
                let m = ["", "se esperaba un número", "no se puede dividir entre cero", "se esperaba una lista", "no se le puede añadir eso", "la repetición no termina nunca", "", "no existe ese dato", "las medidas de estas matrices no cuadran"][c as usize % 9];
                if !self.pruebas { eprintln!("{}.lxp, línea {}: {m}.", self.nombre, donde(linea)); }
                Err((500, if self.pruebas { format!("Falló: {m}.") } else { "El servidor falló.".into() }))
            }
        }
    }
    /// `lista`: si el primer dato ya es la lista completa. Si no, cada dato es un valor.
    fn entra(&mut self, salida: &str, datos: &[String], lista: bool) -> Result<(i32, String), (i32, String)> {
        let Ok(f) = self.p.get_typed_func::<i64, i64>(&self.s, salida) else { return Err((404, "No existe.".into())) };
        self.s.data_mut().estado = 200;
        let mut va = || -> R<String> {
            let mut l: i64 = self.m("lista", datos.len() as u32)?;
            for d in datos { let p = mete(&mut self.s, d)?; let v: i64 = self.m("de_json", p)?; if lista { l = v } else { l = self.m("mete", (l, v))? } }
            let r = f.call(&mut self.s, l)?;
            Ok(txt(&self.s, r as u32))
        };
        let r = va();
        let r = self.termina(r)?;
        Ok((self.s.data().estado, r))
    }
    pub fn llama(&mut self, f: &str, datos: &str) -> Result<(i32, String), (i32, String)> { self.entra(&format!("s:{f}"), &[datos.to_string()], true) }
    /// Corre los bloques `probar`, por su línea.
    pub fn prueba(&mut self, lin: usize) -> Result<(), (i32, String)> { self.entra(&format!("p:{lin}"), &[], false).map(|_| ()).map_err(|e| (self.linea, e.1)) }
    /// Atiende una `ruta`, si alguna calza.
    pub fn ruta(&mut self, metodo: &str, camino: &str, cuerpo: &str) -> Option<Result<(i32, String), (i32, String)>> {
        let c: Vec<&str> = camino.trim_matches('/').split('/').collect();
        let (s, v) = self.rutas.iter().find_map(|(m, r, s)| {
            let r: Vec<&str> = r.trim_matches('/').split('/').collect();
            (m == metodo && r.len() == c.len() && r.iter().zip(&c).all(|(a, b)| a.starts_with(':') || a == b))
                .then(|| (s.clone(), r.iter().zip(&c).filter(|x| x.0.starts_with(':')).map(|x| crate::web::j(&decodifica(x.1))).collect::<Vec<_>>()))
        })?;
        let mut d = vec![if cuerpo.trim().is_empty() { "null".into() } else { cuerpo.to_string() }];
        d.extend(v);
        Some(self.entra(&s, &d, false))
    }
    fn sigue(&mut self, f: u32, e: i32) -> Result<(i32, String), (i32, String)> {
        self.s.data_mut().tarde = None; self.s.data_mut().estado = 200;
        let r = self.toca(f, e);
        self.termina(r.map(|_| String::new()))?;
        Ok((self.s.data().estado, self.s.data_mut().tarde.take().unwrap_or("null".into())))
    }
    pub fn relojes(&mut self) -> Vec<(u64, u32, i32)> { std::mem::take(&mut self.s.data_mut().relojes) }
    fn toca(&mut self, f: u32, e: i32) -> R<()> { let t = self.p.get_table(&self.s, "t"); let f = t.and_then(|t| t.get(&self.s, f as u64)).and_then(|v| match v { wasmi::Ref::Func(f) => f.val().copied(), _ => None }); match f { Some(f) => f.typed::<i32, ()>(&self.s)?.call(&mut self.s, e), None => Ok(()) } }
    pub fn suena(&mut self, f: u32, e: i32) {
        let r = self.toca(f, e);
        let _ = self.termina(r.map(|_| String::new()));
    }
}

pub fn tipo(n: &str) -> &'static str {
    match n.rsplit('.').next().unwrap_or("").to_ascii_lowercase().as_str() { "jpg" | "jpeg" => "image/jpeg", "png" => "image/png", "gif" => "image/gif", "webp" => "image/webp", "svg" => "image/svg+xml", "mp3" => "audio/mpeg", "wav" => "audio/wav", "ogg" => "audio/ogg", "m4a" => "audio/mp4", "mp4" => "video/mp4", "webm" => "video/webm", "pdf" => "application/pdf", "txt" | "csv" => "text/plain; charset=utf-8", "json" => "application/json", "woff2" => "font/woff2", _ => "application/octet-stream" }
}
fn donde(l: i32) -> String { if l > 1_000_000 { format!("{} de una librería", l % 1_000_000) } else { l.to_string() } }
fn decodifica(s: &str) -> String {
    let (b, mut v, mut i) = (s.as_bytes(), vec![], 0);
    while i < b.len() {
        if b[i] == b'%' { if let Some(x) = s.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok()) { v.push(x); i += 3; continue; } }
        v.push(b[i]); i += 1;
    }
    String::from_utf8_lossy(&v).into_owned()
}

/// Lo que se está sirviendo ahora. `luxion vivo` lo cambia por otro sin apagar nada.
#[derive(Default)]
pub struct Sitio { pub paginas: HashMap<String, String>, pub maquinas: HashMap<String, Arc<Mutex<Maquina>>>, pub vivos: HashMap<String, Vivos>, pub archivos: HashMap<String, Arc<Vec<u8>>>, pub subidas: Option<PathBuf>, pub version: u64 }
#[derive(Default)]
pub struct Turno { pub s: Mutex<Sitio>, pub cambio: Condvar, /** si hay, solo entra quien lo traiga */ pub pase: Option<String> }

/// Pone a andar los `cada` de una máquina. Se callan solos cuando la máquina ya no se usa.
pub fn anda(m: Maquina) -> Arc<Mutex<Maquina>> {
    let mut m = m;
    let r = m.relojes();
    let m = Arc::new(Mutex::new(m));
    for (ms, f, e) in r {
        let d = Arc::downgrade(&m);
        std::thread::spawn(move || loop { std::thread::sleep(Duration::from_millis(ms)); let Some(m) = d.upgrade() else { return }; if let Ok(mut m) = m.lock() { m.suena(f, e) }; });
    }
    m
}

pub fn atiende(l: TcpListener, t: Arc<Turno>, publico: bool) {
    static ABIERTAS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    use std::sync::atomic::Ordering::Relaxed;
    struct Una; impl Drop for Una { fn drop(&mut self) { ABIERTAS.fetch_sub(1, Relaxed); } }
    for c in l.incoming().flatten() {
        // más de esto no es una visita, es un ataque
        if ABIERTAS.fetch_add(1, Relaxed) > 1000 { ABIERTAS.fetch_sub(1, Relaxed); continue; }
        let una = Una;
        let t = t.clone();
        let _ = std::thread::Builder::new().stack_size(1 << 20).spawn(move || { let _una = una; let _ = conexion(c, &t, publico); });
    }
}

fn conexion(c: TcpStream, t: &Turno, publico: bool) -> std::io::Result<()> {
    c.set_read_timeout(Some(Duration::from_secs(10)))?;
    c.set_write_timeout(Some(Duration::from_secs(30)))?;
    let mut w = c.try_clone()?;
    let mut r = BufReader::new(c.take(5 << 20));
    let mut l = String::new();
    r.read_line(&mut l)?;
    let mut p = l.split_whitespace();
    let (metodo, url) = (p.next().unwrap_or("").to_string(), p.next().unwrap_or("/").to_string());
    let (mut largo, mut host, mut origen, mut json, mut jpeg, mut galleta) = (0usize, String::new(), None, false, false, String::new());
    loop {
        l.clear();
        if r.read_line(&mut l)? == 0 || l.trim().is_empty() { break; }
        let Some((k, v)) = l.split_once(':') else { continue };
        let v = v.trim().to_string();
        match k.to_ascii_lowercase().as_str() { "content-length" => largo = v.parse().unwrap_or(0), "host" => host = v, "origin" => origen = Some(v), "content-type" => { json = v.starts_with("application/json"); jpeg = v == "image/jpeg" } "cookie" => galleta = v, _ => {} }
    }
    let mut crudo = w.try_clone()?;
    let mut manda = |k: i32, tipo: &str, b: &str| -> std::io::Result<()> {
        let n = match k { 200 => "OK", 201 => "Created", 400 => "Bad Request", 403 => "Forbidden", 404 => "Not Found", 413 => "Payload Too Large", 500 => "Internal Server Error", _ => "Status" };
        write!(w, "HTTP/1.1 {k} {n}\r\nContent-Type: {tipo}; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nX-Frame-Options: SAMEORIGIN\r\nConnection: close\r\n\r\n", b.len())?;
        if metodo != "HEAD" { w.write_all(b.as_bytes())?; }
        w.flush()
    };
    const J: &str = "application/json";
    let falla = |m: &str| format!("{{\"error\":{}}}", crate::web::j(m));
    // solo la propia página puede llamar, y en modo local solo desde esta computadora
    let casa = host.rsplit_once(':').map_or(host.as_str(), |x| x.0);
    let ajeno = origen.is_some_and(|o| o.split_once("://").map_or("", |x| x.1) != host);
    if !publico && !["localhost", "127.0.0.1"].contains(&casa) { return manda(403, J, &falla("Este servidor solo atiende a esta computadora.")); }
    if largo > if url == "/_lux-subir" { 4 << 20 } else { 1 << 20 } { return manda(413, J, &falla("Es demasiado grande.")); }
    let mut b = vec![0; largo];
    r.read_exact(&mut b)?;
    let cuerpo = String::from_utf8_lossy(&b).into_owned();
    let (camino, busca) = url.split_once('?').unwrap_or((&url, ""));
    if let Some(pase) = &t.pase {
        // el QR trae el pase; se cambia por una galleta para que no se quede en la barra de direcciones
        if camino == "/" && busca == format!("pase={pase}") { return write!(crudo, "HTTP/1.1 303 See Other\r\nLocation: /\r\nSet-Cookie: lux={pase}; HttpOnly; SameSite=Lax; Path=/\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"); }
        if !["localhost", "127.0.0.1"].contains(&casa) && !galleta.split(';').any(|g| g.trim() == format!("lux={pase}")) { return manda(403, "text/plain", "Escanea el código QR para entrar."); }
    }
    if let Some(m) = camino.strip_prefix("/_lux-vivo/") {
        let Some(v) = t.s.lock().unwrap().vivos.get(m).cloned() else { return manda(404, J, &falla("No existe.")) };
        write!(crudo, "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-store\r\nX-Accel-Buffering: no\r\nConnection: close\r\n\r\nretry: 1000\n\n")?;
        let (mut visto, (m, c)) = (0, &*v.0);
        loop {
            let g = m.lock().unwrap();
            let g = c.wait_timeout_while(g, Duration::from_secs(15), |g| g.0 == visto && g.0 != 0).unwrap().0;
            let (n, d) = (g.0, if g.0 != visto { g.1.iter().map(|(k, v)| format!("{}:{v}", crate::web::j(k))).collect::<Vec<_>>().join(",") } else { String::new() });
            drop(g);
            if n == 0 { return Ok(()); }
            if n == visto { write!(crudo, ": aquí sigo\n\n")? } else { write!(crudo, "data: {{{d}}}\n\n")? }
            crudo.flush()?;
            visto = n;
        }
    }
    if camino == "/_lux-subir" {
        let Some(d) = t.s.lock().unwrap().subidas.clone() else { return manda(404, J, &falla("Aquí no se suben fotos.")) };
        if ajeno || !jpeg || metodo != "POST" || !b.starts_with(&[0xFF, 0xD8, 0xFF]) { return manda(403, J, &falla("Eso no es una foto.")); }
        let ocupa: u64 = std::fs::read_dir(&d).into_iter().flatten().flatten().filter_map(|e| e.metadata().ok()).map(|m| m.len()).sum();
        if ocupa > 500 << 20 { return manda(413, J, &falla("Ya no cabe otra foto.")); }
        let n = format!("{}.jpg", &cifra::hex(&cifra::azar())[..24]);
        return match fs::create_dir_all(&d).and_then(|_| fs::write(d.join(&n), &b)) { Ok(()) => manda(200, J, &format!("\"subidas/{n}\"")), Err(_) => manda(500, J, &falla("No se pudo guardar la foto.")) };
    }
    if metodo == "GET" || metodo == "HEAD" {
        let p = decodifica(camino);
        let (a, d) = { let s = t.s.lock().unwrap(); (s.archivos.get(p.trim_start_matches('/')).cloned(), s.subidas.clone()) };
        let a = a.or_else(|| { let n = p.strip_prefix("/subidas/")?; let ok = n.strip_suffix(".jpg")?; (ok.len() == 24 && ok.bytes().all(|c| c.is_ascii_hexdigit())).then(|| fs::read(d?.join(n)).ok().map(Arc::new)).flatten() });
        if let Some(a) = a {
            write!(crudo, "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: max-age=60\r\nX-Content-Type-Options: nosniff\r\nContent-Security-Policy: sandbox\r\nConnection: close\r\n\r\n", tipo(&p), a.len())?;
            if metodo != "HEAD" { crudo.write_all(&a)?; }
            return crudo.flush();
        }
    }
    let responde = |r: Result<(i32, String), (i32, String)>| match r { Ok(x) => x, Err((k, m)) => (k, falla(&m)) };
    if camino == "/_lux/vivo" {
        let v: u64 = busca.parse().unwrap_or(0);
        let g = t.s.lock().unwrap();
        let g = t.cambio.wait_timeout_while(g, Duration::from_secs(20), |s| s.version == v).unwrap().0;
        let v = g.version.to_string();
        drop(g);
        return manda(200, "text/plain", &v);
    }
    if let Some(f) = camino.strip_prefix("/_lux/") {
        if ajeno || !json || metodo != "POST" { return manda(403, J, &falla("Esta llamada no viene de la página.")); }
        let (m, f) = f.split_once('/').unwrap_or(("", f));
        let q = t.s.lock().unwrap().maquinas.get(m).cloned();
        let (k, x) = match q { Some(_) if f.contains("hilo_") => (404, falla("No existe.")), Some(q) => responde(atiende_llamada(&q, &decodifica(f), &cuerpo)), None => (404, falla("No existe.")) };
        return manda(k, J, &x);
    }
    if metodo == "GET" || metodo == "HEAD" {
        let h = t.s.lock().unwrap().paginas.get(&decodifica(camino)).cloned();
        if let Some(h) = h { return manda(200, "text/html", &h); }
    }
    let v: Vec<_> = t.s.lock().unwrap().maquinas.values().cloned().collect();
    for m in v {
        let r = m.lock().unwrap_or_else(|e| e.into_inner()).ruta(&metodo, camino, &cuerpo);
        if let Some(r) = r { if ajeno && metodo != "GET" { return manda(403, J, &falla("Esta llamada viene de otro sitio.")); } let (k, x) = responde(r); return manda(k, J, &x); }
    }
    manda(404, J, &falla("No existe."))
}
