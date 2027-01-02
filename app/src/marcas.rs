//! Las marcas del jugador y los días en los que ha ganado la partida del día.

use crate::juego::{Juego, MODOS};
use crate::memoria::{claves, Carpeta};
use std::collections::BTreeSet;
use std::fmt::Write;
use time::{Date, Month, OffsetDateTime};

const ARCHIVO: &str = "marcas.txt";

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Marca {
    pub jugadas: u32,
    pub ganadas: u32,
    pub racha: u32,
    pub mejor_racha: u32,
    pub tiempo: Option<u32>,
    pub puntos: Option<u32>,
    pub movimientos: Option<u32>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Marcas {
    /// Una por modo, en el orden de `MODOS`.
    pub de: [Marca; MODOS.len()],
    /// Los días ganados en cada juego, contados desde siempre (día juliano).
    pub dias: [BTreeSet<i32>; Juego::TODOS.len()],
}

impl Default for Marcas {
    fn default() -> Self {
        Marcas { de: std::array::from_fn(|_| Marca::default()), dias: Default::default() }
    }
}

impl Marcas {
    pub fn leer(carpeta: &Carpeta) -> Self {
        Self::entender(&carpeta.leer(ARCHIVO))
    }

    pub fn guardar(&self, carpeta: &Carpeta) {
        carpeta.escribir(ARCHIVO, &self.escritas());
    }

    pub fn pierde(&mut self, modo: usize) {
        let m = &mut self.de[modo];
        m.jugadas += 1;
        m.racha = 0;
    }

    /// Las tablas: se ha jugado y no se ha ganado, pero la racha sigue.
    pub fn empata(&mut self, modo: usize) {
        self.de[modo].jugadas += 1;
    }

    /// Apunta una victoria y devuelve lo que se ha mejorado. La primera no cuenta como mejora.
    /// Sin segundos es que se ha jugado sin reloj.
    pub fn gana(&mut self, modo: usize, segundos: u32, puntos: Option<u32>, movimientos: u32) -> Vec<&'static str> {
        let m = &mut self.de[modo];
        m.jugadas += 1;
        m.ganadas += 1;
        m.racha += 1;
        m.mejor_racha = m.mejor_racha.max(m.racha);
        let mut mejoras = Vec::new();
        let segundos = (segundos > 0).then_some(segundos);
        if segundos.zip(m.tiempo).is_some_and(|(s, t)| s < t) {
            mejoras.push("Tu mejor tiempo");
        }
        if puntos.zip(m.puntos).is_some_and(|(p, antes)| p > antes) {
            mejoras.push("Tu mayor puntuación");
        }
        if m.movimientos.is_some_and(|n| movimientos < n) {
            mejoras.push("Tu partida más corta");
        }
        m.tiempo = m.tiempo.into_iter().chain(segundos).min();
        m.puntos = m.puntos.max(puntos);
        m.movimientos = Some(m.movimientos.map_or(movimientos, |n| n.min(movimientos)));
        mejoras
    }

    /// Días seguidos ganados hasta hoy, o hasta ayer si el de hoy aún no se ha jugado.
    pub fn dias_seguidos(&self, juego: Juego, hoy: i32) -> usize {
        let dias = &self.dias[juego as usize];
        let desde = if dias.contains(&hoy) { hoy } else { hoy - 1 };
        (0..).take_while(|n| dias.contains(&(desde - n))).count()
    }

    fn entender(texto: &str) -> Self {
        let mut marcas = Marcas::default();
        for (clave, valor) in claves(texto) {
            let numeros = valor.split_whitespace().map(|n| n.parse::<u32>().ok());
            let juego = Juego::TODOS.into_iter().find(|j| j.clave_de_dias() == clave);
            match (MODOS.iter().position(|m| m.clave == clave), juego) {
                (Some(modo), _) => {
                    if let [Some(jugadas), Some(ganadas), Some(racha), Some(mejor_racha), tiempo, puntos, movimientos] =
                        numeros.collect::<Vec<_>>()[..]
                    {
                        let marca = Marca { jugadas, ganadas, racha, mejor_racha, tiempo, puntos, movimientos };
                        marcas.de[modo] = marca;
                    }
                }
                (_, Some(juego)) => marcas.dias[juego as usize] = numeros.flatten().map(|n| n as i32).collect(),
                _ => {}
            }
        }
        marcas
    }

    fn escritas(&self) -> String {
        let quiza = |n: Option<u32>| n.map_or("-".to_owned(), |n| n.to_string());
        let mut texto = String::new();
        for (m, modo) in self.de.iter().zip(&MODOS) {
            let _ = writeln!(
                texto,
                "{} = {} {} {} {} {} {} {}",
                modo.clave,
                m.jugadas,
                m.ganadas,
                m.racha,
                m.mejor_racha,
                quiza(m.tiempo),
                quiza(m.puntos),
                quiza(m.movimientos)
            );
        }
        for (dias, juego) in self.dias.iter().zip(Juego::TODOS) {
            let dias: Vec<String> = dias.iter().map(i32::to_string).collect();
            let _ = writeln!(texto, "{} = {}", juego.clave_de_dias(), dias.join(" "));
        }
        texto
    }
}

