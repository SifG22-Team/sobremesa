//! El ajedrez: las reglas enteras y una partida que se puede deshacer, guardar y volver a leer.
//! Las casillas van de 0 (a1) a 63 (h8), fila a fila. Quien piensa las jugadas está en `busca_ajedrez`.

use crate::baraja::Azar;
use std::fmt::Write;
use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, PartialOrd, Ord)]
pub enum Clase {
    Peon,
    Caballo,
    Alfil,
    Torre,
    Dama,
    Rey,
}

impl Clase {
    pub const TODAS: [Clase; 6] = [Clase::Peon, Clase::Caballo, Clase::Alfil, Clase::Torre, Clase::Dama, Clase::Rey];

    pub fn nombre(self) -> &'static str {
        ["peón", "caballo", "alfil", "torre", "dama", "rey"][self as usize]
    }

    /// «el peón», «la torre».
    pub fn con_articulo(self) -> &'static str {
        ["el peón", "el caballo", "el alfil", "la torre", "la dama", "el rey"][self as usize]
    }

    /// Lo que vale, en peones.
    pub fn valor(self) -> i32 {
        [1, 3, 3, 5, 9, 0][self as usize]
    }

    fn letra(self) -> char {
        ['p', 'c', 'a', 't', 'd', 'r'][self as usize]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Pieza {
    pub blanca: bool,
    pub clase: Clase,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Jugada {
    pub de: u8,
    pub a: u8,
    /// En qué se convierte el peón que llega al final.
    pub corona: Option<Clase>,
}

impl Jugada {
    pub const fn new(de: u8, a: u8) -> Self {
        Jugada { de, a, corona: None }
    }

    /// «e2e4» o «e7e8d».
    pub fn leida(texto: &str) -> Option<Self> {
        let b = texto.as_bytes();
        let casilla = |c: u8, f: u8| {
            let (c, f) = (c.checked_sub(b'a')?, f.checked_sub(b'1')?);
            (c < 8 && f < 8).then_some(f * 8 + c)
        };
        let (4 | 5) = b.len() else { return None };
        let corona = match b.get(4) {
            None => None,
            Some(l) => Some(Clase::TODAS.into_iter().find(|c| c.letra() == *l as char)?),
        };
        Some(Jugada { de: casilla(b[0], b[1])?, a: casilla(b[2], b[3])?, corona })
    }

    pub fn escrita(&self) -> String {
        let corona = self.corona.map_or(String::new(), |c| c.letra().to_string());
        format!("{}{}{corona}", nombre_de_casilla(self.de), nombre_de_casilla(self.a))
    }
}

/// «e4».
pub fn nombre_de_casilla(c: u8) -> String {
    format!("{}{}", (b'a' + c % 8) as char, c / 8 + 1)
}

pub fn columna(c: u8) -> i8 {
    (c % 8) as i8
}

pub fn fila(c: u8) -> i8 {
    (c / 8) as i8
}

fn casilla(columna: i8, fila: i8) -> Option<u8> {
    ((0..8).contains(&columna) && (0..8).contains(&fila)).then_some((fila * 8 + columna) as u8)
}

pub(crate) const RECTAS: [(i8, i8); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
pub(crate) const DIAGONALES: [(i8, i8); 4] = [(1, 1), (-1, 1), (1, -1), (-1, -1)];
pub(crate) const TODAS: [(i8, i8); 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)];
pub(crate) const SALTOS: [(i8, i8); 8] = [(1, 2), (2, 1), (2, -1), (1, -2), (-1, -2), (-2, -1), (-2, 1), (-1, 2)];

/// Un enroque que aún se puede hacer: el corto y el largo de las blancas, y los de las negras.
const CORTO: u8 = 1;
const LARGO: u8 = 2;

/// Los números al azar con los que se reconoce una posición.
struct Claves {
    piezas: [[u64; 64]; 12],
    enroques: [u64; 16],
    al_paso: [u64; 8],
    negras: u64,
}

fn claves() -> &'static Claves {
    static CLAVES: OnceLock<Claves> = OnceLock::new();
    CLAVES.get_or_init(|| {
        let mut azar = Azar::new(0x5EED_A7ED);
        let mut otra = || azar.siguiente();
        Claves {
            piezas: std::array::from_fn(|_| std::array::from_fn(|_| otra())),
            enroques: std::array::from_fn(|_| otra()),
            al_paso: std::array::from_fn(|_| otra()),
            negras: otra(),
        }
    })
}

/// Cómo está el tablero y a quién le toca. Se copia entera en cada jugada: es pequeña y así no hay que deshacer nada.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Posicion {
    /// 0 vacía; de 1 a 6, blancas; de 9 a 14, negras.
    casillas: [u8; 64],
    pub blancas: bool,
    enroques: u8,
    al_paso: Option<u8>,
    /// Medias jugadas sin comer ni mover un peón.
    pub quietas: u8,
    reyes: [u8; 2],
    clave: u64,
}

