"""El examen: la app de tareas con usuarios, en Luxion y exportada a JS. Con reinicio, vivo y ejecutables."""
import subprocess, pathlib, tempfile, shutil, time, os, sys, signal
from playwright.sync_api import sync_playwright
R = pathlib.Path(__file__).parent.parent; LUX = R / 'target/release/luxion'
mal = 0
def ve(n, a, b):
    global mal
    ok = a == b; mal += not ok
    print('ok ' if ok else 'MAL', n, '' if ok else f'\n   quería {b}\n   salió  {a}')
def espera(url):
    import urllib.request
    for _ in range(80):
        try: return urllib.request.build_opener(urllib.request.ProxyHandler({})).open(url).read()
        except Exception as e:
            if hasattr(e, 'code'): return
            time.sleep(.05)
VISTO = "[...document.querySelectorAll('h2,p,button,input')].filter(e=>e.offsetParent).map(e=>e.tagName=='INPUT'?'['+e.value+']':e.textContent)"
def usa(p, u, forma):
    p.goto(u); p.wait_for_selector('text=Crear cuenta')
    p.fill('input >> nth=0', 'Ana'); p.fill('input >> nth=1', '12'); p.click('text=Crear cuenta'); p.wait_for_selector('.lux-mal')
    ve(f'{forma}: clave corta', p.inner_text('.lux-mal'), 'Falta el nombre, o la clave es muy corta')
    p.fill('input >> nth=1', '1234'); p.click('text=Crear cuenta'); p.wait_for_selector('text=Nada pendiente.')
    for t in ('Lavar', 'Comer <b>', 'Dormir'):
        p.fill('input', t); p.click('text=Agregar'); p.wait_for_selector(f'p:text-is("{t}")')
    p.click('text=Cambiar >> nth=0'); p.wait_for_selector('text=Hecha: Lavar'); p.click('text=Borrar >> nth=1'); p.wait_for_selector('text=Comer', state='detached')
    final = ['Mis tareas', '[]', 'Agregar', 'Salir', 'Hecha: Lavar', 'Cambiar', 'Borrar', 'Dormir', 'Cambiar', 'Borrar']
    ve(f'{forma}: agregar, cambiar y borrar', [x for x in p.evaluate(VISTO) if not x.startswith('Falta')], final)
    return final
with sync_playwright() as pw, tempfile.TemporaryDirectory() as d:
    b = pw.chromium.launch(); d = pathlib.Path(d)
    shutil.copytree(R / 'ejemplos/tareas', d / 't', ignore=shutil.ignore_patterns('*.datos', '*.html')); os.chdir(d / 't')
    def corre(*a, **k): q = subprocess.Popen(a, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, **k); return q
    U = 'http://localhost:3222/'
    q = corre(LUX, 'pagina.lux', '--no-abrir', '--puerto', '3222'); espera(U)
    p = b.new_page(); err = []; p.on('pageerror', lambda e: err.append(str(e)))
    final = usa(p, U, 'luxion')
    otra = b.new_context().new_page(); otra.goto(U); otra.wait_for_selector('text=Entrar'); otra.fill('input >> nth=0', 'Ana'); otra.fill('input >> nth=1', 'mala'); otra.click('text=Entrar'); otra.wait_for_selector('.lux-mal')
    ve('luxion: otra persona no entra', otra.inner_text('.lux-mal'), 'El nombre o la clave no coinciden')
    q.kill(); q.wait()
    p.fill('input', 'x'); p.click('text=Agregar'); p.wait_for_selector('.lux-mal'); ve('luxion: servidor apagado', p.inner_text('.lux-mal'), 'No se pudo hablar con el servidor.')
    q = corre(LUX, 'vivo', 'pagina.lux', '--no-abrir', '--puerto', '3222'); espera(U)
    p.goto(U); p.wait_for_selector('text=Dormir'); ve('luxion: recuerda al reiniciar', p.evaluate(VISTO), final)
    s = pathlib.Path('pagina.lux'); t = s.read_text(); time.sleep(1)
    s.write_text(t.replace('"Mis tareas"', '"Pendientes"')); p.wait_for_selector('h2:text("Pendientes")', timeout=8000); p.wait_for_selector('text=Dormir'); ve('vivo: se actualiza solo', p.inner_text('h2'), 'Pendientes')
    s.write_text(t.replace('titulo "Mis', 'titlo "Mis')); p.wait_for_selector('pre', timeout=8000); ve('vivo: muestra el error', 'titlo' in p.inner_text('pre'), True)
    s.write_text(t); p.wait_for_selector('text=Dormir', timeout=8000); q.kill(); q.wait(); ve('luxion: sin errores de página', err, [])
    r = subprocess.run([LUX, 'exportar', 'js', 'pagina.lux'], capture_output=True, text=True); print(r.stdout + r.stderr, end='')
    q = corre('node', 'pagina-js/servidor.js', env={**os.environ, 'PORT': '3222'}); espera(U)
    p = b.new_context().new_page(); usa(p, U, 'js exportado'); q.kill(); q.wait()
    r = subprocess.run([LUX, 'crear', 'servidor', 'pagina.lux'], capture_output=True, text=True); print(r.stdout + r.stderr, end='')
    e = d / 'solo'; e.mkdir(); shutil.move('pagina-servidor', e); q = corre('./pagina-servidor', '--puerto', '3222', cwd=e); espera(U)
    p = b.new_context().new_page(); usa(p, U, 'ejecutable'); q.kill(); q.wait()
print('todo bien' if not mal else f'{mal} mal'); sys.exit(mal > 0)
