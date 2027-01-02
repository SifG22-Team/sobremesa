#!/bin/sh
# Escribe la entrada del menú de aplicaciones de Linux: entrada-de-menu.sh <dónde está el programa>
cat <<FIN
[Desktop Entry]
Type=Application
Name=Sobremesa
GenericName=Juegos de mesa
Comment=Once juegos de mesa, con cristal y luz
Comment[en]=Eleven tabletop games, made of glass and light
Exec="$1"
Icon=sobremesa
Categories=Game;CardGame;BoardGame;
Keywords=solitario;solitaire;klondike;spider;cartas;cards;buscaminas;corazones;picas;mahjong;ajedrez;chess;damas;checkers;backgammon;tintero;
StartupWMClass=sobremesa
FIN
