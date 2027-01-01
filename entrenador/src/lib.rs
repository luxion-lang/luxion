//! El entrenador de ai2train. Todo queda en `entrenamientos/<nombre>/`, y el modelo sale como un archivo de Luxion.
pub mod datos; pub mod png; mod modelo;
use datos::*;
use std::{fs, path::{Path, PathBuf}, time::Instant};

pub struct Receta { pub nombre: String, pub fuente: String, pub objetivo: String, pub vueltas: usize, pub neuronas: Vec<usize>, pub paciencia: usize }
pub struct Resumen { pub modelo: PathBuf, pub uso: String, pub nota: String }
/// Un número al azar que siempre sale igual con la misma semilla.
struct Azar(u64);
impl Azar { fn va(&mut self) -> f32 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 40) as f32 / (1u64 << 24) as f32 } fn revuelve(&mut self, v: &mut [usize]) { for i in (1..v.len()).rev() { v.swap(i, (self.va() * (i + 1) as f32) as usize % (i + 1)); } } }

fn punto(a: &[f32], b: &[f32]) -> f32 { let mut s = [0f32; 16]; let (x, y) = (a.chunks_exact(16), b.chunks_exact(16)); let r: f32 = x.remainder().iter().zip(y.remainder()).map(|(a, b)| a * b).sum(); for (p, q) in x.zip(y) { for i in 0..16 { s[i] += p[i] * q[i] } } s.iter().sum::<f32>() + r }
fn mas(a: &mut [f32], b: &[f32], k: f32) { for (x, y) in a.iter_mut().zip(b) { *x += y * k } }

/// Capas completas con ReLU. Cada fila lleva al final su sesgo.
#[derive(Clone)]
pub struct Red { pub capas: Vec<usize>, pub w: Vec<f32> }
impl Red {
    fn donde(&self) -> Vec<usize> { let mut r = vec![0]; for c in self.capas.windows(2) { r.push(r.last().unwrap() + (c[0] + 1) * c[1]); } r }
    fn nueva(capas: Vec<usize>, a: &mut Azar) -> Red {
        let mut w = vec![];
        for c in capas.windows(2) { let e = (6.0 / c[0] as f32).sqrt(); for _ in 0..c[1] { for _ in 0..c[0] { w.push((a.va() * 2.0 - 1.0) * e); } w.push(0.0); } }
        Red { capas, w }
    }
    fn corre(&self, x: &[f32], h: &mut Vec<Vec<f32>>) {
        h.clear(); h.push(x.to_vec());
        let d = self.donde();
        for (l, c) in self.capas.windows(2).enumerate() { let fin = l + 2 == self.capas.len(); let r = { let e = &h[l]; self.w[d[l]..d[l + 1]].chunks_exact(c[0] + 1).map(|f| { let v = punto(&f[..c[0]], e) + f[c[0]]; if fin { v } else { v.max(0.0) } }).collect() }; h.push(r); }
    }
}
fn suave(v: &mut [f32]) { let m = v.iter().cloned().fold(f32::MIN, f32::max); let mut s = 0.0; for x in v.iter_mut() { *x = (*x - m).exp(); s += *x } for x in v { *x /= s } }

