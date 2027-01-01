// Crea la gramática y los fragmentos a partir de la tabla del lenguaje: node arma.js
const fs = require("fs"), { execFileSync } = require("child_process"), path = require("path");
const raiz = path.join(__dirname, "../..");
const [control, orden, medio, colores] = JSON.parse(execFileSync(path.join(raiz, "target/release/luxion"), ["palabras"], { encoding: "utf8" }));
const plano = (s) => s.normalize("NFD").replace(/[\u0300-\u036f]/g, "");
// "boton" también se escribe "botón": cada vocal acepta su acento
const re = (v) => v.map((w) => plano(w).replace(/[aeioun]/g, (c) => ({ a: "[aá]", e: "[eé]", i: "[ií]", o: "[oó]", u: "[uúü]", n: "[nñ]" })[c])).sort((a, b) => b.length - a.length).join("|");
const ini = "(?i)(?<![\\p{L}\\p{N}_$])", fin = "(?![\\p{L}\\p{N}_])";
const inicio = "(?i)(?:^\\s*|(?<==>)\\s*|(?<=\\b(?:al|on)\\s\\p{L}{1,12}\\s))";
fs.mkdirSync("syntaxes", { recursive: true });
fs.writeFileSync("syntaxes/luxion.tmLanguage.json", JSON.stringify({
  name: "Luxion", scopeName: "source.luxion", patterns: [
    { name: "comment.line.double-slash.luxion", match: "//.*$|^\\s*#\\s.*$" },
    { name: "string.quoted.double.luxion", begin: "\"", end: "\"|$", patterns: [{ name: "constant.character.escape.luxion", match: "\\\\." }, { name: "variable.other.luxion", match: "\\{[\\p{L}\\p{N}_]+\\}" }] },
    { name: "variable.other.element.luxion", match: "\\$[\\p{L}\\p{N}_]+" },
    { name: "constant.other.color.luxion", match: "#[0-9a-fA-F]{3,8}\\b" },
    { name: "constant.numeric.luxion", match: "(?<![\\p{L}_])\\d+(\\.\\d+)?(px|rem|em|vh|vw|%)?" },
    { match: ini + "(compartir|funci[oó]n|ficha|share|function|record)\\s+([\\p{L}\\p{N}_]+)", captures: { 1: { name: "keyword.control.luxion" }, 2: { name: "entity.name.function.luxion" } } },
    { name: "keyword.control.luxion", match: ini + "(" + re(control) + ")" + fin },
    { name: "support.constant.color.luxion", match: ini + "(" + re(colores) + ")" + fin },
    { name: "support.function.luxion", match: "(?i)(?:^\\s*|=>\\s*)(" + re(orden) + ")" + fin },
    { name: "keyword.operator.word.luxion", match: ini + "(" + re(medio) + ")" + fin },
    { match: "([\\p{L}\\p{N}_]+)(?=\\s+(con|with)\\s|\\()", name: "entity.name.function.luxion" },
  ],
}, null, 1));
fs.copyFileSync(path.join(raiz, "target/wasm32-unknown-unknown/release/luxion.wasm"), "luxion.wasm");
