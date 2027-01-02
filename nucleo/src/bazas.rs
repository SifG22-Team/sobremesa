//! Los juegos de bazas: Corazones y Picas. Cuatro jugadores, trece cartas cada uno, y cada uno solo sabe lo que ha visto.
//!
//! Los asientos van en el sentido en que se juega: 0 es el jugador, 1 está a su izquierda, 2 enfrente y 3 a su derecha.

use crate::baraja::{revolver, Azar, Carta, Palo};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Clase {
    /// Cada corazón es un punto y la reina de picas, trece. Gana quien menos tenga.
    Corazones,
    /// Por parejas: se apuesta cuántas bazas se harán. Las picas mandan.
    Picas,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fase {
    /// Se pasan tres cartas a quien está a tantos asientos.
    Pase(usize),
    Apuesta,
    Juego,
    /// Se ha acabado la mano y hay que repartir otra.
    Recuento,
    Fin,
}

/// Lo que puede hacer un jugador. Siempre es de quien tiene el turno.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Accion {
    Pasar([Carta; 3]),
    Apostar(u8),
    Jugar(Carta),
    OtraMano,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Baza {
    pub sale: usize,
    pub cartas: Vec<Carta>,
    pub gana: usize,
}

/// Por qué se aconseja algo.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Motivo {
    /// No se puede jugar otra cosa.
    Unica,
    /// La primera baza de Corazones: no caen puntos, así que se suelta la más alta.
    PrimeraBaza,
    /// Se sale con una baja para que se la lleve otro.
    SalirBaja,
    SalirAlta,
    /// Se sale de picas para que salga la reina.
    BuscarLaReina,
    /// Queda por debajo de la que va ganando.
    PorDebajo(Carta),
    /// No hay más remedio que llevársela, o no importa: se aprovecha para soltar una alta.
    Aprovechar,
    /// No se tiene el palo: se suelta la reina de picas, un corazón u otra que estorbe.
    SoltarReina,
    SoltarCorazon,
    SoltarAlta,
    /// Se sale con una que nadie puede superar.
    SalirSegura,
    SalirPica,
    /// Se gana la baza, o se intenta.
    Ganar,
    /// Se gana con una pica por no tener el palo.
    Fallar,
    /// Ya la gana la pareja.
    DeLaPareja(Carta),
    /// No se puede ganar: se tira la más baja.
    Perder,
    /// Quien ha apostado cero no quiere ninguna.
    NoQuiero,
    /// Ya están hechas las apostadas.
    YaEsta,
    Pase,
    Cuenta,
}

const CERO: i32 = 100;

/// Una partida entera, hasta que alguien llega a la meta.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Bazas {
    pub numero: u64,
    pub clase: Clase,
    /// A cuántos puntos se acaba.
    pub meta: i32,
    hechas: Vec<Accion>,
    segundos: u32,
    mano: usize,
    fase: Fase,
    manos: [Vec<Carta>; 4],
    pases: [Option<[Carta; 3]>; 4],
    apuestas: [Option<u8>; 4],
    sale: usize,
    baza: Vec<Carta>,
    ultima: Option<Baza>,
    /// Ya ha caído algún corazón o alguna pica, y se puede salir con ellas.
    rotos: bool,
    ganadas: [Vec<Carta>; 4],
    bazas: [u8; 4],
    /// Qué palos se sabe que no tiene cada uno.
    faltos: [[bool; 4]; 4],
    puntos: [i32; 4],
    /// Las bazas de más que lleva cada pareja. Con diez se pierden cien puntos.
    sobras: [i32; 2],
    historia: Vec<[i32; 4]>,
}

/// El as es la más alta: del 2 al 14.
pub fn rango(c: Carta) -> u8 {
    if c.valor() == 1 {
        14
    } else {
        c.valor()
    }
}

/// Las cartas por dentro: del 0 al 51, por palos y de la más baja a la más alta.
fn n(c: Carta) -> u8 {
    c.palo() as u8 * 13 + rango(c) - 2
}

fn carta(n: u8) -> Carta {
    let rango = n % 13 + 2;
    Carta::new(if rango == 14 { 1 } else { rango }, Palo::TODOS[(n / 13) as usize])
}

const REINA: u8 = 10;
const DOS_DE_TREBOLES: u8 = 26;
const fn del_palo(palo: u8) -> u64 {
    0x1fff << (palo * 13)
}
const PICAS: u8 = 0;
const CORAZONES: u8 = 1;
const CON_PUNTOS: u64 = del_palo(CORAZONES) | 1 << REINA;

fn penas(n: u8) -> i32 {
    match n {
        REINA => 13,
        _ if n / 13 == CORAZONES => 1,
        _ => 0,
    }
}

