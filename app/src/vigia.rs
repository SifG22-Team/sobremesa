//! Mira en segundo plano si la partida todavía se puede ganar.

use nucleo::salida::{buscar, Salida};
use nucleo::solitario::Mesa;
use std::sync::mpsc::{channel, Sender};

/// Posiciones que se miran como mucho: unas décimas de segundo.
pub const LIMITE: usize = 60_000;

pub struct Pregunta {
    pub turno: u64,
    /// Cuántas jugadas llevaba hechas esa mesa.
    pub hondo: usize,
    pub mesa: Mesa,
    pub robar: u8,
}

pub struct Vigia(Sender<Pregunta>);

impl Vigia {
    /// `responder` se llama desde el otro hilo.
    pub fn new(responder: impl Fn(u64, usize, Salida) + Send + 'static) -> Self {
        let (preguntas, llegan) = channel::<Pregunta>();
        std::thread::spawn(move || {
            while let Ok(mut pregunta) = llegan.recv() {
                // Si se han hecho varias jugadas seguidas, solo importa la última.
                while let Ok(otra) = llegan.try_recv() {
                    pregunta = otra;
                }
                responder(pregunta.turno, pregunta.hondo, buscar(&pregunta.mesa, pregunta.robar, LIMITE));
            }
        });
        Vigia(preguntas)
    }

    pub fn preguntar(&self, pregunta: Pregunta) {
        let _ = self.0.send(pregunta);
    }
}
