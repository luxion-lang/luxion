# Sintaxis de Luxion 5

Cada ejemplo de aquí se compila en las pruebas. Los comandos aceptan acentos o no, y todo tiene su versión en inglés: `luxion traducir archivo.lux --a en`.
Puedes mezclar idiomas entre líneas, pero no dentro de una misma frase. Los bloques cierran con `fin`.

## Valores

```lux
x = 6
s = 2
x + s = z
cambiar x a z
cambiar x a x + 2
nombre = "Lux"
añadir a nombre el valor "ion"
variable puntos = 0
incrementar puntos
incrementar puntos en 5
lista frutas = ["pera", "uva"]
añadir a frutas el valor "kiwi"
quitar de frutas el valor "uva"
decir "{nombre} vale {x} y hay " + largo de frutas
```

`x = 6` y `fijar x a 6` son para siempre: para cambiarlos hay que decirlo, con `cambiar`. También valen `N(x = z)` y `fijar nuevo valor de x a z`.
`variable` anuncia que va a cambiar. Lo que escribe una persona cuenta como número si lo parece: con un 5 en `$edad`, `$edad + 1` es 6 y `$edad es 5` es verdadero. Pero si en la suma hay un texto entre comillas, se pega: `"Van " + 3 + 1` es `Van 31`. Para sumar primero, usa paréntesis: `"Van " + (3 + 1)`.

## Listas, textos, números y fechas

```lux
notas = [8, 5, 10]
decir primero de notas
decir último de notas
decir elemento 2 de notas
decir orden de notas
decir "Promedio: " + suma de notas / largo de notas
si notas contiene 10 => decir "Hay un diez"
decir mayúsculas de "hola"
decir separar con "a,b,c" y ","
decir reemplazar con "hola", "h" y "c"
decir redondear con 3.14159 y 2
decir "Salió " + azar con 1 y 6
hoy = ahora()
decir fecha de hoy + " a las " + reloj de hoy
```

- **De una lista:** `primero`, `último`, `largo`, `orden`, `revés`, `suma`, `mayor`, `menor`. Ninguno cambia la lista original.
- **De un texto:** `primero`, `último`, `largo`, `revés`, `mayúsculas`, `minúsculas`, `limpio`.
- **De un número:** `redondeo`, `entero`, `absoluto`, `raíz`.
- **De `ahora()`:** `fecha`, `reloj`, `dia`, `mes`, `año`, `hora`, `minuto`, `segundo`, `semana` (el nombre del día) y `momento` (milisegundos).
- **Funciones:** `separar`, `unir`, `reemplazar`, `parte`, `posicion`, `redondear`, `azar`, `elegir`. Las posiciones empiezan en 1.
- `contiene` y `no contiene` sirven para listas y textos.
- Si pides algo que no hay, como el primero de una lista vacía, da error.

## Decidir y repetir

```lux
edad = 20
si edad es mayor que 17 y no (edad es 99)
  decir "Pasa"
sino si edad es 17
  decir "Casi"
sino
  decir "No"
fin
si edad es 20 => decir "Justo"
repetir 3 veces
  decir "eco"
fin
para cada n en [1, 2, 3]
  si n es 2 => continuar
  decir n
fin
intentar
  decir 1 / 0
capturar motivo
  decir motivo
fin
```

## Funciones y fichas

```lux
funcion doble con n
  responder n * 2
fin
decir doble con 4
ficha Tarea con titulo y hecha
t = Tarea con "Dormir" y falso
cambiar hecha de t a verdadero
decir titulo de t
```

Con varios datos: `con a, b y c`. La `y` anuncia el último. Para meter una llamada dentro de otra: `doble(doble(2))`.

## La página

```lux
variable cuenta = 0
recordar cuenta
titulo "Hola"
texto "Vas en {cuenta}"
entrada $nombre "Tu nombre"
texto $t "-"
boton "Saludar"
  fondo azul
  esquinas redondas
  poner "Hola " + $nombre en $t
  incrementar cuenta
fin
caja
  texto "Una caja agrupa cosas"
    color gris
  fin
fin
si cuenta es mayor que 2
  texto "Ya van varias"
fin
al escribir en $nombre => poner $nombre en $t
cada 60 segundos
  decir "un minuto"
fin
```

- Los textos, y los `si` y `para cada` que dibujan, se actualizan solos cuando cambian sus datos.
- Lo que pongas suelto dentro de un botón es lo que hace al tocarlo. Una `caja` solo agrupa.
- `$nombre` es lo que hay escrito en ese elemento.
- Eventos: `al tocar`, `al escribir en`, `al cambiar`, `al pasar por`, `al enviar` (Enter en una entrada, o en cualquiera dentro de una caja).
- También: `mostrar $t`, `ocultar $t`, `vaciar $t`, `alerta "…"`, `ir a contacto` (abre `contacto.lux`).

