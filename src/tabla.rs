//! LA tabla. Cada concepto de Luxion, con sus frases en español e inglés.
//! El parser, las sugerencias, la traducción y `explicar` salen todos de aquí:
//! para cambiar cómo se dice algo, se cambia una línea y ya.
//!
//! Huecos: {v} variable  {f} nombre  {e} valor  {i} $elemento  {c} color  {m} medida
//!         {n} lista de nombres  {t} texto  {k} número  {w} palabra  {s} otra instrucción
//! [palabra] es opcional. En las explicaciones, [trozo {x}] sale solo si hay {x}.

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum B { No, Si, /** elementos: abren bloque si lo de abajo tiene sangría */ Sangria, /** sino, capturar… */ Rama, Fin }

pub struct Frase {
    pub id: &'static str,
    pub b: B,
    pub f: [&'static [&'static str]; 2],
    pub x: [&'static str; 2],
}

macro_rules! tabla { ($($id:literal $b:ident [$($es:literal),*] [$($en:literal),*] $xe:literal $xi:literal;)*) => {
    pub static TABLA: &[Frase] = &[$(Frase { id: $id, b: B::$b, f: [&[$($es),*], &[$($en),*]], x: [$xe, $xi] }),*];
} }

tabla! {
// ── valores ──
"nuevocampo" No ["cambiar {f} de {v} a {e}", "N ( {f} de {v} = {e} )", "fijar nuevo valor de {f} de {v} a {e}"] ["change {f} of {v} to {e}", "N ( {f} of {v} = {e} )", "fix new value of {f} of {v} to {e}"]
  "En {v}, cambia {f}: ahora vale {e}." "In {v}, changes {f}: it is now {e}.";
"quitar" No ["quitar de {v} el valor {e}"] ["remove from {v} the value {e}"]
  "Quita {e} de {v}." "Removes {e} from {v}.";
"nuevo" No ["cambiar {v} a {e}", "N ( {v} = {e} )", "N ( {e} = {v} )", "fijar nuevo valor de {v} a {e}"] ["change {v} to {e}", "N ( {v} = {e} )", "N ( {e} = {v} )", "fix new value of {v} to {e}"]
  "Cambia {v}: ahora vale {e}." "Changes {v}: it is now {e}.";
"variable" No ["variable {v} = {e}", "variable {v} {e}", "variable {v}", "var {v} = {e}"] ["variable {v} = {e}", "variable {v} {e}", "variable {v}", "var {v} = {e}"]
  "Crea la variable {v}[ con el valor {e}]. Esta sí puede cambiar." "Creates the variable {v}[ with the value {e}]. This one can change.";
"lista" No ["lista {v} = {e}", "lista {v} {e}", "lista {v}"] ["list {v} = {e}", "list {v} {e}", "list {v}"]
  "Crea la lista {v}[ con {e}]." "Creates the list {v}[ with {e}].";
"fijo" No ["{v} = {e}", "fijar {v} a {e}"] ["{v} = {e}", "fix {v} to {e}"]
  "Crea {v} con el valor {e}. Queda fijo." "Creates {v} with the value {e}. It stays fixed.";
"suma" No ["{e} = {v}"] ["{e} = {v}"]
  "Calcula {e} y guarda el resultado en {v}. Queda fijo." "Computes {e} and stores the result in {v}. It stays fixed.";
"agregar" No ["añadir a {v} el valor {e}", "agregar {e} a {v}"] ["add to {v} the value {e}", "add {e} to {v}"]
  "Le agrega {e} a {v}." "Adds {e} to {v}.";
"incrementar" No ["incrementar {v} en {e}", "incrementar {v}"] ["increment {v} by {e}", "increment {v}"]
  "Le suma a {v}[ {e}]." "Adds to {v}[ {e}].";
"decrementar" No ["decrementar {v} en {e}", "decrementar {v}"] ["decrement {v} by {e}", "decrement {v}"]
  "Le resta a {v}[ {e}]." "Subtracts from {v}[ {e}].";
"recordar" No ["recordar {v}"] ["remember {v}"]
  "Guarda {v} para que sobreviva al cerrar." "Keeps {v} so it survives closing.";
"ficha" No ["ficha {f} con {n}"] ["record {f} with {n}"]
  "Define la ficha {f}, con los datos {n}." "Defines the record {f}, with fields {n}.";
// ── lo que se ve ──
"titulo" Sangria ["[crear] titulo {i} {e}", "[crear] titulo {e} {i}", "[crear] titulo {e}", "[crear] titulo {i}"] ["[create] title {i} {e}", "[create] title {e} {i}", "[create] title {e}", "[create] title {i}"]
  "Pone un título[ que dice {e}][, llamado {i}]." "Shows a title[ that says {e}][, named {i}].";
"texto" Sangria ["[crear] texto {i} {e}", "[crear] texto {e} {i}", "[crear] texto {e}", "[crear] texto {i}"] ["[create] text {i} {e}", "[create] text {e} {i}", "[create] text {e}", "[create] text {i}"]
  "Pone un texto[ que dice {e}][, llamado {i}]." "Shows a text[ that says {e}][, named {i}].";
"boton" Sangria ["[crear] boton {i} {e} => {s}", "[crear] boton {e} {i} => {s}", "[crear] boton {e} => {s}", "[crear] boton {i} {e}", "[crear] boton {e} {i}", "[crear] boton {e}", "[crear] boton {i}"] ["[create] button {i} {e} => {s}", "[create] button {e} {i} => {s}", "[create] button {e} => {s}", "[create] button {i} {e}", "[create] button {e} {i}", "[create] button {e}", "[create] button {i}"]
  "Pone un botón[ que dice {e}][, llamado {i}]." "Shows a button[ that says {e}][, named {i}].";
"entrada" Sangria ["[crear] entrada {i} {e}", "[crear] entrada {i}", "[crear] input {i} {e}", "[crear] input {i}"] ["[create] input {i} {e}", "[create] input {i}"]
  "Pone un campo para escribir, llamado {i}[, con la pista {e}]." "Shows a field to type in, named {i}[, with the hint {e}].";
"imagen" Sangria ["[crear] imagen {i} {e}", "[crear] imagen {e}"] ["[create] image {i} {e}", "[create] image {e}"]
  "Pone la imagen {e}[, llamada {i}]." "Shows the image {e}[, named {i}].";
"caja" Sangria ["[crear] caja {i}", "[crear] caja", "[crear] contenedor {i}"] ["[create] box {i}", "[create] box", "[create] container {i}"]
  "Pone una caja para agrupar cosas[, llamada {i}]." "Shows a box to group things[, named {i}].";
"fila" Sangria ["lado a lado {i}", "lado a lado"] ["side by side {i}", "side by side"]
  "Acomoda esto lado a lado[, en {i}]:" "Places this side by side[, in {i}]:";
"rejilla" Sangria ["en rejilla {i}", "en rejilla"] ["in a grid {i}", "in a grid"]
  "Acomoda esto en rejilla[, en {i}]:" "Places this in a grid[, in {i}]:";
"tema" No ["tema {w} con {c}", "tema {w}"] ["theme {w} with {c}", "theme {w}"]
  "Usa el tema {w}[, con {c} de color principal]." "Uses the {w} theme[, with {c} as the main color].";
"foto" Sangria ["[crear] foto {i} {e}", "[crear] foto {i}"] ["[create] photo {i} {e}", "[create] photo {i}"]
  "Pone un botón para elegir una foto, llamado {i}[, que dice {e}]." "Shows a button to choose a photo, named {i}[, that says {e}].";
"lienzo" Sangria ["[crear] lienzo {i} {p} por {q}"] ["[create] canvas {i} {p} by {q}"]
  "Pone un lienzo para dibujar, llamado {i}, de {p} por {q}." "Shows a canvas to draw on, named {i}, {p} by {q}.";
"engpu" Si ["en gpu"] ["on gpu"] "La GPU decide el color de cada punto:" "The GPU decides the color of each point:";
"circulo" No ["dibujar circulo en {p} , {q} radio {r} color {c}", "dibujar circulo en {p} , {q} radio {r}"] ["draw circle at {p} , {q} radius {r} color {c}", "draw circle at {p} , {q} radius {r}"]
  "Dibuja un círculo en {p}, {q}, de radio {r}[ y color {c}]." "Draws a circle at {p}, {q}, with radius {r}[ and color {c}].";
"rect" No ["dibujar caja en {p} , {q} tamaño {r} por {h} color {c}", "dibujar caja en {p} , {q} tamaño {r} por {h}"] ["draw box at {p} , {q} size {r} by {h} color {c}", "draw box at {p} , {q} size {r} by {h}"]
  "Dibuja una caja en {p}, {q}, de {r} por {h}[ y color {c}]." "Draws a box at {p}, {q}, {r} by {h}[ in {c}].";
"linea" No ["dibujar linea desde {p} , {q} hasta {r} , {h} grueso {e} color {c}", "dibujar linea desde {p} , {q} hasta {r} , {h} grueso {e}", "dibujar linea desde {p} , {q} hasta {r} , {h} color {c}", "dibujar linea desde {p} , {q} hasta {r} , {h}"] ["draw line from {p} , {q} to {r} , {h} width {e} color {c}", "draw line from {p} , {q} to {r} , {h} width {e}", "draw line from {p} , {q} to {r} , {h} color {c}", "draw line from {p} , {q} to {r} , {h}"]
  "Dibuja una línea de {p}, {q} a {r}, {h}[, de {e} de grueso][, color {c}]." "Draws a line from {p}, {q} to {r}, {h}[, {e} wide][, in {c}].";
"letras" No ["dibujar texto {e} en {p} , {q} tamaño {r} color {c}", "dibujar texto {e} en {p} , {q} tamaño {r}", "dibujar texto {e} en {p} , {q}"] ["draw text {e} at {p} , {q} size {r} color {c}", "draw text {e} at {p} , {q} size {r}", "draw text {e} at {p} , {q}"]
  "Dibuja el texto {e} centrado en {p}, {q}[, de tamaño {r}][ y color {c}]." "Draws the text {e} centered at {p}, {q}[, size {r}][ in {c}].";
"dibujo" No ["dibujar imagen {e} en {p} , {q} tamaño {r} por {h}"] ["draw image {e} at {p} , {q} size {r} by {h}"]
  "Dibuja la imagen {e} en {p}, {q}, de {r} por {h}." "Draws the image {e} at {p}, {q}, {r} by {h}.";
"cuadro" Si ["cada cuadro"] ["every frame"] "En cada cuadro, unas 60 veces por segundo:" "On every frame, about 60 times per second:";
"hilo" Si ["hilo {v}"] ["thread {v}"] "Trabaja aparte, en el hilo {v}:" "Works on the side, in thread {v}:";
"juntos" Si ["al mismo tiempo"] ["at the same time"] "Hace todo esto a la vez, y sigue cuando acaba lo último:" "Does all of this at once, and goes on when the last one ends:";
"pausa" No ["esperar {e} segundos", "esperar {e} segundo"] ["wait {e} seconds", "wait {e} second"] "Espera {e} segundos antes de seguir." "Waits {e} seconds before going on.";
"espera" No ["{v} = esperar {f}", "variable {v} = esperar {f}", "esperar {f}"] ["{v} = wait for {f}", "variable {v} = wait for {f}", "wait for {f}"]
  "Espera a que termine {f}[, y guarda en {v} lo que respondió]." "Waits for {f} to finish[, and stores its answer in {v}].";
"todos" No ["{v} = {e} en gpu con {f} => {p}"] ["{v} = {e} on gpu with {f} => {p}"]
  "Con cada valor {f} de {e}, la GPU calcula {p}, y todo queda en {v}." "For each value {f} of {e}, the GPU computes {p}, and it all goes in {v}.";
"mandar" No ["mandar {x}"] ["send {x}"] "Llama a {x} sin esperar la respuesta." "Calls {x} without waiting for the answer.";
"sonar" No ["sonar {e}"] ["play {e}"] "Hace sonar {e}." "Plays {e}.";
"poner" No ["poner {e} en {i}", "cambiar {i} a {e}"] ["put {e} in {i}", "change {i} to {e}"]
  "Escribe {e} en {i}." "Writes {e} in {i}.";
"mostrar" No ["mostrar {i}"] ["show {i}"] "Muestra {i}." "Shows {i}.";
"ocultar" No ["ocultar {i}"] ["hide {i}"] "Esconde {i}." "Hides {i}.";
"vaciar" No ["vaciar {i}"] ["clear {i}"] "Deja vacío {i}." "Empties {i}.";
"leer" No ["leer {i} => {v}"] ["read {i} => {v}"] "Toma lo escrito en {i} y lo guarda en {v}." "Takes what was typed in {i} and stores it in {v}.";
"decir" No ["decir {e}", "di {e}"] ["say {e}", "print {e}"] "Dice {e}." "Says {e}.";
"alerta" No ["alerta {e}"] ["alert {e}"] "Abre un aviso que dice {e}." "Opens a notice that says {e}.";
"ir" No ["ir a {w}", "navegar {t}"] ["go to {w}", "navigate {t}"] "Lleva a la página [{w}][{t}]." "Goes to the page [{w}][{t}].";
// ── estilo (dentro de un elemento, o apuntando a uno) ──
"fondo" No ["fondo de {c} a {g}", "fondo {c}", "fondo {i} a {c}", "color fondo {i} a {c}"] ["background from {c} to {g}", "background {c}", "background {i} to {c}"] "Color de fondo: {c}[, que se vuelve {g}][, para {i}]." "Background color: {c}[, turning into {g}][, for {i}].";
"color" No ["color {c}", "color {i} a {c}"] ["color {c}", "color {i} to {c}"] "Color del texto: {c}[, para {i}]." "Text color: {c}[, for {i}].";
"redondas" No ["esquinas redondas"] ["round corners"] "Esquinas redondas." "Round corners.";
"radio" No ["esquinas {m}"] ["corners {m}"] "Esquinas de {m}." "Corners of {m}.";
"ancho" No ["ancho {m}"] ["width {m}"] "Ancho: {m}." "Width: {m}.";
"alto" No ["alto {m}"] ["height {m}"] "Alto: {m}." "Height: {m}.";
"tamano" No ["tamaño {m}"] ["size {m}"] "Tamaño de letra: {m}." "Font size: {m}.";
"margen" No ["margen {m}"] ["margin {m}"] "Espacio por fuera: {m}." "Outer space: {m}.";
"relleno" No ["relleno {m}"] ["padding {m}"] "Espacio por dentro: {m}." "Inner space: {m}.";
"centrado" No ["centrado"] ["centered"] "Centrado." "Centered.";
"sombra" No ["sombra"] ["shadow"] "Con sombra." "With a shadow.";
"negrita" No ["negrita"] ["bold"] "En negritas." "In bold.";
// ── movimiento ──
"aparecer" No ["aparecer {i} en {e} segundos", "aparecer {i} en {e} segundo", "aparecer {i}"] ["fade in {i} in {e} seconds", "fade in {i} in {e} second", "fade in {i}"] "Hace aparecer {i}[ en {e} segundos]." "Fades {i} in[ in {e} seconds].";
"desaparecer" No ["desaparecer {i} en {e} segundos", "desaparecer {i} en {e} segundo", "desaparecer {i}"] ["fade out {i} in {e} seconds", "fade out {i} in {e} second", "fade out {i}"] "Hace desaparecer {i}[ en {e} segundos]." "Fades {i} out[ in {e} seconds].";
"derecha" No ["mover {i} {m} a la derecha", "mover {i} a la derecha"] ["move {i} {m} right", "move {i} right"] "Mueve {i} a la derecha[ {m}]." "Moves {i} right[ {m}].";
"izquierda" No ["mover {i} {m} a la izquierda", "mover {i} a la izquierda"] ["move {i} {m} left", "move {i} left"] "Mueve {i} a la izquierda[ {m}]." "Moves {i} left[ {m}].";
"arriba" No ["mover {i} {m} hacia arriba", "mover {i} hacia arriba"] ["move {i} {m} up", "move {i} up"] "Mueve {i} hacia arriba[ {m}]." "Moves {i} up[ {m}].";
"abajo" No ["mover {i} {m} hacia abajo", "mover {i} hacia abajo"] ["move {i} {m} down", "move {i} down"] "Mueve {i} hacia abajo[ {m}]." "Moves {i} down[ {m}].";
"girar" No ["girar {i}"] ["spin {i}"] "Hace girar {i}." "Spins {i}.";
"temblar" No ["temblar {i}"] ["shake {i}"] "Hace temblar {i}." "Shakes {i}.";
"latir" No ["latir {i}"] ["pulse {i}"] "Hace latir {i}." "Makes {i} pulse.";
// ── eventos ──
"tocar" Si ["al tocar {i} => {s}", "al tocar {i}", "al tocar {s}", "al tocar", "cuando click en {i} => {s}", "cuando click en {i}"] ["on tap {i} => {s}", "on tap {i}", "on tap {s}", "on tap", "when click on {i} => {s}", "when click on {i}"]
  "Cuando alguien toque[ {i}]:" "When someone taps[ {i}]:";
"escribir" Si ["al escribir en {i} => {s}", "al escribir en {i}", "al escribir {s}", "al escribir", "cuando tecla en {i} => {s}", "cuando tecla en {i}"] ["on typing in {i} => {s}", "on typing in {i}", "on typing {s}", "on typing", "when key on {i} => {s}", "when key on {i}"]
  "Cuando alguien escriba[ en {i}]:" "When someone types[ in {i}]:";
"cambio" Si ["al cambiar {i} => {s}", "al cambiar {i}", "al cambiar {s}", "al cambiar", "cuando cambio en {i} => {s}", "cuando cambio en {i}"] ["on change {i} => {s}", "on change {i}", "on change {s}", "on change", "when change on {i} => {s}", "when change on {i}"]
  "Cuando cambie[ {i}]:" "When[ {i}] changes:";
"pasar" Si ["al pasar por {i} => {s}", "al pasar por {i}", "al pasar {s}", "al pasar", "cuando hover en {i} => {s}", "cuando hover en {i}"] ["on hover {i} => {s}", "on hover {i}", "on hover {s}", "on hover", "when hover on {i} => {s}", "when hover on {i}"]
  "Cuando pasen por encima[ de {i}]:" "When someone hovers[ over {i}]:";
"enviar" Si ["al enviar {i} => {s}", "al enviar {i}", "al enviar {s}", "al enviar"] ["on submit {i} => {s}", "on submit {i}", "on submit {s}", "on submit"]
  "Cuando presionen Enter[ en {i}]:" "When someone presses Enter[ in {i}]:";
// ── decisiones y vueltas ──
"si" Si ["si {e} => {s}", "si {e}"] ["if {e} => {s}", "if {e}"] "Si {e}:" "If {e}:";
"sinosi" Rama ["sino si {e}"] ["else if {e}"] "Si no, pero {e}:" "Otherwise, if {e}:";
"sino" Rama ["sino"] ["else"] "Si no:" "Otherwise:";
"mientras" Si ["mientras {e}"] ["while {e}"] "Repite mientras {e}:" "Repeats while {e}:";
"repetir" Si ["repetir {e} veces"] ["repeat {e} times"] "Repite {e} veces:" "Repeats {e} times:";
"paracada" Si ["para cada {v} en {e}"] ["for each {v} in {e}"] "Con cada {v} de {e}:" "With each {v} in {e}:";
"intentar" Si ["intentar"] ["try"] "Intenta esto:" "Tries this:";
"capturar" Rama ["capturar {v}", "capturar"] ["catch {v}", "catch"] "Si falla[, y guarda el motivo en {v}]:" "If it fails[, storing the reason in {v}]:";
"finalmente" Rama ["finalmente"] ["finally"] "Y pase lo que pase:" "And no matter what:";
"romper" No ["romper"] ["break"] "Deja de repetir." "Stops repeating.";
"continuar" No ["continuar"] ["continue"] "Salta a la siguiente vuelta." "Skips to the next round.";
"fin" Fin ["fin"] ["end"] "" "";
// ── funciones y servidor ──
"viva" No ["compartir lista {v} = {e}", "compartir lista {v}", "compartir variable {v} = {e}", "compartir variable {v} {e}"] ["share list {v} = {e}", "share list {v}", "share variable {v} = {e}", "share variable {v} {e}"]
  "Crea {v}[ con {e}]. Todas las páginas abiertas la ven cambiar en vivo." "Creates {v}[ with {e}]. Every open page sees it change live.";
"compartir" Si ["compartir {f} con {n}", "compartir {f}"] ["share {f} with {n}", "share {f}"]
  "Define {f}[, que recibe {n}]. Las páginas pueden llamarla:" "Defines {f}[, which receives {n}]. Pages can call it:";
"funcion" Si ["funcion {f} con {n}", "funcion {f} ( {n} )", "funcion {f} ( )", "funcion {f}"] ["function {f} with {n}", "function {f} ( {n} )", "function {f} ( )", "function {f}"]
  "Define {f}[, que recibe {n}]:" "Defines {f}[, which receives {n}]:";
"responder" No ["responder {e} {k}", "responder {e}", "retornar {e}", "responder"] ["respond {e} {k}", "respond {e}", "return {e}", "respond"]
  "Responde[ {e}][, con estado {k}]." "Responds[ {e}][, with status {k}].";
"error" No ["error {e} {k}", "error {e}"] ["error {e} {k}", "error {e}"] "Responde con el error {e}[, con estado {k}]." "Responds with the error {e}[, with status {k}].";
"ruta" Si ["ruta {w} {t} => {s}", "ruta {w} {t}"] ["route {w} {t} => {s}", "route {w} {t}"] "Cuando pidan {w} {t} desde fuera:" "When {w} {t} is requested from outside:";
"segundos" Si ["cada {e} segundos", "cada {e} segundo"] ["every {e} seconds", "every {e} second"] "Cada {e} segundos:" "Every {e} seconds:";
"minutos" Si ["cada {e} minutos"] ["every {e} minutes"] "Cada {e} minutos:" "Every {e} minutes:";
"horas" Si ["cada {e} horas"] ["every {e} hours"] "Cada {e} horas:" "Every {e} hours:";
"usar" No ["usar {f}"] ["use {f}"] "Conecta esta página con {f}." "Connects this page to {f}.";
"puente" No ["lpm-puente {t} {f}"] ["lpm-bridge {t} {f}"] "Conecta con {f}, escrito en {t}." "Connects to {f}, written in {t}.";
"probar" Si ["probar {t}"] ["test {t}"] "Prueba {t}:" "Test {t}:";
"comprobar" No ["comprobar {e}"] ["check {e}"] "Comprueba que {e}." "Checks that {e}.";
"entrenar" Si ["entrenar {t} con {e} para adivinar {p}"] ["train {t} with {e} to guess {p}"]
  "Entrena el modelo {t} con {e}, para que adivine {p}:" "Trains the model {t} with {e}, to guess {p}:";
"vueltas" No ["vueltas {e}"] ["rounds {e}"] "Repasa los ejemplos hasta {e} veces." "Goes over the examples up to {e} times.";
"neuronas" No ["neuronas {e}"] ["neurons {e}"] "Usa {e} neuronas." "Uses {e} neurons.";
"paciencia" No ["paciencia {e}"] ["patience {e}"] "Para si pasa {e} vueltas sin mejorar." "Stops after {e} rounds without improving.";
"respaldar" No ["respaldar en {w} {e}"] ["back up to {w} {e}"] "Guarda copias en {w}, en {e}." "Keeps copies on {w}, at {e}.";
"llamar" No ["{x}"] ["{x}"] "Ejecuta {x}." "Runs {x}.";
}

