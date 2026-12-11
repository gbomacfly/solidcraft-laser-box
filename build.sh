#!/bin/bash
# Builds both packages: laser-box (German) and laser-box-en (English), and zips them into dist/.
# Check and test afterwards:
#   solidcraft-cli plugin check laser-box && solidcraft-cli plugin test laser-box --require-cases
#   solidcraft-cli plugin check laser-box-en && solidcraft-cli plugin test laser-box-en --require-cases
set -euo pipefail
cd "$(dirname "$0")"
python3 gen_manifest.py all
(cd laser-box-src && cargo build --release --lib --target wasm32-unknown-unknown)
(cd laser-box-src && cargo build --release --lib --target wasm32-unknown-unknown --features en --target-dir target-en)
wasm-tools component new laser-box-src/target/wasm32-unknown-unknown/release/laser_box.wasm -o laser-box/laser-box.wasm
wasm-tools component new laser-box-src/target-en/wasm32-unknown-unknown/release/laser_box.wasm -o laser-box-en/laser-box.wasm
rm -rf laser-box-en/icons laser-box-en/pictures
cp -r laser-box/icons laser-box/pictures laser-box-en/
mkdir -p dist && rm -f dist/laser-box.zip dist/laser-box-en.zip
(cd laser-box && zip -qr ../dist/laser-box.zip plugin.json laser-box.wasm icons pictures)
(cd laser-box-en && zip -qr ../dist/laser-box-en.zip plugin.json laser-box.wasm icons pictures)
echo "done: dist/laser-box.zip (Deutsch), dist/laser-box-en.zip (English)"
