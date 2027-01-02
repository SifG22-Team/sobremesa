//! Lo que se elige una vez y se recuerda para las siguientes.

use crate::arte::{Baraja, Fichas, Mesa};
use crate::juego::Juego;
use crate::memoria::{claves, Carpeta};
use crate::mundo3::Material;
use nucleo::damas;
use nucleo::mahjong::Forma;
use nucleo::minas::Nivel;
use nucleo::partida::{Puntos, Reglas};
use nucleo::tintero;
use nucleo::{ajedrez, backgammon};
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
    /// Empezar por el menú de juegos en lugar de seguir con el último.
    Inicio,
    /// En el Mahjong, oscurecer las fichas que aún no se pueden coger.
    Apagar,
    /// En los de tablero, encender adónde puede ir la pieza cogida.
    Destinos,
    /// Mirar el tablero desde arriba.
    Arriba,
    /// En el Buscaminas, el botón derecho pone también signos de interrogación.
    Dudas,
    /// En el Solitario, que corra el tiempo.
    Reloj,
    /// Con la puntuación de Las Vegas, seguir con las fichas de la partida anterior.
    Hucha,
}

impl Interruptor {
    pub const TODOS: [Interruptor; 13] = [
        Interruptor::Sonido,
        Interruptor::Clic,
        Interruptor::Subir,
        Interruptor::Acabar,
        Interruptor::Guinos,
        Interruptor::Nuevas,
        Interruptor::Inicio,
        Interruptor::Apagar,
        Interruptor::Destinos,
        Interruptor::Arriba,
        Interruptor::Dudas,
        Interruptor::Reloj,
        Interruptor::Hucha,
    ];

    fn clave(self) -> &'static str {
        [
            "sonido",
            "clic",
            "subir",
            "acabar",
            "guinos",
            "actualizar",
            "inicio",
            "apagar",
            "destinos",
            "arriba",
            "dudas",
            "reloj",
            "hucha",
        ][self as usize]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Ajustes {
    pub juego: Juego,
    pub robar: u8,
    pub puntos: Puntos,
    /// Los palos del Spider: 1, 2 o 4.
    pub palos: u8,
    /// El tamaño del Buscaminas.
    pub nivel: Nivel,
    /// Las medidas del que se ha hecho uno.
    pub propio: Nivel,
    /// Si en Corazones y Picas los demás juegan todo lo bien que saben.
    pub listos: bool,
    /// Cómo se apilan las fichas del Mahjong.
    pub forma: Forma,
    pub fichas: Fichas,
    /// Lo difícil que es el Tintero.
    pub tinta: tintero::Nivel,
    /// Lo bien que juega el ordenador al ajedrez, a las damas y al backgammon. En el ajedrez, 0 es otra persona.
    pub niveles: [u8; 3],
    /// Si en el ajedrez y en las damas se juega con las claras.
    pub claras: [bool; 2],
    pub damas: damas::Reglas,
    /// De qué están hechos los tableros y sus piezas.
    pub material: Material,
    pub baraja: Baraja,
    /// Cada juego tiene su mesa.
    pub mesas: [Mesa; Juego::TODOS.len()],
    pub(crate) encendidos: [bool; 13],
    /// Las fichas que se llevan ganadas o perdidas en Las Vegas.
    pub fichas_de_vegas: i32,
    /// Tamaño de la ventana al cerrar, sin contar la escala de la pantalla, y si estaba maximizada.
    pub ventana: Option<(u32, u32, bool)>,
}

impl Default for Ajustes {
    fn default() -> Self {
        Ajustes {
            juego: Juego::Solitario,
            robar: 1,
            puntos: Puntos::Normal,
            palos: 1,
            nivel: Nivel::Principiante,
            propio: Nivel::a_medida(20, 20, 70),
            listos: false,
            forma: Forma::Tortuga,
            fichas: Fichas::Marfil,
            tinta: tintero::Nivel::Tranquilo,
            niveles: [1; 3],
            claras: [true; 2],
            damas: damas::Reglas::Espanolas,
            material: Material::Madera,
            baraja: Baraja::Clasica,
            mesas: [
                Mesa::Tapete,
                Mesa::Tapete,
                Mesa::Tapete,
                Mesa::Aurora,
                Mesa::Tapete,
                Mesa::Pano,
                Mesa::Estera,
                Mesa::Pano,
                Mesa::Tapete,
                Mesa::Caoba,
                Mesa::Aurora,
            ],
            encendidos: [true, true, false, false, true, true, true, false, true, false, true, true, false],
            fichas_de_vegas: 0,
            ventana: None,
        }
    }
}

/// Con cuántos niveles cuenta cada juego de tablero.
const NIVELES: [u8; 3] = [ajedrez::NIVELES, damas::NIVELES, backgammon::NIVELES];
const DAMAS: [(damas::Reglas, &str); 2] =
    [(damas::Reglas::Espanolas, "españolas"), (damas::Reglas::Inglesas, "inglesas")];
const PUNTOS: [(Puntos, &str); 3] =
    [(Puntos::Normal, "normal"), (Puntos::Vegas, "vegas"), (Puntos::Ninguno, "ninguno")];

impl Ajustes {
    pub fn esta(&self, i: Interruptor) -> bool {
        self.encendidos[i as usize]
    }

