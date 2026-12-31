//! Lo que se elige una vez y se recuerda para las siguientes.

use crate::arte::{Baraja, Mesa};
use crate::memoria::{claves, Carpeta};
use nucleo::solitario::{Puntos, Reglas};
use std::fmt::Write;

const ARCHIVO: &str = "ajustes.txt";

/// Lo que solo puede estar encendido o apagado.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Interruptor {
    Sonido,
    /// Un clic lleva la carta a su mejor sitio.
    Clic,
    /// Las cartas que ya no hacen falta suben solas a su base.
    Subir,
    /// Autocompletar en cuanto se pueda, sin preguntar.
    Acabar,
    /// Un destello en la carta que toca cuando se lleva un rato sin mover nada.
    Guinos,
    /// Buscar versiones nuevas y ponerlas.
    Nuevas,
}

impl Interruptor {
    pub const TODOS: [Interruptor; 6] = [
        Interruptor::Sonido,
        Interruptor::Clic,
        Interruptor::Subir,
        Interruptor::Acabar,
        Interruptor::Guinos,
        Interruptor::Nuevas,
    ];

    fn clave(self) -> &'static str {
        ["sonido", "clic", "subir", "acabar", "guinos", "actualizar"][self as usize]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Ajustes {
    pub robar: u8,
    pub puntos: Puntos,
    pub baraja: Baraja,
    pub mesa: Mesa,
    pub(crate) encendidos: [bool; 6],
    /// Tamaño de la ventana al cerrar, sin contar la escala de la pantalla, y si estaba maximizada.
    pub ventana: Option<(u32, u32, bool)>,
}

impl Default for Ajustes {
    fn default() -> Self {
        Ajustes {
            robar: 1,
            puntos: Puntos::Normal,
            baraja: Baraja::Clasica,
            mesa: Mesa::Tapete,
            encendidos: [true, true, false, false, true, true],
            ventana: None,
        }
    }
}

const PUNTOS: [(Puntos, &str); 3] =
    [(Puntos::Normal, "normal"), (Puntos::Vegas, "vegas"), (Puntos::Ninguno, "ninguno")];

impl Ajustes {
    pub fn esta(&self, i: Interruptor) -> bool {
        self.encendidos[i as usize]
    }

    pub fn cambiar(&mut self, i: Interruptor) {
        self.encendidos[i as usize] ^= true;
    }

    pub fn reglas(&self) -> Reglas {
        Reglas { robar: self.robar, puntos: self.puntos }
    }

    pub fn leer(carpeta: &Carpeta) -> Self {
        Self::entender(&carpeta.leer(ARCHIVO))
    }

    pub fn guardar(&self, carpeta: &Carpeta) {
        carpeta.escribir(ARCHIVO, &self.escrito());
    }

    fn entender(texto: &str) -> Self {
        let mut ajustes = Ajustes::default();
        for (clave, valor) in claves(texto) {
            let interruptor = Interruptor::TODOS.into_iter().find(|i| i.clave() == clave);
            match (clave, valor) {
                ("robar", "1") => ajustes.robar = 1,
                ("robar", "3") => ajustes.robar = 3,
                ("puntos", v) => ajustes.puntos = PUNTOS.iter().find(|p| p.1 == v).map_or(ajustes.puntos, |p| p.0),
                ("mesa", v) => ajustes.mesa = Mesa::TODAS.into_iter().find(|m| m.nombre() == v).unwrap_or(ajustes.mesa),
                ("baraja", v) => {
                    ajustes.baraja = Baraja::TODAS.into_iter().find(|b| b.nombre() == v).unwrap_or(ajustes.baraja)
                }
                ("ventana", v) => {
                    let mut partes = v.split_whitespace();
                    let mut lado = || partes.next()?.parse().ok().filter(|l| (300..20_000).contains(l));
                    if let (Some(w), Some(h)) = (lado(), lado()) {
                        ajustes.ventana = Some((w, h, partes.next() == Some("maximizada")));
                    }
                }
                (_, "sí" | "no") => {
                    if let Some(i) = interruptor {
                        ajustes.encendidos[i as usize] = valor == "sí";
                    }
                }
                _ => {}
            }
        }
        ajustes
    }

    fn escrito(&self) -> String {
        let puntos = PUNTOS.iter().find(|p| p.0 == self.puntos).expect("están todas").1;
        let mut texto = format!(
            "robar = {}\npuntos = {puntos}\nbaraja = {}\nmesa = {}\n",
            self.robar,
            self.baraja.nombre(),
            self.mesa.nombre()
        );
        for i in Interruptor::TODOS {
            let _ = writeln!(texto, "{} = {}", i.clave(), if self.esta(i) { "sí" } else { "no" });
        }
        if let Some((w, h, maximizada)) = self.ventana {
            let _ = writeln!(texto, "ventana = {w} {h}{}", if maximizada { " maximizada" } else { "" });
        }
        texto
    }
}

#[test]
fn se_lee_lo_que_se_guarda() {
    let mut n = 0;
    for robar in [1, 3] {
        for (puntos, _) in PUNTOS {
            for baraja in Baraja::TODAS {
                for mesa in Mesa::TODAS {
                    n += 1;
                    let encendidos = [0, 1, 2, 3, 4, 5].map(|b| n >> b & 1 == 1);
                    let ventana = (n % 3 > 0).then_some((640 + n, 480, n % 3 == 1));
                    let ajustes = Ajustes { robar, puntos, baraja, mesa, encendidos, ventana };
                    assert_eq!(Ajustes::entender(&ajustes.escrito()), ajustes);
                }
            }
        }
    }
    let raro = "cualquier\ncosa = 7\nbaraja = de nadie\nrobar = 9\nventana = 3 a\nsonido = quizá";
    assert_eq!(Ajustes::entender(raro), Ajustes::default());
}
