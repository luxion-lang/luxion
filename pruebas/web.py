"""Corre programas de Luxion en un navegador real y compara lo que se ve.
   python3 pruebas/web.py    (necesita playwright)"""
import subprocess, pathlib, tempfile, sys
from playwright.sync_api import sync_playwright
LUX = pathlib.Path(__file__).parent.parent / 'target/release/luxion'
VE = "[...document.querySelectorAll('h2,p,button,input')].filter(e=>e.offsetParent).map(e=>e.tagName=='INPUT'?'['+e.value+']':e.textContent)"
def VE_ESTILO(p):
    x = p.evaluate("(()=>{const g=(s,k)=>getComputedStyle(document.querySelector(s))[k],r=s=>document.querySelector(s).getBoundingClientRect();return [g('body','backgroundColor'),g('.lux-button','backgroundColor'),document.querySelector('h2').style.transform,g('.lux-div','backgroundImage').slice(0,15),g('.lux-div','textAlign'),g('.lux-div p','fontWeight'),r('.lux-div').right<=r('.lux-button').left]})()")
    assert x == ['rgb(10, 6, 18)', 'rgb(37, 99, 235)', 'translate(50px, 10px)', 'linear-gradient', 'center', '700', True], x
C = {
 'contador vivo': (pathlib.Path(__file__).parent.parent.joinpath('ejemplos/contador.lux').read_text(),
   lambda p: [p.click('text=Sumar') for _ in range(7)] + [p.click('text=Quitar 5')], ['Contador', 'Vas en 2', 'Sumar', 'Quitar 5']),
 'contador a cero': ('variable c = 3\ntexto "{c}"\nboton "Q"\n  si c es mayor que 4\n    decrementar c en 5\n  sino\n    N(c = 0)\n  fin\nfin', lambda p: p.click('text=Q'), ['0', 'Q']),
 'valores': ('x = 6\ns = 2\nx + s = z\ndecir z\nN(x = z)\nN(x + s = z)\ndecir "{x} {z}"\ndecir 0.1 + 0.2\ndecir 10 / 4\ndecir -7 % 3\ndecir 2 + 3 * 4 - 1\ndecir "a" + 1 + 2\ndecir "5" + 1\ndecir 1000000 * 1000000\ndecir (1 + 2) * 3', None,
   ['8', '8 10', '0.3', '2.5', '-1', '13', 'a12', '51', '1000000000000', '9']),
 'comparar': ('si "5" es 5 => decir "a"\nsi "hola" es 5 => decir "MAL"\nsi (1 < 2) y (3 >= 3) y no falso => decir "b"\nsi 1 > 2 o "b" es mayor que "a" => decir "c"\nsi "" => decir "MAL"\nsi "10" es mayor que "9" => decir "d"\ndecir 1 es 1', None, ['a', 'b', 'c', 'd', 'verdadero']),
 'listas': ('lista f = ["pera", "uva"]\ncopia = f\nañadir a f el valor "kiwi"\nañadir a copia el valor 7\ndecir f\ndecir copia\npara cada x en f\n  si x es "uva" => continuar\n  decir x\nfin', None, ['pera, uva, kiwi', 'pera, uva, 7', 'pera', 'kiwi']),
 'añadir': ('n = 5\nañadir a n el valor 3\nt = "Lux"\nañadir a t el valor "ion"\ndecir "{t} {n}"', None, ['Luxion 8']),
 'funciones': ('decir fact con 5\nfuncion fact con n\n  si n es menor que 2 => responder 1\n  responder n * fact(n - 1)\nfin\nfuncion hola con a y b\n  decir "{a}-{b}"\nfin\nhola con "x" y 2', None, ['120', 'x-2']),
 'ciclos': ('variable n = 0\nmientras verdadero\n  incrementar n\n  si n es 3 => romper\nfin\nrepetir 2 veces\n  repetir "2" veces\n    incrementar n en 10\n  fin\nfin\ndecir n', None, ['43']),
 'sino si': ('para cada n en [1, 2, 3]\n  si n es 1\n    decir "uno"\n  sino si n es 2\n    decir "dos"\n  sino\n    decir "otro"\n  fin\nfin', None, ['uno', 'dos', 'otro']),
 'entrada': ('entrada $n "Nombre"\ntexto $t "-"\nboton $b "Va"\nal tocar $b\n  leer $n => v\n  si v es ""\n    poner "vacío" en $t\n  sino\n    poner "Hola {v}, " + $n en $t\n  fin\nfin', lambda p: (p.fill('input', 'Ana ñ💠'), p.click('text=Va')), ['[Ana ñ💠]', 'Hola Ana ñ💠, Ana ñ💠', 'Va']),
 'botones que recuerdan': ('variable total = 0\ntexto "{total}"\npara cada x en [1, 10, 100]\n  variable veces = 0\n  boton "+{x}"\n    incrementar veces\n    N(total = total + x * veces)\n  fin\nfin', lambda p: [p.click(f'text="+{x}"') for x in (1, 1, 100, 10)], ['113', '+1', '+10', '+100']),
 'mostrar y ocultar': ('texto $a "A"\ntexto $b "B"\nocultar $a\nboton "x"\n  mostrar $a\n  ocultar $b\nfin', lambda p: p.click('text=x'), ['A', 'x']),
 'error con línea': ('texto "sigue"\nvariable d = 0\nboton "x"\n  decir 5 / d\nfin', lambda p: p.click('text=x'), ['sigue', 'x', 'Error en la línea 4: No se puede dividir entre cero.']),
 'intentar': ('intentar\n  decir 1 / 0\n  decir "MAL"\ncapturar e\n  decir e\nfinalmente\n  decir "fin"\nfin\nintentar\n  decir "bien"\ncapturar\n  decir "MAL"\nfin\ndecir "sigo"', None, ['No se puede dividir entre cero.', 'fin', 'bien', 'sigo']),
 'sin fin': ('mientras verdadero\n  x = 1\nfin', None, ['Error en la línea 1: Esta repetición no termina nunca.']),
 'escapes': (r'decir "di \"hola\" \{x\}</script><b>"', None, ['di "hola" {x}</script><b>']),
 'fichas': ('ficha Tarea con titulo y hecha\nlista l = [Tarea con "a" y falso, Tarea con "b" y verdadero]\npara cada t en l\n  si no (hecha de t) => fijar nuevo valor de titulo de t a "A" + titulo de t\nfin\ndecir l\ndecir largo de l\nx = Tarea con "b" y verdadero\nquitar de l el valor x\ndecir l\ndecir largo de "ñandú"\nintentar\n  decir precio de x\ncapturar e\n  decir e\nfin', None, ['Aa, falso, b, verdadero', '2', 'Aa, falso', '5', 'No existe ese dato.']),
 'lista viva': ('lista l\nvariable n = 0\nboton "Más"\n  incrementar n\n  añadir a l el valor "v{n}"\nfin\nsi largo de l es 0\n  texto "Nada"\nsino\n  texto "Hay {n}"\nfin\npara cada x en l\n  boton x\n    quitar de l el valor x\n  fin\nfin', lambda p: [p.click('text=Más'), p.click('text=Más'), p.click('text=Más'), p.click('text=v2')], ['Más', 'Hay 3', 'v1', 'v3']),
 'cambiar': ('x = 1\ncambiar x a 7\nz = 0\ncambiar z a x + 1\nficha P con edad\np = P con 3\ncambiar edad de p a 4\ndecir "{x} {z} " + edad de p\ntexto $t "a"\ncambiar $t a "b"', None, ['7 8 4', 'b']),
 'listas útiles': ('l = [3, 1, 2]\ndecir orden de l\ndecir revés de l\ndecir primero de l + último de l\ndecir suma de l\ndecir "" + mayor de l + menor de l\ndecir elemento 2 de l\ndecir elemento 2 de "ñandú"\ndecir l contiene 2\ndecir l no contiene 2\ndecir posicion con l y 2\ndecir parte con l, 2 y 3\ndecir orden de ["pera", "uva", "kiwi"]\ndecir l\nintentar\n  decir elemento 9 de l\ncapturar e\n  decir e\nfin', None,
   ['1, 2, 3', '2, 1, 3', '5', '6', '31', '1', 'a', 'verdadero', 'falso', '3', '1, 2', 'kiwi, pera, uva', '3, 1, 2', 'No existe ese dato.']),
 'textos útiles': ('t = "Ñandú, azul"\ndecir mayúsculas de t\ndecir minusculas de "ÁRBOL Ñ"\ndecir separar con t y ", "\ndecir largo de separar("a,b,c", ",")\ndecir unir con ["a", "b", "c"] y "-"\ndecir reemplazar con "a.b.c", "." y "ñ"\ndecir "[" + limpio de "  x y  " + "]"\ndecir t contiene "dú"\ndecir posicion con t y "azul"\ndecir posicion con t y "zzz"\ndecir parte con t, 1 y 5\ndecir revés de "añb"\ndecir primero de t + último de t', None,
   ['ÑANDÚ, AZUL', 'árbol ñ', 'Ñandú, azul', '3', 'a-b-c', 'añbñc', '[x y]', 'verdadero', '8', '0', 'Ñandú', 'bña', 'Ñl']),
 'números útiles': ('decir redondear con 3.14159 y 2\ndecir redondeo de 2.5\ndecir entero de -1.5\ndecir absoluto de -4\ndecir raíz de 144\ndecir raíz de 2\ndecir raíz de 1000000\nvariable bien = 0\nrepetir 300 veces\n  d = azar con 1 y 6\n  si d mayor o igual 1 y d menor o igual 6 y entero de d es d => incrementar bien\nfin\ndecir bien\ndecir ["a", "b"] contiene elegir con ["a", "b"]\nf = ahora()\ndecir año de f mayor que 2024 y mes de f menor que 13 y largo de reloj de f es 5', None,
   ['3.14', '3', '-2', '4', '12', '1.4142135624', '1000', '300', 'verdadero', 'verdadero']),
 'al enviar': ('variable n = 0\nentrada $a "Algo"\n  al enviar incrementar n\nfin\ncaja\n  entrada $b "Otro"\n  al enviar\n    incrementar n en 10\n    poner "" en $b\n  fin\nfin\ntexto "{n}"', lambda p: [p.fill('input >> nth=0', 'x'), p.press('input >> nth=0', 'a'), p.press('input >> nth=0', 'Enter'), p.fill('input >> nth=1', 'y'), p.press('input >> nth=1', 'Enter')], ['[xa]', '[]', '11']),
 'diseño': ('tema neon con azul\ntitulo $t "T"\nlado a lado\n  caja\n    fondo de rojo a azul\n    centrado\n    texto "a"\n      negrita\n    fin\n  fin\n  boton "b"\n    mover $t 50 a la derecha\n    mover $t 10 hacia abajo\n    desaparecer $x en 0.05 segundos\n    temblar $t\n  fin\nfin\ntexto $x "x"\nen rejilla\n  texto "c"\nfin\naparecer $t', lambda p: [p.click('text=b'), p.wait_for_timeout(300), VE_ESTILO(p)], ['T', 'a', 'b', 'c']),
 'cajas': ('variable a = verdadero\npara cada t en [1, 2]\n  caja\n    doble = t * 2\n    si a => texto "x{doble}"\n    boton "b{t}"\n      N(a = no a)\n    fin\n  fin\nfin', lambda p: [p.click('text=b1'), p.click('text=b2'), p.click('text=b2')], ['b1', 'b2']),
 'recordar': ('variable n = 0\nrecordar n\ntexto "{n}"\nboton "x"\n  incrementar n\nfin', lambda p: [p.evaluate('localStorage.clear()'), p.reload(), p.wait_for_selector('button'), p.click('text=x'), p.click('text=x'), p.wait_for_function("document.querySelector('p').textContent=='2'"), p.reload(), p.wait_for_function("document.querySelector('p')")], ['2', 'x']),
 'error propio': ('funcion f con n\n  si n es menor que 0 => error "Nada de negativos"\n  responder n\nfin\nintentar\n  decir f(-1)\ncapturar e\n  decir "Dice: " + e\nfin\nf(-2)', None, ['Dice: Nada de negativos', 'Nada de negativos']),
 'inglés': ('variable count = 0\ntext $t "0"\nbutton "Add"\n  on tap\n    increment count by 2\n    if count is at least 4 => put "Enough" in $t\n  end\nend', lambda p: [p.click('text=Add'), p.click('text=Add')], ['Enough', 'Add']),
 'basura de memoria': ('variable s = ""\nlista l = []\nvariable n = 0\ntexto "{n}"\nboton "x"\n  repetir 3000 veces\n    N(s = s + "abc")\n  fin\n  N(s = "ok")\n  añadir a l el valor "v{n}"\n  incrementar n\n  si n es 60 => decir l\nfin', lambda p: [p.click('text=x') for _ in range(60)], ['60', 'x', ', '.join(f'v{i}' for i in range(60))]),
}
mal = n = 0
SOLO_WASM = {'error con línea', 'sin fin'}  # lo exportado no dice la línea ni corta repeticiones
with sync_playwright() as pw, tempfile.TemporaryDirectory() as d:
    b = pw.chromium.launch()
    for forma in ('wasm', 'js'):
        for nombre, (src, hace, quiere) in C.items():
            if forma == 'js' and nombre in SOLO_WASM: continue
            p = b.new_page(); fallas = []
            p.on('pageerror', lambda e: fallas.append(str(e)))
            f = pathlib.Path(d, 'p.lux'); f.write_text(src); n += 1
            r = subprocess.run([LUX, *(['crear', 'web'] if forma == 'wasm' else ['exportar', 'js']), f], capture_output=True, text=True)
            sale = [r.stderr]
            if not r.returncode:
                p.goto(f'file://{d}/p.html' if forma == 'wasm' else f'file://{d}/p-js/p.html')
                try:
                    p.wait_for_function("document.querySelector('button,p,h2')", timeout=20000)
                    if hace: hace(p)
                    p.wait_for_timeout(60)
                except Exception as e: fallas.append(str(e)[:200])
                sale = p.evaluate(VE) + fallas
            ok = sorted(sale) == sorted(quiere); mal += not ok
            if not ok: print('MAL', forma, nombre, f'\n   quería {quiere}\n   salió  {sale}')
            p.close()
print(f'{n - mal} de {n}'); sys.exit(mal > 0)
