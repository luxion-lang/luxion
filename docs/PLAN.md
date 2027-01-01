# Plan de la Preview 2

| Etapa | Qué entra | |
|---|---|---|
| Prealpha 1 | `cambiar x a 7`, listas, textos, fechas, azar, `al enviar`, `pedir`, `luxion probar`, `luxion arreglar` | Hecha |
| Prealpha 2 | Diseño: `lado a lado`, temas, animaciones. Extensión de VS Code | Hecha |
| Prealpha 3 | LPM con índice en GitHub, y funciones compartidas entre páginas | Hecha |
| Prealpha 4 | Datos en vivo, `luxion qr-code`, sonido, subir imágenes, `luxion subir` (GitHub y Vercel) | Hecha |
| Prealpha 5 | GPU con WebGL2 para dibujar y calcular, `matriz`, juegos | Hecha |
| Prealpha 6 | Paquetes oficiales `ai2train` y `upload2notlost`, con su Rust ya compilado dentro de Luxion | Hecha |
| Al final | `luxion aprender`, con animaciones hechas en Luxion | Hecha |

**El examen:** un chat y un juego en vivo entre dos teléfonos abiertos con QR, con fondo de GPU y un paquete de LPM; y un modelo entrenado con `ai2train` que reconozca un número dibujado con el dedo.

**La dieta:** el compilador pesa menos de 3 MB y la página del contador menos de 15 KB.

**Para la Preview 3:** máquina del tiempo, fiebre por bloque, más puentes, exportar a Python.

## Para empezar la Preview 3

- **Bug:** si `total` ya existe, `total = esperar cuenta` sugiere `cambiar total a ""`, que borraría el valor. Debe sugerir `cambiar total a esperar cuenta`.
- **Falta:** `cambiar total a esperar cuenta` no se entiende. Mientras tanto: `r = esperar cuenta` y `cambiar total a r`.
- Revisar si pasa lo mismo con `hilo total`, cuando `total` ya existe.
