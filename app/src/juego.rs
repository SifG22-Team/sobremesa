//! Los juegos que hay y lo que cambia de uno a otro en la pantalla.

use nucleo::damas;
use nucleo::mahjong::Forma;
use nucleo::minas::Nivel;
use nucleo::partida::Reglas;
use nucleo::tintero;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Juego {
    Solitario,
    Spider,
    CartaBlanca,
    Buscaminas,
    Corazones,
    Picas,
    Mahjong,
    Ajedrez,
    Damas,
    Backgammon,
    Tintero,
}

/// Cómo se reparte la mesa, en centésimas de su ancho.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Medidas {
    pub ancho: f32,
    pub alto: f32,
    pub radio: f32,
    /// De una columna a la siguiente.
    pub paso: f32,
    pub fila_1: f32,
    pub fila_2: f32,
    /// Lo que asoma de cada carta en su columna.
    pub vista: f32,
    pub tapada: f32,
    /// Lo que se separan las del descarte o, en el Spider, los repartos que quedan.
    pub abanico: f32,
    pub columnas: usize,
    /// En qué columna empiezan las bases.
    pub bases: usize,
}

impl Medidas {
    pub fn margen(&self) -> f32 {
        (100.0 - self.ancho - self.paso * (self.columnas - 1) as f32) / 2.0
    }
}

/// Una manera de jugar, con sus marcas.
pub(crate) struct Modo {
    pub titulo: &'static str,
    /// Con qué nombre se guarda.
    pub clave: &'static str,
}

pub(crate) const MODOS: [Modo; 38] = [
    Modo { titulo: "De una en una", clave: "robar 1" },
    Modo { titulo: "De tres en tres", clave: "robar 3" },
    Modo { titulo: "Un palo", clave: "spider 1" },
    Modo { titulo: "Dos palos", clave: "spider 2" },
    Modo { titulo: "Cuatro palos", clave: "spider 4" },
    Modo { titulo: "Todas las partidas", clave: "carta blanca" },
    Modo { titulo: "Fácil", clave: "minas 1" },
    Modo { titulo: "Medio", clave: "minas 2" },
    Modo { titulo: "Difícil", clave: "minas 3" },
    Modo { titulo: "Rivales tranquilos", clave: "corazones 1" },
    Modo { titulo: "Rivales listos", clave: "corazones 2" },
    Modo { titulo: "Rivales tranquilos", clave: "picas 1" },
    Modo { titulo: "Rivales listos", clave: "picas 2" },
    Modo { titulo: "Tortuga", clave: "torre 1" },
    Modo { titulo: "Dragón", clave: "torre 2" },
    Modo { titulo: "Zorro", clave: "torre 3" },
    Modo { titulo: "Castillo", clave: "torre 4" },
    Modo { titulo: "Barco", clave: "torre 5" },
    Modo { titulo: "Pulpo", clave: "torre 6" },
    Modo { titulo: "Principiante", clave: "ajedrez 1" },
    Modo { titulo: "Fácil", clave: "ajedrez 2" },
    Modo { titulo: "Normal", clave: "ajedrez 3" },
    Modo { titulo: "Difícil", clave: "ajedrez 4" },
    Modo { titulo: "Maestro", clave: "ajedrez 5" },
    Modo { titulo: "Españolas, fácil", clave: "damas 1" },
    Modo { titulo: "Españolas, normal", clave: "damas 2" },
    Modo { titulo: "Españolas, difícil", clave: "damas 3" },
    Modo { titulo: "Inglesas, fácil", clave: "damas inglesas 1" },
    Modo { titulo: "Inglesas, normal", clave: "damas inglesas 2" },
    Modo { titulo: "Inglesas, difícil", clave: "damas inglesas 3" },
    Modo { titulo: "Fácil", clave: "backgammon 1" },
    Modo { titulo: "Normal", clave: "backgammon 2" },
    Modo { titulo: "Difícil", clave: "backgammon 3" },
    Modo { titulo: "Tranquilo", clave: "tintero 1" },
    Modo { titulo: "Suelto", clave: "tintero 2" },
    Modo { titulo: "Ágil", clave: "tintero 3" },
    Modo { titulo: "Rápido", clave: "tintero 4" },
    Modo { titulo: "Vértigo", clave: "tintero 5" },
];

/// Qué modo es, por su sitio en `MODOS`.
pub(crate) fn modo(reglas: Reglas) -> usize {
    match reglas {
        Reglas::Solitario { robar: 1, .. } => 0,
        Reglas::Solitario { .. } => 1,
        Reglas::Spider { palos: 1 } => 2,
        Reglas::Spider { palos: 2 } => 3,
        Reglas::Spider { .. } => 4,
        Reglas::CartaBlanca => 5,
    }
}

/// Los hechos a medida no se cuentan en ningún sitio.
pub(crate) fn modo_de_minas(nivel: Nivel) -> usize {
    6 + nivel.puesto().unwrap_or(0)
}

pub(crate) fn modo_de_bazas(corazones: bool, listos: bool) -> usize {
    (if corazones { 9 } else { 11 }) + usize::from(listos)
}

pub(crate) fn modo_de_mahjong(forma: Forma) -> usize {
    13 + forma as usize
}

/// Las partidas entre dos personas, de nivel 0, no se cuentan en ningún sitio.
pub(crate) fn modo_de_ajedrez(nivel: u8) -> usize {
    19 + nivel.max(1) as usize - 1
}

pub(crate) fn modo_de_damas(reglas: damas::Reglas, nivel: u8) -> usize {
    24 + reglas as usize * damas::NIVELES as usize + nivel as usize - 1
}

pub(crate) fn modo_de_backgammon(nivel: u8) -> usize {
    30 + nivel as usize - 1
}

