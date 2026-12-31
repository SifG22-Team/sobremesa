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

/// Una carta en un byte: `palo * 13 + valor - 1`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Carta(u8);

impl Carta {
    /// `valor` va del 1 (as) al 13 (rey).
    pub fn new(valor: u8, palo: Palo) -> Self {
        assert!((1..=13).contains(&valor), "no hay cartas de valor {valor}");
        Carta(palo as u8 * 13 + valor - 1)
    }

    pub fn valor(self) -> u8 {
        self.0 % 13 + 1
    }

    pub fn palo(self) -> Palo {
        Palo::TODOS[(self.0 / 13) as usize]
    }

    pub fn roja(self) -> bool {
        self.palo().rojo()
    }

    /// Con su artículo: «el 7 de corazones», «la reina de picas».
    pub fn nombre(self) -> String {
        let valor = [
            "el as", "el 2", "el 3", "el 4", "el 5", "el 6", "el 7", "el 8", "el 9", "el 10", "la jota", "la reina",
            "el rey",
        ];
        format!("{} de {}", valor[self.valor() as usize - 1], self.palo().nombre())
    }

    /// Del 0 al 51, para usarla de índice.
    pub fn indice(self) -> usize {
        self.0 as usize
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

/// Azar propio (SplitMix64): el mismo número da siempre la misma partida, en cualquier ordenador.
pub struct Azar(u64);

impl Azar {
    pub fn new(semilla: u64) -> Self {
        Azar(semilla)
    }

    pub fn siguiente(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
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
}

/// Las 52 cartas mezcladas para la partida número `partida`.
pub fn mezclar(partida: u64) -> Vec<Carta> {
    let mut azar = Azar::new(partida);
    let mut cartas: Vec<Carta> = (0..52).map(Carta).collect();
    for i in (1..cartas.len()).rev() {
        cartas.swap(i, azar.hasta(i + 1));
    }
    cartas
}
