//! Los juegos que llevan su propia mesa: lo que la escena les pide y lo que ellos le piden a ella.
//! Cada uno guarda sus reglas, dónde está cada cosa y cómo se mueve; la escena pone lo que es común a todos.

use crate::ajustes::{Ajustes, Interruptor};
use crate::arte::Fichas;
use crate::bazas::MesaDeBazas;
use crate::cuadro::{Caja, Cuadro};
use crate::escena::{acerca, Escena, Orden, Resumen, Sonido};
use crate::guia::Idea;
use crate::interfaz::{Capa, Dato, Pluma};
use crate::juego::{
    modo_de_ajedrez, modo_de_backgammon, modo_de_bazas, modo_de_damas, modo_de_mahjong, modo_de_tintero, Juego, Medidas,
};
use crate::mahjong::MesaDeMahjong;
use crate::mesa_backgammon::MesaDeBackgammon;
use crate::mesa_tintero::MesaDeTintero;
use crate::mundo3::Material;
use crate::tableros::MesaDeCuadros;
use std::f32::consts::PI;

/// Lo que un juego necesita saber de la ventana para colocarse.
pub(crate) struct Ventana {
    pub tam: (f32, f32),
    /// Puntos de pantalla por centésima de mesa.
    pub u: f32,
    pub escala: f32,
    /// Dónde acaba la barra de arriba y dónde empieza la de abajo.
    pub cima: f32,
    pub abajo: f32,
    /// Si no está encima de otra cosa.
    pub raton: Option<(f32, f32)>,
    pub dorso: usize,
    /// El tamaño de las cartas de la lámina.
    pub m: Medidas,
    /// Si en el Mahjong se oscurecen las fichas que no se pueden coger.
    pub apaga: bool,
    /// Si en los tableros se enciende adónde puede ir la pieza cogida, y si se miran desde arriba.
    pub destinos: bool,
    pub arriba: bool,
    pub material: Material,
    pub fichas: Fichas,
    /// Si hay un panel abierto encima.
    pub tapada: bool,
    pub con_guia: bool,
    /// Hay un menú abierto o la guía está contando algo: que nadie juegue mientras tanto.
    pub quieta: bool,
    /// Si es la ventana en la que se está.
    pub atendida: bool,
}

/// Lo que pasa en el juego y le toca hacer a la escena.
pub(crate) enum Efecto {
    /// Un sonido y a qué altura de la ventana.
    Suena(Sonido, f32),
    /// Saltan chispas de ahí.
    Brilla(Caja),
    /// Por qué no se puede hacer algo.
    Avisa(String),
    /// El jugador ha hecho algo: ya es una partida empezada.
    Jugado,
    /// La partida ha echado a andar, aunque el jugador aún no haya hecho nada.
    Empieza,
    /// Ha movido el otro: hay algo nuevo que guardar.
    Guarda,
    /// Ha cambiado lo que hay que contar en la guía.
    Turno,
}

/// Cómo ha acabado una partida.
pub(crate) struct Fin {
    pub ganada: bool,
    /// Ni ganada ni perdida.
    pub empate: bool,
    pub titulo: &'static str,
    /// Los puntos, en los juegos en los que más es mejor.
    pub puntos: Option<u32>,
    pub lineas: Vec<String>,
}

/// Lo que dice la guía en cada momento.
pub(crate) enum Leccion {
    /// Le toca hacer algo al jugador.
    Haz(String, String),
    /// Están jugando los demás.
    Mira(String, String),
}

/// Lo que se ha girado la vista de un tablero arrastrando con el botón derecho.
#[derive(Clone, Copy, Default)]
pub(crate) struct Vuelta {
    pub lado: f32,
    pub alto: f32,
    /// Está volviendo a ponerse de frente.
    vuelve: bool,
}

impl Vuelta {
    /// `cuanto` es lo que se ha movido el ratón, en partes del alto de la ventana. Sin nada, vuelve a su sitio.
    pub fn gira(&mut self, cuanto: Option<(f32, f32)>, alto: f32) {
        self.vuelve = cuanto.is_none();
        if let Some((x, y)) = cuanto {
            self.lado = (self.lado - x * 3.4 + PI).rem_euclid(2.0 * PI) - PI;
            self.alto = (alto + self.alto + y * 2.2).clamp(0.42, 1.50) - alto;
        }
    }

    pub fn mover(&mut self, dt: f32) -> bool {
        if !self.vuelve {
            return false;
        }
        (self.lado, self.alto) = (acerca(self.lado, 0.0, 9.0, dt), acerca(self.alto, 0.0, 9.0, dt));
        if self.lado.abs().max(self.alto.abs()) < 0.002 {
            *self = Vuelta::default();
        }
        true
    }
}

