// El compilador de Luxion va adentro, en WebAssembly: los errores salen sin instalar nada más.
const vscode = require("vscode"), fs = require("fs"), path = require("path");

const cargar = () => new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(path.join(__dirname, "luxion.wasm"))), {}).exports;
let motor;
function compila(doc) {
  const nombre = path.basename(doc.fileName), dir = path.dirname(doc.fileName), v = [nombre, "0", "0", nombre, doc.getText()];
  if (doc.uri.scheme === "file") {
    // los archivos vecinos importan: ahí viven los servidores y los puentes. Si están abiertos, vale lo que se está escribiendo
    for (const f of fs.readdirSync(dir)) if (f !== nombre && /\.(lux|lxp|rs)$/.test(f)) {
      const abierto = vscode.workspace.textDocuments.find((d) => d.fileName === path.join(dir, f));
      try { v.push(f, abierto ? abierto.getText() : fs.readFileSync(path.join(dir, f), "utf8")); } catch {}
    }
  }
  if (doc.uri.scheme === "file") try { for (const f of fs.readdirSync(path.join(dir, "paquetes"))) if (f.endsWith(".lpm")) v.push("paquetes/" + f, fs.readFileSync(path.join(dir, "paquetes", f), "utf8")); } catch {}
  const b = Buffer.from(v.map((x) => x.replace(/\0/g, "")).join("\0") + "\0");
  try {
    motor ??= cargar();
    const p = motor.pide(b.length);
    new Uint8Array(motor.memory.buffer).set(b, p);
    const r = motor.corre(p, b.length), n = new DataView(motor.memory.buffer).getUint32(r, true);
    const s = JSON.parse(Buffer.from(motor.memory.buffer, r + 4, n).toString("utf8"));
    // cada tanto se empieza de nuevo, para no acumular memoria
    if (motor.memory.buffer.byteLength > 64 << 20) motor = null;
    return s;
  } catch { motor = null; return null; }
}

exports.activate = (c) => {
  const lista = vscode.languages.createDiagnosticCollection("luxion"), reloj = new Map(), ultimo = new Map();
  const es = (d) => d.languageId === "luxion" && !d.fileName.endsWith(".lxc");
  const revisa = (d) => {
    if (!es(d)) return;
    const r = compila(d);
    if (!r) return;
    ultimo.set(d.uri.toString(), r);
    const hace = (x, col, len, nivel) => {
      const l = Math.min(x.lin, d.lineCount) - 1, t = [...d.lineAt(l).text], a = t.slice(0, col - 1).join("").length, z = t.slice(0, col - 1 + len).join("").length;
      const g = new vscode.Diagnostic(new vscode.Range(l, a, l, Math.max(z, a + 1)), x.msg + (x.sug ? "\n" + (r.idioma ? "Suggestion: " : "Sugerencia: ") + x.sug : ""), nivel);
      g.source = "Luxion";
      g.sug = x.sug;
      return g;
    };
    const v = r.errores.map((x) => hace(x, x.col, x.len, vscode.DiagnosticSeverity.Error));
    if (r.pendiente) v.push(hace(r.pendiente, 1, 999, vscode.DiagnosticSeverity.Warning));
    lista.set(d.uri, v);
  };
  const pronto = (d) => { const k = d.uri.toString(); clearTimeout(reloj.get(k)); reloj.set(k, setTimeout(() => revisa(d), 200)); };
  vscode.workspace.textDocuments.forEach(revisa);

  const terminal = (cmd) => async () => {
    const d = vscode.window.activeTextEditor?.document;
    if (!d || !es(d)) return;
    await d.save();
    const t = vscode.window.terminals.find((t) => t.name === "Luxion") ?? vscode.window.createTerminal({ name: "Luxion", cwd: path.dirname(d.fileName) });
    t.show(true);
    // el nombre del archivo viene de afuera: va entre comillas, y si trae algo raro no se corre
    const f = path.basename(d.fileName);
    if (!/^[\p{L}\p{N}_. -]+$/u.test(f) || f.startsWith("-")) return vscode.window.showErrorMessage("El nombre del archivo tiene caracteres que la terminal no acepta.");
    const ruta = vscode.workspace.getConfiguration("luxion").get("ruta");
    t.sendText(`${/\s/.test(ruta) ? `& "${ruta}"` : ruta} ${cmd} "${f}"`);
  };
  c.subscriptions.push(lista,
    vscode.workspace.onDidOpenTextDocument(revisa),
    vscode.workspace.onDidChangeTextDocument((e) => { pronto(e.document); if (e.document.fileName.endsWith(".lxp")) vscode.workspace.textDocuments.filter((d) => d.fileName.endsWith(".lux")).forEach(pronto); }),
    vscode.workspace.onDidCloseTextDocument((d) => { lista.delete(d.uri); ultimo.delete(d.uri.toString()); }),
    vscode.languages.registerCodeActionsProvider("luxion", {
      provideCodeActions: (d, _, ctx) => ctx.diagnostics.filter((g) => g.source === "Luxion" && g.sug).map((g) => {
        const l = d.lineAt(g.range.start.line), s = l.text.match(/^\s*/)[0];
        const a = new vscode.CodeAction("Cambiar por: " + g.sug.split("\n")[0], vscode.CodeActionKind.QuickFix);
        a.edit = new vscode.WorkspaceEdit();
        a.edit.replace(d.uri, l.range, g.sug.split("\n").map((x) => s + x).join("\n"));
        a.diagnostics = [g];
        a.isPreferred = true;
        return a;
      }),
    }, { providedCodeActionKinds: [vscode.CodeActionKind.QuickFix] }),
    // pasar el cursor por una línea explica qué hace
    vscode.languages.registerHoverProvider("luxion", {
      provideHover: (d, p) => { const v = ultimo.get(d.uri.toString())?.explica.filter((x) => x[0] === p.line + 1).map((x) => x[2]); return v?.length ? new vscode.Hover(v.map((t) => new vscode.MarkdownString().appendMarkdown(t.replace(/[\\*_{}[\]<>#|!]/g, "\\$&")))) : null; },
    }),
    vscode.commands.registerCommand("luxion.vivo", terminal("vivo")),
    vscode.commands.registerCommand("luxion.probar", terminal("probar")));
};
exports.deactivate = () => {};