fn codigo(p: Pieza) -> u8 {
    p.clase as u8 + 1 + if p.blanca { 0 } else { 8 }
}

fn pieza(codigo: u8) -> Option<Pieza> {
    (codigo != 0).then(|| Pieza { blanca: codigo < 8, clase: Clase::TODAS[(codigo & 7) as usize - 1] })
}

fn de_clave(codigo: u8, c: u8) -> u64 {
    let n = (codigo & 7) - 1 + if codigo < 8 { 0 } else { 6 };
    claves().piezas[n as usize][c as usize]
}

impl Posicion {
    pub fn inicial() -> Self {
        Self::de_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1").expect("es la de siempre")
    }

    /// En la notación que usan todos los programas de ajedrez, con las letras en inglés.
    pub fn de_fen(fen: &str) -> Option<Self> {
        let mut partes = fen.split_whitespace();
        let mut casillas = [0; 64];
        let (mut c, mut f) = (0i8, 7i8);
        for l in partes.next()?.chars() {
            match l {
                '/' => (c, f) = (0, f - 1),
                '1'..='8' => c += l as i8 - '0' as i8,
                _ => {
                    let clase = match l.to_ascii_lowercase() {
                        'p' => Clase::Peon,
                        'n' => Clase::Caballo,
                        'b' => Clase::Alfil,
                        'r' => Clase::Torre,
                        'q' => Clase::Dama,
                        'k' => Clase::Rey,
                        _ => return None,
                    };
                    casillas[casilla(c, f)? as usize] = codigo(Pieza { blanca: l.is_ascii_uppercase(), clase });
                    c += 1;
                }
            }
        }
        let blancas = partes.next()? == "w";
        let enroques = partes.next().unwrap_or("-").chars().fold(0, |n, l| {
            n | match l {
                'K' => CORTO,
                'Q' => LARGO,
                'k' => CORTO << 2,
                'q' => LARGO << 2,
                _ => 0,
            }
        });
        let al_paso =
            partes.next().filter(|t| t.len() == 2).and_then(|t| Jugada::leida(&format!("{t}a1"))).map(|j| j.de);
        let quietas = partes.next().and_then(|n| n.parse().ok()).unwrap_or(0);
        let rey = |blanca| casillas.iter().position(|c| *c == codigo(Pieza { blanca, clase: Clase::Rey }));
        let reyes = [rey(true)? as u8, rey(false)? as u8];
        let mut p = Posicion { casillas, blancas, enroques, al_paso, quietas, reyes, clave: 0 };
        p.clave = p.calcular_clave();
        Some(p)
    }

    fn calcular_clave(&self) -> u64 {
        let c = claves();
        let piezas = (0..64).filter(|i| self.casillas[*i] != 0);
        let mut clave = piezas.fold(0, |n, i| n ^ de_clave(self.casillas[i], i as u8));
        clave ^= c.enroques[self.enroques as usize];
        if let Some(a) = self.al_paso {
            clave ^= c.al_paso[a as usize % 8];
        }
        if !self.blancas {
            clave ^= c.negras;
        }
        clave
    }

    pub fn clave(&self) -> u64 {
        self.clave
    }

    pub fn en(&self, c: u8) -> Option<Pieza> {
        pieza(self.casillas[c as usize])
    }

