//! El buscador del Spider. Las posiciones son demasiadas para mirarlas todas, así que avanza por tramos, de un
//! reparto al siguiente, quedándose en cada paso con las más prometedoras.

use crate::baraja::{revolver, Carta};
use crate::partida::{Jugada, Mesa, Sitio};
use crate::salida::Salida;
use crate::spider::{BASES, COLUMNAS};
use std::collections::HashSet;
use std::hash::{BuildHasherDefault, Hasher};

/// Una posición, en poco sitio: las columnas van seguidas, una detrás de otra.
#[derive(Clone)]
struct Pos {
    cartas: [u8; 104],
    largo: [u8; COLUMNAS],
    tapadas: [u8; COLUMNAS],
    /// Repartos que quedan.
    quedan: u8,
    hechas: u8,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Paso {
    Repartir,
    Mover { de: u8, a: u8, cuantas: u8 },
}

fn valor(c: u8) -> u8 {
    c % 13 + 1
}

/// Si `c` sigue a `en` en la escalera de su palo.
fn sigue(c: u8, en: u8) -> bool {
    c + 1 == en && c % 13 != 12
}

/// Lo que vale cada cosa al comparar posiciones. Los números salen de probar miles de partidas de cuatro palos.
mod vale {
    pub const HECHA: i32 = 784;
    pub const VACIA: i32 = 120;
    pub const OTRA_VACIA: i32 = 36;
    /// Dos cartas seguidas del mismo palo, y un poco más por cada una que alarga la escalera.
    pub const JUNTA: i32 = 48;
    pub const RACHA: i32 = 4;
    pub const REY_AL_FONDO: i32 = 48;
    // Lo que sigue resta.
    pub const TAPADA: i32 = 48;
    pub const HONDA: i32 = 4;
    /// Cada trozo que habría que mover por separado, y si está encima de cartas tapadas.
    pub const TROZO: i32 = 4;
    pub const ESTORBA: i32 = 8;
    /// Dos cartas que no van seguidas, y si la de encima es la mayor.
    pub const CORTE: i32 = 12;
    pub const AL_REVES: i32 = 4;
    pub const REY_ENCIMA: i32 = 44;
}

impl Pos {
    fn new(mesa: &Mesa) -> Self {
        let mut pos = Pos {
            cartas: [0; 104],
            largo: [0; COLUMNAS],
            tapadas: [0; COLUMNAS],
            quedan: (mesa.mazo.len() / COLUMNAS) as u8,
            hechas: mesa.bases.iter().filter(|b| !b.is_empty()).count() as u8,
        };
        let mut n = 0;
        for (i, columna) in mesa.columnas.iter().enumerate() {
            for c in columna.tapadas.iter().chain(&columna.vistas) {
                pos.cartas[n] = c.cara() as u8;
                n += 1;
            }
            pos.largo[i] = (columna.tapadas.len() + columna.vistas.len()) as u8;
            pos.tapadas[i] = columna.tapadas.len() as u8;
        }
        pos
    }

    fn desde(&self, columna: usize) -> usize {
        self.largo[..columna].iter().map(|&n| n as usize).sum()
    }

    fn total(&self) -> usize {
        self.desde(COLUMNAS)
    }

    /// Quita las `cuantas` de encima de una columna.
    fn quitar(&mut self, columna: usize, cuantas: usize) {
        let fin = self.desde(columna + 1);
        let total = self.total();
        self.cartas.copy_within(fin..total, fin - cuantas);
        self.largo[columna] -= cuantas as u8;
        if self.tapadas[columna] == self.largo[columna] {
            self.tapadas[columna] = self.tapadas[columna].saturating_sub(1);
        }
    }

    fn poner(&mut self, columna: usize, cartas: &[u8]) {
        let fin = self.desde(columna + 1);
        let total = self.total();
        self.cartas.copy_within(fin..total, fin + cartas.len());
        self.cartas[fin..fin + cartas.len()].copy_from_slice(cartas);
        self.largo[columna] += cartas.len() as u8;
    }

    /// Cuántas de encima van seguidas y son del mismo palo.
    fn tira(&self, desde: usize, columna: usize) -> usize {
        let cartas = &self.cartas[desde + self.tapadas[columna] as usize..desde + self.largo[columna] as usize];
        if cartas.is_empty() {
            return 0;
        }
        1 + cartas.windows(2).rev().take_while(|p| sigue(p[1], p[0])).count()
    }

