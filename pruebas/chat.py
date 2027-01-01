"""Datos en vivo, fotos, QR y subir. Dos navegadores separados, como dos teléfonos."""
import subprocess, pathlib, tempfile, os, sys, shutil, time, re, urllib.request
from playwright.sync_api import sync_playwright
R = pathlib.Path(__file__).parent.parent; LUX = R / 'target/release/luxion'; mal = 0
def ve(n, ok, x=''):
    global mal; mal += not ok; print('ok ' if ok else 'MAL', n, '' if ok else x)
def ir(g, u):
    for _ in range(80):
        try: return g.goto(u)
        except Exception: g.wait_for_timeout(100)
MSJ = "[...document.querySelectorAll('.lux-div .lux-div')].map(e=>[...e.querySelectorAll('p')].slice(1).map(p=>p.textContent).join()+(e.querySelector('img')?.naturalWidth||''))"
with tempfile.TemporaryDirectory() as d, sync_playwright() as pw:
    d = pathlib.Path(d); p = d / 'c'; shutil.copytree(R / 'ejemplos/chat', p, ignore=shutil.ignore_patterns('*.datos', 'subidas')); b = pw.chromium.launch(args=['--autoplay-policy=no-user-gesture-required'])
    g = b.new_page(); g.set_content('<canvas width=2000 height=1000></canvas>'); g.evaluate("document.querySelector('canvas').getContext('2d').fillRect(0,0,900,900)"); (d / 'f.png').write_bytes(g.locator('canvas').screenshot()); g.close()
    env = {**os.environ, 'PORT': '3888'}
    def corre(*a): return subprocess.Popen([str(x) for x in a], cwd=p, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    r = subprocess.run([LUX, 'exportar', 'js', 'chat.lux'], cwd=p, capture_output=True, text=True); ve('exportar', r.returncode == 0, r.stderr)
    for forma, cmd in (('luxion', (LUX, 'chat.lux', '--no-abrir', '--puerto', '3888')), ('js', ('node', 'chat-js/servidor.js'))):
        q = corre(*cmd); er = []; t = [b.new_context().new_page() for _ in range(2)]
        for x, n in zip(t, ('Ana', 'Beto')):
            x.on('pageerror', lambda e: er.append(str(e))); ir(x, 'http://localhost:3888/'); x.fill('input[placeholder="Tu nombre"]', n); x.press('input[placeholder="Tu nombre"]', 'Enter'); x.wait_for_selector('text=Entrar', state='detached')
        t[0].fill('input[placeholder^=Escribe]', 'hola 👋 <b>'); t[1].fill('input[placeholder^=Escribe]', 'a medias'); t[0].press('input[placeholder^=Escribe]', 'Enter')
        t[1].wait_for_selector('text=hola 👋 <b>', timeout=5000); ve(forma + ' llega al otro', True); ve(forma + ' no borra lo que escribía', t[1].input_value('input[placeholder^=Escribe]') == 'a medias')
        t[1].click('text=Enviar'); t[0].wait_for_selector('text=a medias', timeout=5000); ve(forma + ' y de regreso', t[0].evaluate(MSJ) == ['hola 👋 <b>', 'a medias'] and t[1].input_value('input[placeholder^=Escribe]') == '', t[0].evaluate(MSJ))
        c = "[...document.querySelectorAll('.lux-div .lux-div')].map(e=>getComputedStyle(e).backgroundColor)"; a = t[0].evaluate(c); ve(forma + ' los míos se distinguen', a[0] == 'rgb(124, 58, 237)' != a[1], a)
        t[0].set_input_files('input[type=file]', str(d / 'f.png')); t[1].wait_for_selector('img', timeout=8000); t[1].wait_for_function("document.querySelector('img').naturalWidth>0"); ve(forma + ' foto', t[1].evaluate("[document.querySelector('img').naturalWidth<=1280,document.querySelector('img').getAttribute('src').startsWith('subidas/')]") == [True, True], t[1].inner_html('body')[-500:])
        for i in range(12): t[0].fill('input[placeholder^=Escribe]', f'm{i}'); t[0].press('input[placeholder^=Escribe]', 'Enter'); t[1].wait_for_selector(f'p:text-is("m{i}")')
        ve(forma + ' baja solo', t[1].evaluate("(e=>e.scrollHeight>e.clientHeight+50&&e.scrollHeight-e.scrollTop-e.clientHeight<5)(document.querySelector('.lux-div'))"), t[1].evaluate("(e=>[e.scrollHeight,e.scrollTop,e.clientHeight])(document.querySelector('.lux-div'))"))
        t[1].evaluate("document.querySelector('.lux-div').scrollTop=100"); t[1].wait_for_timeout(200); t[0].fill('input[placeholder^=Escribe]', 'otro'); t[0].press('input[placeholder^=Escribe]', 'Enter'); t[1].wait_for_selector('p:text-is("otro")'); t[1].wait_for_timeout(200); ve(forma + ' si subí a leer, no me baja', t[1].evaluate("(e=>e.scrollHeight-e.scrollTop-e.clientHeight>300)(document.querySelector('.lux-div'))"), t[1].evaluate("(e=>[e.scrollHeight,e.scrollTop,e.clientHeight])(document.querySelector('.lux-div'))"))
        q.kill(); q.wait(); time.sleep(.3); q = corre(*cmd); t[0].wait_for_timeout(2500); t[0].fill('input[placeholder^=Escribe]', 'volví'); t[0].press('input[placeholder^=Escribe]', 'Enter'); t[1].wait_for_selector('text=volví', timeout=8000); ve(forma + ' se reconecta y recuerda', len(t[1].evaluate(MSJ)) == 17, t[1].evaluate(MSJ)); ve(forma + ' sin errores', not er, er)
        q.kill(); q.wait(); [x.context.close() for x in t]
    x = (p / 'chat.lux').read_text(); (p / 'm.lux').write_text(x + '\nañadir a mensajes el valor 1\n'); r = subprocess.run([LUX, 'revisar', 'm.lux'], cwd=p, capture_output=True, text=True); ve('solo lectura', 'vive en el servidor' in r.stderr, r.stderr)
    # QR: se lee con un lector de verdad
    q = corre(LUX, 'qr-code', 'chat.lux', '--puerto', '3889'); s = ''
    while 'Ctrl+C' not in s: s += q.stdout.readline()
    u = re.search(r'http://\S+', s)[0]; L = [re.sub(r'\x1b\[[\d;]*m', '', l)[2:] for l in s.split('\n') if '107m' in l]
    import numpy as np, cv2
    m = np.array([[c in x for c in l] for l in L for x in ('█▀', '█▄')]); m = np.where(m, 0, 255).astype('uint8'); m = cv2.copyMakeBorder(cv2.resize(m, None, fx=8, fy=8, interpolation=cv2.INTER_NEAREST), 40, 40, 40, 40, cv2.BORDER_CONSTANT, value=255)
    leido = cv2.QRCodeDetector().detectAndDecode(m)[0]; ve('QR legible', leido == u, (leido, u))
    base = u.split('/?')[0]; g = b.new_context().new_page(); g.goto(base + '/'); ve('sin pase no entra', 'Escanea' in g.inner_text('body')); ve('ni a los datos', g.goto(base + '/_lux-vivo/servidor').status == 403)
    g.goto(u); g.wait_for_selector('h2'); ve('con pase entra, y no se queda en la barra', g.url == base + '/' and g.inner_text('h2') == 'Chat', g.url); q.kill(); q.wait()
    for n in (1, 17, 18, 32, 33, 53, 78, 106, 134, 154, 192, 230):
        t = ('http://a.b/' + 'xY9-_z' * 50)[:n]; r = subprocess.run([LUX, 'qr-de', t], capture_output=True, text=True).stdout; L = [re.sub(r'\x1b\[[\d;]*m', '', l)[2:] for l in r.split('\n') if '107m' in l]
        m = np.array([[c in x for c in l] for l in L for x in ('█▀', '█▄')]); m = cv2.copyMakeBorder(cv2.resize(np.where(m, 0, 255).astype('uint8'), None, fx=8, fy=8, interpolation=cv2.INTER_NEAREST), 40, 40, 40, 40, cv2.BORDER_CONSTANT, value=255)
        if cv2.QRCodeDetector().detectAndDecode(m)[0] != t: ve(f'QR de {n}', False)
    # subir, contra un repositorio local
    w = d / 'w'; (w / 'archivos').mkdir(parents=True); (w / 'archivos/a.txt').write_text('hola'); (w / 'hola.lux').write_text('titulo "Hola"\nboton "x"\n  ir a otra\nfin\n'); (w / 'otra.lux').write_text('titulo "Otra"\n')
    subprocess.run(['git', 'init', '-q', '--bare', d / 'r.git']); e = {**os.environ, 'GIT_AUTHOR_NAME': 'a', 'GIT_AUTHOR_EMAIL': 'a@a', 'GIT_COMMITTER_NAME': 'a', 'GIT_COMMITTER_EMAIL': 'a@a', 'GIT_CONFIG_COUNT': '1', 'GIT_CONFIG_KEY_0': f'url.{d}/r.git.insteadOf', 'GIT_CONFIG_VALUE_0': 'https://github.com/x/hola'}
    def sube(*a, **k): r = subprocess.run([LUX, 'subir', 'hola.lux', *a], cwd=w, env=e, capture_output=True, text=True, **k); return r.stdout + r.stderr
    r = sube('--repo', 'https://github.com/x/hola', input='n\n'); ve('subir pregunta', 'No se subió nada' in r, r)
    r = sube('--repo', 'https://github.com/x/hola', '--si'); f = subprocess.run(['git', '--git-dir', d / 'r.git', 'ls-tree', '-r', '--name-only', 'main'], capture_output=True, text=True).stdout.split(); ve('subir', 'vercel.com/new' in r and f == ['README.md', 'archivos/a.txt', 'hola.html', 'index.html', 'otra.html'], (r, f))
    (w / 'otra.lux').write_text('titulo "Otra 2"\n'); r = sube('--si'); ve('subir otra vez', 'se actualiza solo' in r and 'Otra 2' in subprocess.run(['git', '--git-dir', d / 'r.git', 'show', 'main:otra.html'], capture_output=True, text=True).stdout, r)
    r = subprocess.run([LUX, 'subir', 'chat.lux', '--si'], cwd=p, capture_output=True, text=True).stderr; ve('subir con servidor explica', 'Vercel no sirve para eso' in r, r)
print('todo bien' if not mal else f'{mal} mal'); sys.exit(mal > 0)
