"""probar, arreglar y pedir, contra un servicio local de mentiras."""
import subprocess, pathlib, tempfile, threading, json, http.server, os, time, urllib.request, sys
LUX = pathlib.Path(__file__).parent.parent / 'target/release/luxion'; mal = 0
def ve(n, ok, x=''):
    global mal; mal += not ok; print('ok ' if ok else 'MAL', n, '' if ok else x)
class S(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def r(self, k, b, t='application/json'): self.send_response(k); self.send_header('Content-Type', t); self.end_headers(); self.wfile.write(b.encode())
    def do_GET(self): self.r(*{'/clima': (200, '{"ciudad":"Lima","grados":[20,21.5]}'), '/texto': (200, 'hola "mundo"\nñ', 'text/plain')}.get(self.path, (404, 'no')))
    def do_POST(self): b = self.rfile.read(int(self.headers['Content-Length'])); self.r(200, json.dumps({'vino': json.loads(b), 'pase': self.headers.get('Authorization')}))
s = http.server.ThreadingHTTPServer(('127.0.0.1', 0), S); threading.Thread(target=s.serve_forever, daemon=True).start(); U = f'http://127.0.0.1:{s.server_port}'
with tempfile.TemporaryDirectory() as d:
    d = pathlib.Path(d); env = {**os.environ, 'NO_PROXY': '*', 'no_proxy': '*', 'MI_CLAVE': 'abc"\\ñ'}
    def lux(*a, **k): return subprocess.run([LUX, *a], cwd=d, env=env, capture_output=True, text=True, **k)
    (d / 'a.lxp').write_text(f'''ficha Pregunta con texto y veces
compartir clima
  c = pedir "{U}/clima"
  responder ciudad de c + " " + último de grados de c
fin
compartir texto => responder pedir "{U}/texto"
compartir manda con que
  r = pedir "{U}/x" con Pregunta(que, 2) usando secreto("MI_CLAVE")
  responder r
fin
compartir nada => responder pedir "{U}/nada"
compartir malo => responder pedir "file:///etc/passwd"
compartir sin => responder secreto con "NO_HAY"
compartir hora => responder ahora()
''')
    r = lux('revisar', 'a.lxp')
    if r.returncode: # la forma corta de compartir no existe: se escribe con bloque
        import re; t = (d / 'a.lxp').read_text(); t = re.sub(r'(compartir \w+) => (.*)', r'\1\n  \2\nfin', t); (d / 'a.lxp').write_text(t); r = lux('revisar', 'a.lxp')
    ve('compila', r.returncode == 0, r.stderr)
    def llama(p, f, *x):
        q = urllib.request.Request(f'http://localhost:{p}/_lux/a/{f}', json.dumps(x).encode(), {'Content-Type': 'application/json'})
        try: return json.load(urllib.request.build_opener(urllib.request.ProxyHandler({})).open(q))
        except urllib.error.HTTPError as e: return json.load(e)
    lux('exportar', 'js', 'a.lxp')
    for forma, cmd, p in (('luxion', [LUX, 'a.lxp', '--puerto', '3555'], 3555), ('js', ['node', 'a-js/a.js'], 3556)):
        q = subprocess.Popen(cmd, cwd=d, env={**env, 'PORT': str(p)}, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL); time.sleep(1)
        ve(forma + ' pedir', llama(p, 'clima') == 'Lima 21.5', llama(p, 'clima')); ve(forma + ' texto', llama(p, 'texto') == 'hola "mundo"\nñ', llama(p, 'texto'))
        x = llama(p, 'manda', 'a"\nñ,[{'); v = {k: w for k, w in x.get('vino', {}).items()}
        ve(forma + ' con datos', v == {'texto': 'a"\nñ,[{', 'veces': 2}, x)
        if forma == 'luxion': ve('clave', x['pase'].encode('latin1').decode() == 'Bearer abc"\\ñ', x)
        ve(forma + ' error 404', '404' in str(llama(p, 'nada')), llama(p, 'nada')); ve(forma + ' solo http', 'error' in llama(p, 'malo'), llama(p, 'malo')); ve(forma + ' sin secreto', 'NO_HAY' in str(llama(p, 'sin')), llama(p, 'sin'))
        h = llama(p, 'hora'); ve(forma + ' hora', h['fecha'] == time.strftime('%-d/%-m/%Y') and h['reloj'][:2] == time.strftime('%H'), h); q.kill(); q.wait()
    (d / 'p.lux').write_text('funcion doble con n\n  responder n * 2\nfin\nvariable v = 0\nprobar "doble"\n  comprobar doble con 4 es 8\n  incrementar v\n  comprobar v es 1\nfin\nprobar "nace limpio"\n  comprobar v es 0\nfin\nprobar "falla"\n  comprobar doble con 2 es 5\nfin\nprobar "truena"\n  decir 1 / 0\nfin\n')
    r = lux('probar', 'p.lux'); ve('probar', r.returncode == 1 and 'Bien  doble' in r.stdout and 'Bien  nace limpio' in r.stdout and 'Línea 14: No se cumple: doble con 2 es 5\n      Dio: 4' in r.stdout and 'Línea 17: Falló: no se puede dividir entre cero.' in r.stdout and '2 de 4' in r.stdout, r.stdout + r.stderr)
    m = 'variable cuenta = 0 // la cuenta\ncrer titulo "Hola"\ncaja\n  testo "{cuemta}"\nfin\nx = 6\nx = 7\nflarb 22\n'
    (d / 'm.lux').write_text(m); r = lux('arreglar', 'm.lux', input='n\n'); ve('arreglar pregunta', (d / 'm.lux').read_text() == m and 'No se cambió nada' in r.stdout, r.stdout)
    r = lux('arreglar', 'm.lux', '--si'); ve('arreglar', (d / 'm.lux').read_text() == 'variable cuenta = 0 // la cuenta\ncrear titulo "Hola"\ncaja\n  texto "{cuenta}"\nfin\nx = 6\ncambiar x a 7\nflarb 22\n' and 'Quedan 1' in r.stdout, r.stdout + (d / 'm.lux').read_text())
print('todo bien' if not mal else f'{mal} mal'); sys.exit(mal > 0)