pub const COLORES: [(&str, &str); 14] = [("rojo", "red"), ("azul", "blue"), ("verde", "green"), ("amarillo", "yellow"), ("naranja", "orange"), ("morado", "purple"), ("rosa", "pink"),
    ("negro", "black"), ("blanco", "white"), ("gris", "gray"), ("cafe", "brown"), ("celeste", "skyblue"), ("dorado", "gold"), ("turquesa", "turquoise")];

pub const ELEMENTOS: [&str; 10] = ["titulo", "texto", "boton", "entrada", "imagen", "caja", "fila", "rejilla", "foto", "lienzo"];
pub const DIBUJOS: [&str; 5] = ["circulo", "rect", "linea", "letras", "dibujo"];
/// Estos solo agrupan: lo de adentro se dibuja ahí mismo.
pub const GRUPOS: [&str; 3] = ["caja", "fila", "rejilla"];
pub const MUEVE: [&str; 9] = ["aparecer", "desaparecer", "derecha", "izquierda", "arriba", "abajo", "girar", "temblar", "latir"];
/// Los colores de Luxion no son los de 1998. En el orden de COLORES.
const TINTES: [&str; 14] = ["#dc2626", "#2563eb", "#15803d", "#facc15", "#ea580c", "#7c3aed", "#db2777", "#111111", "#ffffff", "#6b7280", "#7c4a2d", "#38bdf8", "#c9971c", "#0d9488"];
pub fn tinte(n: &str) -> String { COLORES.iter().position(|c| c.0 == n || c.1 == n).map_or(n.into(), |i| TINTES[i].into()) }
/// (español, inglés, variables). a: principal, f: fondo, t: texto, s: superficie, b: borde
pub const TEMAS: [(&str, &str, &str); 5] = [
    ("claro", "light", "color-scheme:light;--f:#fbfbfa;--t:#1b1c1f;--s:#fff;--b:#dedfe3"),
    ("oscuro", "dark", "color-scheme:dark;--f:#131417;--t:#f1f1ef;--s:#1e2025;--b:#363941"),
    ("papel", "paper", "color-scheme:light;--f:#f4ecdc;--t:#33291d;--s:#fbf6ea;--b:#d5c6a8;--a:#8a3b1e;--r:3px;--l:Georgia,'Times New Roman',serif"),
    ("neon", "neon", "color-scheme:dark;--f:#0a0612;--t:#e9fdff;--s:#150c24;--b:#5b2a91;--a:#ff2d95;--r:4px;--l:ui-monospace,Menlo,Consolas,monospace;--g:0 0 18px var(--a)"),
    ("dulce", "candy", "color-scheme:light;--f:#ffe3ee;--t:#4a1431;--s:#fff6fa;--b:#ffb3d0;--a:#d81b72;--r:22px")];
