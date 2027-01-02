//! La Carta blanca: una baraja, ocho columnas a la vista, cuatro casillas libres y cuatro bases.

use crate::baraja::{baraja, mezclar, Carta};
use crate::partida::{Mesa, Sitio};
use crate::solitario::sube;

pub(crate) const COLUMNAS: usize = 8;
pub(crate) const CELDAS: usize = 4;

/// Siete cartas en las cuatro primeras columnas y seis en las demás, todas boca arriba.
pub(crate) fn repartir(numero: u64) -> Mesa {
    let mut mesa = Mesa { celdas: vec![Vec::new(); CELDAS], ..Mesa::vacia(4, COLUMNAS) };
    for (i, carta) in mezclar(numero, baraja()).into_iter().enumerate() {
        mesa.columnas[i % COLUMNAS].vistas.push(carta);
    }
    mesa
}

/// Si esas cartas van bajando de una en una y cambiando de color, que es lo que hace falta para moverlas juntas.
pub(crate) fn seguidas(cartas: &[Carta]) -> bool {
    cartas.windows(2).all(|p| p[1].apoya_en(p[0]))
}

/// Cuántas cartas se pueden llevar juntas a la columna `a`: en realidad se mueven de una en una, apoyándose en las
/// casillas libres y en las columnas vacías.
pub(crate) fn de_una_vez(mesa: &Mesa, a: usize) -> usize {
    let libres = mesa.celdas.iter().filter(|c| c.is_empty()).count();
    let vacias = mesa.columnas.iter().enumerate().filter(|(i, c)| *i != a && c.vistas.is_empty()).count();
    (libres + 1) << vacias
}

pub(crate) fn admite(mesa: &Mesa, a: Sitio, cartas: &[Carta]) -> bool {
    match a {
        Sitio::Celda(i) => cartas.len() == 1 && mesa.celdas.get(i).is_some_and(Vec::is_empty),
        Sitio::Base(i) => sube(mesa, i, cartas),
        Sitio::Columna(i) => mesa.columnas.get(i).is_some_and(|c| {
            c.vistas.last().is_none_or(|arriba| cartas[0].apoya_en(*arriba)) && cartas.len() <= de_una_vez(mesa, i)
        }),
        Sitio::Descarte => false,
    }
}