/// Recorre las cartas de un montón, de la más baja a la más alta de cada palo.
fn cartas(mut bits: u64) -> impl Iterator<Item = u8> {
    std::iter::from_fn(move || {
        (bits != 0).then(|| {
            let n = bits.trailing_zeros() as u8;
            bits &= bits - 1;
            n
        })
    })
}

fn mas_baja(bits: u64) -> Option<u8> {
    cartas(bits).min_by_key(|n| n % 13)
}

fn mas_alta(bits: u64) -> Option<u8> {
    cartas(bits).max_by_key(|n| n % 13)
}

/// Una mano a medias en números, para poder jugarla miles de veces.
#[derive(Clone, Copy)]
struct Ensayo {
    clase: Clase,
    manos: [u64; 4],
    baza: [u8; 4],
    en_mesa: usize,
    sale: usize,
    rotos: bool,
    primera: bool,
    penas: [i32; 4],
    bazas: [i32; 4],
    apuestas: [i32; 4],
    /// Lo que ya ha salido, para saber qué es lo más alto que queda.
    vistas: u64,
}

impl Ensayo {
    fn turno(&self) -> usize {
        (self.sale + self.en_mesa) % 4
    }

    /// La que va ganando y quién la ha puesto.
    fn gana(&self) -> Option<(u8, usize)> {
        let palo = *self.baza[..self.en_mesa].first()? / 13;
        let fuerza = |n: u8| match n / 13 {
            p if p == palo && !(self.clase == Clase::Picas && p == PICAS) => 20 + n % 13,
            PICAS if self.clase == Clase::Picas => 40 + n % 13,
            _ => n % 13,
        };
        let i = (0..self.en_mesa).max_by_key(|&i| fuerza(self.baza[i]))?;
        Some((self.baza[i], (self.sale + i) % 4))
    }

    fn validas(&self) -> u64 {
        let mano = self.manos[self.turno()];
        let triunfo = if self.clase == Clase::Picas { PICAS } else { CORAZONES };
        if self.en_mesa == 0 {
            if self.clase == Clase::Corazones && self.primera {
                return mano & 1 << DOS_DE_TREBOLES;
            }
            let otras = mano & !del_palo(triunfo);
            return if self.rotos || otras == 0 { mano } else { otras };
        }
        let palo = mano & del_palo(self.baza[0] / 13);
        if palo != 0 {
            return palo;
        }
        let limpias = mano & !CON_PUNTOS;
        // En la primera baza no se pueden soltar puntos, salvo que no haya otra cosa.
        if self.clase == Clase::Corazones && self.primera && limpias != 0 {
            limpias
        } else {
            mano
        }
    }

    fn jugar(&mut self, c: u8) {
        let j = self.turno();
        self.manos[j] &= !(1 << c);
        self.vistas |= 1 << c;
        self.baza[self.en_mesa] = c;
        self.en_mesa += 1;
        self.rotos |= c / 13 == if self.clase == Clase::Picas { PICAS } else { CORAZONES };
        if self.en_mesa == 4 {
            let (_, gana) = self.gana().expect("hay cuatro cartas");
            self.penas[gana] += self.baza.iter().map(|c| penas(*c)).sum::<i32>();
            self.bazas[gana] += 1;
            (self.sale, self.en_mesa, self.primera) = (gana, 0, false);
        }
    }

    /// Lo que haría cualquiera sin pensar mucho. Con algo de azar, para no jugar siempre igual.
    fn a_ojo(&self, azar: &mut Azar) -> u8 {
        let validas = self.validas();
        if validas.count_ones() == 1 {
            return validas.trailing_zeros() as u8;
        }
        if azar.hasta(12) == 0 {
            return cartas(validas).nth(azar.hasta(validas.count_ones() as usize)).expect("hay alguna");
        }
        match self.clase {
            Clase::Corazones => self.a_ojo_corazones(validas, azar),
            Clase::Picas => self.a_ojo_picas(validas, azar),
        }
    }

