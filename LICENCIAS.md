# Licencias de lo que usa Sobremesa

El código, las mesas, los dorsos, los tableros y las piezas en tres dimensiones, el icono, los símbolos de los palos y los sonidos (fabricados por el propio programa) son de SifG22 y se pueden usar con licencia MIT o Apache 2.0, a elegir.
También son propios los rivales del Ajedrez, las Damas y el Backgammon. La pequeña red neuronal del Backgammon aprendió jugando contra sí misma (`nucleo/examples/entrena_backgammon.rs`), sin partidas ni datos de nadie.
No hay código del Solitario de Microsoft, ni dibujos ni sonidos suyos. Lo único de Microsoft es `windows-sys`, la biblioteca libre con la que cualquier programa habla con Windows.

| Qué | Autor | Licencia |
|---|---|---|
| [Baraja inglesa](https://commons.wikimedia.org/wiki/File:English_pattern_playing_cards_deck.svg) (las sotas, reinas y reyes; teñidas y sin las esquinas) | Dmitry Fomin | CC0 1.0 (dominio público) |
| [Fichas de Mahjong](https://github.com/FluffyStuff/riichi-mahjong-tiles) (los caracteres, los vientos y los dragones rojo y verde, con otros colores. Los círculos, los bambúes, el dragón blanco, las flores y las estaciones son propios) | FluffyStuff | CC0 1.0 (dominio público) |
| [Figtree](https://github.com/erikdkennedy/figtree) (la letra, sin cambios) | © 2022 The Figtree Project Authors | SIL OFL 1.1 (`app/recursos/Figtree-OFL.txt`) |
| [DM Serif Display](https://github.com/googlefonts/dm-fonts) (los números de las cartas, sin cambios) | © 2014-2018 Adobe, © 2019 Google LLC | SIL OFL 1.1 (`app/recursos/DMSerifDisplay-OFL.txt`) |
| [cpal](https://github.com/RustAudio/cpal) (llevar el sonido al altavoz) | Los autores de cpal | Apache 2.0 |
| [wgpu](https://github.com/gfx-rs/wgpu) (hablar con la tarjeta gráfica) | Los autores de gfx-rs | MIT o Apache 2.0 |
| [winit](https://github.com/rust-windowing/winit) (la ventana) | Los autores de winit | Apache 2.0 |
| [resvg](https://github.com/linebender/resvg) (pintar las cartas) | Los autores de resvg | MIT o Apache 2.0 |
| [ttf-parser](https://github.com/harfbuzz/ttf-parser) (leer la letra) | Yevhenii Reizner y otros | MIT o Apache 2.0 |
| [bytemuck](https://github.com/Lokathor/bytemuck), [pollster](https://github.com/zesterer/pollster) | Lokathor; Joshua Barretto | Zlib, MIT o Apache 2.0; MIT o Apache 2.0 |
| [time](https://github.com/time-rs/time) (la fecha de hoy, para la partida del día) | Jacob Pratt y otros | MIT o Apache 2.0 |
| [windows-sys](https://github.com/microsoft/windows-rs) (los nombres de las funciones de Windows, para la barra propia) | Microsoft | MIT o Apache 2.0 |
| [sha2](https://github.com/RustCrypto/hashes) (comprobar las descargas) | RustCrypto | MIT o Apache 2.0 |
| [Inno Setup](https://jrsoftware.org/isinfo.php) (solo el instalador de Windows) | Jordan Russell y Martijn Laan | Licencia de Inno Setup, de uso libre |
| [embed-resource](https://github.com/nabijaczleweli/rust-embed-resource) (poner el icono en el archivo al compilar; no va dentro del juego) | наб | MIT |

La lista completa sale con `cargo tree -e normal --prefix none --format "{p} {l}"`.

**Mirado y descartado:** [microsoft/solitaire-wp](https://github.com/microsoft/solitaire-wp). Su licencia solo deja usarlo con dispositivos
Microsoft Mobile y no permite que sea lo principal de un programa nuevo. No se ha leído ni copiado su código.
