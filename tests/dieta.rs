//! Si algo engorda de más, la versión no sale.
use luxion::*;
#[test] fn contador_bajo_15_kb() {
    let mut r = compila("contador.lux", &std::fs::read_to_string("ejemplos/contador.lux").unwrap(), &|_| None, 0.0, 1);
    let n = generar::pagina("Contador", &r.programa().unwrap(), 0, false, &[], "").len();
    assert!(n < 15 * 1024, "pesa {n} bytes");
}