    /// Si la columna acaba en una escalera entera, la retira.
    fn recoger(&mut self, columna: usize) {
        if self.tira(self.desde(columna), columna) >= 13 {
            self.quitar(columna, 13);
            self.hechas += 1;
        }
    }

    fn sin_huecos(&self) -> bool {
        self.largo.iter().all(|&n| n > 0)
    }

    fn dar(&mut self, paso: Paso, repartos: &[[u8; COLUMNAS]]) {
        match paso {
            Paso::Repartir => {
                let cartas = repartos[repartos.len() - self.quedan as usize];
                self.quedan -= 1;
                for (i, c) in cartas.into_iter().enumerate() {
                    self.poner(i, &[c]);
                    self.recoger(i);
                }
            }
            Paso::Mover { de, a, cuantas } => {
                let (de, a, n) = (de as usize, a as usize, cuantas as usize);
                let fin = self.desde(de + 1);
                let mut cogidas = [0; 13];
                cogidas[..n].copy_from_slice(&self.cartas[fin - n..fin]);
                self.quitar(de, n);
                self.poner(a, &cogidas[..n]);
                self.recoger(a);
            }
        }
    }

    fn vale(&self, paso: Paso) -> bool {
        match paso {
            Paso::Repartir => self.quedan > 0 && self.sin_huecos(),
            Paso::Mover { de, a, cuantas } => {
                let (de, a, n) = (de as usize, a as usize, cuantas as usize);
                let (desde, fin) = (self.desde(de), self.desde(a + 1));
                self.tira(desde, de) >= n
                    && (self.largo[a] == 0
                        || valor(self.cartas[fin - 1]) == valor(self.cartas[desde + self.largo[de] as usize - n]) + 1)
            }
        }
    }

    /// Todo lo que se puede mover. De las columnas vacías basta con la primera.
    fn pasos(&self, pasos: &mut Vec<Paso>) {
        pasos.clear();
        let mut encima = [0u8; COLUMNAS];
        let mut desde = 0;
        for (i, arriba) in encima.iter_mut().enumerate() {
            desde += self.largo[i] as usize;
            *arriba = if self.largo[i] > 0 { self.cartas[desde - 1] } else { u8::MAX };
        }
        let vacia = encima.iter().position(|&c| c == u8::MAX);
        let mut desde = 0;
        for de in 0..COLUMNAS {
            let n = self.largo[de] as usize;
            let tira = self.tira(desde, de);
            for cuantas in 1..=tira {
                let primera = self.cartas[desde + n - cuantas];
                for (a, &c) in encima.iter().enumerate() {
                    if a != de && c != u8::MAX && valor(c) == valor(primera) + 1 {
                        pasos.push(Paso::Mover { de: de as u8, a: a as u8, cuantas: cuantas as u8 });
                    }
                }
                // Llevar una columna entera a otra vacía no cambia nada.
                if let Some(a) = vacia.filter(|_| cuantas < n) {
                    pasos.push(Paso::Mover { de: de as u8, a: a as u8, cuantas: cuantas as u8 });
                }
            }
            desde += n;
        }
    }