    /// Las piezas que quedan y dónde están.
    pub fn piezas(&self) -> impl Iterator<Item = (u8, Pieza)> + '_ {
        (0..64).filter_map(|c| self.en(c).map(|p| (c, p)))
    }

    pub fn rey(&self, blanco: bool) -> u8 {
        self.reyes[usize::from(!blanco)]
    }

    /// Si las de ese color pueden comer en esa casilla.
    pub fn atacada(&self, c: u8, por_blancas: bool) -> bool {
        let suyo = |clase| codigo(Pieza { blanca: por_blancas, clase });
        let (x, y) = (columna(c), fila(c));
        let hay =
            |dx: i8, dy: i8, clase| casilla(x + dx, y + dy).is_some_and(|i| self.casillas[i as usize] == suyo(clase));
        // Un peón ataca hacia delante, así que se busca detrás.
        let detras = if por_blancas { -1 } else { 1 };
        if hay(-1, detras, Clase::Peon) || hay(1, detras, Clase::Peon) {
            return true;
        }
        if SALTOS.iter().any(|(dx, dy)| hay(*dx, *dy, Clase::Caballo))
            || TODAS.iter().any(|(dx, dy)| hay(*dx, *dy, Clase::Rey))
        {
            return true;
        }
        let por = |lineas: &[(i8, i8)], clase: Clase| {
            lineas.iter().any(|(dx, dy)| {
                let (mut i, mut j) = (x + dx, y + dy);
                while let Some(s) = casilla(i, j) {
                    let hay = self.casillas[s as usize];
                    if hay != 0 {
                        return hay == suyo(clase) || hay == suyo(Clase::Dama);
                    }
                    (i, j) = (i + dx, j + dy);
                }
                false
            })
        };
        por(&RECTAS, Clase::Torre) || por(&DIAGONALES, Clase::Alfil)
    }

    pub fn en_jaque(&self) -> bool {
        self.atacada(self.rey(self.blancas), !self.blancas)
    }

    /// Las piezas que pueden comer en esa casilla, sean de quien sean.
    pub fn atacantes(&self, c: u8, blancas: bool) -> Vec<u8> {
        // Como si tocara a ese bando, y con algo que comer.
        let mut p = *self;
        (p.blancas, p.al_paso) = (blancas, None);
        if p.en(c).is_none_or(|q| q.blanca == blancas) {
            p.casillas[c as usize] = codigo(Pieza { blanca: !blancas, clase: Clase::Peon });
        }
        let mut lista = Vec::new();
        p.generar(true, &mut |j| lista.push(j));
        lista.retain(|j| j.a == c && !p.tras(*j).atacada(p.tras(*j).rey(blancas), !blancas));
        let mut de: Vec<u8> = lista.into_iter().map(|j| j.de).collect();
        de.dedup();
        de
    }

    /// Las jugadas que pueden hacer las piezas, sin mirar si el rey queda en jaque.
    pub(crate) fn generar(&self, solo_comer: bool, poner: &mut dyn FnMut(Jugada)) {
        let mio = |c: u8| (c < 8) == self.blancas;
        for de in 0..64u8 {
            let que = self.casillas[de as usize];
            if que == 0 || !mio(que) {
                continue;
            }
            let (x, y) = (columna(de), fila(de));
            let mut ir = |a: u8| {
                let hay = self.casillas[a as usize];
                if hay == 0 && !solo_comer || hay != 0 && !mio(hay) {
                    poner(Jugada::new(de, a));
                }
                hay == 0
            };
            match Clase::TODAS[(que & 7) as usize - 1] {
                Clase::Peon => self.de_peon(de, solo_comer, poner),
                Clase::Caballo => SALTOS.iter().filter_map(|(dx, dy)| casilla(x + dx, y + dy)).for_each(|a| {
                    ir(a);
                }),
                Clase::Rey => {
                    TODAS.iter().filter_map(|(dx, dy)| casilla(x + dx, y + dy)).for_each(|a| {
                        ir(a);
                    });
                    if !solo_comer {
                        self.enrocar(de, poner);
                    }
                }
                clase => {
                    let lineas: &[(i8, i8)] = match clase {
                        Clase::Torre => &RECTAS,
                        Clase::Alfil => &DIAGONALES,
                        _ => &TODAS,
                    };
                    for (dx, dy) in lineas {
                        let (mut i, mut j) = (x + dx, y + dy);
                        while let Some(a) = casilla(i, j) {
                            if !ir(a) {
                                break;
                            }
                            (i, j) = (i + dx, j + dy);
                        }
                    }
                }
            }
        }
    }

    fn de_peon(&self, de: u8, solo_comer: bool, poner: &mut dyn FnMut(Jugada)) {
        let (x, y) = (columna(de), fila(de));
        let (sube, sale, llega) = if self.blancas { (1, 1, 7) } else { (-1, 6, 0) };
        let mut ir = |a: u8| {
            if fila(a) == llega {
                for corona in [Clase::Dama, Clase::Caballo, Clase::Torre, Clase::Alfil] {
                    poner(Jugada { de, a, corona: Some(corona) });
                }
            } else {
                poner(Jugada::new(de, a));
            }
        };
        let libre = |c: Option<u8>| c.filter(|c| self.casillas[*c as usize] == 0);
        if let Some(a) = libre(casilla(x, y + sube)) {
            // Coronar cambia tanto las cosas como comer.
            if !solo_comer || fila(a) == llega {
                ir(a);
            }
            if y == sale && !solo_comer {
                if let Some(a) = libre(casilla(x, y + 2 * sube)) {
                    ir(a);
                }
            }
        }
        for dx in [-1, 1] {
            let Some(a) = casilla(x + dx, y + sube) else { continue };
            let hay = self.casillas[a as usize];
            if hay != 0 && (hay < 8) != self.blancas || self.al_paso == Some(a) {
                ir(a);
            }
        }
    }

    fn enrocar(&self, de: u8, poner: &mut dyn FnMut(Jugada)) {
        let (base, bits) = if self.blancas { (0, self.enroques) } else { (56, self.enroques >> 2) };
        if bits & (CORTO | LARGO) == 0 || de != base + 4 || self.atacada(de, !self.blancas) {
            return;
        }
        let vacias = |cs: &[u8]| cs.iter().all(|c| self.casillas[(base + c) as usize] == 0);
        // El rey tampoco puede pasar por una casilla atacada. Si la de llegada lo está, se ve después.
        if bits & CORTO != 0 && vacias(&[5, 6]) && !self.atacada(base + 5, !self.blancas) {
            poner(Jugada::new(de, base + 6));
        }
        if bits & LARGO != 0 && vacias(&[1, 2, 3]) && !self.atacada(base + 3, !self.blancas) {
            poner(Jugada::new(de, base + 2));
        }
    }

    /// Cómo queda el tablero después de esa jugada.
    pub fn tras(&self, j: Jugada) -> Posicion {
        let mut p = *self;
        let c = claves();
        let (que, comida) = (self.casillas[j.de as usize], self.casillas[j.a as usize]);
        let peon = que & 7 == Clase::Peon as u8 + 1;
        p.quietas = if peon || comida != 0 { 0 } else { self.quietas.saturating_add(1) };
        let quitar = |p: &mut Posicion, en: u8| {
            let hay = std::mem::take(&mut p.casillas[en as usize]);
            if hay != 0 {
                p.clave ^= de_clave(hay, en);
            }
        };
        quitar(&mut p, j.de);
        quitar(&mut p, j.a);
        if peon && self.al_paso == Some(j.a) {
            quitar(&mut p, if self.blancas { j.a - 8 } else { j.a + 8 });
        }
        let poner = |p: &mut Posicion, que: u8, en: u8| {
            p.casillas[en as usize] = que;
            p.clave ^= de_clave(que, en);
        };
        poner(&mut p, j.corona.map_or(que, |clase| codigo(Pieza { blanca: self.blancas, clase })), j.a);
        if que & 7 == Clase::Rey as u8 + 1 {
            p.reyes[usize::from(!self.blancas)] = j.a;
            if let Some((de, a)) = j.torre_del_enroque() {
                let torre = p.casillas[de as usize];
                quitar(&mut p, de);
                poner(&mut p, torre, a);
            }
        }
        // Se pierde el enroque al mover el rey o la torre, o si se comen la torre.
        for en in [j.de, j.a] {
            p.enroques &= !match en {
                0 => LARGO,
                4 => CORTO | LARGO,
                7 => CORTO,
                56 => LARGO << 2,
                60 => (CORTO | LARGO) << 2,
                63 => CORTO << 2,
                _ => 0,
            };
        }
        p.clave ^= c.enroques[self.enroques as usize] ^ c.enroques[p.enroques as usize];
        if let Some(a) = self.al_paso {
            p.clave ^= c.al_paso[a as usize % 8];
        }
        // Solo cuenta si hay un peón al lado que pueda comer: así dos posiciones iguales lo son de verdad.
        let suyo = codigo(Pieza { blanca: !self.blancas, clase: Clase::Peon });
        let junto = |dx| casilla(columna(j.a) + dx, fila(j.a)).is_some_and(|c| p.casillas[c as usize] == suyo);
        p.al_paso = (peon && j.de.abs_diff(j.a) == 16 && (junto(-1) || junto(1))).then_some((j.de + j.a) / 2);
        if let Some(a) = p.al_paso {
            p.clave ^= c.al_paso[a as usize % 8];
        }
        p.blancas = !self.blancas;
        p.clave ^= c.negras;
        p
    }

    /// Pasar sin mover, para que el que piensa vea qué amenaza el otro.
    pub fn pasando(&self) -> Posicion {
        let mut p = *self;
        if let Some(a) = p.al_paso.take() {
            p.clave ^= claves().al_paso[a as usize % 8];
        }
        p.blancas = !p.blancas;
        p.clave ^= claves().negras;
        p
    }

    /// Si con esa jugada no se deja al propio rey en jaque.
    pub(crate) fn es_legal(&self, j: Jugada) -> bool {
        let p = self.tras(j);
        !p.atacada(p.rey(self.blancas), !self.blancas)
    }

    pub fn legales(&self) -> Vec<Jugada> {
        let mut v = Vec::with_capacity(48);
        self.generar(false, &mut |j| v.push(j));
        v.retain(|j| self.es_legal(*j));
        v
    }

    /// Lo que podrían hacer las piezas si diera igual dejar al rey en jaque.
    pub fn a_medias(&self) -> Vec<Jugada> {
        let mut v = Vec::with_capacity(48);
        self.generar(false, &mut |j| v.push(j));
        v
    }

    /// Qué se come con esa jugada, y dónde estaba.
    pub fn comida(&self, j: Jugada) -> Option<(u8, Clase)> {
        let peon = self.en(j.de).is_some_and(|p| p.clase == Clase::Peon);
        let donde = if peon && self.al_paso == Some(j.a) {
            if self.blancas {
                j.a - 8
            } else {
                j.a + 8
            }
        } else {
            j.a
        };
        self.en(donde).filter(|p| p.blanca != self.blancas).map(|p| (donde, p.clase))
    }

    /// Lo que le llevan las blancas a las negras, en peones.
    pub fn ventaja(&self) -> i32 {
        self.piezas().map(|(_, p)| if p.blanca { p.clase.valor() } else { -p.clase.valor() }).sum()
    }

    /// Ya no queda con qué dar mate.
    fn sin_fuerza(&self) -> bool {
        let quedan: Vec<(u8, Pieza)> = self.piezas().filter(|(_, p)| p.clase != Clase::Rey).collect();
        match quedan[..] {
            [] => true,
            [(_, p)] => matches!(p.clase, Clase::Alfil | Clase::Caballo),
            // Un alfil cada uno y por casillas del mismo color.
            [(a, p), (b, q)] => {
                let color = |c: u8| (columna(c) + fila(c)) % 2;
                p.clase == Clase::Alfil && q.clase == Clase::Alfil && p.blanca != q.blanca && color(a) == color(b)
            }
            _ => false,
        }
    }
}

