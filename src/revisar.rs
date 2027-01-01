//! Revisión: lo que está bien escrito pero no tiene sentido.
use crate::{hilos, expr::*, fiebre::mas_parecido, parser::{Nodo, V}, salida, tabla::*, Ctx, Msg};
use std::collections::{HashMap, HashSet};

#[derive(Clone)]
struct Dato { fijo: bool, valor: Option<Ex> }

pub struct Rev<'a> {
    pub c: &'a mut Ctx,
    /// nombre → (cuántos datos recibe, de dónde sale)
    pub f: HashMap<String, (usize, &'static str)>,
    ids: HashSet<String>,
    globales: HashSet<String>,
    amb: Vec<HashMap<String, Dato>>,
    pila: Vec<&'static str>,
    /// desde qué nivel es un hilo, y qué funciones tocan cosas de la página: (función, por qué)
    hilo: Option<usize>,
    ajenas: HashMap<String, String>,
    nuevos: Vec<Nodo>,
    lin: usize,
}

const EVENTOS: [&str; 5] = ["tocar", "escribir", "cambio", "pasar", "enviar"];
const APARTE: [&str; 14] = ["cuadro", "tocar", "escribir", "cambio", "pasar", "enviar", "compartir", "funcion", "ruta", "hilo", "segundos", "minutos", "horas", "probar"];

fn junta(v: &[Nodo], f: &mut dyn FnMut(&Nodo)) { for n in v { f(n); junta(&n.hijos, f); } }

