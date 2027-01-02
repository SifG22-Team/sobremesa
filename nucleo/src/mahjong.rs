//! El Mahjong en solitario: 144 fichas apiladas que se quitan de dos en dos, siempre iguales y siempre libres.
//! Todas las partidas se reparten del revés, así que siempre hay al menos una manera de acabarlas.

use crate::baraja::Azar;
use std::collections::HashSet;
use std::str::FromStr;

pub const TOTAL: usize = 144;
/// Cuántas fichas distintas hay.
pub const CARAS: usize = 42;

/// Una ficha por su dibujo: 9 caracteres, 9 círculos, 9 bambúes, 4 vientos, 3 dragones, 4 flores y 4 estaciones.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Ficha(u8);

impl Ficha {
    pub fn new(cara: usize) -> Self {
        assert!(cara < CARAS, "no hay tantas fichas");
        Ficha(cara as u8)
    }

    /// Caracteres, círculos, bambúes, vientos, dragones, flores o estaciones.
    pub fn familia(self) -> usize {
        match self.0 {
            0..27 => self.0 as usize / 9,
            27..31 => 3,
            31..34 => 4,
            34..38 => 5,
            _ => 6,
        }
    }

    pub fn cara(self) -> usize {
        self.0 as usize
    }

    /// Las flores casan todas entre sí, y las estaciones también.
    fn clase(self) -> usize {
        match self.0 {
            n @ 0..=33 => n as usize,
            34..=37 => 34,
            _ => 35,
        }
    }

    pub fn casa(self, otra: Ficha) -> bool {
        self.clase() == otra.clase()
    }

    /// Las que se multiplican al quitarlas seguidas: los vientos por un lado, y las flores con las estaciones por otro.
    fn de_racha(self) -> Option<usize> {
        match self.familia() {
            3 => Some(0),
            5 | 6 => Some(1),
            _ => None,
        }
    }

    /// Si es de las que casan sin ser iguales.
    pub fn de_familia(self) -> bool {
        self.0 >= 34
    }

    /// El número que lleva, o la letra de su viento.
    pub fn marca(self) -> Option<&'static str> {
        const MARCAS: [&str; 13] = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "E", "S", "O", "N"];
        match self.0 {
            n @ 0..=26 => Some(MARCAS[n as usize % 9]),
            n @ 27..=30 => Some(MARCAS[n as usize - 18]),
            _ => None,
        }
    }

    /// Dos como esta: «los dos 3 de bambú».
    pub fn las_dos(self) -> String {
        let n = self.0 as usize;
        match n {
            0..=26 => format!("los dos {} de {}", n % 9 + 1, ["caracteres", "círculos", "bambú"][n / 9]),
            27..=30 => format!("los dos vientos del {}", ["este", "sur", "oeste", "norte"][n - 27]),
            31..=33 => format!("los dos dragones {}", ["rojos", "verdes", "blancos"][n - 31]),
            34..=37 => "las dos flores".into(),
            _ => "las dos estaciones".into(),
        }
    }
}

/// Cómo se apilan.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Forma {
    Tortuga,
    Dragon,
    Zorro,
    Castillo,
    Barco,
    Pulpo,
}

