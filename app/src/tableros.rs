//! La mesa del ajedrez y la de las damas: las piezas en tres dimensiones, cómo se mueven y quién contesta.

use crate::aparte::{Aparte, Efecto, Fin, Leccion, Ventana, Vuelta, DURA_EL_GUINO, DURA_LA_PISTA};
use crate::arte::Peso;
use crate::cuadro::{Caja, Clase as Pinta, Cuadro, Pieza as Trozo, BASE};
use crate::escena::{acerca, Orden, Sonido};
use crate::guia::Idea;
use crate::interfaz::{con, Dato, Pluma, MARFIL};
use crate::juego::{modo_de_ajedrez, modo_de_damas};
use crate::mallas::{Malla, BORDE, FICHA, GRUESO, MEDIO, V3};
use crate::mundo3::{girado, Camara, Cuerpo, Mundo3, Tablero, CUERPO};
use crate::pistas::mayuscula;
use nucleo::ajedrez::{self, nombre_de_casilla, Ajedrez, Clase};
use nucleo::damas::{self, Damas, Reglas};
use nucleo::{busca_ajedrez, busca_damas};
use std::collections::VecDeque;
use std::f32::consts::{FRAC_PI_2, PI};
use std::sync::mpsc::{channel, Receiver};

const VERDE: [f32; 3] = [0.30, 0.78, 0.42];
const ROJO: [f32; 3] = [0.95, 0.20, 0.14];
const AZUL: [f32; 3] = [0.30, 0.62, 1.00];
const DORADO: [f32; 3] = [1.00, 0.74, 0.26];
/// Lo que se inclina la cámara: sentado a la mesa o mirando desde arriba.
const SENTADO: f32 = 0.86;
const DESDE_ARRIBA: f32 = 1.48;
/// Lo que se espera el ordenador para que se vea lo que ha hecho uno, aunque ya sepa qué jugar.
const PIENSA_AL_MENOS: f32 = 0.35;
/// Segundos que se ve lo que amenaza una pieza.
const DURA_LA_MIRADA: f32 = 5.0;

/// Con qué reglas se juega.
enum Partida {
    Ajedrez(Ajedrez),
    Damas(Damas),
}

#[derive(Clone, PartialEq, Debug)]
enum Suya {
    Ajedrez(ajedrez::Jugada),
    Damas(damas::Jugada),
}

/// Una jugada, contada igual para los dos juegos.
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct Movida {
    /// Por dónde pasa, con la salida y la llegada.
    pub camino: Vec<u8>,
    comidas: Vec<u8>,
    torre: Option<(u8, u8)>,
    corona: Option<Clase>,
    suya: Suya,
}

impl Movida {
    pub fn de(&self) -> u8 {
        self.camino[0]
    }

    pub fn a(&self) -> u8 {
        *self.camino.last().expect("siempre llega a algún sitio")
    }
}

/// Lo que hay en una casilla.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Ser {
    blanca: bool,
    malla: Malla,
    /// Una dama de las damas: lleva la corona encima.
    dama: bool,
}

impl Partida {
    fn seres(&self) -> Vec<(u8, Ser)> {
        match self {
            Partida::Ajedrez(a) => de_ajedrez(a.posicion()),
            Partida::Damas(d) => de_damas(d.posicion()),
        }
    }

    /// Con qué se empezó.
    fn de_salida(&self) -> Vec<(u8, Ser)> {
        match self {
            Partida::Ajedrez(a) => de_ajedrez(&a.posiciones()[0]),
            Partida::Damas(d) => de_damas(&d.posiciones()[0]),
        }
    }

    fn contar(&self, j: Suya) -> Movida {
        match j {
            Suya::Ajedrez(s) => {
                let Partida::Ajedrez(a) = self else { unreachable!("es de ajedrez") };
                let es_rey = a.posicion().en(s.de).is_some_and(|p| p.clase == Clase::Rey);
                Movida {
                    camino: vec![s.de, s.a],
                    comidas: a.posicion().comida(s).map(|c| c.0).into_iter().collect(),
                    torre: s.torre_del_enroque().filter(|_| es_rey),
                    corona: s.corona,
                    suya: j,
                }
            }
            Suya::Damas(ref s) => {
                Movida { camino: s.camino.clone(), comidas: s.comidas.clone(), torre: None, corona: None, suya: j }
            }
        }
    }

    fn legales(&self) -> Vec<Movida> {
        let v: Vec<Suya> = match self {
            Partida::Ajedrez(a) if a.acabada().is_none() => {
                a.posicion().legales().into_iter().map(Suya::Ajedrez).collect()
            }
            Partida::Damas(d) if d.acabada().is_none() => d.posicion().legales().into_iter().map(Suya::Damas).collect(),
            _ => vec![],
        };
        v.into_iter().map(|j| self.contar(j)).collect()
    }

    fn jugar(&mut self, m: &Movida) -> bool {
        match (self, &m.suya) {
            (Partida::Ajedrez(a), Suya::Ajedrez(j)) => a.jugar(*j),
            (Partida::Damas(d), Suya::Damas(j)) => d.jugar(j),
            _ => false,
        }
    }

    fn me_toca(&self) -> bool {
        match self {
            Partida::Ajedrez(a) => a.me_toca(),
            Partida::Damas(d) => d.me_toca(),
        }
    }

    fn acabada(&self) -> bool {
        match self {
            Partida::Ajedrez(a) => a.acabada().is_some(),
            Partida::Damas(d) => d.acabada().is_some(),
        }
    }

    fn mueven_blancas(&self) -> bool {
        match self {
            Partida::Ajedrez(a) => a.posicion().blancas,
            Partida::Damas(d) => d.posicion().turno_blancas,
        }
    }

    fn con_blancas(&self) -> bool {
        match self {
            Partida::Ajedrez(a) => a.con_blancas,
            Partida::Damas(d) => d.con_blancas,
        }
    }

    fn hechas(&self) -> usize {
        match self {
            Partida::Ajedrez(a) => a.hechas().len(),
            Partida::Damas(d) => d.hechas().len(),
        }
    }

    /// La última que se ha hecho: de dónde a dónde.
    fn ultima(&self) -> Option<(u8, u8)> {
        match self {
            Partida::Ajedrez(a) => a.hechas().last().map(|j| (j.de, j.a)),
            Partida::Damas(d) => d.hechas().last().map(|j| (j.de(), j.a())),
        }
    }

    /// En las damas españolas la diagonal grande queda a la derecha: el tablero es el espejo del otro.
    fn del_reves(&self) -> bool {
        matches!(self, Partida::Damas(d) if d.reglas() == Reglas::Espanolas)
    }
}

fn de_ajedrez(p: &ajedrez::Posicion) -> Vec<(u8, Ser)> {
    let malla = |c| match c {
        Clase::Peon => Malla::Peon,
        Clase::Caballo => Malla::Caballo,
        Clase::Alfil => Malla::Alfil,
        Clase::Torre => Malla::Torre,
        Clase::Dama => Malla::Dama,
        Clase::Rey => Malla::Rey,
    };
    p.piezas().map(|(c, q)| (c, Ser { blanca: q.blanca, malla: malla(q.clase), dama: false })).collect()
}

fn de_damas(p: &damas::Posicion) -> Vec<(u8, Ser)> {
    p.piezas().map(|(c, q)| (c, Ser { blanca: q.blanca, malla: Malla::Ficha, dama: q.dama })).collect()
}

/// Un trozo del camino de una pieza.
#[derive(Clone, Copy)]
pub(crate) struct Tramo {
    pub a: V3,
    /// Lo que se levanta por el medio.
    pub salto: f32,
    pub dura: f32,
    pub espera: f32,
}

/// Dónde está una pieza y lo que le queda de camino.
pub(crate) struct Viaje {
    pub en: V3,
    /// De dónde salió en el tramo que está haciendo, y cuánto lleva.
    desde: V3,
    t: f32,
    ruta: VecDeque<Tramo>,
}

impl Viaje {
    pub fn en(a: V3) -> Self {
        Viaje { en: a, desde: a, t: 0.0, ruta: VecDeque::new() }
    }

    pub fn quieto(&self) -> bool {
        self.ruta.is_empty()
    }

    /// Deja lo que estuviera haciendo y sale por ese camino desde donde está.
    pub fn sale(&mut self, ruta: impl IntoIterator<Item = Tramo>) {
        (self.desde, self.t, self.ruta) = (self.en, 0.0, ruta.into_iter().collect());
    }

    pub fn acaba(&mut self) {
        if let Some(t) = self.ruta.back() {
            self.en = t.a;
        }
        self.ruta.clear();
    }

    pub fn se_queda(&mut self, a: V3) {
        *self = Viaje::en(a);
    }

    /// Anda un poco. Devuelve si acaba de posarse.
    pub fn avanza(&mut self, dt: f32) -> bool {
        let Some(tramo) = self.ruta.front_mut() else { return false };
        if tramo.espera > 0.0 {
            tramo.espera -= dt;
            return false;
        }
        self.t += dt / tramo.dura;
        // Las que vienen de arriba caen cada vez más deprisa.
        let k = if self.desde[1] > 3.0 { self.t.clamp(0.0, 1.0).powi(2) } else { suave(self.t) };
        self.en = entre(self.desde, tramo.a, k);
        self.en[1] += (k * PI).sin() * tramo.salto;
        if self.t < 1.0 {
            return false;
        }
        (self.en, self.desde, self.t) = (tramo.a, tramo.a, 0.0);
        self.ruta.pop_front();
        true
    }
}

