//! El buscador de la Carta blanca. Como todo está a la vista, casi siempre encuentra enseguida cómo acabar.

use crate::baraja::{revolver, Carta};
use crate::carta_blanca::{CELDAS, COLUMNAS};
use crate::partida::{Jugada, Mesa, Sitio};
use crate::salida::Salida;
use std::collections::{BinaryHeap, HashSet};

/// Una columna no pasa de diecinueve: las siete del reparto y doce más sobre un rey.
const LARGA: usize = 20;
const NADA: u8 = u8::MAX;

#[derive(Clone)]
struct Pos {
    columnas: [[u8; LARGA]; COLUMNAS],
    largos: [u8; COLUMNAS],
    celdas: [u8; CELDAS],
    /// La carta más alta de cada palo en su base; 0 si está vacía.
    bases: [u8; 4],
}

#[derive(Clone, Copy, PartialEq)]
enum Lugar {
    Columna(u8),
    Celda(u8),
    Base,
}

#[derive(Clone, Copy)]
struct Paso {
    de: Lugar,
    a: Lugar,
    cuantas: u8,
}

fn valor(c: u8) -> u8 {
    c % 13 + 1
}

fn palo(c: u8) -> usize {
    (c / 13) as usize
}

fn apoya(c: u8, en: u8) -> bool {
    valor(c) + 1 == valor(en) && palo(c) % 2 != palo(en) % 2
}

impl Pos {
    fn new(mesa: &Mesa) -> Self {
        let byte = |c: &Carta| c.indice() as u8;
        let mut pos =
            Pos { columnas: [[0; LARGA]; COLUMNAS], largos: [0; COLUMNAS], celdas: [NADA; CELDAS], bases: [0; 4] };
        for (i, columna) in mesa.columnas.iter().enumerate() {
            columna.vistas.iter().for_each(|c| pos.poner(i, byte(c)));
        }
        for (celda, pila) in pos.celdas.iter_mut().zip(&mesa.celdas) {
            *celda = pila.last().map_or(NADA, byte);
        }
        for c in mesa.bases.iter().filter_map(|b| b.last()) {
            pos.bases[c.palo() as usize] = c.valor();
        }
        pos
    }

    fn poner(&mut self, i: usize, c: u8) {
        self.columnas[i][self.largos[i] as usize] = c;
        self.largos[i] += 1;
    }

    fn columna(&self, i: usize) -> &[u8] {
        &self.columnas[i][..self.largos[i] as usize]
    }

    fn ganada(&self) -> bool {
        self.bases == [13; 4]
    }

    fn cabe_en_base(&self, c: u8) -> bool {
        self.bases[palo(c)] + 1 == valor(c)
    }

    /// Ya no hará falta para apoyar nada.
    fn segura(&self, c: u8) -> bool {
        let otro = 1 - palo(c) % 2;
        let menor = self.bases[otro].min(self.bases[otro + 2]);
        // Si queda una del otro color dos por debajo, puede necesitarla la otra de este color.
        let pareja = self.bases[(palo(c) + 2) % 4];
        valor(c) <= menor + 1 || valor(c) <= menor + 2 && valor(c) <= pareja + 3
    }

    /// Igual para posiciones que solo se diferencian en el orden de las columnas o de las casillas.
    fn huella(&self) -> u64 {
        let mut h = revolver(u32::from_le_bytes(self.bases) as u64 + 1);
        let sueltas = self.celdas.iter().filter(|&&c| c != NADA).fold(0u64, |bits, &c| bits | 1 << c);
        h = revolver(h ^ sueltas);
        let mut suma = 0u64;
        for i in 0..COLUMNAS {
            let mut k = 1u64;
            for &c in self.columna(i) {
                k = revolver(k.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (c as u64 + 1));
            }
            suma = suma.wrapping_add(k);
        }
        revolver(h ^ suma)
    }