/// Una torre vista desde arriba: en cada sitio, cuántas fichas hay apiladas.
type Alturas = [&'static str; 8];
/// La cabeza, con sus cuernos, mira a la derecha; el lomo baja, da la vuelta y acaba en la cola.
const DRAGON: Alturas = [
    "..........1..1.",
    "..1221....2332.",
    ".233332..234443",
    ".23..333.333.2.",
    ".23...33333....",
    ".233...232....1",
    "..2333.....1221",
    "....11222211...",
];
/// La cara de frente: orejas, los dos ojos vacíos y el hocico.
const ZORRO: Alturas = [
    "..1.........1..",
    "..22.......22..",
    "..23333333332..",
    "..2.2344432.2..",
    "..22333433322..",
    "...223343322...",
    "....2233322....",
    "......222......",
];
/// De frente: dos torres con almenas, la del homenaje en medio y la puerta.
const CASTILLO: Alturas = [
    "...............",
    "2.2....1....2.2",
    "222...232...222",
    "232.1.232.1.232",
    "232111232111232",
    "232111222111232",
    "232111...111232",
    "232111...111232",
];
/// Un velero: dos velas, el palo y el casco.
const BARCO: Alturas = [
    "......22.......",
    ".....222.21....",
    "....2232.221...",
    "...22332.2221..",
    ".223332.22221..",
    ".......2.......",
    "133333333333331",
    "..23333333332..",
];
/// Solo la cabeza.
const PULPO: Alturas = [
    "......111......",
    ".....23332.....",
    ".....23332.....",
    ".....24442.....",
    ".....24442.....",
    ".....23432.....",
    ".....23332.....",
    "...............",
];

fn apiladas(alturas: Alturas) -> Vec<(i8, i8, i8, i8, i8)> {
    let mut bloques = Vec::new();
    for (y, fila) in (0..).step_by(2).zip(alturas) {
        for (x, n) in (0..).step_by(2).zip(fila.bytes()) {
            let pisos = n.saturating_sub(b'0') as i8;
            bloques.extend((0..pisos).map(|z| (x, y, 1, 1, z)));
        }
    }
    bloques
}

impl Forma {
    pub const TODAS: [Forma; 6] =
        [Forma::Tortuga, Forma::Dragon, Forma::Zorro, Forma::Castillo, Forma::Barco, Forma::Pulpo];

    pub fn nombre(self) -> &'static str {
        ["Tortuga", "Dragón", "Zorro", "Castillo", "Barco", "Pulpo"][self as usize]
    }

    /// Bloques de fichas: dónde empiezan, en medias fichas, cuántas a lo ancho y a lo alto, y en qué piso.
    fn bloques(self) -> Vec<(i8, i8, i8, i8, i8)> {
        let filas = |desde: i8, piso: i8, anchos: &[i8]| {
            let una = |(i, n): (usize, &i8)| (14 - n, desde + 2 * i as i8, *n, 1, piso);
            anchos.iter().enumerate().map(una).collect::<Vec<_>>()
        };
        match self {
            Forma::Tortuga => {
                let mut v = filas(0, 0, &[12, 8, 10, 12, 12, 10, 8, 12]);
                v.extend([(0, 7, 1, 1, 0), (26, 7, 1, 1, 0), (28, 7, 1, 1, 0)]);
                v.extend([(8, 2, 6, 6, 1), (10, 4, 4, 4, 2), (12, 6, 2, 2, 3), (13, 7, 1, 1, 4)]);
                v
            }
            Forma::Dragon => apiladas(DRAGON),
            Forma::Zorro => apiladas(ZORRO),
            Forma::Castillo => apiladas(CASTILLO),
            Forma::Barco => apiladas(BARCO),
            Forma::Pulpo => {
                let mut v = apiladas(PULPO);
                // Los brazos de la izquierda, de la cabeza a la punta, que se repiten a la derecha.
                for alto in [[2, 1, 0, 1, 2], [5, 4, 4, 4, 5], [9, 10, 10, 10, 9], [12, 13, 14, 13, 12]] {
                    for (i, y) in (0..).zip(alto) {
                        let x = 8 - 2 * i;
                        let pisos = if i < 2 { 2 } else { 1 };
                        v.extend((0..pisos).flat_map(|z| [(x, y, 1, 1, z), (28 - x, y, 1, 1, z)]));
                    }
                }
                v
            }
        }
    }

    pub fn huecos(self) -> Vec<Hueco> {
        let de = |(x, y, ancho, alto, z): (i8, i8, i8, i8, i8)| {
            (0..alto).flat_map(move |j| (0..ancho).map(move |i| Hueco { x: x + 2 * i, y: y + 2 * j, z }))
        };
        self.bloques().into_iter().flat_map(de).collect()
    }
}

/// El sitio de una ficha. Cada una ocupa dos medias fichas a lo ancho y dos a lo alto.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Hueco {
    pub x: i8,
    pub y: i8,
    pub z: i8,
}

pub type Pareja = (usize, usize);

/// Un conjunto de sitios.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Debug)]
struct Sitios([u64; 3]);

impl Sitios {
    fn todos() -> Self {
        (0..TOTAL).collect()
    }

    fn tiene(&self, i: usize) -> bool {
        self.0[i / 64] >> (i % 64) & 1 == 1
    }