pub(crate) trait Aparte {
    fn modo(&self) -> usize;
    /// Si se apunta en las marcas. Entre dos personas, no.
    fn cuenta(&self) -> bool {
        true
    }
    /// Lo que se ha elegido además del modo: contra quién se juega y si es con las claras.
    fn eleccion(&self) -> (u8, bool) {
        (0, true)
    }
    fn numero(&self) -> u64;
    fn segundos(&self) -> u32;
    fn tic(&mut self);
    /// Las jugadas, las manos o lo que se cuente al acabar.
    fn jugadas(&self) -> usize;
    /// Ha acabado una parte y espera a que el jugador quiera seguir.
    fn en_pausa(&self) -> bool {
        false
    }
    /// Si espera a que el jugador haga algo.
    fn me_toca(&self) -> bool {
        true
    }
    /// Cómo ha acabado, aunque en la mesa aún se esté viendo.
    fn desenlace(&self) -> Option<Fin>;
    /// Si ya se ha visto entero lo último que ha pasado.
    fn visto(&self) -> bool;
    /// Solo cuando ya se ha visto cómo acaba.
    fn fin(&self) -> Option<Fin> {
        self.desenlace().filter(|_| self.visto())
    }
    fn escrita(&self) -> String;
    /// La parte que se lleva hecha, de 0 a 1: la mesa se va iluminando.
    fn avance(&self) -> f32;
    /// Lo que se ve en la barra de arriba y las cuentas de la de abajo, sin el tiempo.
    fn estado(&self) -> ([f32; 3], String);
    fn datos(&self) -> Vec<Dato>;

    fn entrada(&mut self, v: &Ventana);
    fn asentar(&mut self, v: &Ventana);
    /// Devuelve si algo se sigue moviendo.
    fn mover(&mut self, v: &Ventana, dt: f32, efectos: &mut Vec<Efecto>) -> bool;
    fn pintar(&self, v: &Ventana, c: &mut Cuadro);
    /// Lo que va por encima: nombres, botones y cuentas.
    fn letreros(&self, v: &Ventana, p: &mut Pluma);
    fn viva(&self, v: &Ventana) -> bool;
    fn aprieta(&mut self, v: &Ventana);
    fn suelta(&mut self, v: &Ventana, efectos: &mut Vec<Efecto>);
    fn cancela(&mut self);
    /// Uno de los botones de `letreros`.
    fn toca(&mut self, boton: u8, v: &Ventana, efectos: &mut Vec<Efecto>);
    /// La barra espaciadora: no esperar más, o el botón que haya a la vista.
    fn sigue(&mut self, v: &Ventana, efectos: &mut Vec<Efecto>);

    /// Si se puede deshacer y rehacer, en los juegos en los que se puede volver atrás.
    fn vuelve(&self) -> Option<(bool, bool)> {
        None
    }
    fn deshacer(&mut self, _cuantas: usize, _v: &Ventana, _efectos: &mut Vec<Efecto>) {}
    fn rehacer(&mut self, _v: &Ventana, _efectos: &mut Vec<Efecto>) {}

    /// Enciende lo que conviene hacer, dice por qué y qué botón lo hace.
    fn pista(&mut self) -> Option<(String, &'static str, Orden)>;
    fn hazla(&mut self, v: &Ventana, efectos: &mut Vec<Efecto>);
    /// Un destello en lo que se podría hacer, sin decir nada.
    fn guina(&mut self);
    /// El botón derecho. Devuelve si lo que se quiere es una pista.
    fn derecho(&mut self, _v: &Ventana, _efectos: &mut Vec<Efecto>) -> bool {
        true
    }
    /// Gira la vista, en los que se ven en tres dimensiones. Sin nada, la pone otra vez de frente.
    fn gira(&mut self, _cuanto: Option<(f32, f32)>) {}
    /// Dónde acaban los avisos, si abajo tapan algo.
    fn donde_avisar(&self, _v: &Ventana) -> Option<f32> {
        None
    }
    fn leccion(&mut self, vistas: &mut Vec<Idea>) -> Leccion;
    /// Dónde está cada parte de la mesa que se señala en la guía.
    fn parte(&self, v: &Ventana, cual: u8) -> Option<Caja>;

    #[cfg(test)]
    fn de_bazas(&self) -> Option<&MesaDeBazas> {
        None
    }

    #[cfg(test)]
    fn de_mahjong(&self) -> Option<&MesaDeMahjong> {
        None
    }

    #[cfg(test)]
    fn de_cuadros(&self) -> Option<&MesaDeCuadros> {
        None
    }

    #[cfg(test)]
    fn de_backgammon(&self) -> Option<&MesaDeBackgammon> {
        None
    }

    #[cfg(test)]
    fn de_tintero(&self) -> Option<&MesaDeTintero> {
        None
    }
}

/// Qué modo se ha elegido en un juego con su propia mesa, por su sitio en `MODOS`.
pub(crate) fn modo_elegido(ajustes: &Ajustes) -> usize {
    match ajustes.juego {
        Juego::Mahjong => modo_de_mahjong(ajustes.forma),
        Juego::Ajedrez => modo_de_ajedrez(ajustes.rival()),
        Juego::Damas => modo_de_damas(ajustes.damas, ajustes.rival()),
        Juego::Backgammon => modo_de_backgammon(ajustes.rival()),
        Juego::Tintero => modo_de_tintero(ajustes.tinta),
        juego => modo_de_bazas(juego == Juego::Corazones, ajustes.listos),
    }
}

/// Si esa partida es como dicen los ajustes.
pub(crate) fn es_la_elegida(o: &dyn Aparte, ajustes: &Ajustes) -> bool {
    let igual = !matches!(ajustes.juego, Juego::Ajedrez | Juego::Damas)
        || o.eleccion() == (ajustes.rival(), ajustes.con_claras());
    igual && o.modo() == modo_elegido(ajustes)
}

fn en_caja<M: Aparte + 'static>(mesa: M) -> Box<dyn Aparte> {
    Box::new(mesa)
}

