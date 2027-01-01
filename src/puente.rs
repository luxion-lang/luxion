//! lpm-puente "rust" calculos → las funciones públicas de calculos.rs
#[derive(Clone, Debug, PartialEq)]
pub struct Firma { pub archivo: String, pub nombre: String, pub pide: Vec<String>, pub da: String }

/// Números que caben en el puente por ahora.
pub const TIPOS: [&str; 10] = ["f64", "f32", "i32", "u32", "i64", "u64", "u8", "usize", "bool", "()"];

/// Lee `pub fn nombre(a: f64, b: i32) -> f64` sin compilar nada.
pub fn firmas(archivo: &str, src: &str) -> Vec<(String, Firma)> {
    src.split("pub fn ").skip(1).filter_map(|t| {
        let (nombre, r) = t.split_once('(')?;
        let (p, r) = r.split_once(')')?;
        let pide: Vec<String> = p.split(',').filter(|x| !x.trim().is_empty()).map(|x| x.split_once(':').map_or("", |y| y.1).trim().to_string()).collect();
        let da = r.split('{').next()?.trim().strip_prefix("->").unwrap_or("()").trim().to_string();
        let ok = nombre.chars().all(|c| c.is_alphanumeric() || c == '_') && pide.iter().chain([&da]).all(|t| TIPOS.contains(&t.as_str()));
        ok.then(|| (nombre.to_string(), Firma { archivo: archivo.into(), nombre: nombre.into(), pide, da }))
    }).collect()
}

/// El código que envuelve al del usuario para que hable en f64.
pub fn envoltura(archivo: &str, src: &str) -> String {
    let mut r = format!("mod usuario {{ #![allow(dead_code)]\n{src}\n}}\n");
    for (n, f) in firmas(archivo, src) {
        let ps: Vec<String> = (0..f.pide.len()).map(|i| format!("a{i}: f64")).collect();
        let a: Vec<String> = f.pide.iter().enumerate().map(|(i, t)| if t == "bool" { format!("a{i} != 0.0") } else { format!("a{i} as {t}") }).collect();
        let llama = format!("usuario::{n}({})", a.join(", "));
        let c = match f.da.as_str() { "()" => format!("{{ {llama}; 0.0 }}"), "bool" => format!("{{ {llama} as u8 as f64 }}"), _ => format!("{{ {llama} as f64 }}") };
        r += &format!("#[no_mangle] pub extern \"C\" fn lux_{n}({}) -> f64 {c}\n", ps.join(", "));
    }
    r
}
