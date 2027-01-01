
// ── La página ──
const repintar = [];
const decir = (v, clase = "lux-dice") => {
  const p = document.createElement("p");
  p.className = clase;
  p.textContent = aTexto(v);
  document.body.append(p);
};
/** Corre algo, muestra el error si falla y actualiza lo que depende de tus variables. */
const altos = [];
/** Una caja con altura fija se desliza, y se queda abajo si ya estaba abajo. */
const alto = (e, h) => {
  e.style.height = h;
  if (e.tagName !== "DIV") return;
  e.style.overflow = "auto";
  e.onscroll = () => { if (e.scrollHeight === e.alta) e.libre = e.alta - e.scrollTop - e.clientHeight > 40; };
  altos.push(e);
};
const bajar = () => altos.forEach((e) => { if (!e.libre) e.scrollTop = 1e9; e.alta = e.scrollHeight; });
addEventListener("load", bajar, true);
let cola = Promise.resolve();
// de uno en uno: un evento no empieza hasta que termina el anterior
let libre = () => {};
const correr = (f) => (cola = cola.then(() => new Promise((ya) => { libre = ya; uno_(f).then(() => libre()); })));
/** Suelta el turno mientras espera, para que los demás eventos pasen, y luego lo vuelve a pedir. */
const esperar = async (h) => {
  for (const r of repintar) await r();
  libre();
  const r = await h.p;
  await new Promise((vuelve) => { cola = cola.then(() => new Promise((ya) => { libre = ya; vuelve(); })); });
  if (r.e) throw r.e;
  return r.v;
};
const uno_ = async (f) => {
  document.querySelectorAll(".lux-mal").forEach((e) => e.remove());
  try { await f(); } catch (e) { decir(e.message, "lux-mal"); }
  for (const r of repintar) await r();
  bajar();
};
const donde = [];
/** Lo que se cree sin decir dónde cae en esta caja. */
const dentroDe = async (caja, f) => { donde.push(caja); try { await f(); } finally { donde.pop(); } };
const crear = (etiqueta, dentro = donde.at(-1) ?? document.body) => {
  const e = document.createElement(etiqueta);
  e.className = "lux-" + etiqueta;
  dentro.append(e);
  return e;
};
const poner = (e, v) => {
  if (e.tagName === "INPUT") { e.value = aTexto(v); return; }
  const t = [...e.childNodes].find((n) => n.nodeType === 3);
  if (t) t.data = aTexto(v); else e.prepend(aTexto(v));
};
/** Pone el fondo y elige un color de texto que se lea encima. */
const fondo = (e, c) => {
  e.style.backgroundColor = c;
  const [r, g, b] = (getComputedStyle(e).backgroundColor.match(/[\d.]+/g) || [255, 255, 255]).map(Number);
  if (!e.style.color) e.style.color = r * 0.3 + g * 0.59 + b * 0.11 < 140 ? "#fff" : "#16181d";
};
const mover = (e, que, segundos, px = 80) => {
  const lado = { derecha: [1, 0], izquierda: [-1, 0], arriba: [0, -1], abajo: [0, 1] }[que];
  const opciones = { duration: matchMedia("(prefers-reduced-motion: reduce)").matches ? 0 : num(segundos) * 1000, easing: "ease-out" };
  if (lado) {
    const antes = e.lugar || [0, 0], d = (v) => `translate(${v[0]}px, ${v[1]}px)`;
    e.lugar = antes.map((x, i) => x + lado[i] * px);
    e.style.transform = d(e.lugar);
    e.animate([{ transform: d(antes) }, { transform: d(e.lugar) }], opciones);
    return;
  }
  if (que === "aparecer") e.hidden = false;
  const pasos = { aparecer: { opacity: [0, 1] }, desaparecer: { opacity: [1, 0] }, girar: { rotate: ["0deg", "360deg"] }, temblar: { translate: ["0", "-8px", "8px", "-5px", "5px", "0"] }, latir: { scale: ["1", "1.12", "1"] } };
  const a = e.animate(pasos[que], opciones);
  if (que === "desaparecer") a.onfinish = () => { e.hidden = true; };
};
const leer = (e) => (e.foto !== undefined ? e.foto : e.tagName === "INPUT" ? e.value : e.textContent);
const al = (evento, e, f) =>
  evento === "enter"
    ? e.addEventListener("keydown", (t) => { if (t.key === "Enter" && !t.isComposing && t.target.tagName === "INPUT") correr(f); })
    : e.addEventListener(evento, () => correr(f));