### Diseño

```lux
tema papel con morado
titulo "Mi tienda"
lado a lado
  caja
    fondo de azul a morado
    centrado
    sombra
    texto "Uno"
      negrita
    fin
  fin
  caja
    texto "Dos"
  fin
fin
en rejilla
  para cada n en [1, 2, 3, 4]
    caja
      texto n
    fin
  fin
fin
```

- **Temas:** `claro`, `oscuro`, `papel`, `neon` y `dulce`. Con `con morado` cambias el color principal. Sin tema, sigue el modo claro u oscuro de cada quien.
- `lado a lado` pone las cosas en fila, y `en rejilla` en columnas iguales. Los dos se acomodan solos en un teléfono.
- **Estilo**, dentro de un elemento: `fondo`, `color`, `esquinas redondas`, `esquinas 8`, `ancho`, `alto`, `tamaño`, `margen`, `relleno`, `centrado`, `sombra`, `negrita`.
- **Colores:** rojo, azul, verde, amarillo, naranja, morado, rosa, negro, blanco, gris, cafe, celeste, dorado y turquesa, o uno propio como `#4040aa`. El texto elige blanco o negro según el fondo.

### Movimiento

```lux
titulo $t "Hola"
aparecer $t en 1 segundo
boton "Jugar"
  mover $t 50 a la derecha
  mover $t hacia abajo
  temblar $t
fin
```

También `mover … a la izquierda` y `hacia arriba`, `desaparecer`, `girar` y `latir`. Si la persona pidió menos movimiento en su sistema, los cambios pasan sin animación.

### Sonidos, imágenes y fotos

```lux
foto $f "Elige una foto"
  al cambiar
    imagen $f
    sonar "moneda"
  fin
fin
```

- `sonar` trae `pop`, `bien`, `mal`, `moneda`, `salto`, `golpe` y `toque`, o usa un archivo: `sonar "archivos/risa.mp3"`. Los teléfonos no dejan sonar nada hasta que la persona toca algo.
- Pon tus imágenes y sonidos en una carpeta `archivos/` junto a tu programa: `imagen "archivos/logo.png"`.
- `foto` deja elegir una foto o tomarla. Se achica antes de subir y pierde los datos de la cámara, como la ubicación. Se guarda en `subidas/`, y `$f` es su dirección. Quien tenga esa dirección puede verla.

## Juegos

```lux
variable x = 150
lienzo $juego 320 por 200
cada cuadro
  si tecla "derecha" => incrementar x en 200 * paso()
  si tecla "izquierda" => decrementar x en 200 * paso()
  si toca de dedo() => cambiar x a x de dedo()
  dibujar caja en 0, 180 tamaño 320 por 20 color verde
  dibujar circulo en x, 160 radio 20 color rosa
  dibujar linea desde 0, 40 hasta 320, 40 color celeste
  dibujar texto "Muévete" en 160, 20 tamaño 18
fin
```

- `cada cuadro` borra el lienzo y lo vuelve a dibujar, unas 60 veces por segundo. Las medidas son las que tú pusiste, aunque la pantalla sea más chica.
- `paso()` son los segundos desde el cuadro anterior. Multiplica por él para que vaya igual de rápido en cualquier pantalla.
- `tecla` acepta `"arriba"`, `"abajo"`, `"izquierda"`, `"derecha"`, `"espacio"`, `"enter"` o una letra. `dedo()` da `x`, `y` y `toca`, y también es el mouse.
- También hay `dibujar imagen "foto.png" en x, y tamaño 40 por 40`.
- `chocan con a y b` dice si dos fichas se tocan. Cada una lleva `x`, `y`, y `ancho` y `alto` (desde la esquina) o `radio` (desde el centro).
- Va un solo lienzo de juego por página.
- `mandar mover con lado y x` llama a una función del servidor sin esperar respuesta: úsalo en vez de la llamada normal dentro de un juego. Mira `ejemplos/pong`.

## La GPU

```lux
variable zoom = 12
lienzo $fondo 640 por 400
  en gpu
    rojo = (seno de (x * zoom + tiempo) + 1) / 2
    azul = y
    si y es mayor que 0.8
      cambiar rojo a 0
    fin
  fin
fin

precios = [10, 20, 30]
con_iva = precios en gpu con p => p * 1.16
```

- `en gpu` decide el color de cada punto. `x` y `y` van de 0 a 1, `tiempo` son segundos, y tú pones `rojo`, `verde` y `azul`, de 0 a 1.
- Adentro solo hay números: cuentas, `si`, `repetir 20 veces`, y `seno`, `coseno`, `raiz`, `absoluto`, `entero`, `redondeo` y `exponencial`. Puede leer las variables de la página, no cambiarlas.
- `lista en gpu con n => cuenta` hace la misma cuenta con cada número. Da unas 7 cifras exactas. Conviene con miles de números; con pocos, es más lento que hacerlo normal.

