// Ayudas de Luxion: hacen que JavaScript cuente y compare igual que Luxion.
const falla = (m) => { throw new Error(m); };
const esNumero = (v) => typeof v === "number" || (typeof v === "string" && /^ *-?\d+(\.\d+)? *$/.test(v));
const num = (v) => (esNumero(v) ? Number(v) : falla("Aquí se esperaba un número."));
const numATexto = (n) => String(Math.round(n * 1e10) / 1e10);
const aTexto = (v) =>
  v == null ? "" : v === true ? "verdadero" : v === false ? "falso" : typeof v === "number" ? numATexto(v)
  : Array.isArray(v) ? v.map(aTexto).join(", ") : typeof v === "object" ? Object.entries(v).filter(([k]) => k !== "_").map(([, x]) => aTexto(x)).join(", ") : v;
const suma = (a, b) => ((typeof a === "string" && (typeof b === "string" || !esNumero(a))) || (typeof b === "string" && !esNumero(b)) ? aTexto(a) + aTexto(b) : num(a) + num(b));
const junta = (a, b) => aTexto(a) + aTexto(b);
const resta = (a, b) => num(a) - num(b);
const por = (a, b) => num(a) * num(b);
const entre = (a, b) => (num(b) === 0 ? falla("No se puede dividir entre cero.") : num(a) / num(b));
const resto = (a, b) => (num(b) === 0 ? falla("No se puede dividir entre cero.") : num(a) % num(b));
const es = (a, b) =>
  typeof a === "string" && typeof b === "string" ? a === b : esNumero(a) && esNumero(b) ? num(a) === num(b)
  : a && b && typeof a === "object" && typeof b === "object" ? JSON.stringify(a) === JSON.stringify(b) : (a ?? null) === (b ?? null);
