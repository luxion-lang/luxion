//! Lexer: una línea de texto entra, una lista de piezas con su columna sale.
use crate::Msg;

#[derive(Clone, Debug, PartialEq)]
pub enum T {
    Pal(String),
    Num(String),
    /// número con unidad: 20px, 1.5rem
    Med(String),
    /// contenido crudo del texto, con sus escapes intactos
    Txt(String),
    Id(String),
    Col(String),
    Sim(&'static str),
}

#[derive(Clone, Debug)]
pub struct Tok { pub t: T, pub col: usize, pub len: usize }

const SIMBOLOS: [&str; 18] = ["=>", "==", "!=", ">=", "<=", "(", ")", "[", "]", ",", "+", "-", "*", "/", "%", "=", ">", "<"];

/// Quita acentos y mayúsculas: `Función` y `funcion` son el mismo comando.
pub fn plano(s: &str) -> String {
    s.chars().flat_map(|c| c.to_lowercase()).map(|c| match c {
        'á' => 'a', 'é' => 'e', 'í' => 'i', 'ó' => 'o', 'ú' | 'ü' => 'u', 'ñ' => 'n', c => c,
    }).collect()
}

fn es_letra(c: char) -> bool { c.is_alphabetic() || c == '_' }
fn es_nombre(c: char) -> bool { c.is_alphanumeric() || c == '_' }

pub fn leer(linea: &str) -> Result<Vec<Tok>, (usize, usize, Msg)> {
    let c: Vec<char> = linea.chars().collect();
    let mut v = Vec::new();
    let mut i = 0;
    let hasta = |mut j: usize, f: fn(char) -> bool| { while j < c.len() && f(c[j]) { j += 1 } j };
    while i < c.len() {
        let ini = i;
        if c[i].is_whitespace() { i += 1; continue; }
        if c[i] == '/' && c.get(i + 1) == Some(&'/') { break; }
        let t = if c[i] == '"' {
            i += 1;
            loop {
                match c.get(i) {
                    None => return Err((ini + 1, c.len() - ini, Msg::new("Falta cerrar las comillas de este texto.", "This text is missing its closing quote."))),
                    Some('\\') if i + 1 < c.len() => i += 2,
                    Some('"') => { i += 1; break; }
                    _ => i += 1,
                }
            }
            T::Txt(c[ini + 1..i - 1].iter().collect())
        } else if c[i] == '$' {
            i = hasta(i + 1, es_nombre);
            if i == ini + 1 { return Err((ini + 1, 1, Msg::new("Después de $ va el nombre del elemento.", "An element name must follow $."))); }
            T::Id(c[ini + 1..i].iter().collect())
        } else if c[i] == '#' {
            i = hasta(i + 1, |x| x.is_ascii_hexdigit());
            if ![4, 7, 9].contains(&(i - ini)) { return Err((ini + 1, i - ini, Msg::new("Este color no es válido. Un color se escribe como #4040aa.", "This is not a valid color. Colors look like #4040aa."))); }
            T::Col(c[ini..i].iter().collect())
        } else if c[i].is_ascii_digit() {
            i = hasta(i, |x| x.is_ascii_digit());
            if c.get(i) == Some(&'.') && c.get(i + 1).map_or(false, |x| x.is_ascii_digit()) { i = hasta(i + 1, |x| x.is_ascii_digit()); }
            let fin = i;
            i = hasta(i, |x| x.is_ascii_alphabetic());
            if c.get(i) == Some(&'%') && c.get(i + 1).map_or(true, |x| x.is_whitespace()) && i == fin { i += 1; }
            let s = c[ini..i].iter().collect();
            if i == fin { T::Num(s) } else { T::Med(s) }
        } else if es_letra(c[i]) {
            i = hasta(i, es_nombre);
            let w: String = c[ini..i].iter().collect();
            if plano(&w) == "lpm" && c.get(i) == Some(&'-') {
                let j = hasta(i + 1, es_nombre);
                let todo: String = c[ini..j].iter().collect();
                if ["lpm-puente", "lpm-bridge"].contains(&plano(&todo).as_str()) { i = j; T::Pal(todo) } else { T::Pal(w) }
            } else { T::Pal(w) }
        } else {
            let resto: String = c[i..].iter().take(2).collect();
            match SIMBOLOS.iter().find(|s| resto.starts_with(**s)) {
                Some(s) => { i += s.len(); T::Sim(s) }
                None if c[i] == '{' || c[i] == '}' => return Err((ini + 1, 1, Msg::new("Los bloques ya no usan llaves: se cierran con fin.", "Blocks no longer use braces: close them with end."))),
                None => return Err((ini + 1, 1, Msg::new(format!("El símbolo {} no existe en Luxion.", c[i]), format!("The symbol {} does not exist in Luxion.", c[i])))),
            }
        };
        v.push(Tok { t, col: ini + 1, len: i - ini });
    }
    Ok(v)
}