    fn promesa(&self) -> i32 {
        let bases: i32 = self.bases.iter().map(|&b| b as i32).sum();
        let menor = *self.bases.iter().min().expect("hay cuatro") as i32;
        let ocupadas = self.celdas.iter().filter(|&&c| c != NADA).count() as i32;
        let mut p = bases * 7 + menor * 5 - ocupadas * ocupadas * 2;
        for i in 0..COLUMNAS {
            let columna = self.columna(i);
            if columna.is_empty() {
                p += 9;
            }
            let mut baja = u8::MAX;
            for (k, &c) in columna.iter().enumerate() {
                // Una carta encima de otra que tiene que salir antes estorba; si va en su escalera, menos.
                if baja < valor(c) {
                    p -= 5;
                }
                baja = baja.min(valor(c));
                if k > 0 && !apoya(c, columna[k - 1]) {
                    p -= 3;
                }
                // Cuanto más enterrada está la próxima de su base, peor.
                if self.cabe_en_base(c) {
                    p -= (columna.len() - 1 - k) as i32 * 4;
                }
            }
        }
        p
    }

    fn pasos(&self, pasos: &mut Vec<Paso>) {
        pasos.clear();
        let sueltas =
            || (0..CELDAS).filter(|&i| self.celdas[i] != NADA).map(|i| (Lugar::Celda(i as u8), self.celdas[i]));
        let arriba = |i: usize| self.columna(i).last().copied();
        let encima = || (0..COLUMNAS).filter_map(|i| Some((Lugar::Columna(i as u8), arriba(i)?)));
        // Si una carta puede irse a su base sin riesgo, es la única jugada que hace falta mirar.
        for (de, c) in encima().chain(sueltas()).filter(|(_, c)| self.cabe_en_base(*c)) {
            let paso = Paso { de, a: Lugar::Base, cuantas: 1 };
            if self.segura(c) {
                pasos.clear();
                pasos.push(paso);
                return;
            }
            pasos.push(paso);
        }
        let libre = self.celdas.iter().position(|&c| c == NADA);
        let libres = self.celdas.iter().filter(|&&c| c == NADA).count();
        let vacia = self.largos.iter().position(|&n| n == 0);
        let vacias = self.largos.iter().filter(|&&n| n == 0).count();
        for i in 0..COLUMNAS {
            let columna = self.columna(i);
            let de = Lugar::Columna(i as u8);
            let tira = (1..columna.len()).rev().take_while(|&k| apoya(columna[k], columna[k - 1])).count() + 1;
            for cuantas in 1..=tira.min(columna.len()) {
                let c = columna[columna.len() - cuantas];
                let cabe = (libres + 1) << vacias;
                if cuantas <= cabe {
                    for a in (0..COLUMNAS).filter(|&a| arriba(a).is_some_and(|en| apoya(c, en))) {
                        pasos.push(Paso { de, a: Lugar::Columna(a as u8), cuantas: cuantas as u8 });
                    }
                }
                if let Some(a) = vacia.filter(|_| cuantas <= cabe / 2 && cuantas < columna.len()) {
                    pasos.push(Paso { de, a: Lugar::Columna(a as u8), cuantas: cuantas as u8 });
                }
            }
            if let Some(a) = libre.filter(|_| !columna.is_empty()) {
                pasos.push(Paso { de, a: Lugar::Celda(a as u8), cuantas: 1 });
            }
        }
        for (de, c) in sueltas() {
            for a in (0..COLUMNAS).filter(|&a| arriba(a).is_some_and(|en| apoya(c, en))).chain(vacia) {
                pasos.push(Paso { de, a: Lugar::Columna(a as u8), cuantas: 1 });
            }
        }
    }