    fn pon(&mut self, i: usize) {
        self.0[i / 64] |= 1 << (i % 64);
    }

    fn quita(&mut self, i: usize) {
        self.0[i / 64] &= !(1 << (i % 64));
    }

    fn cruza(&self, otro: &Sitios) -> bool {
        (0..3).any(|k| self.0[k] & otro.0[k] != 0)
    }

    fn cuantos(&self) -> usize {
        self.0.iter().map(|n| n.count_ones() as usize).sum()
    }

    fn cada_uno(self) -> impl Iterator<Item = usize> {
        (0..TOTAL).filter(move |i| self.tiene(*i))
    }
}

impl FromIterator<usize> for Sitios {
    fn from_iter<I: IntoIterator<Item = usize>>(sitios: I) -> Self {
        let mut s = Sitios::default();
        sitios.into_iter().for_each(|i| s.pon(i));
        s
    }
}

/// Quién estorba a quién.
#[derive(Clone, Debug)]
struct Plano {
    huecos: Vec<Hueco>,
    encima: Vec<Sitios>,
    izquierda: Vec<Sitios>,
    derecha: Vec<Sitios>,
    /// Las que están encima, las que están encima de esas…
    sobre: Vec<Sitios>,
    /// Las que hay que quitar para llegar a cada una: las de su fila, a los dos lados, y las que tiene justo encima.
    hasta: Vec<Sitios>,
    /// Las que están libres antes de empezar.
    de_salida: Sitios,
    /// A cuáles puede dejar libres cada una.
    estorba: Vec<Vec<usize>>,
}

impl Plano {
    fn new(forma: Forma) -> Self {
        let huecos = forma.huecos();
        let de = |cerca: &dyn Fn(&Hueco, &Hueco) -> bool| -> Vec<Sitios> {
            huecos.iter().map(|h| (0..huecos.len()).filter(|k| cerca(h, &huecos[*k])).collect()).collect()
        };
        let encima = de(&|h, o| o.z == h.z + 1 && (o.x - h.x).abs() < 2 && (o.y - h.y).abs() < 2);
        let izquierda = de(&|h, o| o.z == h.z && o.x == h.x - 2 && (o.y - h.y).abs() < 2);
        let derecha = de(&|h, o| o.z == h.z && o.x == h.x + 2 && (o.y - h.y).abs() < 2);
        let mut sobre = encima.clone();
        // De arriba abajo, para que las de encima ya sepan las suyas.
        let mut orden: Vec<usize> = (0..huecos.len()).collect();
        orden.sort_by_key(|i| -huecos[*i].z);
        for i in orden {
            for k in encima[i].cada_uno() {
                for n in 0..3 {
                    sobre[i].0[n] |= sobre[k].0[n];
                }
            }
        }
        let estorba = (0..huecos.len())
            .map(|i| {
                let la_mia = |k: &usize| encima[*k].tiene(i) || izquierda[*k].tiene(i) || derecha[*k].tiene(i);
                (0..huecos.len()).filter(la_mia).collect()
            })
            .collect();
        let seguidas = |i: usize, lado: &[Sitios]| {
            let (mut todas, mut por_mirar) = (Sitios::default(), vec![i]);
            while let Some(i) = por_mirar.pop() {
                for k in lado[i].cada_uno().filter(|k| !todas.tiene(*k)).collect::<Vec<_>>() {
                    todas.pon(k);
                    por_mirar.push(k);
                }
            }
            todas
        };
        let hasta = (0..huecos.len())
            .map(|i| {
                let h = &huecos[i];
                let tapa = |o: &Hueco| o.z > h.z && (o.x - h.x).abs() < 2 && (o.y - h.y).abs() < 2;
                let mut todas: Sitios = (0..huecos.len()).filter(|k| tapa(&huecos[*k])).collect();
                for lado in [&izquierda, &derecha] {
                    let suyas = seguidas(i, lado);
                    (0..3).for_each(|n| todas.0[n] |= suyas.0[n]);
                }
                todas
            })
            .collect();
        let mut plano =
            Plano { huecos, encima, izquierda, derecha, sobre, hasta, de_salida: Sitios::default(), estorba };
        plano.de_salida = (0..TOTAL).filter(|i| plano.libre(*i, &Sitios::todos())).collect();
        plano
    }