## Matrices

Son listas de listas: `m = [[1, 2], [3, 4]]`. `matriz con 3 y 4` hace una de ceros, con 3 filas y 4 columnas.
`producto con a y b` las multiplica; también sirve para matriz por lista y lista por lista.

## Entrenar un modelo

```lux
usar ai2train
usar upload2notlost

entrenar "casas" con "casas.csv" para adivinar "precio"
  vueltas 60
  neuronas 64 y 32
  respaldar en huggingface "tu_usuario/casas"
fin
```

Se corre con `luxion entrena.lux`, en tu computadora. `ai2train` y `upload2notlost` vienen con Luxion: no hay que instalarlos, ni tener Rust o Python.

- **Los datos** son un CSV: la primera fila lleva los nombres de las columnas, y cada columna tiene números o unos cuantos textos (`centro`, `norte`). O una carpeta de dibujos `.png`, con una carpeta adentro por cada opción.
- **Lo de adentro es opcional.** `vueltas` es cuántas veces repasa los ejemplos; `paciencia 12`, cuántas aguanta sin mejorar.
- **El modelo** queda en `casas.lux`, y es un archivo de Luxion: sirve en páginas, servidores y exportado a JavaScript, sin internet.
- **La calificación** sale de ejemplos que apartó desde el principio y nunca vio. Si no aprendió nada útil, lo dice.
- **`entrenamientos/casas/`** tiene los registros y la última vuelta. Si se apaga la computadora, corre lo mismo y sigue donde iba. `--de-cero` empieza otra vez.

```
usar casas
texto adivinar_precio con 3, 120 y "centro"
```

La función se llama como la columna. Hasta 8 columnas, van en orden y por separado; con más, en una lista. Si adivina opciones, también hay `seguridad_…`, de 0 a 100: qué tan seguro *se siente*, que no es lo mismo que tener razón.

### Dibujar para que adivine

`trazo con 8` da lo que hay en el lienzo: recortado, centrado y en 8 por 8 cuadros, de 0 a 1. Con una carpeta de dibujos es `trazo con 12`; al terminar de entrenar te dice cuál. Mira `ejemplos/numeros`.
Fuera de `cada cuadro`, lo dibujado se queda. `vaciar $hoja` lo borra.

### Copias

| Se escribe | Hace falta |
|---|---|
| `respaldar en huggingface "tu_usuario/nombre"` | `luxion clave huggingface`, una sola vez |
| `respaldar en github "tu_usuario/repositorio"` | Tener `git` con tu sesión |
| `respaldar en carpeta "G:/Mi unidad/modelos"` | La carpeta. Así sirve con Google Drive, Dropbox o un USB |

- Guarda cada minuto y al final, y comprueba que llegó igual. Si no hay internet, el entrenamiento sigue.
- Si el lugar no existe, lo crea privado (en GitHub, si tienes `gh`). Nunca borra nada allá.
- En otra computadora, corre lo mismo: trae la copia y sigue.

## Hilos y esperar

```lux
funcion fib con n
  si n es menor que 2 => responder n
  responder fib(n - 1) + fib(n - 2)
fin

texto $dice "Listo"
boton "Calcular"
  poner "Pensando…" en $dice
  hilo cuenta
    responder fib(28)
  fin
  total = esperar cuenta
  poner "Salió {total}" en $dice
  esperar 2 segundos
  poner "¿Otra vez?" en $dice
fin
```

- `hilo` echa a andar un trabajo aparte, en otro núcleo si el navegador deja. `esperar` recoge lo que respondió.
- Mientras se espera, **todo lo demás sigue**: los botones, los otros eventos y las otras personas en el servidor.
- Un hilo trabaja con **copias** de tus variables. No las cambia ni toca la página: responde un valor.
- Si el hilo falla, el error sale al llegar a `esperar`.

Varias cosas a la vez, en un servidor. Sigue cuando acaba la última:

```lxp
compartir noticias
  al mismo tiempo
    clima = pedir "https://example.com/clima"
    titulares = pedir "https://example.com/titulares"
  fin
  responder [clima, titulares]
fin
```

**Dónde se puede esperar:** suelto en la página, en un botón, en un `al tocar`, en un `cada` y, en el servidor, en una función con `compartir`. También dentro de un `si` de esos bloques. Todavía no en una repetición, en una `funcion` ni en `intentar`.
Exportado a JavaScript también espera sin estorbar, pero las cuentas pesadas van en el mismo núcleo.

## El servidor

