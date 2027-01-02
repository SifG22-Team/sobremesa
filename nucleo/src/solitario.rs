//! El Solitario de siempre (Klondike): siete columnas, mazo, descarte y cuatro bases.

use crate::baraja::{baraja, mezclar, Carta};
use crate::partida::{Mesa, Sitio};

pub(crate) fn repartir(numero: u64) -> Mesa {
    let mut mazo = mezclar(numero, baraja());
    let mut mesa = Mesa::vacia(4, 7);
    for fila in 0..7 {
        for i in fila..7 {
            let carta = mazo.pop().expect("sobran cartas para repartir");
            let columna = &mut mesa.columnas[i];
            if i == fila { &mut columna.vistas } else { &mut columna.tapadas }.push(carta);
        }
    }
    mesa.mazo = mazo;
    mesa
}

/// Si esas cartas pueden subir a la base `i`: por palos, del as al rey y de una en una.
pub(crate) fn sube(mesa: &Mesa, i: usize, cartas: &[Carta]) -> bool {
    let primera = cartas[0];
    cartas.len() == 1
        && mesa.bases.get(i).is_some_and(|base| match base.last() {
            Some(arriba) => primera.palo() == arriba.palo() && primera.valor() == arriba.valor() + 1,
            None => primera.valor() == 1,
        })
}

pub(crate) fn admite(mesa: &Mesa, a: Sitio, cartas: &[Carta]) -> bool {
    let primera = cartas[0];
    match a {
        Sitio::Descarte | Sitio::Celda(_) => false,
        Sitio::Base(i) => sube(mesa, i, cartas),
        Sitio::Columna(i) => mesa.columnas.get(i).is_some_and(|columna| match columna.vistas.last() {
            Some(arriba) => primera.apoya_en(*arriba),
            None => primera.valor() == 13,
        }),
    }
}

/// Saca cartas del mazo o, si está vacío, le da la vuelta al descarte. Devuelve si ha sido lo segundo.
pub(crate) fn robar(mesa: &mut Mesa, cuantas: u8) -> bool {
    let Mesa { mazo, descarte, .. } = mesa;
    if mazo.is_empty() {
        mazo.extend(descarte.drain(..).rev());
        return true;
    }
    let quedan = mazo.len().saturating_sub(cuantas as usize);
    descarte.extend(mazo.drain(quedan..).rev());
    false
}
