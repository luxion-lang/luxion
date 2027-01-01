//! Cada pruebas/X.lux se compara con pruebas/X.espera.
//! Para aceptar un cambio a propósito: ACEPTAR=1 cargo test
use luxion::*;
use std::fs;

fn nada(_: &str) -> Option<String> { None }
fn vecino(n: &str) -> Option<String> { fs::read_to_string(format!("ejemplos/{n}")).ok() }
fn corre(s: &str, t: f32) -> Resultado { compila("a.lux", s, &nada, t, 7) }
fn congela(r: &Resultado) -> String { salida::codigo(&r.arbol, r.ctx.idioma()) }

#[test] fn archivos() {
    for e in fs::read_dir("pruebas").unwrap() {
        let p = e.unwrap().path();
        if p.extension().unwrap() != "lux" { continue; }
        let r = corre(&fs::read_to_string(&p).unwrap(), 0.0);
        let l = r.ctx.idioma();
        let sale = if r.ctx.fallos.is_empty() { salida::explica(&r.arbol, l).iter().map(|x| format!("{:>3} {}{}\n", x.0, "  ".repeat(x.1), x.2)).collect() } else { reporte("prueba", &r.ctx.lineas, &r.ctx.fallos, l) };
        let q = p.with_extension("espera");
        if std::env::var("ACEPTAR").is_ok() { fs::write(&q, &sale).unwrap(); }
        assert_eq!(sale, fs::read_to_string(&q).unwrap_or_default(), "{}", p.display());
    }
}
#[test] fn tabla_sin_huecos() {
    fn de(p: &str) -> Vec<&str> { let mut v: Vec<&str> = p.split(' ').filter(|w| w.starts_with('{')).collect(); v.sort(); v }
    for f in tabla::TABLA { for l in 0..2 { for p in f.f[l] {
        assert!(f.f[1 - l].iter().any(|q| de(q) == de(p)), "{}: \"{p}\" no existe en el otro idioma", f.id);
    } } }
}
#[test] fn traducir_ida_y_vuelta() {
    for a in ["contador.lux", "pagina.lux", "servidor.lxp"] {
        let r = compila(a, &vecino(a).unwrap(), &vecino, 0.0, 1);
        assert!(r.ctx.fallos.is_empty(), "{a}: {:?}", r.ctx.fallos);
        let en = compila(a, &salida::codigo(&r.arbol, 1), &vecino, 0.0, 1);
        assert!(en.ctx.fallos.is_empty(), "{a} en inglés: {:?}", en.ctx.fallos);
        assert_eq!(salida::codigo(&en.arbol, 0), salida::codigo(&r.arbol, 0));
    }
}
#[test] fn congelado_vale_a_cero() {
    let s = fs::read_to_string("pruebas/errores.lux").unwrap();
    for semilla in 0..300 {
        let r = compila("a.lux", &s, &nada, 1.0, semilla);
        assert!(r.ctx.fallos.is_empty(), "{:?}", r.ctx.fallos);
        let f = corre(&congela(&r), 0.0);
        assert!(f.ctx.fallos.is_empty(), "{}\n{:?}", congela(&r), f.ctx.fallos);
    }
}
#[test] fn la_semilla_repite_y_la_fiebre_varia() {
    let s = "voton rojito \"a\"\nmostar algo aqui\nesconde $x\ntito \"b\"\n";
    let c = |t, n| congela(&compila("a.lux", s, &nada, t, n));
    let distintos = |t| (0..60).map(|n| c(t, n)).collect::<std::collections::HashSet<_>>().len();
    assert_eq!(c(1.0, 5), c(1.0, 5));
    assert_eq!(distintos(0.3), 1);
    assert!(distintos(1.0) > 3);
}
#[test] fn lo_delicado_no_se_adivina() {
    for n in 0..100 { let r = compila("s.lxp", "conpartir borrar\n  decir \"x\"\nfin", &nada, 1.0, n); assert!(!r.ctx.fallos.is_empty()); }
}
#[test] fn servidor_y_pagina() {
    let r = |s: &str| compila("p.lux", s, &vecino, 0.0, 1).ctx.fallos;
    let f = r("usar servidor\ntexto $t \"\"\nponer saludr con \"Ana\" y 3 en $t");
    assert_eq!(f[0].sug.as_deref(), Some("poner saludar con \"Ana\" y 3 en $t"));
    assert!(r("usar servidor\ndecir secreto()")[0].msg.0[0].contains("no está compartida"));
    assert!(r("usar servidor\nsaludar con 1")[0].msg.0[0].contains("recibe 2 datos"));
    assert!(r("usar servidro")[0].msg.0[0].contains("No encuentro"));
}
#[test] fn configuracion() {
    assert_eq!(config("nombre \"x\"\nlux.temperatura.valor = 0.5").unwrap(), 0.5);
    assert_eq!(config("nombre \"x\"").unwrap(), 0.0);
    assert_eq!(config("lux.temperature.value = 5").unwrap_err().sug.unwrap(), "lux.temperature.value = 1");
    assert_eq!(config("lux.tempeture.value = 0").unwrap_err().sug.unwrap(), "lux.temperature.value = 0");
}
/// Basura al azar, a todas las temperaturas: puede dar error, pero nunca tronar.
#[test] fn basura() {
    let piezas: Vec<String> = tabla::TABLA.iter().flat_map(|f| f.f[0].iter().chain(f.f[1])).flat_map(|p| p.split(' ')).map(String::from)
        .chain(["x", "$x", "\"a {x} b\"", "\"", "3", "20px", "#fff", "(", ")", "[", ",", "ñandú", "💀", "{", "\\", "-", "y", "no", "rojito", "\n", "\n  ", "\n", "\nfin\n"].map(String::from)).collect();
    let mut z = 12345u64;
    let mut d = |n: usize| { z ^= z << 13; z ^= z >> 7; z ^= z << 17; (z % n as u64) as usize };
    for i in 0..4000 {
        let s: String = (0..d(24)).map(|_| piezas[d(piezas.len())].clone() + " ").collect();
        for t in [0.0, 0.5, 1.0] { let r = compila(if i % 2 == 0 { "a.lux" } else { "a.lxp" }, &s, &nada, t, i as u64); let _ = (congela(&r), salida::codigo(&r.arbol, 1), salida::explica(&r.arbol, 0), reporte("a", &r.ctx.lineas, &r.ctx.fallos, 0)); }
    }
}
#[test] fn documentacion() {
    for d in ["README.md", "docs/SINTAXIS.md"] {
        let t = fs::read_to_string(d).unwrap();
        for (i, b) in t.split("```").enumerate().filter(|x| x.0 % 2 == 1) {
            let (l, s) = b.split_once('\n').unwrap();
            if l != "lux" && l != "lxp" { continue; }
            let mut r = compila(&format!("a.{l}"), s, &nada, 0.0, 1);
            // un bloque entrenar está bien escrito, pero no es una página
            if entrenar::hay(&r.arbol) { assert!(r.ctx.fallos.is_empty(), "{d}, bloque {i}: {}", reporte(d, &r.ctx.lineas, &r.ctx.fallos, 0)); continue; }
            let p = r.programa().is_some();
            assert!(p, "{d}, bloque {i}: {}", reporte(d, &r.ctx.lineas, &r.ctx.fallos, 0));
            assert!(exportar::exporta(&r.bajo(), &r.ctx).is_ok());
        }
    }
}