    fn a_ojo_corazones(&self, validas: u64, azar: &mut Azar) -> u8 {
        let reina_fuera = self.vistas & 1 << REINA == 0;
        let Some((gana, _)) = self.gana() else {
            // Salir con la más baja de un palo cualquiera, sin abrir picas altas mientras ande la reina por ahí.
            let altas_de_picas = if reina_fuera { 0b111 << REINA } else { 0 };
            let buenas = if validas & !altas_de_picas != 0 { validas & !altas_de_picas } else { validas };
            let desde = azar.hasta(4) as u8;
            let bajas = (0..4).filter_map(|p| mas_baja(buenas & del_palo((p + desde) % 4)));
            return bajas.min_by_key(|n| n % 13).expect("hay alguna");
        };
        let palo = self.baza[0] / 13;
        if validas & del_palo(palo) == 0 {
            // Se suelta lo que más estorba.
            if validas & 1 << REINA != 0 {
                return REINA;
            }
            let altas_de_picas = validas & if reina_fuera { 0b11 << (REINA + 1) } else { 0 };
            let corazones = validas & del_palo(CORAZONES);
            return mas_alta(altas_de_picas).or(mas_alta(corazones)).or(mas_alta(validas)).expect("hay alguna");
        }
        let debajo = validas & ((1 << gana) - 1);
        let ultimo = self.en_mesa == 3;
        let puntos: i32 = self.baza[..self.en_mesa].iter().map(|c| penas(*c)).sum();
        let sin_reina = if validas & !(1 << REINA) != 0 { validas & !(1 << REINA) } else { validas };
        if debajo & 1 << REINA != 0 {
            return REINA;
        }
        if ultimo && puntos == 0 || self.primera {
            return mas_alta(sin_reina).expect("hay alguna");
        }
        mas_alta(debajo)
            .unwrap_or_else(|| if ultimo { mas_alta(sin_reina) } else { mas_baja(sin_reina) }.expect("hay alguna"))
    }

    fn a_ojo_picas(&self, validas: u64, azar: &mut Azar) -> u8 {
        let j = self.turno();
        let pareja = (j + 2) % 4;
        let baja = mas_baja(validas).expect("hay alguna");
        let no_quiere = self.apuestas[j] == 0 && self.bazas[j] == 0;
        let faltan = self.apuestas[j] + self.apuestas[pareja] - self.bazas[j] - self.bazas[pareja];
        let Some((gana, quien)) = self.gana() else {
            if no_quiere || faltan <= 0 {
                return baja;
            }
            // Las que nadie puede superar, y si no, la más baja de algún palo.
            let maestra = cartas(validas & !del_palo(PICAS)).find(|n| {
                let encima = del_palo(n / 13) & !((1 << (n + 1)) - 1);
                encima & !self.vistas & !self.manos[j] == 0
            });
            let desde = azar.hasta(4) as u8;
            let otra = (0..4).filter_map(|p| mas_baja(validas & del_palo((p + desde) % 4)));
            return maestra.or(otra.min_by_key(|n| n % 13)).unwrap_or(baja);
        };
        let ganan = cartas(validas).filter(|&n| {
            let mut otra = *self;
            otra.baza[otra.en_mesa] = n;
            otra.en_mesa += 1;
            otra.gana().is_some_and(|(c, _)| c == n)
        });
        let ganan = ganan.fold(0u64, |bits, n| bits | 1 << n);
        let pierden = validas & !ganan;
        if no_quiere || faltan <= 0 {
            return mas_alta(pierden).unwrap_or(baja);
        }
        let ultimo = self.en_mesa == 3;
        let de_la_pareja = quien == pareja && (ultimo || gana % 13 > 9 || gana / 13 == PICAS);
        if ganan == 0 || de_la_pareja && self.apuestas[pareja] != 0 {
            return mas_baja(pierden).unwrap_or(baja);
        }
        // El último gana con lo justo; los demás, con lo mejor que tengan.
        let triunfa = ganan & del_palo(self.baza[0] / 13) == 0;
        if ultimo || triunfa { mas_baja(ganan) } else { mas_alta(ganan) }.unwrap_or(baja)
    }

    fn acabar(&mut self, azar: &mut Azar) {
        while self.manos.iter().any(|m| *m != 0) || self.en_mesa > 0 {
            let c = self.a_ojo(azar);
            self.jugar(c);
        }
    }

    /// Lo bien que le ha ido a un jugador.
    fn vale(&self, j: usize) -> i32 {
        match self.clase {
            Clase::Corazones => {
                let p = penas_de_la_mano(self.penas);
                p.iter().sum::<i32>() - 4 * p[j]
            }
            Clase::Picas => {
                let de = |a: usize| {
                    let b = a + 2;
                    let (gana, sobran) = tantos([self.apuestas[a], self.apuestas[b]], [self.bazas[a], self.bazas[b]]);
                    // Cada diez de sobra quitan cien, así que cada una cuesta casi diez.
                    gana - sobran * 7
                };
                let (a, b) = (de(0), de(1));
                if j.is_multiple_of(2) {
                    a - b
                } else {
                    b - a
                }
            }
        }
    }
}

/// Quien se lleva los veintiséis puntos no se apunta ninguno, y los demás se apuntan todos.
fn penas_de_la_mano(penas: [i32; 4]) -> [i32; 4] {
    match penas.iter().position(|p| *p == 26) {
        Some(j) => std::array::from_fn(|i| if i == j { 0 } else { 26 }),
        None => penas,
    }
}