/// Lo que hace falta para seguir donde se quedó.
struct Punto { vuelta: usize, red: Red, m: Vec<f32>, v: Vec<f32>, mejor: f32, desde: usize, buena: Vec<f32>, listo: bool }
const MARCA: &str = "ai2train 1";
fn nums(v: &[f32]) -> String { let mut s = String::with_capacity(v.len() * 10); for x in v { s += &x.to_string(); s.push(' '); } s }
impl Punto {
    fn escribe(&self, huella: &str) -> String { format!("{MARCA}\nhuella {huella}\nvuelta {}\nlisto {}\nmejor {} {}\ncapas {}\npesos {}\nm {}\nv {}\nbuena {}\n", self.vuelta, self.listo as u8, self.mejor, self.desde, self.red.capas.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(" "), nums(&self.red.w), nums(&self.m), nums(&self.v), nums(&self.buena)) }
    fn lee(t: &str, huella: &str) -> Option<Punto> {
        let mut l = t.lines(); if l.next()? != MARCA { return None; }
        let mut c = |k: &str| l.next()?.strip_prefix(k)?.strip_prefix(' ').map(String::from);
        if c("huella")? != huella { return None; }
        let vuelta = c("vuelta")?.parse().ok()?; let listo = c("listo")? == "1"; let me = c("mejor")?; let (a, b) = me.split_once(' ')?;
        let capas = c("capas")?.split_whitespace().map(|x| x.parse().ok()).collect::<Option<Vec<usize>>>()?;
        let mut f = |k| c(k)?.split_whitespace().map(|x| x.parse::<f32>().ok()).collect::<Option<Vec<f32>>>();
        let p = Punto { vuelta, listo, mejor: a.parse().ok()?, desde: b.parse().ok()?, red: Red { capas, w: f("pesos")? }, m: f("m")?, v: f("v")?, buena: f("buena")? };
        let n = *p.red.donde().last()?; [&p.red.w, &p.m, &p.v, &p.buena].iter().all(|x| x.len() == n).then_some(p)
    }
}
/// Se escribe aparte y luego se cambia de nombre: si se va la luz, no queda a medias.
fn guarda(p: &Path, t: &str) -> Result<(), String> { let s = p.with_extension("nuevo"); fs::write(&s, t).and_then(|_| fs::rename(&s, p)).map_err(|e| format!("No se pudo escribir {}: {e}", p.display())) }
fn fnv(b: &[u8], mut h: u64) -> u64 { for x in b { h = (h ^ *x as u64).wrapping_mul(0x100000001b3) } h }
pub fn carpeta(dir: &Path, nombre: &str) -> PathBuf { dir.join("entrenamientos").join(nombre) }

