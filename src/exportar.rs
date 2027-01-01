//! La puerta de salida: un programa de Luxion escrito como JavaScript que se puede leer.
use crate::{expr::*, parser::{Nodo, V}, tabla::*, Ctx, Msg};
use std::collections::{HashMap, HashSet};

pub const AYUDA: &str = include_str!("ayuda.js");
pub const AYUDA_PAGINA: &str = include_str!("ayuda_pagina.js");
pub const AYUDA_SERVIDOR: &str = include_str!("ayuda_servidor.js");

struct Ex2<'a> {
    c: &'a Ctx,
    r: String,
    d: usize,
    fichas: HashMap<String, Vec<String>>,
    cambian: HashSet<String>,
    numeros: HashSet<String>,
    globales: HashSet<String>,
    cuenta: HashMap<&'static str, usize>,
    /// nombres que ya son otra cosa en este punto (parámetros y locales)
    locales: Vec<HashSet<String>>,
    falla: Option<(usize, Msg)>,
    funcs: HashSet<String>,
    pintan: HashSet<String>,
    puras: HashMap<String, bool>,
}

fn recorre(v: &[Nodo], f: &mut dyn FnMut(&Nodo)) { for n in v { f(n); if let Some(V::Sen(s)) = n.get('s') { recorre(std::slice::from_ref(s), f); } recorre(&n.hijos, f); } }

pub fn exporta(v: &[Nodo], c: &Ctx) -> Result<String, (usize, Msg)> {
    let mut x = Ex2 { c, r: String::new(), d: 0, fichas: HashMap::new(), cambian: HashSet::new(), numeros: HashSet::new(), globales: HashSet::new(), cuenta: HashMap::new(), locales: vec![HashSet::new()], falla: None, funcs: HashSet::new(), pintan: HashSet::new(), puras: HashMap::new() };
    (x.pintan, x.puras) = crate::librerias::pintoras(v);
    recorre(v, &mut |n| if ["funcion", "compartir"].contains(&n.id) { x.funcs.insert(n.nom('f').unwrap().into()); });
    for n in v { if ["variable", "fijo", "suma", "lista", "leer", "todos", "lanza", "espera"].contains(&n.id) && n.nom('v').is_some() { x.globales.insert(n.nom('v').unwrap().into()); } }
    // un nombre es numérico si todo lo que se le asigna lo es; con eso el código sale más limpio
    let mut malos: HashSet<String> = HashSet::new();
    let mut dan: Vec<(String, Ex)> = vec![];
    recorre(v, &mut |n| {
        let Some(k) = n.nom('v').map(String::from) else {
            if n.id == "ficha" { if let Some(V::Noms(y)) = n.get('n') { x.fichas.insert(n.nom('f').unwrap().into(), y.clone()); } }
            if let Some(V::Noms(y)) = n.get('n') { malos.extend(y.iter().cloned()); }
            return;
        };
        if ["nuevo", "agregar", "incrementar", "decrementar", "quitar", "recordar"].contains(&n.id) { x.cambian.insert(k.clone()); }
        match (n.id, n.exp()) { ("incrementar" | "decrementar", None) => {} ("variable" | "fijo" | "suma" | "nuevo" | "agregar" | "incrementar" | "decrementar", Some(e)) => dan.push((k, e.clone())), ("nuevocampo", _) => {} _ => { malos.insert(k); } }
    });
    x.numeros = dan.iter().map(|d| d.0.clone()).filter(|k| !malos.contains(k)).collect();
    loop { let quita: Vec<String> = dan.iter().filter(|(k, e)| x.numeros.contains(k) && !x.numero(e)).map(|d| d.0.clone()).collect(); if quita.is_empty() { break; } for q in quita { x.numeros.remove(&q); } }
    if c.servidor { x.cuerpo(v, None); let p = x.r.trim_end().to_string(); x.r = format!("{p}\n\narrancar();\n"); }
    else {
        x.l("correr(async () => {"); x.d += 1;
        let mut ms: std::collections::BTreeMap<&str, Vec<&String>> = Default::default();
        for (k, (m, lista)) in &c.vivas { x.globales.insert(k.clone()); x.cambian.insert(k.clone()); ms.entry(m).or_default().push(k); x.l(&format!("let {} = {};", n(k), if *lista { "[]" } else { "\"\"" })); }
        for (m, mut ks) in ms { ks.sort(); x.l(&format!("escuchar({}, (llega) => {{", cita(m))); for k in ks { x.l(&format!("  {} = llega.{k};", n(k))); } x.l("});"); }
 x.cuerpo(v, None); x.d -= 1; let p = x.r.trim_end().to_string(); x.r = format!("{p}\n}});\n"); }
    match x.falla { Some(f) => Err(f), None => Ok(x.r) }
}