/// Cómo se ve una pieza.
struct Vista {
    ser: Ser,
    /// Dónde está según las reglas. Si se la han comido, en ningún sitio.
    casilla: Option<u8>,
    va: Viaje,
    suena: bool,
    /// En qué se convierte al llegar.
    sera: Option<Ser>,
    /// Hacia dónde mira, apartado de quien tiene enfrente: a los caballos se les conoce de perfil.
    mira: f32,
    brillo: f32,
    color: [f32; 3],
    alza: f32,
    tiembla: f32,
    /// Lo que ha caído, de 0 a 1: solo el rey al que le dan mate.
    cae: f32,
}

/// Lo que se enseña con el botón derecho: desde qué casilla, adónde llega y si ahí come.
struct Mirada {
    de: u8,
    a: Vec<(u8, bool)>,
    t: f32,
}

type Consejo = (Movida, String, Idea);

pub(crate) struct MesaDeCuadros {
    p: Partida,
    vistas: Vec<Vista>,
    /// La casilla elegida, y la que estaba elegida al apretar el botón.
    elegida: Option<u8>,
    antes: Option<u8>,
    apretada: Option<u8>,
    /// Dónde se apretó, y si ya se está arrastrando.
    arrastra: Option<((f32, f32), bool)>,
    /// Falta decir en qué se convierte el peón.
    coronando: Option<(u8, u8)>,
    pista: Option<(Movida, f32)>,
    guino: Option<(u8, f32)>,
    mirada: Option<Mirada>,
    /// Lo que está pensando el ordenador, y cuánto lleva.
    piensa: Option<(Receiver<Option<Suya>>, f32)>,
    /// Una pista que se va preparando mientras el jugador mira.
    consejo: Option<Receiver<Option<(Suya, String, Idea)>>>,
    consejo_listo: Option<Consejo>,
    guiada: bool,
    /// La inclinación de la cámara y desde qué lado se mira.
    alto: f32,
    lado: f32,
    vuelta: Vuelta,
    /// Ya se ha visto cómo acaba.
    vista_entera: bool,
    encima: Option<u8>,
}

/// Segundos de una vuelta de la pista.
const VUELTA_DE_PISTA: f32 = 1.7;