    /// Lo que promete la posición y un número que la distingue de las demás.
    fn mirar(&self) -> (i32, u64) {
        let mut p = self.hechas as i32 * vale::HECHA;
        let mut huella = 0u64;
        let mut desde = 0;
        let mut vacias = 0;
        for i in 0..COLUMNAS {
            let (n, t) = (self.largo[i] as usize, self.tapadas[i] as usize);
            let cartas = &self.cartas[desde..desde + n];
            desde += n;
            let mut k = t as u64 + 1;
            for &c in cartas {
                k = (k.rotate_left(7) ^ (c as u64 + 1)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
            }
            // Mientras quede algo por repartir importa qué columna es cada una.
            huella = huella.wrapping_add(revolver(if self.quedan > 0 { k ^ (i as u64) << 56 } else { k }));
            if n == 0 {
                p += if vacias == 0 { vale::VACIA } else { vale::OTRA_VACIA };
                vacias += 1;
                continue;
            }
            p -= t as i32 * vale::TAPADA + (t * t) as i32 * vale::HONDA;
            let (mut racha, mut trozos) = (0, 1);
            for par in cartas[t..].windows(2) {
                let (abajo, arriba) = (par[0], par[1]);
                if sigue(arriba, abajo) {
                    racha += 1;
                    p += vale::JUNTA + racha * vale::RACHA;
                    continue;
                }
                racha = 0;
                trozos += 1;
                if valor(arriba) + 1 != valor(abajo) {
                    p -= vale::CORTE;
                    if valor(arriba) > valor(abajo) {
                        p -= vale::AL_REVES + (valor(arriba) - valor(abajo)) as i32 * 3 / 2;
                    }
                    if valor(arriba) == 13 {
                        p -= vale::REY_ENCIMA;
                    }
                }
            }
            p -= trozos * if t > 0 { vale::ESTORBA } else { vale::TROZO };
            if t == 0 && valor(cartas[0]) == 13 {
                p += vale::REY_AL_FONDO;
            }
        }
        (p, revolver(huella ^ (self.quedan as u64) << 8 ^ self.hechas as u64))
    }
}

/// Las huellas ya vienen revueltas: no hace falta volver a hacerlo.
#[derive(Default)]
struct Directo(u64);

impl Hasher for Directo {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, _: &[u8]) {
        unreachable!("solo se guardan huellas")
    }
    fn write_u64(&mut self, n: u64) {
        self.0 = n;
    }
}

type Vistas = HashSet<u64, BuildHasherDefault<Directo>>;

#[derive(Clone)]
struct Nodo {
    promesa: i32,
    /// El último paso con el que se llegó, en la lista de todos.
    paso: u32,
    pos: Pos,
}

/// Se queda con los `n` mejores.
fn mejores(nodos: &mut Vec<Nodo>, n: usize) {
    if nodos.len() > n {
        nodos.select_nth_unstable_by_key(n, |x| std::cmp::Reverse(x.promesa));
        nodos.truncate(n);
    }
}

struct Busca<'a> {
    repartos: Vec<[u8; COLUMNAS]>,
    /// Cada paso con el anterior a él, para poder volver sobre el camino.
    pasos: Vec<(u32, Paso)>,
    vistas: Vistas,
    limite: usize,
    sigue: &'a dyn Fn() -> bool,
    /// Si se ha dejado algo sin mirar: entonces no se puede asegurar que no haya salida.
    podada: bool,
}

impl<'a> Busca<'a> {
    fn new(mesa: &Mesa, limite: usize, sigue: &'a dyn Fn() -> bool) -> Self {
        let mazo: Vec<u8> = mesa.mazo.iter().rev().map(|c: &Carta| c.cara() as u8).collect();
        let repartos = mazo.as_chunks().0.to_vec();
        Busca { repartos, pasos: Vec::new(), vistas: Vistas::default(), limite, sigue, podada: false }
    }

    fn hijo(&mut self, nodo: &Nodo, paso: Paso) -> Option<Nodo> {
        let mut pos = nodo.pos.clone();
        pos.dar(paso, &self.repartos);
        let (promesa, huella) = pos.mirar();
        self.vistas.insert(huella).then(|| {
            self.pasos.push((nodo.paso, paso));
            Nodo { promesa, paso: self.pasos.len() as u32 - 1, pos }
        })
    }