const orden = (a, b) => (typeof a === "string" && typeof b === "string" && !(esNumero(a) && esNumero(b)) ? (a < b ? -1 : a > b ? 1 : 0) : Math.sign(num(a) - num(b)));
const cierto = (v) => (Array.isArray(v) ? v.length > 0 : Boolean(v));
const lista = (v) => (Array.isArray(v) ? v : falla("Aquí se esperaba una lista."));
const agregar = (a, v) => (Array.isArray(a) ? [...a, v] : typeof a === "string" ? a + aTexto(v) : esNumero(v) && typeof a === "number" ? a + num(v) : falla("No se le puede añadir eso."));
const quitar = (l, v) => lista(l).filter((x) => !es(x, v));
const letras = (v) => (Array.isArray(v) ? v : [...aTexto(v)]);
const uno = (v, i) => (i >= 0 && i < letras(v).length ? letras(v)[i] : Array.isArray(v) || i >= 0 ? falla("No existe ese dato.") : "");
const DATOS = {
  largo: (v) => letras(v).length,
  primero: (v) => (Array.isArray(v) ? uno(v, 0) : letras(v)[0] ?? ""),
  último: (v) => (Array.isArray(v) ? uno(v, v.length - 1) : letras(v).at(-1) ?? ""),
  revés: (v) => (Array.isArray(v) ? [...v].reverse() : letras(v).reverse().join("")),
  orden: (v) => [...lista(v)].sort(orden),
  suma: (v) => lista(v).reduce((a, x) => a + num(x), 0),
  mayor: (v) => lista(v).reduce((a, x) => (orden(x, a) > 0 ? x : a), uno(v, 0)),
  menor: (v) => lista(v).reduce((a, x) => (orden(x, a) < 0 ? x : a), uno(v, 0)),
  mayúsculas: (v) => aTexto(v).toUpperCase(),
  minúsculas: (v) => aTexto(v).toLowerCase(),
  limpio: (v) => aTexto(v).trim(),
  redondeo: (v) => Math.floor(num(v) + 0.5),
  entero: (v) => Math.floor(num(v)),
  absoluto: (v) => Math.abs(num(v)),
  seno: (v) => Math.sin(num(v)),
  coseno: (v) => Math.cos(num(v)),
  exponencial: (v) => Math.exp(num(v)),
  raíz: (v) => (num(v) < 0 ? falla("Aquí se esperaba un número.") : Math.sqrt(num(v))),
};
const SINONIMOS = { length: "largo", first: "primero", ultimo: "último", last: "último", reves: "revés", reverse: "revés", order: "orden", sum: "suma", max: "mayor", min: "menor", mayusculas: "mayúsculas", uppercase: "mayúsculas", minusculas: "minúsculas", lowercase: "minúsculas", trimmed: "limpio", rounded: "redondeo", floor: "entero", absolute: "absoluto", raiz: "raíz", root: "raíz", sine: "seno", cosine: "coseno", exponential: "exponencial" };
const separar = (t, s) => (aTexto(s) === "" ? letras(aTexto(t)) : aTexto(t).split(aTexto(s)));
const unir = (l, s) => lista(l).map(aTexto).join(aTexto(s));
const reemplazar = (t, a, b) => (aTexto(a) === "" ? aTexto(t) : aTexto(t).split(aTexto(a)).join(aTexto(b)));
const azar = (a, b) => { const x = Math.min(num(a), num(b)), y = Math.max(num(a), num(b)); return x + Math.floor(Math.random() * (y - x + 1)); };
const elegir = (l) => uno(lista(l), Math.floor(Math.random() * l.length));
const redondear = (x, n) => Math.floor(num(x) * 10 ** num(n) + 0.5) / 10 ** num(n);
const posicion = (d, x) => (Array.isArray(d) ? d.findIndex((y) => es(y, x)) : [...aTexto(d).split(aTexto(x))[0]].length === letras(d).length ? -1 : [...aTexto(d).split(aTexto(x))[0]].length) + 1;
const parte = (d, a, b) => { const r = letras(d).slice(Math.max(num(a), 1) - 1, Math.max(num(b), 0)); return Array.isArray(d) ? r : r.join(""); };
const elemento = (n, d) => uno(d, num(n) >= 1 ? Math.floor(num(n)) - 1 : 1 / 0);
const ladoDe = (f, a, b, v) => (a in f ? num(f[a]) : b in f ? num(f[b]) : v);
/** ¿Se tocan dos fichas con x, y, y ancho y alto, o radio? */
const chocan = (a, b) => {
  const [p, q] = [a, b].map((f) => { const r = ladoDe(f, "radio", "radius", 0), x = num(dato(f, "x")), y = num(dato(f, "y")); return r ? { x, y, r } : { x, y, w: ladoDe(f, "ancho", "width", 0), h: ladoDe(f, "alto", "height", 0) }; });
  if (p.r && q.r) return (p.x - q.x) ** 2 + (p.y - q.y) ** 2 < (p.r + q.r) ** 2;
  if (!p.r && !q.r) return p.x < q.x + q.w && q.x < p.x + p.w && p.y < q.y + q.h && q.y < p.y + p.h;
  const [c, k] = p.r ? [p, q] : [q, p], dx = c.x - Math.max(k.x, Math.min(c.x, k.x + k.w)), dy = c.y - Math.max(k.y, Math.min(c.y, k.y + k.h));
  return dx * dx + dy * dy < c.r * c.r;
};
const matriz = (n, m) => (num(n) * num(m) > 1e6 ? falla("Las medidas de estas matrices no cuadran.") : Array.from({ length: Math.max(num(n), 0) }, () => Array(Math.max(Math.floor(num(m)), 0)).fill(0)));
const producto = (a, b) => {
  const plana = !Array.isArray(lista(a)[0]), A = plana ? [a] : a, sola = !Array.isArray(lista(b)[0]), B = sola ? b.map((x) => [x]) : b;
  const r = A.map((f) => (f.length !== B.length ? falla("Las medidas de estas matrices no cuadran.") : B[0].map((_, j) => f.reduce((s, x, i) => s + num(x) * num(B[i][j]), 0))));
  const s = sola ? r.map((f) => f[0]) : r;
  return plana ? s[0] : s;
};
/** Un hilo, exportado: trabaja aparte, pero en el mismo núcleo. El error se guarda hasta que alguien lo espere. */
const copia = (v) => (v && typeof v === "object" ? structuredClone(v) : v);
const lanzar = (f) => ({ p: Promise.resolve().then(f).then((v) => ({ v }), (e) => ({ e })) });
const dormir = (s) => new Promise((r) => setTimeout(r, num(s) * 1000));
const contiene = (d, x) => (Array.isArray(d) ? d.some((y) => es(y, x)) : aTexto(d).includes(aTexto(x)));
const ahora = (es) => {
  const d = new Date(), z = (n) => String(n).padStart(2, "0"), v = [`${d.getDate()}/${d.getMonth() + 1}/${d.getFullYear()}`, `${z(d.getHours())}:${z(d.getMinutes())}`, d.getDate(), d.getMonth() + 1, d.getFullYear(), d.getHours(), d.getMinutes(), d.getSeconds(), d.toLocaleDateString(es ? "es" : "en", { weekday: "long" }), d.getTime()];
  const n = (es ? "fecha reloj dia mes año hora minuto segundo semana momento" : "date clock day month year hour minute second weekday moment").split(" ");
  return { _: es ? "Fecha" : "Date", ...Object.fromEntries(n.map((k, i) => [k, v[i]])) };
};
const dato = (o, n) =>
  o && typeof o === "object" && !Array.isArray(o) && n in o ? o[n]
  : (DATOS[SINONIMOS[n] ?? n] ?? (() => falla("No existe ese dato.")))(o);
const cambiarDato = (o, n, v) => { dato(o, n); o[n] = v; };
