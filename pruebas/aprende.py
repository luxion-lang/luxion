"""El tutorial: las diez lecciones de principio a fin, en los tres estilos, en tamaño teléfono."""
import pathlib, sys, http.server, threading, functools, json, re
from playwright.sync_api import sync_playwright
R = pathlib.Path(__file__).parent.parent; mal = 0
def ve(n, ok, x=''):
    global mal; mal += not ok; print('ok ' if ok else 'MAL', n, '' if ok else x)
class M(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *a): pass
s = http.server.ThreadingHTTPServer(('127.0.0.1', 0), functools.partial(M, directory=str(R / 'web/aprende'))); threading.Thread(target=s.serve_forever, daemon=True).start()
U = sys.argv[1] if len(sys.argv) > 1 else f'http://127.0.0.1:{s.server_port}/'
with sync_playwright() as pw:
    b = pw.chromium.launch(args=['--autoplay-policy=no-user-gesture-required'])
    for modo, ancho in (('h', 390), ('n', 1200), ('t', 360)):
        g = b.new_context(viewport={'width': ancho, 'height': 820}, has_touch=ancho < 500).new_page(); er = []; g.on('pageerror', lambda e: er.append(str(e))); g.on('console', lambda m: m.type == 'error' and 'ERR_' not in m.text and er.append(m.text)); g.route('**/*googleapis*', lambda r: r.abort())
        g.goto(U); g.wait_for_selector('.modos'); g.wait_for_timeout(1800); g.screenshot(path=f'/tmp/ap_{modo}0.png'); g.click(f'[data-m={modo}]')
        L = g.evaluate('LECCIONES.map(l=>({id:l.id,ini:l.ini,sol:l.sol,n:l.metas.length}))'); C = '#corre'
        for l in L:
            i = l['id']; g.wait_for_function(f"document.querySelector('#luces [aria-current]')?.textContent=='{i}'"); g.wait_for_timeout(700)
            ve(f'{modo}{i} no viene resuelta', g.locator('#gano').is_hidden() and g.locator('#metas .ok').count() < l['n']); ve(f'{modo}{i} animación', g.evaluate("(c=>{const d=c.getContext('2d').getImageData(0,0,c.width,c.height).data;let n=0;for(let i=3;i<d.length;i+=400)n+=d[i]>0;return n})(document.querySelector('#anima div').shadowRoot.querySelector('canvas'))") > 5)
            if modo == 'h' or i in (1, 10): g.screenshot(path=f'/tmp/ap_{modo}{i}.png', full_page=True)
            if modo == 't' and i == 2: g.click('#pista'); g.click('#pista'); g.click('#usa')
            elif modo == 'h' and i == 1: g.click('#src'); g.keyboard.type('titulo "Hola"\ntexto "Soy yo"')
            else: g.fill('#src', l['sol'])
            g.wait_for_timeout(500)
            if i == 2: g.fill('#src', l['sol'].replace('= 8', '= 9')); g.wait_for_timeout(300)
            if i in (4, 5):
                for _ in range(5 if i == 5 else 3): g.locator(C).get_by_text('Sumar').click()
            if i == 7: g.locator(C + ' input').fill('Caro'); g.locator(C).get_by_text('Agregar').click()
            if i == 9: g.locator(C).get_by_text('Tócame').click()
            if i == 10:
                c = g.locator(C + ' canvas'); c.scroll_into_view_if_needed(); q = c.bounding_box(); g.mouse.move(q['x'] + 30, q['y'] + 50); g.mouse.down()
                for _ in range(400):
                    x = c.evaluate("c=>{const w=c.width,d=c.getContext('2d').getImageData(0,0,w,c.height*.86|0).data;let s=0,n=0;for(let i=0;i<d.length;i+=4)if(d[i]>200&&d[i+1]>150&&d[i+2]<90&&d[i+3]>200){s+=i/4%w;n++}return n?s/n/w:null}")
                    if x: g.mouse.move(q['x'] + x * q['width'], q['y'] + 50)
                    if g.locator('#gano').is_visible(): break
                    g.wait_for_timeout(50)
                g.mouse.up()
            try: g.wait_for_selector('#gano', state='visible', timeout=3000); ve(f'{modo}{i} se gana', True)
            except Exception: ve(f'{modo}{i} se gana', False, [g.locator('#metas li').evaluate_all('v=>v.map(x=>x.className)'), g.inner_text('#mal'), g.inner_text(C)]); g.screenshot(path=f'/tmp/ap_mal{i}.png', full_page=True); break
            if i == 4: g.screenshot(path=f'/tmp/ap_{modo}4g.png', full_page=True); g.reload(); g.wait_for_selector('#luces .ya'); ve(modo + ' recuerda al recargar', g.locator('#luces .ya').count() == 4); g.wait_for_timeout(500); [g.locator(C).get_by_text('Sumar').click() for _ in range(3)]; g.wait_for_selector('#gano', state='visible')
            g.click('#sig')
        g.wait_for_timeout(900); g.screenshot(path=f'/tmp/ap_{modo}f.png', full_page=True); ve(modo + ' termina', g.locator('#final').is_visible() and 'incrementar puntos' in g.inner_text('#final')); ve(modo + ' no se desborda', g.evaluate('document.documentElement.scrollWidth') <= ancho); ve(modo + ' sin errores', not er, er)
print('todo bien' if not mal else f'{mal} mal'); sys.exit(mal > 0)
