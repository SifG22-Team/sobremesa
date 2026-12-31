#!/bin/sh
# Instala lo compilado con «cargo build --release» en ~/.local, sin permisos de administrador.
set -eu
cd "$(dirname "$0")/.."
datos="${XDG_DATA_HOME:-$HOME/.local/share}"
install -Dm755 target/release/sobremesa "$HOME/.local/bin/sobremesa"
install -Dm644 app/recursos/marca/sobremesa.png "$datos/icons/hicolor/512x512/apps/sobremesa.png"
mkdir -p "$datos/applications"
sh herramientas/entrada-de-menu.sh "$HOME/.local/bin/sobremesa" > "$datos/applications/sobremesa.desktop"
echo "Lista. Está en el menú de aplicaciones, en Juegos."