impl Jugada {
    /// De dónde a dónde va la torre, si esta jugada del rey es un enroque.
    pub fn torre_del_enroque(&self) -> Option<(u8, u8)> {
        match (self.de, self.a) {
            (4, 6) => Some((7, 5)),
            (4, 2) => Some((0, 3)),
            (60, 62) => Some((63, 61)),
            (60, 58) => Some((56, 59)),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Final {
    /// Mate. Se dice quién gana.
    Mate { blancas: bool },
    /// A quien le toca no puede mover, pero no está en jaque.
    Ahogado,
    /// La misma posición por tercera vez.
    Repetida,
    /// Cincuenta jugadas de cada uno sin comer ni mover un peón.
    Cincuenta,
    /// No quedan piezas para dar mate.
    SinFuerza,
}

/// Cómo juega el ordenador: de 1, que se despista, a 5.
pub const NIVELES: u8 = 5;

#[derive(Clone, Debug, PartialEq)]
pub struct Ajedrez {
    pub numero: u64,
    /// De 1 a 5, o 0 si juegan dos personas.
    pub nivel: u8,
    /// Con qué color juega quien está delante.
    pub con_blancas: bool,
    /// La de salida y la que queda tras cada jugada.
    posiciones: Vec<Posicion>,
    hechas: Vec<Jugada>,
    deshechas: Vec<Jugada>,
    segundos: u32,
}

impl Ajedrez {
    pub fn new(numero: u64, nivel: u8, con_blancas: bool) -> Self {
        Ajedrez {
            numero,
            nivel: nivel.min(NIVELES),
            con_blancas,
            posiciones: vec![Posicion::inicial()],
            hechas: Vec::new(),
            deshechas: Vec::new(),
            segundos: 0,
        }
    }

    pub fn posicion(&self) -> &Posicion {
        self.posiciones.last().expect("siempre está la de salida")
    }

    pub fn posiciones(&self) -> &[Posicion] {
        &self.posiciones
    }

    pub fn hechas(&self) -> &[Jugada] {
        &self.hechas
    }

    pub fn segundos(&self) -> u32 {
        self.segundos
    }

    pub fn tic(&mut self) {
        if self.acabada().is_none() {
            self.segundos += 1;
        }
    }

    /// Si le toca a quien está delante. Entre dos personas, siempre.
    pub fn me_toca(&self) -> bool {
        self.acabada().is_none() && (self.nivel == 0 || self.posicion().blancas == self.con_blancas)
    }

    pub fn acabada(&self) -> Option<Final> {
        let p = self.posicion();
        if p.legales().is_empty() {
            return Some(if p.en_jaque() { Final::Mate { blancas: !p.blancas } } else { Final::Ahogado });
        }
        if p.sin_fuerza() {
            return Some(Final::SinFuerza);
        }
        if p.quietas >= 100 {
            return Some(Final::Cincuenta);
        }
        (self.posiciones.iter().filter(|q| q.clave() == p.clave()).count() >= 3).then_some(Final::Repetida)
    }

    pub fn jugar(&mut self, j: Jugada) -> bool {
        if self.acabada().is_some() || !self.posicion().legales().contains(&j) {
            return false;
        }
        if self.deshechas.pop_if(|d| *d == j).is_none() {
            self.deshechas.clear();
        }
        self.posiciones.push(self.posicion().tras(j));
        self.hechas.push(j);
        true
    }

    /// Quita las últimas jugadas hasta que le vuelva a tocar a quien está delante. Devuelve cuántas.
    pub fn deshacer(&mut self) -> usize {
        let mut n = 0;
        while let Some(j) = self.hechas.pop() {
            self.posiciones.pop();
            self.deshechas.push(j);
            n += 1;
            if self.nivel == 0 || self.posicion().blancas == self.con_blancas {
                break;
            }
        }
        n
    }

    pub fn se_puede_deshacer(&self) -> bool {
        // La primera de las blancas, si la hizo el ordenador, no cuenta.
        self.hechas.len() > usize::from(self.nivel > 0 && !self.con_blancas)
    }

    pub fn se_puede_rehacer(&self) -> bool {
        !self.deshechas.is_empty()
    }

    /// Lo que se deshizo, otra vez: la propia y la respuesta que hubo.
    pub fn rehacer(&mut self) -> Vec<Jugada> {
        let mut vueltas = Vec::new();
        while let Some(j) = self.deshechas.last().copied() {
            if !self.jugar(j) {
                self.deshechas.clear();
                break;
            }
            vueltas.push(j);
            if self.nivel == 0 || self.posicion().blancas == self.con_blancas {
                break;
            }
        }
        vueltas
    }

    /// «número nivel color segundos jugadas…»
    pub fn escrito(&self) -> String {
        let color = if self.con_blancas { "blancas" } else { "negras" };
        let mut t = format!("{} {} {color} {}", self.numero, self.nivel, self.segundos);
        for j in &self.hechas {
            let _ = write!(t, " {}", j.escrita());
        }
        t
    }

    pub fn leido(texto: &str) -> Option<Self> {
        let mut partes = texto.split_whitespace();
        let (numero, nivel) = (partes.next()?.parse().ok()?, partes.next()?.parse().ok().filter(|n| *n <= NIVELES)?);
        let con_blancas = match partes.next()? {
            "blancas" => true,
            "negras" => false,
            _ => return None,
        };
        let mut a = Self::new(numero, nivel, con_blancas);
        let segundos = partes.next()?.parse().ok()?;
        for j in partes {
            a.jugar(Jugada::leida(j)?).then_some(())?;
        }
        a.segundos = segundos;
        Some(a)
    }
}
