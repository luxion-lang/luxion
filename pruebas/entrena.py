"""ai2train y upload2notlost: tablas, dibujos, seguir donde se quedó, copias, y leer un número dibujado con el dedo."""
import subprocess, pathlib, tempfile, os, sys, shutil, random, csv, json, threading, http.server, functools, base64, re, signal, time
from playwright.sync_api import sync_playwright
from PIL import Image, ImageDraw
R = pathlib.Path(__file__).parent.parent; LUX = R / 'target/release/luxion'; mal = 0
def ve(n, ok, x=''):
    global mal; mal += not ok; print('ok ' if ok else 'MAL', n, '' if ok else x)
# trazos de cada número en una hoja de 100 por 100, como los haría una mano
import math
def arco(cx, cy, rx, ry, a, b, n=18): return [(cx + rx * math.cos(math.radians(a + (b - a) * i / n)), cy + ry * math.sin(math.radians(a + (b - a) * i / n))) for i in range(n + 1)]
MANO = {0: [arco(50, 50, 24, 36, -90, 270)], 1: [[(38, 28), (54, 14), (54, 86)]], 2: [arco(50, 34, 22, 20, 190, 385) + [(30, 84), (74, 84)]], 3: [arco(48, 32, 20, 18, 200, 450) + arco(48, 67, 23, 18, -90, 150)],
        4: [[(56, 14), (28, 58), (76, 58)], [(60, 38), (58, 88)]], 5: [[(70, 16), (36, 16), (33, 46)] + arco(48, 62, 22, 22, -110, 140)], 6: [[(62, 12), (42, 34)] + arco(50, 66, 20, 20, 190, 560)], 7: [[(28, 18), (72, 18), (46, 86)]],
        8: [arco(50, 32, 17, 17, 90, 450) + arco(50, 67, 20, 18, -90, 270)], 44: [[(34, 14), (30, 52), (72, 52)], [(66, 18), (64, 88)]], 9: [arco(48, 34, 20, 19, 0, -360) + [(68, 34), (64, 62), (54, 88)]]}
