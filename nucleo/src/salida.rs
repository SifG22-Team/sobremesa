//! Averigua si una partida se puede ganar, y cómo, mirando también las cartas tapadas.
//!
//! Sirve para repartir solo partidas con salida y para avisar cuando ya no la hay. Explora primero las
//! posiciones más prometedoras y no repite ninguna. No cuenta con el límite de repasos de Vegas.

use crate::baraja::Carta;
use crate::solitario::{Jugada, Mesa, Partida, Puntos, Reglas, Sitio};
use std::collections::{BinaryHeap, HashSet};

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Salida {
    /// Se puede ganar con estas jugadas.
    Si(Vec<Jugada>),
    /// Se ha mirado todo y no hay manera.
    No,
    /// Se ha llegado al límite sin saberlo.
    Dudosa,
}

/// Una posición, en poco sitio. Las bases van por palo y las columnas llevan juntas tapadas y vistas.
#[derive(Clone)]
struct Pos {
    columnas: [Pila; 7],
    /// Mazo y descarte juntos, en el orden en que salen.
    monton: [u8; 24],
    en_monton: u8,
    /// Cuántas del montón están ya en el descarte.
    fuera: u8,
    /// La carta más alta de cada palo en su base; 0 si está vacía.
    bases: [u8; 4],
}

#[derive(Clone, Copy)]
struct Pila {
    cartas: [u8; 19],
    n: u8,
    tapadas: u8,
}

#[derive(Clone, Copy)]
enum Paso {
    /// Coge la carta `i` del montón tras robar `robos` veces.
    Monton {
        i: u8,
        robos: u8,
        a: Destino,
    },
    Columna {
        de: u8,
        cuantas: u8,
        a: Destino,
    },
    Base {
        palo: u8,
        a: u8,
    },
}

