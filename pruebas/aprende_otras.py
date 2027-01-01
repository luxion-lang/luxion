"""Respuestas que sirven pero están escritas de otra forma: el tutorial las tiene que aceptar. Y las que no, no."""
import pathlib, sys, http.server, threading, functools
from playwright.sync_api import sync_playwright
R = pathlib.Path(__file__).parent.parent; mal = 0
class M(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *a): pass
s = http.server.ThreadingHTTPServer(('127.0.0.1', 0), functools.partial(M, directory=str(R / 'web/aprende'))); threading.Thread(target=s.serve_forever, daemon=True).start()
B = 'boton "Sumar"\n'; E = 'titulo "Energía: {energia}"\n'
SI = [(1, 'texto "hola"\ntitulo "abajo"'), (1, 'title "Hi"\ntext "there"'), (1, 'crear titulo $t "Hola"\ncrear texto "yo"'), (1, 'nombre = "Ana"\ntitulo nombre\ntexto "Hola {nombre}"'),
 (2, 'energia = 5\ntexto energia', 'energia = 6\ntexto energia'), (2, 'fijar vida a 5\ntitulo "Vida {vida}"', 'fijar vida a 9\ntitulo "Vida {vida}"'), (2, 'variable luz = 3\ntexto "Luz: " + luz', 'variable luz = 4\ntexto "Luz: " + luz'), (2, 'var energia = 3\ntexto "{energia}"', 'var energia = 30\ntexto "{energia}"'),
 (3, 'energia = 5\nN(energia = 8)\ntexto "Energía: {energia}"'), (3, 'energia = 8\ntexto "Energía: {energia}"'), (3, 'variable energia = 5\nincrementar energia en 3\ntexto energia'), (3, 'energia = 5\nfijar nuevo valor de energia a 8\ntexto "Energía: {energia}"'),
 (4, 'variable energia = 0\n' + E + B + '  cambiar energia a energia + 1\nfin'), (4, 'energia = 0\n' + E + B + '  N(energia = energia + 1)\nfin'), (4, 'variable energia = 0\n' + E + 'boton $b "Sumar"\nal tocar $b => incrementar energia'), (4, 'variable energia = 0\n' + E + 'boton "Sumar" => incrementar energia'), (4, 'variable energia = 0\n' + B + '  incrementar energia\nfin\ntexto energia'),
 (5, 'variable energia = 0\n' + E + B + '  incrementar energia\n  si energia > 4 => alerta "¡Ya!"\nfin'), (5, 'variable energia = 0\n' + E + 'texto $a "nada"\n' + B + '  incrementar energia\n  si 4 es menor que energia\n    poner "Lista" en $a\n  fin\nfin'), (5, 'variable energia = 0\n' + E + B + '  incrementar energia\n  si energia es 5\n    decir "lista"\n  sino\n    decir "falta"\n  fin\nfin'),
 (6, 'amigos = ["Ana", "Beto", "Caro"]\npara cada a en amigos\n  titulo a\nfin'), (6, 'para cada a en ["x", "y", "z"]\n  boton a\nfin'), (6, 'lista amigos\nañadir a amigos el valor "A"\nagregar "B" a amigos\nañadir a amigos el valor "C"\npara cada a en amigos\n  decir a\nfin'), (6, 'para cada a en ["x", "y", "z"] \n  texto "- {a}"\nfin'),
 (7, 'lista gente = ["Ana"]\npara cada g en gente\n  titulo g\nfin\nentrada $n\nboton "Agregar"\n  leer $n => x\n  agregar x a gente\nfin'), (7, 'lista amigos = []\nentrada $quien "Quién"\nboton $b "Agregar"\nal tocar $b => añadir a amigos el valor $quien\npara cada a en amigos\n  texto a\nfin'),
 (8, 'funcion doble(x)\n  responder x + x\nfin\ntexto doble(4)\ntexto doble con 10\ntexto doble(3)'), (8, 'funcion doble con n\n  r = n * 2\n  responder r\nfin\ntexto doble(4) + " y " + doble(10)\ntitulo doble(1)'),
 (9, 'tema dulce\ntitulo $x "Lux"\ncolor $x a rojo\nboton "Tócame"\n  temblar $x\nfin'), (9, 'tema oscuro\ntexto $x "Lux"\n  fondo azul\nfin\nboton $b "Tócame" => girar $x')]
NO = [(1, 'titulo "solo"'), (2, 'texto "5"'), (4, 'variable energia = 9\n' + E + B + '  decir "x"\nfin'), (5, 'variable energia = 0\n' + E + B + '  incrementar energia\nfin'), (6, 'texto "a"\ntexto "b"\ntexto "c"'), (8, 'funcion doble con n\n  responder n\nfin\ntexto doble(4)\ntexto doble(10)\ntexto doble(1)')]
with sync_playwright() as pw:
    b = pw.chromium.launch(); g = b.new_page(viewport={'width': 390, 'height': 820}); er = []; g.on('pageerror', lambda e: er.append(str(e))); g.route('**/*googleapis*', lambda r: r.abort()); U = f'http://127.0.0.1:{s.server_port}/'; g.goto(U)
    for v, quiere in [(x, True) for x in SI] + [(x, False) for x in NO]:
        n, *c = v; g.evaluate("n=>localStorage.setItem('luxaprende1',JSON.stringify({modo:'t',i:n-1,hechas:Object.fromEntries([...Array(n-1)].map((_,i)=>[i+1,3])),cod:{},ayuda:{}}))", n); g.reload(); g.wait_for_selector('#src'); g.wait_for_timeout(250)
        for x in c: g.fill('#src', x); g.wait_for_timeout(650)
        if n in (4, 5, 7, 9) and not g.locator('#mal .mal').count():
            if n == 7: g.locator('#corre input').fill('Zoe')
            for _ in range(6 if n in (4, 5) else 1): g.locator('#corre button').first.click(); g.wait_for_timeout(40)
        g.wait_for_timeout(500); gano = g.locator('#gano').is_visible(); ok = gano == quiere; mal += not ok
        if not ok: print('MAL', n, repr(c[-1]), 'ganó' if gano else g.locator('#metas li').evaluate_all('v=>v.map(x=>x.className)'), g.inner_text('#mal')[:300])
    g.click('#ya'); g.wait_for_timeout(200); ok = g.locator('#gano').is_visible(); mal += not ok; print('ok  ya me funciona' if ok else 'MAL ya me funciona'); mal += len(er); print(er or '')
print('todo bien' if not mal else f'{mal} mal'); sys.exit(mal > 0)
