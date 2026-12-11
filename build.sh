#!/bin/bash
# Baut die Wasm-Komponente, schreibt plugin.json und packt dist/laser-box.zip.
# Prüfen und testen danach mit:
#   solidcraft-cli plugin check laser-box
#   solidcraft-cli plugin test laser-box --require-cases
set -euo pipefail
cd "$(dirname "$0")"
(cd laser-box-src && cargo build --release --lib --target wasm32-unknown-unknown)
wasm-tools component new laser-box-src/target/wasm32-unknown-unknown/release/laser_box.wasm -o laser-box/laser-box.wasm
python3 gen_manifest.py
mkdir -p dist && rm -f dist/laser-box.zip
(cd laser-box && zip -qr ../dist/laser-box.zip plugin.json laser-box.wasm icons pictures)
echo "fertig: dist/laser-box.zip"
