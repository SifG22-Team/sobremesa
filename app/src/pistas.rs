//! Las pistas: qué conviene hacer ahora y cómo contarlo.

use crate::escena::{Escena, Orden, Sonido};
use crate::juego::Juego;
use nucleo::baraja::Carta;
use nucleo::partida::{Jugada, Reglas, Sitio};
use nucleo::salida::Salida;

/// La jugada que se está enseñando.
pub(crate) struct Pista {
    pub jugada: Jugada,
    pub t: f32,
}

impl Pista {
    pub const DURA: f32 = 7.0;
    /// Lo que tarda la carta fantasma en hacer el camino una vez.
    pub const VUELTA: f32 = 1.5;
}

pub(crate) fn mayuscula(texto: &str) -> String {
    let mut letras = texto.chars();
    letras.next().map_or(String::new(), |c| c.to_uppercase().chain(letras).collect())
}

impl Escena {
    pub(crate) fn dar_pista(&mut self) {
        if self.partida.ganada() {
            return;
        }
        let (jugadas, seguro) = match self.salida() {
            Some(Salida::Si(jugadas)) => (jugadas.clone(), true),
            Some(Salida::No) if self.camino.iter().any(|s| matches!(s, Some(Salida::Si(_)))) => {
                // No hay jugada buena: lo útil es saber hasta dónde volver.
                return self.contar_que_no();
            }
            // Mientras se mira, o si no se sabe, al menos una jugada con sentido.
            _ => (self.tanteo().into_iter().collect(), false),
        };
        let Some(&jugada) = jugadas.first() else {
            return self.avisar("No veo ninguna jugada: prueba a deshacer");
        };
        self.pistas += 1;
        self.pista = Some(Pista { jugada, t: 0.0 });
        let texto = self.explicar(&jugadas);
        let texto = if seguro { texto } else { format!("No lo tengo claro, pero prueba esto: {}", minuscula(&texto)) };
        self.avisar_con(texto, "Hazla", Orden::Hazla, Pista::DURA);
        self.suena(Sonido::Pista, self.tam.0 / 2.0);
    }

    /// La jugada que asomaría en un destello, si se conoce una buena.
    pub(crate) fn proxima(&self) -> Option<Jugada> {
        match self.salida() {
            Some(Salida::Si(jugadas)) => jugadas.first().copied(),
            _ => None,
        }
    }

    /// Sin saber si lleva a ganar, la jugada que más promete.
    fn tanteo(&self) -> Option<Jugada> {
        match self.juego() {
            Juego::Spider => return self.tanteo_de_spider(),
            Juego::CartaBlanca => return self.tanteo_de_blanca(),
            _ => {}
        }
        let mesa = self.partida.mesa();
        let origenes = || (0..7).map(Sitio::Columna).chain([Sitio::Descarte]);
        let segura = origenes().find_map(|de| {
            let carta = self.pila(de).last()?;
            self.partida.segura(*carta).then(|| self.partida.a_base(de)).flatten()
        });
        // Destapar, empezando por donde más hay tapado.
        let mut columnas: Vec<usize> = (0..7).filter(|&i| !mesa.columnas[i].tapadas.is_empty()).collect();
        columnas.sort_by_key(|&i| std::cmp::Reverse(mesa.columnas[i].tapadas.len()));
        let a_columna = |de: Sitio, cuantas: usize| {
            (0..7).map(|i| Jugada::Mover { de, a: Sitio::Columna(i), cuantas }).find(|j| self.partida.vale(*j))
        };
        let destapa = || {
            columnas.iter().find_map(|&i| {
                let cuantas = mesa.columnas[i].vistas.len();
                let de = Sitio::Columna(i);
                a_columna(de, cuantas).or_else(|| (cuantas == 1).then(|| self.partida.a_base(de)).flatten())
            })
        };
        segura
            .or_else(destapa)
            .or_else(|| a_columna(Sitio::Descarte, 1))
            .or_else(|| origenes().find_map(|de| self.partida.a_base(de)))
            .or_else(|| Some(Jugada::Robar).filter(|j| self.partida.vale(*j)))
    }

    /// Alargar una escalera de su palo, destapar o vaciar una columna; y si no hay nada de eso, repartir.
    fn tanteo_de_spider(&self) -> Option<Jugada> {
        let mesa = self.partida.mesa();
        let n = mesa.columnas.len();
        let mut mejor: Option<(i32, Jugada)> = None;
        for (de, a) in (0..n).flat_map(|de| (0..n).map(move |a| (de, a))) {
            let columna = &mesa.columnas[de];
            for cuantas in 1..=columna.vistas.len() {
                let (desde, jugada) =
                    (Sitio::Columna(de), Jugada::Mover { de: Sitio::Columna(de), a: Sitio::Columna(a), cuantas });
                if !self.partida.vale(jugada) {
                    continue;
                }
                let entera = columna.vistas.len() == cuantas;
                let crece = self.seguiria(desde, cuantas, a).saturating_sub(cuantas) as i32;
                let parte = self.partida.coger(desde, cuantas + 1).is_some();
                let vale = crece * 2 + if crece > 0 { 12 } else { 0 } - if parte { 25 } else { 0 }
                    + match (entera, columna.tapadas.is_empty()) {
                        (true, false) => 20,
                        (true, true) => 10,
                        _ => 0,
                    }
                    - if mesa.columnas[a].vistas.is_empty() { 18 } else { 0 };
                if mejor.is_none_or(|(m, _)| vale > m) {
                    mejor = Some((vale, jugada));
                }
            }
        }
        let repartir = Some(Jugada::Robar).filter(|j| self.partida.vale(*j));
        mejor.filter(|(vale, _)| *vale > 0).map(|(_, j)| j).or(repartir).or(mejor.map(|(_, j)| j))
    }

