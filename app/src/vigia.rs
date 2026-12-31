//! Mira en segundo plano si la partida todavía se puede ganar.

use nucleo::partida::{Mesa, Reglas};
use nucleo::salida::{buscar, Empeno, Salida};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::mpsc::{channel, Sender};
use std::sync::Arc;

pub struct Pregunta {
    pub turno: u64,
    /// Cuántas jugadas llevaba hechas esa mesa.
    pub hondo: usize,
    pub mesa: Mesa,
    pub reglas: Reglas,
}

pub struct Vigia {
    preguntas: Sender<(u64, Pregunta)>,
    /// El número de la última pregunta: con una nueva, lo que se estuviera mirando ya no interesa.
    ultima: Arc<AtomicU64>,
}

impl Vigia {
    /// `responder` se llama desde el otro hilo.
    pub fn new(responder: impl Fn(u64, usize, Salida) + Send + 'static) -> Self {
        let (preguntas, llegan) = channel::<(u64, Pregunta)>();
        let ultima = Arc::new(AtomicU64::new(0));
        let vigente = ultima.clone();
        std::thread::spawn(move || {
            while let Ok((numero, p)) = llegan.recv() {
                let sigue = || vigente.load(Relaxed) == numero;
                if !sigue() {
                    continue;
                }
                let salida = buscar(&p.mesa, p.reglas, Empeno::Mucho, &sigue);
                if sigue() {
                    responder(p.turno, p.hondo, salida);
                }
            }
        });
        Vigia { preguntas, ultima }
    }

    pub fn preguntar(&self, pregunta: Pregunta) {
        let numero = self.ultima.fetch_add(1, Relaxed) + 1;
        let _ = self.preguntas.send((numero, pregunta));
    }
}

/// Una pregunta nueva hace que se deje a medias la anterior.
#[test]
fn solo_se_responde_a_la_ultima() {
    use nucleo::partida::Partida;
    let (envia, recibe) = channel();
    let vigia = Vigia::new(move |turno, _, _| envia.send(turno).expect("alguien escucha"));
    let reglas = Reglas::Spider { palos: 4 };
    for turno in 0..20 {
        let mesa = Partida::new(turno, reglas).mesa().clone();
        vigia.preguntar(Pregunta { turno, hondo: 0, mesa, reglas });
    }
    let respuestas: Vec<u64> = std::iter::from_fn(|| recibe.recv_timeout(std::time::Duration::from_secs(8)).ok())
        .take_while(|t| *t != 19)
        .collect();
    assert!(respuestas.len() < 3, "ha perdido el tiempo con {respuestas:?}");
}
