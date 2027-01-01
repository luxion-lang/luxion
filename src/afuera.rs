//! Lo que un servidor le pregunta al mundo: la hora, el azar, secretos y otros servicios.
use std::{io::Write, process::{Command, Stdio}, sync::OnceLock, time::{SystemTime, UNIX_EPOCH}};

pub fn azar() -> f64 { u64::from_le_bytes(crate::cifra::azar()[..8].try_into().unwrap()) as f64 / 18446744073709551616.0 * 0.9999999999 }

/// Minutos de diferencia con UTC en esta computadora.
fn zona() -> i64 {
    #[cfg(windows)] {
        extern "system" { fn GetTimeZoneInformation(p: *mut i32) -> u32; }
        let mut t = [0i32; 43];
        // Windows: Bias al inicio, StandardBias en el byte 84 y DaylightBias en el 168
        let r = unsafe { GetTimeZoneInformation(t.as_mut_ptr()) };
        return -((t[0] + if r == 2 { t[42] } else { t[21] }) as i64);
    }
    #[cfg(not(windows))] {
        let o = Command::new("date").arg("+%z").output().ok().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
        let n: i64 = o.get(1..).and_then(|x| x.parse().ok()).unwrap_or(0);
        (n / 100 * 60 + n % 100) * if o.starts_with('-') { -1 } else { 1 }
    }
}
pub fn fecha(es: bool) -> String {
    static Z: OnceLock<i64> = OnceLock::new();
    let ms = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64);
    armada(ms, *Z.get_or_init(zona), es)
}
pub fn armada(ms: i64, zona: i64, es: bool) -> String {
    let s = ms / 1000 + zona * 60;
    let (dias, r) = (s.div_euclid(86400), s.rem_euclid(86400));
    let z = dias + 719468;
    let era = z.div_euclid(146097);
    let d = z.rem_euclid(146097);
    let a = (d - d / 1460 + d / 36524 - d / 146096) / 365;
    let n = d - (365 * a + a / 4 - a / 100);
    let m = (5 * n + 2) / 153;
    let (dia, mes) = (n - (153 * m + 2) / 5 + 1, if m < 10 { m + 3 } else { m - 9 });
    let ano = a + era * 400 + (mes <= 2) as i64;
    let sem = (dias + 4).rem_euclid(7) as usize;
    let sem = if es { ["domingo", "lunes", "martes", "miércoles", "jueves", "viernes", "sábado"] } else { ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"] }[sem];
    let k = if es { ["Fecha", "fecha", "reloj", "dia", "mes", "año", "hora", "minuto", "segundo", "semana", "momento"] } else { ["Date", "date", "clock", "day", "month", "year", "hour", "minute", "second", "weekday", "moment"] };
    let (h, mi, sg) = (r / 3600, r / 60 % 60, r % 60);
    format!("{{\"_\":\"{}\",\"{}\":\"{dia}/{mes}/{ano}\",\"{}\":\"{h:02}:{mi:02}\",\"{}\":{dia},\"{}\":{mes},\"{}\":{ano},\"{}\":{h},\"{}\":{mi},\"{}\":{sg},\"{}\":\"{sem}\",\"{}\":{ms}}}", k[0], k[1], k[2], k[3], k[4], k[5], k[6], k[7], k[8], k[9], k[10])
}

/// Las claves viven en el sistema, no en el código.
pub fn secreto(n: &str) -> Result<String, String> { std::env::var(n).ok().filter(|s| !s.is_empty()).ok_or(format!("Falta el secreto {n}. Ponlo como variable de entorno antes de correr el servidor.")) }

/// Llama a otro servicio con el curl del sistema, que ya sabe de HTTPS. `resto`: JSON con [datos, clave].
pub fn pedir(url: &str, resto: &str) -> Result<String, String> {
    if !(url.starts_with("https://") || url.starts_with("http://")) || url.chars().any(|c| c.is_control() || c == ' ') { return Err(format!("Esta dirección no es válida: {url}")); }
    // [datos, "clave"]: la clave es siempre el último texto
    let (datos, clave) = parte(resto);
    let q = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n").replace('\r', "\\r");
    // todo va por la entrada, para que la clave no se vea en la lista de procesos
    let mut k = format!("url = \"{}\"\nsilent\nmax-time = 60\nproto = \"=http,https\"\ngloboff\nheader = \"Accept: application/json\"\nwrite-out = \"\\n%{{http_code}}\"\n", q(url));
    match &clave { Some(c) => { if c.chars().any(|c| c.is_control()) { return Err("La clave tiene caracteres raros.".into()); } k += &format!("header = \"Authorization: Bearer {}\"\n", q(c)); } None => k += "location\nmax-redirs = 5\n" }
    if let Some(d) = &datos { k += &format!("header = \"Content-Type: application/json\"\ndata-raw = \"{}\"\n", q(d)); }
    let falla = |_| "No se pudo usar curl, que hace falta para pedir a otros servicios.".to_string();
    let mut h = Command::new("curl").args(["-q", "-K", "-"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(falla)?;
    h.stdin.take().unwrap().write_all(k.as_bytes()).map_err(falla)?;
    let o = h.wait_with_output().map_err(falla)?;
    if !o.status.success() { return Err("No se pudo hablar con el otro servicio.".into()); }
    if o.stdout.len() > 8 << 20 { return Err("La respuesta del otro servicio es demasiado grande.".into()); }
    let t = String::from_utf8_lossy(&o.stdout).into_owned();
    let (t, c) = t.rsplit_once('\n').unwrap_or((&t, "0"));
    if !c.starts_with('2') { return Err(format!("El otro servicio respondió con un error {c}.")); }
    Ok(if t.trim_start().starts_with(['{', '[', '"']) || ["true", "false", "null"].contains(&t.trim()) || t.trim().parse::<f64>().is_ok() { t.into() } else { crate::web::j(t) })
}
/// Separa el JSON `[datos, clave]` sin interpretarlo. Las fichas pierden su nombre, que afuera no significa nada.
fn parte(s: &str) -> (Option<String>, Option<String>) {
    let s = &s[1..s.len() - 1];
    let (mut nivel, mut texto, mut esc, mut corte) = (0, false, false, None);
    for (i, c) in s.char_indices() {
        if esc { esc = false; continue; }
        match c { '\\' if texto => esc = true, '"' => texto = !texto, '[' | '{' if !texto => nivel += 1, ']' | '}' if !texto => nivel -= 1, ',' if !texto && nivel == 0 => { corte = Some(i); break } _ => {} }
    }
    let (d, k) = match corte { Some(i) => (&s[..i], Some(&s[i + 1..])), None => (s, None) };
    let d = if d.is_empty() || d == "\"\"" { None } else { Some(sin_nombre(d)) };
    (d, k.map(|k| k.trim_matches('"').replace("\\\"", "\"").replace("\\\\", "\\")))
}
fn sin_nombre(s: &str) -> String {
    let mut r = String::new();
    let mut resto = s;
    while let Some(i) = resto.find("{\"_\":\"") {
        r += &resto[..i + 1];
        let t = &resto[i + 6..];
        let f = t.find('"').unwrap_or(0);
        resto = t[f + 1..].strip_prefix(',').unwrap_or(&t[f + 1..]);
    }
    r + resto
}
