#!/bin/sh
# Vuelve a crear la página de prueba con el compilador actual
set -e
(cd motor && cargo build --release)
cp motor/target/wasm32-unknown-unknown/release/motor.wasm src/motor.wasm
(cd motor && cargo build --release --features datos)
cp motor/target/wasm32-unknown-unknown/release/motor.wasm src/motor_datos.wasm
gzip -9nk -f src/motor.wasm src/motor_datos.wasm
cargo build --release --target wasm32-unknown-unknown --lib
(printf '// El compilador de Luxion en WebAssembly, en base64\nconst MOTOR="'; base64 -w0 target/wasm32-unknown-unknown/release/luxion.wasm; printf '";\n// El motor que acompaña a cada programa, el estilo y el puente fijo\nconst MOTOR_LUX="'; base64 -w0 src/motor.wasm; printf '";\nconst MOTOR_DATOS="'; base64 -w0 src/motor_datos.wasm; printf '";\nconst ESTILO=`'; cat src/pagina.css; printf '`;\n'; cat src/hilo.js src/juego.js src/puente.js; cat web/servidor.js) > web/motor.js
# el tutorial usa el mismo compilador
gzip -9nc web/motor.js > aprende/motor.js.gz
node aprende/arma.mjs