    fn libre(&self, i: usize, quedan: &Sitios) -> bool {
        quedan.tiene(i)
            && !self.encima[i].cruza(quedan)
            && !(self.izquierda[i].cruza(quedan) && self.derecha[i].cruza(quedan))
    }

    /// Cuántas quedarían libres al quitar esas dos.
    fn destapa(&self, (a, b): Pareja, quedan: &Sitios) -> usize {
        let mut luego = *quedan;
        luego.quita(a);
        luego.quita(b);
        let nueva = |i: &&usize| self.libre(**i, &luego) && !self.libre(**i, quedan);
        let (de_a, de_b) = (&self.estorba[a], &self.estorba[b]);
        de_a.iter().chain(de_b.iter().filter(|i| !de_a.contains(i))).filter(nueva).count()
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Salida {
    /// Se puede acabar quitando estas parejas.
    Si(Vec<Pareja>),
    No,
    /// Se ha llegado al límite sin saberlo.
    Dudosa,
}

/// Por qué no se puede coger una ficha.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Estorbo {
    Encima,
    LosLados,
}

/// Por qué conviene quitar una pareja.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Motivo {
    /// No queda ninguna otra igual que esté atrapada: no se pierde nada.
    Todas,
    /// Deja libres unas cuantas más.
    Destapa(usize),
    /// Es de las que llevan al final.
    Camino,
}

#[derive(Clone, Debug)]
pub struct Mahjong {
    pub numero: u64,
    pub forma: Forma,
    plano: Plano,
    fichas: Vec<Ficha>,
    quedan: Sitios,
    hechas: Vec<Pareja>,
    /// Los puntos que se llevan, y los que había antes de cada pareja.
    puntos: u32,
    antes: Vec<u32>,
    deshechas: Vec<Pareja>,
    /// Una manera de acabar desde aquí, si se conoce, y la que se conocía antes de cada jugada.
    camino: Option<Vec<Pareja>>,
    caminos: Vec<Option<Vec<Pareja>>>,
    segundos: u32,
}

impl Mahjong {
    pub fn new(numero: u64, forma: Forma) -> Self {
        let plano = Plano::new(forma);
        let mut azar = Azar::new(numero);
        let mut parejas: Vec<[Ficha; 2]> = Vec::with_capacity(TOTAL / 2);
        for cara in 0..34 {
            parejas.extend([[Ficha(cara); 2]; 2]);
        }
        for familia in [34, 38] {
            let mut cuatro = [0, 1, 2, 3].map(|n| Ficha(familia + n));
            azar.barajar(&mut cuatro);
            parejas.extend([[cuatro[0], cuatro[1]], [cuatro[2], cuatro[3]]]);
        }
        loop {
            // Se vacía la mesa al azar y se pone una pareja en cada dos sitios que salen juntos.
            azar.barajar(&mut parejas);
            let mut quedan = Sitios::todos();
            let mut fichas = vec![Ficha(0); TOTAL];
            let mut camino = Vec::with_capacity(TOTAL / 2);
            for iguales in &parejas {
                let mut libres: Vec<usize> = quedan.cada_uno().filter(|i| plano.libre(*i, &quedan)).collect();
                if libres.len() < 2 {
                    break;
                }
                let a = libres.swap_remove(azar.hasta(libres.len()));
                let b = libres[azar.hasta(libres.len())];
                (fichas[a], fichas[b]) = (iguales[0], iguales[1]);
                quedan.quita(a);
                quedan.quita(b);
                camino.push((a, b));
            }
            if camino.len() == TOTAL / 2 {
                let (hechas, antes, deshechas, caminos) = Default::default();
                let (quedan, camino) = (Sitios::todos(), Some(camino));
                return Mahjong {
                    numero,
                    forma,
                    plano,
                    fichas,
                    quedan,
                    hechas,
                    puntos: 0,
                    antes,
                    deshechas,
                    camino,
                    caminos,
                    segundos: 0,
                };
            }
        }
    }

    pub fn huecos(&self) -> &[Hueco] {
        &self.plano.huecos
    }

    pub fn ficha(&self, i: usize) -> Ficha {
        self.fichas[i]
    }

