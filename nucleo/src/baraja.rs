//! La baraja francesa y cómo se mezcla.

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Palo {
    Picas,
    Corazones,
    Treboles,
    Diamantes,
}

impl Palo {
    pub const TODOS: [Palo; 4] = [Palo::Picas, Palo::Corazones, Palo::Treboles, Palo::Diamantes];

    pub fn nombre(self) -> &'static str {
        ["picas", "corazones", "tréboles", "diamantes"][self as usize]
    }

    pub fn rojo(self) -> bool {
        matches!(self, Palo::Corazones | Palo::Diamantes)
    }
}

/// Una carta de la mesa. En los juegos de dos barajas hay varias iguales: tienen la misma cara y distinto índice.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Carta {
    /// `palo * 13 + valor - 1`.
    cara: u8,
    indice: u8,
}

impl Carta {
    /// `valor` va del 1 (as) al 13 (rey).
    pub fn new(valor: u8, palo: Palo) -> Self {
        assert!((1..=13).contains(&valor), "no hay cartas de valor {valor}");
        let cara = palo as u8 * 13 + valor - 1;
        Carta { cara, indice: cara }
    }

    /// La misma carta, pero distinguible de otras iguales.
    pub(crate) fn con_indice(self, indice: u8) -> Self {
        Carta { indice, ..self }
    }

    pub fn valor(self) -> u8 {
        self.cara % 13 + 1
    }

    pub fn palo(self) -> Palo {
        Palo::TODOS[(self.cara / 13) as usize]
    }

    /// Qué dibujo lleva, del 0 al 51.
    pub fn cara(self) -> usize {
        self.cara as usize
    }

    pub fn roja(self) -> bool {
        self.palo().rojo()
    }

    /// Con su artículo: «el 7», «la reina».
    pub fn nombre_sin_palo(self) -> &'static str {
        let nombres = [
            "el as", "el 2", "el 3", "el 4", "el 5", "el 6", "el 7", "el 8", "el 9", "el 10", "la jota", "la reina",
            "el rey",
        ];
        nombres[self.valor() as usize - 1]
    }

    /// «El 7 de corazones», «la reina de picas».
    pub fn nombre(self) -> String {
        format!("{} de {}", self.nombre_sin_palo(), self.palo().nombre())
    }

    /// Un número distinto para cada carta de la mesa, seguidos desde el 0.
    pub fn indice(self) -> usize {
        self.indice as usize
    }

    /// Si se puede apoyar sobre `otra` en una columna: una menos y del otro color.
    pub fn apoya_en(self, otra: Carta) -> bool {
        self.valor() + 1 == otra.valor() && self.roja() != otra.roja()
    }
}

impl std::fmt::Debug for Carta {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let valor = ["A", "2", "3", "4", "5", "6", "7", "8", "9", "10", "J", "Q", "K"][self.valor() as usize - 1];
        write!(f, "{valor}{}", ['♠', '♥', '♣', '♦'][self.palo() as usize])
    }
}

/// Deja irreconocible un número, siempre igual.
pub(crate) fn revolver(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Azar propio (SplitMix64): el mismo número da siempre la misma partida, en cualquier ordenador.
pub struct Azar(u64);

impl Azar {
    pub fn new(semilla: u64) -> Self {
        Azar(semilla)
    }

    pub fn siguiente(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        revolver(self.0)
    }

    /// Un número de 0 a `n - 1`, sin favorecer a ninguno.
    pub fn hasta(&mut self, n: usize) -> usize {
        let n = n as u64;
        let tope = u64::MAX - u64::MAX % n;
        loop {
            let x = self.siguiente();
            if x < tope {
                return (x % n) as usize;
            }
        }
    }

    pub fn barajar<T>(&mut self, cosas: &mut [T]) {
        for i in (1..cosas.len()).rev() {
            cosas.swap(i, self.hasta(i + 1));
        }
    }
}

/// Las 52 cartas en orden, por palos.
pub fn baraja() -> Vec<Carta> {
    Palo::TODOS.into_iter().flat_map(|palo| (1..=13).map(move |valor| Carta::new(valor, palo))).collect()
}

/// Mezcla las cartas para la partida número `partida`.
pub fn mezclar(partida: u64, mut cartas: Vec<Carta>) -> Vec<Carta> {
    Azar::new(partida).barajar(&mut cartas);
    cartas
}
