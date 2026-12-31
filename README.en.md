<div align="center">

<img src="docs/img/sobremesa.png" width="128" alt="Sobremesa icon: an emerald glass spade with a gold rim">

# Sobremesa

**The Solitaire and Spider you remember, made of glass and light.<br>Windows, macOS and Linux.**

[Install](#install) &nbsp;·&nbsp; [Spider](#spider) &nbsp;·&nbsp; [Play](#play) &nbsp;·&nbsp; [Good to know](#good-to-know) &nbsp;·&nbsp; [Español](README.md)

<br>

<img src="docs/img/portada.webp" width="900" alt="A game of Solitaire on the green table: cards are dealt, a hint says what to move, the game autocompletes and the cards bounce away">

</div>

The two card games that used to come with your computer, rebuilt from scratch: cards with weight, tables that light up and an ending
worth winning for. No ads, no account, no rush. *Sobremesa* is Spanish for the time you spend at the table after a meal, which is when
the cards come out.

## Spider

New in 0.4. Two decks, ten columns and eight runs to complete, with **one suit**, **two** or **all four**.

<div align="center">
<img src="docs/img/spider-partida.webp" width="900" alt="A game of Spider on the blue table: cards are dealt into ten columns, a finished run flies up card by card, and after the win both decks swirl around">
<br><br>
<img src="docs/img/spider-pista-y-escalera.webp" width="900" alt="Left, a Spider hint on the red table: put the 8 of clubs on the 9 of clubs; right, a run of clubs flying up on the Prism table">
</div>

## What's in it

- **Two games in one.** Solitaire (Klondike), drawing one card or three, and Spider, with one, two or four suits. Switch whenever you
  like: the game you leave waits exactly where it was.
- **Every deal can be won.** The game finds a solution before dealing. While you play, a dot in the top bar tells you whether yours
  still has a way out. In four-suit Spider, the hard one, it sometimes can't tell, and says so.
- **Hints that explain.** They say what to move and why, and the card shows you the way. If you've hit a dead end, it tells you how many
  moves to undo and takes you there.
- **Autocomplete.** Once everything is face up, it finishes the game for you. If you give up earlier, the computer can finish it so you
  can see how it was done; that one doesn't count.
- **A new deal every day** in each game, the same for everyone, with a calendar and your streak.
- **Your records** for each way of playing: wins, streaks, best time, highest score and fewest moves.
- **Saves itself.** Close it whenever you like and pick up where you left off.
- **Updates itself.** It downloads the new version, checks it, and switches over when you close it. You can turn this off.
- **Yours.** No account, no telemetry. The only thing it does online is check GitHub for a new version.

<div align="center">
<img src="docs/img/spider.webp" width="900" alt="Left, a four-suit Spider game with two finished runs; right, the panel to choose a game">
</div>

### Six tables, three decks

<div align="center">
<img src="docs/img/mesas.webp" width="900" alt="The six tables: green felt, aurora, mahogany, red velvet, black marble and prism">
</div>

Each table has its own card back, and the light follows your mouse.

<div align="center">
<img src="docs/img/pista-y-aspecto.webp" width="900" alt="Left, a hint on the marble table; right, the panel to choose table and deck">
</div>

## Install

| | Download |
|---|---|
| **Windows** | [Installer](https://github.com/SifG22-Team/sobremesa/releases/latest/download/Sobremesa-Setup.exe) · portable: [Intel or AMD](https://github.com/SifG22-Team/sobremesa/releases/latest/download/sobremesa-windows-x64.exe), [ARM](https://github.com/SifG22-Team/sobremesa/releases/latest/download/sobremesa-windows-arm64.exe) |
| **Mac** | [Sobremesa.dmg](https://github.com/SifG22-Team/sobremesa/releases/latest/download/Sobremesa.dmg), for Apple silicon and Intel |
| **Linux** | Ubuntu, Mint and Debian: [Intel or AMD](https://github.com/SifG22-Team/sobremesa/releases/latest/download/sobremesa-linux-x64.deb), [ARM](https://github.com/SifG22-Team/sobremesa/releases/latest/download/sobremesa-linux-arm64.deb) · others, portable: [Intel or AMD](https://github.com/SifG22-Team/sobremesa/releases/latest/download/sobremesa-linux-x64), [ARM](https://github.com/SifG22-Team/sobremesa/releases/latest/download/sobremesa-linux-arm64) |

- **Windows 10 or 11:** one installer for every PC, no administrator needed. The first time, Windows warns that it doesn't know the
  author because the app isn't signed: click “More info”, then “Run anyway”.
- **Mac, macOS 11 or later:** open the disk, drag Sobremesa to Applications and open it from there. It isn't signed with an Apple
  account, so the first time you have to allow it in System Settings → Privacy & Security → “Open Anyway”.
- **Linux:** double-click the `.deb` or run `sudo apt install ./sobremesa-linux-x64.deb`. It works on Ubuntu 22.04, Debian 12 or newer.
  Anywhere else, make the portable file executable with `chmod +x sobremesa-linux-x64` and open it.

From then on it updates itself. With the `.deb` it lets you know and you choose when, because the system has to ask for your password.

## Play

Drag the cards, or click one to send it to its best spot. In Solitaire, right-click sends every card that can go up to the foundations.
To switch games, click the icon at the top left or press `J`.

| Key | | Key | |
|---|---|---|---|
| `Space` | draw or deal | `N` | new game |
| `H` | hint | `R` | replay this one |
| `A` | autocomplete | `D` | game of the day |
| `Ctrl` `Z` | undo | `E` | your records |
| `Ctrl` `Y` | redo | `M` · `B` | change table · deck |
| `F1` | how to play | `S` | sound |
| `J` | switch games | `F11` | full screen |
| `F10` | menus from the keyboard | | |

On a Mac, undo is `⌘` `Z` and redo is `⇧` `⌘` `Z`.

Under **Opciones** (options) you can draw one card or three and pick standard, Vegas or no scoring; in Spider, that is where you choose
the suits. In both, you decide how much the game does on its own.

## Good to know

- **The game itself is in Spanish** for now.
- **It needs an ordinary graphics card,** integrated is fine: DirectX 12 on Windows, Metal on the Mac and Vulkan on Linux. The `.deb`
  installs whatever is missing.
- **An abandoned game counts as a loss.** It asks you first.
- **Your records** live in `%APPDATA%\Sobremesa`, `~/Library/Application Support/Sobremesa` or `~/.config/sobremesa`. They are plain
  text files: copy them to take them to another computer.

> **Version 0.4.** Built and tested on Windows 11 ARM64. On macOS and Linux it passes automated tests that open and use it for real, but
> we haven't played it there every day yet. If something breaks, [let us know](../../issues).

## Building it

With [Rust](https://rustup.rs) and a few minutes:

```console
$ git clone https://github.com/SifG22-Team/sobremesa
$ cd sobremesa
$ cargo run --release
```

On Linux you also need `libasound2-dev` and `pkg-config`. The code and its comments are in Spanish; the
[Spanish README](README.md#cómo-está-hecha) explains what is where.

## License

[MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), whichever you prefer. The court cards are by Dmitry Fomin, in the public domain.
Everything that comes from others is listed in [LICENCIAS.md](LICENCIAS.md).

<div align="center"><br>A game by <a href="https://github.com/SifG22-Team">SifG22</a> · support@sifg.net</div>