Va en un archivo `.lxp`. Aquí, `servidor.lxp`:

```lxp
lista nombres
recordar nombres

compartir saludar con nombre
  si nombre es "" => error "Falta tu nombre"
  añadir a nombres el valor nombre
  responder "Hola {nombre}, eres el número " + largo de nombres
fin

ruta get "/hola/:quien"
  responder "Hola {quien}"
fin
```

Y la página lo llama como si fuera suyo:

```
usar servidor
entrada $nombre "Tu nombre"
texto $t "-"
boton "Saludar"
  poner saludar con $nombre en $t
fin
```

- Solo lo que dice `compartir` se puede llamar desde la página. Todo lo demás se queda en el servidor.
- **Cualquiera puede llamar lo compartido con los datos que quiera.** Revisa quién es dentro de la función, como en `ejemplos/tareas`.
- Para compartir datos en vivo, mira más abajo.
- `ruta` es para lo que no es Luxion. El cuerpo JSON llega en `cuerpo`: `titulo de cuerpo`.
- Para claves: `cifrar(clave)`, `coincide(clave, cifrada)` y `llave()`, que da un pase al azar.

### Datos en vivo

En el servidor:

```lxp
compartir lista mensajes
compartir variable visitas = 0
recordar mensajes

compartir mandar con texto
  añadir a mensajes el valor texto
fin
```

Y en la página ya existe `mensajes`:

```
usar servidor
caja
  alto 300
  para cada m en mensajes
    texto m
  fin
fin
```

- Cuando cambia en el servidor, cambia en **todas las pantallas abiertas**.
- La página solo la puede leer. Para cambiarla, llama a una función del servidor.
- **Todos los que abran la página ven todo lo que hay ahí**: no pongas claves ni datos privados.
- Se manda completa en cada cambio, así que no dejes que crezca sin fin. `ejemplos/chat` guarda los últimos 200.
- Una `caja` con `alto` se desliza por dentro, y se queda abajo si ya estabas abajo.

## Compartir entre archivos

`comun.lux`:

```lux
compartir doble con n
  responder n * 2
fin
compartir tarjeta con quien
  caja
    texto quien
  fin
fin
```

Y desde cualquier página o servidor:

```
usar comun
decir doble con 4
lado a lado
  tarjeta con "Ana"
  tarjeta con "Beto"
fin
```

- Igual que en el servidor, solo sale lo que dice `compartir`. Lo demás no choca con tus nombres.
- Si la función dibuja, dibuja donde la llamas.
- Un archivo que se usa desde otro solo define: funciones, fichas y variables. No puede hacer cosas al cargarse.

### Paquetes

`luxion instalar tarjetas` y luego `usar tarjetas`. Se guardan en `paquetes/`, con un candado que anota la huella de cada uno: si alguien cambia el archivo, no compila. Los paquetes son puro Luxion: no corren nada al instalarse, ni pueden leer secretos, pedir a internet desde el servidor o guardar datos.

Para hacer uno: una carpeta con `mi_paquete.lux` y un `proyecto.lxc` con `nombre`, `version`, `descripcion` y `licencia`. `luxion empacar` corre sus pruebas y lo junta.

### Pedir a otros servicios

```lxp
ficha Pregunta con texto

compartir clima con ciudad
  r = pedir "https://ejemplo.com/clima?ciudad={ciudad}"
  responder grados de r
fin

compartir preguntar con que
  responder pedir "https://ejemplo.com/api" con Pregunta(que) usando secreto("MI_CLAVE")
fin
```

- Con datos los manda como JSON; sin datos, solo pide. La respuesta JSON llega como listas y fichas.
- `usando` manda la clave como `Authorization: Bearer`. `secreto` la lee de una variable de entorno: **nunca escribas la clave en el código.**
- Solo funciona en servidores, y usa el `curl` del sistema. Mientras espera, ese servidor no atiende a nadie más.
- Si lo que metes en la dirección viene de una persona, revísalo antes.

## Pruebas

```lux
funcion doble con n
  responder n * 2
fin
probar "doble"
  comprobar doble con 4 es 8
fin
```

`luxion probar archivo.lux` las corre. Cada una empieza con el programa recién abierto. Sirven para funciones y datos, no para lo que se ve en la página.

## Puente a Rust

`lpm-puente "rust" calculos` deja usar las funciones `pub fn` con números de `calculos.rs`. Mira `ejemplos/puente`.

## Temperatura

En `proyecto.lxc`: `lux.temperature.value = 0`. Va de 0 (se para y sugiere) a 1 (adivina y tira los dados).
Nunca adivina `compartir`, `ruta`, `usar`, `recordar`, `quitar` ni los puentes. Para crear o exportar tiene que ser 0: usa `luxion congelar`.