/// Lo que gana una pareja con esas apuestas y esas bazas, y las que le sobran.
fn tantos(apuestas: [i32; 2], bazas: [i32; 2]) -> (i32, i32) {
    let mut total = 0;
    for i in 0..2 {
        if apuestas[i] == 0 {
            total += if bazas[i] == 0 { CERO } else { -CERO };
        }
    }
    let (pide, hace) = (apuestas[0] + apuestas[1], bazas[0] + bazas[1]);
    if hace < pide {
        return (total - 10 * pide, 0);
    }
    (total + 10 * pide + hace - pide, hace - pide)
}

impl Bazas {
    pub fn new(numero: u64, clase: Clase, meta: i32) -> Self {
        let mut b = Bazas {
            numero,
            clase,
            meta,
            hechas: Vec::new(),
            segundos: 0,
            mano: 0,
            fase: Fase::Recuento,
            manos: Default::default(),
            pases: [None; 4],
            apuestas: [None; 4],
            sale: 0,
            baza: Vec::new(),
            ultima: None,
            rotos: false,
            ganadas: Default::default(),
            bazas: [0; 4],
            faltos: [[false; 4]; 4],
            puntos: [0; 4],
            sobras: [0; 2],
            historia: Vec::new(),
        };
        b.repartir();
        b
    }

    fn repartir(&mut self) {
        let mut todas: Vec<Carta> = (0..52).map(carta).collect();
        let semilla = revolver(self.numero ^ (self.clase as u64) << 40).wrapping_add(self.mano as u64);
        Azar::new(revolver(semilla)).barajar(&mut todas);
        for (i, c) in todas.into_iter().enumerate() {
            self.manos[i % 4].push(c);
        }
        self.manos.iter_mut().for_each(|m| ordenar(m));
        (self.pases, self.apuestas, self.bazas) = ([None; 4], [None; 4], [0; 4]);
        (self.ganadas, self.faltos) = (Default::default(), [[false; 4]; 4]);
        (self.ultima, self.rotos) = (None, false);
        match self.clase {
            Clase::Corazones => {
                // A la izquierda, a la derecha, enfrente y nada.
                self.fase = [Fase::Pase(1), Fase::Pase(3), Fase::Pase(2), Fase::Juego][self.mano % 4];
                self.sale = self.con_el_dos();
            }
            Clase::Picas => {
                self.fase = Fase::Apuesta;
                self.sale = (self.mano + 1) % 4;
            }
        }
    }

    fn con_el_dos(&self) -> usize {
        self.manos.iter().position(|m| m.iter().any(|c| n(*c) == DOS_DE_TREBOLES)).unwrap_or(0)
    }

    pub fn fase(&self) -> Fase {
        self.fase
    }

    /// Quién tiene que hacer algo, si no ha acabado la mano.
    pub fn turno(&self) -> Option<usize> {
        match self.fase {
            Fase::Pase(_) => self.pases.iter().position(Option::is_none),
            Fase::Apuesta => (0..4).map(|i| (self.sale + i) % 4).find(|&j| self.apuestas[j].is_none()),
            Fase::Juego => Some((self.sale + self.baza.len()) % 4),
            Fase::Recuento | Fase::Fin => None,
        }
    }

    pub fn mano(&self, j: usize) -> &[Carta] {
        &self.manos[j]
    }

    /// Cuántas manos se han acabado ya.
    pub fn manos_jugadas(&self) -> usize {
        self.historia.len()
    }

    /// Las cartas que hay en medio y quién ha salido.
    pub fn en_medio(&self) -> (&[Carta], usize) {
        (&self.baza, self.sale)
    }

    /// La última baza recogida.
    pub fn ultima(&self) -> Option<&Baza> {
        self.ultima.as_ref()
    }

    pub fn ganadas(&self, j: usize) -> &[Carta] {
        &self.ganadas[j]
    }

    pub fn bazas(&self, j: usize) -> u8 {
        self.bazas[j]
    }

    pub fn apuesta(&self, j: usize) -> Option<u8> {
        self.apuestas[j]
    }

    pub fn puntos(&self) -> [i32; 4] {
        self.puntos
    }

    pub fn sobras(&self) -> [i32; 2] {
        self.sobras
    }

    /// Lo que se apuntó cada uno en cada mano.
    pub fn historia(&self) -> &[[i32; 4]] {
        &self.historia
    }

    /// Los puntos que lleva cada uno en esta mano de Corazones.
    pub fn penas(&self, j: usize) -> i32 {
        self.ganadas[j].iter().map(|c| penas(n(*c))).sum()
    }

    pub fn rotos(&self) -> bool {
        self.rotos
    }

    pub fn segundos(&self) -> u32 {
        self.segundos
    }