/// Reparte una partida del juego elegido.
fn nueva(numero: u64, ajustes: &Ajustes) -> Option<Box<dyn Aparte>> {
    let (rival, claras) = (ajustes.rival(), ajustes.con_claras());
    match ajustes.juego {
        Juego::Mahjong => Some(en_caja(MesaDeMahjong::nueva(numero, ajustes.forma))),
        Juego::Ajedrez => Some(en_caja(MesaDeCuadros::de_ajedrez(numero, rival, claras))),
        Juego::Damas => Some(en_caja(MesaDeCuadros::de_damas(numero, ajustes.damas, rival, claras))),
        Juego::Backgammon => Some(en_caja(MesaDeBackgammon::nueva(numero, rival))),
        Juego::Tintero => Some(en_caja(MesaDeTintero::nueva(numero, ajustes.tinta))),
        juego => MesaDeBazas::nueva(juego, numero, ajustes.listos).map(en_caja),
    }
}

pub(crate) fn leida(juego: Juego, texto: &str) -> Option<Box<dyn Aparte>> {
    match juego {
        Juego::Mahjong => MesaDeMahjong::leida(texto).map(en_caja),
        Juego::Ajedrez => MesaDeCuadros::ajedrez_leido(texto).map(en_caja),
        Juego::Damas => MesaDeCuadros::damas_leidas(texto).map(en_caja),
        Juego::Backgammon => MesaDeBackgammon::leida(texto).map(en_caja),
        Juego::Tintero => MesaDeTintero::leida(texto).map(en_caja),
        juego => MesaDeBazas::leida(juego, texto).map(en_caja),
    }
}

pub(crate) fn de_guia(juego: Juego, numero: u64) -> Option<Box<dyn Aparte>> {
    match juego {
        Juego::Mahjong => Some(en_caja(MesaDeMahjong::de_guia(numero))),
        Juego::Ajedrez => Some(en_caja(MesaDeCuadros::guia_de_ajedrez(numero))),
        Juego::Damas => Some(en_caja(MesaDeCuadros::guia_de_damas(numero))),
        Juego::Backgammon => Some(en_caja(MesaDeBackgammon::de_guia(numero))),
        Juego::Tintero => Some(en_caja(MesaDeTintero::de_guia(numero))),
        juego => MesaDeBazas::de_guia(juego, numero).map(en_caja),
    }
}

impl Escena {
    pub(crate) fn ventana(&self) -> Ventana {
        let libre = !self.capa_abierta && !self.en_inicio && self.fiesta.is_none();
        Ventana {
            tam: self.tam,
            u: self.u,
            escala: self.escala,
            cima: self.cima,
            abajo: self.alto_de_mandos(),
            raton: Some(self.raton).filter(|p| libre && p.0 >= 0.0),
            dorso: self.ajustes.mesa().dorso(),
            m: self.m,
            apaga: self.guia.is_some() || self.ajustes.esta(Interruptor::Apagar),
            destinos: self.guia.is_some() || self.ajustes.esta(Interruptor::Destinos),
            arriba: self.ajustes.esta(Interruptor::Arriba),
            material: self.ajustes.material,
            fichas: self.ajustes.fichas,
            tapada: self.capa_abierta && matches!(self.capa, Some(Capa::Panel(_))),
            con_guia: self.guia.is_some(),
            // Ya ganada, que se termine de ver cómo acaba aunque la guía esté hablando.
            quieta: self.capa_abierta || self.guia_en_pausa() && !self.acabada(),
            atendida: self.atendida,
        }
    }

