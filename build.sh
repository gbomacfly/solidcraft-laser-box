#!/bin/bash
# Builds all four packages and zips them into dist/:
#   laser-box            boxes and the laser sheets in the design (German)
#   laser-box-en         the same in English
#   laser-box-export     File › Export › Laser-Platten (German)
#   laser-box-export-en  File › Export › Laser sheets (English)
# One code base; the Cargo features `en` (language) and `exporter` (export plugin) pick the variant.
# SolidCraft allows only one kind of entry per plugin, so the exporter is a package of its own.
# Check and test afterwards, for each package:
#   solidcraft-cli plugin check <package> && solidcraft-cli plugin test <package> --require-cases
set -euo pipefail
cd "$(dirname "$0")"
python3 gen_manifest.py all

build() { # <features> <target-dir> <package> <module>
    (cd laser-box-src && cargo build --release --lib --target wasm32-unknown-unknown --features "$1" --target-dir "$2")
    wasm-tools component new "laser-box-src/$2/wasm32-unknown-unknown/release/laser_box.wasm" -o "$3/$4"
}
build "" target laser-box laser-box.wasm
build "en" target-en laser-box-en laser-box.wasm
build "exporter" target-exp laser-box-export laser-box-export.wasm
build "exporter en" target-exp-en laser-box-export-en laser-box-export.wasm

# icon and pictures live once in laser-box/
for p in laser-box-en laser-box-export laser-box-export-en; do
    rm -rf "$p/icons" && cp -r laser-box/icons "$p/"
done
rm -rf laser-box-en/pictures && cp -r laser-box/pictures laser-box-en/

mkdir -p dist && rm -f dist/*.zip
for p in laser-box laser-box-en laser-box-export laser-box-export-en; do
    (cd "$p" && zip -qr "../dist/$p.zip" plugin.json ./*.wasm icons $( [ -d pictures ] && echo pictures ))
done
ls -la dist