    pub fn tic(&mut self) {
        self.segundos = self.segundos.saturating_add(1);
    }

    pub fn empezada(&self) -> bool {
        !self.hechas.is_empty()
    }

    pub fn hechas(&self) -> &[Accion] {
        &self.hechas
    }

    pub fn acabada(&self) -> bool {
        self.fase == Fase::Fin
    }

    /// Si ha ganado el jugador, solo o con su pareja.
    pub fn ganada(&self) -> bool {
        let p = self.puntos;
        self.acabada()
            && match self.clase {
                Clase::Corazones => p[1..].iter().all(|otro| p[0] <= *otro),
                Clase::Picas => p[0] > p[1],
            }
    }

    fn ensayo(&self) -> Ensayo {
        let mut baza = [0; 4];
        self.baza.iter().enumerate().for_each(|(i, c)| baza[i] = n(*c));
        let bits = |v: &[Carta]| v.iter().fold(0u64, |bits, c| bits | 1 << n(*c));
        let vistas = self.ganadas.iter().fold(bits(&self.baza), |todas, v| todas | bits(v));
        Ensayo {
            clase: self.clase,
            manos: std::array::from_fn(|j| bits(&self.manos[j])),
            baza,
            en_mesa: self.baza.len(),
            sale: self.sale,
            rotos: self.rotos,
            primera: self.bazas.iter().all(|b| *b == 0),
            penas: std::array::from_fn(|j| self.penas(j)),
            bazas: self.bazas.map(i32::from),
            apuestas: self.apuestas.map(|a| a.map_or(0, i32::from)),
            vistas,
        }
    }

    /// Las cartas que puede jugar quien tiene el turno.
    pub fn validas(&self) -> Vec<Carta> {
        if self.fase != Fase::Juego {
            return Vec::new();
        }
        cartas(self.ensayo().validas()).map(carta).collect()
    }

    pub fn vale(&self, accion: Accion) -> bool {
        let Some(j) = self.turno() else {
            return accion == Accion::OtraMano && self.fase == Fase::Recuento;
        };
        match (accion, self.fase) {
            (Accion::Pasar(tres), Fase::Pase(_)) => {
                let distintas = tres[0] != tres[1] && tres[1] != tres[2] && tres[0] != tres[2];
                distintas && tres.iter().all(|c| self.manos[j].contains(c))
            }
            (Accion::Apostar(cuantas), Fase::Apuesta) => cuantas <= 13,
            (Accion::Jugar(c), Fase::Juego) => self.ensayo().validas() & 1 << n(c) != 0 && c.cara() == c.indice(),
            _ => false,
        }
    }

    pub fn hacer(&mut self, accion: Accion) -> bool {
        if !self.vale(accion) {
            return false;
        }
        self.hechas.push(accion);
        let j = self.turno();
        match (accion, j) {
            (Accion::OtraMano, _) => {
                self.mano += 1;
                self.repartir();
            }
            (Accion::Pasar(tres), Some(j)) => {
                self.pases[j] = Some(tres);
                if self.pases.iter().all(Option::is_some) {
                    self.pasar();
                }
            }
            (Accion::Apostar(cuantas), Some(j)) => {
                self.apuestas[j] = Some(cuantas);
                if self.apuestas.iter().all(Option::is_some) {
                    self.fase = Fase::Juego;
                }
            }
            (Accion::Jugar(c), Some(j)) => self.echar(j, c),
            _ => unreachable!("solo sin turno se reparte"),
        }
        true
    }

    fn pasar(&mut self) {
        let Fase::Pase(lejos) = self.fase else { return };
        for j in 0..4 {
            let tres = self.pases[j].expect("han pasado todos");
            self.manos[j].retain(|c| !tres.contains(c));
            self.manos[(j + lejos) % 4].extend(tres);
        }
        self.manos.iter_mut().for_each(|m| ordenar(m));
        self.fase = Fase::Juego;
        self.sale = self.con_el_dos();
    }

    /// Las tres que le han pasado a un jugador en esta mano.
    pub fn recibidas(&self, j: usize) -> Option<[Carta; 3]> {
        let lejos = [1, 3, 2, 0][self.mano % 4];
        let listas = self.clase == Clase::Corazones && lejos > 0 && !matches!(self.fase, Fase::Pase(_));
        listas.then(|| self.pases[(j + 4 - lejos) % 4]).flatten()
    }

