
// ── El servidor (Node, sin paquetes) ──
const http = require("http"), fs = require("fs"), path = require("path"), cripto = require("crypto");
const funciones = {}, rutas = [], recordados = [];
const error = (mensaje, estado = 400) => { throw Object.assign(new Error(aTexto(mensaje)), { estado }); };
const cifrar = (clave) => { const sal = cripto.randomBytes(16).toString("hex"); return sal + "$" + cripto.pbkdf2Sync(aTexto(clave), sal, 60000, 32, "sha256").toString("hex"); };
const coincide = (clave, cifrada) => { const [sal, h] = String(cifrada).split("$"); return !!h && cripto.timingSafeEqual(cripto.pbkdf2Sync(aTexto(clave), sal, 60000, 32, "sha256"), Buffer.from(h, "hex")); };
const llave = () => cripto.randomBytes(32).toString("hex");
const fallaAfuera = (m) => error(m, 502);
const secreto = (n) => process.env[n] || fallaAfuera(`Falta el secreto ${n}. Ponlo como variable de entorno antes de correr el servidor.`);
const sinNombre = (v) => (Array.isArray(v) ? v.map(sinNombre) : v && typeof v === "object" ? Object.fromEntries(Object.entries(v).filter(([k]) => k !== "_").map(([k, x]) => [k, sinNombre(x)])) : v);
const pedir = async (url, datos = "", clave) => {
  const h = { Accept: "application/json" };
  if (clave) h.Authorization = "Bearer " + clave;
  if (datos !== "") h["Content-Type"] = "application/json";
  const r = await fetch(url, { method: datos !== "" ? "POST" : "GET", headers: h, redirect: clave ? "manual" : "follow", body: datos !== "" ? JSON.stringify(sinNombre(datos)) : undefined, signal: AbortSignal.timeout(60000) }).catch(() => fallaAfuera("No se pudo hablar con el otro servicio."));
  if (!r.ok) fallaAfuera(`El otro servicio respondió con un error ${r.status}.`);
  const t = await r.text();
  try { return JSON.parse(t); } catch { return t; }
};
const archivo = (n) => path.join(__dirname, n + ".json");
const recordado = (n, v) => { try { return JSON.parse(fs.readFileSync(archivo(n), "utf8")); } catch { return v; } };
const recordar = (n, v) => recordados.push([n, v]);
const compartidos = {}, oyentes = new Set();
let ultimo = "";
const emitir = () => { const t = JSON.stringify(Object.fromEntries(Object.entries(compartidos).map(([k, v]) => [k, v()]))); if (t !== ultimo) { ultimo = t; for (const o of oyentes) o.write(`data: ${t}\n\n`); } };
const guardar = () => { emitir(); for (const [n, v] of recordados) fs.writeFileSync(archivo(n), JSON.stringify(v() ?? null)); };
const TIPOS = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css" };
let turno = Promise.resolve();
let libre = () => {};
/** Suelta el turno mientras espera a un hilo, para que pasen los demás, y luego lo vuelve a pedir. */
const esperar = async (h) => {
  libre();
  const r = await h.p;
  await new Promise((vuelve) => { turno = turno.then(() => new Promise((ya) => { libre = ya; vuelve(); })); });
  if (r.e) throw r.e;
  return r.v;
};
const enTurno = (f) => new Promise((fin, mal) => { turno = turno.then(() => new Promise((ya) => { libre = ya; f().then(fin, mal).finally(() => libre()); })); });
const arrancar = (puerto = process.env.PORT || 3000) =>
  http.createServer(async (req, res) => {
    const manda = (k, v) => { res.writeHead(k, { "Content-Type": "application/json; charset=utf-8" }); res.end(JSON.stringify(v ?? null)); };
    const camino = decodeURIComponent(req.url.split("?")[0]);
    if (camino.startsWith("/_lux-vivo/")) {
      res.writeHead(200, { "Content-Type": "text/event-stream", "Cache-Control": "no-store" });
      emitir();
      res.write(`retry: 1000\n\ndata: ${ultimo}\n\n`);
      oyentes.add(res);
      return void req.on("close", () => oyentes.delete(res));
    }
    const subidas = path.join(__dirname, "subidas");
    if (camino === "/_lux-subir" && req.method === "POST") {
      const v = []; let n = 0;
      for await (const x of req) { n += x.length; if (n > 4 << 20) return manda(413, { error: "Es demasiado grande." }); v.push(x); }
      const b = Buffer.concat(v);
      if ((req.headers.origin && req.headers.origin.split("://")[1] !== req.headers.host) || req.headers["content-type"] !== "image/jpeg" || b.readUIntBE(0, 3) !== 0xffd8ff) return manda(403, { error: "Eso no es una foto." });
      const f = cripto.randomBytes(12).toString("hex") + ".jpg";
      fs.mkdirSync(subidas, { recursive: true });
      fs.writeFileSync(path.join(subidas, f), b);
      return manda(200, "subidas/" + f);
    }
    const medio = camino.match(/^\/(subidas|archivos)\/([^/\\]+)$/), medioEn = medio && path.join(medio[1] === "subidas" ? subidas : path.join(__dirname, "publico", "archivos"), medio[2]);
    if (medio && req.method === "GET" && !medio[2].startsWith(".") && fs.existsSync(medioEn)) {
      const tipos = { jpg: "image/jpeg", jpeg: "image/jpeg", png: "image/png", gif: "image/gif", webp: "image/webp", svg: "image/svg+xml", mp3: "audio/mpeg", wav: "audio/wav", ogg: "audio/ogg" };
      res.writeHead(200, { "Content-Type": tipos[medio[2].split(".").pop().toLowerCase()] || "application/octet-stream", "X-Content-Type-Options": "nosniff", "Content-Security-Policy": "sandbox" });
      return res.end(fs.readFileSync(medioEn));
    }
    let cuerpo = "";
    for await (const x of req) { cuerpo += x; if (cuerpo.length > 1 << 20) return manda(413, { error: "Es demasiado grande." }); }
    const propia = !req.headers.origin || req.headers.origin.split("://")[1] === req.headers.host;
    const usa = async (f, datos) => {
      const r = { estado: 200 };
      // de uno en uno, como en Luxion
      await enTurno(async () => {
        try { const v = await f(r, ...datos); guardar(); manda(r.estado, v); }
        catch (e) { if (!e.estado) console.error(e.message); manda(e.estado || 500, { error: e.estado ? e.message : "El servidor falló." }); }
      });
    };
    let datos = null;
    try { datos = JSON.parse(cuerpo || "null"); } catch {}
    const f = camino.startsWith("/_lux/") && camino.split("/").pop();
    if (f) return propia && Object.hasOwn(funciones, f) && /json/.test(req.headers["content-type"]) && Array.isArray(datos) ? usa(funciones[f], datos) : manda(403, { error: "Esta llamada no viene de la página." });
    const nombre = camino === "/" ? "/PRINCIPAL.html" : camino, arch = path.join(__dirname, "publico", path.basename(nombre));
    if (req.method === "GET" && TIPOS[path.extname(arch)] && fs.existsSync(arch)) { res.writeHead(200, { "Content-Type": TIPOS[path.extname(arch)] + "; charset=utf-8" }); return res.end(fs.readFileSync(arch)); }
    for (const [metodo, r, g] of rutas) {
      const a = r.split("/"), b = camino.split("/");
      if (metodo === req.method && a.length === b.length && a.every((x, i) => x[0] === ":" || x === b[i])) return usa(g, [datos, ...b.filter((_, i) => a[i][0] === ":")]);
    }
    manda(404, { error: "No existe." });
  }).listen(puerto, () => console.log("Listo en http://localhost:" + puerto));
