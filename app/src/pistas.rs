//! Las pistas: qué conviene hacer ahora y cómo contarlo.

use crate::escena::{Escena, Orden, Sonido, Visto};
use nucleo::salida::Salida;
use nucleo::solitario::{Jugada, Sitio};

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

fn mayuscula(texto: &str) -> String {
    let mut letras = texto.chars();
    letras.next().map_or(String::new(), |c| c.to_uppercase().chain(letras).collect())
}

impl Escena {
    pub(crate) fn dar_pista(&mut self) {
        if self.partida.ganada() {
            return;
        }
        let (jugadas, seguro) = match &self.salida {
            Some(Salida::Si(jugadas)) => (jugadas.clone(), true),
            Some(Salida::No) if self.camino.contains(&Visto::Si) => {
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
        match &self.salida {
            Some(Salida::Si(jugadas)) => jugadas.first().copied(),
            _ => None,
        }
    }

    /// Sin saber si lleva a ganar, la jugada que más promete.
    fn tanteo(&self) -> Option<Jugada> {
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

    /// Lo que hay que hacer, con palabras. Mira también lo que viene después.
    pub(crate) fn explicar(&self, jugadas: &[Jugada]) -> String {
        match jugadas[0] {
            Jugada::Robar => self.explicar_robar(jugadas),
            Jugada::Mover { de, a, cuantas } => {
                let pila = self.pila(de);
                let carta = pila[pila.len() - cuantas].nombre();
                let sobre = self.pila(a).last().map(|c| c.nombre());
                let hecho = match (de, a, sobre) {
                    (_, Sitio::Base(_), _) => format!("Sube {carta} a su base"),
                    (Sitio::Base(_), _, Some(otra)) => format!("Baja {carta} de su base sobre {otra}"),
                    (_, _, Some(otra)) if cuantas > 1 => format!("Lleva {carta} y lo que tiene encima sobre {otra}"),
                    (_, _, Some(otra)) => format!("Pon {carta} sobre {otra}"),
                    (_, _, None) if cuantas > 1 => format!("Lleva {carta} y lo que tiene encima a la columna vacía"),
                    (_, _, None) => format!("Lleva {carta} a la columna vacía"),
                };
                let porque = match de {
                    Sitio::Columna(i) if self.pila(de).len() == cuantas => {
                        if self.partida.mesa().columnas[i].tapadas.is_empty() {
                            ": dejas un hueco para un rey"
                        } else {
                            ": destapas una carta"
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