    /// Con las `ancho` mejores en cada paso. Devuelve el último paso, si gana.
    fn intento(&mut self, inicio: &Pos, ancho: usize) -> Option<u32> {
        self.pasos = vec![(0, Paso::Repartir)];
        self.vistas.clear();
        self.podada = false;
        let (promesa, huella) = inicio.mirar();
        self.vistas.insert(huella);
        let mut capa = vec![Nodo { promesa, paso: 0, pos: inicio.clone() }];
        let mut lista = Vec::new();
        loop {
            // Un tramo: mover sin repartir hasta que no salga nada nuevo.
            let quedan = capa.first()?.pos.quedan;
            let mut listas: Vec<Nodo> = Vec::new();
            let (mut mejor, mut sin_mejorar) = (i32::MIN, 0);
            while !capa.is_empty() {
                if quedan > 0 {
                    listas.extend(capa.iter().filter(|n| n.pos.sin_huecos()).cloned());
                    if listas.len() > ancho * 8 {
                        mejores(&mut listas, ancho * 4);
                        self.podada = true;
                    }
                }
                let mut hijos = Vec::with_capacity(ancho * 8);
                for nodo in &capa {
                    nodo.pos.pasos(&mut lista);
                    for &paso in &lista {
                        let Some(hijo) = self.hijo(nodo, paso) else { continue };
                        if hijo.pos.hechas as usize == BASES {
                            return Some(hijo.paso);
                        }
                        hijos.push(hijo);
                    }
                }
                if self.pasos.len() > self.limite || !(self.sigue)() {
                    self.podada = true;
                    return None;
                }
                self.podada |= hijos.len() > ancho;
                mejores(&mut hijos, ancho);
                capa = hijos;
                let ahora = capa.iter().map(|n| n.promesa).max().unwrap_or(i32::MIN);
                if ahora > mejor {
                    (mejor, sin_mejorar) = (ahora, 0);
                } else {
                    sin_mejorar += 1;
                    if sin_mejorar > 12 {
                        self.podada = true;
                        break;
                    }
                }
            }
            if quedan == 0 {
                return None;
            }
            capa = listas.iter().filter_map(|nodo| self.hijo(nodo, Paso::Repartir)).collect();
            if let Some(ganada) = capa.iter().find(|n| n.pos.hechas as usize == BASES) {
                return Some(ganada.paso);
            }
            self.podada |= capa.len() > ancho;
            mejores(&mut capa, ancho);
        }
    }

    /// Los pasos hasta ese, desde el principio.
    fn camino(&self, mut paso: u32) -> Vec<Paso> {
        let mut camino = Vec::new();
        while paso > 0 {
            let (antes, que) = self.pasos[paso as usize];
            camino.push(que);
            paso = antes;
        }
        camino.reverse();
        camino
    }

    fn gana(&self, inicio: &Pos, camino: &[Paso]) -> bool {
        let mut pos = inicio.clone();
        camino.iter().all(|&paso| {
            let vale = pos.vale(paso);
            if vale {
                pos.dar(paso, &self.repartos);
            }
            vale
        }) && pos.hechas as usize == BASES
    }

    /// Quita los rodeos: los pasos que sobran y las cartas que se mueven dos veces pudiendo ir directas.
    fn acortar(&self, inicio: &Pos, mut camino: Vec<Paso>) -> Vec<Paso> {
        let mut i = 0;
        while i < camino.len() {
            let mut otro = camino.clone();
            let quitado = otro.remove(i);
            if self.gana(inicio, &otro) {
                camino = otro;
                continue;
            }
            if let Paso::Mover { de, a, cuantas } = quitado {
                let luego = otro[i..].iter().position(|p| matches!(p, Paso::Mover { de, .. } if *de == a));
                if let Some(Paso::Mover { a: fin, cuantas: n, .. }) = luego.map(|k| otro[i + k]) {
                    if n == cuantas && fin != de {
                        otro[i + luego.expect("se acaba de ver")] = Paso::Mover { de, a: fin, cuantas };
                        if self.gana(inicio, &otro) {
                            camino = otro;
                            continue;
                        }
                    }
                }
            }
            i += 1;
        }
        camino
    }
}

/// Lo prueba con cada ancho, de menos a más: cuantas más posiciones guarda en cada paso, más encuentra y más tarda.
pub(crate) fn buscar(mesa: &Mesa, anchos: &[usize], limite: usize, sigue: &dyn Fn() -> bool) -> Salida {
    let inicio = Pos::new(mesa);
    if inicio.hechas as usize == BASES {
        return Salida::Si(Vec::new());
    }
    let mut busca = Busca::new(mesa, limite, sigue);
    for &ancho in anchos {
        if let Some(paso) = busca.intento(&inicio, ancho) {
            let camino = busca.acortar(&inicio, busca.camino(paso));
            return Salida::Si(camino.into_iter().map(jugada).collect());
        }
        if !busca.podada {
            return Salida::No;
        }
        if !sigue() {
            break;
        }
    }
    Salida::Dudosa
}

fn jugada(paso: Paso) -> Jugada {
    match paso {
        Paso::Repartir => Jugada::Robar,
        Paso::Mover { de, a, cuantas } => {
            Jugada::Mover { de: Sitio::Columna(de as usize), a: Sitio::Columna(a as usize), cuantas: cuantas as usize }
        }
    }
}
