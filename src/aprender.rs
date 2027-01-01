//! `luxion aprender`: el tutorial. Es la misma página que se abre en el teléfono; sus fuentes están en `aprende/`.
use crate::servidor::Sitio;

pub fn sitio() -> Sitio {
    // el gzip lleva 10 bytes de cabecera, y `infla` se salta 2
    let motor = entrenador::png::infla(&include_bytes!("../aprende/motor.js.gz")[8..], 4 << 20).expect("motor");
    // todo en una sola página: el servidor no reparte .js a propósito, para que una subida nunca corra como código
    let t = include_str!("../web/aprende/index.html")
        .replace("<script src=\"motor.js\"></script>", &format!("<script>{}</script>", String::from_utf8_lossy(&motor)))
        .replace("<script src=\"lecciones.js\"></script>", &format!("<script>{}</script>", include_str!("../web/aprende/lecciones.js")));
    let mut s = Sitio::default();
    s.paginas.insert("/".into(), t);
    s
}