pub(crate) fn suave(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

pub(crate) fn entre(a: V3, b: V3, t: f32) -> V3 {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

fn entre_dos_valores(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Si no está donde debería.
pub(crate) fn fuera_de(a: V3, b: V3) -> bool {
    a.iter().zip(b).any(|(a, b)| (a - b).abs() > 0.01)
}

pub(crate) fn lejos(a: V3, b: V3) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

impl MesaDeCuadros {
    fn con(p: Partida, guiada: bool) -> Self {
        let vistas = p.de_salida().into_iter().map(|(c, ser)| Vista {
            ser,
            casilla: Some(c),
            va: Viaje::en([0.0; 3]),
            suena: false,
            sera: None,
            mira: if c % 8 < 4 { -0.95 } else { 0.95 },
            brillo: 0.0,
            color: DORADO,
            alza: 0.0,
            tiembla: 0.0,
            cae: 0.0,
        });
        let mut m = MesaDeCuadros {
            vistas: vistas.collect(),
            lado: if p.con_blancas() { 0.0 } else { PI },
            vuelta: Vuelta::default(),
            p,
            elegida: None,
            antes: None,
            apretada: None,
            arrastra: None,
            coronando: None,
            pista: None,
            guino: None,
            mirada: None,
            piensa: None,
            consejo: None,
            consejo_listo: None,
            guiada,
            alto: SENTADO,
            vista_entera: false,
            encima: None,
        };
        m.sincronizar(false);
        m
    }

    pub fn de_ajedrez(numero: u64, nivel: u8, con_blancas: bool) -> Self {
        Self::con(Partida::Ajedrez(Ajedrez::new(numero, nivel, con_blancas)), false)
    }

    pub fn de_damas(numero: u64, reglas: Reglas, nivel: u8, con_blancas: bool) -> Self {
        Self::con(Partida::Damas(Damas::new(numero, reglas, nivel, con_blancas)), false)
    }

    pub fn ajedrez_leido(texto: &str) -> Option<Self> {
        Ajedrez::leido(texto).map(|a| Self::con(Partida::Ajedrez(a), false))
    }

    pub fn damas_leidas(texto: &str) -> Option<Self> {
        Damas::leido(texto).map(|d| Self::con(Partida::Damas(d), false))
    }

    pub fn guia_de_ajedrez(numero: u64) -> Self {
        Self::con(Partida::Ajedrez(Ajedrez::new(numero, 1, true)), true)
    }

    pub fn guia_de_damas(numero: u64) -> Self {
        Self::con(Partida::Damas(Damas::new(numero, Reglas::Espanolas, 1, true)), true)
    }

    /// Dos personas en el mismo ordenador.
    fn entre_dos(&self) -> bool {
        matches!(&self.p, Partida::Ajedrez(a) if a.nivel == 0)
    }

    fn sitio(&self, c: u8) -> V3 {
        let (x, y) = ((c % 8) as f32, (c / 8) as f32);
        [if self.p.del_reves() { 3.5 - x } else { x - 3.5 }, 0.0, 3.5 - y]
    }

    fn casilla_de(&self, p: V3) -> Option<u8> {
        let (x, y) = ((p[0] + 4.0).floor(), (4.0 - p[2]).floor());
        let x = if self.p.del_reves() { 7.0 - x } else { x };
        ((0.0..8.0).contains(&x) && (0.0..8.0).contains(&y)).then_some((y * 8.0 + x) as u8)
    }

    /// Dónde espera una pieza comida: en la mesa, al fondo, que es donde queda sitio. Las que se come quien mira van a
    /// su derecha, y las que pierde, a su izquierda.
    fn fuera(&self, blanca: bool, n: usize) -> V3 {
        let (columna, y, fila) = match &self.p {
            // En tres columnas, cada una más corta que la anterior.
            Partida::Ajedrez(_) => match n {
                0..8 => (0.0, 0.0, n as f32 * 0.62),
                8..13 => (0.74, 0.0, (n - 8) as f32 * 0.62 + 0.10),
                _ => (1.48, 0.0, (n - 13) as f32 * 0.62 + 0.20),
            },
            Partida::Damas(_) => (0.06, (n % 4) as f32 * FICHA.1, (n / 4) as f32 * 0.96 + 0.25),
        };
        let mia = blanca == self.p.con_blancas();
        let x = (MEDIO + BORDE + 0.68 + columna) * if mia { -1.0 } else { 1.0 };
        let z = fila - MEDIO - 0.25;
        let (s, c) = self.lado.sin_cos();
        [c * x + s * z, y - GRUESO, c * z - s * x]
    }

    /// Al girarse el tablero entre dos, las comidas van con quien mira.
    fn colocar_las_comidas(&mut self) {
        let mut fuera = [0; 2];
        for i in 0..self.vistas.len() {
            if self.vistas[i].casilla.is_none() {
                let n = &mut fuera[usize::from(self.vistas[i].ser.blanca)];
                *n += 1;
                let a = self.fuera(self.vistas[i].ser.blanca, *n - 1);
                self.vistas[i].va.se_queda(a);
            }
        }
    }

    /// Cuántas hay ya fuera de ese color.
    fn comidas(&self, blanca: bool) -> usize {
        self.vistas.iter().filter(|v| v.casilla.is_none() && v.ser.blanca == blanca).count()
    }

    fn en(&self, c: u8) -> Option<usize> {
        self.vistas.iter().position(|v| v.casilla == Some(c))
    }

    /// Lleva cada pieza a donde dicen las reglas. Sirve para deshacer, para rehacer y para una partida recién leída.
    fn sincronizar(&mut self, andando: bool) {
        let mut faltan = self.p.seres();
        let mut libres: Vec<usize> = Vec::new();
        for (i, v) in self.vistas.iter_mut().enumerate() {
            v.sera = None;
            match faltan.iter().position(|(c, s)| v.casilla == Some(*c) && v.ser == *s) {
                Some(k) => {
                    faltan.remove(k);
                }
                None => libres.push(i),
            }
        }
        // Las que faltan se cogen de las que sobran: mejor la que era igual y, si no, otra del mismo color.
        for igual in [true, false] {
            faltan.retain(|(c, s)| {
                let vale = |i: &usize| {
                    let t = self.vistas[*i].ser;
                    t.blanca == s.blanca && (!igual || t == *s)
                };
                let Some(k) = libres.iter().position(vale) else { return true };
                let v = &mut self.vistas[libres.remove(k)];
                (v.ser, v.casilla) = (*s, Some(*c));
                false
            });
        }
        for i in libres {
            self.vistas[i].casilla = None;
        }
        let mut fuera = [0; 2];
        for i in 0..self.vistas.len() {
            let blanca = self.vistas[i].ser.blanca;
            let a = match self.vistas[i].casilla {
                Some(c) => self.sitio(c),
                None => {
                    fuera[usize::from(blanca)] += 1;
                    self.fuera(blanca, fuera[usize::from(blanca)] - 1)
                }
            };
            let v = &mut self.vistas[i];
            v.cae = 0.0;
            if andando && (lejos(v.va.en, a) > 0.01 || (v.va.en[1] - a[1]).abs() > 0.01) {
                v.va.sale([Tramo { a, salto: 0.5, dura: 0.34, espera: 0.0 }]);
            } else {
                v.va.se_queda(a);
            }
        }
        self.vista_entera = false;
    }

    /// Hace la jugada y pone las piezas en marcha.
    fn juega(&mut self, m: &Movida, arrastrada: bool, efectos: &mut Vec<Efecto>) -> bool {
        let Some(quien) = self.en(m.de()) else { return false };
        let comidas: Vec<Option<usize>> = m.comidas.iter().map(|c| self.en(*c)).collect();
        let torre = m.torre.and_then(|(de, a)| self.en(de).map(|i| (i, a)));
        let mia = self.p.me_toca();
        if !self.p.jugar(m) {
            return false;
        }
        (self.elegida, self.pista, self.guino, self.mirada, self.coronando) = (None, None, None, None, None);
        (self.consejo, self.consejo_listo) = (None, None);
        let alto = self.vistas[quien].ser.malla;
        let mut cuando = 0.0;
        let mut ruta = Vec::new();
        let mut antes = self.vistas[quien].va.en;
        for (i, c) in m.camino[1..].iter().enumerate() {
            let a = self.sitio(*c);
            let salta = match alto {
                Malla::Caballo => 1.15,
                Malla::Ficha if !m.comidas.is_empty() => 0.55,
                Malla::Ficha => 0.10,
                _ => 0.22,
            };
            let largo = lejos(antes, a);
            let (salto, dura) = if arrastrada && i == 0 { (0.0, 0.10) } else { (salta, 0.24 + 0.05 * largo.min(6.0)) };
            ruta.push(Tramo { a, salto, dura, espera: 0.0 });
            cuando += dura;
            // La comida se va cuando ya la tienen encima.
            let suya = if matches!(self.p, Partida::Ajedrez(_)) { comidas.first() } else { comidas.get(i) };
            if let Some(Some(k)) = suya {
                let blanca = self.vistas[*k].ser.blanca;
                let fuera = self.fuera(blanca, self.comidas(blanca));
                let v = &mut self.vistas[*k];
                v.casilla = None;
                v.va.sale([Tramo { a: fuera, salto: 1.5, dura: 0.62, espera: (cuando - dura * 0.45).max(0.0) }]);
            }
            antes = a;
        }
        if let Some((i, a)) = torre {
            let a_sitio = self.sitio(a);
            let v = &mut self.vistas[i];
            v.casilla = Some(a);
            v.va.sale([Tramo { a: a_sitio, salto: 1.9, dura: 0.46, espera: 0.16 }]);
        }
        let llega = self.p.seres().into_iter().find(|(c, _)| *c == m.a()).map(|(_, s)| s);
        let v = &mut self.vistas[quien];
        v.sera = llega.filter(|s| *s != v.ser);
        (v.casilla, v.suena) = (Some(m.a()), true);
        v.va.sale(ruta);
        efectos.extend([if mia { Efecto::Jugado } else { Efecto::Guarda }, Efecto::Turno]);
        true
    }

    fn camara(&self, v: &Ventana) -> Camara {
        let e = v.escala;
        let (arriba, abajo) = (v.cima + 14.0 * e, v.abajo - 16.0 * e);
        let zona = Caja::new(20.0 * e, arriba, v.tam.0 - 40.0 * e, abajo - arriba);
        let m = MEDIO + BORDE;
        let alto = if matches!(self.p, Partida::Ajedrez(_)) { Malla::Rey.bulto().1 } else { 0.2 };
        // Las piezas solo cuentan hasta donde empiezan las casillas.
        // Con el tablero girado, las comidas ya no caen a los lados: poco a poco se les va haciendo sitio.
        let sitio = suave(self.vuelta.lado.abs().max(self.vuelta.alto.abs()) / 0.5);
        let fuera = self.vistas.iter().filter(|p| sitio > 0.0 && p.casilla.is_none() && p.va.quieto());
        let fuera = fuera.flat_map(|p| {
            let ([x, y, z], (radio, alto)) = (p.va.en, p.ser.malla.bulto());
            let borde = |v: f32, r: f32| entre_dos_valores(v.clamp(-m, m), v + r, sitio);
            [-radio, radio].map(|r| [borde(x, r), y * sitio, borde(z, r)]).into_iter().chain([[
                borde(x, 0.0),
                (y + alto) * sitio,
                borde(z, 0.0),
            ]])
        });
        let puntos: Vec<V3> = [-1.0, 1.0]
            .into_iter()
            .flat_map(|x| [-1.0, 1.0].map(|z| (x, z)))
            .flat_map(|(x, z)| [[x * m, 0.0, z * m], [x * m, -GRUESO, z * m], [x * 3.5, alto, z * 3.5]])
            .chain(fuera)
            .collect();
        let (alto, lado) = (self.alto + self.vuelta.alto, self.lado + self.vuelta.lado);
        Camara::encajar([0.0; 3], 17.0, alto, lado, zona, &puntos)
    }

    /// La casilla que hay debajo del ratón: primero la de la pieza que se toca, aunque asome por encima de otra.
    fn casilla_en(&self, r: (f32, f32), v: &Ventana) -> Option<u8> {
        let camara = self.camara(v);
        let tocadas = self.vistas.iter().filter_map(|p| {
            let c = p.casilla.filter(|_| p.va.quieto())?;
            camara.toca(r, p.va.en, p.ser.malla.bulto()).map(|t| (t, c))
        });
        let suelo = || camara.en_el_plano(r, 0.0).and_then(|p| self.casilla_de(p));
        tocadas.min_by(|a, b| a.0.total_cmp(&b.0)).map(|t| t.1).or_else(suelo)
    }

    /// Como `casilla_en`, pero si hay una elegida manda el suelo cuando ahí sí se puede ir.
    fn destino_en(&self, r: (f32, f32), v: &Ventana) -> Option<u8> {
        let suelo = self.camara(v).en_el_plano(r, 0.0).and_then(|p| self.casilla_de(p));
        let pieza = self.casilla_en(r, v);
        let vale = |c: &u8| self.elegida.is_some_and(|de| !self.que_van(de, *c).is_empty());
        pieza.filter(vale).or(suelo.filter(vale)).or(pieza)
    }

    /// Las jugadas que van de una casilla a otra. También valen las que solo pasan por ella, si no hay duda de cuál es.
    fn que_van(&self, de: u8, a: u8) -> Vec<Movida> {
        let suyas: Vec<Movida> = self.p.legales().into_iter().filter(|m| m.de() == de).collect();
        let justas: Vec<Movida> = suyas.iter().filter(|m| m.a() == a).cloned().collect();
        if !justas.is_empty() {
            return justas;
        }
        let pasan: Vec<Movida> = suyas.into_iter().filter(|m| m.camino[1..].contains(&a)).collect();
        if pasan.len() == 1 {
            pasan
        } else {
            vec![]
        }
    }

    fn quieta(&self) -> bool {
        self.vistas.iter().all(|v| v.va.quieto())
    }

    /// Si ahora puede mover quien está delante.
    fn puedo(&self) -> bool {
        self.p.me_toca() && self.coronando.is_none()
    }

    fn es_mia(&self, c: u8) -> bool {
        self.en(c).is_some_and(|i| self.vistas[i].ser.blanca == self.p.mueven_blancas())
    }

    fn intenta(&mut self, de: u8, a: u8, arrastrada: bool, efectos: &mut Vec<Efecto>) -> bool {
        let v = self.que_van(de, a);
        let Some(m) = v.first().cloned() else {
            let porque = self.por_que_no(de, a);
            self.niega(de, porque, efectos);
            return false;
        };
        if self.guiada {
            let pedida = self.consejo_listo.as_ref().map(|c| (c.0.de(), c.0.a()));
            if pedida.is_some_and(|p| p != (m.de(), m.a())) {
                self.niega(de, "Esa también vale, pero para aprender haz la que está encendida".into(), efectos);
                return false;
            }
        }
        if v.len() > 1 && m.corona.is_some() && !self.guiada {
            (self.coronando, self.elegida) = (Some((de, a)), Some(de));
            return true;
        }
        self.juega(&m, arrastrada, efectos)
    }

    fn niega(&mut self, c: u8, porque: String, efectos: &mut Vec<Efecto>) {
        if let Some(i) = self.en(c) {
            self.vistas[i].tiembla = 0.34;
        }
        efectos.extend([Efecto::Suena(Sonido::Fallo, 0.0), Efecto::Avisa(porque)]);
    }

    /// Por qué no se puede ir de una casilla a otra.
    fn por_que_no(&self, de: u8, a: u8) -> String {
        match &self.p {
            Partida::Ajedrez(g) => {
                let p = g.posicion();
                let Some(pieza) = p.en(de) else { return "Ahí no hay nada".into() };
                let salta = p.a_medias().iter().any(|j| j.de == de && j.a == a);
                if salta && p.en_jaque() {
                    return "Estás en jaque: primero hay que proteger al rey".into();
                }
                if salta {
                    return "No se puede: tu rey quedaría en jaque".into();
                }
                match pieza.clase {
                    Clase::Peon => "El peón avanza de frente y come en diagonal",
                    Clase::Caballo => "El caballo salta en L: dos casillas y una hacia un lado",
                    Clase::Alfil => "El alfil va en diagonal, y no puede saltar",
                    Clase::Torre => "La torre va en línea recta, y no puede saltar",
                    Clase::Dama => "La dama va en línea recta o en diagonal, y no puede saltar",
                    Clase::Rey => "El rey va de casilla en casilla, y nunca a una atacada",
                }
                .into()
            }
            Partida::Damas(d) => {
                let p = d.posicion();
                if p.hay_que_comer() {
                    return match d.reglas() {
                        Reglas::Espanolas => "Hay que comer, y siempre lo más que se pueda",
                        Reglas::Inglesas => "Si se puede comer, hay que comer",
                    }
                    .into();
                }
                match p.en(de) {
                    Some(q) if q.dama && d.reglas() == Reglas::Espanolas => {
                        "La dama corre en diagonal todo lo que quiera, si está libre"
                    }
                    Some(q) if q.dama => "La dama va en diagonal, de una en una y hacia cualquier lado",
                    _ => "Los peones van en diagonal y hacia delante, de una en una",
                }
                .into()
            }
        }
    }

    /// Por qué no se puede mover esa pieza a ningún sitio.
    fn por_que_ninguna(&self, c: u8) -> String {
        match &self.p {
            Partida::Ajedrez(g) => {
                let p = g.posicion();
                let puede = p.a_medias().iter().any(|j| j.de == c);
                match p.en(c) {
                    _ if p.en_jaque() => "Estás en jaque, y esa no puede ayudar".into(),
                    _ if puede => "Si la mueves, tu rey queda en jaque".into(),
                    Some(q) => format!("{} no tiene adónde ir", mayuscula(q.clase.con_articulo())),
                    None => String::new(),
                }
            }
            Partida::Damas(d) if d.posicion().hay_que_comer() => self.por_que_no(c, c),
            Partida::Damas(_) => "Esa no tiene adónde ir".into(),
        }
    }

    /// Empieza a pensar lo que toque: la respuesta del ordenador o la pista para el jugador.
    fn pensar(&mut self) {
        if self.p.acabada() {
            return;
        }
        if !self.p.me_toca() {
            if self.piensa.is_none() {
                let (manda, llega) = channel();
                match &self.p {
                    Partida::Ajedrez(a) => {
                        let a = a.clone();
                        std::thread::spawn(move || manda.send(busca_ajedrez::pensar(&a).map(Suya::Ajedrez)));
                    }
                    Partida::Damas(d) => {
                        let d = d.clone();
                        std::thread::spawn(move || manda.send(busca_damas::pensar(&d).map(Suya::Damas)));
                    }
                }
                self.piensa = Some((llega, 0.0));
            }
        } else if self.consejo.is_none() && self.consejo_listo.is_none() {
            let (manda, llega) = channel();
            match &self.p {
                Partida::Ajedrez(a) => {
                    let a = a.clone();
                    std::thread::spawn(move || {
                        let c = busca_ajedrez::consejo(&a).map(|(j, m)| {
                            let (porque, idea) = porque_de_ajedrez(&a, j, m);
                            (Suya::Ajedrez(j), porque, idea)
                        });
                        manda.send(c)
                    });
                }
                Partida::Damas(d) => {
                    let d = d.clone();
                    std::thread::spawn(move || {
                        let c = busca_damas::consejo(&d).map(|(j, m)| {
                            let (porque, idea) = porque_de_damas(&d, &j, m);
                            (Suya::Damas(j), porque, idea)
                        });
                        manda.send(c)
                    });
                }
            }
            self.consejo = Some(llega);
        }
    }

    /// La pista. Si aún se está pensando, se espera: es cosa de un momento.
    fn el_consejo(&mut self) -> Option<Consejo> {
        if !self.p.me_toca() {
            return None;
        }
        if self.consejo_listo.is_none() {
            self.pensar();
            let c = self.consejo.take()?.recv().ok().flatten()?;
            self.consejo_listo = Some((self.p.contar(c.0), c.1, c.2));
        }
        self.consejo_listo.clone()
    }

    /// Cómo se dice una jugada: «el caballo de g1 a f3».
    fn dicha(&self, m: &Movida) -> String {
        let (de, a) = (nombre_de_casilla(m.de()), nombre_de_casilla(m.a()));
        match &self.p {
            Partida::Ajedrez(_) if m.torre.is_some() => {
                format!("Enroca {}", if m.a() % 8 == 6 { "en corto" } else { "en largo" })
            }
            Partida::Ajedrez(g) => {
                let clase = g.posicion().en(m.de()).map_or("la pieza", |p| p.clase.con_articulo());
                format!("Mueve {clase} de {de} a {a}")
            }
            Partida::Damas(_) => match m.comidas.len() {
                0 => "Mueve la pieza encendida".into(),
                1 => "Come con la pieza encendida".into(),
                n => format!("Come {n} seguidas con la pieza encendida"),
            },
        }
    }

    /// Qué casillas toca esa pieza, sea de quien sea.
    fn mirar(&mut self, c: u8, efectos: &mut Vec<Efecto>) {
        let Some(i) = self.en(c) else { return };
        let blanca = self.vistas[i].ser.blanca;
        let toca = blanca == self.p.mueven_blancas();
        let mut a: Vec<(u8, bool)> = match &self.p {
            Partida::Ajedrez(g) => {
                let p = if toca { *g.posicion() } else { g.posicion().pasando() };
                p.legales().iter().filter(|j| j.de == c).map(|j| (j.a, p.comida(*j).is_some())).collect()
            }
            Partida::Damas(d) => {
                let p = if toca { *d.posicion() } else { d.posicion().pasando() };
                let suyas = p.legales().into_iter().filter(|j| j.de() == c);
                suyas
                    .flat_map(|j| {
                        let va = std::iter::once((j.a(), false));
                        va.chain(j.comidas.clone().into_iter().map(|x| (x, true))).collect::<Vec<_>>()
                    })
                    .collect()
            }
        };
        a.sort_unstable();
        a.dedup();
        let comidas = a.iter().filter(|x| x.1).count();
        let de_quien = if blanca == self.p.con_blancas() || self.entre_dos() { "Esta" } else { "Esa" };
        let texto = match (a.len(), comidas) {
            (0, _) => format!("{de_quien} ahora no puede ir a ningún sitio"),
            (_, 0) => format!("{de_quien} puede ir a las casillas azules, y ahora no amenaza a nadie"),
            (_, 1) => format!("{de_quien} amenaza a una pieza: la de la casilla roja"),
            (_, n) => format!("{de_quien} amenaza a {n} piezas: las de las casillas rojas"),
        };
        self.mirada = Some(Mirada { de: c, a, t: 0.0 });
        (self.pista, self.elegida) = (None, None);
        efectos.extend([Efecto::Suena(Sonido::Clic, 0.0), Efecto::Avisa(texto)]);
    }

    /// Dónde va el botón `i` para elegir en qué se convierte el peón.
    fn botones_de_corona(&self, v: &Ventana) -> (Caja, [Caja; 4]) {
        let k = v.escala.max(v.u / 13.0);
        let (w, h) = (452.0 * k, 126.0 * k);
        let caja = Caja::new((v.tam.0 - w) / 2.0, v.cima + (v.abajo - v.cima - h) / 2.0, w, h);
        let b = 98.0 * k;
        let boton =
            |i: usize| Caja::new(caja.x + 18.0 * k + i as f32 * (b + 8.0 * k), caja.y + h - 56.0 * k, b, 38.0 * k);
        (caja, std::array::from_fn(boton))
    }
}

/// Por qué conviene una jugada de ajedrez, y qué enseña.
fn porque_de_ajedrez(a: &Ajedrez, j: ajedrez::Jugada, m: busca_ajedrez::Motivo) -> (String, Idea) {
    use busca_ajedrez::Motivo as M;
    let su = |c: Clase| format!("su {}", c.nombre());
    let clase = a.posicion().en(j.de).map_or(Clase::Peon, |p| p.clase);
    match m {
        M::Mate => ("es jaque mate".into(), Idea::Mate),
        M::SaleDelJaque => ("hay que salir del jaque".into(), Idea::Jaque),
        M::Corona => ("el peón llega al final y se convierte en dama".into(), Idea::Coronar),
        M::Gana(c) => (format!("te comes {} y sales ganando", su(c)), Idea::Comer),
        M::Cambia(mia, c) if mia == c => (format!("cambias un{} por otr{}", una(c), fin(c)), Idea::Cambiar),
        M::Cambia(mia, c) => (format!("cambias tu {} por {}", mia.nombre(), su(c)), Idea::Cambiar),
        M::Salva(c) => (format!("te iban a comer {}", c.con_articulo()), Idea::Defender),
        M::Doble(x, y) => (format!("atacas a la vez {} y {}", su(x), su(y)), Idea::Amenazar),
        M::Jaque => ("das jaque, y tiene que responder".into(), Idea::Jaque),
        M::Amenaza(c) => (format!("amenazas {}", su(c)), Idea::Amenazar),
        M::Defiende(c) => (format!("defiendes {}, que estaba en peligro", c.con_articulo()), Idea::Defender),
        M::Enroque => ("el rey se pone a salvo y la torre sale a jugar".into(), Idea::Enrocar),
        M::Centro => ("desde el centro se manda en todo el tablero".into(), Idea::Centro),
        M::Saca(_) => (format!("{} sale a jugar", clase.con_articulo()), Idea::Sacar),
        M::Avanza => ("el peón gana terreno".into(), Idea::Otra),
        M::Mejora(_) => (format!("{} queda mejor ahí", clase.con_articulo()), Idea::Otra),
    }
}

fn una(c: Clase) -> String {
    match c {
        Clase::Torre | Clase::Dama => format!("a {}", c.nombre()),
        _ => format!(" {}", c.nombre()),
    }
}

fn fin(c: Clase) -> &'static str {
    if matches!(c, Clase::Torre | Clase::Dama) {
        "a"
    } else {
        "o"
    }
}

fn porque_de_damas(d: &Damas, j: &damas::Jugada, m: busca_damas::Motivo) -> (String, Idea) {
    use busca_damas::Motivo as M;
    let es_dama = d.posicion().en(j.de()).is_some_and(|p| p.dama);
    let come = if j.comidas.len() > 1 { Idea::Cadena } else { Idea::Comer };
    match m {
        M::Gana => ("con esta ganas".into(), Idea::Mate),
        M::Unica if j.comidas.is_empty() => ("es lo único que se puede hacer".into(), Idea::Otra),
        M::Unica => ("comer es obligatorio, y solo se puede así".into(), come),
        M::Come(1) => ("te la comes y sales ganando".into(), come),
        M::Come(n) => (format!("te comes {n} de una vez"), come),
        M::Cambia => ("os coméis lo mismo los dos".into(), Idea::Cambiar),
        M::Corona => ("llega al final y se convierte en dama".into(), Idea::Coronar),
        M::Entrega => ("das una para comer más después".into(), Idea::Entregar),
        M::Salva => ("si no, te comían una".into(), Idea::Defender),
        M::Dama => ("la dama queda mejor ahí".into(), Idea::Otra),
        M::Apoya if !es_dama => ("con otra detrás no se la pueden comer".into(), Idea::Apoyar),
        _ => ("gana terreno sin peligro".into(), Idea::Avanzar),
    }
}

impl Aparte for MesaDeCuadros {
    #[cfg(test)]
    fn de_cuadros(&self) -> Option<&MesaDeCuadros> {
        Some(self)
    }

    fn modo(&self) -> usize {
        match &self.p {
            Partida::Ajedrez(a) => modo_de_ajedrez(a.nivel),
            Partida::Damas(d) => modo_de_damas(d.reglas(), d.nivel),
        }
    }

    fn cuenta(&self) -> bool {
        !self.entre_dos()
    }

    fn eleccion(&self) -> (u8, bool) {
        match &self.p {
            Partida::Ajedrez(a) => (a.nivel, a.con_blancas),
            Partida::Damas(d) => (d.nivel, d.con_blancas),
        }
    }

    fn numero(&self) -> u64 {
        match &self.p {
            Partida::Ajedrez(a) => a.numero,
            Partida::Damas(d) => d.numero,
        }
    }

    fn segundos(&self) -> u32 {
        match &self.p {
            Partida::Ajedrez(a) => a.segundos(),
            Partida::Damas(d) => d.segundos(),
        }
    }

    fn tic(&mut self) {
        match &mut self.p {
            Partida::Ajedrez(a) => a.tic(),
            Partida::Damas(d) => d.tic(),
        }
    }

    fn me_toca(&self) -> bool {
        self.p.me_toca() && self.quieta()
    }

    /// Las de uno: cada respuesta del ordenador no cuenta aparte.
    fn jugadas(&self) -> usize {
        self.p.hechas().div_ceil(2)
    }

    fn visto(&self) -> bool {
        self.vista_entera
    }

    fn desenlace(&self) -> Option<Fin> {
        let gana = |blancas: bool| blancas == self.p.con_blancas();
        let fin = |ganada, titulo, linea: &str| {
            Some(Fin { ganada, empate: false, titulo, puntos: None, lineas: vec![linea.to_owned()] })
        };
        let tablas = |linea: &str| {
            Some(Fin { ganada: false, empate: true, titulo: "Tablas", puntos: None, lineas: vec![linea.to_owned()] })
        };
        match &self.p {
            Partida::Ajedrez(a) => match a.acabada()? {
                ajedrez::Final::Mate { blancas } if self.entre_dos() => {
                    fin(true, if blancas { "Ganan las blancas" } else { "Ganan las negras" }, "Jaque mate")
                }
                ajedrez::Final::Mate { blancas } if gana(blancas) => fin(true, "Jaque mate", "Su rey no tiene salida"),
                ajedrez::Final::Mate { .. } => fin(false, "Jaque mate", "Esta vez te lo han dado a ti"),
                ajedrez::Final::Ahogado => tablas("No hay jugada posible, pero el rey no está en jaque"),
                ajedrez::Final::Repetida => tablas("La misma posición ha salido tres veces"),
                ajedrez::Final::Cincuenta => tablas("Cincuenta jugadas sin comer ni mover un peón"),
                ajedrez::Final::SinFuerza => tablas("No quedan piezas para dar mate"),
            },
            Partida::Damas(d) => match d.acabada()? {
                damas::Final::Gana { blancas, sin_piezas } => {
                    let como = match (gana(blancas), sin_piezas) {
                        (true, true) => "No le queda ninguna",
                        (true, false) => "No puede mover ninguna",
                        (false, true) => "Te has quedado sin piezas",
                        (false, false) => "Te has quedado sin poder mover",
                    };
                    fin(gana(blancas), if gana(blancas) { "Has ganado" } else { "Has perdido" }, como)
                }
                damas::Final::Repetida => tablas("La misma posición ha salido tres veces"),
                damas::Final::Quietas => tablas("Veinte jugadas de damas sin que nadie coma"),
            },
        }
    }

    fn escrita(&self) -> String {
        match &self.p {
            Partida::Ajedrez(a) => a.escrito(),
            Partida::Damas(d) => d.escrito(),
        }
    }

    fn avance(&self) -> f32 {
        let fuera = self.vistas.iter().filter(|v| v.casilla.is_none()).count();
        (fuera as f32 / self.vistas.len() as f32 * 1.3).min(1.0)
    }

    fn estado(&self) -> ([f32; 3], String) {
        let verde = [0.36, 0.90, 0.56];
        let gris = [0.72, 0.74, 0.76];
        let jaque = matches!(&self.p, Partida::Ajedrez(a) if a.posicion().en_jaque());
        let mueven = if self.p.mueven_blancas() { "las blancas" } else { "las negras" };
        match (self.p.acabada(), self.p.me_toca(), jaque) {
            (true, ..) => (gris, "Se acabó".into()),
            (_, true, true) if self.entre_dos() => ([1.0, 0.36, 0.33], format!("Jaque a {mueven}")),
            (_, true, false) if self.entre_dos() => (verde, format!("Mueven {mueven}")),
            (_, true, true) => ([1.0, 0.36, 0.33], "Estás en jaque".into()),
            (_, true, false) => (verde, "Te toca".into()),
            (_, false, true) => (gris, "Jaque: está pensando".into()),
            _ => (gris, "Está pensando".into()),
        }
    }

    fn datos(&self) -> Vec<Dato> {
        let jugadas = Dato { que: "Jugadas", cuanto: self.jugadas().to_string(), molde: "000" };
        match &self.p {
            Partida::Ajedrez(a) => {
                let v = a.posicion().ventaja() * if a.con_blancas { 1 } else { -1 };
                let cuanto = match v {
                    0 => "0".into(),
                    v if v > 0 => format!("+{v}"),
                    v => format!("−{}", -v),
                };
                vec![Dato { que: "Ventaja", cuanto, molde: "+00" }, jugadas]
            }
            Partida::Damas(d) => {
                let n = |b| {
                    let (p, k) = d.posicion().quedan(b);
                    (p + k).to_string()
                };
                let cuanto = format!("{} – {}", n(d.con_blancas), n(!d.con_blancas));
                vec![Dato { que: "Piezas", cuanto, molde: "00 – 00" }, jugadas]
            }
        }
    }

    fn vuelve(&self) -> Option<(bool, bool)> {
        let (atras, adelante) = match &self.p {
            Partida::Ajedrez(a) => (a.se_puede_deshacer(), a.se_puede_rehacer()),
            Partida::Damas(d) => (d.se_puede_deshacer(), d.se_puede_rehacer()),
        };
        let sigue = !self.p.acabada() && !self.guiada;
        Some((sigue && atras, sigue && adelante && self.p.me_toca()))
    }

    fn deshacer(&mut self, cuantas: usize, _: &Ventana, efectos: &mut Vec<Efecto>) {
        if !self.vuelve().is_some_and(|v| v.0) {
            return;
        }
        for _ in 0..cuantas {
            match &mut self.p {
                Partida::Ajedrez(a) if a.se_puede_deshacer() => a.deshacer(),
                Partida::Damas(d) if d.se_puede_deshacer() => d.deshacer(),
                _ => break,
            };
        }
        self.olvida();
        self.sincronizar(true);
        efectos.extend([Efecto::Suena(Sonido::Roce, 0.0), Efecto::Jugado]);
    }

    fn rehacer(&mut self, _: &Ventana, efectos: &mut Vec<Efecto>) {
        if !self.vuelve().is_some_and(|v| v.1) {
            return;
        }
        match &mut self.p {
            Partida::Ajedrez(a) => drop(a.rehacer()),
            Partida::Damas(d) => drop(d.rehacer()),
        }
        self.olvida();
        self.sincronizar(true);
        efectos.extend([Efecto::Suena(Sonido::Roce, 0.0), Efecto::Jugado]);
    }

    fn entrada(&mut self, _: &Ventana) {
        self.sincronizar(false);
        // Cada pieza baja a su sitio, de una columna a la siguiente.
        for i in 0..self.vistas.len() {
            let v = &mut self.vistas[i];
            let Some(c) = v.casilla else { continue };
            let a = v.va.en;
            v.va.se_queda([a[0], 3.2, a[2]]);
            v.suena = i % 3 == 0;
            let espera = 0.10 + (c % 8) as f32 * 0.055 + (c / 8) as f32 * 0.018;
            v.va.sale([Tramo { a, salto: 0.0, dura: 0.34, espera }]);
        }
    }

    fn gira(&mut self, cuanto: Option<(f32, f32)>) {
        self.vuelta.gira(cuanto, self.alto);
    }

    fn asentar(&mut self, v: &Ventana) {
        for p in &mut self.vistas {
            p.va.acaba();
            p.ser = p.sera.take().unwrap_or(p.ser);
            (p.alza, p.tiembla, p.brillo, p.suena) = (0.0, 0.0, 0.0, false);
        }
        self.alto = if v.arriba { DESDE_ARRIBA } else { SENTADO };
    }

    fn mover(&mut self, v: &Ventana, dt: f32, efectos: &mut Vec<Efecto>) -> bool {
        let mut movido = false;
        // La cámara se levanta o se sienta, y entre dos personas da la vuelta al tablero.
        let alto = if v.arriba { DESDE_ARRIBA } else { SENTADO };
        let blancas = if self.entre_dos() { self.p.mueven_blancas() } else { self.p.con_blancas() };
        let espera = self.entre_dos() && (!self.quieta() || self.p.acabada());
        let lado = match (espera, blancas) {
            (true, _) => self.lado,
            (_, true) => 0.0,
            _ => PI,
        };
        let antes = self.lado;
        for (valor, meta, ritmo) in [(&mut self.alto, alto, 7.0), (&mut self.lado, lado, 4.5)] {
            if (*valor - meta).abs() > 0.0015 {
                *valor = acerca(*valor, meta, ritmo, dt);
                movido = true;
            } else {
                *valor = meta;
            }
        }
        if self.lado != antes {
            self.colocar_las_comidas();
        }
        movido |= self.vuelta.mover(dt);
        let relojes = [self.pista.as_mut().map(|p| &mut p.1), self.mirada.as_mut().map(|m| &mut m.t)];
        for t in relojes.into_iter().flatten() {
            *t += dt;
            movido = true;
        }
        if let Some(g) = &mut self.guino {
            g.1 -= dt;
            movido = true;
        }
        self.guino = self.guino.filter(|g| g.1 > 0.0);
        if !self.guiada && self.pista.as_ref().is_some_and(|p| p.1 > DURA_LA_PISTA) {
            self.pista = None;
        }
        if self.mirada.as_ref().is_some_and(|m| m.t > DURA_LA_MIRADA) {
            self.mirada = None;
        }
        movido |= self.mover_piezas(v, dt, efectos);
        if self.quieta() && !v.quieta {
            movido |= self.llevar_el_turno(dt, efectos);
        }
        movido
    }

    fn pintar(&self, v: &Ventana, c: &mut Cuadro) {
        let camara = self.camara(v);
        let mut casillas = [[0.0f32; 4]; 64];
        // En las damas españolas el dibujo también va al revés.
        let donde = |c: u8| if self.p.del_reves() { c / 8 * 8 + 7 - c % 8 } else { c } as usize;
        let mut pon = |c: u8, color: [f32; 3], a: f32| {
            let k = &mut casillas[donde(c)];
            if a > k[3] {
                *k = [color[0], color[1], color[2], a];
            }
        };
        if let Some((de, a)) = self.p.ultima().filter(|_| self.elegida.is_none()) {
            pon(de, DORADO, 0.20);
            pon(a, DORADO, 0.34);
        }
        if let Partida::Ajedrez(a) = &self.p {
            let p = a.posicion();
            if p.en_jaque() && self.quieta() {
                pon(p.rey(p.blancas), ROJO, 0.95);
            }
        }
        if let Some(de) = self.elegida {
            pon(de, DORADO, 0.85);
            if v.destinos {
                for m in self.p.legales().iter().filter(|m| m.de() == de) {
                    let come = !m.comidas.is_empty();
                    pon(m.a(), if come { ROJO } else { VERDE }, if come { 0.85 } else { 0.66 });
                    for paso in &m.camino[1..m.camino.len() - 1] {
                        pon(*paso, ROJO, 0.35);
                    }
                }
            }
            if let Some(a) = self.encima.filter(|a| !self.que_van(de, *a).is_empty()) {
                pon(a, DORADO, 0.95);
            }
        }
        if let Some(m) = &self.mirada {
            let va = (1.0 - m.t / DURA_LA_MIRADA).min(0.25) * 4.0;
            pon(m.de, DORADO, 0.8 * va);
            for (c, come) in &m.a {
                pon(*c, if *come { ROJO } else { AZUL }, 0.8 * va);
            }
        }
        let mut cuerpos = Vec::with_capacity(self.vistas.len() + 4);
        if let Some((m, t)) = &self.pista {
            let late = 0.72 + 0.22 * (t * 5.0).cos();
            pon(m.de(), DORADO, late);
            pon(m.a(), DORADO, late);
            self.fantasma(m, *t, &mut cuerpos);
        }
        for (i, p) in self.vistas.iter().enumerate() {
            let mut en = p.va.en;
            en[1] += p.alza;
            if p.tiembla > 0.0 {
                en[0] += (p.tiembla * 46.0).sin() * p.tiembla * 0.28;
            }
            let mut ejes = CUERPO.ejes;
            if p.cae > 0.0 {
                // Se tumba hacia un lado, apoyado en el canto de la base.
                let g = suave(p.cae) * 1.49;
                ejes = girado([0.0, 0.0, 1.0], -g);
                en[1] += 0.30 * g.sin();
                en[0] += 0.34 * (1.0 - g.cos());
            }
            let brillo = [p.color[0], p.color[1], p.color[2], p.brillo];
            self.cuerpo(i, en, brillo, 1.0, ejes, &mut cuerpos);
        }
        // Con la guía no hay barra abajo que tape dónde se corta la sombra.
        let fin = if v.con_guia { v.tam.1 } else { v.abajo };
        let zona = Caja::new(0.0, v.cima, v.tam.0, fin - v.cima);
        let (material, tablero) = (v.material, Tablero::Cuadros);
        c.mundos.push(Mundo3 { camara, zona, tablero, material, cuerpos, casillas });
        let medio = (zona.w / 2.0, zona.h / 2.0);
        c.pieza(Trozo { clase: Pinta::Tablero, centro: zona.centro(), medio, ..BASE });
    }

    fn letreros(&self, v: &Ventana, p: &mut Pluma) {
        // Las letras y los números del marco, del lado de quien juega.
        let camara = self.camara(v);
        let lejos = MEDIO + BORDE * 0.5;
        let mira = self.lado + self.vuelta.lado;
        let de_cara = if mira.cos() > -0.001 { 1.0 } else { -1.0 };
        if matches!(self.p, Partida::Ajedrez(_)) {
            for i in 0..8u8 {
                let (x, z) = (i as f32 - 3.5, 3.5 - i as f32);
                let letra = ((b'a' + i) as char).to_string();
                for (texto, en) in
                    [(letra, [x, 0.03, lejos * de_cara]), ((i + 1).to_string(), [-lejos * de_cara, 0.03, z])]
                {
                    let (px, py) = camara.en_pantalla(en);
                    let cuerpo = camara.medida(en) * 0.30;
                    p.al_centro(&texto, px, py, cuerpo, Peso::Fuerte, con(MARFIL, 0.62));
                }
            }
        }
        if self.coronando.is_none() || v.tapada {
            return;
        }
        let k = v.escala.max(v.u / 13.0);
        let (caja, botones) = self.botones_de_corona(v);
        p.c.cortar();
        p.cristal(caja, 20.0 * k, 24.0 * k);
        p.zona(caja, Orden::Nada);
        p.al_centro(
            "¿En qué se convierte el peón?",
            caja.centro().0,
            caja.y + 34.0 * k,
            20.0 * k,
            Peso::Carta,
            con(MARFIL, 1.0),
        );
        for (i, (b, texto)) in botones.into_iter().zip(["Dama", "Torre", "Alfil", "Caballo"]).enumerate() {
            p.boton(b, texto, 14.5 * k, Orden::Toca(i as u8), i == 0);
        }
    }

    fn viva(&self, v: &Ventana) -> bool {
        if !self.puedo() {
            return false;
        }
        let Some(r) = v.raton else { return false };
        let destino = self.elegida.and_then(|de| self.destino_en(r, v).map(|a| !self.que_van(de, a).is_empty()));
        destino == Some(true)
            || self.casilla_en(r, v).is_some_and(|c| self.es_mia(c) && self.p.legales().iter().any(|m| m.de() == c))
    }

    fn aprieta(&mut self, v: &Ventana) {
        let Some(r) = v.raton.filter(|_| self.puedo()) else { return };
        self.antes = self.elegida;
        let destino = self.destino_en(r, v);
        self.apretada = destino;
        let Some(c) = destino else { return };
        let va = self.elegida.is_some_and(|de| !self.que_van(de, c).is_empty());
        if !va && self.es_mia(c) {
            (self.mirada, self.guino) = (None, None);
            if self.p.legales().iter().any(|m| m.de() == c) {
                (self.elegida, self.arrastra) = (Some(c), Some((r, false)));
            }
        }
    }

    fn suelta(&mut self, v: &Ventana, efectos: &mut Vec<Efecto>) {
        let (apretada, arrastra) = (self.apretada.take(), self.arrastra.take());
        let Some(r) = v.raton.filter(|_| self.puedo()) else { return };
        if let (Some((_, true)), Some(de)) = (arrastra, self.elegida) {
            // Se ha soltado una pieza: vale lo que haya justo debajo.
            let Some(a) = self.camara(v).en_el_plano(r, 0.0).and_then(|p| self.casilla_de(p)) else {
                self.elegida = None;
                return self.vuelve_a_su_sitio(de);
            };
            if a == de || !self.intenta(de, a, true, efectos) {
                self.vuelve_a_su_sitio(de);
            }
            return;
        }
        let Some(c) = apretada.filter(|c| self.destino_en(r, v) == Some(*c)) else { return };
        match self.elegida {
            Some(de) if de == c && self.antes == Some(c) => self.elegida = None,
            Some(de) if de == c => efectos.push(Efecto::Suena(Sonido::Clic, 0.0)),
            Some(de) if !self.es_mia(c) || !self.que_van(de, c).is_empty() => {
                if !self.intenta(de, c, false, efectos) {
                    self.elegida = None;
                }
            }
            _ if self.es_mia(c) => {
                let porque = self.por_que_ninguna(c);
                self.elegida = None;
                self.niega(c, porque, efectos);
            }
            _ => {}
        }
    }

    fn cancela(&mut self) {
        if let Some(de) = self.elegida.take().filter(|_| matches!(self.arrastra, Some((_, true)))) {
            self.vuelve_a_su_sitio(de);
        }
        (self.apretada, self.arrastra, self.coronando) = (None, None, None);
    }

    fn toca(&mut self, boton: u8, _: &Ventana, efectos: &mut Vec<Efecto>) {
        let Some((de, a)) = self.coronando.take() else { return };
        let clase = [Clase::Dama, Clase::Torre, Clase::Alfil, Clase::Caballo][boton.min(3) as usize];
        if let Some(m) = self.que_van(de, a).into_iter().find(|m| m.corona == Some(clase)) {
            self.juega(&m, false, efectos);
        }
    }

    fn sigue(&mut self, _: &Ventana, _: &mut Vec<Efecto>) {
        (self.elegida, self.mirada) = (None, None);
    }

    fn pista(&mut self) -> Option<(String, &'static str, Orden)> {
        let (m, porque, _) = self.el_consejo()?;
        let texto = format!("{}: {porque}", self.dicha(&m));
        (self.pista, self.elegida, self.mirada, self.guino) = (Some((m, 0.0)), None, None, None);
        Some((texto, "Hazla", Orden::Hazla))
    }

    fn hazla(&mut self, _: &Ventana, efectos: &mut Vec<Efecto>) {
        if let Some((m, _)) = self.pista.take().filter(|_| self.p.me_toca()) {
            self.juega(&m, false, efectos);
        }
    }

    fn guina(&mut self) {
        // Solo si ya está pensada: un destello no merece una espera.
        if let (None, Some(c)) = (self.elegida, &self.consejo_listo) {
            self.guino = Some((c.0.de(), DURA_EL_GUINO));
        }
    }

    fn derecho(&mut self, v: &Ventana, efectos: &mut Vec<Efecto>) -> bool {
        match v.raton.and_then(|r| self.casilla_en(r, v)).filter(|c| self.en(*c).is_some()) {
            Some(c) => {
                self.mirar(c, efectos);
                false
            }
            None => self.p.me_toca(),
        }
    }

    /// Arriba, donde las piezas del otro: abajo taparía las propias.
    fn donde_avisar(&self, v: &Ventana) -> Option<f32> {
        Some(v.cima + 34.0 * v.escala)
    }

    fn leccion(&mut self, vistas: &mut Vec<Idea>) -> Leccion {
        let Some((m, porque, idea)) = self.el_consejo() else {
            let (titulo, texto) = if self.p.acabada() {
                ("Se acabó", "Mira cómo ha quedado el tablero.")
            } else {
                ("Le toca al ordenador", "Cuando conteste, te digo qué haría yo y por qué.")
            };
            return Leccion::Mira(titulo.into(), texto.into());
        };
        let conocida = idea == Idea::Otra || vistas.contains(&idea);
        if !conocida {
            vistas.push(idea);
        }
        let dicha = self.dicha(&m);
        self.pista = Some((m, 0.0));
        self.elegida = None;
        let corta = mayuscula(&porque) + ".";
        let ajedrez = matches!(self.p, Partida::Ajedrez(_));
        let mas = match idea {
            _ if conocida => "",
            Idea::Centro => "Quien tiene las cuatro casillas del medio mueve sus piezas con más facilidad. Por eso casi siempre se empieza por ahí.",
            Idea::Sacar => "Antes de atacar, saca los caballos y los alfiles: una pieza que no ha salido no juega.",
            Idea::Enrocar => "Es la única jugada en la que se mueven dos piezas: el rey va dos casillas hacia la torre, y ella salta al otro lado.",
            Idea::Comer if ajedrez => "Para saber si compensa, cuenta: el peón vale uno; el caballo y el alfil, tres; la torre, cinco, y la dama, nueve.",
            Idea::Comer => "Se salta por encima y la pieza se quita. Cuando se puede comer, es obligatorio.",
            Idea::Cadena => "Si al caer puede volver a saltar, sigue. Y hay que elegir siempre el camino en el que más se come.",
            Idea::Cambiar => "Cambiar lo mismo por lo mismo conviene sobre todo a quien va ganando.",
            Idea::Defender => "Antes de cada jugada, mira qué quiere comerse el otro.",
            Idea::Amenazar => "Si no hace nada, en la siguiente te la comes.",
            Idea::Jaque => "Jaque es atacar al rey. Solo hay tres salidas: moverlo, tapar o comerse a quien lo ataca.",
            Idea::Mate => "El otro ya no puede hacer nada: se acabó la partida.",
            Idea::Coronar if ajedrez => "Por eso al final de la partida valen tanto los peones.",
            Idea::Coronar => "La dama corre en diagonal todo lo que quiera, hacia delante y hacia atrás.",
            Idea::Entregar => "A veces se regala una: como comer es obligatorio, llevas al otro a donde tú quieres.",
            Idea::Apoyar => "Para comerse una tiene que haber un hueco justo detrás. Si van juntas, están a salvo.",
            Idea::Avanzar => "Los peones van en diagonal, de una en una, y nunca hacia atrás.",
            _ => "",
        };
        Leccion::Haz(dicha, if mas.is_empty() { corta } else { format!("{corta} {mas}") })
    }

    fn parte(&self, v: &Ventana, cual: u8) -> Option<Caja> {
        let camara = self.camara(v);
        let junta = |puntos: &[V3], aire: f32| {
            let mut caja: Option<(f32, f32, f32, f32)> = None;
            for p in puntos {
                let (x, y) = camara.en_pantalla(*p);
                let c = caja.get_or_insert((x, y, x, y));
                *c = (c.0.min(x), c.1.min(y), c.2.max(x), c.3.max(y));
            }
            caja.map(|c| Caja::new(c.0, c.1, c.2 - c.0, c.3 - c.1).crece(aire * v.escala))
        };
        // Las casillas con lo que llevan encima.
        let casillas = |cs: &[u8]| {
            let alto = |c: u8| self.en(c).map_or(0.0, |i| self.vistas[i].ser.malla.bulto().1);
            let puntos = cs.iter().flat_map(|c| {
                let s = self.sitio(*c);
                let h = alto(*c);
                [-0.5, 0.5].into_iter().flat_map(move |x| {
                    [-0.5, 0.5].into_iter().flat_map(move |z| [[s[0] + x, 0.0, s[2] + z], [s[0] + x * 0.5, h, s[2]]])
                })
            });
            junta(&puntos.collect::<Vec<_>>(), 2.0)
        };
        match (cual, &self.p) {
            (0, _) => casillas(&[0, 7, 56, 63]),
            // El rey, la dama, las torres y los alfiles juntos, el caballo y los peones.
            (1, Partida::Ajedrez(_)) => casillas(&[4]),
            (2, Partida::Ajedrez(_)) => casillas(&[3]),
            (3, Partida::Ajedrez(_)) => casillas(&[5, 6, 7]),
            (4, Partida::Ajedrez(_)) => casillas(&[6]),
            (_, Partida::Ajedrez(_)) => casillas(&[8, 9, 10, 11, 12, 13, 14, 15]),
            (1, _) => casillas(&[0, 2, 4, 6, 9, 11, 13, 15, 16, 18, 20, 22]),
            _ => casillas(&[56, 57, 58, 59, 60, 61, 62, 63]),
        }
    }
}

impl MesaDeCuadros {
    /// Lo que se estaba haciendo o pensando ya no vale.
    fn olvida(&mut self) {
        (self.elegida, self.pista, self.guino, self.mirada, self.coronando) = (None, None, None, None, None);
        (self.piensa, self.consejo, self.consejo_listo) = (None, None, None);
        (self.apretada, self.arrastra) = (None, None);
    }

    fn vuelve_a_su_sitio(&mut self, c: u8) {
        let a = self.sitio(c);
        if let Some(i) = self.en(c) {
            self.vistas[i].va.sale([Tramo { a, salto: 0.0, dura: 0.16, espera: 0.0 }]);
        }
    }

    /// Si al arrastrar una pieza ha pasado otra cosa (se ha soltado fuera, se ha pedido una pista…), que no se quede
    /// en el aire: vuelve a su casilla.
    fn recoger_las_sueltas(&mut self) {
        if self.arrastra.is_some() || self.coronando.is_some() {
            return;
        }
        for i in 0..self.vistas.len() {
            let Some(c) = self.vistas[i].casilla.filter(|_| self.vistas[i].va.quieto()) else { continue };
            let a = self.sitio(c);
            if fuera_de(self.vistas[i].va.en, a) {
                self.vistas[i].va.sale([Tramo { a, salto: 0.0, dura: 0.16, espera: 0.0 }]);
            }
        }
    }

    fn mover_piezas(&mut self, v: &Ventana, dt: f32, efectos: &mut Vec<Efecto>) -> bool {
        let mut movido = false;
        let encima = v.raton.and_then(|r| self.destino_en(r, v));
        if self.encima != encima {
            (self.encima, movido) = (encima, true);
        }
        // Con la pieza cogida, va detrás del ratón.
        if let (Some((desde, lejos)), Some(r), Some(c)) = (&mut self.arrastra, v.raton, self.elegida) {
            *lejos |= (r.0 - desde.0).hypot(r.1 - desde.1) > 6.0 * v.escala;
            if *lejos {
                let donde = self.camara(v).en_el_plano(r, 0.0);
                if let (Some(p), Some(i)) = (donde, self.en(c)) {
                    let tope = MEDIO + BORDE + 1.5;
                    let en = [p[0].clamp(-tope, tope), 0.34, p[2].clamp(-tope, tope)];
                    let va = &mut self.vistas[i].va;
                    va.en = std::array::from_fn(|k| acerca(va.en[k], en[k], 26.0, dt));
                    movido = true;
                }
            }
        }
        self.recoger_las_sueltas();
        let puede: Vec<u8> = if self.puedo() && self.elegida.is_none() {
            self.p.legales().iter().map(|m| m.de()).collect()
        } else {
            vec![]
        };
        let arrastrada = self.arrastra.is_some_and(|a| a.1);
        for p in &mut self.vistas {
            movido |= !p.va.quieto();
            if p.va.avanza(dt) {
                if p.suena {
                    efectos.push(Efecto::Suena(Sonido::Pieza, v.tam.0 * (0.5 + p.va.en[0] / 16.0)));
                }
                if p.va.quieto() {
                    p.suena = false;
                    if let Some(s) = p.sera.take() {
                        p.ser = s;
                        (p.brillo, p.color) = (1.0, DORADO);
                        efectos.push(Efecto::Suena(Sonido::Palo, v.tam.0 / 2.0));
                    }
                }
            }
            if p.tiembla > 0.0 {
                p.tiembla -= dt;
                movido = true;
            }
            let es = |c: Option<u8>| c.is_some() && c == p.casilla;
            let (brillo, color, alza) = if es(self.elegida) {
                (0.75, DORADO, if arrastrada { 0.0 } else { 0.16 })
            } else if es(self.pista.as_ref().map(|x| x.0.de())) || es(self.guino.map(|g| g.0)) {
                (0.9, DORADO, 0.0)
            } else if es(encima) && p.casilla.is_some_and(|c| puede.contains(&c)) {
                (0.40, [1.0, 0.92, 0.75], 0.05)
            } else {
                (0.0, p.color, 0.0)
            };
            p.color = color;
            for (valor, meta, ritmo) in [(&mut p.brillo, brillo, 12.0), (&mut p.alza, alza, 16.0)] {
                if (*valor - meta).abs() > 0.004 {
                    *valor = acerca(*valor, meta, ritmo, dt);
                    movido = true;
                } else {
                    *valor = meta;
                }
            }
        }
        movido
    }

    /// Con todo quieto: el ordenador contesta, o se ve cómo acaba.
    fn llevar_el_turno(&mut self, dt: f32, efectos: &mut Vec<Efecto>) -> bool {
        if self.p.acabada() {
            let mate = match &self.p {
                Partida::Ajedrez(a) if matches!(a.acabada(), Some(ajedrez::Final::Mate { .. })) => {
                    self.en(a.posicion().rey(a.posicion().blancas))
                }
                _ => None,
            };
            if let Some(i) = mate.filter(|i| self.vistas[*i].cae < 1.0) {
                let v = &mut self.vistas[i];
                v.cae = (v.cae + dt / 0.85).min(1.0);
                if v.cae >= 1.0 {
                    efectos.push(Efecto::Suena(Sonido::Pieza, 0.0));
                }
                return true;
            }
            return !std::mem::replace(&mut self.vista_entera, true);
        }
        if let Some((llega, lleva)) = &mut self.piensa {
            *lleva += dt;
            if *lleva >= PIENSA_AL_MENOS {
                match llega.try_recv() {
                    Ok(Some(j)) => {
                        self.piensa = None;
                        let m = self.p.contar(j);
                        self.juega(&m, false, efectos);
                        if let Partida::Ajedrez(a) = &self.p {
                            if a.posicion().en_jaque() && a.acabada().is_none() {
                                efectos.push(Efecto::Avisa("Jaque".into()));
                            }
                        }
                    }
                    Ok(None) | Err(std::sync::mpsc::TryRecvError::Disconnected) => self.piensa = None,
                    Err(std::sync::mpsc::TryRecvError::Empty) => {}
                }
            }
            return true;
        }
        self.pensar();
        if let Some(Some(c)) = self.consejo.as_ref().and_then(|c| c.try_recv().ok()) {
            self.consejo = None;
            self.consejo_listo = Some((self.p.contar(c.0), c.1, c.2));
        }
        // Mientras se prepara algo hay que seguir mirando si ya está.
        self.piensa.is_some() || self.consejo.is_some()
    }

    /// La pieza `i`, puesta en ese sitio.
    fn cuerpo(&self, i: usize, en: V3, brillo: [f32; 4], opaca: f32, ejes: [V3; 3], v: &mut Vec<Cuerpo>) {
        let (s, mira) = (self.vistas[i].ser, self.vistas[i].mira);
        let (lado, signo) = if s.blanca { (0.0, 1.0) } else { (1.0, -1.0) };
        let vuelta = signo * if s.malla == Malla::Caballo { FRAC_PI_2 + mira } else { FRAC_PI_2 };
        let base = Cuerpo { malla: s.malla, en, vuelta, ejes, lado, semilla: i as f32, opaca, brillo, ..CUERPO };
        v.push(base);
        if s.dama {
            let brillo = [DORADO[0], DORADO[1], DORADO[2], brillo[3].max(0.8)];
            v.push(Cuerpo { malla: Malla::Corona, en: [en[0], en[1] + FICHA.1 - 0.02, en[2]], brillo, ..base });
        }
    }

    /// La pista: una copia transparente de la pieza hace el camino una y otra vez.
    fn fantasma(&self, m: &Movida, t: f32, v: &mut Vec<Cuerpo>) {
        let Some(i) = self.en(m.de()) else { return };
        let vuelta = (t % VUELTA_DE_PISTA) / VUELTA_DE_PISTA;
        let pasos = (m.camino.len() - 1) as f32;
        let va = suave((vuelta - 0.10) / 0.62) * pasos;
        let k = (va.floor() as usize).min(m.camino.len() - 2);
        let mut en = entre(self.sitio(m.camino[k]), self.sitio(m.camino[k + 1]), va - k as f32);
        en[1] += 0.30 + ((va - k as f32) * PI).sin() * 0.5;
        let opaca = suave(vuelta / 0.12) * suave((1.0 - vuelta) / 0.20) * 0.48;
        self.cuerpo(i, en, [DORADO[0], DORADO[1], DORADO[2], 0.5], opaca, CUERPO.ejes, v);
    }

    /// Lo que se iría contando en la guía de esa partida, jugada a jugada.
    #[cfg(test)]
    pub fn ensayo_de_guia(mut self, tope: usize) -> Vec<Idea> {
        let mut ideas = Vec::new();
        while !self.p.acabada() && ideas.len() < tope {
            let j = if self.p.me_toca() {
                let Some((m, _, idea)) = self.el_consejo() else { break };
                ideas.push(idea);
                m.suya
            } else {
                match &self.p {
                    Partida::Ajedrez(a) => Suya::Ajedrez(busca_ajedrez::pensar(a).expect("le toca")),
                    Partida::Damas(d) => Suya::Damas(busca_damas::pensar(d).expect("le toca")),
                }
            };
            let m = self.p.contar(j);
            self.p.jugar(&m);
            self.olvida();
        }
        ideas
    }

    /// Si pregunta en qué se convierte un peón.
    #[cfg(test)]
    pub fn corona(&self) -> bool {
        self.coronando.is_some()
    }

    #[cfg(test)]
    pub fn una_que_mueve(&self) -> u8 {
        self.p.legales()[0].de()
    }

    #[cfg(test)]
    pub fn donde_esta(&self, c: u8) -> Option<V3> {
        self.en(c).map(|i| self.vistas[i].va.en)
    }

    /// La que se pide o, si no se pide ninguna, la primera que valga.
    #[cfg(test)]
    pub fn encendida(&self) -> (u8, u8) {
        let pedida = self.consejo_listo.as_ref().map(|c| (c.0.de(), c.0.a()));
        pedida.unwrap_or_else(|| (self.p.legales()[0].de(), self.p.legales()[0].a()))
    }

    /// Dónde hay que pulsar para dar en esa casilla, aunque otra pieza la tape en parte.
    #[cfg(test)]
    pub fn punto(&self, c: u8, v: &Ventana) -> (f32, f32) {
        let camara = self.camara(v);
        let [x, _, z] = self.sitio(c);
        let alto = self.en(c).map_or(0.0, |i| self.vistas[i].ser.malla.bulto().1);
        let lados = [0.0, -0.3, 0.3].into_iter().flat_map(|dx| [0.0, 0.3, -0.3].map(|dz| (dx, dz)));
        let suelo = lados.map(|(dx, dz)| [x + dx, 0.0, z + dz]);
        let pieza = [0.5, 0.75, 0.95, 0.25].into_iter().map(|h| [x, alto * h, z]);
        let puntos: Vec<(f32, f32)> = pieza.chain(suelo).map(|p| camara.en_pantalla(p)).collect();
        let bueno = puntos.iter().find(|p| self.destino_en(**p, v) == Some(c));
        *bueno.unwrap_or_else(|| panic!("no hay manera de pulsar en {}", nombre_de_casilla(c)))
    }

    /// Dónde se suelta una pieza para dejarla en esa casilla.
    #[cfg(test)]
    pub fn suelo(&self, c: u8, v: &Ventana) -> (f32, f32) {
        self.camara(v).en_pantalla(self.sitio(c))
    }

    /// Las esquinas del tablero y lo más alto de las piezas de atrás.
    #[cfg(test)]
    pub fn bordes(&self, v: &Ventana) -> Vec<(f32, f32)> {
        let m = MEDIO + BORDE;
        let camara = self.camara(v);
        let altas = self.vistas.iter().map(|p| [p.va.en[0], p.va.en[1] + p.ser.malla.bulto().1, p.va.en[2]]);
        let esquinas = [[-m, 0.0, -m], [m, 0.0, -m], [-m, 0.0, m], [m, 0.0, m]];
        esquinas.into_iter().chain(altas).map(|p| camara.en_pantalla(p)).collect()
    }

    #[cfg(test)]
    pub fn ajedrez(&self) -> Option<&Ajedrez> {
        match &self.p {
            Partida::Ajedrez(a) => Some(a),
            _ => None,
        }
    }
}