    pub fn esta(&self, i: usize) -> bool {
        self.quedan.tiene(i)
    }

    pub fn libre(&self, i: usize) -> bool {
        self.plano.libre(i, &self.quedan)
    }

    pub fn estorbo(&self, i: usize) -> Option<Estorbo> {
        if self.libre(i) || !self.esta(i) {
            return None;
        }
        Some(if self.plano.encima[i].cruza(&self.quedan) { Estorbo::Encima } else { Estorbo::LosLados })
    }

    pub fn casan(&self, a: usize, b: usize) -> bool {
        a != b && self.fichas[a].casa(self.fichas[b])
    }

    /// Cuántas parejas faltan.
    pub fn faltan(&self) -> usize {
        self.quedan.cuantos() / 2
    }

    pub fn hechas(&self) -> &[Pareja] {
        &self.hechas
    }

    pub fn ganada(&self) -> bool {
        self.faltan() == 0
    }

    /// Todas las que se pueden quitar ahora mismo.
    pub fn parejas(&self) -> Vec<Pareja> {
        let libres: Vec<usize> = (0..TOTAL).filter(|i| self.libre(*i)).collect();
        let con = |(n, &a): (usize, &usize)| {
            libres[n + 1..].iter().filter(move |b| self.casan(a, **b)).map(move |b| (a, *b)).collect::<Vec<_>>()
        };
        libres.iter().enumerate().flat_map(con).collect()
    }

    pub fn atascada(&self) -> bool {
        !self.ganada() && self.parejas().is_empty()
    }

    pub fn vale(&self, (a, b): Pareja) -> bool {
        self.libre(a) && self.libre(b) && self.casan(a, b)
    }

    pub fn quitar(&mut self, pareja: Pareja) -> bool {
        if !self.vale(pareja) {
            return false;
        }
        self.deshechas.clear();
        self.aplicar(pareja);
        true
    }

    fn aplicar(&mut self, pareja: Pareja) {
        let sigue = self.camino.as_ref().and_then(|c| self.sin(c, pareja));
        self.caminos.push(std::mem::replace(&mut self.camino, sigue));
        self.quedan.quita(pareja.0);
        self.quedan.quita(pareja.1);
        self.hechas.push(pareja);
        self.antes.push(self.puntos);
        self.puntos += self.vale_ahora(pareja);
    }

    /// Lo que vale una ficha recién quitada: un punto, y otro por cada una que hubo que quitar para llegar a ella.
    fn valor(&self, i: usize) -> u32 {
        if self.plano.de_salida.tiene(i) {
            return 1;
        }
        let hasta = self.plano.hasta[i];
        1 + (0..3).map(|k| (hasta.0[k] & !self.quedan.0[k]).count_ones()).sum::<u32>()
    }

    /// Los puntos de la última pareja, con lo que gana por ir detrás de otras parecidas.
    fn vale_ahora(&self, (a, b): Pareja) -> u32 {
        let ficha = self.fichas[a];
        let veces = match ficha.de_racha() {
            Some(cual) => {
                let sigue = |p: &&Pareja| self.fichas[p.0].de_racha() == Some(cual);
                [1, 4, 8, 16][self.hechas.iter().rev().take_while(sigue).count().clamp(1, 4) - 1]
            }
            None => {
                let otra = self.hechas.iter().rev().nth(1);
                1 + u32::from(otra.is_some_and(|p| self.fichas[p.0].casa(ficha)))
            }
        };
        (self.valor(a) + self.valor(b)) * veces + (self.racha() - 1).min(5)
    }

    /// Lo que se sumó con la última pareja.
    pub fn ultimos_puntos(&self) -> u32 {
        self.puntos - self.antes.last().copied().unwrap_or(self.puntos)
    }

