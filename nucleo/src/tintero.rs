//! Las reglas del Tintero: bolas de colores que ruedan por un tablero y rayas de tinta para llevarlas a su hoyo.
//! Las medidas van en casillas y el tiempo en segundos. Con el mismo número salen siempre el mismo tablero y las mismas bolas.

use crate::baraja::Azar;
use std::fmt::Write;

/// Casillas por lado, contando el borde.
pub const LADO: usize = 17;
/// El radio de una bola y medio grosor de una raya.
pub const RADIO: f32 = 0.36;
pub const GROSOR: f32 = 0.085;
/// A qué distancia del centro de un hoyo el suelo empieza a hundirse, y desde cuál la bola ya no sale.
pub const BOCA: f32 = 0.95;
const DENTRO: f32 = 0.40;
/// Cada paso de la simulación.
const PASO: f32 = 1.0 / 120.0;
/// Lo que dura cada fase de los muros que van y vienen.
const FASE: f32 = 3.5;
/// Las rayas que puede haber a la vez, lo larga que puede ser una y cada cuánto lleva un punto.
const RAYAS: usize = 20;
const LARGO: f32 = 14.0;
const PUNTO: f32 = 0.12;
/// Lo que empujan una cuesta y el embudo de un hoyo, en el borde y de más hacia el centro. Van con el cuadrado de
/// la rapidez del nivel, para que las bolas tracen las mismas curvas en todos.
const CUESTA: f32 = 0.35;
const EMBUDO: (f32, f32) = (0.1, 2.4);
/// Lo que frena el embudo.
const ROCE: f32 = 0.7;
/// Lo que tarda una bola en coger su paso cuando va lenta, y en perder lo que lleva de más.
const COGE: f32 = 0.45;
const PIERDE: f32 = 1.1;
/// Lo más deprisa que puede ir, en veces la rapidez del nivel, y con cuánta sale.
const TOPE: f32 = 2.4;
const SALIDA: f32 = 0.45;
/// Lo que se pierde en un golpe de frente contra un muro, y lo que se devuelven dos bolas al chocar.
const SECO: f32 = 0.12;
const REBOTE: f32 = 0.94;
/// Los puntos de cada muro roto.
const POR_MURO: u32 = 25;
/// Y los de cada segundo que sobre.
const POR_SEGUNDO: u32 = 5;

pub type Punto = (f32, f32);

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Color {
    Gris,
    Fucsia,
    Celeste,
    Verde,
    Naranja,
}

impl Color {
    pub const TODOS: [Color; 5] = [Color::Gris, Color::Fucsia, Color::Celeste, Color::Verde, Color::Naranja];

    /// Lo que vale meter una bola de ese color.
    pub fn puntos(self) -> u32 {
        [0, 100, 250, 500, 1000][self as usize]
    }

    /// «la bola fucsia», «el hoyo fucsia».
    pub fn de_bola(self) -> &'static str {
        ["gris", "fucsia", "celeste", "verde", "naranja"][self as usize]
    }

    pub fn de_hoyo(self) -> &'static str {
        ["gris", "fucsia", "celeste", "verde", "naranja"][self as usize]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Nivel {
    Tranquilo,
    Suelto,
    Agil,
    Rapido,
    Vertigo,
}

impl Nivel {
    pub const TODOS: [Nivel; 5] = [Nivel::Tranquilo, Nivel::Suelto, Nivel::Agil, Nivel::Rapido, Nivel::Vertigo];