    /// Subir, poner unas sobre otras, vaciar casillas y, si no queda otra, ocuparlas.
    fn tanteo_de_blanca(&self) -> Option<Jugada> {
        let mesa = self.partida.mesa();
        let sueltas = || (0..mesa.celdas.len()).map(Sitio::Celda);
        let columnas = || (0..mesa.columnas.len()).map(Sitio::Columna);
        let vale = |j: &Jugada| self.partida.vale(*j);
        let sube = columnas().chain(sueltas()).find_map(|de| self.partida.a_base(de));
        let sobre = |de: Sitio, cuantas: usize| {
            let con_cartas = columnas().filter(|a| !self.pila(*a).is_empty());
            con_cartas.map(move |a| Jugada::Mover { de, a, cuantas }).find(vale)
        };
        let de_casilla = || sueltas().find_map(|de| sobre(de, 1));
        // Las tiras, enteras: partirlas casi nunca ayuda.
        let tira = |de: Sitio| (1..=13).take_while(|n| self.partida.coger(de, *n).is_some()).last();
        let de_columna = || columnas().find_map(|de| sobre(de, tira(de)?));
        let a_casilla = || {
            let corta = columnas().filter(|de| !self.pila(*de).is_empty()).min_by_key(|de| self.pila(*de).len())?;
            sueltas().map(|a| Jugada::Mover { de: corta, a, cuantas: 1 }).find(vale)
        };
        let a_vacia = || sueltas().find_map(|de| columnas().map(|a| Jugada::Mover { de, a, cuantas: 1 }).find(vale));
        sube.or_else(de_casilla).or_else(de_columna).or_else(a_casilla).or_else(a_vacia)
    }

    /// Con un solo palo no hace falta decir cuál.
    fn nombre(&self, c: &Carta) -> String {
        match self.partida.reglas {
            Reglas::Spider { palos: 1 } => c.nombre_sin_palo().to_owned(),
            _ => c.nombre(),
        }
    }

    /// Lo que hay que hacer, con palabras. Mira también lo que viene después.
    pub(crate) fn explicar(&self, jugadas: &[Jugada]) -> String {
        match jugadas[0] {
            Jugada::Robar if self.juego() == Juego::Spider => "Reparte: una carta más en cada columna".to_owned(),
            Jugada::Robar => self.explicar_robar(jugadas),
            Jugada::Mover { de, a, cuantas } => {
                let pila = self.pila(de);
                let carta = self.nombre(&pila[pila.len() - cuantas]);
                let sobre = self.pila(a).last().map(|c| self.nombre(c));
                let hecho = match (de, a, sobre) {
                    (_, Sitio::Base(_), _) => format!("Sube {carta} a su base"),
                    (_, Sitio::Celda(_), _) => format!("Deja {carta} en una casilla libre"),
                    (Sitio::Base(_), _, Some(otra)) => format!("Baja {carta} de su base sobre {otra}"),
                    (_, _, Some(otra)) if cuantas > 1 => format!("Lleva {carta} y lo que tiene encima sobre {otra}"),
                    (_, _, Some(otra)) => format!("Pon {carta} sobre {otra}"),
                    (_, _, None) if cuantas > 1 => format!("Lleva {carta} y lo que tiene encima a la columna vacía"),
                    (_, _, None) => format!("Lleva {carta} a la columna vacía"),
                };
                let solo_reyes = self.juego() == Juego::Solitario;
                let porque = match (de, a) {
                    (_, Sitio::Columna(a)) if self.seguiria(de, cuantas, a) == 13 => ": completas la escalera",
                    (Sitio::Columna(i), _) if self.pila(de).len() == cuantas => {
                        match (self.partida.mesa().columnas[i].tapadas.is_empty(), solo_reyes) {
                            (false, _) => ": destapas una carta",
                            (true, true) => ": dejas un hueco para un rey",
                            (true, false) => ": dejas una columna vacía",
                        }
                    }
                    _ => "",
                };
                hecho + porque
            }
        }
    }

    fn explicar_robar(&self, jugadas: &[Jugada]) -> String {
        let robos = jugadas.iter().take_while(|j| **j == Jugada::Robar).count();
        let mut luego = self.partida.clone();
        let mut vueltas = 0;
        for _ in 0..robos {
            vueltas += usize::from(luego.mesa().mazo.is_empty());
            luego.jugar(Jugada::Robar);
        }
        let robos = robos - vueltas;
        let veces = if robos == 1 { "roba una vez".to_owned() } else { format!("roba {robos} veces") };
        let da = match (self.partida.mesa().mazo.is_empty(), vueltas) {
            (_, 0) => veces,
            (true, _) if robos == 0 => "dale la vuelta al descarte".to_owned(),
            (true, _) => format!("dale la vuelta al descarte y {veces}"),
            (false, _) => format!("{veces}, con vuelta al descarte por medio"),
        };
        let sale = luego.mesa().descarte.last().map(|c| c.nombre());
        match (jugadas.get(robos + vueltas), sale) {
            (Some(Jugada::Mover { de: Sitio::Descarte, a, .. }), Some(carta)) => {
                let sitio = match a {
                    Sitio::Base(_) => "sube a su base".to_owned(),
                    a => match self.pila(*a).last() {
                        Some(otra) => format!("va sobre {}", otra.nombre()),
                        None => "va a la columna vacía".to_owned(),
                    },
                };
                format!("{}: sale {carta} y {sitio}", mayuscula(&da))
            }
            _ => mayuscula(&da),
        }
    }
}

fn minuscula(texto: &str) -> String {
    let mut letras = texto.chars();
    letras.next().map_or(String::new(), |c| c.to_lowercase().chain(letras).collect())
}
