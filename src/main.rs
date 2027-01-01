use luxion::{proyecto::*, servidor::*, *};
use std::{fs, net::TcpListener, path::{Path, PathBuf}, process::{exit, Command}, sync::Arc, time::Duration};

const AYUDA: &str = "Luxion 5.0.0-preview.2

  luxion aprender                     el tutorial: diez lecciones, y al final un juego

  luxion archivo.lux                  lo corre: levanta también los servidores que use
  luxion vivo archivo.lux             igual, y se actualiza solo cada vez que guardas
  luxion qr-code archivo.lux          como vivo, y da un QR para abrirlo en el teléfono
  luxion subir archivo.lux            la pone en internet: GitHub y Vercel
  luxion crear web archivo.lux        la página como archivos .html
  luxion crear app archivo.lux        un programa con su propia ventana
  luxion crear servidor archivo.lux   un ejecutable que sirve el sitio (también acepta .lxp)
  luxion exportar js archivo.lux      el proyecto en JavaScript, por si te vas

  luxion instalar tarjetas            agrega un paquete (sin nombre: todos los del candado)
  luxion desinstalar tarjetas         lo quita
  luxion buscar tarjeta               busca en el índice
  luxion empacar carpeta              hace un paquete .lpm con esa carpeta
  luxion aprobar paquete.lpm          para quien cuida el índice

  luxion entrena.lux                  si tiene un bloque entrenar, entrena el modelo (--de-cero: otra vez)
  luxion clave huggingface            guarda tu clave para las copias (--borrar la quita)

  luxion probar archivo.lux           corre los bloques probar
  luxion arreglar archivo.lux         aplica las sugerencias; antes te enseña qué cambia
  luxion revisar archivo.lux          solo busca errores
  luxion explicar archivo.lux         dice qué entendió, línea por línea
  luxion congelar archivo.lux         escribe el código ya interpretado, para temperatura 0
  luxion traducir archivo.lux --a en

  --temperatura 0.7    solo para esta corrida (si no, la de proyecto.lxc)
  --semilla 4821       repite el mismo resultado
  --puerto 3000        --publico (atiende a otras computadoras)        --no-abrir
  --si                 al arreglar: no preguntar
  --con luxion.exe     al crear: usa ese ejecutable como base (por ejemplo, el de Windows)
";
fn muere(s: &str) -> ! { eprint!("{s}"); if !s.ends_with('\n') { eprintln!(); } exit(1) }