    /// El mismo camino cuando esa pareja ya no está, si sigue valiendo.
    fn sin(&self, camino: &[Pareja], (a, b): Pareja) -> Option<Vec<Pareja>> {
        let con = |p: &Pareja| p.0 == a || p.1 == a || p.0 == b || p.1 == b;
        let tocan: Vec<usize> = (0..camino.len()).filter(|i| con(&camino[*i])).collect();
        let mut resto: Vec<Pareja> = camino.iter().copied().filter(|p| !con(p)).collect();
        let [i, j] = tocan[..] else {
            // Iban juntas: quitarlas antes solo deja más sitio.
            return Some(resto);
        };
        let otra = |p: Pareja| if p.0 == a || p.0 == b { p.1 } else { p.0 };
        let sueltas = (otra(camino[i]), otra(camino[j]));
        let mut quedan = self.quedan;
        quedan.quita(a);
        quedan.quita(b);
        // Las dos que se quedan sin pareja se juntan, lo antes que se pueda.
        (i..=j - 1).find_map(|donde| {
            resto.insert(donde, sueltas);
            let vale = self.acaba(&resto, quedan);
            if vale {
                return Some(resto.clone());
            }
            resto.remove(donde);
            None
        })
    }

    fn acaba(&self, camino: &[Pareja], mut quedan: Sitios) -> bool {
        for &(a, b) in camino {
            if !self.plano.libre(a, &quedan) || !self.plano.libre(b, &quedan) {
                return false;
            }
            quedan.quita(a);
            quedan.quita(b);
        }
        quedan == Sitios::default()
    }

    pub fn deshacer(&mut self) -> Option<Pareja> {
        let pareja = self.hechas.pop()?;
        self.quedan.pon(pareja.0);
        self.quedan.pon(pareja.1);
        self.camino = self.caminos.pop().flatten();
        self.puntos = self.antes.pop().unwrap_or(0);
        self.deshechas.push(pareja);
        Some(pareja)
    }

    pub fn rehacer(&mut self) -> Option<Pareja> {
        let pareja = self.deshechas.pop()?;
        self.aplicar(pareja);
        Some(pareja)
    }

    pub fn se_puede_rehacer(&self) -> bool {
        !self.deshechas.is_empty()
    }

    /// Una manera de acabar desde aquí, si se conoce.
    pub fn camino(&self) -> Option<&[Pareja]> {
        self.camino.as_deref()
    }

    /// Apunta un camino encontrado por `buscar`.
    pub fn apuntar(&mut self, camino: Vec<Pareja>) {
        if self.acaba(&camino, self.quedan) {
            self.camino = Some(camino);
        }
    }

    /// Cuántas hay que deshacer para volver a donde se sabía cómo acabar.
    pub fn hasta_la_salida(&self) -> usize {
        self.caminos.iter().rev().position(|c| c.is_some()).map_or(0, |n| n + 1)
    }

    pub fn motivo(&self, pareja: Pareja) -> Motivo {
        let iguales: Vec<usize> =
            self.quedan.cada_uno().filter(|i| self.fichas[*i].casa(self.fichas[pareja.0])).collect();
        match self.plano.destapa(pareja, &self.quedan) {
            _ if iguales.iter().all(|i| self.libre(*i)) => Motivo::Todas,
            0 => Motivo::Camino,
            n => Motivo::Destapa(n),
        }
    }

    /// Las parejas que se pueden quitar ya sin perder la salida, de la que más fichas libera a la que menos.
    /// Si no se conoce ninguna salida, todas las que haya.
    pub fn consejos(&self) -> Vec<(Pareja, Motivo)> {
        let mut parejas = match &self.camino {
            Some(camino) => camino.iter().copied().filter(|p| self.vale(*p)).collect(),
            None => self.parejas(),
        };
        parejas.sort_by_key(|p| std::cmp::Reverse(self.plano.destapa(*p, &self.quedan)));
        parejas.into_iter().map(|p| (p, self.motivo(p))).collect()
    }

    /// Mira si aún se puede acabar, probando como mucho `tope` posiciones.
    pub fn buscar(&self, tope: usize) -> Salida {
        if let Some(camino) = &self.camino {
            return Salida::Si(camino.clone());
        }
        let mut b = Busca { m: self, vistas: HashSet::new(), tope, camino: Vec::new() };
        match b.desde(self.quedan) {
            Some(true) => Salida::Si(b.camino),
            Some(false) => Salida::No,
            None => Salida::Dudosa,
        }
    }