/// `dice` enseña el avance; `respalda` se llama después de guardar cada vuelta (y al final, con true).
pub fn entrena(dir: &Path, r: &Receta, de_cero: bool, dice: &mut dyn FnMut(&str), respalda: &mut dyn FnMut(bool)) -> Result<Resumen, String> {
    if r.nombre.is_empty() || r.nombre.len() > 39 || !r.nombre.starts_with(|c: char| c.is_ascii_lowercase()) || !r.nombre.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_') { return Err("El nombre del modelo lleva solo minúsculas sin acentos, números y _, porque así se va a llamar su archivo.".into()); }
    let sale = dir.join(format!("{}.lux", r.nombre));
    if fs::read_to_string(&sale).is_ok_and(|t| !t.starts_with(modelo::SELLO)) { return Err(format!("Ya existe {}.lux y no lo hizo ai2train, así que no se va a pisar. Ponle otro nombre al modelo.", r.nombre)); }
    let f = dir.join(&r.fuente);
    let d = if f.is_dir() { dibujos(&f)? } else {
        let b = fs::read(&f).map_err(|_| format!("No encuentro {}.", r.fuente))?;
        tabla(&String::from_utf8(b).map_err(|_| format!("{} no está en UTF-8. Guárdalo como CSV UTF-8.", r.fuente))?, &r.objetivo)?
    };
    let (n, k) = (d.x.len(), d.x[0].len());
    let sal = match &d.salida { Salida::Numero => 1, Salida::Opciones(o) => o.len() };
    let clases = d.salida != Salida::Numero;
    let mut h = fnv(format!("{}|{:?}|{k}|{sal}|{}|{:?}", r.objetivo, r.neuronas, r.paciencia, d.salida).as_bytes(), 0xcbf29ce484222325);
    for x in d.x.iter().chain([&d.y]) { for q in x { h = fnv(&q.to_le_bytes(), h); } }
    let huella = format!("{h:016x}");

    // 70 % para aprender, 15 % para saber cuándo parar, 15 % que no ve hasta el final
    let mut a = Azar(0x9E3779B97F4A7C15);
    let mut orden: Vec<usize> = (0..n).collect(); a.revuelve(&mut orden);
    let t = (n * 15 / 100).max(3);
    let (examen, resto) = orden.split_at(t); let (ojo, aula) = resto.split_at(t);
    let mut aula = aula.to_vec();
    let (mut media, mut esc) = (vec![0f32; k], vec![1f32; k]);
    if d.dibujos { media.fill(0.2); esc.fill(3.0); } else {
        for j in 0..k { let m = aula.iter().map(|i| d.x[*i][j] as f64).sum::<f64>() / aula.len() as f64; let v = aula.iter().map(|i| (d.x[*i][j] as f64 - m).powi(2)).sum::<f64>() / aula.len() as f64; media[j] = m as f32; esc[j] = if v > 1e-12 { (1.0 / v.sqrt()) as f32 } else { 0.0 }; }
    }
    // un dato que casi nunca cambia no debe pesar una barbaridad cuando sí cambia
    let tope = esc.iter().cloned().fold(0.0, f32::max); let tipico = { let mut e: Vec<f32> = esc.iter().cloned().filter(|e| *e > 0.0).collect(); e.sort_by(f32::total_cmp); e.get(e.len() / 2).copied().unwrap_or(1.0) };
    if k >= 16 && tope > tipico * 4.0 { for e in &mut esc { *e = e.min(tipico * 4.0) } }
    let (my, ey) = if clases { (0.0, 1.0) } else { let m = aula.iter().map(|i| d.y[*i]).sum::<f32>() / aula.len() as f32; let v = aula.iter().map(|i| (d.y[*i] - m).powi(2)).sum::<f32>() / aula.len() as f32; if v == 0.0 { return Err(format!("La columna {} siempre vale lo mismo: no hay nada que adivinar.", r.objetivo)); } (m, v.sqrt()) };
    let x: Vec<Vec<f32>> = d.x.iter().map(|f| (0..k).map(|j| (f[j] - media[j]) * esc[j]).collect()).collect();
    let y: Vec<f32> = d.y.iter().map(|v| (v - my) / ey).collect();

    let ocultas = if r.neuronas.is_empty() { vec![(k / 2).clamp(16, 64)] } else { r.neuronas.clone() };
    let capas: Vec<usize> = [k].into_iter().chain(ocultas.iter().copied()).chain([sal]).collect();
    let casa = carpeta(dir, &r.nombre);
    fs::create_dir_all(&casa).map_err(|e| format!("No se pudo crear {}: {e}", casa.display()))?;
    let ult = casa.join("ultimo.txt");
    let mut p = match fs::read_to_string(&ult).ok().filter(|_| !de_cero).and_then(|t| Punto::lee(&t, &huella)) {
        Some(mut p) if p.red.capas == capas => { if p.vuelta < r.vueltas && !p.listo { dice(&format!("Sigue desde la vuelta {}.", p.vuelta)); } else { dice("Este entrenamiento ya estaba terminado. Para empezar otra vez: --de-cero"); p.listo = true } p }
        _ => { let red = Red::nueva(capas, &mut a); let z = vec![0.0; red.w.len()]; let _ = fs::remove_file(casa.join("registro.csv")); let _ = fs::remove_file(casa.join("registro.txt")); Punto { vuelta: 0, m: z.clone(), v: z, mejor: f32::MAX, desde: 0, buena: red.w.clone(), red, listo: false } }
    };
    let opc = match &d.salida { Salida::Numero => "un número".into(), Salida::Opciones(o) => format!("{} opciones", o.len()) };
    let cab = format!("{}: {n} ejemplos con {} datos cada uno, para adivinar {opc}.{}", r.nombre, d.entradas.len(), if d.saltados > 0 { format!(" Se saltaron {} incompletos.", d.saltados) } else { String::new() });
    dice(&cab);
    let receta = format!("modelo {}\ndatos {}\nadivinar {}\nejemplos {n}\nneuronas {}\nvueltas {}\npaciencia {}\nhuella {huella}\n", r.nombre, r.fuente, r.objetivo, ocultas.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(" "), r.vueltas, r.paciencia);
    guarda(&casa.join("receta.txt"), &receta)?;
    // (error, aciertos de 0 a 1, diferencia media)
    let mide = |w: &Red, v: &[usize]| { let (mut e, mut b, mut q, mut h) = (0f64, 0usize, 0f64, vec![]); for i in v { w.corre(&x[*i], &mut h); let s = h.last_mut().unwrap(); if clases { let c = y[*i] as usize; let g = (0..sal).max_by(|a, b| s[*a].total_cmp(&s[*b])).unwrap(); b += (g == c) as usize; suave(s); e -= (s[c].max(1e-9) as f64).ln(); } else { let g = (s[0] - y[*i]) as f64; e += g * g; q += g.abs() * ey as f64; } } let k = v.len() as f64; ((e / k) as f32, b as f64 / k, q / k) };

    let ini = Instant::now();
    let mut lineas = vec![];
    let mut avisado = Instant::now();
    let pw = p.red.w.len();
    let don = p.red.donde();
    let mut g = vec![0f32; pw];
    while !p.listo && p.vuelta < r.vueltas {
        // cada vuelta revuelve distinto, pero igual si se repite: así seguir da lo mismo que no haber parado
        let mut az = Azar(0x2545F4914F6CDD1D ^ (p.vuelta as u64 + 1).wrapping_mul(0x9E3779B97F4A7C15)); az.va();
        aula.sort_unstable(); az.revuelve(&mut aula);
        let lotes = aula.len().div_ceil(32);
        let mut suma = 0f64;
        let mut h: Vec<Vec<f32>> = vec![];
        let lado = (k as f32).sqrt() as usize;
        for (li, lote) in aula.chunks(32).enumerate() {
            g.fill(0.0);
            for i in lote {
                // tres de cada cuatro veces, un dibujo se ve como si lo hubiera hecho otra mano
                if d.dibujos && az.va() < 0.75 { let v = png::otra_mano(&d.x[*i], lado, std::array::from_fn(|_| az.va())); p.red.corre(&v.iter().zip(media.iter().zip(&esc)).map(|(v, (m, e))| (v - m) * e).collect::<Vec<_>>(), &mut h); } else { p.red.corre(&x[*i], &mut h); }
                let mut dl = h.last().unwrap().clone();
                if clases { suave(&mut dl); let c = y[*i] as usize; suma -= (dl[c].max(1e-9) as f64).ln(); if d.dibujos { for z in dl.iter_mut() { *z -= 0.1 / sal as f32 } dl[c] -= 0.9; } else { dl[c] -= 1.0; } } else { dl[0] -= y[*i]; suma += (dl[0] * dl[0]) as f64; dl[0] = dl[0].clamp(-3.0, 3.0); }
                for l in (0..p.red.capas.len() - 1).rev() {
                    let c = p.red.capas[l]; let mut at = vec![0f32; c];
                    for (j, dj) in dl.iter().enumerate() { if *dj == 0.0 { continue; } let q = don[l] + j * (c + 1); mas(&mut g[q..q + c], &h[l], *dj); g[q + c] += dj; if l > 0 { mas(&mut at, &p.red.w[q..q + c], *dj); } }
                    for (z, v) in at.iter_mut().zip(&h[l]) { if *v <= 0.0 { *z = 0.0 } }
                    dl = at;
                }
            }
            // Adam, con el paso que baja poco a poco
            let paso = (p.vuelta * lotes + li + 1) as i32; let av = (p.vuelta * lotes + li) as f32 / (r.vueltas * lotes) as f32;
            let lr = 0.003 * (0.05 + 0.95 * 0.5 * (1.0 + (av * std::f32::consts::PI).cos()));
            let (c1, c2, ib) = (1.0 - 0.9f32.powi(paso), 1.0 - 0.999f32.powi(paso), 1.0 / lote.len() as f32);
            for j in 0..pw { let q = g[j] * ib; p.m[j] = 0.9 * p.m[j] + 0.1 * q; p.v[j] = 0.999 * p.v[j] + 0.001 * q * q; p.red.w[j] -= lr * (p.m[j] / c1 / ((p.v[j] / c2).sqrt() + 1e-8) + 0.01 * p.red.w[j]); }
        }
        p.vuelta += 1;
        let (e, b, q) = mide(&p.red, ojo);
        if !e.is_finite() || p.red.w.iter().any(|w| !w.is_finite()) { return Err("El entrenamiento se salió de control: los números crecieron sin límite. Revisa si hay datos con valores absurdos en la tabla.".into()); }
        if e < p.mejor { p.mejor = e; p.desde = p.vuelta; p.buena = p.red.w.clone(); }
        if p.vuelta - p.desde >= r.paciencia || p.vuelta == r.vueltas { p.listo = true; }
        let va = if clases { format!("acierta {} de cada 100", (b * 100.0).round()) } else { format!("se equivoca por {}", modelo::corto(q as f32)) };
        let tx = format!("Vuelta {} de {}: {va}", p.vuelta, r.vueltas);
        let csv = casa.join("registro.csv");
        let mut t = fs::read_to_string(&csv).unwrap_or("vuelta,error_al_aprender,error_al_probar,resultado,segundos\n".into());
        t += &format!("{},{:.5},{:.5},{:.5},{:.1}\n", p.vuelta, suma / aula.len() as f64, e, if clases { b } else { q }, ini.elapsed().as_secs_f32());
        guarda(&csv, &t)?;
        lineas.push(tx.clone());
        if p.vuelta == 1 || p.listo || avisado.elapsed().as_millis() > 700 { dice(&tx); avisado = Instant::now(); }
        guarda(&ult, &p.escribe(&huella))?;
        if !p.listo { respalda(false); }
    }
    let red = Red { capas: p.red.capas.clone(), w: p.buena.clone() };
    let (_, b, q) = mide(&red, examen);
    let nota = if clases { format!("Acierta {} de cada 100, medido con {} ejemplos que nunca vio.", (b * 100.0).round(), examen.len()) } else { format!("Se equivoca por {} en promedio, medido con {} ejemplos que nunca vio.", modelo::corto(q as f32), examen.len()) };
    // si siempre dijera lo más común, ¿qué tan bien le iría?
    let tonto = if let Salida::Opciones(o) = &d.salida { let c = (0..o.len()).max_by_key(|c| aula.iter().filter(|i| y[**i] as usize == *c).count()).unwrap(); let t = examen.iter().filter(|i| y[**i] as usize == c).count() as f64 / examen.len() as f64; if b <= t + 0.02 { format!("\nOjo: decir siempre \"{}\" acertaría {} de cada 100. Con estos datos no aprendió nada útil.", o[c], (t * 100.0).round()) } else { String::new() } } else { let t = examen.iter().map(|i| y[*i].abs()).sum::<f32>() * ey / examen.len() as f32; if q as f32 >= t * 0.95 { format!("\nOjo: decir siempre el promedio se equivocaría por {}. Con estos datos no aprendió nada útil.", modelo::corto(t)) } else { String::new() } };
    let nota = nota + &tonto;
    let paro = if p.vuelta < r.vueltas { format!("\nParó en la vuelta {} porque ya no mejoraba.", p.vuelta) } else { String::new() };
    let (lux, uso) = modelo::escribe(&r.nombre, &r.objetivo, &d, &red, &media, &esc, my, ey, &nota);
    guarda(&sale, &lux)?; guarda(&casa.join("modelo.lux"), &lux)?;
    if !lineas.is_empty() { let v = fs::read_to_string(casa.join("registro.txt")).unwrap_or_default(); guarda(&casa.join("registro.txt"), &format!("{v}{cab}\n{}\n{}{paro}\n\n", lineas.join("\n"), nota))?; }
    respalda(true);
    Ok(Resumen { modelo: sale, uso, nota: nota + &paro })
}
