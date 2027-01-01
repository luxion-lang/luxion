"""Hilos y esperas: en la página, en el servidor, entre varios a la vez, y exportado a JavaScript."""
import subprocess, pathlib, tempfile, os, sys, threading, time, json, http.server, functools, urllib.request
from playwright.sync_api import sync_playwright
R = pathlib.Path(__file__).parent.parent; LUX = str(R / 'target/release/luxion'); mal = 0
def ve(n, ok, x=''):
    global mal; mal += not ok; print('ok ' if ok else 'MAL', n, '' if ok else x)
PAG = '''
variable toques = 0
variable tope = 30
lista datos = [1, 2, 3]
funcion fib con n
  si n es menor que 2 => responder n
  responder fib(n - 1) + fib(n - 2)
fin
texto $antes "antes"
texto "Toques {toques}"
boton "Toca" => incrementar toques
boton "Cuenta"
  base = 100
  hilo cuentas
    variable t = 0
    para cada d en datos
      incrementar t en d
    fin
    responder t + base + fib(tope)
  fin
  cambiar datos a [9]
  poner "pensando" en $antes
  total = esperar cuentas
  poner "total {total} {base} " + largo de datos en $antes
fin
boton "Pausa"
  poner "uno" en $antes
  esperar 0.4 segundos
  poner "dos" en $antes
  esperar 0.4 segundos
  poner "tres" en $antes
fin
boton "Juntos"
  variable c = 1
  al mismo tiempo
    a = fib(5)
    b = [fib(6), "x"]
    cambiar c a fib(7)
  fin
  poner "{a} {b} {c}" en $antes
fin
boton "Truena"
  hilo malo
    responder 1 / 0
  fin
  x = esperar malo
  poner "nunca" en $antes
fin
boton "Si"
  si toques es mayor que 0
    esperar 0.2 segundos
    poner "con toques" en $antes
  fin
  texto "después"
fin
hilo primero
  responder "listo " + tope
fin
esperar 0.3 segundos
saludo = esperar primero
texto "Tardío: {saludo}"
variable al_final = 7
boton "Final" => incrementar al_final
texto "final {al_final}"
si al_final es mayor que 7
  texto "zona viva"
fin
'''
SRV = '''
variable vistas = 0
compartir lenta con n
  hilo h
    responder pedir "http://127.0.0.1:%d/" + n
  fin
  incrementar vistas
  r = esperar h
  responder "{r} {vistas}"
fin
compartir dos
  al mismo tiempo
    a = pedir "http://127.0.0.1:%d/a"
    b = pedir "http://127.0.0.1:%d/b"
  fin
  responder a + b
fin
compartir rapida
  responder "ya"
fin
compartir duerme con x
  si x es 1
    esperar 0.5 segundos
    responder "durmió"
  fin
  responder "no durmió"
fin
compartir falla
  hilo h
    error "ups"
  fin
  esperar h
  responder "nunca"
fin
compartir pesada
  hilo h
    variable x = 0
    repetir 3000000 veces
      incrementar x
    fin
    responder x
  fin
  r = esperar h
  responder r
fin
'''
class L(http.server.BaseHTTPRequestHandler):
    def do_GET(s): time.sleep(1); s.send_response(200); s.end_headers(); s.wfile.write(json.dumps(s.path[1:]).encode())
    def log_message(s, *a): pass