fn navegador(url: &str) {
    let r = if cfg!(windows) { Command::new("cmd").args(["/c", "start", "", url]).spawn() } else if cfg!(target_os = "macos") { Command::new("open").arg(url).spawn() } else { Command::new("xdg-open").arg(url).stderr(std::process::Stdio::null()).spawn() };
    if r.is_err() { println!("Ábrelo en tu navegador: {url}"); }
}
/// Una ventana sin pestañas ni barra, con el navegador que ya está instalado. Espera a que se cierre.
fn ventana(url: &str, perfil: &Path) -> bool {
    let mut v: Vec<PathBuf> = vec![];
    if cfg!(windows) {
        for b in ["ProgramFiles(x86)", "ProgramFiles", "LOCALAPPDATA"] { if let Ok(b) = std::env::var(b) { for p in ["Microsoft/Edge/Application/msedge.exe", "Google/Chrome/Application/chrome.exe", "BraveSoftware/Brave-Browser/Application/brave.exe"] { v.push(Path::new(&b).join(p)); } } }
    } else if cfg!(target_os = "macos") {
        for p in ["Google Chrome", "Microsoft Edge", "Brave Browser", "Chromium"] { v.push(format!("/Applications/{p}.app/Contents/MacOS/{p}").into()); }
    } else {
        for d in std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()) { for p in ["google-chrome", "chromium", "chromium-browser", "microsoft-edge", "brave-browser"] { v.push(d.join(p)); } }
    }
    let Some(b) = v.into_iter().find(|p| p.exists()) else { return false };
    Command::new(b).arg(format!("--app={url}")).arg(format!("--user-data-dir={}", perfil.display())).args(["--no-first-run", "--no-default-browser-check", "--window-size=960,720"]).stderr(std::process::Stdio::null()).status().is_ok()
}
fn escucha(puerto: u16, publico: bool, fijo: bool) -> TcpListener {
    let ip = if publico { "0.0.0.0" } else { "127.0.0.1" };
    for p in puerto..puerto.saturating_add(if fijo { 1 } else { 50 }) { if let Ok(l) = TcpListener::bind((ip, p)) { return l; } }
    muere(&format!("El puerto {puerto} está ocupado."))
}
/// Los ejecutables creados con Luxion entran por aquí.
fn empacado(modo: String, p: Proyecto) {
    if modo == "app" {
        let limpio: String = p.nombre.chars().filter(|c| c.is_alphanumeric() || *c == ' ').collect();
        let casa = std::env::var_os("APPDATA").or(std::env::var_os("XDG_DATA_HOME")).map(PathBuf::from).or(std::env::var_os("HOME").map(|h| Path::new(&h).join(".local/share"))).unwrap_or(std::env::temp_dir()).join(limpio);
        let _ = fs::create_dir_all(&casa);
        // siempre el mismo puerto, para que la página encuentre lo que recordó
        let puerto = 20000 + p.nombre.bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32)) % 20000;
        let s = sitio(&p, &casa).unwrap_or_else(|e| muere(&e));
        let l = escucha(puerto as u16, false, false);
        let url = format!("http://localhost:{}/", l.local_addr().unwrap().port());
        let t = Arc::new(Turno::default()); *t.s.lock().unwrap() = s;
        std::thread::spawn(move || atiende(l, t, false));
        if !ventana(&url, &casa.join("ventana")) { navegador(&url); loop { std::thread::sleep(Duration::from_secs(3600)); } }
        return;
    }
    let a: Vec<String> = std::env::args().collect();
    let op = |n: &str| a.iter().position(|x| x == n).and_then(|i| a.get(i + 1)).cloned();
    let publico = a.iter().any(|x| x == "--publico" || x == "--public");
    let puerto = op("--puerto").or(op("--port")).or(std::env::var("PORT").ok()).and_then(|p| p.parse().ok()).unwrap_or(3000);
    let s = sitio(&p, Path::new(".")).unwrap_or_else(|e| muere(&e));
    let l = escucha(puerto, publico, true);
    println!("{}: http://localhost:{puerto}{}", p.nombre, if publico { "" } else { "  (solo esta computadora; con --publico atiende a otras)" });
    let t = Arc::new(Turno::default()); *t.s.lock().unwrap() = s;
    atiende(l, t, publico);
}
fn huella(d: &Path) -> Vec<(PathBuf, std::time::SystemTime, u64)> {
    let mut v: Vec<_> = fs::read_dir(d).into_iter().flatten().flatten().filter(|e| e.path().extension().is_some_and(|x| ["lux", "lxp", "lxc", "rs"].iter().any(|y| x == *y))).filter_map(|e| { let m = e.metadata().ok()?; Some((e.path(), m.modified().ok()?, m.len())) }).collect();
    v.sort(); v
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("palabras") { return println!("{}", tabla::palabras()); }
    if std::env::args().nth(1).as_deref() == Some("qr-de") { return print!("{}", qr::terminal(&std::env::args().nth(2).unwrap_or_default()).unwrap_or_default()); }
    if let Some((modo, p)) = propio() { return empacado(modo, p); }
    let a: Vec<String> = std::env::args().skip(1).collect();
    let con_dato = ["--a", "--to", "--temperatura", "--temperature", "--semilla", "--seed", "--puerto", "--port", "--repo", "--con", "--with"];
    let op = |n: &str, m: &str| a.iter().position(|x| x == n || x == m).map(|i| a.get(i + 1).cloned().unwrap_or_else(|| muere(&format!("Falta el valor de {n}."))));
    let hay = |n: &str, m: &str| a.iter().any(|x| x == n || x == m);
    let mut suelto = vec![];
    let mut i = 0;
    while i < a.len() { if con_dato.contains(&a[i].as_str()) { i += 1 } else if a[i].starts_with("--") { if !["--publico", "--public", "--no-abrir", "--no-open", "--si", "--yes", "--help", "--de-cero", "--from-scratch", "--borrar", "--delete"].contains(&a[i].as_str()) { muere(&format!("No existe la opción {}.", a[i])) } } else { suelto.push(a[i].as_str()) } i += 1 }
    if let Some(c) = suelto.first().filter(|c| ["instalar", "install", "desinstalar", "uninstall", "buscar", "search", "empacar", "pack", "aprobar", "approve"].contains(c)) { return lpm(c, &suelto[1..], hay("--si", "--yes")); }
    if matches!(suelto.first(), Some(&"clave" | &"key")) {
        if suelto.get(1) != Some(&"huggingface") { muere("Por ahora solo hay clave para Hugging Face: luxion clave huggingface\nGitHub usa la sesión de git que ya tengas."); }
        if hay("--borrar", "--delete") { return println!("{}", if respaldo::borra_clave() { "Se borró la clave de esta computadora." } else { "No había una clave guardada." }); }
        println!("Haz una clave de tipo Write en https://huggingface.co/settings/tokens");
        let k = respaldo::lee_oculto("Pégala aquí (no se va a ver): ");
        if !k.starts_with("hf_") || !k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') { muere("Eso no parece una clave de Hugging Face: empiezan con hf_. No se guardó nada."); }
        return match respaldo::guarda_clave(&k) { Ok(p) => println!("Guardada en {}. Es solo para esta computadora: no la compartas.", p.display()), Err(e) => muere(&e) };
    }
    if matches!(suelto.first(), Some(&"aprender" | &"learn")) {
        // siempre el mismo puerto, para que el navegador recuerde en qué lección vas
        let pedido = op("--puerto", "--port").map(|p| p.parse().unwrap_or_else(|_| muere("El puerto es un número.")));
        let l = escucha(pedido.unwrap_or(5866), false, pedido.is_some());
        let url = format!("http://localhost:{}/", l.local_addr().unwrap().port());
        println!("El tutorial está en {url}\nCtrl+C para cerrarlo. Tu avance se guarda en el navegador.");
        if !hay("--no-abrir", "--no-open") { navegador(&url); }
        let t = Arc::new(Turno::default()); *t.s.lock().unwrap() = aprender::sitio();
        return atiende(l, t, false);
    }
    let Some(arch) = suelto.last().filter(|x| x.ends_with(".lux") || x.ends_with(".lxp")).copied() else {
        if let Some(x) = suelto.last().filter(|x| x.contains('.')) { muere(&format!("Luxion compila archivos .lux y .lxp, no {x}.")) }
        print!("{AYUDA}"); return
    };
    let cmd = suelto[..suelto.len() - 1].join(" ");
    let ruta = Path::new(arch);
    if !ruta.exists() { muere(&format!("No encuentro el archivo {arch}.")) }
    let dir = ruta.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new(".")).to_path_buf();
    let nombre = ruta.file_name().unwrap().to_string_lossy().into_owned();
    let base = nombre.rsplit_once('.').unwrap().0.to_string();
    let lee_temp = || -> Result<f32, String> {
        if let Some(t) = op("--temperatura", "--temperature") { return t.parse::<f32>().ok().filter(|n| (0.0..=1.0).contains(n)).ok_or("La temperatura va de 0 a 1.\n".into()); }
        let Ok(s) = fs::read_to_string(dir.join("proyecto.lxc")) else { return Ok(0.0) };
        config(&s).map_err(|f| reporte("proyecto.lxc", &s.lines().map(String::from).collect::<Vec<_>>(), &[f], 0))
    };
    let temp = lee_temp().unwrap_or_else(|e| muere(&e));
    let semilla = op("--semilla", "--seed").and_then(|s| s.parse().ok()).unwrap_or_else(|| std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.subsec_nanos() as u64 % 10000));
    let en_serio = || if temp > 0.0 { muere(&format!("Para crear o exportar, la temperatura debe ser 0. Usa primero: luxion congelar {arch}")) };
    let escribe = |p: &Path, b: &[u8]| if let Err(e) = fs::write(p, b) { muere(&format!("No se pudo escribir {}: {e}", p.display())) };
    let kb = |n: usize| if n > 900_000 { format!("{:.1} MB", n as f64 / 1048576.0) } else { format!("{:.1} KB", n as f64 / 1024.0) };

    match cmd.as_str() {
        "" | "correr" | "run" | "vivo" | "live" | "qr-code" | "qr" => {
            if cmd != "vivo" && cmd != "live" && !cmd.starts_with("qr") { if let Ok(r) = abre(&dir, &nombre, temp, semilla) { if entrenar::hay(&r.arbol) { en_serio(); return entrenar::corre(&dir, &r.arbol, hay("--de-cero", "--from-scratch")).unwrap_or_else(|e| muere(&e)); } } }
            let qr = cmd.starts_with("qr");
            let vivo = qr || cmd == "vivo" || cmd == "live";
            let extra = if vivo { "(async()=>{let v=await fetch('/_lux/vivo?0').then(r=>r.text());for(;;)try{const n=await fetch('/_lux/vivo?'+v).then(r=>r.text());if(n!=v)return location.reload()}catch{await new Promise(r=>setTimeout(r,700))}})()\n" } else { "" };
            let arma = |t: f32| construye(&dir, &nombre, t, semilla, extra).and_then(|p| sitio(&p, &dir));
            if temp > 0.0 { if let Ok(r) = abre(&dir, &nombre, temp, semilla) { eprintln!("Temperatura {temp}, semilla {semilla}"); notas(&r); } }
            // si hay un error en vivo, la página lo muestra y sigue esperando
            let con_error = |e: String| { eprint!("{e}"); let mut s = Sitio::default(); s.paginas.insert("/".into(), format!("<!DOCTYPE html><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width\"><title>Error</title><body style=\"margin:0;padding:24px;background:#16181d;color:#f2f2f2\"><pre style=\"font:15px/1.6 ui-monospace,monospace;white-space:pre-wrap\">{}</pre><script>{extra}</script>", e.replace('&', "&amp;").replace('<', "&lt;"))); s };
            let mut s = match arma(temp) { Ok(s) => s, Err(e) if vivo => con_error(e), Err(e) => muere(&e) };
            s.version = 1;
            let publico = qr || hay("--publico", "--public");
            let pedido = op("--puerto", "--port").map(|p| p.parse().unwrap_or_else(|_| muere("El puerto es un número.")));
            let l = escucha(pedido.unwrap_or(3000), publico, pedido.is_some());
            let url = format!("http://localhost:{}/", l.local_addr().unwrap().port());
            let pase = qr.then(|| cifra::hex(&cifra::azar())[..20].to_string());
            let t = Arc::new(Turno { pase: pase.clone(), ..Turno::default() }); *t.s.lock().unwrap() = s;
            if let Some(p) = pase {
                // la dirección de esta computadora en el wifi: se pregunta por dónde saldría un mensaje, sin mandarlo
                let ip = std::net::UdpSocket::bind("0.0.0.0:0").and_then(|s| { s.connect("192.0.2.1:9")?; s.local_addr() }).map(|a| a.ip()).ok().filter(|i| !i.is_loopback()).unwrap_or_else(|| muere("Esta computadora no está conectada a una red."));
                let u = format!("http://{ip}:{}/?pase={p}", l.local_addr().unwrap().port());
                println!("{}\n{u}\n\nEscanéalo con un teléfono en el mismo wifi. Solo entra quien tenga este código.\nSi no abre, revisa que el firewall deje pasar a Luxion.\n", qr::terminal(&u).unwrap_or_default());
            }
            println!("{nombre} está en {url}\nCtrl+C para detenerlo.{}", if vivo { " Guarda un archivo y se actualiza solo." } else { "" });
            if !qr && !hay("--no-abrir", "--no-open") && nombre.ends_with(".lux") { navegador(&url); }
            let t2 = t.clone();
            let h = std::thread::spawn(move || atiende(l, t2, publico));
            if !vivo { let _ = h.join(); return; }
            let mut antes = huella(&dir);
            loop {
                std::thread::sleep(Duration::from_millis(250));
                let ahora = huella(&dir);
                if ahora == antes { continue; }
                antes = ahora;
                // primero se suelta el servidor viejo, para que no pise lo que guardó
                { let mut s = t.s.lock().unwrap(); s.maquinas.clear(); s.vivos.clear(); }
                let mut n = match lee_temp().and_then(&arma) { Ok(s) => { println!("Actualizado."); s } Err(e) => con_error(e) };
                let mut g = t.s.lock().unwrap();
                n.version = g.version + 1; *g = n;
                t.cambio.notify_all();
            }
        }
        "subir" | "deploy" => {
            en_serio();
            let (d, n) = subir::prepara(&dir, &nombre).unwrap_or_else(|e| muere(&e));
            println!("Listo para subir: {} ({n} {}).", d.display(), if n == 1 { "página" } else { "páginas" });
            let repo = op("--repo", "--repo");
            let nuevo = repo.is_some() || subir::destino(&d).is_none();
            let a = repo.clone().or(subir::destino(&d)).unwrap_or(format!("un repositorio privado nuevo en tu GitHub, llamado {base}"));
            if !hay("--si", "--yes") && !pregunta(&format!("¿Subirlo a {a}?")) { println!("No se subió nada."); return; }
            if nuevo { subir::conecta(&d, repo.as_deref(), &base).unwrap_or_else(|e| muere(&e)); }
            subir::empuja(&d).unwrap_or_else(|e| muere(&e));
            println!("Ya está en GitHub: {}", subir::destino(&d).unwrap_or_default());
            if nuevo { println!("\nFalta un paso, y solo la primera vez:\n  1. Entra a https://vercel.com/new\n  2. Elige ese repositorio y presiona Deploy\nVercel te da el link. Después, cada vez que corras luxion subir, se actualiza solo."); } else { println!("Si ya lo conectaste a Vercel, se actualiza solo en un momento."); }
        }
        "crear web" | "create web" => {
            en_serio();
            let p = construye(&dir, &nombre, 0.0, 0, "").unwrap_or_else(|e| muere(&e));
            if p.paginas.is_empty() { muere("Un .lxp es un servidor. Usa: luxion crear servidor") }
            for (n, h) in &p.paginas { let s = dir.join(format!("{n}.html")); escribe(&s, h.as_bytes()); println!("{}: {}", s.display(), kb(h.len())); }
            if !p.servidores.is_empty() { println!("Estas páginas usan un servidor, así que solas no bastan. Usa: luxion crear servidor {arch}"); }
        }
        "crear app" | "create app" | "crear servidor" | "create server" => {
            en_serio();
            let modo = if cmd.ends_with("app") { "app" } else { "servidor" };
            let p = construye(&dir, &nombre, 0.0, 0, "").unwrap_or_else(|e| muere(&e));
            if modo == "app" && p.paginas.is_empty() { muere("Una app necesita una página .lux.") }
            let con = op("--con", "--with").map(PathBuf::from).unwrap_or_else(|| std::env::current_exe().unwrap());
            let b = empaca(&p, modo, &con).unwrap_or_else(|e| muere(&e));
            let s = dir.join(format!("{base}-{modo}{}", if b.starts_with(b"MZ") { ".exe" } else { "" }));
            escribe(&s, &b);
            #[cfg(unix)] { use std::os::unix::fs::PermissionsExt; let _ = fs::set_permissions(&s, fs::Permissions::from_mode(0o755)); }
            println!("{}: {}", s.display(), kb(b.len()));
        }
        "exportar js" | "export js" => {
            en_serio();
            let d = dir.join(format!("{base}-js"));
            for f in exporta(&dir, &nombre, &d).unwrap_or_else(|e| muere(&e)) { println!("{}", f.display()); }
        }
        "exportar python" | "export python" => muere("Exportar a Python todavía no está disponible. Por ahora: luxion exportar js"),
        "probar" | "test" => {
            let v = prueba(&dir, &nombre).unwrap_or_else(|e| muere(&e));
            if v.is_empty() { println!("{nombre} no tiene pruebas. Una prueba se ve así:\n\nprobar \"suma bien\"\n  comprobar 2 + 2 es 4\nfin"); return; }
            let mal = v.iter().filter(|x| x.2.is_err()).count();
            for (n, l, r) in &v { match r { Ok(()) => println!("Bien  {n}"), Err((x, m)) => println!("Mal   {n}\n      Línea {}: {}", if *x > 0 { *x as usize } else { *l }, m.replace('\n', "\n      ")) } }
            println!("\n{} de {} pruebas pasaron.", v.len() - mal, v.len());
            if mal > 0 { exit(1) }
        }
        "arreglar" | "fix" => {
            let src = fs::read_to_string(ruta).unwrap_or_else(|e| muere(&e.to_string()));
            let (s, v, quedan) = arregla(&dir, &nombre, &src);
            if v.is_empty() { println!("{}", if quedan == 0 { format!("{nombre} no tiene errores.") } else { format!("No hay arreglos seguros. Quedan {quedan} errores: luxion revisar {arch}") }); if quedan > 0 { exit(1) } return; }
            for (l, a, b) in &v { println!("Línea {l}\n  - {a}\n  + {b}"); }
            if !hay("--si", "--yes") {
                use std::io::Write;
                print!("\n¿Escribir estos {} cambios en {nombre}? (s/n) ", v.len()); let _ = std::io::stdout().flush();
                let mut r = String::new(); let _ = std::io::stdin().read_line(&mut r);
                if !["s", "si", "sí", "y", "yes"].contains(&r.trim().to_lowercase().as_str()) { println!("No se cambió nada."); return; }
            }
            escribe(ruta, s.as_bytes());
            println!("Listo.{}", if quedan > 0 { format!(" Quedan {quedan} errores: luxion revisar {arch}") } else { String::new() });
        }
        "revisar" | "check" | "explicar" | "explain" | "congelar" | "freeze" | "traducir" | "translate" => {
            if temp > 0.0 { eprintln!("Temperatura {temp}, semilla {semilla}"); }
            let r = abre(&dir, &nombre, temp, semilla).unwrap_or_else(|e| muere(&e));
            let l = r.ctx.idioma();
            notas(&r);
            match cmd.as_str() {
                "explicar" | "explain" => for (n, d, t) in salida::explica(&r.arbol, l) { println!("{n:>4}  {}{}", "  ".repeat(d), t.replace('`', "")); },
                "congelar" | "freeze" => print!("{}", salida::codigo(&r.arbol, l)),
                "traducir" | "translate" => print!("{}", salida::codigo(&r.arbol, match op("--a", "--to").as_deref() { Some("es") => 0, Some("en") => 1, None => 1 - l, Some(x) => muere(&format!("No conozco el idioma {x}. Usa es o en.")) })),
                _ => println!("{nombre}: sin errores."),
            }
        }
        x => muere(&format!("No existe el comando \"{x}\". Escribe luxion para ver la lista.")),
    }
}
fn pregunta(q: &str) -> bool {
    use std::io::Write;
    print!("{q} (s/n) "); let _ = std::io::stdout().flush();
    let mut r = String::new(); let _ = std::io::stdin().read_line(&mut r);
    ["s", "si", "sí", "y", "yes"].contains(&r.trim().to_lowercase().as_str())
}
fn lpm(c: &str, a: &[&str], si: bool) {
    let aqui = Path::new(".");
    let uno = || a.first().copied().unwrap_or_else(|| muere(&format!("Falta decir qué: luxion {c} …")));
    match c {
        "instalar" | "install" => { let v = paquetes::instalar(aqui, a).unwrap_or_else(|e| muere(&e)); if v.is_empty() { println!("No hay paquetes que instalar.") } for x in v { println!("Instalado: {x}"); } }
        "desinstalar" | "uninstall" => { paquetes::quitar(aqui, uno()).unwrap_or_else(|e| muere(&e)); println!("Se quitó {}.", uno()); }
        "buscar" | "search" => { let v = paquetes::buscar(a.first().unwrap_or(&"")).unwrap_or_else(|e| muere(&e)); if v.is_empty() { println!("No hay nada con ese nombre.") } for e in v { println!("{} {}\n  {}", e.nombre, e.version, e.descripcion); } }
        "empacar" | "pack" => {
            let (p, t) = paquetes::empacar(Path::new(a.first().unwrap_or(&"."))).unwrap_or_else(|e| muere(&e));
            let f = format!("{}-{}.lpm", p.nombre, p.version);
            if let Err(e) = fs::write(&f, &t) { muere(&format!("No se pudo escribir {f}: {e}")) }
            println!("{f}: {} archivos, {:.1} KB\nPara publicarlo, mándalo en un issue o pull request a https://github.com/luxion-lang/paquetes", p.archivos.len(), t.len() as f64 / 1024.0);
        }
        _ => {
            let t = fs::read_to_string(uno()).unwrap_or_else(|e| muere(&format!("No se pudo leer {}: {e}", uno())));
            let (p, r) = paquetes::informe(aqui, &t).unwrap_or_else(|e| muere(&e));
            println!("{r}\nEsto es solo un resumen: lee el código antes de aprobar. Es texto, ábrelo en cualquier editor.");
            if !si && !pregunta("¿Aprobar?") { println!("No se cambió nada."); return; }
            paquetes::aprueba(aqui, &p, &t).unwrap_or_else(|e| muere(&e));
            println!("Agregado al índice. Falta subirlo: git add -A, git commit y git push.");
        }
    }
}
fn notas(r: &Resultado) { for n in &r.ctx.notas { eprintln!("Línea {}: {} -> {}", n.lin, if n.antes.is_empty() { "(faltaba)" } else { &n.antes }, if n.despues.is_empty() { "(se ignora)".into() } else { n.despues.replace('\n', "\n    ") }); } }