    /// Cuántas de la misma familia se llevan seguidas.
    pub fn racha(&self) -> u32 {
        let familia = |p: &Pareja| self.fichas[p.0].familia();
        let Some(ultima) = self.hechas.last().map(familia) else { return 0 };
        self.hechas.iter().rev().take_while(|p| familia(p) == ultima).count() as u32
    }

    /// Cuanto más enterrada estaba una ficha, más vale. Cada pareja de la misma familia que la anterior suma algo más,
    /// las cuatro iguales seguidas valen el doble, y los vientos, y las flores con las estaciones, hasta dieciséis veces.
    pub fn puntos(&self) -> u32 {
        self.puntos
    }

    pub fn segundos(&self) -> u32 {
        self.segundos
    }

    pub fn tic(&mut self) {
        self.segundos += 1;
    }

    pub fn escrito(&self) -> String {
        let hechas: Vec<String> = self.hechas.iter().map(|(a, b)| format!("{a}-{b}")).collect();
        format!("{} {} {} {}", self.numero, self.forma as u8, self.segundos, hechas.join(" "))
    }

    pub fn leido(texto: &str) -> Option<Self> {
        let mut trozos = texto.split_whitespace();
        let numero = trozos.next()?.parse().ok()?;
        let forma = *Forma::TODAS.get(usize::from_str(trozos.next()?).ok()?)?;
        let mut m = Mahjong::new(numero, forma);
        m.segundos = trozos.next()?.parse().ok()?;
        for t in trozos {
            let (a, b) = t.split_once('-')?;
            let pareja = (a.parse().ok()?, b.parse().ok()?);
            if pareja.0 >= TOTAL || pareja.1 >= TOTAL || !m.quitar(pareja) {
                return None;
            }
        }
        Some(m)
    }
}

struct Busca<'a> {
    m: &'a Mahjong,
    vistas: HashSet<Sitios>,
    tope: usize,
    camino: Vec<Pareja>,
}

impl Busca<'_> {
    /// `None` si se ha llegado al límite.
    fn desde(&mut self, mut quedan: Sitios) -> Option<bool> {
        let (m, antes) = (self.m, self.camino.len());
        // Si todas las de una clase están libres, quitarlas no cuesta nada: no hace falta probar otra cosa.
        let opciones = loop {
            if quedan == Sitios::default() {
                return Some(true);
            }
            let mut de_cada: [(Vec<usize>, Vec<usize>); 36] = std::array::from_fn(|_| Default::default());
            for i in quedan.cada_uno() {
                let (todas, libres) = &mut de_cada[m.fichas[i].clase()];
                todas.push(i);
                if m.plano.libre(i, &quedan) {
                    libres.push(i);
                }
            }
            // Las dos últimas, una debajo de la otra: ya no salen.
            let muerta =
                |t: &[usize]| matches!(t, [a, b] if m.plano.sobre[*a].tiene(*b) || m.plano.sobre[*b].tiene(*a));
            if de_cada.iter().any(|(todas, _)| muerta(todas)) {
                self.camino.truncate(antes);
                return Some(false);
            }
            let mut alguna = false;
            for (todas, libres) in &de_cada {
                if !todas.is_empty() && todas.len() == libres.len() {
                    for &[a, b] in todas.as_chunks::<2>().0 {
                        quedan.quita(a);
                        quedan.quita(b);
                        self.camino.push((a, b));
                    }
                    alguna = true;
                }
            }
            if !alguna {
                break de_cada;
            }
        };
        if !self.vistas.insert(quedan) {
            self.camino.truncate(antes);
            return Some(false);
        }
        if self.vistas.len() > self.tope {
            return None;
        }
        let mut parejas: Vec<(usize, Pareja)> = Vec::new();
        for (_, libres) in &opciones {
            for (n, &a) in libres.iter().enumerate() {
                parejas.extend(libres[n + 1..].iter().map(|&b| (m.plano.destapa((a, b), &quedan), (a, b))));
            }
        }
        parejas.sort_by_key(|p| std::cmp::Reverse(p.0));
        for (_, (a, b)) in parejas {
            let mut luego = quedan;
            luego.quita(a);
            luego.quita(b);
            self.camino.push((a, b));
            match self.desde(luego) {
                Some(false) => self.camino.pop(),
                fin => return fin,
            };
        }
        self.camino.truncate(antes);
        Some(false)
    }
}
