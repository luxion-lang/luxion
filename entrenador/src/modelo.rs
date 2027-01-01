//! El modelo entrenado, escrito como un archivo de Luxion normal: corre en la página, en el servidor y exportado a JS.
use crate::{datos::*, Red};
pub const SELLO: &str = "// Modelo de ai2train";
/// Cuatro cifras bastan, y pesa menos.
pub fn corto(x: f32) -> String {
    if x == 0.0 || x.abs() < 1e-6 { return "0".into(); }
    let d = (3 - x.abs().log10().floor() as i32).clamp(0, 9) as usize;
    let s = format!("{x:.d$}"); if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s }
}
/// Un nombre que Luxion acepte.
fn nombre(s: &str) -> String {
    let t: String = s.to_lowercase().chars().map(|c| match c { 'á' => 'a', 'é' => 'e', 'í' => 'i', 'ó' => 'o', 'ú' | 'ü' => 'u', c if c.is_alphanumeric() => c, _ => '_' }).collect();
    let t = t.trim_matches('_').to_string(); if t.starts_with(|c: char| c.is_alphabetic()) { t } else { format!("dato_{t}") }
}
fn cita(s: &str) -> String { format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"").replace('{', "(").replace('}', ")")) }
fn lista(v: &[f32]) -> String { format!("[{}]", v.iter().map(|x| corto(*x)).collect::<Vec<_>>().join(", ")) }

#[allow(clippy::too_many_arguments)]
pub fn escribe(m: &str, ob: &str, d: &Datos, red: &Red, media: &[f32], esc: &[f32], my: f32, ey: f32, nota: &str) -> (String, String) {
    let ob = nombre(ob);
    // con pocos datos, cada uno por su nombre; con muchos, una lista
    let mut ns: Vec<String> = d.entradas.iter().map(|e| nombre(&e.nombre)).collect();
    let con_nombre = ns.len() <= 8;
    if con_nombre { for i in 0..ns.len() { let b = ns[i].clone(); if ns[..i].contains(&b) || ["y", "o", "con", "de", "es", "no", "si", "fin", "a", "and", "or", "with", "of", "is", "not", "if", "end"].contains(&b.as_str()) { ns[i] = format!("{b}_{}", i + 1); } } }
    let pide = if !con_nombre { "datos".into() } else if ns.len() == 1 { ns[0].clone() } else { format!("{} y {}", ns[..ns.len() - 1].join(", "), ns[ns.len() - 1]) };
    let pasa = if con_nombre { ns.join(", ") } else { "datos".into() };
    let mut r = format!("{SELLO}: {m}. No lo edites, se vuelve a escribir al entrenar.\n// {}\n\n", nota.replace('\n', "\n// "));
    r += &format!("media = {}\nescala = {}\n", lista(media), lista(esc));
    let don = red.donde();
    for (l, c) in red.capas.windows(2).enumerate() { r += &format!("pesos_{} = [{}]\n", l + 1, red.w[don[l]..don[l + 1]].chunks_exact(c[0] + 1).map(lista).collect::<Vec<_>>().join(", ")); }
    if let Salida::Opciones(o) = &d.salida { r += &format!("opciones = [{}]\n", o.iter().map(|x| cita(x)).collect::<Vec<_>>().join(", ")); }
    r += &format!("\nfuncion calcular con {pide}\n");
    let todo_num = d.entradas.iter().all(|e| e.tipo == Columna::Numero);
    if todo_num { if con_nombre { r += &format!("  crudos = [{pasa}]\n"); } else { r += "  crudos = datos\n"; } } else {
        r += "  lista crudos\n";
        for (i, e) in d.entradas.iter().enumerate() {
            let v = if con_nombre { ns[i].clone() } else { format!("elemento {} de datos", i + 1) };
            match &e.tipo { Columna::Numero => r += &format!("  añadir a crudos el valor {v}\n"), Columna::Texto(o) => r += &format!("  para cada opcion en [{}]\n    si \"\" + opcion es \"\" + {v}\n      añadir a crudos el valor 1\n    sino\n      añadir a crudos el valor 0\n    fin\n  fin\n", o.iter().map(|x| cita(x)).collect::<Vec<_>>().join(", ")) }
        }
    }
    r += "  lista capa\n  variable i = 0\n  para cada v en crudos\n    incrementar i\n    añadir a capa el valor (v - elemento i de media) * elemento i de escala\n  fin\n  añadir a capa el valor 1\n";
    for l in 1..red.capas.len() - 1 { r += &format!("  sale_{l} = producto(pesos_{l}, capa)\n  cambiar capa a []\n  para cada v en sale_{l}\n    añadir a capa el valor (v + absoluto de v) / 2\n  fin\n  añadir a capa el valor 1\n"); }
    r += &format!("  responder producto(pesos_{}, capa)\nfin\n\n", red.capas.len() - 1);
    let usa = if d.dibujos { format!("trazo con {}", (d.entradas.len() as f32).sqrt() as usize) } else { pide.clone() };
    match &d.salida {
        Salida::Numero => r += &format!("compartir adivinar_{ob} con {pide}\n  responder {} + {} * primero de calcular({pasa})\nfin\n", corto(my), corto(ey)),
        Salida::Opciones(_) => r += &format!("compartir adivinar_{ob} con {pide}\n  r = calcular({pasa})\n  lugar = posicion(r, mayor de r)\n  responder elemento lugar de opciones\nfin\n\n// Qué tan seguro está, de 0 a 100\ncompartir seguridad_{ob} con {pide}\n  r = calcular({pasa})\n  m = mayor de r\n  variable total = 0\n  para cada v en r\n    incrementar total en exponencial de (v - m)\n  fin\n  responder redondeo de (100 / total)\nfin\n"),
    }
    (r, format!("usar {m}\ndecir adivinar_{ob} con {usa}"))
}
