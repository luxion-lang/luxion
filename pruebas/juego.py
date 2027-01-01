"""Lienzo, GPU, matrices y el pong entre dos navegadores separados."""
import subprocess, pathlib, tempfile, os, sys, shutil, time, math
from playwright.sync_api import sync_playwright
R = pathlib.Path(__file__).parent.parent; LUX = R / 'target/release/luxion'; mal = 0
def ve(n, ok, x=''):
    global mal; mal += not ok; print('ok ' if ok else 'MAL', n, '' if ok else x)
def ir(g, u):
    for _ in range(80):
        try: return g.goto(u)
        except Exception: g.wait_for_timeout(100)
CUENTAS = '''
nums = [1, 2, 3, 4.5]
variable factor = 3
dobles = nums en gpu con n => n * factor + raiz de n
texto dobles
a = [[1, 2], [3, 4]]
b = [[5, 6], [7, 8]]
texto producto(a, b)
texto producto(a, [1, 1])
texto producto([1, 2], [3, 4])
texto matriz con 2 y 3
texto redondear(seno de 1, 6)
texto redondear(coseno de 100, 6)
texto redondear(exponencial de 2, 6)
ficha Bola con x, y y radio
ficha Caja con x, y, ancho y alto
c = Caja(10, 10, 20, 20)
texto chocan(Bola(5, 20, 6), c)
texto chocan(Bola(5, 5, 6), c)
texto chocan(Caja(29, 29, 5, 5), c)
texto chocan(Caja(30, 10, 5, 5), c)
'''
JUEGO = '''
variable x = 50
variable toques = 0
texto "x {x}"
texto "toques {toques}"
entrada $c "Nombre"
lienzo $l 200 por 100
cada cuadro
  si tecla "derecha" => cambiar x a 150
  si toca de dedo() => cambiar toques a redondeo de x de dedo()
  dibujar caja en x, 20 tamaño 20 por 20 color rojo
  dibujar circulo en 20, 80 radio 10 color azul
  dibujar linea desde 100, 90 hasta 190, 90 color verde
  dibujar texto "HOLA" en 100, 60 tamaño 20
fin
'''
PIX = "([x,y])=>{const c=document.querySelector('canvas'),k=c.width/200;return[...c.getContext('2d').getImageData(x*k,y*k,1,1).data]}"
with tempfile.TemporaryDirectory() as d, sync_playwright() as pw:
    d = pathlib.Path(d); b = pw.chromium.launch(args=['--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'])
    (d / 'cuentas.lux').write_text(CUENTAS); (d / 'juego.lux').write_text(JUEGO); shutil.copy(R / 'ejemplos/fondo_gpu.lux', d / 'fondo.lux')
    for n in ('cuentas', 'juego', 'fondo'):
        for c in (['crear', 'web'], ['exportar', 'js']):
            r = subprocess.run([LUX, *c, n + '.lux'], cwd=d, capture_output=True, text=True); ve(f'{n} {c[1]}', r.returncode == 0, r.stderr)
    import http.server, threading, functools
    class M(http.server.SimpleHTTPRequestHandler):
        def log_message(self, *a): pass
    s = http.server.ThreadingHTTPServer(('127.0.0.1', 0), functools.partial(M, directory=str(d))); threading.Thread(target=s.serve_forever, daemon=True).start(); U = f'http://127.0.0.1:{s.server_port}/'
    salen = {}
    for forma, ruta in (('wasm', '{0}.html'), ('js', '{0}-js/{0}.html')):
        g = b.new_page(); er = []; g.on('pageerror', lambda e: er.append(str(e))); g.on('console', lambda m: m.type in ('error', 'warning') and 'favicon' not in m.text and '404' not in m.text and 'GL Driver' not in m.text and er.append(m.text))
        for gpu in (True, False):
            if not gpu: g.add_init_script("OffscreenCanvas.prototype.getContext=()=>null")
            g.goto(U + ruta.format('cuentas')); g.wait_for_timeout(500); t = [x.strip() for x in g.locator('p').all_inner_texts()]; salen[forma, gpu] = t
            ve(f'{forma} cuentas gpu={gpu}', t[4] == '0, 0, 0, 0, 0, 0' and t[5:8] == [str(round(math.sin(1), 6)), str(round(math.cos(100), 6)), str(round(math.exp(2), 6))] and t[1:4] == ['19, 22, 43, 50', '3, 7', '11'] and all(abs(float(x) - y) < 1e-4 for x, y in zip(t[0].split(','), (4, 7.41421, 10.73205, 15.62132))) and [x in ('verdadero', 'true', 'sí') for x in t[8:12]] == [True, False, True, False], t)
        g.close(); g = b.new_page(viewport={'width': 390, 'height': 800}); g.on('pageerror', lambda e: er.append(str(e)))
        g.goto(U + ruta.format('juego')); g.wait_for_timeout(400)
        ve(forma + ' dibuja', g.evaluate(PIX, [60, 30])[0] > 150 and g.evaluate(PIX, [20, 80])[2] > 150 and g.evaluate(PIX, [150, 90])[1] > 100, [g.evaluate(PIX, p) for p in ([60, 30], [20, 80], [150, 90])])
        g.focus('input'); g.keyboard.down('ArrowRight'); g.wait_for_timeout(100); ve(forma + ' escribir no mueve el juego', 'x 50' in g.inner_text('body')); g.keyboard.up('ArrowRight'); g.evaluate('document.activeElement.blur()')
        g.keyboard.down('ArrowRight'); g.wait_for_timeout(150); g.keyboard.up('ArrowRight'); ve(forma + ' teclas', 'x 150' in g.inner_text('body') and g.evaluate(PIX, [60, 30])[3] == 0, g.inner_text('body'))
        q = g.locator('canvas').bounding_box(); g.mouse.move(q['x'] + q['width'] / 2, q['y'] + 10); g.mouse.down(); g.wait_for_timeout(150); g.mouse.up(); ve(forma + ' dedo', 'toques 100' in g.inner_text('body'), g.inner_text('body'))
        g.goto(U + ruta.format('fondo')); g.wait_for_timeout(500)
        from PIL import Image; import io
        def foto(): return Image.open(io.BytesIO(g.locator('canvas').screenshot())).convert('RGB')
        i = foto(); w, h = i.size; ve(forma + ' gpu pinta', i.getpixel((w // 2, h - 10)) == (5, 13, 26) or max(abs(p - q) for p, q in zip(i.getpixel((w // 2, h - 10)), (5, 13, 26))) < 4, i.getpixel((w // 2, h - 10))); ve(forma + ' con variedad', len(set(i.crop((0, 0, w, h // 2)).get_flattened_data())) > 200)
        g.wait_for_timeout(500); ve(forma + ' se mueve', foto().tobytes() != i.tobytes())
        g.emulate_media(reduced_motion='reduce'); g.reload(); g.wait_for_timeout(500); a = foto().tobytes(); g.wait_for_timeout(500); ve(forma + ' quieto si lo piden', foto().tobytes() == a)
        g.click('text=Más lejos'); g.wait_for_timeout(500); ve(forma + ' variable viva en la gpu', foto().tobytes() != a); ve(forma + ' sin errores', not er, er); g.close()
    v = list(salen.values()); ve('todas dan lo mismo', all(x[1:] == v[0][1:] for x in v), salen)
    print('   ', v[0])
    # errores claros
    for src, dice in (('lienzo $a 9 por 9\n  en gpu\n    rojo = "a"\n  fin\nfin', 'solo trabaja con números'), ('variable k = 1\nlienzo $a 9 por 9\n  en gpu\n    cambiar k a 2\n  fin\nfin', 'solo lo que se crea ahí adentro'), ('en gpu\n  rojo = 1\nfin', 'dentro de un lienzo'), ('b = [1] en gpu con n => n + largo de n', 'La GPU no sabe sacar largo')):
        (d / 'm.lux').write_text(src + '\n'); r = subprocess.run([LUX, 'revisar', 'm.lux'], cwd=d, capture_output=True, text=True); r2 = subprocess.run([LUX, 'crear', 'web', 'm.lux'], cwd=d, capture_output=True, text=True); ve('error: ' + dice, dice in r.stderr + r2.stderr and r2.returncode, r.stderr + r2.stderr); ve('  y revisar también lo ve', r.returncode, r.stdout)
    # pong
    p = d / 'p'; shutil.copytree(R / 'ejemplos/pong', p, ignore=shutil.ignore_patterns('*.datos', '*-js', '*.html')); subprocess.run([LUX, 'exportar', 'js', 'pong.lux'], cwd=p, check=True, capture_output=True)
    for forma, cmd in (('luxion', (LUX, 'pong.lux', '--no-abrir', '--puerto', '3890')), ('js', ('node', 'pong-js/servidor.js'))):
        q = subprocess.Popen([str(x) for x in cmd], cwd=p, env={**os.environ, 'PORT': '3890'}, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True); er = []
        t = [b.new_context(viewport={'width': 390, 'height': 800}).new_page() for _ in range(2)]
        for x in t: x.on('pageerror', lambda e: er.append(str(e))); ir(x, 'http://localhost:3890/'); x.wait_for_selector('canvas'); x.wait_for_timeout(300)
        P = "([x,y])=>{const c=document.querySelector('canvas'),k=c.width/320;return c.getContext('2d').getImageData(x*k,y*k,1,1).data[3]}"
        ve(forma + ' cada quien su lado', sorted(x.inner_text('body').count('Son dos') for x in t) in ([0, 0], [1, 1]))
        t[0].wait_for_selector('text=Son dos', timeout=4000); t[1].wait_for_selector('text=Son dos', timeout=4000); ve(forma + ' ya son dos', True)
        c = t[0].locator('canvas').bounding_box(); e = c['width'] / 320; t[0].mouse.move(c['x'] + 40 * e, c['y'] + 400 * e); t[0].mouse.down(); t[0].wait_for_timeout(400)
        ve(forma + ' mi raqueta', t[0].evaluate(P, [5, 454]) == 255, t[0].evaluate(P, [5, 454])); ve(forma + ' la ve el otro, arriba', t[1].evaluate(P, [5, 26]) == 255 and t[1].evaluate(P, [300, 26]) == 0); t[0].mouse.up()
        B = "()=>{const c=document.querySelector('canvas'),d=c.getContext('2d').getImageData(0,0,c.width,c.height).data;let s=0,n=0;for(let i=0;i<d.length;i+=4)if(d[i]>250&&d[i+1]>250&&d[i+2]>250&&d[i+3]>250){s+=(i/4/c.width|0)*480/c.height;n++}return n?s/n:-1}"
        ys = []
        for _ in range(12): ys.append(t[0].evaluate(B)); t[0].wait_for_timeout(60)
        ve(forma + ' la pelota se mueve', len(set(round(y) for y in ys)) > 5, ys); t[0].wait_for_timeout(9000)
        t[0].close(); t[1].wait_for_selector('text=contra la computadora', timeout=8000); X = "()=>{const c=document.querySelector('canvas'),k=c.width/320,d=c.getContext('2d').getImageData(0,26*k|0,c.width,1).data;for(let i=0;i<c.width;i++)if(d[i*4+3]>200)return i/k|0;return -1}"
        xs = set()
        for _ in range(25): xs.add(t[1].evaluate(X)); t[1].wait_for_timeout(120)
        ve(forma + ' si el otro se va, juega la computadora', len(xs) > 4, xs); y = t[1].context.browser.new_context(viewport={'width': 390, 'height': 800}).new_page(); y.goto('http://localhost:3890/'); y.wait_for_selector('text=Son dos', timeout=5000); z = t[1].context.browser.new_context().new_page(); z.goto('http://localhost:3890/'); z.wait_for_selector('text=Estás viendo', timeout=5000); ve(forma + ' vuelve otro, y el tercero mira', True); y.context.close(); z.context.close()
        shot = t[1].screenshot(path=f'/tmp/pong_{forma}.png'); ve(forma + ' pong sin errores', not er, er); q.kill(); s2 = q.stdout.read(); ve(forma + ' servidor sin errores', 'rror' not in s2, s2[-400:]); [x.context.close() for x in t]; time.sleep(.3)
print('todo bien' if not mal else f'{mal} mal'); sys.exit(mal > 0)