    fn echar(&mut self, j: usize, c: Carta) {
        let mut e = self.ensayo();
        if let Some(primera) = self.baza.first() {
            if primera.palo() != c.palo() {
                self.faltos[j][primera.palo() as usize] = true;
            }
        }
        e.jugar(n(c));
        self.manos[j].retain(|otra| *otra != c);
        self.baza.push(c);
        self.rotos = e.rotos;
        if self.baza.len() == 4 {
            let cartas = std::mem::take(&mut self.baza);
            self.ganadas[e.sale].extend(&cartas);
            self.bazas[e.sale] += 1;
            self.ultima = Some(Baza { sale: self.sale, cartas, gana: e.sale });
            self.sale = e.sale;
            if self.manos[0].is_empty() {
                self.contar();
            }
        }
    }

    fn contar(&mut self) {
        let suma = match self.clase {
            Clase::Corazones => penas_de_la_mano(std::array::from_fn(|j| self.penas(j))),
            Clase::Picas => {
                let e = self.ensayo();
                let de = |a: usize| tantos([e.apuestas[a], e.apuestas[a + 2]], [e.bazas[a], e.bazas[a + 2]]);
                let mut pareja = [0; 2];
                for (a, total) in pareja.iter_mut().enumerate() {
                    let (gana, sobran) = de(a);
                    self.sobras[a] += sobran;
                    let castigo = self.sobras[a] / 10;
                    self.sobras[a] %= 10;
                    *total = gana - castigo * 100;
                }
                [pareja[0], pareja[1], pareja[0], pareja[1]]
            }
        };
        (0..4).for_each(|j| self.puntos[j] += suma[j]);
        self.historia.push(suma);
        let (mayor, menor) = (*self.puntos.iter().max().expect("son cuatro"), self.puntos.iter().min());
        let acaba = match self.clase {
            // Con empate a menos puntos se juega otra mano.
            Clase::Corazones => mayor >= self.meta && self.puntos.iter().filter(|p| Some(*p) == menor).count() == 1,
            Clase::Picas => {
                let (a, b) = (self.puntos[0], self.puntos[1]);
                a != b && (mayor >= self.meta || a.min(b) <= -self.meta)
            }
        };
        self.fase = if acaba { Fase::Fin } else { Fase::Recuento };
    }

    /// Un azar distinto en cada momento de la partida, pero siempre el mismo.
    fn azar(&self) -> Azar {
        Azar::new(revolver(self.numero.wrapping_mul(31) ^ (self.hechas.len() as u64) << 20))
    }

    /// Lo que haría quien tiene el turno, con lo que sabe y nada más. `ensayos` es lo que se lo piensa.
    pub fn pensar(&self, ensayos: usize) -> Option<Accion> {
        let j = self.turno()?;
        Some(match self.fase {
            Fase::Pase(_) => Accion::Pasar(self.que_pasar(j)),
            Fase::Apuesta => Accion::Apostar(self.que_apostar(j)),
            _ => Accion::Jugar(self.que_jugar(j, ensayos)),
        })
    }

    /// Las que más comprometen: la reina de picas y sus vecinas si van mal acompañadas, los corazones altos y lo que
    /// deja sin un palo.
    fn que_pasar(&self, j: usize) -> [Carta; 3] {
        let mano = &self.manos[j];
        let cuantas = |p: Palo| mano.iter().filter(|c| c.palo() == p).count() as i32;
        let bajas_de_picas = mano.iter().filter(|c| c.palo() == Palo::Picas && rango(**c) < 12).count();
        let estorba = |c: &Carta| {
            let r = rango(*c) as i32;
            match c.palo() {
                Palo::Picas if r >= 12 => {
                    if bajas_de_picas >= 4 {
                        0
                    } else {
                        90 + if r == 12 { 9 } else { r - 12 }
                    }
                }
                Palo::Picas => -5,
                Palo::Corazones => 20 + r * 3,
                p => r * 3 + (6 - cuantas(p)).max(0) * 4,
            }
        };
        let mut todas = mano.clone();
        todas.sort_by_key(|c| std::cmp::Reverse((estorba(c), n(*c))));
        [todas[0], todas[1], todas[2]]
    }