fn n(s: &str) -> String {
    const OCUPADO: &str = " break case catch class const continue debugger default delete do else enum export extends finally for function if import in instanceof new null return super switch this throw try typeof var void while with yield let static await async arguments eval es num suma resta por entre resto orden cierto lista dato poner leer crear fondo mover dentroDe donde junta sonar escuchar compartidos prepararFoto alto juego chocan producto matriz ladoDe lanzar esperar dormir copia libre al vivo zona correr decir error servidor falla agregar quitar aTexto separar unir reemplazar azar elegir redondear ahora posicion parte elemento contiene pedir secreto fallaAfuera letras uno sinNombre archivo recordar recordado funciones rutas arrancar cifrar coincide llave guardar http fs path turno res r document window name status ";
    if OCUPADO.contains(&format!(" {s} ")) { format!("{s}_") } else { s.into() }
}
/// Una acción puesta directo dentro de un elemento (que no sea caja): es lo que hace al tocarlo.
fn suelta(h: &Nodo) -> bool { !["engpu", "tocar", "escribir", "cambio", "pasar", "enviar", "", "#"].contains(&h.id) && !ELEMENTOS.contains(&h.id) && !ESTILOS.contains(&h.id) }
fn cita(s: &str) -> String { crate::web::j(s) }

impl Ex2<'_> {
    fn l(&mut self, s: &str) { if !s.is_empty() { self.r += &"  ".repeat(self.d); self.r += s; } self.r.push('\n'); }
    fn numero(&self, e: &Ex) -> bool { match e { Ex::Num(_) => true, Ex::Var(v, _) => self.numeros.contains(v), Ex::Neg(a) => self.numero(a), Ex::Bin(Op::Mas | Op::Menos | Op::Por | Op::Entre | Op::Resto, a, b) => self.numero(a) && self.numero(b), _ => false } }
    fn logico(&self, e: &Ex) -> bool { matches!(e, Ex::Bool(_) | Ex::No(_) | Ex::Bin(Op::O | Op::Y | Op::Es | Op::NoEs | Op::Mayor | Op::Menor | Op::MayorI | Op::MenorI | Op::Contiene, ..)) }
    fn cond(&self, e: &Ex) -> String { if self.logico(e) { let s = self.e(e); s.strip_prefix('(').and_then(|x| x.strip_suffix(')')).filter(|x| { let mut d = 0; x.chars().all(|c| { if c == '(' { d += 1 } else if c == ')' { d -= 1 } d >= 0 }) }).map_or(s.clone(), String::from) } else { format!("cierto({})", self.e(e)) } }
    fn e(&self, e: &Ex) -> String {
        let dos = |a: &Ex, b: &Ex| format!("{}, {}", self.e(a), self.e(b));
        match e {
            Ex::Num(x) => x.parse::<f64>().map_or(x.clone(), |f| f.to_string()),
            Ex::Bool(b) => b.to_string(),
            Ex::Var(v, _) => n(v),
            Ex::Id(i, _) => format!("leer(${i})"),
            Ex::Lista(v) => format!("[{}]", v.iter().map(|x| self.e(x)).collect::<Vec<_>>().join(", ")),
            Ex::Txt(s) => {
                let p = crate::generar::partes(s);
                if p.iter().all(|x| x.is_ok()) { return cita(&p.into_iter().map(|x| x.unwrap()).collect::<String>()); }
                format!("`{}`", p.into_iter().map(|x| match x { Ok(t) => t.replace('\\', "\\\\").replace('`', "\\`").replace("${", "\\${"), Err(v) => format!("${{aTexto({})}}", n(&v)) }).collect::<String>())
            }
            Ex::Neg(a) => if self.numero(a) { format!("-{}", self.e(a)) } else { format!("resta(0, {})", self.e(a)) },
            Ex::No(a) => format!("!{}", if self.logico(a) { let s = self.e(a); if s.starts_with('(') || s.starts_with('!') || s.starts_with("es(") { s } else { format!("({s})") } } else { format!("cierto({})", self.e(a)) }),
            Ex::Campo(c, a) => format!("dato({}, {})", self.e(a), cita(c)),
            Ex::Bin(op @ (Op::Y | Op::O), a, b) => { let c = |x: &Ex| if self.logico(x) { self.e(x) } else { format!("cierto({})", self.e(x)) }; format!("({} {} {})", c(a), if *op == Op::Y { "&&" } else { "||" }, c(b)) }
            Ex::Bin(Op::Mas, a, b) if pega(e) => format!("junta({})", dos(a, b)),
            Ex::Bin(Op::Contiene, a, b) => format!("contiene({})", dos(a, b)),
            Ex::Bin(op, a, b) => {
                let (s, f) = match op { Op::Mas => ("+", "suma"), Op::Menos => ("-", "resta"), Op::Por => ("*", "por"), Op::Entre => ("", "entre"), Op::Resto => ("", "resto"), Op::Es | Op::NoEs => (if *op == Op::Es { "===" } else { "!==" }, "es"), Op::Mayor => (">", "orden"), Op::Menor => ("<", "orden"), Op::MayorI => (">=", "orden"), _ => ("<=", "orden") };
                if !s.is_empty() && self.numero(a) && self.numero(b) { format!("({} {s} {})", self.e(a), self.e(b)) }
                else { match f { "es" if *op == Op::NoEs => format!("!es({})", dos(a, b)), "orden" => format!("(orden({}) {s} 0)", dos(a, b)), _ => format!("{f}({})", dos(a, b)) } }
            }
            Ex::Llama(f, _, a) => {
                let a: Vec<String> = a.iter().map(|x| self.e(x)).collect();
                if let Some(c) = self.fichas.get(f) { return format!("{{ _: {}, {} }}", cita(f), c.iter().zip(&a).map(|(k, v)| if n(k) == *v && n(k) == *k { v.clone() } else { format!("{k}: {v}") }).collect::<Vec<_>>().join(", ")); }
                if let Some(m) = self.c.remotas.get(f) { return format!("(await servidor({}))", std::iter::once(cita(&format!("{m}/{f}"))).chain(a).collect::<Vec<_>>().join(", ")); }
                if !self.funcs.contains(f) { if let Some(p) = general(f) { return if p == 12 || p == 13 || p == 14 || p == 16 { format!("juego.{}({})", GENERALES[p].0, a.join(", ")) } else if p == 6 { format!("ahora({})", f == "ahora") } else { format!("{}({})", GENERALES[p].0, a.join(", ")) }; } }
                if self.c.servidor && !self.funcs.contains(f) && ["pedir", "request"].contains(&f.as_str()) { return format!("(await pedir({}))", a.join(", ")); }
                if self.c.servidor { if let Some(p) = propia(f) { return format!("{}({})", PROPIAS[p].0, a.join(", ")); } }
                format!("(await {}({}))", n(f), a.join(", "))
            }
        }
    }
    /// Sin los paréntesis de más cuando la expresión va sola.
    fn sola(&self, e: &Ex) -> String { let s = self.e(e); if matches!(e, Ex::Llama(..) | Ex::Bin(..)) && s.starts_with('(') && s.ends_with(')') { s[1..s.len() - 1].into() } else { s } }
    fn cuerpo(&mut self, v: &[Nodo], caja: Option<&str>) { for x in v { if x.b() != B::Rama { self.nodo(x, caja); } } }
    fn dentro(&mut self, v: &[Nodo], caja: Option<&str>) { self.d += 1; self.locales.push(HashSet::new()); self.cuerpo(v, caja); self.locales.pop(); self.d -= 1; }
    fn define(&mut self, v: &str, e: &str) { let p = if self.cambian.contains(v) || self.globales.contains(v) && self.cambian.contains(v) { "let" } else { "const" }; if self.locales.len() > 1 { self.locales.last_mut().unwrap().insert(v.into()); } self.l(&format!("{p} {} = {e};", n(v))); }
    /// Variables del programa que se usan para dibujar.
    fn usa(&self, v: &[Nodo]) -> Vec<String> {
        fn de(e: &Ex, f: &mut dyn FnMut(&str)) { match e { Ex::Var(v, _) => f(v), Ex::Txt(s) => huecos(s).iter().for_each(|h| f(h)), Ex::Lista(v) | Ex::Llama(_, _, v) => v.iter().for_each(|x| de(x, f)), Ex::Bin(_, a, b) => { de(a, f); de(b, f) } Ex::No(a) | Ex::Neg(a) | Ex::Campo(_, a) => de(a, f), _ => {} } }
        fn ve(v: &[Nodo], en: bool, f: &mut dyn FnMut(&str)) { for n in v { if ["tocar", "escribir", "cambio", "pasar", "enviar"].contains(&n.id) || (en && suelta(n)) { continue; } if let Some(e) = n.exp() { de(e, f) } if let Some(V::Sen(s)) = n.get('s') { ve(std::slice::from_ref(s), en, f) } ve(&n.hijos, ELEMENTOS.contains(&n.id) && !GRUPOS.contains(&n.id), f) } }
        let mut r: Vec<String> = vec![];
        let mut todo = false;
        recorre(v, &mut |n| if let Some(V::Exp(Ex::Llama(f, _, a))) = n.get('x') { if self.puras.get(f) == Some(&true) { todo = true } for x in a { de(x, &mut |q| if self.globales.contains(q) && self.cambian.contains(q) && !r.iter().any(|y| y == q) { r.push(q.into()) }) } });
        if todo { let mut g: Vec<String> = self.globales.iter().filter(|g| self.cambian.contains(*g)).cloned().collect(); g.sort(); return g; }
        ve(v, false, &mut |x| if self.globales.contains(x) && self.cambian.contains(x) && !self.locales.iter().any(|l| l.contains(x)) && !r.iter().any(|y| y == x) { r.push(x.into()) });
        r
    }
    /// Solo dibuja: se puede volver a armar sin repetir efectos.
    fn pura(v: &[Nodo], en: bool, p: &HashMap<String, bool>) -> bool { v.iter().all(|n| {
        let el = ELEMENTOS.contains(&n.id) && !GRUPOS.contains(&n.id);
        if ["tocar", "escribir", "cambio", "pasar", "enviar"].contains(&n.id) { return true; }
        if n.id == "llamar" { return en || matches!(n.get('x'), Some(V::Exp(Ex::Llama(f, ..))) if p.contains_key(f)); }
        if !el && !GRUPOS.contains(&n.id) && !["si", "sino", "sinosi", "paracada", "fijo", "", "#"].contains(&n.id) && !ESTILOS.contains(&n.id) { return en; }
        let s = match n.get('s') { Some(V::Sen(s)) => Self::pura(std::slice::from_ref(s), el, p), _ => true };
        s && Self::pura(&n.hijos, el, p)
    }) }
    fn dibuja(&self, v: &[Nodo]) -> bool { let mut hay = false; recorre(v, &mut |n| hay |= ELEMENTOS.contains(&n.id) || matches!(n.get('x'), Some(V::Exp(Ex::Llama(f, ..))) if self.pintan.contains(f))); hay }

    fn nodo(&mut self, x: &Nodo, caja: Option<&str>) {
        let e = x.exp().map(|e| self.sola(e)).unwrap_or_else(|| "\"\"".into());
        let v = x.nom('v').unwrap_or("").to_string();
        let i = x.nom('i').map(|i| format!("${i}"));
        let sen: Vec<Nodo> = match x.get('s') { Some(V::Sen(s)) => vec![(**s).clone()], _ => vec![] };
        let hijos: &[Nodo] = if sen.is_empty() { &x.hijos } else { &sen };
        let params = |x: &Nodo| match x.get('n') { Some(V::Noms(p)) => p.clone(), _ => vec![] };
        let arriba = self.locales.len() == 1 && !self.c.servidor;
        if arriba && ["si", "paracada"].contains(&x.id) && self.dibuja(std::slice::from_ref(x)) && Self::pura(std::slice::from_ref(x), false, &self.puras) {
            let u = self.usa(std::slice::from_ref(x));
            if !u.is_empty() {
                self.l(&format!("await zona(() => [{}], async (caja) => {{", u.iter().map(|v| n(v)).collect::<Vec<_>>().join(", ")));
                self.d += 1; self.locales.push(HashSet::new());
                self.nodo(x, Some("caja"));
                self.locales.pop(); self.d -= 1; self.l(&if let Some(c) = caja { format!("}}, {c});") } else { "});".into() });
                return;
            }
        }
        match x.id {
            "" => self.l(""),
            "#" => { let t = x.nom('t').unwrap_or("").trim_start_matches(['/', '#']).trim().to_string(); self.l(&format!("// {t}")) }
            "viva" => { let e = x.exp().map_or("[]".into(), |e| self.e(e)); self.cambian.insert(v.clone()); self.define(&v, &e); self.l(&format!("compartidos.{0} = () => {0};", n(&v))) }
            "cuadro" => { self.l("juego.cuadro(() => correr(async () => {"); self.dentro(hijos, None); self.l("}));") }
            id if DIBUJOS.contains(&id) => {
                let q = |c: char| match x.get(c) { Some(V::Exp(e)) => self.sola(e), _ => "0".into() };
                let c = cita(&x.nom('c').map_or(String::new(), tinte));
                self.l(&format!("juego.dibuja([{}, {}, {}, {}, {}, {c}{}]);", cita(if id == "dibujo" { "foto" } else { id }), q('p'), q('q'), q('r'), q('h'), if x.exp().is_some() { format!(", aTexto({e})") } else { String::new() }))
            }
            "mandar" => if let Some(V::Exp(f)) = x.get('x') { let s = self.sola(f); self.l(&format!("{}.catch(() => {{}});", s.strip_prefix("await ").unwrap_or(&s))) },
            "todos" => {
                let (f, Some(V::Exp(p))) = (x.nom('f').unwrap().to_string(), x.get('p')) else { return };
                let gs = self.globales.clone();
                match crate::gpu::cuenta(&f, p, &|n| gs.contains(n)) {
                    Ok((src, usa)) => { let d = usa.iter().map(|u| format!("{}: {}", crate::gpu::nombre(u), n(u))).collect::<Vec<_>>().join(", "); let c = self.sola(p); self.define(&v, &format!("juego.cuenta({}, lista({e}), {{ {d} }}) ?? {e}.map(({}) => {c})", cita(&src), n(&f))) }
                    Err(m) => { self.falla.get_or_insert((x.lin.max(1), m)); }
                }
            }
            "engpu" => {
                let gs = self.globales.clone();
                match crate::gpu::pinta(&x.hijos, &|n| gs.contains(n)) {
                    Ok((src, usa)) => { let c = caja.unwrap_or("").to_string(); self.l(&format!("juego.pinta({c}, `{src}`);")); for u in usa { self.l(&format!("await vivo(() => juego.dato({c}, \"{}\", {}));", crate::gpu::nombre(&u), n(&u))); } }
                    Err(f) => { self.falla.get_or_insert(f); }
                }
            }
            "entrenar" => { self.falla.get_or_insert((x.lin.max(1), Msg::new("Entrenar corre en tu computadora, no en una página: luxion archivo.lux", "Training runs on your computer, not on a page: luxion file.lux"))); }
            "sonar" => self.l(&format!("sonar({e});")),
            "variable" | "fijo" | "suma" => self.define(&v, &e),
            "lista" => { let e = x.exp().map_or("[]".into(), |e| self.e(e)); self.define(&v, &e) }
            "leer" => self.define(&v, &format!("leer({})", i.unwrap())),
            "nuevo" => self.l(&format!("{} = {e};", n(&v))),
            "nuevocampo" => self.l(&format!("cambiarDato({}, {}, {e});", n(&v), cita(x.nom('f').unwrap()))),
            "agregar" => self.l(&format!("{0} = agregar({0}, {e});", n(&v))),
            "quitar" => self.l(&format!("{0} = quitar({0}, {e});", n(&v))),
            "incrementar" | "decrementar" => {
                let mas = x.id == "incrementar";
                let s = if self.numeros.contains(&v) { match x.exp() { None => format!("{}{};", n(&v), if mas { "++" } else { "--" }), Some(_) => format!("{} {}= {e};", n(&v), if mas { "+" } else { "-" }) } }
                    else { format!("{0} = {1}({0}, {2});", n(&v), if mas { "suma" } else { "resta" }, if x.exp().is_some() { e } else { "1".into() }) };
                self.l(&s)
            }
            "recordar" => { self.l(&format!("{0} = recordado({1}, {0});", n(&v), cita(&v))); if self.c.servidor { self.l(&format!("recordar({}, () => {});", cita(&v), n(&v))) } else { self.l(&format!("repintar.push(() => recordar({}, () => {}));", cita(&v), n(&v))) } }
            "ficha" | "usar" => {}
            "poner" => self.l(&format!("poner({}, {e});", i.unwrap())),
            "mostrar" | "ocultar" => self.l(&format!("{}.hidden = {};", i.unwrap(), x.id == "ocultar")),
            "vaciar" => self.l(&format!("{}.replaceChildren();", i.unwrap())),
            "decir" => { let f = if self.c.servidor { format!("console.log(aTexto({e}));") } else { format!("decir({e});") }; self.l(&f) }
            "tema" => self.l(&format!("document.body.style.cssText = {};", cita(&crate::generar::vars(x)))),
            id if MUEVE.contains(&id) => { let s = if x.exp().is_some() { e } else { "0.5".into() }; self.l(&match x.nom('m') { Some(m) => format!("mover({}, {}, {s}, {});", i.unwrap(), cita(id), m.trim_end_matches(|c: char| !c.is_ascii_digit())), None => format!("mover({}, {}, {s});", i.unwrap(), cita(id)) }) }
            "alerta" => self.l(&format!("decir({e}, \"lux-aviso\");")),
            "ir" => { let u = match x.get('t') { Some(V::Exp(t)) => self.e(t), _ => cita(&format!("{}.html", x.nom('w').unwrap())) }; self.l(&format!("location.href = {u};")) }
            "llamar" => if let Some(V::Exp(f)) = x.get('x') {
                let s = self.sola(f);
                match (caja, f) { (Some(c), Ex::Llama(g, ..)) if self.pintan.contains(g) => self.l(&format!("await dentroDe({c}, async () => {s});")), _ => self.l(&format!("{s};")) }
            },
            "responder" => {
                if let Some(k) = x.nom('k') { self.l(&format!("respuesta.estado = {k};")); }
                self.l(&if x.exp().is_some() { format!("return {e};") } else { "return;".into() })
            }
            "error" => { let s = if self.c.servidor { format!("error({e}, {});", x.nom('k').unwrap_or("400")) } else { format!("falla(aTexto({e}));") }; self.l(&s) }
            "romper" => self.l("break;"),
            "continuar" => self.l("continue;"),
            "si" => {
                let c = self.cond(x.exp().unwrap());
                self.l(&format!("if ({c}) {{"));
                self.dentro(hijos, caja);
                for r in x.hijos.iter().filter(|h| h.b() == B::Rama) {
                    let c = r.exp().map_or(String::new(), |e| format!("if ({}) ", self.cond(e)));
                    self.l(&format!("}} else {c}{{")); self.dentro(&r.hijos, caja);
                }
                self.l("}")
            }
            "mientras" => { let c = self.cond(x.exp().unwrap()); self.l(&format!("while ({c}) {{")); self.dentro(hijos, caja); self.l("}") }
            "repetir" => { let i = ["i", "j", "k"][self.cuenta.entry("i").or_insert(0).to_owned() % 3]; *self.cuenta.get_mut("i").unwrap() += 1; let t = if self.numero(x.exp().unwrap()) { e } else { format!("num({e})") }; self.l(&format!("for (let {i} = 0; {i} < {t}; {i}++) {{")); self.dentro(hijos, caja); self.l("}"); *self.cuenta.get_mut("i").unwrap() -= 1; }
            "paracada" => { self.l(&format!("for (const {} of lista({e})) {{", n(&v))); self.locales.push([v].into()); self.dentro(hijos, caja); self.locales.pop(); self.l("}") }
            "intentar" => {
                self.l("try {"); self.dentro(hijos, caja);
                let mut hay = false;
                for r in x.hijos.iter().filter(|h| h.b() == B::Rama) {
                    if r.id == "capturar" { hay = true; self.l("} catch (fallo) {"); if let Some(v) = r.nom('v') { self.d += 1; self.l(&format!("const {} = fallo.message;", n(v))); self.d -= 1; } }
                    else { if !hay { self.l("} catch {"); hay = true; } self.l("} finally {"); }
                    self.dentro(&r.hijos, caja);
                }
                self.l(if hay { "}" } else { "} catch {}" })
            }
            "funcion" => { let p = params(x); let f = n(x.nom('f').unwrap()); self.l(&format!("async function {f}({}) {{", p.iter().map(|v| n(v)).collect::<Vec<_>>().join(", "))); self.locales.push(p.into_iter().collect()); self.dentro(hijos, None); self.locales.pop(); self.l("}") }
            "compartir" if x.nom('f').is_some_and(|f| f.starts_with("hilo_")) => { let mut y = x.clone(); y.id = "funcion"; self.nodo(&y, caja) }
            "lanza" => {
                let f = match (x.nom('f'), x.exp()) { (Some(f), Some(Ex::Lista(v))) => { let a: Vec<String> = v.iter().map(|a| self.sola(a)).collect(); let ps: Vec<String> = (0..a.len()).map(|i| format!("d{i}")).collect(); format!("lanzar((({}) => () => {f}({}))({}))", ps.join(", "), ps.iter().map(|p| format!("copia({p})")).collect::<Vec<_>>().join(", "), a.join(", ")) } _ => format!("lanzar(() => dormir({e}))") };
                self.define(&v, &f)
            }
            "espera" => { let h = n(x.nom('f').unwrap()); if v.is_empty() { self.l(&format!("await esperar({h});")) } else { self.define(&v, &format!("await esperar({h})")) } }
            "compartir" | "ruta" => {
                let mut p = params(x);
                let camino = match x.get('t') { Some(V::Exp(Ex::Txt(t))) => t.clone(), _ => String::new() };
                if x.id == "ruta" { p.push("cuerpo".into()); p.extend(camino.split('/').filter_map(|p| p.strip_prefix(':')).map(String::from)); }
                let ps = std::iter::once("respuesta".to_string()).chain(p.iter().map(|v| n(v))).collect::<Vec<_>>().join(", ");
                if x.id == "ruta" { self.l(&format!("rutas.push([{}, {}, async ({ps}) => {{", cita(&x.nom('w').unwrap().to_uppercase()), cita(&camino))) }
                else { let f = x.nom('f').unwrap(); self.l(&format!("async function {}({}) {{", n(f), p.iter().map(|v| n(v)).collect::<Vec<_>>().join(", "))); self.d += 1; self.l("const respuesta = this ?? {};"); self.d -= 1; }
                self.locales.push(p.into_iter().collect()); self.dentro(hijos, None); self.locales.pop();
                if x.id == "ruta" { self.l("}]);") } else { let g = x.nom('f').unwrap(); let f = n(g); self.l("}"); self.l(&format!("funciones[\"{g}\"] = (respuesta, ...datos) => {f}.apply(respuesta, datos);")) }
            }
            "segundos" | "minutos" | "horas" => { let m = match x.id { "segundos" => 1000, "minutos" => 60000, _ => 3600000 }; let f = if self.c.servidor { "" } else { "correr(async " }; self.l(&format!("setInterval({}() => {}{{", if self.c.servidor { "async " } else { "" }, if f.is_empty() { "".into() } else { format!("{f}() => ") })); self.dentro(hijos, None); if self.c.servidor { self.d += 1; self.l("guardar();"); self.d -= 1; } self.l(&format!("}}{}, {m} * {e});", if self.c.servidor { "" } else { ")" })) }
            "tocar" | "escribir" | "cambio" | "pasar" | "enviar" => {
                let ev = match x.id { "tocar" => "click", "escribir" => "input", "cambio" => "change", "enviar" => "enter", _ => "mouseenter" };
                let o = i.or(caja.map(String::from)).unwrap_or("document.body".into());
                self.l(&format!("al({}, {o}, async () => {{", cita(ev))); self.dentro(hijos, None); self.l("});")
            }
            id if ELEMENTOS.contains(&id) => {
                let k = self.cuenta.entry(x.id).or_insert(0); *k += 1;
                let nombre = i.unwrap_or(format!("{}{k}", x.id));
                let t = match id { "titulo" => "h2", "texto" => "p", "boton" => "button", "entrada" => "input", "imagen" => "img", "fila" => "lux-fila", "rejilla" => "lux-rejilla", "foto" => "label", "lienzo" => "canvas", _ => "div" };
                self.l(&format!("const {nombre} = crear(\"{t}\"{});", caja.map_or(String::new(), |c| format!(", {c}"))));
                if let (Some(V::Exp(p)), Some(V::Exp(q))) = (x.get('p'), x.get('q')) { let (p, q) = (self.sola(p), self.sola(q)); self.l(&format!("juego.lienzo({nombre}, {p}, {q});")); }
                if id == "foto" { self.l(&format!("prepararFoto({nombre});")); }
                if let Some(ex) = x.exp() {
                    let s = match id { "entrada" => format!("{nombre}.placeholder = {e}"), "imagen" => format!("{nombre}.src = {e}"), _ => format!("poner({nombre}, {e})") };
                    let vivo = arriba && !self.usa(&[Nodo { hijos: vec![], ..x.clone() }]).is_empty();
                    let asinc = matches!(ex, Ex::Llama(..));
                    self.l(&if vivo { format!("await vivo({}() => {s});", if asinc { "async " } else { "" }) } else { format!("{s};") });
                }
                let acc: Vec<Nodo> = x.hijos.iter().filter(|h| !GRUPOS.contains(&id) && suelta(h)).cloned().collect();
                for h in x.hijos.iter().filter(|h| (GRUPOS.contains(&id) || !suelta(h)) && !h.id.is_empty() && h.b() != B::Rama) { self.nodo(h, Some(&nombre)); }
                if !acc.is_empty() { self.l(&format!("al(\"click\", {nombre}, async () => {{")); self.dentro(&acc, None); self.l("});"); }
            }
            id if ESTILOS.contains(&id) => {
                let q = match id { "fondo" => "backgroundColor", "color" => "color", "redondas" | "radio" => "borderRadius", "ancho" => "width", "alto" => "height", "tamano" => "fontSize", "margen" => "margin", "centrado" => "textAlign", "sombra" => "boxShadow", "negrita" => "fontWeight", _ => "padding" };
                let t = match x.nom('c').or(x.nom('m')) { Some(c) => tinte(c), None => match id { "centrado" => "center", "sombra" => "0 8px 24px #0003", "negrita" => "700", _ => "999px" }.into() };
                let t = if id != "negrita" && t.chars().all(|c| c.is_ascii_digit() || c == '.') { t + "px" } else { t };
                let o = i.or(caja.map(String::from)).unwrap_or_default();
                self.l(&if id == "alto" { format!("alto({o}, {});", cita(&t)) } else if id == "fondo" { format!("fondo({o}, {});", cita(&t)) } else { format!("{o}.style.{q} = {};", cita(&t)) });
                if let Some(g) = x.nom('g') { self.l(&format!("{o}.style.backgroundImage = \"linear-gradient(135deg, {t}, {})\";", tinte(g))); }
            }
            "probar" => {}
            "comprobar" => self.l(&format!("// {}", crate::salida::linea(x, self.c.idioma()))),
            _ => { let l = x.lin; self.falla.get_or_insert((l.max(1), Msg::new("Esta instrucción no se puede exportar a JavaScript.", "This instruction cannot be exported to JavaScript."))); }
        }
    }
}
