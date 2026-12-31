//! Las marcas del jugador y los días en los que ha ganado la partida del día.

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

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Marcas {
    /// Robando de una en una y de tres en tres.
    pub de: [Marca; 2],
    /// Los días ganados, contados desde siempre (día juliano).
    pub dias: BTreeSet<i32>,
}

impl Marcas {
    pub fn leer(carpeta: &Carpeta) -> Self {
        Self::entender(&carpeta.leer(ARCHIVO))
    }

    pub fn guardar(&self, carpeta: &Carpeta) {
        carpeta.escribir(ARCHIVO, &self.escritas());
    }

    pub fn pierde(&mut self, robar: u8) {
        let m = &mut self.de[usize::from(robar == 3)];
        m.jugadas += 1;
        m.racha = 0;
    }

    /// Apunta una victoria y devuelve lo que se ha mejorado. La primera no cuenta como mejora.
    pub fn gana(&mut self, robar: u8, segundos: u32, puntos: Option<u32>, movimientos: u32) -> Vec<&'static str> {
        let m = &mut self.de[usize::from(robar == 3)];
        m.jugadas += 1;
        m.ganadas += 1;
        m.racha += 1;
        m.mejor_racha = m.mejor_racha.max(m.racha);
        let mut mejoras = Vec::new();
        if m.tiempo.is_some_and(|t| segundos < t) {
            mejoras.push("Tu mejor tiempo");
        }
        if puntos.zip(m.puntos).is_some_and(|(p, antes)| p > antes) {
            mejoras.push("Tu mayor puntuación");
        }
        if m.movimientos.is_some_and(|n| movimientos < n) {
            mejoras.push("Tu partida más corta");
        }
        m.tiempo = Some(m.tiempo.map_or(segundos, |t| t.min(segundos)));
        m.puntos = m.puntos.max(puntos);
        m.movimientos = Some(m.movimientos.map_or(movimientos, |n| n.min(movimientos)));
        mejoras
    }

    /// Días seguidos ganados hasta hoy, o hasta ayer si el de hoy aún no se ha jugado.
    pub fn dias_seguidos(&self, hoy: i32) -> usize {
        let desde = if self.dias.contains(&hoy) { hoy } else { hoy - 1 };
        (0..).take_while(|n| self.dias.contains(&(desde - n))).count()
    }

    fn entender(texto: &str) -> Self {
        let mut marcas = Marcas::default();
        for (clave, valor) in claves(texto) {
            let numeros = valor.split_whitespace().map(|n| n.parse::<u32>().ok());
            match clave {
                "robar 1" | "robar 3" => {
                    if let [Some(jugadas), Some(ganadas), Some(racha), Some(mejor_racha), tiempo, puntos, movimientos] =
                        numeros.collect::<Vec<_>>()[..]
                    {
                        let marca = Marca { jugadas, ganadas, racha, mejor_racha, tiempo, puntos, movimientos };
                        marcas.de[usize::from(clave == "robar 3")] = marca;
                    }
                }
                "días" => marcas.dias = numeros.flatten().map(|n| n as i32).collect(),
                _ => {}
            }
        }
        marcas
    }

    fn escritas(&self) -> String {
        let quiza = |n: Option<u32>| n.map_or("-".to_owned(), |n| n.to_string());
        let mut texto = String::new();
        for (m, robar) in self.de.iter().zip([1, 3]) {
            let _ = writeln!(
                texto,
                "robar {robar} = {} {} {} {} {} {} {}",
                m.jugadas,
                m.ganadas,
                m.racha,
                m.mejor_racha,
                quiza(m.tiempo),
                quiza(m.puntos),
                quiza(m.movimientos)
            );
        }
        let dias: Vec<String> = self.dias.iter().map(i32::to_string).collect();
        let _ = writeln!(texto, "días = {}", dias.join(" "));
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

    #[test]
    fn se_leen_las_marcas_guardadas() {
        let mut m = Marcas::default();
        assert_eq!(Marcas::entender(&m.escritas()), m);
        assert!(m.gana(1, 200, Some(900), 120).is_empty(), "la primera no mejora nada");
        assert_eq!(m.gana(1, 150, Some(800), 119), ["Tu mejor tiempo", "Tu partida más corta"]);
        assert_eq!(m.gana(1, 900, Some(901), 500), ["Tu mayor puntuación"]);
        m.pierde(1);
        m.gana(3, 60, None, 90);
        m.dias.extend([2_461_000, 2_461_001]);
        assert_eq!((m.de[0].jugadas, m.de[0].ganadas, m.de[0].racha, m.de[0].mejor_racha), (4, 3, 0, 3));
        assert_eq!((m.de[0].tiempo, m.de[0].puntos, m.de[0].movimientos), (Some(150), Some(901), Some(119)));
        assert_eq!(Marcas::entender(&m.escritas()), m);
        assert_eq!(
            Marcas::entender("robar 1 = 3 a\nbasura\ndías = x 5"),
            Marcas { dias: [5].into(), ..Marcas::default() }
        );
    }

    #[test]
    fn los_dias_seguidos_aguantan_hasta_que_se_falla_uno() {
        let m = Marcas { dias: [10, 12, 13, 14].into(), ..Marcas::default() };
        assert_eq!([14, 15, 16, 12, 11].map(|hoy| m.dias_seguidos(hoy)), [3, 3, 0, 1, 1]);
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