#[derive(Clone, Copy)]
enum Destino {
    Base,
    Columna(u8),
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

fn revolver(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

impl Pila {
    fn arriba(&self) -> Option<u8> {
        self.n.checked_sub(1).map(|i| self.cartas[i as usize])
    }

    fn poner(&mut self, c: u8) {
        self.cartas[self.n as usize] = c;
        self.n += 1;
    }

    fn quitar(&mut self, cuantas: u8) {
        self.n -= cuantas;
        if self.n > 0 && self.tapadas == self.n {
            self.tapadas -= 1;
        }
    }
}

impl Pos {
    fn new(mesa: &Mesa) -> Self {
        let byte = |c: &Carta| c.indice() as u8;
        let mut pos = Pos {
            columnas: [Pila { cartas: [0; 19], n: 0, tapadas: 0 }; 7],
            monton: [0; 24],
            en_monton: 0,
            fuera: mesa.descarte.len() as u8,
            bases: [0; 4],
        };
        for c in mesa.descarte.iter().chain(mesa.mazo.iter().rev()) {
            pos.monton[pos.en_monton as usize] = byte(c);
            pos.en_monton += 1;
        }
        for c in mesa.bases.iter().filter_map(|b| b.last()) {
            pos.bases[c.palo() as usize] = c.valor();
        }
        for (pila, columna) in pos.columnas.iter_mut().zip(&mesa.columnas) {
            columna.tapadas.iter().chain(&columna.vistas).for_each(|c| pila.poner(byte(c)));
            pila.tapadas = columna.tapadas.len() as u8;
        }
        pos
    }

    fn ganada(&self) -> bool {
        self.bases == [13; 4]
    }

    fn cabe_en_base(&self, c: u8) -> bool {
        self.bases[palo(c)] + 1 == valor(c)
    }

    /// Ya no hará falta para apoyar nada: las dos del otro color que irían encima están o caben en su base.
    fn segura(&self, c: u8) -> bool {
        let otro = 1 - palo(c) % 2;
        valor(c) <= self.bases[otro].min(self.bases[otro + 2]) + 2
    }

    /// Igual para posiciones que solo se diferencian en el orden de las columnas.
    fn huella(&self, robar: u8) -> u64 {
        let mut h = revolver(u32::from_le_bytes(self.bases) as u64 + 1);
        let mut monton = 0u64;
        for &c in &self.monton[..self.en_monton as usize] {
            monton |= 1 << c;
        }
        h = revolver(h ^ monton);
        // Robando de una en una se llega siempre a todas, así que da igual por dónde vaya el mazo.
        if robar > 1 {
            h = revolver(h ^ (self.fuera as u64 + 1));
        }
        let mut suma = 0u64;
        for pila in &self.columnas {
            let mut k = pila.tapadas as u64 + 1;
            for &c in &pila.cartas[..pila.n as usize] {
                k = revolver(k.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (c as u64 + 1));
            }
            suma = suma.wrapping_add(k);
        }
        revolver(h ^ suma)
    }

    fn promesa(&self) -> i32 {
        let bases: i32 = self.bases.iter().map(|&b| b as i32).sum();
        let menor = *self.bases.iter().min().unwrap() as i32;
        let mut p = bases * 4 + menor * 6 - self.en_monton as i32 * 2;
        for pila in &self.columnas {
            p -= pila.tapadas as i32 * 11;
            if pila.n == 0 {
                p += 3;
            }
            // Una carta enterrada bajo otra más alta de su palo estorba.
            let vistas = &pila.cartas[..pila.n as usize];
            for (i, &abajo) in vistas.iter().enumerate().take(pila.tapadas as usize) {
                p -= vistas[i + 1..].iter().filter(|&&c| palo(c) == palo(abajo) && c > abajo).count() as i32 * 2;
            }
        }
        p
    }

    /// Los sitios donde cabe `c`: su base y las columnas. De las vacías basta con una.
    fn destinos(&self, c: u8, mut usar: impl FnMut(Destino)) {
        if self.cabe_en_base(c) {
            usar(Destino::Base);
        }
        self.columnas_para(c, |i| usar(Destino::Columna(i)));
    }

    fn columnas_para(&self, c: u8, mut usar: impl FnMut(u8)) {
        let mut vacia = false;
        for (i, pila) in self.columnas.iter().enumerate() {
            match pila.arriba() {
                Some(arriba) if apoya(c, arriba) => usar(i as u8),
                None if valor(c) == 13 && !vacia => {
                    vacia = true;
                    usar(i as u8);
                }
                _ => {}
            }
        }
    }

    fn pasos(&self, robar: u8, pasos: &mut Vec<Paso>) {
        pasos.clear();
        // Si una carta de columna puede irse sin riesgo, es la única jugada que hace falta mirar.
        for (i, pila) in self.columnas.iter().enumerate() {
            if pila.arriba().is_some_and(|c| self.cabe_en_base(c) && self.segura(c)) {
                pasos.push(Paso::Columna { de: i as u8, cuantas: 1, a: Destino::Base });
                return;
            }
        }
        for (i, pila) in self.columnas.iter().enumerate() {
            let de = i as u8;
            if pila.arriba().is_some_and(|c| self.cabe_en_base(c)) {
                pasos.push(Paso::Columna { de, cuantas: 1, a: Destino::Base });
            }
            for k in pila.tapadas..pila.n {
                let c = pila.cartas[k as usize];
                // Un rey que ya está al fondo no gana nada cambiando de columna.
                if valor(c) == 13 && k == 0 {
                    continue;
                }
                self.columnas_para(c, |a| {
                    pasos.push(Paso::Columna { de, cuantas: pila.n - k, a: Destino::Columna(a) })
                });
            }
        }
        let (n, fuera) = (self.en_monton, self.fuera);
        let mut vistas = 0u32;
        let mut mirar = |i: u8, robos: u8| {
            if vistas & 1 << i == 0 {
                vistas |= 1 << i;
                self.destinos(self.monton[i as usize], |a| pasos.push(Paso::Monton { i, robos, a }));
            }
        };
        if fuera > 0 {
            mirar(fuera - 1, 0);
        }
        let (mut van, mut robos) = (fuera, 0);
        while van < n {
            van = (van + robar).min(n);
            robos += 1;
            mirar(van - 1, robos);
        }
        // Darle la vuelta al descarte también es robar una vez.
        if n > 0 {
            (van, robos) = (0, robos + 1);
            while van < n {
                van = (van + robar).min(n);
                robos += 1;
                mirar(van - 1, robos);
            }
        }
        for p in 0..4u8 {
            if self.bases[p as usize] > 1 {
                let c = p * 13 + self.bases[p as usize] - 1;
                self.columnas_para(c, |a| pasos.push(Paso::Base { palo: p, a }));
            }
        }
    }

    fn dar(&mut self, paso: Paso) {
        match paso {
            Paso::Monton { i, a, .. } => {
                let c = self.monton[i as usize];
                self.monton.copy_within(i as usize + 1..self.en_monton as usize, i as usize);
                self.en_monton -= 1;
                self.fuera = i;
                match a {
                    Destino::Base => self.bases[palo(c)] += 1,
                    Destino::Columna(a) => self.columnas[a as usize].poner(c),
                }
            }
            Paso::Columna { de, cuantas, a } => {
                let pila = self.columnas[de as usize];
                let cogidas = &pila.cartas[(pila.n - cuantas) as usize..pila.n as usize];
                match a {
                    Destino::Base => self.bases[palo(cogidas[0])] += 1,
                    Destino::Columna(a) => cogidas.iter().for_each(|&c| self.columnas[a as usize].poner(c)),
                }
                self.columnas[de as usize].quitar(cuantas);
            }
            Paso::Base { palo, a } => {
                let c = palo * 13 + self.bases[palo as usize] - 1;
                self.bases[palo as usize] -= 1;
                self.columnas[a as usize].poner(c);
            }
        }
    }
}

/// Busca cómo ganar desde `mesa`, mirando como mucho `limite` posiciones.
pub fn buscar(mesa: &Mesa, robar: u8, limite: usize) -> Salida {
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
    let mut vistas = HashSet::from([inicio.huella(robar)]);
    let mut cola = BinaryHeap::from([(0i32, 0u32)]);
    let mut nodos = vec![Nodo { pos: inicio, padre: 0, paso: None, hondo: 0 }];
    let mut pasos = Vec::new();
    while let Some((_, i)) = cola.pop() {
        let (base, hondo) = (nodos[i as usize].pos.clone(), nodos[i as usize].hondo + 1);
        base.pasos(robar, &mut pasos);
        for &paso in &pasos {
            let mut pos = base.clone();
            pos.dar(paso);
            if !vistas.insert(pos.huella(robar)) {
                continue;
            }
            let (ganada, promesa) = (pos.ganada(), pos.promesa() - hondo as i32 / 4);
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
        if nodos.len() >= limite {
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
    let mut jugadas = Vec::new();
    for &paso in camino {
        let mut hueco = |palo: usize| {
            let libre = (0..4).find(|i| !huecos.contains(&Some(*i)));
            Sitio::Base(*huecos[palo].get_or_insert_with(|| libre.expect("hay una base por palo")))
        };
        let jugada = match paso {
            Paso::Monton { i, robos, a } => {
                jugadas.extend((0..robos).map(|_| Jugada::Robar));
                let a = match a {
                    Destino::Base => hueco(palo(pos.monton[i as usize])),
                    Destino::Columna(a) => Sitio::Columna(a as usize),
                };
                Jugada::Mover { de: Sitio::Descarte, a, cuantas: 1 }
            }
            Paso::Columna { de, cuantas, a } => {
                let a = match a {
                    Destino::Base => hueco(palo(pos.columnas[de as usize].arriba().expect("hay carta que subir"))),
                    Destino::Columna(a) => Sitio::Columna(a as usize),
                };
                Jugada::Mover { de: Sitio::Columna(de as usize), a, cuantas: cuantas as usize }
            }
            Paso::Base { palo, a } => {
                Jugada::Mover { de: hueco(palo as usize), a: Sitio::Columna(a as usize), cuantas: 1 }
            }
        };
        jugadas.push(jugada);
        pos.dar(paso);
    }
    jugadas
}

/// La primera partida con salida a partir del número `desde`.
pub fn con_salida(desde: u64, robar: u8) -> (u64, Vec<Jugada>) {
    let reglas = Reglas { robar, puntos: Puntos::Ninguno };
    let mut numero = desde;
    loop {
        if let Salida::Si(jugadas) = buscar(Partida::new(numero, reglas).mesa(), robar, 30_000) {
            return (numero, jugadas);
        }
        numero = numero.wrapping_add(1);
    }
}