pub fn tema(n: &str) -> Option<&'static str> { TEMAS.iter().find(|t| t.0 == n || t.1 == n).map(|t| t.2) }
pub const ESTILOS: [&str; 12] = ["centrado", "sombra", "negrita", "fondo", "color", "redondas", "radio", "ancho", "alto", "tamano", "margen", "relleno"];
/// Esto no lo adivina la fiebre a ninguna temperatura.
pub const DELICADO: [&str; 7] = ["viva", "quitar", "compartir", "ruta", "puente", "usar", "recordar"];

/// Funciones que ya vienen, solo en el servidor: (español, inglés, cuántos datos recibe)
pub const PROPIAS: [(&str, &str, usize); 4] = [("cifrar", "encrypt", 1), ("coincide", "matches", 2), ("llave", "key", 0), ("secreto", "secret", 1)];
/// Y estas en cualquier lado. El orden es su número en el motor.
pub const GENERALES: [(&str, &str, usize); 17] = [("separar", "split", 2), ("unir", "join", 2), ("reemplazar", "replace", 3), ("azar", "random", 2), ("elegir", "pick", 1),
    ("redondear", "round", 2), ("ahora", "now", 0), ("posicion", "position", 2), ("parte", "slice", 3), ("elemento", "item", 2),
    ("chocan", "collide", 2), ("producto", "product", 2), ("dedo", "finger", 0), ("paso", "step", 0), ("tecla", "key_down", 1), ("matriz", "matrix", 2), ("trazo", "sketch", 1)];
