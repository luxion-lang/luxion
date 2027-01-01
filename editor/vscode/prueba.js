// Prueba la extensión con un VS Code de mentiras: node prueba.js
const Module = require("module"), path = require("path"), assert = require("assert"), fs = require("fs");
const diag = new Map(), prov = {}, sale = [];
class Range { constructor(a, b, c, d) { this.start = { line: a, character: b }; this.end = { line: c, character: d }; } }
const doc = (f, t) => ({ fileName: f, languageId: "luxion", uri: { scheme: "file", toString: () => f }, getText: () => t, get lineCount() { return t.split("\n").length; }, lineAt: (i) => ({ text: t.split("\n")[i], range: new Range(i, 0, i, t.split("\n")[i].length) }) });
const dir = path.join(__dirname, "../../ejemplos/tareas");
const d1 = doc(path.join(dir, "x.lux"), 'usar servidor\ntexto $t "💠"\nsi 1 es 1\n  poner "💠" + entrr("a", "b") en $t\nfin\n'), d2 = doc(path.join(dir, "pagina.lux"), fs.readFileSync(path.join(dir, "pagina.lux"), "utf8"));
const nada = () => ({ dispose() {} });
const vs = { Range, Diagnostic: class { constructor(r, m, s) { Object.assign(this, { range: r, message: m, severity: s }); } }, DiagnosticSeverity: { Error: 0, Warning: 1 }, CodeActionKind: { QuickFix: "q" },
  CodeAction: class { constructor(t) { this.title = t; } }, WorkspaceEdit: class { replace(u, r, t) { this.t = t; } }, Hover: class { constructor(c) { this.c = c; } }, MarkdownString: class { appendMarkdown(t) { this.v = t; return this; } },
  languages: { createDiagnosticCollection: () => ({ set: (u, v) => diag.set(u.toString(), v), delete: nada }), registerCodeActionsProvider: (_, p) => { prov.a = p; }, registerHoverProvider: (_, p) => { prov.h = p; } },
  workspace: { textDocuments: [d1, d2], onDidOpenTextDocument: nada, onDidChangeTextDocument: nada, onDidCloseTextDocument: nada }, commands: { registerCommand: nada }, window: {} };
const antes = Module._load; Module._load = (n, ...a) => (n === "vscode" ? vs : antes(n, ...a));
require("./extension.js").activate({ subscriptions: [] });
const v = diag.get(d1.fileName);
assert.equal(v.length, 1, JSON.stringify(v)); assert.equal(d1.lineAt(3).text.slice(v[0].range.start.character, v[0].range.end.character), "entrr");
assert.equal(prov.a.provideCodeActions(d1, null, { diagnostics: v })[0].edit.t, '  poner "💠" + entrar("a", "b") en $t');
assert.deepEqual(diag.get(d2.fileName), []);
assert.match(prov.h.provideHover(d2, { line: 2 }).c[0].v, /Crea la variable/);
const g = JSON.parse(fs.readFileSync(path.join(__dirname, "syntaxes/luxion.tmLanguage.json"))); assert(g.patterns.length > 8);
console.log("extensión: todo bien");