    /// Las bazas que se pueden esperar de una mano.
    fn que_apostar(&self, j: usize) -> u8 {
        let mano = &self.manos[j];
        let del = |p: Palo| mano.iter().filter(move |c| c.palo() == p).map(|c| rango(*c));
        let picas = del(Palo::Picas).count();
        let mut suma = 0.0;
        for p in Palo::TODOS {
            let largo = del(p).count();
            let tiene = |r: u8| del(p).any(|x| x == r);
            if p == Palo::Picas {
                // Las altas, y cada pica a partir de la cuarta.
                let altas = [(14, 1.0), (13, 0.9), (12, 0.65), (11, 0.35)];
                suma += altas.iter().filter(|(r, _)| tiene(*r)).map(|(_, v)| v).sum::<f32>();
                suma += largo.saturating_sub(3) as f32 * 0.75;
                continue;
            }
            if tiene(14) {
                suma += if largo > 6 { 0.6 } else { 0.95 };
            }
            if tiene(13) && largo > 1 {
                suma += if largo > 5 { 0.35 } else { 0.65 };
            }
            if tiene(12) && largo > 2 && largo < 6 {
                suma += 0.25;
            }
            if picas > 1 && largo < 2 {
                suma += if largo == 0 { 0.9 } else { 0.4 };
            }
        }
        // Lo que ya han pedido los demás también cuenta: no hay más de trece.
        let pedidas: u8 = self.apuestas.iter().flatten().sum();
        let faltan = self.apuestas.iter().filter(|a| a.is_none()).count();
        let arriba = del(Palo::Picas).max().unwrap_or(0);
        let ases = mano.iter().filter(|c| rango(**c) == 14).count();
        if suma < 0.9 && arriba < 11 && ases == 0 && picas < 4 {
            return 0;
        }
        let tope = if faltan == 1 { (13 - pedidas.min(12)) as f32 } else { 13.0 };
        (suma - 0.15).round().clamp(1.0, tope.max(1.0)) as u8
    }

    /// Reparte lo que no se ve de forma que cuadre con lo que se sabe de cada uno.
    fn suponer(&self, j: usize, azar: &mut Azar) -> [u64; 4] {
        let real = self.ensayo();
        let fuera = !(real.vistas | real.manos[j]) & ((1 << 52) - 1);
        let mut manos = [0u64; 4];
        manos[j] = real.manos[j];
        // Las que él mismo pasó y aún no han salido, sabe quién las tiene.
        let lejos = [1, 3, 2, 0][self.mano % 4];
        let mut por_dar = fuera;
        if let (Clase::Corazones, Some(tres)) = (self.clase, self.pases[j].filter(|_| lejos > 0)) {
            let a = (j + lejos) % 4;
            for c in tres.iter().map(|c| n(*c)).filter(|c| fuera & 1 << c != 0) {
                manos[a] |= 1 << c;
                por_dar &= !(1 << c);
            }
        }
        let base = manos;
        let caben = |manos: &[u64; 4], k: usize| self.manos[k].len() - manos[k].count_ones() as usize;
        for intento in 0..40 {
            manos = base;
            let mut sueltas: Vec<u8> = cartas(por_dar).collect();
            azar.barajar(&mut sueltas);
            let puede = |k: usize, c: u8| k != j && (intento == 39 || !self.faltos[k][(c / 13) as usize]);
            // Primero las que menos sitios tienen.
            sueltas.sort_by_key(|&c| (0..4).filter(|&k| puede(k, c)).count());
            let bien = sueltas.into_iter().all(|c| {
                let libres: Vec<usize> = (0..4).filter(|&k| puede(k, c) && caben(&manos, k) > 0).collect();
                // Más probable quien más huecos tiene.
                let total: usize = libres.iter().map(|&k| caben(&manos, k)).sum();
                if total == 0 {
                    return false;
                }
                let mut cae = azar.hasta(total);
                let k = libres.into_iter().find(|&k| {
                    let aqui = cae < caben(&manos, k);
                    if !aqui {
                        cae -= caben(&manos, k);
                    }
                    aqui
                });
                manos[k.expect("suman el total")] |= 1 << c;
                true
            });
            if bien {
                break;
            }
        }
        manos
    }

    /// Juega muchas veces el resto de la mano, con repartos posibles, y se queda con la carta que mejor sale.
    fn que_jugar(&self, j: usize, ensayos: usize) -> Carta {
        let real = self.ensayo();
        let validas: Vec<u8> = cartas(real.validas()).collect();
        if let [unica] = validas[..] {
            return carta(unica);
        }
        let mut azar = self.azar();
        let mut total = vec![0i64; validas.len()];
        for _ in 0..ensayos {
            let manos = self.suponer(j, &mut azar);
            for (i, &c) in validas.iter().enumerate() {
                let mut e = Ensayo { manos, ..real };
                e.jugar(c);
                e.acabar(&mut azar);
                total[i] += e.vale(j) as i64;
            }
        }
        let mejor = (0..validas.len()).max_by_key(|&i| (total[i], std::cmp::Reverse(validas[i] % 13)));
        carta(validas[mejor.expect("siempre hay alguna")])
    }

    /// Lo que conviene hacer y por qué.
    pub fn consejo(&self, ensayos: usize) -> Option<(Accion, Motivo)> {
        let accion = self.pensar(ensayos)?;
        let motivo = match accion {
            Accion::Jugar(c) => self.motivo(c),
            Accion::Apostar(_) => Motivo::Cuenta,
            _ => Motivo::Pase,
        };
        Some((accion, motivo))
    }

