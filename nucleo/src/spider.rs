//! El Spider: dos barajas, diez columnas y ocho escaleras que completar, del rey al as y de un solo palo.

use crate::baraja::{mezclar, Carta, Palo};
use crate::partida::{Mesa, Sitio};

pub(crate) const COLUMNAS: usize = 10;
pub(crate) const BASES: usize = 8;

/// Las 104 cartas: ocho escaleras repartidas entre los palos que haya.
fn cartas(palos: u8) -> Vec<Carta> {
    (0..104u8).map(|i| Carta::new(i % 13 + 1, Palo::TODOS[(i / 13 % palos) as usize]).con_indice(i)).collect()
}

/// Seis cartas en las cuatro primeras columnas y cinco en las demás, con la última a la vista.
pub(crate) fn repartir(numero: u64, palos: u8) -> Mesa {
    let mut mazo = mezclar(numero, cartas(palos));
    let mut mesa = Mesa::vacia(BASES, COLUMNAS);
    for i in 0..54 {
        let carta = mazo.pop().expect("sobran cartas para repartir");
        let columna = &mut mesa.columnas[i % COLUMNAS];
        if i < 44 { &mut columna.tapadas } else { &mut columna.vistas }.push(carta);
    }
    mesa.mazo = mazo;
    mesa
}

/// Si esas cartas van seguidas y son del mismo palo, que es lo que hace falta para moverlas juntas.
pub(crate) fn seguidas(cartas: &[Carta]) -> bool {
    cartas.windows(2).all(|p| p[0].palo() == p[1].palo() && p[0].valor() == p[1].valor() + 1)
}

pub(crate) fn admite(mesa: &Mesa, a: Sitio, cartas: &[Carta]) -> bool {
    let Sitio::Columna(i) = a else { return false };
    mesa.columnas.get(i).is_some_and(|c| c.vistas.last().is_none_or(|arriba| arriba.valor() == cartas[0].valor() + 1))
}

/// Con una columna vacía no se reparte.
pub(crate) fn se_puede_repartir(mesa: &Mesa) -> bool {
    !mesa.mazo.is_empty() && mesa.columnas.iter().all(|c| !c.vistas.is_empty())
}

/// Una carta más en cada columna.
pub(crate) fn robar(mesa: &mut Mesa) {
    for columna in &mut mesa.columnas {
        columna.vistas.extend(mesa.mazo.pop());
    }
}

/// Retira a su base las escaleras completas, con el rey encima. Devuelve cuántas.
pub(crate) fn recoger(mesa: &mut Mesa) -> usize {
    let mut hechas = 0;
    for columna in &mut mesa.columnas {
        let Some(desde) = columna.vistas.len().checked_sub(13) else { continue };
        if !seguidas(&columna.vistas[desde..]) {
            continue;
        }
        let base = mesa.bases.iter_mut().find(|b| b.is_empty()).expect("hay una base por escalera");
        base.extend(columna.vistas.drain(desde..).rev());
        hechas += 1;
    }
    hechas
}