pub fn revisa(c: &mut Ctx, f: HashMap<String, (usize, &'static str)>, v: &mut Vec<Nodo>) {
    let mut ids: HashMap<String, usize> = HashMap::new();
    let mut dobles = vec![];
    junta(v, &mut |n| if ELEMENTOS.contains(&n.id) { if let Some(i) = n.nom('i') { if let Some(a) = ids.insert(i.into(), n.lin) { dobles.push((n.lin, a, i.to_string())); } } });
    let globales = v.iter().filter(|n| ["variable", "fijo", "suma", "lista", "leer", "viva", "todos", "hilo", "espera"].contains(&n.id)).chain(v.iter().filter(|n| n.id == "juntos").flat_map(|n| &n.hijos)).filter_map(|n| n.nom('v')).map(String::from).collect::<std::collections::HashSet<String>>();
    let ajenas = ajenas(v, &|g| globales.contains(g));
    for (lin, antes, i) in dobles { c.en(lin, &format!("${i}"), Msg::new(format!("Ya hay un elemento ${i} en la línea {antes}. Cada nombre va una sola vez."), format!("There is already an element ${i} on line {antes}. Names must be unique.")), None); }
    let mut r = Rev { c, f, ids: ids.into_keys().collect(), globales, amb: vec![HashMap::new()], pila: vec![], hilo: None, ajenas, nuevos: vec![], lin: 0 };
    for k in r.c.vivas.keys().cloned().collect::<Vec<_>>() { r.define(&k, true, None); }
    let usa = |p: &str| v.iter().any(|n| n.id == "usar" && n.nom('f') == Some(p));
    let (ai, sube) = (usa("ai2train"), usa("upload2notlost"));
    for n in v.iter().filter(|n| n.id == "entrenar") {
        if !ai { r.c.error(n.lin, 0, 0, Msg::new("Para entrenar hace falta ai2train.", "Training needs ai2train."), Some(if r.c.idioma() == 0 { "usar ai2train" } else { "use ai2train" }.into())); }
        for h in &n.hijos {
            if h.id == "respaldar" {
                if !sube { r.c.error(h.lin, 0, 0, Msg::new("Para respaldar hace falta upload2notlost.", "Backing up needs upload2notlost."), Some(if r.c.idioma() == 0 { "usar upload2notlost" } else { "use upload2notlost" }.into())); }
                if !["huggingface", "github", "carpeta", "folder"].contains(&h.nom('w').unwrap_or("")) { r.c.error(h.lin, 0, 0, Msg::new("Se puede respaldar en huggingface, github o carpeta.", "Backups can go to huggingface, github or folder."), None); }
                if !matches!(h.exp(), Some(Ex::Txt(_))) { r.c.error(h.lin, 0, 0, Msg::new("El lugar va entre comillas.", "The place goes in quotes."), None); }
            } else if RECETA.contains(&h.id) {
                let ok = h.exp().and_then(enteros).is_some_and(|v| if h.id == "neuronas" { v.len() < 5 && v.iter().all(|k| (1..=2048).contains(k)) } else { v.len() == 1 && (1..=100_000).contains(&v[0]) });
                if !ok { r.c.error(h.lin, 0, 0, Msg::new("Aquí va un número entero escrito, mayor que cero.", "This needs a written whole number, above zero."), None); }
            } else if !["", "#", "fin"].contains(&h.id) { r.c.error(h.lin, 0, 0, Msg::new("Dentro de entrenar solo van vueltas, neuronas, paciencia y respaldar.", "Inside train only rounds, neurons, patience and back up go."), None); }
        }
        if !matches!((n.get('e'), n.get('p')), (Some(V::Exp(Ex::Txt(_))), Some(V::Exp(Ex::Txt(_))))) { r.c.error(n.lin, 0, 0, Msg::new("El archivo y lo que se adivina van entre comillas.", "The file and what to guess go in quotes."), None); }
    }
    r.cuerpo(v);
    let nuevos = std::mem::take(&mut r.nuevos);
    v.splice(0..0, nuevos);
}

/// Funciones que un hilo no puede usar, porque tocan la página o sus variables.
fn ajenas(v: &[Nodo], global: &dyn Fn(&str) -> bool) -> HashMap<String, String> {
    let mut r = HashMap::new(); let mut llama = vec![];
    hilos::recorre(v, &mut |n| if ["funcion", "compartir"].contains(&n.id) {
        let f = n.nom('f').unwrap().to_string();
        let (u, mut d, l) = hilos::nombres(&n.hijos); if let Some(V::Noms(p)) = n.get('n') { d.extend(p.iter().cloned()); }
        if let Some(x) = u.iter().find(|x| global(x) && !d.contains(*x)) { r.insert(f.clone(), x.clone()); }
        else { let mut malo = hilos::usa_ids(&n.hijos); hilos::recorre(&n.hijos, &mut |h| malo |= !EN_HILO.contains(&h.id)); if malo { r.insert(f.clone(), String::new()); } }
        llama.push((f, l));
    });
    loop { let antes = r.len(); for (f, l) in &llama { if !r.contains_key(f) { if let Some(x) = l.iter().find_map(|g| r.get(g).cloned()) { r.insert(f.clone(), x); } } } if r.len() == antes { return r; } }
}
const EN_HILO: [&str; 26] = ["", "#", "fin", "?", "fijo", "variable", "suma", "lista", "nuevo", "agregar", "quitar", "incrementar", "decrementar", "nuevocampo", "si", "sino", "sinosi", "repetir", "mientras", "paracada", "romper", "continuar", "responder", "llamar", "error", "intentar"];

impl Rev<'_> {
    fn en_hilo(&mut self, n: &Nodo) {
        if !EN_HILO.contains(&n.id) && !["capturar", "finalmente"].contains(&n.id) { self.mal("Un hilo solo hace cuentas y responde: no puede tocar la página. Usa responder, y muestra el resultado después de esperar.", "A thread only computes and responds: it cannot touch the page. Use respond, and show the result after waiting."); return; }
        let mut uno = n.clone(); uno.hijos.clear();
        if hilos::usa_ids(std::slice::from_ref(&uno)) { self.mal("Un hilo no puede leer la página. Guarda ese valor en una variable antes del hilo.", "A thread cannot read the page. Store that value in a variable before the thread."); }
        for f in hilos::nombres(std::slice::from_ref(&uno)).2 { if let Some(x) = self.ajenas.get(&f).cloned() {
            let m = if x.is_empty() { Msg::new(format!("Un hilo no puede usar {f}, porque toca la página."), format!("A thread cannot use {f}, because it touches the page.")) } else { Msg::new(format!("Un hilo no puede usar {f}, porque esa función usa {x}, que es de afuera. Pásasela como dato."), format!("A thread cannot use {f}, because that function uses {x} from outside. Pass it as data.")) };
            self.c.en(self.lin, &f, m, None);
        } }
    }
    /// ¿Se puede esperar aquí?
    fn lugar(&mut self) {
        let p: Vec<&str> = self.pila.iter().copied().filter(|p| !p.is_empty()).collect();
        let k = p.iter().rposition(|x| !["si", "sino", "sinosi"].contains(x));
        let s = self.c.servidor;
        let ok = match k { None => !s && p.is_empty(), Some(k) => if s { p[k] == "compartir" } else { p[k] == "boton" || EVENTOS.contains(&p[k]) || ["segundos", "minutos", "horas"].contains(&p[k]) } };
        if ok { return; }
        if s { self.mal("En el servidor se espera dentro de una función compartida, fuera de repeticiones.", "On the server, waiting goes inside a shared function, outside loops."); }
        else { self.mal("Aquí no se puede esperar. Se puede en un botón, en un al tocar, en un cada, o suelto en la página; todavía no dentro de una repetición o una función.", "Waiting is not possible here. It works in a button, an on tap, an every, or directly on the page; not yet inside a loop or a function."); }
    }
    fn cuerpo(&mut self, v: &mut [Nodo]) { for n in v { self.lin = n.lin; self.nodo(n); } }

    fn busca(&self, n: &str) -> Option<Dato> {
        self.amb.iter().rev().find_map(|a| a.get(n).cloned()).or_else(|| {
            (self.pila.iter().any(|p| APARTE.contains(p)) && self.globales.contains(n)).then(|| Dato { fijo: false, valor: None })
        })
    }
    fn define(&mut self, n: &str, fijo: bool, valor: Option<Ex>) { self.amb.last_mut().unwrap().insert(n.into(), Dato { fijo, valor }); }

    /// Un nombre que no existe: lo corrige, lo inventa o da error, según la temperatura.
    fn variable(&mut self, n: &mut String) {
        if self.busca(n).is_some() { return; }
        let todos: Vec<String> = self.amb.iter().flat_map(|a| a.keys()).cloned().collect();
        let otro = mas_parecido(n, todos.iter());
        let sug = otro.as_ref().map(|o| self.c.cambia_palabra(self.lin, n, o));
        if self.c.temp >= 0.3 { if let Some(o) = otro { let (a, b) = (n.clone(), o.clone()); self.c.nota(self.lin, &a, &b); *n = o; return; } }
        if self.c.temp >= 0.6 {
            let nuevo = Nodo::nuevo("variable", 0, vec![('v', V::Nom(n.clone())), ('e', V::Exp(Ex::Num("0".into())))], self.lin);
            let l = self.c.idioma();
            self.c.nota(self.lin, "", &salida::linea(&nuevo, l));
            self.nuevos.push(nuevo);
            self.amb[0].insert(n.clone(), Dato { fijo: false, valor: None });
            return;
        }
        self.c.en(self.lin, n, Msg::new(format!("{n} no existe todavía."), format!("{n} does not exist yet.")), sug);
    }
    fn id(&mut self, n: &mut String) {
        if self.ids.contains(n) { return; }
        let otro = mas_parecido(n, self.ids.iter());
        let sug = otro.as_ref().map(|o| self.c.cambia_palabra(self.lin, &format!("${n}"), &format!("${o}")));
        if self.c.temp >= 0.3 { if let Some(o) = otro { let a = format!("${n}"); self.c.nota(self.lin, &a, &format!("${o}")); *n = o; return; } }
        if self.c.temp >= 0.6 {
            let nuevo = Nodo::nuevo("texto", 0, vec![('i', V::Id(n.clone())), ('e', V::Exp(Ex::Txt(String::new())))], self.lin);
            let l = self.c.idioma();
            self.c.nota(self.lin, "", &salida::linea(&nuevo, l));
            self.nuevos.push(nuevo);
            self.ids.insert(n.clone());
            return;
        }
        self.c.en(self.lin, &format!("${n}"), Msg::new(format!("No hay ningún elemento llamado ${n}."), format!("There is no element named ${n}.")), sug);
    }
    fn exp(&mut self, e: &mut Ex) {
        match e {
            Ex::Txt(s) => for h in huecos(s) { let mut n = h.clone(); self.variable(&mut n); if n != h { *s = s.replace(&format!("{{{h}}}"), &format!("{{{n}}}")); } },
            Ex::Id(n, _) => self.id(n),
            Ex::Var(n, p) => if self.busca(n).is_none() && self.f.contains_key(n) { *e = Ex::Llama(n.clone(), *p, vec![]); self.exp(e) } else { self.variable(n) },
            Ex::Lista(v) => v.iter_mut().for_each(|x| self.exp(x)),
            Ex::Bin(_, a, b) => { self.exp(a); self.exp(b) }
            Ex::No(a) | Ex::Neg(a) | Ex::Campo(_, a) => self.exp(a),
            Ex::Llama(n, _, a) => {
                a.iter_mut().for_each(|x| self.exp(x));
                let hay = self.f.get(n).copied();
                match hay {
                    None | Some((_, "privada")) => {
                        let nombres: Vec<String> = self.f.iter().filter(|x| x.1 .1 != "privada").map(|x| x.0.clone()).collect();
                        let otro = mas_parecido(n, nombres.iter());
                        let sug = otro.as_ref().map(|o| self.c.cambia_palabra(self.lin, n, o));
                        if let (true, Some(o)) = (self.c.temp >= 0.3 && hay.is_none(), otro) { let q = n.clone(); self.c.nota(self.lin, &q, &o); *n = o; return; }
                        let m = if ["pedir", "request"].contains(&n.as_str()) { Msg::new("Pedir solo funciona en un servidor, .lxp: así tus claves nunca llegan a la página.", "Request only works on a server, .lxp: that way your keys never reach the page.") } else if hay.is_some() { Msg::new(format!("{n} existe en el otro archivo, pero no está compartida. Usa compartir en vez de funcion."), format!("{n} exists in the other file, but it is not shared. Use share instead of function.")) }
                            else { Msg::new(format!("No existe la función {n}."), format!("There is no function {n}.")) };
                        self.c.en(self.lin, n, m, sug);
                    }
                    Some((_, "pedir")) => {}
                    Some((q, _)) if q != a.len() => {
                        let d = |n: usize, es: &str, en: &str| format!("{n} {}{}", if self.c.idioma() == 0 { es } else { en }, if n == 1 { "" } else { "s" });
                        let (q, t) = (d(q, "dato", "value"), a.len());
                        self.c.en(self.lin, n, Msg::new(format!("{n} recibe {q} y aquí le llegan {t}."), format!("{n} takes {q}, but gets {t} here.")), None);
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
    /// La GPU solo lee lo que está suelto en la página. Si el nombre no existe, ese error ya se dijo.
    fn gpu_ve(&self, v: &str) -> bool { self.amb[0].contains_key(v) || self.busca(v).is_none() }
    fn mal(&mut self, es: &str, en: &str) { self.c.error(self.lin, 0, 0, Msg::new(es, en), None); }

    fn nodo(&mut self, n: &mut Nodo) {
        let padre = self.pila.iter().rev().find(|p| **p != "").copied().unwrap_or("");
        // dentro de una caja, un estilo puede depender de un si
        let dueno = self.pila.iter().rev().find(|p| !["", "si", "sino", "sinosi"].contains(*p)).copied().unwrap_or("");
        let en_elemento = ELEMENTOS.contains(&padre) || (GRUPOS.contains(&dueno) && ESTILOS.contains(&n.id));
        let roto = padre == "?";
        let l = self.c.idioma();
        // lugar equivocado
        if n.id == "tema" { if let Some(w) = n.nom('w').map(String::from) { if tema(&crate::lexico::plano(&w)).is_none() {
            let ts: Vec<String> = TEMAS.iter().map(|t| if l == 0 { t.0 } else { t.1 }.to_string()).collect();
            let sug = mas_parecido(&w, ts.iter()).map(|o| self.c.cambia_palabra(self.lin, &w, &o));
            self.c.en(self.lin, &w, Msg::new(format!("No conozco el tema {w}. Hay: {}.", ts.join(", ")), format!("Unknown theme {w}. There are: {}.", ts.join(", "))), sug);
        } } }
        if ELEMENTOS.contains(&n.id) && self.c.servidor { self.mal("Los elementos de la página van en un archivo .lux, no en el servidor.", "Page elements go in a .lux file, not on the server."); }
        if n.id == "ruta" && !self.c.servidor { self.mal("Esto va en un archivo de servidor, .lxp.", "This goes in a server file, .lxp."); }
        if ESTILOS.contains(&n.id) && n.get('i').is_none() && !en_elemento && !roto { self.mal("El estilo va dentro de un elemento.", "Styles go inside an element."); }
        if EVENTOS.contains(&n.id) && n.get('i').is_none() && !en_elemento && !roto { self.mal("Falta decir qué elemento: agrega su $nombre.", "Say which element: add its $name."); }
        if ["romper", "continuar"].contains(&n.id) && !self.pila.iter().any(|p| ["mientras", "repetir", "paracada"].contains(p)) { self.mal("Esto solo sirve dentro de una repetición.", "This only works inside a loop."); }
        if ["responder", "error"].contains(&n.id) && !self.pila.iter().any(|p| ["compartir", "funcion", "ruta", "hilo"].contains(p)) { self.mal("Aquí no hay a quién responderle. Va dentro de una función o una ruta.", "There is nobody to respond to here. It goes inside a function or a route."); }
        if n.id == "recordar" && !self.pila.is_empty() { self.mal("Recordar va suelto, fuera de cualquier bloque.", "Remember goes on its own, outside any block."); }
        if self.c.servidor && (EVENTOS.contains(&n.id) || MUEVE.contains(&n.id) || DIBUJOS.contains(&n.id) || ["cuadro", "engpu", "todos", "mandar", "tema", "sonar", "poner", "mostrar", "ocultar", "vaciar", "leer", "alerta", "ir"].contains(&n.id)) { self.mal("Esto solo existe en una página, .lux.", "This only exists in a page, .lux."); return; }
        // expresiones y elementos
        if n.id == "todos" { let f = n.nom('f').unwrap().to_string(); self.amb.push(HashMap::new()); self.define(&f, true, None); if let Some(V::Exp(p)) = n.s.iter_mut().find(|x| x.0 == 'p').map(|x| &mut x.1) { self.exp(p); if let Err(m) = crate::gpu::cuenta(&f, p, &|v| self.gpu_ve(v)) { self.c.error(self.lin, 0, 0, m, None); } } self.amb.pop(); }
        if n.id == "engpu" && padre != "lienzo" { self.mal("Esto va dentro de un lienzo.", "This goes inside a canvas."); }
        if n.id == "mandar" { if let Some(V::Exp(Ex::Llama(f, ..))) = n.get('x') { if !self.c.remotas.contains_key(f) { self.mal("Mandar es para funciones del servidor.", "Send is for server functions."); return; } } }
        if RECETA.contains(&n.id) && padre != "entrenar" { self.mal("Esto va dentro de un bloque entrenar.", "This goes inside a train block."); }
        if n.id == "entrenar" { if !self.pila.is_empty() { self.mal("Entrenar va suelto, fuera de cualquier bloque.", "Train goes on its own, outside any block."); } return; }
        if self.hilo.is_some() { self.en_hilo(n); }
        if hilos::ESPERAN.contains(&n.id) { self.lugar(); }
        if n.id == "espera" { if let Some(mut f) = n.nom('f').map(String::from) { self.variable(&mut f); for x in n.s.iter_mut() { if x.0 == 'f' { x.1 = V::Nom(f.clone()); } } } }
        if padre == "juntos" && !["", "#", "fijo", "variable", "nuevo"].contains(&n.id) { self.mal("Al mismo tiempo solo lleva líneas como: clima = pedir \"…\"", "At the same time only takes lines like: weather = request \"…\""); return; }
        if padre == "juntos" && n.exp().is_some() { let n2 = Nodo::nuevo("responder", 0, vec![('e', V::Exp(n.exp().unwrap().clone()))], n.lin); self.en_hilo(&n2); }
        let gpu = n.id == "todos";
        for (c, v) in n.s.iter_mut() { if gpu && *c == 'p' { continue; } match v { V::Exp(e) => self.exp(e), V::Id(i) => self.id(i), _ => {} } }
        // nombres
        if let Some(v) = n.nom('v').map(String::from) {
            if self.c.vivas.contains_key(&v) && ["nuevo", "agregar", "quitar", "incrementar", "decrementar", "recordar", "nuevocampo"].contains(&n.id) && self.amb[1..].iter().all(|a| !a.contains_key(&v)) {
                self.c.en(self.lin, &v, Msg::new(format!("{v} vive en el servidor: aquí solo se puede leer. Para cambiarla, llama a una función del servidor."), format!("{v} lives on the server: it is read-only here. To change it, call a server function.")), None);
                return;
            }
        }
        if n.id == "viva" && !self.c.servidor { self.mal("Compartir en vivo solo se puede en un servidor, .lxp.", "Sharing live only works on a server, .lxp."); }
        if n.id == "viva" && !self.pila.is_empty() { self.mal("Esto va suelto, fuera de cualquier bloque.", "This goes on its own, outside any block."); }
        if let Some(mut v) = n.nom('v').map(String::from) {
            match n.id {
                "fijo" | "suma" | "variable" | "lista" | "leer" | "viva" | "todos" | "hilo" | "espera" => {
                    let ya = self.busca(&v).filter(|_| self.amb.iter().any(|a| a.contains_key(&v)));
                    if let Some(d) = ya {
                        let val = n.exp().cloned().unwrap_or(match n.nom('i') { Some(i) => Ex::Id(i.into(), 0), None => Ex::Txt(String::new()) });
                        let mut m = Nodo::nuevo("nuevo", 0, vec![('v', V::Nom(v.clone())), ('e', V::Exp(val))], n.lin);
                        let s = salida::linea(&m, l);
                        if self.c.temp >= 0.3 { let a = salida::linea(n, l); self.c.nota(self.lin, &a, &s); m.lin = n.lin; *n = m; }
                        else {
                            let vale = d.valor.as_ref().filter(|_| d.fijo).map(|e| escribe(e, l));
                            let msg = match (d.fijo, vale) {
                                (true, Some(x)) => Msg::new(format!("{v} ya vale {x} y es para siempre."), format!("{v} is already {x}, forever.")),
                                (true, None) => Msg::new(format!("{v} ya existe y es para siempre."), format!("{v} already exists and stays forever.")),
                                _ => Msg::new(format!("{v} ya existe. Para cambiarla hay que decirlo."), format!("{v} already exists. Changing it must be explicit.")),
                            };
                            self.c.en(self.lin, &v, msg, Some(s));
                        }
                    } else { let e = n.exp().cloned(); self.define(&v, !["variable", "lista", "viva"].contains(&n.id), e); }
                }
                "nuevo" | "agregar" | "incrementar" | "decrementar" | "recordar" | "quitar" | "nuevocampo" if self.hilo.is_some_and(|h| self.busca(&v).is_some() && !self.amb[h..].iter().any(|a| a.contains_key(&v))) => {
                    self.c.en(self.lin, &v, Msg::new(format!("Un hilo trabaja con copias, así que no puede cambiar {v}. Responde el valor nuevo y guárdalo al esperar."), format!("A thread works on copies, so it cannot change {v}. Respond the new value and store it when waiting.")), None);
                }
                "nuevo" | "agregar" | "incrementar" | "decrementar" | "recordar" | "quitar" | "nuevocampo" => {
                    if self.busca(&v).is_none() && n.id == "nuevo" && self.c.temp < 0.3 && mas_parecido(&v, self.amb.iter().flat_map(|a| a.keys())).is_none() {
                        let s = format!("{v} = {}", escribe(n.exp().unwrap(), l));
                        self.c.en(self.lin, &v, Msg::new(format!("{v} no existe todavía, así que no se puede cambiar."), format!("{v} does not exist yet, so it cannot be changed.")), Some(s));
                    } else {
                        self.variable(&mut v);
                        for x in n.s.iter_mut() { if x.0 == 'v' { x.1 = V::Nom(v.clone()); } }
                        if n.id == "agregar" {
                            if let (Some(Dato { valor: Some(Ex::Num(a)), .. }), Some(Ex::Txt(t))) = (self.busca(&v), n.exp()) {
                                if t.trim().parse::<f64>().is_err() && huecos(t).is_empty() {
                                    if self.c.temp >= 0.6 {
                                        let m = Nodo { lin: n.lin, ..Nodo::nuevo("nuevo", 0, vec![('v', V::Nom(v.clone())), ('e', V::Exp(Ex::Txt(format!("{a}{t}"))))], n.lin) };
                                        let (x, y) = (salida::linea(n, l), salida::linea(&m, l));
                                        self.c.nota(self.lin, &x, &y);
                                        *n = m;
                                        return;
                                    }
                                    let m = Msg::new(format!("{v} es un número ({a}) y \"{t}\" es un texto: no se pueden sumar."), format!("{v} is a number ({a}) and \"{t}\" is text: they cannot be added."));
                                    self.c.en(self.lin, &format!("\"{t}\""), m, None);
                                }
                            }
                        }
                        if n.id == "nuevo" { for a in self.amb.iter_mut().rev() { if let Some(d) = a.get_mut(&v) { d.valor = n.exp().cloned(); break; } } }
                    }
                }
                _ => {}
            }
        }
        // cuerpo
        self.pila.push(n.id);
        let antes = self.hilo;
        if n.id == "hilo" { self.hilo = Some(self.amb.len()); }
        // lo que se define al mismo tiempo queda disponible después
        if n.id != "juntos" { self.amb.push(HashMap::new()); } else { self.cuerpo(&mut n.hijos); self.pila.pop(); return; }
        if n.id == "engpu" { for x in ["x", "y", "tiempo", "time"] { self.define(x, true, None); } }
        if n.id == "ruta" { self.define("cuerpo", true, None); self.define("body", true, None); if let Some(V::Exp(Ex::Txt(t))) = n.get('t') { for p in t.clone().split('/').filter_map(|p| p.strip_prefix(':')) { self.define(p, true, None); } } }
        if let Some(V::Noms(v)) = n.get('n') { for x in v.clone() { self.define(&x, true, None); } }
        if ["paracada", "capturar"].contains(&n.id) { if let Some(v) = n.nom('v').map(String::from) { self.define(&v, true, None); } }
        if let Some(V::Sen(s)) = n.s.iter_mut().find(|x| x.0 == 's').map(|x| &mut x.1) { self.nodo(s); }
        self.cuerpo(&mut n.hijos);
        self.hilo = antes;
        self.amb.pop();
        if n.id == "engpu" { if let Err((l, m)) = crate::gpu::pinta(&n.hijos, &|v| self.gpu_ve(v)) { self.c.error(l, 0, 0, m, None); } }
        self.pila.pop();
    }
}