    fn dar(&mut self, paso: Paso) {
        let mut cogidas = [0; 13];
        let n = paso.cuantas as usize;
        match paso.de {
            Lugar::Columna(i) => {
                let largo = self.largos[i as usize] as usize;
                cogidas[..n].copy_from_slice(&self.columnas[i as usize][largo - n..largo]);
                self.largos[i as usize] -= paso.cuantas;
            }
            Lugar::Celda(i) => cogidas[0] = std::mem::replace(&mut self.celdas[i as usize], NADA),
            Lugar::Base => unreachable!("de las bases no se saca nada"),
        }
        match paso.a {
            Lugar::Columna(i) => cogidas[..n].iter().for_each(|&c| self.poner(i as usize, c)),
            Lugar::Celda(i) => self.celdas[i as usize] = cogidas[0],
            Lugar::Base => self.bases[palo(cogidas[0])] += 1,
        }
    }
}

/// Busca cómo ganar desde `mesa`, mirando como mucho `limite` posiciones.
pub(crate) fn buscar(mesa: &Mesa, limite: usize, sigue: &dyn Fn() -> bool) -> Salida {
    struct Nodo {
        pos: Pos,
        padre: u32,
        paso: Option<Paso>,
        hondo: u32,
    }
    let inicio = Pos::new(mesa);
    if inicio.ganada() {
        return Salida::Si(Vec::new());
    }
    let mut vistas = HashSet::from([inicio.huella()]);
    let mut cola = BinaryHeap::from([(0i32, 0u32)]);
    let mut nodos = vec![Nodo { pos: inicio, padre: 0, paso: None, hondo: 0 }];
    let mut pasos = Vec::new();
    while let Some((_, i)) = cola.pop() {
        let (base, hondo) = (nodos[i as usize].pos.clone(), nodos[i as usize].hondo + 1);
        base.pasos(&mut pasos);
        for &paso in &pasos {
            let mut pos = base.clone();
            pos.dar(paso);
            if !vistas.insert(pos.huella()) {
                continue;
            }
            let (ganada, promesa) = (pos.ganada(), pos.promesa() - hondo as i32);
            nodos.push(Nodo { pos, padre: i, paso: Some(paso), hondo });
            let nuevo = nodos.len() as u32 - 1;
            if ganada {
                let mut camino = Vec::new();
                let mut n = &nodos[nuevo as usize];
                while let Some(paso) = n.paso {
                    camino.push(paso);
                    n = &nodos[n.padre as usize];
                }
                camino.reverse();
                return Salida::Si(traducir(mesa, &camino));
            }
            cola.push((promesa, nuevo));
        }
        if nodos.len() >= limite || !sigue() {
            return Salida::Dudosa;
        }
    }
    Salida::No
}

/// Pasa el camino a jugadas de verdad, con las bases en el hueco que tengan en la mesa.
fn traducir(mesa: &Mesa, camino: &[Paso]) -> Vec<Jugada> {
    let mut huecos: [Option<usize>; 4] = [None; 4];
    for (i, base) in mesa.bases.iter().enumerate() {
        if let Some(c) = base.last() {
            huecos[c.palo() as usize] = Some(i);
        }
    }
    let mut pos = Pos::new(mesa);
    let mut jugadas = Vec::with_capacity(camino.len());
    for &paso in camino {
        let sitio = |lugar: Lugar| match lugar {
            Lugar::Columna(i) => Sitio::Columna(i as usize),
            Lugar::Celda(i) => Sitio::Celda(i as usize),
            Lugar::Base => unreachable!("las bases se buscan aparte"),
        };
        let a = if paso.a == Lugar::Base {
            let c = match paso.de {
                Lugar::Columna(i) => *pos.columna(i as usize).last().expect("hay carta que subir"),
                Lugar::Celda(i) => pos.celdas[i as usize],
                Lugar::Base => unreachable!("de las bases no se saca nada"),
            };
            let libre = (0..4).find(|i| !huecos.contains(&Some(*i)));
            Sitio::Base(*huecos[palo(c)].get_or_insert_with(|| libre.expect("hay una base por palo")))
        } else {
            sitio(paso.a)
        };
        jugadas.push(Jugada::Mover { de: sitio(paso.de), a, cuantas: paso.cuantas as usize });
        pos.dar(paso);
    }
    jugadas
}
