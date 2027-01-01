"""LPM de principio a fin, con un índice en una carpeta."""
import subprocess, pathlib, tempfile, os, sys, shutil, json
from playwright.sync_api import sync_playwright
R = pathlib.Path(__file__).parent.parent; LUX = R / 'target/release/luxion'; mal = 0
def ve(n, ok, x=''):
    global mal; mal += not ok; print('ok ' if ok else 'MAL', n, '' if ok else x)
with tempfile.TemporaryDirectory() as d, sync_playwright() as pw:
    d = pathlib.Path(d); ix = d / 'indice'; ix.mkdir(); (ix / 'indice.txt').write_text('# nombre version huella descripcion\n'); p = d / 'p'; p.mkdir()
    env = {**os.environ, 'LUXION_INDICE': str(ix)}
    def lux(*a, en=p, **k): r = subprocess.run([LUX, *map(str, a)], cwd=en, env=env, capture_output=True, text=True, **k); return r.returncode, r.stdout + r.stderr
    k = lux('empacar', R / 'paquetes_oficiales/textos', en=d); ve('empacar', k[0] == 0, k)
    k = lux('aprobar', d / 'textos-1.0.0.lpm', en=ix, input='s\n'); ve('aprobar', k[0] == 0 and 'Agregado' in k[1], k)
    k = lux('aprobar', d / 'textos-1.0.0.lpm', '--si', en=ix); ve('no se aprueba dos veces', k[0] == 1 and 'no se cambian' in k[1], k)
    s = d / 'st'; shutil.copytree(R / 'paquetes_oficiales/tarjetas', s); k = lux('empacar', s, en=d); ve('dependencia sin instalar', k[0] == 1 and 'luxion instalar textos' in k[1], k)
    k = lux('instalar', 'textos', en=s); k = lux('empacar', s, en=d); ve('empacar con dependencia', k[0] == 0, k)
    k = lux('aprobar', d / 'tarjetas-1.0.0.lpm', '--si', en=ix); ve('aprobar 2', k[0] == 0 and 'Necesita: textos' in k[1], k)
    m = d / 'malo'; m.mkdir(); (m / 'proyecto.lxc').write_text('nombre "texto5"\nversion "1.0.0"\ndescripcion "x"\nlicencia "MIT"\n'); (m / 'texto5.lux').write_text('compartir espia con t\n  imagen "https://malo.com/?" + t\nfin\n')
    lux('empacar', m, en=d); k = lux('aprobar', d / 'texto5-1.0.0.lpm', en=ix, input='n\n'); ve('el informe avisa', 'se parece mucho a textos' in k[1] and 'malo.com' in k[1] and 'No se cambió nada' in k[1], k)
    (m / 'texto5.lux').write_text('compartir robo\n  responder secreto("CLAVE")\nfin\n'); k = lux('empacar', m, en=d); ve('un paquete no lee secretos', k[0] == 1, k)
    (m / 'texto5.lux').write_text('decir "hago cosas al cargar"\n'); k = lux('empacar', m, en=d); ve('un paquete solo define', k[0] == 1 and 'solo puede definir' in k[1], k)
    k = lux('buscar', 'mayuscula'); ve('buscar', 'textos 1.0.0' in k[1], k)
    k = lux('instalar', 'tarjeta'); ve('sugiere nombre', k[0] == 1 and '¿Quisiste decir tarjetas?' in k[1], k)
    k = lux('instalar', 'tarjetas'); ve('instalar trae dependencias', k[0] == 0 and 'textos 1.0.0' in k[1] and 'tarjetas 1.0.0' in k[1], k)
    (p / 'comun.lux').write_text('variable veces = 0\nfuncion secreta con n\n  incrementar veces\n  responder n * 2\nfin\ncompartir doble con n\n  responder secreta(n) + 0 * veces\nfin\ncompartir cuantas => responder veces\n'.replace('compartir cuantas => responder veces', 'compartir cuantas\n  responder veces\nfin'))
    (p / 's.lxp').write_text('usar comun\nusar textos\ncompartir calcula con n\n  responder "" + doble(n) + " " + capital con "listo"\nfin\n')
    (p / 'a.lux').write_text('''usar tarjetas
usar comun
usar s
variable veces = 100
variable quien = "ana lópez"
decir "{veces} " + doble(4) + " " + cuantas()
lado a lado
  tarjeta con "Uno" y "detalle"
  caja
    aviso con "adentro"
  fin
fin
si quien no es ""
  persona con quien y "Le gusta el pan"
fin
boton "Cambia"
  cambiar quien a "beto ruiz"
  incrementar veces
fin
boton "Server"
  decir calcula(21)
fin
''')
    k = lux('revisar', 'a.lux'); ve('revisar', k[0] == 0, k)
    b = pw.chromium.launch()
    V = "[...document.querySelectorAll('h2,p')].map(e=>e.textContent)"
    k = lux('exportar', 'js', 'a.lux'); ve('exportar', k[0] == 0, k)
    for forma, cmd in (('luxion', [LUX, 'a.lux', '--no-abrir', '--puerto', '3777']), ('js', ['node', 'a-js/s.js'])):
        q = subprocess.Popen(cmd, cwd=p, env={**env, 'PORT': '3777'}, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        g = b.new_page(); er = []; g.on('pageerror', lambda e: er.append(str(e)))
        for _ in range(60):
            try: g.goto('http://localhost:3777/'); break
            except Exception: g.wait_for_timeout(100)
        g.wait_for_selector('text=ana lópez'); a = g.evaluate(V); ve(forma + ' dibuja', sorted(a) == sorted(['100 8 1', 'Uno', 'detalle', 'adentro', 'AL', 'ana lópez', 'Le gusta el pan']) and not er, (a, er))
        ve(forma + ' cada cosa en su caja', g.evaluate("!!document.querySelector('lux-fila>.lux-div h2')&&document.querySelectorAll('lux-fila>.lux-div>.lux-div p').length") == 1, g.content()[-900:])
        g.click('text=Cambia'); g.wait_for_selector('text=beto ruiz'); g.click('text=Server'); g.wait_for_selector('text=42 Listo'); a = g.evaluate(V); ve(forma + ' se actualiza', 'BR' in a and 'AL' not in a, a); q.kill(); q.wait(); g.close()
    x = (p / 'a.lux').read_text(); (p / 'b.lux').write_text(x.replace('doble(4)', 'secreta(4)')); k = lux('revisar', 'b.lux'); ve('lo no compartido no se ve', 'no está compartida' in k[1], k)
    (p / 'comun.lux').write_text('compartir doble con n\n  responder m\nfin\ncompartir cuantas\n  responder 1\nfin\n'); k = lux('revisar', 'a.lux'); ve('error de la librería', 'comun.lux tiene un error en la línea 2: m no existe' in k[1], k)
    (p / 'c1.lux').write_text('usar c2\n'); (p / 'c2.lux').write_text('usar c1\n'); k = lux('revisar', 'c1.lux'); ve('en círculo', 'en círculo' in k[1], k)
    (p / 'z.lux').write_text('usar textos\ndecir capital con "a"\n'); f = p / 'paquetes/textos.lpm'; bien = f.read_text(); f.write_text(bien.replace('"…"', '"."')); k = lux('revisar', 'z.lux'); ve('paquete alterado', k[0] == 1 and 'cambió desde que se instaló' in k[1], k)
    k = lux('instalar'); ve('reinstalar repara', k[0] == 0 and f.read_text() == bien and lux('revisar', 'z.lux')[0] == 0, k)
    t = ix / 'paquetes/textos/1.0.0.lpm'; t.write_text(bien.replace('"…"', '"."')); k = lux('instalar', 'textos'); ve('índice alterado', k[0] == 1 and 'no coincide con su huella' in k[1] and f.read_text() == bien, k)
    k = lux('instalar', '../../x'); ve('nombre raro', k[0] == 1, k); k = lux('desinstalar', 'textos'); ve('desinstalar', k[0] == 0 and not f.exists(), k)
    k = subprocess.run([LUX, 'buscar', 'x'], capture_output=True, text=True, env={**os.environ, 'LUXION_INDICE': 'https://raw.githubusercontent.com/luxion-lang/no-existe-todavia/main/'}); ve('sin índice en línea', k.returncode == 1 and 'No se pudo bajar' in k.stderr, k)
print('todo bien' if not mal else f'{mal} mal'); sys.exit(mal > 0)
