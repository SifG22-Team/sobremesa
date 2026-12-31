<div align="center">

<img src="docs/img/sobremesa.png" width="128" alt="Icono de Sobremesa: una pica de cristal esmeralda con el borde de oro">

# Sobremesa

**El Solitario y el Spider de siempre, con cristal y luz.<br>Windows, macOS y Linux.**

[Instalar](#instalar) &nbsp;·&nbsp; [Spider](#spider) &nbsp;·&nbsp; [Jugar](#jugar) &nbsp;·&nbsp; [Lo que conviene saber](#lo-que-conviene-saber) &nbsp;·&nbsp; [English](README.en.md)

<br>

<img src="docs/img/portada.webp" width="900" alt="Una partida de Solitario en la mesa verde: se reparten las cartas, una pista dice qué mover, se autocompleta y las cartas acaban botando">

</div>

Los dos juegos de cartas que venían con el ordenador, hechos otra vez desde cero: cartas que pesan, mesas que se iluminan y un final
que da gusto ver. Sin anuncios, sin cuenta y sin prisa.

## Spider

El juego nuevo de la 0.4. Dos barajas, diez columnas y ocho escaleras que completar, con **un palo**, **dos** o **los cuatro**.

<div align="center">
<img src="docs/img/spider-partida.webp" width="900" alt="Una partida de Spider en la mesa azul: se reparten las cartas en diez columnas, se completa una escalera que sube a su base carta a carta y al ganar las dos barajas giran en remolino">
<br><br>
<img src="docs/img/spider-pista-y-escalera.webp" width="900" alt="A la izquierda, una pista del Spider sobre la mesa roja: pon el 8 de tréboles sobre el 9 de tréboles; a la derecha, una escalera de tréboles subiendo a su base en la mesa Prisma">
</div>

## Qué tiene

- **Dos juegos en uno.** El Solitario (Klondike), robando de una en una o de tres en tres, y el Spider, con uno, dos o cuatro palos.
  Cambia de uno a otro cuando quieras: la partida que dejas te espera donde estaba.
- **Todas las partidas se pueden ganar.** Antes de repartir, el juego busca la forma de resolverla. Mientras juegas, un punto en la
  barra te dice si la tuya todavía tiene salida. En el Spider de cuatro palos, que es el difícil, alguna vez no lo ve claro y te lo dice.
- **Pistas que explican.** «Roba 3 veces: sale el 4 de diamantes y sube a su base.» La carta hace el camino para que lo veas, y puedes
  pedirle que la mueva ella. Si te has metido en un callejón, te dice cuántas jugadas hay que deshacer y te lleva hasta allí.
- **Autocompletar.** Con todo a la vista, termina la partida sola. Y si te rindes antes, puede acabarla el ordenador para que veas
  cómo se hacía; esa no cuenta.
- **Una partida nueva cada día** en cada juego, la misma para todos, con su calendario y tu racha.
- **Tus marcas** de cada manera de jugar: partidas ganadas, rachas, mejor tiempo, más puntos y menos jugadas.
- **Se guarda sola.** Cierra cuando quieras: al volver sigues donde estabas.
- **Se actualiza sola.** Baja la versión nueva, comprueba que está bien y se cambia al cerrar. Se puede quitar.
- **Tuya.** Sin cuenta y sin telemetría. Lo único que hace en internet es mirar en GitHub si hay una versión nueva.

<div align="center">
<img src="docs/img/spider.webp" width="900" alt="A la izquierda, una partida de Spider de cuatro palos con dos escaleras completas; a la derecha, el panel para elegir juego">
</div>

### Seis mesas y tres barajas

<div align="center">
<img src="docs/img/mesas.webp" width="900" alt="Las seis mesas: Tapete, Aurora, Caoba, Terciopelo, Mármol y Prisma">
</div>

Cada mesa trae su dorso, y la luz sigue al ratón. Las barajas son Clásica, Cristal y Grabado.

<div align="center">
<img src="docs/img/pista-y-aspecto.webp" width="900" alt="A la izquierda, una pista sobre la mesa de mármol; a la derecha, el panel para elegir mesa y baraja">
</div>

## Instalar

| | Descarga |
|---|---|
| **Windows** | [Instalador](https://github.com/SifG22-Team/sobremesa/releases/latest/download/Sobremesa-Setup.exe) · sin instalar: [Intel o AMD](https://github.com/SifG22-Team/sobremesa/releases/latest/download/sobremesa-windows-x64.exe), [ARM](https://github.com/SifG22-Team/sobremesa/releases/latest/download/sobremesa-windows-arm64.exe) |
| **Mac** | [Sobremesa.dmg](https://github.com/SifG22-Team/sobremesa/releases/latest/download/Sobremesa.dmg), para Apple silicon e Intel |
| **Linux** | Ubuntu, Mint y Debian: [Intel o AMD](https://github.com/SifG22-Team/sobremesa/releases/latest/download/sobremesa-linux-x64.deb), [ARM](https://github.com/SifG22-Team/sobremesa/releases/latest/download/sobremesa-linux-arm64.deb) · los demás, sin instalar: [Intel o AMD](https://github.com/SifG22-Team/sobremesa/releases/latest/download/sobremesa-linux-x64), [ARM](https://github.com/SifG22-Team/sobremesa/releases/latest/download/sobremesa-linux-arm64) |

- **Windows 10 u 11:** el instalador vale para todos y no pide administrador. La primera vez Windows avisa de que no conoce al autor,
  porque no está firmado: pulsa «Más información» y «Ejecutar de todas formas».
- **Mac con macOS 11 o posterior:** abre el disco, arrastra Sobremesa a Aplicaciones y ábrela desde allí. No está firmada con una
  cuenta de Apple, así que la primera vez hay que permitirla en Ajustes del Sistema → Privacidad y seguridad → «Abrir igualmente».
- **Linux:** abre el `.deb` con doble clic o instálalo con `sudo apt install ./sobremesa-linux-x64.deb`. Vale para Ubuntu 22.04,
  Debian 12 o más nuevos. En los demás, dale permiso al archivo suelto con `chmod +x sobremesa-linux-x64` y ábrelo.

A partir de ahí se actualiza sola. Con el `.deb` te avisa y eliges tú cuándo, porque el sistema tiene que pedirte la contraseña.

## Jugar

Arrastra las cartas o pulsa una para que vaya a su mejor sitio. En el Solitario, con el botón derecho suben a las bases todas las que
puedan. Para cambiar de juego, pulsa el icono de arriba a la izquierda o la tecla `J`.

| Tecla | | Tecla | |
|---|---|---|---|
| `Espacio` | robar o repartir | `N` | partida nueva |
| `H` | pista | `R` | repetir esta |
| `A` | autocompletar | `D` | la partida del día |
| `Ctrl` `Z` | deshacer | `E` | tus marcas |
| `Ctrl` `Y` | rehacer | `M` · `B` | cambiar de mesa · de baraja |
| `F1` | cómo se juega | `S` | sonido |
| `J` | cambiar de juego | `F11` | pantalla completa |
| `F10` | menús con el teclado | | |

En el Mac, deshacer es `⌘` `Z` y rehacer, `⇧` `⌘` `Z`.

En **Opciones** puedes robar de una en una o de tres en tres y elegir entre puntuación normal, de Las Vegas o ninguna. En el Spider se
eligen ahí los palos. Y en los dos, cuánto hace el juego por su cuenta.

## Lo que conviene saber

- **Está en español.** Otros idiomas, más adelante.
- **Necesita una tarjeta gráfica normal,** aunque sea la integrada: DirectX 12 en Windows, Metal en Mac y Vulkan en Linux. En Linux,
  el `.deb` instala lo que haga falta.
- **Una partida abandonada cuenta como perdida.** Antes te lo pregunta.
- **Tus marcas** están en `%APPDATA%\Sobremesa`, `~/Library/Application Support/Sobremesa` o `~/.config/sobremesa`. Son archivos de
  texto: cópialos y te las llevas a otro ordenador.

> **Versión 0.4.** Se hace y se prueba en Windows 11 ARM64. En macOS y Linux pasa las pruebas automáticas, que la abren y la usan de
> verdad, pero aún no la hemos jugado a diario. Si algo falla, [cuéntanoslo](../../issues).

## Cómo está hecha

En Rust, sin navegador dentro y sin motor de juegos. La mesa, el cristal y las cartas se pintan en la tarjeta gráfica con código
propio, y los sonidos no son grabaciones: se fabrican al arrancar.

| Carpeta | Qué hay |
|---|---|
| `nucleo` | las reglas de cada juego y los buscadores que resuelven las partidas, sin pantalla y sin depender de nada |
| `app/src/escena.rs` | la partida en pantalla: adónde va cada carta y qué hace el ratón |
| `app/src/juego.rs` | lo que cambia de un juego a otro: medidas, modos y dónde se guarda |
| `app/src/interfaz.rs` | la barra, los menús y los paneles |
| `app/src/pintor.rs` y los `.wgsl` | lo que se le manda a la tarjeta gráfica |
| `app/src/nueva.rs` | las actualizaciones |

### Compilarla

Con [Rust](https://rustup.rs) y unos minutos:

```console
$ git clone https://github.com/SifG22-Team/sobremesa
$ cd sobremesa
$ cargo run --release
```

En Linux hacen falta además `libasound2-dev` y `pkg-config`. `herramientas/instalar-linux.sh` la deja en el menú de aplicaciones y
`herramientas/empaquetar-mac.sh` crea la app del Mac.

```console
$ cargo test --workspace                                # las pruebas
$ cargo run --release --example captura -- carpeta      # fotos del juego sin abrir ventanas
$ cargo run --release -- --comprobar                    # prueba la ventana de verdad, sin enseñarla
```

Entre otras cosas, las pruebas ganan partidas enteras con el ratón, siguen las pistas hasta el final y miran que ningún texto se salga
ni se pise en seis tamaños de ventana.

## Licencia

[MIT](LICENSE-MIT) o [Apache 2.0](LICENSE-APACHE), la que prefieras. Las figuras de la baraja son de Dmitry Fomin, de dominio público.
Todo lo que viene de otros está en [LICENCIAS.md](LICENCIAS.md).

<div align="center"><br>Un juego de <a href="https://github.com/SifG22-Team">SifG22</a> · support@sifg.net</div>
