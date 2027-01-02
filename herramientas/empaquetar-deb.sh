#!/bin/sh
# Crea el paquete para Debian, Ubuntu y parecidos: empaquetar-deb.sh <programa> <salida.deb>
set -eu
cd "$(dirname "$0")/.."
programa=$1
salida=$2
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
raiz=$(mktemp -d)
trap 'rm -rf "$raiz"' EXIT
chmod 755 "$raiz"
install -Dm755 "$programa" "$raiz/usr/bin/sobremesa"
install -Dm644 app/recursos/marca/sobremesa.png "$raiz/usr/share/icons/hicolor/512x512/apps/sobremesa.png"
for archivo in LICENSE-MIT LICENSE-APACHE LICENCIAS.md app/recursos/Figtree-OFL.txt app/recursos/DMSerifDisplay-OFL.txt; do
  install -Dm644 "$archivo" "$raiz/usr/share/doc/sifg-sobremesa/$(basename "$archivo")"
done
mkdir -p "$raiz/usr/share/applications" "$raiz/DEBIAN"
sh herramientas/entrada-de-menu.sh /usr/bin/sobremesa > "$raiz/usr/share/applications/sobremesa.desktop"
cat > "$raiz/DEBIAN/control" <<FIN
Package: sifg-sobremesa
Version: $version
Architecture: $(dpkg --print-architecture)
Maintainer: SifG22 <support@sifg.net>
Installed-Size: $(du -sk "$raiz/usr" | cut -f1)
Depends: libc6 (>= 2.34), libgcc-s1, libasound2 | libasound2t64, libvulkan1, mesa-vulkan-drivers | vulkan-icd, libx11-6, libx11-xcb1, libxcursor1, libxi6, libxkbcommon0, libxkbcommon-x11-0
Recommends: curl, pkexec | policykit-1
Section: games
Priority: optional
Homepage: https://github.com/SifG22-Team/sobremesa
Description: Once juegos de mesa, con cristal y luz
 Solitario, Spider, Carta blanca, Buscaminas, Corazones, Picas, Mahjong, Ajedrez,
 Damas, Backgammon y Tintero, con pistas que explican la jugada y una guía que
 enseña a jugar a cada uno.
FIN
dpkg-deb --root-owner-group --build "$raiz" "$salida"
