# Luxion 5.0.0-preview.2

Un lenguaje bilingüe para hacer páginas y servidores. Compila a WebAssembly con un compilador propio, en Rust.

```lux
variable cuenta = 0
texto "Vas en {cuenta}"
boton "Sumar"
  incrementar cuenta
fin
```

## Descargar

El programa para Windows y Linux, y la extensión de VS Code, están en [Releases](https://github.com/luxion-lang/luxion/releases).

El programa es un solo archivo: `luxion.exe` en Windows, `luxion` en Linux. No hay que instalar nada más.

¿Es tu primera vez? `luxion aprender` abre el tutorial: diez lecciones, y en la última haces un juego.

En `bin/` están `luxion.exe` (Windows) y `luxion` (Linux). No hay que instalar nada más.

```
luxion ejemplos/contador.lux
luxion ejemplos/tareas/pagina.lux
```

El segundo es una app de tareas con usuarios: una página y un servidor, con un solo comando.

| Comando | Qué hace |
|---|---|
| `luxion archivo.lux` | Lo corre, junto con los servidores que use |
| `luxion vivo archivo.lux` | Igual, y se actualiza solo cada vez que guardas |
| `luxion qr-code archivo.lux` | Lo abre en tu teléfono: escaneas el QR y se actualiza solo |
| `luxion subir archivo.lux` | Pone la página en internet, con GitHub y Vercel |
| `luxion crear web archivo.lux` | La página como `.html` que abre con doble clic |
| `luxion crear app archivo.lux` | Un programa con su propia ventana |
| `luxion crear servidor archivo.lux` | Un ejecutable que sirve el sitio |
| `luxion exportar js archivo.lux` | El proyecto en JavaScript, sin dependencias |
| `luxion entrena.lux` | Si tiene un bloque `entrenar`, entrena el modelo |
| `luxion clave huggingface` | Guarda tu clave para las copias, fuera del proyecto |
| `luxion probar archivo.lux` | Corre los bloques `probar` |
| `luxion arreglar archivo.lux` | Aplica las sugerencias; antes te enseña qué cambia |
| `luxion instalar tarjetas` | Agrega un paquete a `paquetes/`. También `buscar` y `desinstalar` |
| `luxion empacar carpeta` | Hace un paquete para compartir |
| `luxion revisar`, `explicar`, `congelar`, `traducir` | Ver errores, qué entendió, fijar la fiebre y cambiar de idioma |

**Para VS Code:** en Extensiones, menú de tres puntos, "Instalar desde VSIX", y elige `luxion-vscode.vsix`. Da colores, errores mientras escribes, arreglos con un clic, y explica cada línea al pasar el cursor. El botón de correr necesita la ruta de `luxion` en los ajustes.

La sintaxis completa está en [docs/SINTAXIS.md](docs/SINTAXIS.md).

## Lo que hay que saber

- **La ventana de la app** usa Edge, Chrome, Brave o Chromium si están instalados. Si no hay ninguno, abre el navegador normal.
- **El servidor** solo atiende a tu computadora. Con `--publico` atiende a otras, pero sin HTTPS: para internet, ponlo detrás de un proxy que lo tenga.
- **`qr-code`** abre un puerto a tu wifi, pero solo deja entrar a quien traiga el código. Va sin cifrar, así que no mandes secretos en un wifi ajeno.
- **`subir`** es para páginas sin servidor: Vercel no guarda archivos ni mantiene conexiones abiertas.
- **Lo recordado** se guarda en `servidor.datos`, junto al programa. Las apps lo guardan en la carpeta de datos del usuario.
- **Los paquetes** vienen de https://github.com/luxion-lang/paquetes.
- **Los puentes** solo son para Rust, y quien compila necesita tener Rust. Solo pasan números y verdadero/falso.
- **El código exportado** no dice la línea de un error ni detiene repeticiones infinitas.

- **El pong** (`ejemplos/pong`) está hecho para la red de tu casa: por internet se sentiría lento.
- **La GPU** calcula con 7 cifras, no con 15. Si el navegador no tiene GPU, las cuentas las hace el procesador y los fondos se quedan vacíos.

- **`ai2train`** es para tablas y dibujos chicos, y usa el procesador. No es para fotos, textos largos ni modelos de lenguaje.
- **`upload2notlost`** sube el modelo y los registros, nunca tus datos. Pero un modelo guarda rastros de lo que aprendió: si tus datos son privados, déjalo privado.

## Lo que falta

Puentes de C++, JS y Python; exportar a Python. El plan de la Preview 2 está en [docs/PLAN.md](docs/PLAN.md). En macOS nunca se ha compilado.

## Dónde está cada cosa

| Archivo | Trabajo |
|---|---|
| `src/tabla.rs` | **Todo el lenguaje:** cada frase en los dos idiomas y su explicación |
| `src/lexico.rs`, `expr.rs`, `parser.rs` | De texto a árbol |
| `src/fiebre.rs`, `revisar.rs` | Temperatura, sugerencias y errores |
| `src/generar.rs` | De árbol a WebAssembly, sin librerías |
| `src/gpu.rs`, `juego.js` | Lo que va en la GPU, y el lienzo, teclas y dedo |
| `src/exportar.rs`, `ayuda*.js` | De árbol a JavaScript |
| `src/servidor.rs`, `cifra.rs` | El servidor (usa `wasmi`, la única dependencia directa) |
| `src/librerias.rs`, `paquetes.rs` | `usar` otro archivo, y LPM |
| `src/proyecto.rs` | Junta páginas y servidores, y crea ejecutables |
| `entrenador/` | Lo que hay detrás de `ai2train`, en Rust y sin librerías |
| `src/entrenar.rs`, `respaldo.rs` | El bloque `entrenar`, y las copias de `upload2notlost` |
| `aprende/` | El tutorial: el guion, la página y sus animaciones, hechas en Luxion |
| `editor/vscode/` | La extensión. `node arma.js` saca la gramática de `tabla.rs` |
| `motor/` | Lo que acompaña al programa al correr: textos, listas, fichas y memoria |
| `src/puente.js` | Lo que conecta el WebAssembly con la página, igual para todos |

## Pruebas

`cargo test`, `python3 pruebas/web.py` (cada programa, en WebAssembly y exportado) `python3 pruebas/todo.py` (la app de tareas de principio a fin) `python3 pruebas/comandos.py`, `python3 pruebas/chat.py`, `python3 pruebas/juego.py`, `python3 pruebas/entrena.py`, `python3 pruebas/aprende.py`, `python3 pruebas/aprende_otras.py`, `python3 pruebas/hilos.py` y `python3 pruebas/paquetes.py`.
Para reportar un bug: el programa que falla en `pruebas/algo.lux` y lo que debería decir en `pruebas/algo.espera`.

## Licencia

Apache 2.0, de TecStudio. El texto está en `LICENSE`.
**Lo que hagas con Luxion es tuyo**, sin condiciones: el detalle está en `NOTICE`.

Luxion es un proyecto libre y gratuito. No tiene relación con KeyShot (antes Luxion), Luxeon ni otras empresas con nombre parecido.