/** Un texto que se actualiza solo. */
const vivo = async (f) => { repintar.push(f); await f(); };
/** Un pedazo de página que se vuelve a armar cuando cambian sus datos. */
const zona = async (datos, arma, dentro) => {
  const caja = crear("section", dentro);
  let antes;
  const pinta = async () => {
    const ahora = JSON.stringify(datos());
    if (ahora === antes) return;
    antes = ahora;
    caja.replaceChildren();
    await arma(caja);
  };
  repintar.push(pinta);
  await pinta();
};
const recordado = (n, v) => {
  try { const t = localStorage.getItem("lux:" + n); return t === null ? v : JSON.parse(t); } catch { return v; }
};
const recordar = (n, v) => { try { localStorage.setItem("lux:" + n, JSON.stringify(v())); } catch {} };
/** Recibe lo que el servidor comparte en vivo. */
const escuchar = (cual, f) => { new EventSource("_lux-vivo/" + cual).onmessage = (e) => correr(() => f(JSON.parse(e.data))); };
let audio;
const SONIDOS = { pop: [[500, 900, 0.08]], bien: [[660, 660, 0.1], [880, 880, 0.16]], mal: [[220, 150, 0.28, "sawtooth"]], moneda: [[988, 988, 0.07, "square"], [1319, 1319, 0.25, "square"]], salto: [[260, 720, 0.18, "square"]], golpe: [[160, 40, 0.16, "triangle"]], toque: [[1200, 1200, 0.03]] };
const sonar = (s) => {
  const v = SONIDOS[{ good: "bien", bad: "mal", coin: "moneda", jump: "salto", hit: "golpe", tap: "toque" }[s] ?? s];
  if (!v) { new Audio(s).play().catch(() => {}); return; }
  audio ??= new AudioContext();
  audio.resume();
  let t = audio.currentTime;
  for (const [a, b, d, forma] of v) {
    const o = audio.createOscillator(), g = audio.createGain();
    o.type = forma || "sine";
    o.frequency.setValueAtTime(a, t);
    o.frequency.exponentialRampToValueAtTime(b, t + d);
    g.gain.setValueAtTime(forma ? 0.07 : 0.16, t);
    g.gain.exponentialRampToValueAtTime(0.001, t + d);
    o.connect(g).connect(audio.destination);
    o.start(t);
    o.stop(t + d);
    t += d;
  }
};
/** Convierte un botón en uno para elegir y subir una foto. */
const prepararFoto = (e) => {
  const i = document.createElement("input");
  i.type = "file";
  i.accept = "image/*";
  e.foto = "";
  e.append(i);
  i.onchange = async (v) => {
    v.stopPropagation();
    if (!i.files[0]) return;
    try {
      const b = await createImageBitmap(i.files[0]), k = Math.min(1, 1280 / Math.max(b.width, b.height)), c = document.createElement("canvas");
      c.width = b.width * k;
      c.height = b.height * k;
      c.getContext("2d").drawImage(b, 0, 0, c.width, c.height);
      const r = await fetch("_lux-subir", { method: "POST", headers: { "Content-Type": "image/jpeg" }, body: await new Promise((listo) => c.toBlob(listo, "image/jpeg", 0.82)) }).catch(() => null);
      e.foto = r?.ok ? await r.json() : c.toDataURL("image/jpeg", 0.75);
      e.dispatchEvent(new Event("change"));
    } catch { decir("Esa imagen no se pudo leer.", "lux-mal"); }
    i.value = "";
  };
};
const servidor = async (cual, ...datos) => {
  const r = await fetch("_lux/" + cual, { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(datos) });
  const v = await r.json();
  if (!r.ok) falla(v.error);
  return v;
};