    /// Hace algo con el juego que lleva su propia mesa y atiende a lo que pida.
    pub(crate) fn con_otro<R>(
        &mut self,
        hacer: impl FnOnce(&mut dyn Aparte, &Ventana, &mut Vec<Efecto>) -> R,
    ) -> Option<R> {
        let v = self.ventana();
        let mut efectos = Vec::new();
        let r = hacer(self.otro.as_mut()?.as_mut(), &v, &mut efectos);
        for efecto in efectos {
            match efecto {
                Efecto::Suena(sonido, x) => self.suena(sonido, x),
                Efecto::Brilla(caja) => self.destellos(caja),
                Efecto::Avisa(texto) => self.avisar(&texto),
                Efecto::Jugado => {
                    (self.empezada, self.quieto, self.sin_guardar) = (true, 0.0, Some(0.0));
                    (self.aviso, self.por_confirmar) = (None, None);
                }
                Efecto::Empieza => (self.empezada, self.sin_guardar) = (true, Some(0.0)),
                Efecto::Guarda => self.sin_guardar = Some(0.0),
                Efecto::Turno => self.contar_si_mira(),
            }
        }
        Some(r)
    }

    pub(crate) fn poner_otro(&mut self, otro: Option<Box<dyn Aparte>>) {
        (self.otro, self.minas) = (otro, None);
        (self.camino, self.pendiente) = (vec![None], false);
        self.estrenar();
    }

    /// Empieza esa partida del juego elegido, que lleva su propia mesa.
    pub(crate) fn empezar_otro(&mut self, numero: u64, dia: Option<i32>) {
        self.abandonar();
        self.poner_otro(nueva(numero, &self.ajustes));
        // Entre dos personas no se apunta nada, tampoco el día.
        self.dia = dia.filter(|_| self.cuenta());
    }

    /// Si se puede deshacer y rehacer ahora mismo, en los juegos en los que se puede volver atrás.
    pub(crate) fn vuelve(&self) -> Option<(bool, bool)> {
        match &self.otro {
            Some(o) => o.vuelve(),
            None if self.minas.is_some() => None,
            None => Some((self.partida.se_puede_deshacer(), self.partida.rehacer().is_some())),
        }
    }

    /// Si esta partida se apunta en las marcas.
    pub(crate) fn cuenta(&self) -> bool {
        let a_medida = self.minas.as_ref().is_some_and(|t| t.campo.nivel.puesto().is_none());
        !a_medida && self.otro.as_ref().is_none_or(|o| o.cuenta())
    }

    pub(crate) fn mover_otro(&mut self, dt: f32) -> bool {
        let movido = self.con_otro(|o, v, efectos| o.mover(v, dt, efectos)).unwrap_or(false);
        let fin = self.otro.as_ref().filter(|_| !movido && self.fiesta.is_none()).and_then(|o| o.fin());
        match fin {
            Some(fin) => {
                self.acabar_otro(fin);
                true
            }
            None => movido,
        }
    }

    pub(crate) fn acabar_otro(&mut self, fin: Fin) {
        (self.fiesta, self.aviso) = (Some(0.0), None);
        if fin.ganada || self.guia.is_some() {
            self.suena(Sonido::Victoria, self.tam.0 / 2.0);
        }
        if self.guia.is_some() {
            return self.acabar_la_guia();
        }
        self.carpeta_borrar();
        if fin.empate || !self.cuenta() {
            if self.cuenta() {
                self.apuntar_tablas();
            }
            self.resumen = Some(Resumen { titulo: fin.titulo, lineas: fin.lineas, perdida: fin.empate });
        } else if fin.ganada {
            self.apuntar_victoria(fin.titulo, fin.puntos, fin.lineas);
        } else {
            self.apuntar_derrota();
            self.resumen = Some(Resumen { titulo: fin.titulo, lineas: fin.lineas, perdida: true });
        }
    }

    pub(crate) fn pista_de_otro(&mut self) {
        let Some((texto, boton, orden)) = self.con_otro(|o, _, _| o.pista()).flatten() else { return };
        self.pistas += 1;
        self.avisar_con(texto, boton, orden, DURA_LA_PISTA);
        self.suena(Sonido::Pista, self.tam.0 / 2.0);
    }
}

/// Segundos que se queda encendida una pista, y los que dura un destello.
pub(crate) const DURA_LA_PISTA: f32 = 8.0;
pub(crate) const DURA_EL_GUINO: f32 = 1.5;