    pub fn cambiar(&mut self, i: Interruptor) {
        self.encendidos[i as usize] ^= true;
    }

    /// La mesa del juego elegido.
    pub fn mesa(&self) -> Mesa {
        self.mesas[self.juego as usize]
    }

    /// Las reglas del juego elegido, si es de cartas.
    pub fn reglas(&self) -> Option<Reglas> {
        match self.juego {
            Juego::Solitario => Some(Reglas::Solitario { robar: self.robar, puntos: self.puntos }),
            Juego::Spider => Some(Reglas::Spider { palos: self.palos }),
            Juego::CartaBlanca => Some(Reglas::CartaBlanca),
            _ => None,
        }
    }

    /// Qué sitio tiene el juego elegido entre los de tablero.
    fn de_tablero(&self) -> usize {
        let sitio = (self.juego as usize).saturating_sub(Juego::Ajedrez as usize);
        if self.juego.en_tres() {
            sitio
        } else {
            0
        }
    }

    /// Lo bien que juega el ordenador en el juego elegido, si es de tablero.
    pub(crate) fn rival(&self) -> u8 {
        self.niveles[self.de_tablero()]
    }

    pub(crate) fn poner_rival(&mut self, nivel: u8) {
        self.niveles[self.de_tablero()] = nivel;
    }

    pub(crate) fn con_claras(&self) -> bool {
        self.claras.get(self.de_tablero()).copied().unwrap_or(true)
    }

    pub(crate) fn poner_claras(&mut self, si: bool) {
        let i = self.de_tablero();
        if let Some(c) = self.claras.get_mut(i) {
            *c = si;
        }
    }

    pub fn leer(carpeta: &Carpeta) -> Self {
        Self::entender(&carpeta.leer(ARCHIVO))
    }

    pub fn guardar(&self, carpeta: &Carpeta) {
        carpeta.escribir(ARCHIVO, &self.escrito());
    }

