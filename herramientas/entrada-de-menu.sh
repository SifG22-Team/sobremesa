#!/bin/sh
# Escribe la entrada del menú de aplicaciones de Linux: entrada-de-menu.sh <dónde está el programa>
cat <<FIN
[Desktop Entry]
Type=Application
Name=Sobremesa
GenericName=Solitario
Comment=El Solitario y el Spider de siempre, con cristal y luz
Comment[en]=Classic solitaire, made of glass and light
Exec="$1"
Icon=sobremesa
Categories=Game;CardGame;
Keywords=solitario;solitaire;klondike;spider;cartas;cards;
StartupWMClass=sobremesa
FIN