    /// Por qué es buena una carta, mirando lo que hay en la mesa.
    fn motivo(&self, c: Carta) -> Motivo {
        let e = self.ensayo();
        let j = e.turno();
        if e.validas().count_ones() == 1 {
            return Motivo::Unica;
        }
        let corazones = self.clase == Clase::Corazones;
        let sigue = self.baza.first().map(|p| p.palo() == c.palo());
        let Some((gana, quien)) = e.gana() else {
            let encima = del_palo(n(c) / 13) & !((2u64 << n(c)) - 1);
            let segura = encima & !e.vistas & !e.manos[j] == 0;
            return match (corazones, c.palo()) {
                (true, Palo::Picas) if e.vistas & 1 << REINA == 0 && n(c) < REINA => Motivo::BuscarLaReina,
                (true, _) if rango(c) > 9 => Motivo::SalirAlta,
                (true, _) => Motivo::SalirBaja,
                (false, Palo::Picas) => Motivo::SalirPica,
                (false, _) if segura => Motivo::SalirSegura,
                (false, _) if rango(c) > 9 => Motivo::SalirAlta,
                (false, _) => Motivo::SalirBaja,
            };
        };
        let mut luego = e;
        luego.baza[luego.en_mesa] = n(c);
        luego.en_mesa += 1;
        let se_la_lleva = luego.gana().is_some_and(|(g, _)| g == n(c));
        if corazones {
            return match sigue {
                _ if e.primera => Motivo::PrimeraBaza,
                Some(true) if se_la_lleva => Motivo::Aprovechar,
                Some(true) => Motivo::PorDebajo(carta(gana)),
                _ if n(c) == REINA => Motivo::SoltarReina,
                _ if c.palo() == Palo::Corazones => Motivo::SoltarCorazon,
                _ => Motivo::SoltarAlta,
            };
        }
        let pareja = (j + 2) % 4;
        let (pide, hace) = (e.apuestas[j] + e.apuestas[pareja], e.bazas[j] + e.bazas[pareja]);
        match sigue {
            _ if e.apuestas[j] == 0 && e.bazas[j] == 0 && !se_la_lleva => Motivo::NoQuiero,
            _ if se_la_lleva && sigue == Some(false) => Motivo::Fallar,
            _ if se_la_lleva => Motivo::Ganar,
            _ if quien == pareja => Motivo::DeLaPareja(carta(gana)),
            _ if hace >= pide => Motivo::YaEsta,
            _ => Motivo::Perder,
        }
    }

    /// Todo lo hecho, en una línea.
    pub fn escrito(&self) -> String {
        let clase = if self.clase == Clase::Corazones { "corazones" } else { "picas" };
        let mut texto = format!("1 {clase} {} {} {}", self.numero, self.meta, self.segundos);
        for a in &self.hechas {
            texto += &match a {
                Accion::Pasar([a, b, c]) => format!(" p{}.{}.{}", a.cara(), b.cara(), c.cara()),
                Accion::Apostar(cuantas) => format!(" a{cuantas}"),
                Accion::Jugar(c) => format!(" {}", c.cara()),
                Accion::OtraMano => " m".to_owned(),
            };
        }
        texto
    }

    pub fn leido(texto: &str) -> Option<Self> {
        let mut trozos = texto.split(' ');
        let clase = match (trozos.next()?, trozos.next()?) {
            ("1", "corazones") => Clase::Corazones,
            ("1", "picas") => Clase::Picas,
            _ => return None,
        };
        let (numero, meta) = (trozos.next()?.parse().ok()?, trozos.next()?.parse().ok()?);
        let segundos = trozos.next()?.parse().ok()?;
        let de = |t: &str| {
            let cara: u8 = t.parse().ok().filter(|c| *c < 52)?;
            Some(Carta::new(cara % 13 + 1, Palo::TODOS[(cara / 13) as usize]))
        };
        let mut b = Bazas::new(numero, clase, meta);
        for t in trozos {
            let accion = match t.as_bytes().first()? {
                b'm' => Accion::OtraMano,
                b'a' => Accion::Apostar(t[1..].parse().ok()?),
                b'p' => {
                    let mut tres = t[1..].split('.').map(de);
                    Accion::Pasar([tres.next()??, tres.next()??, tres.next()??])
                }
                _ => Accion::Jugar(de(t)?),
            };
            if !b.hacer(accion) {
                return None;
            }
        }
        b.segundos = segundos;
        Some(b)
    }
}

/// Por palos, alternando colores, y de la más baja a la más alta.
fn ordenar(mano: &mut [Carta]) {
    let turno = |p: Palo| match p {
        Palo::Treboles => 0,
        Palo::Diamantes => 1,
        Palo::Picas => 2,
        Palo::Corazones => 3,
    };
    mano.sort_by_key(|c| (turno(c.palo()), rango(*c)));
}