    fn entender(texto: &str) -> Self {
        let (mut ajustes, mut a_medida) = (Ajustes::default(), false);
        for (clave, valor) in claves(texto) {
            let interruptor = Interruptor::TODOS.into_iter().find(|i| i.clave() == clave);
            match (clave, valor) {
                ("juego", v) => {
                    ajustes.juego = Juego::TODOS.into_iter().find(|j| j.nombre() == v).unwrap_or(ajustes.juego);
                }
                ("nivel", v) => {
                    let nivel = v.parse().ok().and_then(|n: usize| Nivel::TODOS.get(n.checked_sub(1)?));
                    ajustes.nivel = nivel.copied().unwrap_or(ajustes.nivel);
                    a_medida = v == "a medida";
                }
                ("medidas", v) => {
                    let medidas: Vec<i32> = v.split_whitespace().filter_map(|n| n.parse().ok()).collect();
                    if let [ancho, alto, minas] = medidas[..] {
                        ajustes.propio = Nivel::a_medida(ancho, alto, minas);
                    }
                }
                ("fichas de Las Vegas", v) => ajustes.fichas_de_vegas = v.parse().unwrap_or(0),
                ("mahjong", v) => {
                    ajustes.forma = Forma::TODAS.into_iter().find(|f| f.nombre() == v).unwrap_or(ajustes.forma);
                }
                ("tinta", v) => {
                    let cual = v.parse().ok().and_then(|n: usize| tintero::Nivel::TODOS.get(n).copied());
                    ajustes.tinta = cual.unwrap_or(ajustes.tinta);
                }
                ("fichas", v) => {
                    ajustes.fichas = Fichas::TODAS.into_iter().find(|f| f.clave() == v).unwrap_or(ajustes.fichas);
                }
                ("niveles", v) => {
                    for (i, n) in v.split_whitespace().map(|n| n.parse::<u8>().ok()).enumerate().take(3) {
                        let vale = |n: &u8| (u8::from(i > 0)..=NIVELES[i]).contains(n);
                        ajustes.niveles[i] = n.filter(vale).unwrap_or(ajustes.niveles[i]);
                    }
                }
                ("piezas", v) => {
                    for (claras, v) in ajustes.claras.iter_mut().zip(v.split_whitespace()) {
                        *claras = v != "oscuras";
                    }
                }
                ("damas", v) => ajustes.damas = DAMAS.iter().find(|d| d.1 == v).map_or(ajustes.damas, |d| d.0),
                ("material", v) => {
                    let elegido = Material::TODOS.into_iter().find(|m| m.clave() == v);
                    ajustes.material = elegido.unwrap_or(ajustes.material);
                }
                ("rivales", "listos") => ajustes.listos = true,
                ("rivales", "tranquilos") => ajustes.listos = false,
                ("palos", "1") => ajustes.palos = 1,
                ("palos", "2") => ajustes.palos = 2,
                ("palos", "4") => ajustes.palos = 4,
                ("robar", "1") => ajustes.robar = 1,
                ("robar", "3") => ajustes.robar = 3,
                ("puntos", v) => ajustes.puntos = PUNTOS.iter().find(|p| p.1 == v).map_or(ajustes.puntos, |p| p.0),
                // Hasta la 0.4 había una sola mesa para el Solitario y el Spider.
                ("mesa", v) => {
                    if let Some(mesa) = Mesa::TODAS.into_iter().find(|m| m.nombre() == v) {
                        ajustes.mesas[..2].fill(mesa);
                    }
                }
                ("mesas", v) => {
                    let elegidas = v.split_whitespace().map(|v| Mesa::TODAS.into_iter().find(|m| m.nombre() == v));
                    for (mesa, elegida) in ajustes.mesas.iter_mut().zip(elegidas) {
                        *mesa = elegida.unwrap_or(*mesa);
                    }
                }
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
        if a_medida {
            ajustes.nivel = ajustes.propio;
        }
        ajustes
    }

    fn escrito(&self) -> String {
        let puntos = PUNTOS.iter().find(|p| p.0 == self.puntos).expect("están todas").1;
        let mut texto = format!(
            "juego = {}\nrobar = {}\npuntos = {puntos}\npalos = {}\nnivel = {}\nrivales = {}\nmahjong = {}\nbaraja = {}\nmesas = {}\n",
            self.juego.nombre(),
            self.robar,
            self.palos,
            self.nivel.puesto().map_or("a medida".to_owned(), |n| (n + 1).to_string()),
            if self.listos { "listos" } else { "tranquilos" },
            self.forma.nombre(),
            self.baraja.nombre(),
            self.mesas.map(Mesa::nombre).join(" ")
        );
        let damas = DAMAS.iter().find(|d| d.0 == self.damas).expect("están las dos").1;
        let [a, b, c] = self.niveles;
        let piezas = self.claras.map(|c| if c { "claras" } else { "oscuras" }).join(" ");
        let _ = writeln!(texto, "niveles = {a} {b} {c}\npiezas = {piezas}\ndamas = {damas}");
        let _ = writeln!(texto, "material = {}\nfichas = {}", self.material.clave(), self.fichas.clave());
        let (ancho, alto, minas) = self.propio.medidas();
        let _ = writeln!(texto, "tinta = {}\nmedidas = {ancho} {alto} {minas}", self.tinta as u8);
        let _ = writeln!(texto, "fichas de Las Vegas = {}", self.fichas_de_vegas);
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
                    let encendidos = [0, 1, 2, 3, 4, 5, 6, 3, 2, 5, 4, 1, 6].map(|b| n >> b & 1 == 1);
                    let ventana = (n % 3 > 0).then_some((640 + n, 480, n % 3 == 1));
                    let (juego, palos) = (Juego::TODOS[n as usize % Juego::TODOS.len()], [1, 2, 4][n as usize % 3]);
                    let propio = Nivel::a_medida(9 + n as i32 % 22, 9 + n as i32 % 16, 10 + n as i32);
                    let (nivel, mesas) = (
                        *Nivel::TODOS.get(n as usize % 4).unwrap_or(&propio),
                        std::array::from_fn(|i| [mesa, Mesa::Prisma, mesa, Mesa::Caoba, Mesa::Aurora][i % 5]),
                    );
                    let (listos, forma) = (n % 2 == 0, Forma::TODAS[n as usize % 6]);
                    let (niveles, claras) =
                        ([n as u8 % 6, n as u8 % 3 + 1, n as u8 / 3 % 3 + 1], [n % 2 == 0, n % 3 == 0]);
                    let (damas, material) = (DAMAS[n as usize % 2].0, Material::TODOS[n as usize % 3]);
                    let ajustes = Ajustes {
                        niveles,
                        claras,
                        damas,
                        material,
                        juego,
                        robar,
                        puntos,
                        palos,
                        nivel,
                        propio,
                        listos,
                        forma,
                        fichas: Fichas::TODAS[n as usize % 4],
                        tinta: tintero::Nivel::TODOS[n as usize % 5],
                        baraja,
                        mesas,
                        encendidos,
                        fichas_de_vegas: n as i32 - 40,
                        ventana,
                    };
                    assert_eq!(Ajustes::entender(&ajustes.escrito()), ajustes);
                }
            }
        }
    }
    let raro = "cualquier\ncosa = 7\nbaraja = de nadie\nrobar = 9\nventana = 3 a\nsonido = quizá";
    assert_eq!(Ajustes::entender(raro), Ajustes::default());
    assert_eq!(Ajustes::entender(""), Ajustes::default());
    // La mesa que se tenía con la 0.4 se queda en los dos juegos que había.
    let mesas = Ajustes::entender("mesa = Mármol").mesas;
    assert_eq!(mesas[..4], [Mesa::Marmol, Mesa::Marmol, Mesa::Tapete, Mesa::Aurora]);
}
