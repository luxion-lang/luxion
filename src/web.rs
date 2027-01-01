//! La puerta para el navegador: entra texto, sale JSON.
use crate::*;

pub fn j(s: &str) -> String {
    let mut r = String::from("\"");
    for c in s.chars() { match c { '"' => r += "\\\"", '\\' => r += "\\\\", '\n' => r += "\\n", c if (c as u32) < 32 => r += &format!("\\u{:04x}", c as u32), c => r.push(c) } }
    r + "\""
}

#[no_mangle]
pub extern "C" fn pide(n: usize) -> *mut u8 { let mut v = Vec::<u8>::with_capacity(n.max(1)); let p = v.as_mut_ptr(); std::mem::forget(v); p }

/// Entrada: nombre \0 temperatura \0 semilla \0 idioma del reporte \0 (archivo \0 contenido \0)*
/// Salida: 4 bytes con el largo y luego el JSON.
/// # Safety
/// `p` debe venir de `pide(n)` con `n` bytes escritos.
#[no_mangle]
pub unsafe extern "C" fn corre(p: *mut u8, n: usize) -> *const u8 {
    let e = String::from_utf8_lossy(&Vec::from_raw_parts(p, n, n.max(1))).into_owned();
    let v: Vec<&str> = e.split('\0').collect();
    let hay = |x: &str| v[3..].chunks(2).find(|c| c[0] == x && c.len() == 2).map(|c| c[1].to_string());
    let src = hay(v[0]).unwrap_or_default();
    let r = compila(v[0], &src, &hay, v[1].parse().unwrap_or(0.0), v[2].parse().unwrap_or(0));
    let l = r.ctx.idioma();
    let lista = |x: Vec<String>| format!("[{}]", x.join(","));
    let mut r = r;
    let antes = r.ctx.fallos.len();
    let programa = r.programa().map_or(String::new(), |p| (if p.datos { " " } else { "" }).to_string() + &generar::base64(&p.wasm));
    let datos = r.ctx.servidor || programa.contains(' ');
    let mut servidores = vec![];
    let mut ajeno = None;
    let mut ms: Vec<String> = r.ctx.remotas.values().cloned().chain(r.ctx.vivas.values().map(|v| v.0.clone())).collect(); ms.sort(); ms.dedup();
    for m in ms {
        let a = format!("{m}.lxp");
        let mut s = compila(&a, &hay(&a).unwrap_or_default(), &hay, 0.0, 0);
        match s.programa() { Some(p) => servidores.push(format!("{}:\"{}\"", j(&m), generar::base64(&p.wasm))), None => ajeno = s.ctx.fallos.first().map(|f| (a, f.clone(), s.ctx.idioma())) }
    }
    let programa = programa.trim_start();
    let pendiente = if r.ctx.fallos.len() > antes { r.ctx.fallos.pop() } else { None };
    let mut s = format!("{{\"idioma\":{l},\"programa\":\"{programa}\",\"datos\":{datos},\"servidores\":{{{}}},\"ajeno\":{},\"pendiente\":{},\"errores\":{},\"notas\":{},\"explica\":{},\"congelado\":{},\"traducido\":{}}}",
        servidores.join(","), ajeno.map_or("null".into(), |(a, f, l)| format!("{{\"archivo\":{},\"lin\":{},\"msg\":{}}}", j(&a), f.lin, j(&f.msg.0[l]))),
        pendiente.map_or("null".into(), |f| format!("{{\"lin\":{},\"msg\":{}}}", f.lin, j(&f.msg.0[l]))),
        lista(r.ctx.fallos.iter().map(|f| format!("{{\"lin\":{},\"col\":{},\"len\":{},\"linea\":{},\"msg\":{},\"sug\":{}}}", f.lin, f.col, f.len, j(&r.ctx.lineas[f.lin - 1]), j(&f.msg.0[l]), f.sug.as_ref().map_or("null".into(), |s| j(s)))).collect()),
        lista(r.ctx.notas.iter().map(|n| format!("{{\"lin\":{},\"antes\":{},\"despues\":{}}}", n.lin, j(&n.antes), j(&n.despues))).collect()),
        lista(salida::explica(&r.arbol, l).iter().map(|x| format!("[{},{},{}]", x.0, x.1, j(&x.2))).collect()),
        j(&salida::codigo(&r.arbol, l)), j(&salida::codigo(&r.arbol, 1 - l))).into_bytes();
    let mut o = (s.len() as u32).to_le_bytes().to_vec();
    o.append(&mut s);
    Box::leak(o.into_boxed_slice()).as_ptr()
}

/// Para el servidor de prueba de la página: op \0 clave \0 (sal o cifrada). Misma salida que `corre`.
/// # Safety
/// Igual que `corre`.
#[no_mangle]
pub unsafe extern "C" fn cifra_web(p: *mut u8, n: usize) -> *const u8 {
    let e = String::from_utf8_lossy(&Vec::from_raw_parts(p, n, n.max(1))).into_owned();
    let v: Vec<&str> = e.split('\0').collect();
    let mut s = if v[0] == "0" { format!("\"{}${}\"", v[2], cifra::hex(&cifra::pbkdf2(v[1].as_bytes(), v[2].as_bytes(), cifra::VUELTAS))) } else { cifra::coincide(v[1], v[2]).to_string() }.into_bytes();
    let mut o = (s.len() as u32).to_le_bytes().to_vec();
    o.append(&mut s);
    Box::leak(o.into_boxed_slice()).as_ptr()
}
