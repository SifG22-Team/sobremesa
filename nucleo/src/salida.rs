//! Averigua si una partida se puede ganar, y cómo, mirando también las cartas tapadas.
//!
//! Sirve para repartir solo partidas con salida y para avisar cuando ya no la hay.

use crate::partida::{Jugada, Mesa, Partida, Reglas};
use crate::{busca_solitario, busca_spider};

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Salida {
    /// Se puede ganar con estas jugadas.
    Si(Vec<Jugada>),
    /// Se ha mirado todo y no hay manera.
    No,
    /// Se ha llegado al límite sin saberlo.
    Dudosa,
}

/// Hasta dónde se mira.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Empeno {
    /// Para repartir: si una partida se resiste, se prueba con la siguiente.
    Poco,
    /// Para la partida que se está jugando. En el peor caso, unos segundos en el Spider de cuatro palos.
    Mucho,
}

/// Busca cómo ganar desde `mesa`. Lo deja en cuanto `sigue` diga que no.
pub fn buscar(mesa: &Mesa, reglas: Reglas, empeno: Empeno, sigue: &dyn Fn() -> bool) -> Salida {
    match (reglas, empeno) {
        (Reglas::Solitario { robar, .. }, Empeno::Poco) => busca_solitario::buscar(mesa, robar, 30_000, sigue),
        (Reglas::Solitario { robar, .. }, Empeno::Mucho) => busca_solitario::buscar(mesa, robar, 60_000, sigue),
        (Reglas::Spider { .. }, Empeno::Poco) => busca_spider::buscar(mesa, &[40], 1_000_000, sigue),
        (Reglas::Spider { .. }, Empeno::Mucho) => busca_spider::buscar(mesa, &[40, 200, 800], 6_000_000, sigue),
    }
}

/// La primera partida con salida a partir del número `desde`.
pub fn con_salida(desde: u64, reglas: Reglas) -> (u64, Vec<Jugada>) {
    let mut numero = desde;
    loop {
        if let Salida::Si(jugadas) = buscar(Partida::new(numero, reglas).mesa(), reglas, Empeno::Poco, &|| true) {
            return (numero, jugadas);
        }
        numero = numero.wrapping_add(1);
    }
}