    pub fn nombre(self) -> &'static str {
        ["Tranquilo", "Suelto", "Ágil", "Rápido", "Vértigo"][self as usize]
    }

    /// Cuántas bolas salen.
    pub fn bolas(self) -> usize {
        [3, 4, 6, 7, 9][self as usize]
    }

    /// El tiempo que hay para meterlas todas.
    pub fn tiempo(self) -> f32 {
        [120.0, 120.0, 140.0, 150.0, 160.0][self as usize]
    }

    /// Casillas por segundo.
    fn rapidez(self) -> f32 {
        [3.0, 3.5, 4.1, 4.7, 5.4][self as usize]
    }

    /// Lo que pasa entre una bola y la siguiente.
    fn cada(self) -> f32 {
        [16.0, 14.0, 11.0, 10.0, 8.0][self as usize]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Celda {
    Nada,
    Muro,
    /// Agrietado: lo rompe una bola de su color o, si es gris, cualquiera.
    Grieta(Color),
    /// Recién pintado: la bola que lo toca se lleva su color.
    Pintura(Color),
    /// Solo lo atraviesan las bolas de su color.
    Filtro(Color),
    /// Solo se pasa en una dirección.
    Flecha(i8, i8),
    /// Aparece y desaparece. Los de una fase están cuando los de la otra no.
    Reloj(u8),
    /// Desaparece cuando entra en su hoyo una bola de su color.
    Cerrojo(Color),
    /// Empuja hacia ese lado a la que pasa por encima: ayuda a favor y frena, o devuelve, en contra.
    Cuesta(i8, i8),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Bola {
    /// Cuál es, para seguirla con la vista.
    pub cual: u8,
    pub p: Punto,
    /// Dónde estaba en el paso anterior.
    antes: Punto,
    /// En casillas por segundo.
    pub v: Punto,
    pub color: Color,
    /// Lo que lleva fuera de la boca.
    pub edad: f32,
}

/// Una bola que acaba de caer, con el impulso que llevaba.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Caida {
    pub bola: Bola,
    pub centro: Punto,
}

/// Una raya que se va. Si ha sido de un golpe, dónde y hacia dónde la han empujado.
#[derive(Clone, PartialEq, Debug)]
pub struct Borrada {
    pub raya: Raya,
    pub golpe: Option<(Punto, Punto)>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Hoyo {
    /// La casilla de arriba a la izquierda de las cuatro que ocupa.
    pub en: (usize, usize),
    pub color: Color,
}

impl Hoyo {
    pub fn centro(&self) -> Punto {
        (self.en.0 as f32 + 1.0, self.en.1 as f32 + 1.0)
    }

    /// Si esa bola puede caer ahí sin que se acabe la partida.
    pub fn admite(&self, color: Color) -> bool {
        self.color == color || self.color == Color::Gris || color == Color::Gris
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Raya {
    pub puntos: Vec<Punto>,
    largo: f32,
    /// Por dónde va la pluma. La tinta la sigue redondeando las esquinas.
    pub punta: Punto,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Suceso {
    /// Una bola sale a la mesa.
    Sale(Color),
    /// Ha dado en un muro, y con cuánta fuerza, de 0 a 1.
    Golpe(Punto, f32),
    /// Dos bolas se han dado.
    Chocan(Punto, f32),
    /// Ha dado en una raya, que se borra. Con la raya van sus puntos en `borradas`.
    Rebota(Punto),
    Rompe(usize, usize, Color),
    Tine(Punto, Color),
    /// Ha caído en un hoyo que la admite, y lo que suma.
    Emboca {
        bola: Color,
        hoyo: usize,
        puntos: u32,
    },
    Abre(Color),
    /// Los muros de reloj cambian.
    Tic,
    Gana,
    Pierde(Motivo),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Motivo {
    /// La bola y el hoyo en el que no debía caer.
    Color(Color, Color),
    Tiempo,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Consejo {
    /// Una raya de un punto a otro manda la bola a su hoyo.
    Raya { bola: usize, hoyo: usize, desde: Punto, hasta: Punto },
    /// Va sola a su hoyo: mejor no tocarla.
    Deja { bola: usize, hoyo: usize },
}

#[derive(Clone, PartialEq, Debug)]
pub struct Tintero {
    pub numero: u64,
    pub nivel: Nivel,
    celdas: [Celda; LADO * LADO],
    hoyos: Vec<Hoyo>,
    entradas: Vec<(usize, usize)>,
    /// Las que aún no han salido, la próxima delante.
    cola: Vec<Color>,
    bolas: Vec<Bola>,
    rayas: Vec<Raya>,
    /// Las que se han borrado desde la última vez que se preguntó, para verlas desvanecerse.
    borradas: Vec<Borrada>,
    /// Las que han caído desde la última vez que se preguntó.
    caidas: Vec<Caida>,
    /// Si está dibujando: la última raya sigue creciendo.
    pluma: bool,
    reloj: [bool; 2],
    fase: f32,
    /// Lo que falta para la siguiente bola.
    falta: f32,
    queda: f32,
    sobra: f32,
    puntos: u32,
    rotos: u32,
    metidas: u32,
    fin: Option<Option<Motivo>>,
    azar: u64,
}

/// Los tableros, sin el borde. Las letras de los colores son papeles que se reparten al empezar:
/// `1-4` hoyos, `a-d` grietas, `A-D` pintura, `p-s` filtros, `k-n` cerrojos; `g` grieta gris, `x y` reloj, `( ) ~ _` cuestas.
type Plano = [&'static str; LADO - 2];
const PLANOS: [&[Plano]; 5] = [
    &[
        [
            "...............",
            ".E.............",
            "...............",
            "...###.........",
            ".....#....1....",
            ".....#.........",
            ".....#.........",
            "...............",
            ".........#.....",
            ".........#.....",
            "....2....#.....",
            ".........###...",
            "...............",
            "...............",
            "...............",
        ],
        [
            "1............2.",
            "...............",
            "...............",
            "......#.#......",
            "......#.#......",
            "......#.#......",
            "......#.#......",
            "......#E#......",
            "......#.#......",
            "......#.#......",
            "...............",
            "...............",
            "ggggg.....ggggg",
            "...............",
            "...............",
        ],
        [
            "...............",
            ".......E.......",
            "...............",
            "..aaa.....bbb..",
            "..a.........b..",
            "..a.........b..",
            "...............",
            ".......#.......",
            "......###......",
            ".......#.......",
            "...............",
            "...2.......1...",
            "...............",
            "...............",
            "...............",
        ],
        [
            "E..............",
            "...............",
            ".############..",
            "............#..",
            "............#..",
            "............#..",
            "....1.......#..",
            "............#..",
            "........2...#..",
            "............#..",
            "gg..........#..",
            ".#..........#..",
            ".####....####..",
            "...............",
            "...............",
        ],
    ],
    &[
        [
            "E..............",
            "...............",
            "....bbb#aaa....",
            "....b..#..a....",
            "....b..#..a....",
            "....#..#..#....",
            ".......#.......",
            ".....1.#2......",
            ".......#.......",
            "....#..#..#....",
            "....b..#..a....",
            "....b..#..a....",
            "....bbb#aaa....",
            "...............",
            "...............",
        ],
        [
            ".......#.......",
            ".......#.......",
            ".......#....1..",
            ".......#.......",
            ".......>.......",
            ".......>.......",
            ".......#.......",
            "E......#.......",
            ".......#.......",
            ".......<.......",
            ".......<.......",
            ".......#.......",
            "..2....#.......",
            ".......#.......",
            ".......#.......",
        ],
        [
            "...............",
            "..1.........2..",
            "...............",
            "...............",
            "###..AAAAA..###",
            "...............",
            "...............",
            ".......E.......",
            "...............",
            "...............",
            "###..BBBBB..###",
            "...............",
            "...............",
            ".......g.......",
            ".......g.......",
        ],
        [
            "E......#.......",
            ".......#.......",
            ".......#...2...",
            "..)))))).......",
            "..)))))).......",
            "...............",
            "....#######....",
            "...............",
            "...............",
            ".......((((((..",
            ".......((((((..",
            "...............",
            "..1....#.......",
            ".......#.......",
            ".......#.......",
        ],
    ],
    &[
        [
            "1............2.",
            "...............",
            "...............",
            ".....#####.....",
            ".....a...b.....",
            ".....a.E.b.....",
            ".....a...b.....",
            ".....##c##.....",
            "...............",
            "###.........###",
            "...............",
            ".....#...#.....",
            ".....#.3.#.....",
            ".....#...#.....",
            ".....#####.....",
        ],
        [
            "..1....p.......",
            ".......p.......",
            ".......p.......",
            ".......#.......",
            "ppppppp#.......",
            ".......#.......",
            ".......#.......",
            ".......#.......",
            "...............",
            "E..........#qqq",
            "...........#...",
            "...........#...",
            "####.......#2..",
            "..3........#...",
            "...........#...",
        ],
        [
            "E..............",
            "...............",
            "....xxxxxxx....",
            "....#.....#....",
            "....#..1..#....",
            "....#.....#....",
            "....xxxxxxx....",
            "...............",
            "....yyyyyyy....",
            "....#.....#....",
            "....#..2..#....",
            "....#.....#....",
            "....yyyyyyy....",
            "3..............",
            "...............",
        ],
        [
            ".......#.......",
            "..1....#....2..",
            ".......#.......",
            ".......#.......",
            "aaaaaaa#bbbbbbb",
            "...............",
            "...............",
            "E..............",
            "...............",
            ".....CCCCC.....",
            "...............",
            "cccccc...cccccc",
            "...............",
            ".......3.......",
            "...............",
        ],
    ],
    &[
        [
            "1..............",
            "...............",
            "...............",
            ".....kkkkk.....",
            ".....k...k.....",
            ".....k.2.k.....",
            ".....k...k.....",
            ".....kkkkk.....",
            "...............",
            "...............",
            "E..............",
            "..###.....###..",
            "..#.........#..",
            "..#...3.....#..",
            "..#.........#..",
        ],
        [
            ".......v.......",
            ".1.....v.....2.",
            ".......v.......",
            "...............",
            "...#########...",
            "...#.......#...",
            ">>>............",
            "...#...E...#...",
            "............<<<",
            "...#.......#...",
            "...#########...",
            "...............",
            ".......^.......",
            ".3.....^.....4.",
            ".......^.......",
        ],
        [
            "E.....#........",
            "......#...aaaaa",
            "......#...a....",
            "..#####...a.1..",
            "..........a....",
            "..........###..",
            "bbbb...........",
            "...b...CCC.....",
            ".2.b...........",
            "...b....#####..",
            "####....#...s..",
            "........#...s..",
            "..3.....#.4.s..",
            "........#...s..",
            "........#####..",
        ],
        [
            "...(...........",
            ".1.(.......2...",
            "...(...........",
            "...(....#######",
            "...............",
            "xxxx...........",
            ".......E.......",
            "...........yyyy",
            "...............",
            "#######....(...",
            "...........(...",
            "...3.......(.4.",
            "...........(...",
            "...............",
            "...............",
        ],
    ],
    &[
        [
            "1.....xxx....2.",
            "......x.x......",
            "......xxx......",
            "...............",
            "aaaa.......bbbb",
            "...............",
            "..DD.......CC..",
            ".......E.......",
            "..BB.......AA..",
            "...............",
            "dddd.......cccc",
            "...............",
            "......yyy......",
            "4.....y.y....3.",
            "......yyy......",
        ],
        [
            "E..............",
            ".#####v#######.",
            ".#...#...#...#.",
            ".#.1.#...#.2.#.",
            ".#...#...#...#.",
            ".#ppp#...#qqq#.",
            ".#...........#.",
            ".>...........<.",
            ".>...........<.",
            ".#...........#.",
            ".#rrr#...#sss#.",
            ".#.3.#...#.4.#.",
            ".#...#...#...#.",
            ".#####^#######.",
            "...............",
        ],
        [
            "...a.......k...",
            ".1.a.......k.2.",
            "...a.......k...",
            "...a.......k...",
            "####.......####",
            "....#.....#....",
            "...............",
            "E......g......E",
            "...............",
            "....#.....#....",
            "####.......####",
            "...l.......m...",
            ".3.l.......m.4.",
            "...l.......m...",
            "...l.......m...",
        ],
    ],
];

/// Un trozo de tablero para enseñarlo en pequeño.
pub const PLANOS_DE_MUESTRA: [&str; 5] = ["####aaa##", "#1......#", "#......2#", "#.......#", "##aaa####"];

fn suma(a: Punto, b: Punto, k: f32) -> Punto {
    (a.0 + b.0 * k, a.1 + b.1 * k)
}

fn escalar(a: Punto, b: Punto) -> f32 {
    a.0 * b.0 + a.1 * b.1
}

fn largo(a: Punto) -> f32 {
    escalar(a, a).sqrt()
}

fn unidad(a: Punto) -> Punto {
    let l = largo(a).max(1e-6);
    (a.0 / l, a.1 / l)
}

/// El punto de un tramo más cerca de otro, y por dónde cae de 0 a 1.
fn en_el_tramo(p: Punto, a: Punto, b: Punto) -> (Punto, f32) {
    let d = suma(b, a, -1.0);
    let t = (escalar(suma(p, a, -1.0), d) / escalar(d, d).max(1e-9)).clamp(0.0, 1.0);
    (suma(a, d, t), t)
}

impl Raya {
    fn new(p: Punto) -> Self {
        Raya { puntos: vec![p], largo: 0.0, punta: p }
    }

    /// Un trozo más de tinta, mientras quede.
    fn crece(&mut self, hasta: Punto) {
        let antes = *self.puntos.last().expect("empieza con uno");
        let paso = largo(suma(hasta, antes, -1.0));
        if paso > 1e-3 && self.largo < LARGO {
            let llega = (LARGO - self.largo).min(paso);
            self.puntos.push(suma(antes, suma(hasta, antes, -1.0), llega / paso));
            self.largo += llega;
        }
    }

    /// La pluma llega a otro sitio: la tinta va por la curva que pasa entre los dos últimos.
    fn sigue(&mut self, p: Punto) {
        let (desde, gira) = (*self.puntos.last().expect("empieza con uno"), self.punta);
        let hasta = suma(gira, suma(p, gira, -1.0), 0.5);
        let trozos = ((largo(suma(gira, desde, -1.0)) + largo(suma(hasta, gira, -1.0))) / PUNTO).ceil().max(1.0);
        for i in 1..=trozos as usize {
            let t = i as f32 / trozos;
            let (a, b) = (suma(desde, suma(gira, desde, -1.0), t), suma(gira, suma(hasta, gira, -1.0), t));
            self.crece(suma(a, suma(b, a, -1.0), t));
        }
        self.punta = p;
    }

    /// Hacia dónde empuja a una bola que la toca: de la raya a la bola.
    fn choque(&self, p: Punto) -> Option<Punto> {
        let cerca = self.puntos.windows(2).enumerate().map(|(i, t)| {
            let (q, donde) = en_el_tramo(p, t[0], t[1]);
            (largo(suma(p, q, -1.0)), q, i, donde)
        });
        let (lejos, q, i, donde) = cerca.min_by(|a, b| a.0.total_cmp(&b.0))?;
        if lejos > RADIO + GROSOR {
            return None;
        }
        let n = self.puntos.len();
        let punta = i == 0 && donde == 0.0 || i == n - 2 && donde == 1.0;
        if punta && lejos > 0.05 {
            return Some(unidad(suma(p, q, -1.0)));
        }
        // El pulso tiembla: cuenta la dirección de un trozo, no la del tramo que toca.
        let hasta = |mut j: usize, paso: isize| {
            let mut lleva = 0.0;
            while lleva < 0.45 {
                let Some(k) = j.checked_add_signed(paso).filter(|k| *k < n) else { break };
                lleva += largo(suma(self.puntos[k], self.puntos[j], -1.0));
                j = k;
            }
            self.puntos[j]
        };
        let recta = unidad(suma(hasta(i, 1), hasta(i + 1, -1), -1.0));
        let normal = (-recta.1, recta.0);
        let lado = escalar(suma(p, q, -1.0), normal);
        Some(if lado < 0.0 { (-normal.0, -normal.1) } else { normal })
    }
}

impl Tintero {
    pub fn new(numero: u64, nivel: Nivel) -> Self {
        let mut azar = Azar::new(numero ^ (nivel as u64 + 1) << 40);
        let planos = PLANOS[nivel as usize];
        let plano = &planos[azar.hasta(planos.len())];
        // De uno salen ocho, dándole la vuelta, y más al repartir los colores.
        let (vueltas, espejo) = (azar.hasta(4), azar.hasta(2) == 1);
        let mut papeles = [Color::Fucsia, Color::Celeste, Color::Verde, Color::Naranja];
        // Los primeros niveles no llevan verde ni naranja, que son los que más valen.
        let vale = if nivel == Nivel::Tranquilo { 2 } else { 4 };
        for i in (1..vale).rev() {
            papeles.swap(i, azar.hasta(i + 1));
        }
        let gira = |mut x: i8, mut y: i8, centro: i8| {
            if espejo {
                x = centro - x;
            }
            for _ in 0..vueltas {
                (x, y) = (centro - y, x);
            }
            (x, y)
        };
        let mut t = Tintero {
            numero,
            nivel,
            celdas: [Celda::Nada; LADO * LADO],
            hoyos: Vec::new(),
            entradas: Vec::new(),
            cola: Vec::new(),
            bolas: Vec::new(),
            rayas: Vec::new(),
            borradas: Vec::new(),
            caidas: Vec::new(),
            pluma: false,
            reloj: [true, false],
            fase: 0.0,
            falta: 1.2,
            queda: nivel.tiempo(),
            sobra: 0.0,
            puntos: 0,
            rotos: 0,
            metidas: 0,
            fin: None,
            azar: azar.siguiente(),
        };
        for i in 0..LADO {
            for c in [i, (LADO - 1) * LADO + i, i * LADO, i * LADO + LADO - 1] {
                t.celdas[c] = Celda::Muro;
            }
        }
        for (y, fila) in plano.iter().enumerate() {
            for (x, c) in fila.bytes().enumerate() {
                let (x, y) = gira(x as i8, y as i8, LADO as i8 - 3);
                let (i, j) = (x as usize + 1, y as usize + 1);
                let papel = |desde: u8| papeles[(c - desde) as usize];
                let flecha = |dx: i8, dy: i8| {
                    let (a, b) = gira(dx, dy, 0);
                    Celda::Flecha(a, b)
                };
                let cuesta = |dx: i8, dy: i8| {
                    let (a, b) = gira(dx, dy, 0);
                    Celda::Cuesta(a, b)
                };
                t.celdas[j * LADO + i] = match c {
                    b'#' => Celda::Muro,
                    b'g' => Celda::Grieta(Color::Gris),
                    b'a'..=b'd' => Celda::Grieta(papel(b'a')),
                    b'A'..=b'D' => Celda::Pintura(papel(b'A')),
                    b'p'..=b's' => Celda::Filtro(papel(b'p')),
                    b'k'..=b'n' => Celda::Cerrojo(papel(b'k')),
                    b'x' | b'y' => Celda::Reloj(c - b'x'),
                    b'>' => flecha(1, 0),
                    b'<' => flecha(-1, 0),
                    b'v' => flecha(0, 1),
                    b'^' => flecha(0, -1),
                    b')' => cuesta(1, 0),
                    b'(' => cuesta(-1, 0),
                    b'_' => cuesta(0, 1),
                    b'~' => cuesta(0, -1),
                    _ => Celda::Nada,
                };
                match c {
                    b'E' => t.entradas.push((i, j)),
                    b'1'..=b'4' => {
                        // La esquina de arriba a la izquierda cambia al girar.
                        let (a, b) = gira(1, 1, 0);
                        let en = (i - usize::from(a < 0), j - usize::from(b < 0));
                        t.hoyos.push(Hoyo { en, color: papel(b'1') });
                    }
                    _ => {}
                }
            }
        }
        t.hoyos.sort_by_key(|h| h.color as u8);
        // Sale al menos una de cada color que tenga hoyo y el resto, al azar.
        let colores: Vec<Color> = t.hoyos.iter().map(|h| h.color).collect();
        let otra = |i: usize| colores.get(i).copied().unwrap_or_else(|| colores[azar.hasta(colores.len())]);
        t.cola = (0..nivel.bolas()).map(otra).collect();
        if nivel >= Nivel::Agil && azar.hasta(3) == 0 {
            *t.cola.last_mut().expect("salen varias") = Color::Gris;
        }
        azar.barajar(&mut t.cola);
        t
    }

    pub fn celda(&self, x: usize, y: usize) -> Celda {
        self.celdas[y * LADO + x]
    }

    pub fn hoyos(&self) -> &[Hoyo] {
        &self.hoyos
    }

    pub fn entradas(&self) -> &[(usize, usize)] {
        &self.entradas
    }

    pub fn cola(&self) -> &[Color] {
        &self.cola
    }

    pub fn bolas(&self) -> &[Bola] {
        &self.bolas
    }

    pub fn rayas(&self) -> &[Raya] {
        &self.rayas
    }

    /// Dónde se ve una bola ahora mismo, entre un paso y el siguiente.
    pub fn donde(&self, bola: usize) -> Punto {
        let b = &self.bolas[bola];
        suma(b.antes, suma(b.p, b.antes, -1.0), (self.sobra / PASO).clamp(0.0, 1.0))
    }

    pub fn borradas(&mut self) -> Vec<Borrada> {
        std::mem::take(&mut self.borradas)
    }

    pub fn caidas(&mut self) -> Vec<Caida> {
        std::mem::take(&mut self.caidas)
    }

    pub fn puntos(&self) -> u32 {
        self.puntos
    }

    pub fn metidas(&self) -> u32 {
        self.metidas
    }

    pub fn rotos(&self) -> u32 {
        self.rotos
    }

    /// Los segundos que quedan.
    pub fn queda(&self) -> f32 {
        self.queda
    }

    /// Lo que falta para que salga otra, si queda alguna.
    pub fn falta(&self) -> Option<f32> {
        (!self.cola.is_empty()).then_some(self.falta)
    }

    /// Si los muros de esa fase están.
    pub fn esta_el_reloj(&self, fase: u8) -> bool {
        self.reloj[fase as usize]
    }

    /// De 0 a 1, lo que llevan los muros de reloj en esta fase.
    pub fn fase(&self) -> f32 {
        (self.fase / FASE).min(1.0)
    }

    /// Si ha acabado y, si ha sido mal, por qué.
    pub fn fin(&self) -> Option<Option<Motivo>> {
        self.fin
    }

    /// Empieza una raya.
    pub fn apoya(&mut self, p: Punto) {
        if self.fin.is_some() {
            return;
        }
        self.pluma = true;
        self.rayas.push(Raya::new(p));
    }

    /// Sigue la raya hasta ese punto. Cuando se acaba la tinta ya no crece.
    pub fn sigue(&mut self, p: Punto) {
        let Some(r) = self.rayas.last_mut().filter(|_| self.pluma) else { return };
        if largo(suma(p, r.punta, -1.0)) >= 0.10 {
            r.sigue(p);
        }
    }

    /// Levanta la pluma. Un punto solo no es una raya.
    pub fn levanta(&mut self) -> bool {
        if !std::mem::take(&mut self.pluma) {
            return false;
        }
        if let Some(r) = self.rayas.last_mut() {
            r.crece(r.punta);
        }
        if self.rayas.last().is_some_and(|r| r.largo < 0.25) {
            self.rayas.pop();
            return false;
        }
        if self.rayas.len() > RAYAS {
            let raya = self.rayas.remove(0);
            self.borradas.push(Borrada { raya, golpe: None });
        }
        true
    }

    pub fn dibujando(&self) -> bool {
        self.pluma
    }

    /// Una raya recta entera, de un punto a otro.
    pub fn traza(&mut self, desde: Punto, hasta: Punto) {
        self.apoya(desde);
        for i in 1..=8 {
            self.sigue(suma(desde, suma(hasta, desde, -1.0), i as f32 / 8.0));
        }
        self.levanta();
    }

    /// La raya que pasa por ahí se borra. Devuelve si había alguna.
    pub fn borra(&mut self, p: Punto) -> bool {
        let cerca = |r: &Raya| r.puntos.windows(2).any(|t| largo(suma(p, en_el_tramo(p, t[0], t[1]).0, -1.0)) < 0.5);
        let Some(i) = self.rayas.iter().rposition(cerca) else { return false };
        // Si es la que se está dibujando, se levanta la pluma.
        self.pluma &= i + 1 < self.rayas.len();
        let raya = self.rayas.remove(i);
        self.borradas.push(Borrada { raya, golpe: None });
        true
    }

    /// Pasa el tiempo. Devuelve lo que ha ocurrido.
    pub fn avanza(&mut self, dt: f32) -> Vec<Suceso> {
        let mut sucesos = Vec::new();
        self.sobra += dt;
        while self.sobra >= PASO && self.fin.is_none() {
            self.sobra -= PASO;
            self.paso(&mut sucesos);
        }
        sucesos
    }

    fn paso(&mut self, sucesos: &mut Vec<Suceso>) {
        self.sacar(sucesos);
        self.queda = (self.queda - PASO).max(0.0);
        self.cambiar_la_fase(sucesos);
        for i in 0..self.bolas.len() {
            self.rodar(i, sucesos);
        }
        self.chocar_entre_ellas(sucesos);
        self.caer(sucesos);
        if self.fin.is_none() && self.queda <= 0.0 {
            self.fin = Some(Some(Motivo::Tiempo));
            sucesos.push(Suceso::Pierde(Motivo::Tiempo));
        }
    }

    fn sacar(&mut self, sucesos: &mut Vec<Suceso>) {
        if self.cola.is_empty() {
            return;
        }
        self.falta -= PASO;
        // Con la mesa vacía no hay que esperar.
        if self.bolas.is_empty() && self.metidas > 0 {
            self.falta = self.falta.min(1.0);
        }
        if self.falta > 0.0 {
            return;
        }
        let mut azar = Azar::new(self.azar);
        let (x, y) = self.entradas[azar.hasta(self.entradas.len())];
        let p = (x as f32 + 0.5, y as f32 + 0.5);
        if self.bolas.iter().any(|b| largo(suma(b.p, p, -1.0)) < RADIO * 2.0 + 0.05) {
            // Hay otra en la boca: que se quite.
            self.falta = 0.0;
            return;
        }
        // En diagonal o casi, y nunca derecha a un muro que esté al lado.
        let salidas = (0..16).map(|_| {
            let giro = (azar.hasta(16) as f32 + 0.5) * std::f32::consts::TAU / 16.0;
            (giro.cos(), giro.sin())
        });
        let salidas: Vec<Punto> = salidas.collect();
        let libre = |d: &&Punto| {
            (1..=3).all(|n| {
                let q = suma(p, **d, n as f32 * 0.6);
                matches!(self.celda(q.0 as usize, q.1 as usize), Celda::Nada | Celda::Cuesta(..))
            })
        };
        let v = *salidas.iter().find(libre).unwrap_or(&salidas[0]);
        self.azar = azar.siguiente();
        let color = self.cola.remove(0);
        self.falta = self.nivel.cada();
        let v = (v.0 * SALIDA * self.nivel.rapidez(), v.1 * SALIDA * self.nivel.rapidez());
        let cual = (self.nivel.bolas() - self.cola.len()) as u8;
        self.bolas.push(Bola { cual, p, antes: p, v, color, edad: 0.0 });
        sucesos.push(Suceso::Sale(color));
    }

    fn cambiar_la_fase(&mut self, sucesos: &mut Vec<Suceso>) {
        self.fase += PASO;
        // Nadie se queda dentro de un muro: si hay alguna bola en medio, espera.
        let pisa = |b: &Bola| {
            let (x, y) = (b.p.0 as usize, b.p.1 as usize);
            (x - 1..=x + 1).any(|i| {
                (y - 1..=y + 1).any(|j| {
                    i < LADO
                        && j < LADO
                        && matches!(self.celda(i, j), Celda::Reloj(_))
                        && self.toca(b.p, i, j).is_some()
                })
            })
        };
        if self.fase < FASE || self.bolas.iter().any(pisa) {
            return;
        }
        self.fase = 0.0;
        self.reloj = self.reloj.map(|r| !r);
        if self.celdas.iter().any(|c| matches!(c, Celda::Reloj(_))) {
            sucesos.push(Suceso::Tic);
        }
    }

    /// Lo que una bola se mete en una casilla y hacia dónde la empuja.
    fn toca(&self, p: Punto, x: usize, y: usize) -> Option<(f32, Punto)> {
        let (a, b) = (x as f32, y as f32);
        let q = (p.0.clamp(a, a + 1.0), p.1.clamp(b, b + 1.0));
        let d = suma(p, q, -1.0);
        let lejos = largo(d);
        if lejos >= RADIO {
            return None;
        }
        if lejos > 1e-4 {
            return Some((RADIO - lejos, unidad(d)));
        }
        // El centro está dentro: por el lado más cercano.
        let salidas =
            [(p.0 - a, (-1.0, 0.0)), (a + 1.0 - p.0, (1.0, 0.0)), (p.1 - b, (0.0, -1.0)), (b + 1.0 - p.1, (0.0, 1.0))];
        let (falta, n) = salidas.into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).expect("tiene cuatro lados");
        Some((falta + RADIO, n))
    }

    fn para(&self, celda: Celda, color: Color, n: Punto) -> bool {
        match celda {
            Celda::Nada | Celda::Cuesta(..) => false,
            Celda::Muro | Celda::Grieta(_) | Celda::Pintura(_) | Celda::Cerrojo(_) => true,
            Celda::Filtro(c) => c != color,
            Celda::Flecha(dx, dy) => escalar(n, (dx as f32, dy as f32)) > 0.3,
            Celda::Reloj(fase) => self.reloj[fase as usize],
        }
    }

    /// Lo que empuja a una bola el suelo que pisa.
    fn empujar(&self, b: &mut Bola) {
        let r = self.nivel.rapidez();
        let mut llano = true;
        if let Celda::Cuesta(dx, dy) = self.celda(b.p.0 as usize, b.p.1 as usize) {
            b.v = suma(b.v, (dx as f32, dy as f32), CUESTA * r * r * PASO);
            llano = false;
        }
        for h in &self.hoyos {
            let d = suma(h.centro(), b.p, -1.0);
            let hondo = 1.0 - largo(d) / BOCA;
            if hondo > 0.0 {
                b.v = suma(b.v, unidad(d), (EMBUDO.0 + EMBUDO.1 * hondo) * r * r * PASO);
                b.v = suma(b.v, b.v, -ROCE * (0.05 + hondo) * r * PASO);
                llano = false;
            }
        }
        let va = largo(b.v);
        let quiere = if !llano {
            va
        } else if va < 1e-3 {
            // Se ha quedado clavada: que siga hacia el centro.
            b.v = unidad(suma((LADO as f32 / 2.0, LADO as f32 / 2.0 + 0.1), b.p, -1.0));
            SALIDA * r
        } else {
            va + (r - va) * PASO / if va < r { COGE } else { PIERDE }
        };
        let u = unidad(b.v);
        b.v = (u.0 * quiere.min(TOPE * r), u.1 * quiere.min(TOPE * r));
    }

    /// Con cuánta fuerza suena un golpe a esa velocidad.
    fn fuerza(&self, golpe: f32) -> f32 {
        (golpe / (1.5 * self.nivel.rapidez())).clamp(0.0, 1.0)
    }

    fn rodar(&mut self, i: usize, sucesos: &mut Vec<Suceso>) {
        let mut b = self.bolas[i];
        (b.antes, b.edad) = (b.p, b.edad + PASO);
        self.empujar(&mut b);
        b.p = suma(b.p, b.v, PASO);
        // Como mucho toca dos muros a la vez, en un rincón.
        for _ in 0..3 {
            let (x, y) = (b.p.0 as usize, b.p.1 as usize);
            let cerca = (y.saturating_sub(1)..=y + 1).flat_map(|j| (x.saturating_sub(1)..=x + 1).map(move |i| (i, j)));
            let choques = cerca.filter(|(i, j)| *i < LADO && *j < LADO).filter_map(|(i, j)| {
                let (hondo, n) = self.toca(b.p, i, j)?;
                let celda = self.celda(i, j);
                // De una puerta de un solo sentido se sale aunque se esté dentro.
                let sale = matches!(celda, Celda::Flecha(..)) && escalar(b.v, n) >= 0.0;
                (hondo > 1e-4 && !sale && self.para(celda, b.color, n)).then_some((hondo, n, i, j, celda))
            });
            let Some((hondo, n, x, y, celda)) = choques.max_by(|a, b| a.0.total_cmp(&b.0)) else { break };
            b.p = suma(b.p, n, hondo);
            let golpe = -escalar(b.v, n);
            if golpe <= 0.0 {
                continue;
            }
            // Sale como de un espejo, un poco más despacio cuanto más de frente.
            let sigue = 1.0 - SECO * golpe / largo(b.v);
            let v = suma(b.v, n, 2.0 * golpe);
            b.v = (v.0 * sigue, v.1 * sigue);
            let en = suma(b.p, n, -RADIO);
            sucesos.push(Suceso::Golpe(en, self.fuerza(golpe)));
            match celda {
                Celda::Grieta(c) if c == Color::Gris || c == b.color => {
                    self.celdas[y * LADO + x] = Celda::Nada;
                    self.rotos += 1;
                    self.puntos += POR_MURO;
                    sucesos.push(Suceso::Rompe(x, y, c));
                }
                Celda::Pintura(c) if c != b.color => {
                    b.color = c;
                    sucesos.push(Suceso::Tine(en, c));
                }
                _ => {}
            }
        }
        let choca = |r: &Raya| r.choque(b.p).filter(|n| escalar(b.v, *n) < 0.0);
        if let Some((cual, n)) = self.rayas.iter().enumerate().find_map(|(i, r)| choca(r).map(|n| (i, n))) {
            // La tinta la devuelve entera y, si venía despacio, con su paso.
            let golpe = -escalar(b.v, n);
            let v = suma(b.v, n, 2.0 * golpe);
            let sigue = (self.nivel.rapidez() / largo(v).max(1e-3)).max(1.0);
            b.v = (v.0 * sigue, v.1 * sigue);
            self.pluma &= cual + 1 < self.rayas.len();
            let raya = self.rayas.remove(cual);
            let (en, fuerza) = (suma(b.p, n, -RADIO), self.fuerza(golpe));
            self.borradas.push(Borrada { raya, golpe: Some((en, (-n.0 * fuerza, -n.1 * fuerza))) });
            sucesos.push(Suceso::Rebota(en));
        }
        self.bolas[i] = b;
    }

    /// Dos bolas iguales se pasan una a otra el impulso que llevan en la línea que las une.
    fn chocar_entre_ellas(&mut self, sucesos: &mut Vec<Suceso>) {
        for i in 1..self.bolas.len() {
            for j in 0..i {
                let (a, b) = (self.bolas[j], self.bolas[i]);
                let d = suma(b.p, a.p, -1.0);
                let falta = RADIO * 2.0 - largo(d);
                if falta <= 0.0 {
                    continue;
                }
                let n = if largo(d) > 1e-4 { unidad(d) } else { (1.0, 0.0) };
                // Cada una se aparta la mitad. Si detrás hay un muro, al paso siguiente la saca él.
                self.bolas[j].p = suma(a.p, n, -falta / 2.0);
                self.bolas[i].p = suma(b.p, n, falta / 2.0);
                let va = escalar(suma(b.v, a.v, -1.0), n);
                if va < 0.0 {
                    let pasa = va * (1.0 + REBOTE) / 2.0;
                    self.bolas[j].v = suma(a.v, n, pasa);
                    self.bolas[i].v = suma(b.v, n, -pasa);
                    sucesos.push(Suceso::Chocan(suma(a.p, d, 0.5), self.fuerza(-va)));
                }
            }
        }
    }

    fn caer(&mut self, sucesos: &mut Vec<Suceso>) {
        let mut i = 0;
        while i < self.bolas.len() {
            let b = self.bolas[i];
            let cae = self.hoyos.iter().position(|h| largo(suma(h.centro(), b.p, -1.0)) < DENTRO);
            let Some(hoyo) = cae else {
                i += 1;
                continue;
            };
            self.bolas.remove(i);
            self.caidas.push(Caida { bola: b, centro: self.hoyos[hoyo].centro() });
            let suyo = self.hoyos[hoyo].color;
            if !self.hoyos[hoyo].admite(b.color) {
                self.fin = Some(Some(Motivo::Color(b.color, suyo)));
                sucesos.push(Suceso::Pierde(Motivo::Color(b.color, suyo)));
                return;
            }
            let puntos = if suyo == b.color { suyo.puntos() } else { 0 };
            self.puntos += puntos;
            self.metidas += 1;
            sucesos.push(Suceso::Emboca { bola: b.color, hoyo, puntos });
            if self.celdas.contains(&Celda::Cerrojo(b.color)) {
                for c in &mut self.celdas {
                    if *c == Celda::Cerrojo(b.color) {
                        *c = Celda::Nada;
                    }
                }
                sucesos.push(Suceso::Abre(b.color));
            }
            if self.bolas.is_empty() && self.cola.is_empty() {
                self.puntos += self.queda.ceil() as u32 * POR_SEGUNDO;
                self.fin = Some(None);
                sucesos.push(Suceso::Gana);
                return;
            }
        }
    }

    /// Solo con esa bola, para ver adónde va. Devuelve dónde cae y cuánto tarda.
    fn sola(&self, bola: usize) -> Self {
        let mut t = self.clone();
        t.bolas = vec![self.bolas[bola]];
        t.cola = vec![Color::Gris];
        (t.falta, t.queda, t.pluma) = (1e9, 1e9, false);
        t
    }

    fn cae_en(mut self, tope: f32, sucesos: &mut Vec<Suceso>) -> Option<(usize, bool, f32)> {
        let pasos = (tope / PASO) as usize;
        for n in 0..pasos {
            sucesos.clear();
            self.paso(sucesos);
            for s in &*sucesos {
                match s {
                    Suceso::Emboca { hoyo, .. } => return Some((*hoyo, true, n as f32 * PASO)),
                    Suceso::Pierde(Motivo::Color(_, suyo)) => {
                        let hoyo = self.hoyos.iter().position(|h| h.color == *suyo)?;
                        return Some((hoyo, false, n as f32 * PASO));
                    }
                    _ => {}
                }
            }
        }
        None
    }

    /// Por dónde va a pasar una bola si nadie la toca.
    pub fn camino(&self, bola: usize, segundos: f32) -> Vec<Punto> {
        let mut t = self.sola(bola);
        let mut sucesos = Vec::new();
        let mut puntos = vec![self.bolas[bola].p];
        for n in 1..=(segundos / PASO) as usize {
            t.paso(&mut sucesos);
            let Some(b) = t.bolas.first() else { break };
            if n % 6 == 0 {
                puntos.push(b.p);
            }
        }
        puntos
    }

    /// Qué hacer con una bola, dejando ese tiempo para dibujar.
    pub fn consejo(&self, bola: usize, reflejos: f32) -> Option<Consejo> {
        let mut sucesos = Vec::new();
        let sola = self.sola(bola);
        let va = sola.clone().cae_en(6.0, &mut sucesos);
        if let Some((hoyo, true, _)) = va {
            return Some(Consejo::Deja { bola, hoyo });
        }
        // No hace falta tocarla hasta que se acerque al hoyo malo.
        let tope = va.map_or(3.2, |(_, _, cuando)| (cuando - 0.15).min(3.2));
        let mut mejor: Option<(f32, Consejo)> = None;
        for vuelta in 0..2 {
            let (mut t, mut lleva) = (sola.clone(), 0.0);
            while lleva < tope {
                for _ in 0..12 {
                    t.paso(&mut sucesos);
                }
                lleva += 12.0 * PASO;
                let Some(b) = t.bolas.first().copied() else { break };
                if lleva < reflejos {
                    continue;
                }
                // Primero, las que la mandan derecha al hoyo; si no hay, de lado a lado.
                let hoyos = self.hoyos.iter().filter(|h| h.color == b.color || b.color == Color::Gris);
                let va = unidad(b.v);
                let derechas = hoyos.map(|h| unidad(suma(unidad(suma(h.centro(), b.p, -1.0)), va, -1.0)));
                let normales: Vec<Punto> = if vuelta == 0 {
                    derechas.collect()
                } else {
                    (0..12).map(|i| (i as f32 * std::f32::consts::TAU / 12.0).sin_cos()).collect()
                };
                for n in normales {
                    if escalar(n, va) > -0.15 {
                        continue;
                    }
                    let medio = suma(b.p, n, -(RADIO + GROSOR));
                    let recta = (-n.1, n.0);
                    let (desde, hasta) = (suma(medio, recta, -0.9), suma(medio, recta, 0.9));
                    let mut prueba = sola.clone();
                    prueba.traza(desde, hasta);
                    if let Some((hoyo, true, cuando)) = prueba.cae_en(lleva + 4.0, &mut sucesos) {
                        if mejor.is_none_or(|m| cuando < m.0) {
                            mejor = Some((cuando, Consejo::Raya { bola, hoyo, desde, hasta }));
                        }
                    }
                }
                // Con una buena y pronta basta.
                if mejor.is_some_and(|m| m.0 < lleva + 2.0) {
                    return mejor.map(|m| m.1);
                }
            }
            if mejor.is_some() {
                break;
            }
        }
        mejor.map(|m| m.1)
    }

    pub fn escrito(&self) -> String {
        let n = |x: f32| (x * 1000.0).round() as i64;
        let faltan: Vec<String> = {
            let nuevo = Tintero::new(self.numero, self.nivel);
            (0..self.celdas.len()).filter(|i| self.celdas[*i] != nuevo.celdas[*i]).map(|i| i.to_string()).collect()
        };
        let mut texto = format!(
            "{} {} {} {} {} {} {} {} {} {} {}",
            self.numero,
            self.nivel as u8,
            n(self.queda),
            n(self.falta),
            self.cola.len(),
            self.puntos,
            self.rotos,
            self.metidas,
            self.azar,
            u8::from(self.reloj[0]),
            n(self.fase),
        );
        let _ = write!(texto, " r{}", faltan.join("-"));
        for b in &self.bolas {
            let (p, v) = (b.p, b.v);
            let _ = write!(texto, " {},{},{},{},{}", n(p.0), n(p.1), n(v.0), n(v.1), b.color as u8);
        }
        texto
    }

    pub fn leido(texto: &str) -> Option<Self> {
        let mut trozos = texto.split_whitespace();
        let mut entero = || trozos.next()?.parse::<u64>().ok();
        let numero = entero()?;
        let mut t = Tintero::new(numero, *Nivel::TODOS.get(entero()? as usize)?);
        let mil = |x: u64| x as f32 / 1000.0;
        (t.queda, t.falta) = (mil(entero()?).min(t.nivel.tiempo()), mil(entero()?).min(t.nivel.cada()));
        let cola = entero()? as usize;
        let salidas = t.cola.len().checked_sub(cola)?;
        t.cola.drain(..salidas);
        (t.puntos, t.rotos, t.metidas) = (entero()? as u32, entero()? as u32, entero()? as u32);
        t.azar = entero()?;
        let fase = entero()? == 1;
        t.reloj = [fase, !fase];
        t.fase = mil(entero()?);
        for i in trozos.next()?.strip_prefix('r')?.split('-').filter(|i| !i.is_empty()) {
            let i: usize = i.parse().ok()?;
            let celda = t.celdas.get_mut(i)?;
            if !matches!(celda, Celda::Grieta(_) | Celda::Cerrojo(_)) {
                return None;
            }
            *celda = Celda::Nada;
        }
        for bola in trozos {
            let n: Vec<i64> = bola.split(',').map(|n| n.parse().ok()).collect::<Option<_>>()?;
            let [x, y, vx, vy, color, ..] = n[..] else { return None };
            let mil = |x: i64| x as f32 / 1000.0;
            let dentro = |x: i64| (1000..(LADO as i64 - 1) * 1000).contains(&x);
            let rapida = (TOPE * t.nivel.rapidez() * 1000.0) as i64 + 1;
            if !dentro(x) || !dentro(y) || vx.abs() > rapida || vy.abs() > rapida {
                return None;
            }
            let color = *Color::TODOS.get(usize::try_from(color).ok()?)?;
            let (p, cual) = ((mil(x), mil(y)), t.bolas.len() as u8);
            t.bolas.push(Bola { cual, p, antes: p, v: (mil(vx), mil(vy)), color, edad: 1.0 });
        }
        (t.metidas as usize + t.bolas.len() + cola == t.nivel.bolas()).then_some(t)
    }
}