pub(crate) fn modo_de_tintero(nivel: tintero::Nivel) -> usize {
    33 + nivel as usize
}

impl Juego {
    pub const TODOS: [Juego; 11] = [
        Juego::Solitario,
        Juego::Spider,
        Juego::CartaBlanca,
        Juego::Buscaminas,
        Juego::Corazones,
        Juego::Picas,
        Juego::Mahjong,
        Juego::Ajedrez,
        Juego::Damas,
        Juego::Backgammon,
        Juego::Tintero,
    ];

    pub fn de(reglas: Reglas) -> Self {
        match reglas {
            Reglas::Solitario { .. } => Juego::Solitario,
            Reglas::Spider { .. } => Juego::Spider,
            Reglas::CartaBlanca => Juego::CartaBlanca,
        }
    }

    pub fn nombre(self) -> &'static str {
        [
            "Solitario",
            "Spider",
            "Carta blanca",
            "Buscaminas",
            "Corazones",
            "Picas",
            "Mahjong",
            "Ajedrez",
            "Damas",
            "Backgammon",
            "Tintero",
        ][self as usize]
    }

    /// Con su artículo, para decir de qué juego es algo.
    pub(crate) fn del(self) -> String {
        let articulo = ["del", "del", "de la", "del", "de", "de", "del", "del", "de las", "del", "del"][self as usize];
        format!("{articulo} {}", self.nombre())
    }

    /// «al Solitario», «a la Carta blanca».
    pub(crate) fn al(self) -> String {
        let articulo = ["al", "al", "a la", "al", "a", "a", "al", "al", "a las", "al", "al"][self as usize];
        format!("{articulo} {}", self.nombre())
    }

    /// En pocas palabras, para quien no lo conozca.
    pub(crate) fn lema(self) -> &'static str {
        [
            "Siete columnas y cuatro bases",
            "Dos barajas y ocho escaleras",
            "Todo a la vista y cuatro huecos",
            "Números, banderas y nada de suerte",
            "Que los puntos se los lleve otro",
            "Por parejas: se pide y se cumple",
            "Una torre de fichas, de dos en dos",
            "Dieciséis piezas y un rey que cuidar",
            "En diagonal, y si se puede, se come",
            "Dos dados y una carrera hasta casa",
            "Bolas de colores y rayas de tinta",
        ][self as usize]
    }

    pub(crate) fn con_cartas(self) -> bool {
        !matches!(self, Juego::Buscaminas | Juego::Mahjong | Juego::Tintero) && !self.en_tres()
    }

    /// Los de tablero en tres dimensiones, contra el ordenador.
    pub fn en_tres(self) -> bool {
        matches!(self, Juego::Ajedrez | Juego::Damas | Juego::Backgammon)
    }

    /// Cómo se llama lo que se cuenta al acabar.
    pub(crate) fn unidades(self) -> (&'static str, &'static str) {
        match self {
            Juego::Buscaminas => ("clic", "clics"),
            Juego::Corazones | Juego::Picas => ("mano", "manos"),
            Juego::Mahjong => ("pareja", "parejas"),
            Juego::Backgammon => ("turno", "turnos"),
            Juego::Tintero => ("bola", "bolas"),
            _ => ("jugada", "jugadas"),
        }
    }

    pub(crate) fn con_puntos(self) -> bool {
        matches!(self, Juego::Solitario | Juego::Spider | Juego::Mahjong | Juego::Tintero)
    }

    /// Dónde se guarda su partida a medias.
    pub(crate) fn archivo(self) -> &'static str {
        [
            "partida.txt",
            "spider.txt",
            "carta-blanca.txt",
            "buscaminas.txt",
            "corazones.txt",
            "picas.txt",
            "mahjong.txt",
            "ajedrez.txt",
            "damas.txt",
            "backgammon.txt",
            "tintero.txt",
        ][self as usize]
    }

    /// Con qué nombre se guardan sus días ganados.
    pub(crate) fn clave_de_dias(self) -> &'static str {
        [
            "días",
            "días spider",
            "días carta blanca",
            "días buscaminas",
            "días corazones",
            "días picas",
            "días mahjong",
            "días ajedrez",
            "días damas",
            "días backgammon",
            "días tintero",
        ][self as usize]
    }

    /// Sus modos, dentro de `MODOS`.
    pub(crate) fn modos(self) -> std::ops::Range<usize> {
        [0..2, 2..5, 5..6, 6..9, 9..11, 11..13, 13..19, 19..24, 24..30, 30..33, 33..38][self as usize].clone()
    }

    pub(crate) fn medidas(self) -> Medidas {
        match self {
            Juego::Spider => Medidas {
                ancho: 8.8,
                alto: 13.2,
                radio: 0.75,
                paso: 9.6,
                fila_1: 2.0,
                fila_2: 17.2,
                vista: 2.75,
                tapada: 1.05,
                abanico: 1.8,
                columnas: 10,
                bases: 2,
            },
            Juego::CartaBlanca => Medidas {
                ancho: 10.4,
                alto: 15.6,
                radio: 0.87,
                paso: 11.7,
                fila_1: 2.2,
                fila_2: 20.4,
                vista: 3.25,
                tapada: 1.35,
                abanico: 0.0,
                columnas: 8,
                bases: 4,
            },
            // Los que no van por columnas se quedan con las medidas del Solitario y no hay que volver a dibujarlas.
            _ => Medidas {
                ancho: 11.4,
                alto: 17.1,
                radio: 0.95,
                paso: 12.9,
                fila_1: 2.4,
                fila_2: 21.7,
                vista: 3.55,
                tapada: 1.35,
                abanico: 3.1,
                columnas: 7,
                bases: 3,
            },
        }
    }
}