with tempfile.TemporaryDirectory() as d:
    d = pathlib.Path(d); env = {**os.environ, 'HOME': str(d / 'casa'), 'LUXION_CADA': '0', 'GIT_AUTHOR_NAME': 'a', 'GIT_AUTHOR_EMAIL': 'a@a', 'GIT_COMMITTER_NAME': 'a', 'GIT_COMMITTER_EMAIL': 'a@a'}; [env.pop(k, 0) for k in ('HF_TOKEN', 'XDG_CONFIG_HOME', 'APPDATA')]
    def corre(p, *a, **k): e = {**env, **k.pop('env', {})}; r = subprocess.run([str(LUX), *a], cwd=p, env=e, capture_output=True, text=True, **k); r.t = r.stdout + r.stderr; return r
    # ── tabla con textos: adivinar un número ──
    a = random.Random(3); t = d / 'casas'; t.mkdir()
    with open(t / 'casas.csv', 'w', encoding='utf-8-sig') as f:
        w = csv.writer(f, delimiter=';'); w.writerow(['Cuartos', 'Tamaño', 'barrio', 'precio'])
        for i in range(600): c, m, b = a.randint(1, 5), a.randint(40, 200), a.choice(['centro', 'norte', 'sur "viejo"']); w.writerow([c, m, b, round(20 * c + 3 * m + {'c': 200, 'n': 50, 's': 0}[b[0]] + a.gauss(0, 5), 1)])
        w.writerow(['', 90, 'norte', 100])
    (t / 'e.lux').write_text('usar ai2train\nentrenar "casas" con "casas.csv" para adivinar "precio"\n  vueltas 200\n  neuronas 24 y 12\nfin\n')
    r = corre(t, 'e.lux'); e = float(re.search(r'Se equivoca por ([\d.]+)', r.t.split('El modelo es')[0].split('\n\n')[-2])[1]) if r.returncode == 0 else 99; ve('tabla con textos', e < 12 and 'Se saltaron 1' in r.t, r.t)
    (t / 'p.lux').write_text('usar casas\ndecir adivinar_precio con 3, 100 y "centro"\ndecir adivinar_precio con 1, 50 y "sur \\"viejo\\""\n')
    r = corre(t, 'crear', 'web', 'p.lux'); ve('usar el modelo', r.returncode == 0, r.t); ve('exportarlo', corre(t, 'exportar', 'js', 'p.lux').returncode == 0)
    # ── dibujos: PNG de varios tipos ──
    for q in range(10):
        p = d / 'dib/letras' / str(q); p.mkdir(parents=True)
        for i in range(24):
            im = Image.new('RGB', (120 + i, 120), 'white'); g = ImageDraw.Draw(im); s = .7 + a.random() * .4; ox, oy = a.uniform(0, 20), a.uniform(0, 20); inc = a.uniform(-.2, .2)
            for l in MANO[q]: g.line([(ox + s * (x + inc * (50 - y)) + a.uniform(-1.5, 1.5), oy + s * y + a.uniform(-1.5, 1.5)) for x, y in l], fill=(20, 20, 90), width=a.randint(5, 11), joint='curve')
            if i % 4 == 1: im = im.convert('L')
            if i % 4 == 2: im = im.quantize(16)
            if i % 4 == 3: k = im.convert('L'); im = im.convert('RGBA'); im.putalpha(k.point(lambda v: 255 - v))
            im.save(p / f'{i}.png', optimize=i % 2 == 0)
    (d / 'dib/e.lux').write_text('usar ai2train\nentrenar "letras" con "letras" para adivinar "cual"\nfin\n')
    r = corre(d / 'dib', 'e.lux'); ve('dibujos de una carpeta', r.returncode and 'Ya existe' in r.t or int((re.search(r'Acierta (\d+)', r.t) or [0, 0])[1]) >= 90, r.t)
    # ── seguir da lo mismo que no parar ──
    n = d / 'num'; n.mkdir(); shutil.copy(R / 'ejemplos/numeros/numeros.csv', n)
    base = 'usar ai2train\nusar upload2notlost\nentrenar "digitos" con "numeros.csv" para adivinar "numero"\n  vueltas {}\n  neuronas 48\n{}fin\n'
    (n / 'e.lux').write_text(base.format(30, '')); corre(n, 'e.lux'); entero = (n / 'digitos.lux').read_text(); shutil.rmtree(n / 'entrenamientos')
    q = subprocess.Popen([str(LUX), 'e.lux'], cwd=n, env=env, stdout=subprocess.PIPE); u = n / 'entrenamientos/digitos/ultimo.txt'
    for _ in range(4000):
        if u.exists() and int(re.search(r'vuelta (\d+)', u.read_text() or 'vuelta 0')[1]) >= 5: break
        time.sleep(.001)
    q.send_signal(signal.SIGKILL); q.wait(); r = corre(n, 'e.lux'); ve('seguir después de un apagón', 'Sigue desde la vuelta' in r.t, r.t); ve('y da lo mismo que no parar', (n / 'digitos.lux').read_text() == entero)
    ve('ya terminado', 'ya estaba terminado' in corre(n, 'e.lux').t); ve('de cero', 'Vuelta 1 de' in corre(n, 'e.lux', '--de-cero').t)
    # ── copias: carpeta, GitHub (repo local) y Hugging Face (de mentiras) ──
    subprocess.run(['git', 'init', '-q', '--bare', '-b', 'main', d / 'r.git'], check=True)
    H = {}; repos = {}; ped = []
    class HF(http.server.BaseHTTPRequestHandler):
        def log_message(self, *a): pass
        def va(self, k, b=b''): self.send_response(k); self.send_header('Content-Length', str(len(b))); self.end_headers(); self.wfile.write(b)
        def do_GET(self):
            ped.append(self.path); ok = self.headers.get('Authorization') == 'Bearer hf_buena'
            if not ok: return self.va(401)
            if self.path == '/api/whoami-v2': return self.va(200, b'{"type":"user","name":"ana","orgs":[]}')
            if self.path.startswith('/api/models/'): i = self.path[12:]; return self.va(200, json.dumps({'id': i, 'private': repos[i]}).encode()) if i in repos else self.va(401)
            self.va(200, H[self.path]) if self.path in H else self.va(404)
        def do_POST(self):
            c = self.rfile.read(int(self.headers['Content-Length'])).decode()
            if self.headers.get('Authorization') != 'Bearer hf_buena': return self.va(401)
            if self.path == '/api/repos/create': j = json.loads(c); repos[j.get('organization', 'ana') + '/' + j['name']] = j['private']; return self.va(200, b'{}')
            i = self.path[12:].split('/commit/')[0]; l = [json.loads(x) for x in c.strip().split('\n')]; assert l[0]['key'] == 'header' and self.headers['Content-Type'] == 'application/x-ndjson'
            for x in l[1:]: H[f"/{i}/resolve/main/{x['value']['path']}"] = base64.b64decode(x['value']['content'])
            self.va(200, b'{}')
    s = http.server.ThreadingHTTPServer(('127.0.0.1', 0), HF); threading.Thread(target=s.serve_forever, daemon=True).start()
    hf = {'HF_ENDPOINT': f'http://127.0.0.1:{s.server_port}', 'no_proxy': '127.0.0.1', 'GIT_CONFIG_COUNT': '1', 'GIT_CONFIG_KEY_0': f'url.{d}/r.git.insteadOf', 'GIT_CONFIG_VALUE_0': 'https://github.com/ana/modelos.git'}
    (d / 'nube').mkdir(); lug = f'  respaldar en carpeta "{d}/nube"\n  respaldar en github "ana/modelos"\n  respaldar en huggingface "ana/digitos"\n'
    (n / 'c.lux').write_text(base.format(12, lug)); r = corre(n, 'c.lux', '--de-cero', env=hf); ve('sin clave avisa antes de entrenar', r.returncode and 'luxion clave huggingface' in r.t and 'Vuelta' not in r.t, r.t)
    r = corre(n, 'clave', 'huggingface', input='hola\n'); ve('clave rara no se guarda', r.returncode, r.t); r = corre(n, 'clave', 'huggingface', input='hf_buena\n'); k = d / 'casa/.config/luxion/clave-huggingface'; ve('clave guardada solo para ti', k.read_text() == 'hf_buena' and k.stat().st_mode & 0o77 == 0 and 'hf_buena' not in r.t, r.t)
    r = corre(n, 'c.lux', '--de-cero', env=hf); m = (n / 'digitos.lux').read_bytes(); ve('tres copias', r.returncode == 0 and r.t.count('Guardado y comprobado') == 3, r.t)
    ve('hugging face privado e igual', repos == {'ana/digitos': True} and H['/ana/digitos/resolve/main/digitos/modelo.lux'] == m, repos); ve('carpeta igual', (d / 'nube/digitos/modelo.lux').read_bytes() == m)
    g = lambda *a: subprocess.run(['git', '--git-dir', d / 'r.git', *a], capture_output=True).stdout; ve('github igual', g('show', 'main:digitos/modelo.lux') == m); ve('no sube los datos ni la clave', b'numeros.csv' not in g('ls-tree', '-r', '--name-only', 'main') and all(b'hf_buena' not in x for x in H.values()) and not list((n / 'entrenamientos').rglob('*.nuevo')))
    for l in lug.strip().split('\n'):
        shutil.rmtree(n / 'entrenamientos'); (n / 'c2.lux').write_text(base.format(16, l + '\n')); r = corre(n, 'c2.lux', env=hf); ve('recuperar de ' + l.split()[2], r.returncode == 0 and 'Se recuperó' in r.t, r.t)
        # se quedó guardada la vuelta 12, ya terminada
    s.shutdown(); s.server_close(); r = corre(n, 'c.lux', env=hf); ve('sin internet lo dice', r.returncode and 'internet' in r.t, r.t)
    # ── errores ──
    def falla(n_, src, dice, **k): (n / 'm.lux').write_text(src); r = corre(n, 'm.lux', **k); ve('error: ' + n_, r.returncode == 1 and dice in r.t, r.t)
    E = 'usar ai2train\nentrenar "x" con "{}" para adivinar "{}"\n{}fin\n'
    falla('sin usar', E.format('a', 'b', '')[14:], 'usar ai2train'); falla('sin upload', E.format('a', 'b', '  respaldar en github "a/b"\n'), 'usar upload2notlost'); falla('no hay archivo', E.format('nada.csv', 'b', ''), 'No encuentro nada.csv'); falla('no hay columna', E.format('numeros.csv', 'letra', ''), 'no tiene una columna llamada letra')
    falla('otra cosa adentro', E.format('a', 'b', '  decir 1\n'), 'solo van vueltas'); (n / 'x.lux').write_text('titulo "mío"\n'); falla('no pisa lo tuyo', E.format('numeros.csv', 'numero', ''), 'no se va a pisar'); (n / 'x.lux').unlink()
    (n / 'azar.csv').write_text('a,b\n' + '\n'.join(f'{a.random()},{a.choice("xxxy")}' for _ in range(300))); (n / 'm.lux').write_text(E.format('azar.csv', 'b', '')); r = corre(n, 'm.lux'); ve('avisa si no aprendió nada', 'no aprendió nada' in r.t, r.t)
    r = corre(n, 'crear', 'web', 'e.lux'); ve('no es una página', r.returncode and 'corre en tu computadora' in r.t, r.t)
    # ── el examen: dibujar con el dedo ──
    x = d / 'ex'; shutil.copytree(R / 'ejemplos/numeros', x, ignore=shutil.ignore_patterns('entrenamientos', '*.html')); ve('entrenar el ejemplo', corre(x, 'entrena.lux').returncode == 0)
    for c in (['crear', 'web'], ['exportar', 'js']): r = corre(x, *c, 'dibuja.lux'); ve(' '.join(c), r.returncode == 0, r.t)
    class M(http.server.SimpleHTTPRequestHandler):
        def log_message(self, *a): pass
    s = http.server.ThreadingHTTPServer(('127.0.0.1', 0), functools.partial(M, directory=str(d))); threading.Thread(target=s.serve_forever, daemon=True).start(); U = f'http://127.0.0.1:{s.server_port}/'
    with sync_playwright() as pw:
        b = pw.chromium.launch(); g = b.new_page(viewport={'width': 390, 'height': 800}); er = []; g.on('pageerror', lambda e: er.append(str(e)))
        for forma, u in (('wasm', 'casas/p.html'), ('js', 'casas/p-js/p.html')): g.goto(U + u); g.wait_for_timeout(300); v = [float(z) for z in re.findall(r'\d+\.\d+|\d{3}', g.inner_text('body'))]; ve(f'{forma} precios', len(v) == 2 and abs(v[0] - 560) < 15 and abs(v[1] - 170) < 15, v)
        for forma, u in (('wasm', 'ex/dibuja.html'), ('js', 'ex/dibuja-js/dibuja.html')):
            g.goto(U + u); g.wait_for_selector('canvas'); q = g.locator('canvas').bounding_box(); z = q['width'] / 100; dijo = []
            for k in [*range(10), 44]:
                g.click('text=Borrar'); g.wait_for_timeout(350)
                for l in MANO[k]:
                    P = [(q['x'] + z * x_, q['y'] + z * y_) for x_, y_ in l]; g.mouse.move(*P[0]); g.mouse.down(); g.wait_for_timeout(40)
                    for p in P[1:]: g.mouse.move(*p, steps=2); g.wait_for_timeout(20)
                    g.wait_for_timeout(40); g.mouse.up(); g.wait_for_timeout(40)
                g.wait_for_timeout(450); dijo.append(g.locator('h2').nth(1).inner_text())
                if k == 5 and forma == 'wasm': g.screenshot(path='/tmp/dibuja.png')
            ok = sum(c == str(i) for i, c in enumerate(dijo[:10])); ve(f'{forma} lee mis números ({ok} de 10)', ok >= 9, dijo); ve(f'{forma} cuatro abierto', dijo[10] == '4', dijo); print('   ', dijo)
        ve('sin errores', not er, er)
print('todo bien' if not mal else f'{mal} mal'); sys.exit(mal > 0)
