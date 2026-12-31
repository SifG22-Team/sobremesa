//! Los juegos que hay y lo que cambia de uno a otro en la pantalla.

use nucleo::partida::Reglas;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Juego {
    Solitario,
    Spider,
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

pub(crate) const MODOS: [Modo; 5] = [
    Modo { titulo: "De una en una", clave: "robar 1" },
    Modo { titulo: "De tres en tres", clave: "robar 3" },
    Modo { titulo: "Un palo", clave: "spider 1" },
    Modo { titulo: "Dos palos", clave: "spider 2" },
    Modo { titulo: "Cuatro palos", clave: "spider 4" },
];

/// Qué modo es, por su sitio en `MODOS`.
pub(crate) fn modo(reglas: Reglas) -> usize {
    match reglas {
        Reglas::Solitario { robar: 1, .. } => 0,
        Reglas::Solitario { .. } => 1,
        Reglas::Spider { palos: 1 } => 2,
        Reglas::Spider { palos: 2 } => 3,
        Reglas::Spider { .. } => 4,
    }
}

impl Juego {
    pub const TODOS: [Juego; 2] = [Juego::Solitario, Juego::Spider];

    pub fn de(reglas: Reglas) -> Self {
        match reglas {
            Reglas::Solitario { .. } => Juego::Solitario,
            Reglas::Spider { .. } => Juego::Spider,
        }
    }

    pub fn nombre(self) -> &'static str {
        ["Solitario", "Spider"][self as usize]
    }

    /// Dónde se guarda su partida a medias.
    pub(crate) fn archivo(self) -> &'static str {
        ["partida.txt", "spider.txt"][self as usize]
    }

    /// Con qué nombre se guardan sus días ganados.
    pub(crate) fn clave_de_dias(self) -> &'static str {
        ["días", "días spider"][self as usize]
    }

    /// Sus modos, dentro de `MODOS`.
    pub(crate) fn modos(self) -> std::ops::Range<usize> {
        [0..2, 2..5][self as usize].clone()
    }

    pub(crate) fn medidas(self) -> Medidas {
        match self {
            Juego::Solitario => Medidas {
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
        }
    }
}