/// Paquetes que vienen con Luxion: su Rust ya está compilado aquí dentro.
pub const OFICIALES: [&str; 2] = ["ai2train", "upload2notlost"];
pub const RECETA: [&str; 4] = ["vueltas", "neuronas", "paciencia", "respaldar"];
pub fn general(n: &str) -> Option<usize> { GENERALES.iter().position(|p| p.0 == n || p.1 == n) }
pub fn propia(n: &str) -> Option<usize> { PROPIAS.iter().position(|p| p.0 == n || p.1 == n) }

pub fn frase(id: &str) -> &'static Frase { TABLA.iter().find(|f| f.id == id).unwrap() }

/// Para el editor: [palabras de control, órdenes, dentro de expresiones, colores], en JSON.
pub fn palabras() -> String {
    let (mut control, mut orden, mut medio) = (std::collections::BTreeSet::new(), std::collections::BTreeSet::new(), std::collections::BTreeSet::new());
    for f in TABLA { for l in f.f { for p in l {
        let ctl = matches!(f.b, B::Si | B::Rama | B::Fin) || ["usar", "puente", "responder", "error", "romper", "continuar", "recordar"].contains(&f.id);
        for (i, w) in p.split(' ').map(|w| w.trim_matches(['[', ']'])).filter(|w| w.len() > 1 && w.chars().all(|c| c.is_alphabetic() || c == '-')).enumerate() {
            if i > 0 && ["de", "a", "en", "con", "to", "of", "in", "with", "el", "la", "the", "valor", "value", "on"].contains(&w) { medio.insert(w); } else if ctl { control.insert(w); } else { orden.insert(w); }
        }
    } } }
    medio.extend(["es", "is", "no", "not", "y", "and", "o", "or", "mayor", "menor", "igual", "que", "greater", "less", "than", "equal", "contiene", "contains", "verdadero", "falso", "true", "false", "pedir", "request", "usando", "using"]);
    let j = |v: &mut dyn Iterator<Item = &str>| format!("[{}]", v.map(|w| format!("\"{w}\"")).collect::<Vec<_>>().join(","));
    format!("[{},{},{},{}]", j(&mut control.into_iter()), j(&mut orden.into_iter()), j(&mut medio.into_iter()), j(&mut COLORES.iter().flat_map(|c| [c.0, c.1])))
}