class M(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *a): pass
def sirve(h): s = http.server.ThreadingHTTPServer(('127.0.0.1', 0), h); threading.Thread(target=s.serve_forever, daemon=True).start(); return s.server_port
with tempfile.TemporaryDirectory() as d, sync_playwright() as pw:
    d = pathlib.Path(d); env = {**os.environ, 'no_proxy': '127.0.0.1', 'NO_PROXY': '127.0.0.1'}
    def lux(*a): return subprocess.run([LUX, *a], cwd=d, env=env, capture_output=True, text=True)
    (d / 'p.lux').write_text(PAG)
    for c in (['crear', 'web'], ['exportar', 'js']): r = lux(*c, 'p.lux'); ve(' '.join(c), r.returncode == 0, r.stderr)
    U = f'http://127.0.0.1:{sirve(functools.partial(M, directory=str(d)))}/'; b = pw.chromium.launch()
    for forma, u in (('wasm', 'p.html'), ('js', 'p-js/p.html')):
        g = b.new_page(); er = []; g.on('pageerror', lambda e: er.append(str(e))); ob = []; g.on('worker', lambda w: ob.append(1)); g.goto(U + u); T = lambda: g.inner_text('body')
        g.wait_for_timeout(100); ve(forma + ' la página no espera', 'Toques 0' in T() and 'Tardío' not in T(), T()); g.wait_for_timeout(900); ve(forma + ' sigue después', 'Tardío: listo 30' in T() and 'final 7' in T(), T()); g.click('text=Final'); g.wait_for_timeout(60); ve(forma + ' lo de después está vivo', 'final 8' in T() and 'zona viva' in T(), T())
        t = time.time(); g.click('text=Cuenta'); g.click('text=Toca'); g.click('text=Toca')
        if forma == 'wasm': ve('wasm la página responde mientras', 'pensando' in T() and 'Toques 2' in T() and time.time() - t < .6, (time.time() - t, T())); ve('wasm en otro núcleo', len(ob) >= 1)
        g.wait_for_selector('text=total', timeout=20000); ve(forma + ' usa copias', 'total 832146 100 1' in T(), T())
        g.click('text=Pausa'); g.wait_for_timeout(120); a = T(); g.click('text=Toca'); g.wait_for_timeout(300); c = T(); g.wait_for_timeout(600); ve(forma + ' esperar segundos', 'uno' in a and 'dos' in c and 'Toques 3' in c and 'tres' in T(), (a, c, T()))
        g.click('text=Juntos'); g.wait_for_selector('text=5 8, x 13', timeout=5000); ve(forma + ' al mismo tiempo', True)
        g.click('text=Si'); g.wait_for_timeout(50); a = T(); g.wait_for_timeout(500); ve(forma + ' dentro de un si', 'después' not in a and 'con toques' in T() and T().count('después') == 1, (a, T()))
        g.click('text=Truena'); g.wait_for_timeout(700); ve(forma + ' el error sale al esperar', 'cero' in T() and 'nunca' not in T(), T()); g.click('text=Toca'); g.wait_for_timeout(60); ve(forma + ' y sigue viva', 'Toques 4' in T()); ve(forma + ' sin errores', not er, er); g.close()
    # servidor
    P = sirve(L); (d / 's').mkdir(); (d / 's/s.lxp').write_text(SRV % (P, P, P)); (d / 's/p.lux').write_text('usar s\ntexto $a "nada"\nboton "Ir"\n  poner lenta("z") en $a\nfin\nboton "Hilo"\n  hilo h\n    responder rapida() + "!"\n  fin\n  r = esperar h\n  poner r en $a\nfin\n')
    r = subprocess.run([LUX, 'exportar', 'js', 'p.lux'], cwd=d / 's', env=env, capture_output=True, text=True); ve('exportar servidor', r.returncode == 0, r.stderr)
    for forma, cmd in (('rust', [LUX, 'p.lux', '--no-abrir', '--puerto', '5992']), ('node', ['node', 'p-js/' + [x.name for x in (d / 's/p-js').glob('*.js')][0]])):
        q = subprocess.Popen(cmd, cwd=d / 's', env={**env, 'PORT': '5992'}, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True); time.sleep(1.2); op = urllib.request.build_opener(urllib.request.ProxyHandler({}))
        def pide(f, *a):
            t = time.time()
            try: r = op.open(urllib.request.Request(f'http://localhost:5992/_lux/s/{f}', json.dumps(a).encode(), {'Content-Type': 'application/json'})); k, x = r.status, json.loads(r.read())
            except urllib.error.HTTPError as e: k, x = e.code, json.loads(e.read())
            return k, x, time.time() - t
        res = {}; hs = [threading.Thread(target=lambda i=i: res.__setitem__(i, pide('lenta', str(i)))) for i in range(5)]; t0 = time.time(); [h.start() for h in hs]; time.sleep(.3); ra = pide('rapida'); [h.join() for h in hs]; tt = time.time() - t0
        ve(forma + ' los demás pasan', ra[1] == 'ya' and ra[2] < .2, ra); ve(forma + ' cinco a la vez en lo de una', tt < 2 and all(res[i][1].startswith(str(i)) for i in range(5)), (tt, res)); x = pide('dos'); ve(forma + ' dos a la vez', x[1] == 'ab' and x[2] < 1.6, x)
        ve(forma + ' si y esperar', [pide('duerme', 1)[1], pide('duerme', 2)[1]] == ['durmió', 'no durmió']); x = pide('falla'); ve(forma + ' error', x[0] >= 400 and 'ups' in str(x[1]), x)
        if forma == 'rust': h = threading.Thread(target=lambda: res.__setitem__('p', pide('pesada'))); h.start(); time.sleep(.1); x = pide('rapida'); h.join(); ve('rust cuentas pesadas no frenan', x[2] < .15 and res['p'][1] == 3000000, (x, res['p'])); ve('rust los hilos no se llaman de fuera', pide('hilo_1_')[0] == 404)
        g = b.new_page(); g.goto('http://localhost:5992/'); g.click('text=Hilo'); g.wait_for_selector('text=ya!', timeout=5000); g.click('text=Ir'); g.wait_for_selector('text=z ', timeout=5000); ve(forma + ' desde la página', True); g.close(); q.kill(); time.sleep(.3)
    # errores claros
    for src, dice in (('variable x = 1\nhilo h\n  cambiar x a 2\nfin', 'trabaja con copias'), ('texto $a "x"\nhilo h\n  poner "y" en $a\nfin', 'no puede tocar la página'), ('entrada $a\nhilo h\n  responder $a\nfin', 'no puede leer la página'), ('variable x = 1\nfuncion f\n  responder x\nfin\nhilo h\n  responder f()\nfin', 'usa x'), ('repetir 3 veces\n  esperar 1 segundo\nfin', 'Aquí no se puede esperar'), ('funcion f\n  esperar 1 segundo\nfin', 'Aquí no se puede esperar'), ('al mismo tiempo\n  texto "a"\nfin', 'solo lleva líneas'), ('esperar nadie', 'nadie'), ('x = 5\nboton "a"\n  esperar x\nfin', None)):
        (d / 'm.lux').write_text(src + '\n'); r = lux('revisar', 'm.lux'); ve('error: ' + str(dice), (dice in r.stderr and r.returncode) if dice else True, r.stderr + r.stdout)
    (d / 'i.lux').write_text('thread t\n  respond 2 * 3\nend\nx = wait for t\nwait 1 second\ntext x\nat the same time\n  a = 1\n  b = 2\nend\ntext a + b\n'); r = lux('traducir', 'i.lux', '--a', 'es'); ve('en inglés', 'hilo t' in r.stdout and 'x = esperar t' in r.stdout and 'esperar 1 segundo' in r.stdout, r.stdout + r.stderr)
print('todo bien' if not mal else f'{mal} mal'); sys.exit(mal > 0)