pub fn hoy() -> i32 {
    OffsetDateTime::now_local().unwrap_or_else(|_| OffsetDateTime::now_utc()).to_julian_day()
}

fn fecha(dia: i32) -> Date {
    Date::from_julian_day(dia).unwrap_or(Date::MIN)
}

const MESES: [&str; 12] = [
    "enero",
    "febrero",
    "marzo",
    "abril",
    "mayo",
    "junio",
    "julio",
    "agosto",
    "septiembre",
    "octubre",
    "noviembre",
    "diciembre",
];

/// «31 de diciembre»
pub fn dia_escrito(dia: i32) -> String {
    let f = fecha(dia);
    format!("{} de {}", f.day(), MESES[f.month() as usize - 1])
}

/// El número de partida de un día: el mismo para todo el mundo.
pub fn numero_del_dia(dia: i32) -> u64 {
    let f = fecha(dia);
    900_000_000_000 + (f.year() as u64 * 10_000 + f.month() as u64 * 100 + f.day() as u64) * 1000
}

/// Un mes del calendario.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Mes {
    ano: i32,
    mes: u8,
}

impl Mes {
    pub fn de(dia: i32) -> Self {
        let f = fecha(dia);
        Mes { ano: f.year(), mes: f.month() as u8 }
    }

    pub fn mas(self, meses: i32) -> Self {
        let n = self.ano * 12 + self.mes as i32 - 1 + meses;
        Mes { ano: n.div_euclid(12), mes: n.rem_euclid(12) as u8 + 1 }
    }

    /// «Diciembre de 2026»
    pub fn escrito(self) -> String {
        let nombre = MESES[self.mes as usize - 1];
        format!("{}{} de {}", nombre[..1].to_uppercase(), &nombre[1..], self.ano)
    }

    /// El primer día del mes y cuántos tiene.
    pub fn dias(self) -> (i32, u8) {
        let mes = Month::try_from(self.mes).expect("va del 1 al 12");
        let primero = Date::from_calendar_date(self.ano, mes, 1).unwrap_or(Date::MIN);
        (primero.to_julian_day(), mes.length(self.ano))
    }
}

/// En qué columna del calendario cae: 0 lunes, 6 domingo.
pub fn columna(dia: i32) -> u8 {
    fecha(dia).weekday().number_days_from_monday()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn con_dias(juego: Juego, dias: BTreeSet<i32>) -> Marcas {
        let mut m = Marcas::default();
        m.dias[juego as usize] = dias;
        m
    }

    #[test]
    fn se_leen_las_marcas_guardadas() {
        let mut m = Marcas::default();
        assert_eq!(Marcas::entender(&m.escritas()), m);
        assert!(m.gana(0, 200, Some(900), 120).is_empty(), "la primera no mejora nada");
        assert_eq!(m.gana(0, 150, Some(800), 119), ["Tu mejor tiempo", "Tu partida más corta"]);
        assert_eq!(m.gana(0, 900, Some(901), 500), ["Tu mayor puntuación"]);
        m.pierde(0);
        m.gana(1, 60, None, 90);
        m.gana(4, 600, Some(1100), 190);
        m.dias[0].extend([2_461_000, 2_461_001]);
        m.dias[1].insert(2_461_002);
        assert_eq!((m.de[0].jugadas, m.de[0].ganadas, m.de[0].racha, m.de[0].mejor_racha), (4, 3, 0, 3));
        assert_eq!((m.de[0].tiempo, m.de[0].puntos, m.de[0].movimientos), (Some(150), Some(901), Some(119)));
        assert_eq!(Marcas::entender(&m.escritas()), m);
        assert_eq!(Marcas::entender("robar 1 = 3 a\nbasura\ndías = x 5"), con_dias(Juego::Solitario, [5].into()));
    }

    #[test]
    fn los_dias_seguidos_aguantan_hasta_que_se_falla_uno() {
        let m = con_dias(Juego::Spider, [10, 12, 13, 14].into());
        assert_eq!([14, 15, 16, 12, 11].map(|hoy| m.dias_seguidos(Juego::Spider, hoy)), [3, 3, 0, 1, 1]);
        assert_eq!(m.dias_seguidos(Juego::Solitario, 14), 0);
    }

    #[test]
    fn el_calendario_cuadra() {
        let nochevieja = Date::from_calendar_date(2026, Month::December, 31).unwrap().to_julian_day();
        assert_eq!((dia_escrito(nochevieja).as_str(), columna(nochevieja)), ("31 de diciembre", 3));
        let mes = Mes::de(nochevieja);
        assert_eq!((mes.escrito().as_str(), mes.dias().1), ("Diciembre de 2026", 31));
        assert_eq!(mes.mas(1).escrito(), "Enero de 2027");
        assert_eq!(mes.mas(1).dias().0, nochevieja + 1);
        assert_eq!(mes.mas(-34).dias().1, 29, "febrero de 2024");
        assert_eq!(numero_del_dia(nochevieja), 920_261_231_000);
    }
}
