//! El Mahjong en pantalla: la torre de fichas, la que está elegida y las parejas que se van.
//! Las reglas y el buscador están en `nucleo::mahjong`.

use crate::aparte::{Aparte, Efecto, Fin, Leccion, Ventana, DURA_EL_GUINO, DURA_LA_PISTA};
use crate::arte::{Fichas, Peso};
use crate::cuadro::{Caja, Clase, Cosa, Cuadro, Pieza, Texto, BASE};
use crate::escena::{acerca, Orden, Sonido};
use crate::guia::Idea;
use crate::interfaz::{con, cuantas, miles, Dato, Pluma, BLANCO, MARFIL, ORO};
use crate::juego::modo_de_mahjong;
use crate::pistas::mayuscula;
use nucleo::mahjong::{Estorbo, Ficha, Forma, Mahjong, Motivo, Pareja, Salida, CARAS, TOTAL};
use std::sync::mpsc::{channel, Receiver};

/// Cuántas posiciones se miran antes de rendirse.
const EMPENO: usize = 12_000;
/// Lo alta que es una ficha por cada punto de ancho, y lo que asoma su canto a la derecha y por abajo.
const ALTO: f32 = 1.34;
pub(crate) const CANTO: (f32, f32) = (0.150, 0.190);
/// Lo que tarda en irse una pareja.
const SE_VA: f32 = 0.36;
/// Lo que siguen encendidas las parejas que se buscan con el botón derecho.
const DURA_LA_BUSCA: f32 = 6.0;
/// Lo que dura el globo que dice por qué no se puede coger una ficha, y lo que tardan en subir los puntos.
const DURA_EL_GLOBO: f32 = 4.0;
const DURA_LA_SUMA: f32 = 1.1;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Veredicto {
    Sale,
    Mirando,
    NoSale,
    Dudoso,
}

/// Cómo se ve una ficha ahora mismo.
#[derive(Clone, Copy, Default)]
struct Vista {
    /// Lo que le falta para llegar a su sitio, y lo que se levanta.
    baja: f32,
    alza: f32,
    opaca: f32,
    realce: f32,
    apagada: f32,
    tiembla: f32,
    espera: f32,
    suena: bool,
    /// Lo que le queda para desaparecer.
    se_va: f32,
}

pub(crate) struct MesaDeMahjong {
    pub m: Mahjong,
    /// De abajo arriba y de la esquina de arriba a la de abajo: las de delante tapan el canto de las de detrás.
    orden: Vec<usize>,
    vistas: Vec<Vista>,
    elegida: Option<usize>,
    apretada: Option<usize>,
    pista: Option<(Pareja, f32)>,
    /// Una pareja que se enciende un momento si el jugador lleva un rato parado.
    guino: Option<(Pareja, f32)>,
    /// Las iguales a una que se ha señalado con el botón derecho, y lo que llevan encendidas.
    iguales: Option<(Vec<usize>, f32)>,
    veredicto: Veredicto,
    busca: Option<Receiver<Salida>>,
    guiada: bool,
    /// La ficha que se ha querido coger sin poder, y lo que le queda al globo.
    globo: Option<(usize, Estorbo, f32)>,
    /// Los puntos de la última pareja, dónde estaba y lo que llevan subiendo.
    suma: Option<(u32, (f32, f32), f32)>,
    /// Si las que no se pueden coger se ven más oscuras.
    apaga: bool,
}

/// Dónde cae la torre y lo que mide cada ficha.
struct Plano {
    w: f32,
    h: f32,
    canto: (f32, f32),
    x: f32,
    y: f32,
}

impl MesaDeMahjong {
    fn con(m: Mahjong) -> Self {
        let mut orden: Vec<usize> = (0..TOTAL).collect();
        let h = m.huecos();
        orden.sort_by_key(|i| (h[*i].z, h[*i].x as i32 + h[*i].y as i32, h[*i].x));
        let mut mesa = MesaDeMahjong {
            m,
            orden,
            vistas: vec![Vista::default(); TOTAL],
            elegida: None,
            apretada: None,
            pista: None,
            guino: None,
            iguales: None,
            veredicto: Veredicto::Sale,
            busca: None,
            guiada: false,
            globo: None,
            suma: None,
            apaga: false,
        };
        mesa.mirar_si_sale();
        mesa
    }

    pub fn nueva(numero: u64, forma: Forma) -> Self {
        Self::con(Mahjong::new(numero, forma))
    }

    pub fn leida(texto: &str) -> Option<Self> {
        let m = Mahjong::leido(texto).filter(|m| !m.hechas().is_empty() && !m.ganada())?;
        Some(Self::con(m))
    }

    pub fn de_guia(numero: u64) -> Self {
        MesaDeMahjong { guiada: true, ..Self::nueva(numero, Forma::Tortuga) }
    }

    /// Averigua en otro hilo si aún se puede acabar, salvo que ya se sepa.
    fn mirar_si_sale(&mut self) {
        self.busca = None;
        self.veredicto = if self.m.camino().is_some() {
            Veredicto::Sale
        } else if self.m.atascada() {
            Veredicto::NoSale
        } else {
            let (manda, recibe) = channel();
            let m = self.m.clone();
            // Si no se puede abrir un hilo, se queda sin saberlo.
            let hilo = std::thread::Builder::new().spawn(move || manda.send(m.buscar(EMPENO)));
            self.busca = hilo.is_ok().then_some(recibe);
            if self.busca.is_some() {
                Veredicto::Mirando
            } else {
                Veredicto::Dudoso
            }
        };
    }

    fn plano(&self, v: &Ventana) -> Plano {
        let huecos = self.m.huecos();
        let tope = |f: fn(&nucleo::mahjong::Hueco) -> i8| huecos.iter().map(f).max().unwrap_or(0) as f32;
        let (a_lo_ancho, a_lo_alto) = (tope(|h| h.x) / 2.0 + 1.0, tope(|h| h.y) / 2.0 + 1.0);
        let pisos = tope(|h| h.z);
        let (ancho, alto) = (v.tam.0 * 0.96, (v.abajo - v.cima) * 0.955);
        // Cada piso se corre un poco hacia arriba y hacia la izquierda.
        let (nx, ny) = (a_lo_ancho + CANTO.0 * (pisos + 1.0), a_lo_alto * ALTO + CANTO.1 * (pisos + 1.0));
        let w = (ancho / nx).min(alto / ny).min(7.8 * v.u).max(8.0);
        // Pares, para que las que van a media ficha caigan en un punto entero.
        let (w, h) = ((w / 2.0).floor() * 2.0, (w * ALTO / 2.0).floor() * 2.0);
        let canto = ((w * CANTO.0).round().max(1.0), (w * CANTO.1).round().max(1.0));
        let todo = (a_lo_ancho * w + canto.0 * (pisos + 1.0), a_lo_alto * h + canto.1 * (pisos + 1.0));
        let x = (v.tam.0 - todo.0) / 2.0 + canto.0 * pisos;
        let y = v.cima + (v.abajo - v.cima - todo.1) / 2.0 + canto.1 * pisos;
        Plano { w, h, canto, x: x.round(), y: y.round() }
    }

    fn sitio(&self, p: &Plano, i: usize) -> Caja {
        let h = self.m.huecos()[i];
        let z = h.z as f32;
        let (x, y) = (p.x + h.x as f32 * p.w / 2.0 - z * p.canto.0, p.y + h.y as f32 * p.h / 2.0 - z * p.canto.1);
        Caja::new(x, y, p.w, p.h)
    }

    /// La ficha que se ve en ese punto. El canto también cuenta.
    fn ficha_en(&self, punto: (f32, f32), v: &Ventana) -> Option<usize> {
        let p = self.plano(v);
        let toca = |i: &&usize| {
            let c = self.sitio(&p, **i);
            self.m.esta(**i) && Caja::new(c.x, c.y, c.w + p.canto.0, c.h + p.canto.1).tiene(punto)
        };
        self.orden.iter().rev().find(toca).copied()
    }

    fn quita(&mut self, pareja: Pareja, v: &Ventana, efectos: &mut Vec<Efecto>) {
        if !self.m.quitar(pareja) {
            return;
        }
        let p = self.plano(v);
        self.suma = Some((self.m.ultimos_puntos(), self.sitio(&p, pareja.1).centro(), 0.0));
        for i in [pareja.0, pareja.1] {
            self.vistas[i].se_va = SE_VA;
            let c = self.sitio(&p, i);
            efectos.push(Efecto::Brilla(c));
        }
        // La nota sube según se vacía la mesa.
        let nota = (self.m.hechas().len() * 13 / (TOTAL / 2)).clamp(1, 13) as u8;
        efectos.push(Efecto::Suena(Sonido::Base(nota), self.sitio(&p, pareja.1).centro().0));
        efectos.push(Efecto::Jugado);
        self.cambia(efectos);
    }

    /// Después de quitar o de poner.
    fn cambia(&mut self, efectos: &mut Vec<Efecto>) {
        (self.elegida, self.pista) = (None, None);
        (self.iguales, self.guino, self.globo) = (None, None, None);
        self.mirar_si_sale();
        efectos.push(Efecto::Turno);
    }

    fn niega(&mut self, i: usize, v: &Ventana, efectos: &mut Vec<Efecto>) {
        self.vistas[i].tiembla = 0.32;
        if !v.con_guia {
            efectos.push(Efecto::Suena(Sonido::Fallo, self.sitio(&self.plano(v), i).centro().0));
        }
    }

    /// Enciende las que son iguales a esa. Las que aún no se pueden coger se encienden menos.
    fn busca_pareja(&mut self, i: usize, v: &Ventana, efectos: &mut Vec<Efecto>) {
        let iguales: Vec<usize> = (0..TOTAL).filter(|k| self.m.esta(*k) && self.m.casan(i, *k)).collect();
        let libres = iguales.iter().filter(|k| self.m.libre(**k)).count();
        let texto = match (self.m.libre(i), libres) {
            (true, 0) => "Su pareja aún está atrapada: es la que se ha encendido".to_owned(),
            (true, 1) => "Ahí tienes su pareja: púlsala y se van las dos".to_owned(),
            (true, n) => format!("Tiene {n} parejas libres: elige cuál te conviene quitar"),
            (false, _) => "Esa aún no se puede coger. Sus iguales están encendidas".to_owned(),
        };
        self.pista = None;
        // Así basta con pulsar la otra.
        self.elegida = (self.m.libre(i) && libres > 0).then_some(i);
        self.iguales = Some((iguales, 0.0));
        efectos.push(Efecto::Suena(Sonido::Pista, self.sitio(&self.plano(v), i).centro().0));
        efectos.push(Efecto::Avisa(texto));
    }

    fn pulsa(&mut self, i: usize, v: &Ventana, efectos: &mut Vec<Efecto>) {
        (self.guino, self.globo) = (None, None);
        if let Some(estorbo) = self.m.estorbo(i) {
            self.niega(i, v, efectos);
            if !v.con_guia {
                // Al lado de la ficha, que es donde se está mirando.
                self.globo = Some((i, estorbo, DURA_EL_GLOBO));
                return;
            }
            let por_que = match estorbo {
                Estorbo::Encima => "Esa tiene otra encima: primero hay que quitar la de arriba",
                Estorbo::LosLados => "Esa no sale: tiene fichas pegadas a los dos lados",
            };
            return efectos.push(Efecto::Avisa(por_que.into()));
        }
        if let (true, Some(((a, b), _))) = (self.guiada, self.pista) {
            if i != a && i != b {
                self.niega(i, v, efectos);
                return efectos.push(Efecto::Avisa("Esa está libre, pero ahora prueba con las dos encendidas".into()));
            }
        }
        match self.elegida {
            Some(otra) if otra == i => self.elegida = None,
            Some(otra) if self.m.casan(otra, i) => return self.quita((otra, i), v, efectos),
            // Si no es su pareja, se queda elegida la nueva.
            _ => (self.elegida, self.iguales) = (Some(i), None),
        }
        efectos.push(Efecto::Suena(Sonido::Clic, self.sitio(&self.plano(v), i).centro().0));
    }

    /// Por qué no se coge una ficha, a su lado, y los puntos que suben de donde estaba la última pareja.
    fn globo_y_puntos(&self, v: &Ventana, p: &mut Pluma) {
        let plano = self.plano(v);
        if let Some((puntos, (x, y), lleva)) = self.suma.filter(|_| !v.con_guia) {
            let (t, cuerpo) = (lleva / DURA_LA_SUMA, (plano.w * 0.46).max(13.0));
            let (y, a) = (y - plano.h * (0.25 + 0.55 * (1.0 - (1.0 - t) * (1.0 - t))), (2.4 * (1.0 - t)).min(1.0));
            let texto = format!("+{puntos}");
            for (d, color) in [(0.055, [0.10, 0.05, 0.0]), (0.0, ORO)] {
                let negro = if d > 0.0 { 0.75 } else { 1.0 };
                p.al_centro(&texto, x + cuerpo * d, y + cuerpo * d, cuerpo, Peso::Fuerte, con(color, a * negro));
            }
        }
        let Some((i, estorbo, queda)) = self.globo.filter(|g| self.m.esta(g.0)) else { return };
        let texto = match estorbo {
            Estorbo::Encima => "No se puede coger hasta que quites la que tiene encima.",
            Estorbo::LosLados => "No se puede coger hasta que le quede libre el lado izquierdo o el derecho.",
        };
        let k = v.escala.max(v.u / 13.0);
        let a = ((DURA_EL_GLOBO - queda) / 0.12).min(queda / 0.35).clamp(0.0, 1.0);
        let ancho = (292.0 * k).min(v.tam.0 - 16.0 * k);
        let lineas = p.lineas(texto, ancho - 32.0 * k, 14.0 * k, Peso::Medio);
        let alto = (44.0 + 20.0 * lineas.len() as f32) * k;
        let ficha = self.sitio(&plano, i);
        let (x, _) = ficha.centro();
        let izquierda = (x - 44.0 * k).min(v.tam.0 - ancho - 8.0 * k).max(8.0 * k);
        // Encima de la ficha, o debajo si no cabe.
        let arriba = ficha.y + ficha.h * 0.18 - 14.0 * k - alto;
        let (y, pico) =
            if arriba > v.cima + 4.0 * k { (arriba, 1.0) } else { (ficha.y + ficha.h * 0.82 + 14.0 * k, 0.0) };
        let caja = Caja::new(izquierda, y.min(v.abajo - alto - 4.0 * k), ancho, alto);
        let opaca = std::mem::replace(&mut p.opaca, a);
        let sombra = Pieza { clase: Clase::Sombra, radio: 12.0 * k, tinte: [0.0, 0.0, 0.0, 0.62], ..BASE };
        p.pieza(Caja { x: caja.x + 2.0 * k, y: caja.y + 6.0 * k, ..caja }, sombra);
        let punta = Caja::new(x - 9.0 * k, caja.y + pico * caja.h - 9.0 * k, 18.0 * k, 18.0 * k);
        let papel = [0.985, 0.975, 0.945];
        let rombo = Pieza { clase: Clase::Liso, radio: 2.0 * k, tinte: con(papel, 1.0), ..BASE };
        p.pieza(punta, Pieza { giro: std::f32::consts::FRAC_PI_4, ..rombo });
        p.liso(caja, 9.0 * k, con(papel, 1.0));
        p.borde(caja, 9.0 * k, k.max(1.0), con(BLANCO, 1.0));
        p.texto(
            "Ficha atrapada",
            caja.x + 16.0 * k,
            caja.y + 21.0 * k,
            16.5 * k,
            Peso::Fuerte,
            [0.08, 0.30, 0.56, 1.0],
        );
        for (n, l) in lineas.iter().enumerate() {
            let y = caja.y + (44.0 + 20.0 * n as f32) * k;
            p.texto(l, caja.x + 16.0 * k, y, 14.0 * k, Peso::Medio, [0.24, 0.24, 0.26, 1.0]);
        }
        p.opaca = opaca;
    }

    fn porque(motivo: Motivo) -> String {
        match motivo {
            Motivo::Todas => "no queda ninguna otra igual atrapada, así que no pierdes nada".into(),
            Motivo::Destapa(1) => "queda libre una ficha más".into(),
            Motivo::Destapa(n) => format!("quedan libres {n} fichas más"),
            Motivo::Camino => "por ahí se puede llegar hasta el final".into(),
        }
    }

    fn idea(&self, pareja: Pareja, motivo: Motivo) -> Idea {
        match motivo {
            _ if self.m.ficha(pareja.0).de_familia() => Idea::Familias,
            Motivo::Todas => Idea::Seguras,
            Motivo::Destapa(_) => Idea::Destapar,
            Motivo::Camino => Idea::Otra,
        }
    }
}

/// Una torre en pequeño, para elegirla.
pub(crate) fn torre_de_muestra(c: &mut Cuadro, caja: Caja, forma: Forma, fichas: Fichas, opaca: f32) {
    let mut huecos = forma.huecos();
    huecos.sort_by_key(|h| (h.z, h.x as i32 + h.y as i32, h.x));
    let tope = |f: fn(&nucleo::mahjong::Hueco) -> i8| huecos.iter().map(f).max().unwrap_or(0) as f32;
    let (nx, ny, pisos) = (tope(|h| h.x) / 2.0 + 1.0, tope(|h| h.y) / 2.0 + 1.0, tope(|h| h.z) + 1.0);
    // Todas a la misma escala, para que se vea cuál es más grande.
    let w = (caja.w / (15.0 + CANTO.0 * 4.0)).min(caja.h / (8.5 * ALTO + CANTO.1 * 4.0));
    let w = ((w / 2.0).floor() * 2.0).max(4.0);
    let h = (w * ALTO / 2.0).round() * 2.0;
    let canto = (w * CANTO.0, w * CANTO.1);
    let (x, y) = caja.centro();
    let x = (x - (nx * w - canto.0 * (pisos - 2.0)) / 2.0).round();
    let y = (y - (ny * h - canto.1 * (pisos - 2.0)) / 2.0).round();
    let sitio = |a: &nucleo::mahjong::Hueco| {
        let z = a.z as f32;
        Caja::new(x + a.x as f32 * w / 2.0 - z * canto.0, y + a.y as f32 * h / 2.0 - z * canto.1, w, h)
    };
    let cara = |i: usize| Ficha::new((i * 29 + forma as usize * 7) % CARAS);
    for z in 0..pisos as i8 {
        let suyas = || huecos.iter().enumerate().filter(move |(_, a)| a.z == z);
        suyas().for_each(|(_, a)| sombra_de_ficha(c, sitio(a), 0.0, opaca));
        let aspecto = Aspecto { fichas, realce: 0.0, apagada: 0.0, opaca, escala: 1.0 };
        suyas().for_each(|(i, a)| pintar_ficha(c, sitio(a), cara(i), aspecto));
    }
}

/// Cómo se pinta una ficha.
#[derive(Clone, Copy)]
pub(crate) struct Aspecto {
    pub fichas: Fichas,
    pub realce: f32,
    pub apagada: f32,
    pub opaca: f32,
    pub escala: f32,
}

/// La que le cae al lado, larga y suave, y la de donde se apoya.
pub(crate) fn sombra_de_ficha(c: &mut Cuadro, caja: Caja, alza: f32, opaca: f32) {
    let (x, y) = caja.centro();
    let medio = (caja.w / 2.0, caja.h / 2.0);
    for (lejos, blanda, fuerza) in [(0.15 + alza, 0.19 + alza * 0.5, 0.56), (0.025, 0.07, 0.50)] {
        c.pieza(Pieza {
            clase: Clase::Sombra,
            centro: (x + caja.w * (CANTO.0 + lejos * 0.9), y + caja.w * (CANTO.1 + lejos)),
            medio,
            tinte: [0.045, 0.018, 0.0, fuerza],
            radio: caja.w * blanda,
            opaca,
            ..BASE
        });
    }
}

pub(crate) fn pintar_ficha(c: &mut Cuadro, caja: Caja, ficha: Ficha, a: Aspecto) {
    let (centro, w) = (caja.centro(), caja.w * a.escala);
    let medio = (w / 2.0, caja.h * a.escala / 2.0);
    let radio = w * 0.120;
    let hondo = ((w * CANTO.0).round().max(1.0), (w * CANTO.1).round().max(1.0));
    let cuerpo = Pieza { clase: Clase::Ficha, centro, medio, radio, opaca: a.opaca, ..BASE };
    if a.realce > 0.05 {
        // Un halo azul alrededor, para que se vea de lejos.
        let tinte = [0.42, 0.72, 1.0, (a.realce * 1.15).min(1.0)];
        let medio = (medio.0 + w * 0.07, medio.1 + w * 0.07);
        c.pieza(Pieza { clase: Clase::Sombra, medio, tinte, radio: w * 0.13, ..cuerpo });
    }
    let ([r, g, b], [cr, cg, cb]) = (a.fichas.base(ficha), a.fichas.cara(ficha));
    let cara = [cr, cg, cb, f32::from(u8::from(a.fichas.oscuras()))];
    c.pieza(Pieza { tinte: [r, g, b, 1.0], cara, realce: a.realce, hondo, ..cuerpo });
    // El dibujo deja sitio arriba para el número. Las estaciones son un paisaje entero.
    let (grandes, marca) = (a.fichas == Fichas::Grandes, ficha.marca().filter(|_| caja.w >= 26.0));
    let (alto, dx, dy) = match ficha.familia() {
        6 => (1.0, 0.0, 0.0),
        5 => (0.93, 0.0, 0.0),
        4 => (0.86, 0.0, 0.0),
        _ if marca.is_none() => (0.90, 0.0, 0.0),
        _ if grandes => (0.66, 0.155, 0.185),
        _ => (0.79, 0.035, 0.065),
    };
    let lado = (caja.h * alto).round();
    let en = (centro.0 - lado / 2.0 + caja.w * dx, centro.1 - lado / 2.0 + caja.w * dy);
    let (texto, tinte) = (a.fichas.dibujo(ficha), f32::from(u8::from(a.fichas.oscuras())));
    let color = [1.0, 1.0, tinte, a.opaca];
    c.cosas.push(Cosa::Texto(Texto { texto, cuerpo: lado, peso: Peso::Dibujo, en, color, escala: a.escala }));
    if let Some(marca) = marca {
        let letra = (caja.w * if grandes { 0.50 } else { 0.215 }).max(7.0);
        let en = (caja.x + caja.w * 0.085, caja.y + caja.w * 0.085 + letra * 0.74);
        let [r, g, b] = a.fichas.marca();
        let (peso, color) = (Peso::Fuerte, [r, g, b, a.opaca]);
        c.cosas.push(Cosa::Texto(Texto { texto: marca.into(), cuerpo: letra, peso, en, color, escala: 1.0 }));
    }
    if a.apagada > 0.01 {
        c.pieza(Pieza { clase: Clase::Liso, tinte: [0.16, 0.10, 0.04, 0.34 * a.apagada], ..cuerpo });
    }
}

impl Aparte for MesaDeMahjong {
    #[cfg(test)]
    fn de_mahjong(&self) -> Option<&MesaDeMahjong> {
        Some(self)
    }

    fn modo(&self) -> usize {
        modo_de_mahjong(self.m.forma)
    }

    fn numero(&self) -> u64 {
        self.m.numero
    }

    fn segundos(&self) -> u32 {
        self.m.segundos()
    }

    fn tic(&mut self) {
        self.m.tic();
    }

    fn jugadas(&self) -> usize {
        self.m.hechas().len()
    }

    fn visto(&self) -> bool {
        self.vistas.iter().all(|f| f.se_va <= 0.0)
    }

    fn desenlace(&self) -> Option<Fin> {
        self.m.ganada().then(|| Fin {
            ganada: true,
            empate: false,
            titulo: "Mesa limpia",
            puntos: Some(self.m.puntos()),
            lineas: vec![format!("{} puntos", miles(self.m.puntos() as i64))],
        })
    }

    fn escrita(&self) -> String {
        self.m.escrito()
    }

    fn avance(&self) -> f32 {
        1.0 - self.m.faltan() as f32 / (TOTAL / 2) as f32
    }

    fn estado(&self) -> ([f32; 3], String) {
        // Si aún tiene salida o no, lo dice la pista: descubrirlo es parte del juego.
        if self.m.atascada() {
            return ([1.0, 0.36, 0.33], "Sin parejas libres".into());
        }
        ([0.36, 0.90, 0.56], self.m.forma.nombre().into())
    }

    fn datos(&self) -> Vec<Dato> {
        vec![
            Dato { que: "Parejas posibles", cuanto: self.m.parejas().len().to_string(), molde: "00" },
            Dato { que: "Fichas", cuanto: (self.m.faltan() * 2).to_string(), molde: "000" },
            Dato { que: "Puntos", cuanto: miles(self.m.puntos() as i64), molde: "0.000" },
        ]
    }

    fn vuelve(&self) -> Option<(bool, bool)> {
        let sigue = !self.m.ganada();
        Some((sigue && !self.m.hechas().is_empty(), sigue && self.m.se_puede_rehacer()))
    }

    fn deshacer(&mut self, cuantas: usize, v: &Ventana, efectos: &mut Vec<Efecto>) {
        if self.m.ganada() {
            return;
        }
        let mut hechas = 0;
        while hechas < cuantas {
            let Some((a, b)) = self.m.deshacer() else { break };
            for i in [a, b] {
                let espera = hechas as f32 * 0.05;
                self.vistas[i] = Vista { baja: 1.0, espera, apagada: 0.0, ..Vista::default() };
            }
            hechas += 1;
        }
        if hechas > 0 {
            efectos.extend([Efecto::Suena(Sonido::Roce, v.tam.0 / 2.0), Efecto::Jugado]);
            self.cambia(efectos);
        }
    }

    fn rehacer(&mut self, v: &Ventana, efectos: &mut Vec<Efecto>) {
        if let Some((a, b)) = self.m.rehacer() {
            (self.vistas[a].se_va, self.vistas[b].se_va) = (SE_VA, SE_VA);
            efectos.extend([Efecto::Suena(Sonido::Roce, v.tam.0 / 2.0), Efecto::Jugado]);
            self.cambia(efectos);
        }
    }

    fn entrada(&mut self, _: &Ventana) {
        // Se va levantando la torre, piso a piso.
        for (i, h) in self.m.huecos().iter().enumerate() {
            let espera = 0.06 + h.z as f32 * 0.17 + (h.x + h.y) as f32 * 0.011;
            let suena = (i * 5) % 7 == 0;
            self.vistas[i] = Vista { baja: 1.0, espera, suena, ..Vista::default() };
        }
        (self.elegida, self.pista) = (None, None);
    }

    fn asentar(&mut self, v: &Ventana) {
        self.apaga = v.apaga;
        for (i, f) in self.vistas.iter_mut().enumerate() {
            let esta = self.m.esta(i);
            let apagada = f32::from(esta && self.apaga && !self.m.libre(i));
            *f = Vista { opaca: f32::from(esta), apagada, ..Vista::default() };
        }
    }

    fn mover(&mut self, v: &Ventana, dt: f32, efectos: &mut Vec<Efecto>) -> bool {
        let mut movido = false;
        if let Some(salida) = self.busca.as_ref().and_then(|b| b.try_recv().ok()) {
            self.busca = None;
            self.veredicto = match salida {
                Salida::Si(camino) => {
                    self.m.apuntar(camino);
                    Veredicto::Sale
                }
                Salida::No => Veredicto::NoSale,
                Salida::Dudosa => Veredicto::Dudoso,
            };
            movido = true;
        }
        if let Some(p) = &mut self.pista {
            p.1 += dt;
            movido = true;
            if p.1 > DURA_LA_PISTA && !self.guiada {
                self.pista = None;
            }
        }
        if let Some(i) = &mut self.iguales {
            i.1 += dt;
            movido = true;
            if i.1 > DURA_LA_BUSCA {
                self.iguales = None;
            }
        }
        if let Some(g) = &mut self.globo {
            g.2 -= dt;
            movido = true;
            self.globo = self.globo.filter(|g| g.2 > 0.0);
        }
        if let Some(s) = &mut self.suma {
            s.2 += dt;
            movido = true;
            self.suma = self.suma.filter(|s| s.2 < DURA_LA_SUMA);
        }
        if let Some(g) = &mut self.guino {
            g.1 -= dt;
            movido = true;
            self.guino = self.guino.filter(|g| g.1 > 0.0);
        }
        self.apaga = v.apaga;
        let encima = v.raton.and_then(|r| self.ficha_en(r, v)).filter(|i| self.m.libre(*i));
        let busca = self.iguales.as_ref().map_or(1.0, |(_, t)| 0.84 + 0.16 * (t * 5.0).cos());
        let pista = self.pista.or(self.guino);
        let late = pista.map_or(1.0, |(_, t)| 0.84 + 0.16 * (t * 5.0).cos());
        for (i, f) in self.vistas.iter_mut().enumerate() {
            if !self.m.esta(i) {
                if f.se_va > 0.0 {
                    f.se_va -= dt;
                    f.opaca = (f.se_va / SE_VA).clamp(0.0, 1.0);
                    movido = true;
                }
                continue;
            }
            if f.tiembla > 0.0 {
                f.tiembla -= dt;
                movido = true;
            }
            if f.espera > 0.0 {
                f.espera -= dt;
                movido = true;
                continue;
            }
            if f.baja > 0.0 {
                f.baja = (f.baja - dt / 0.26).max(0.0);
                movido = true;
                if f.baja == 0.0 && std::mem::take(&mut f.suena) {
                    efectos.push(Efecto::Suena(Sonido::Reparto, v.tam.0 / 2.0));
                }
            }
            let elegida = self.elegida == Some(i);
            let senalada = pista.is_some_and(|((a, b), _)| a == i || b == i);
            let (realce, alza) = if elegida {
                (1.0, 1.0)
            } else if senalada {
                (late, 0.5)
            } else if self.iguales.as_ref().is_some_and(|(v, _)| v.contains(&i)) {
                if self.m.libre(i) {
                    (busca, 0.5)
                } else {
                    (busca * 0.80, 0.0)
                }
            } else if encima == Some(i) {
                (0.34, 0.45)
            } else {
                (0.0, 0.0)
            };
            let apagada = f32::from(self.apaga && !self.m.libre(i));
            for (valor, meta, ritmo) in [
                (&mut f.realce, realce, 16.0),
                (&mut f.alza, alza, 18.0),
                (&mut f.apagada, apagada, 7.0),
                (&mut f.opaca, 1.0, 14.0),
            ] {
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

    fn pintar(&self, v: &Ventana, c: &mut Cuadro) {
        let p = self.plano(v);
        let pisos = self.m.huecos().iter().map(|h| h.z).max().unwrap_or(0);
        let caja = |i: usize| {
            let (f, s) = (&self.vistas[i], self.sitio(&p, i));
            let x = if f.tiembla > 0.0 { (f.tiembla * 46.0).sin() * f.tiembla * 0.30 * p.w } else { 0.0 };
            let cae = f.baja * f.baja * 0.75 * p.h;
            let sube = (f.alza * 0.10 * p.w).round();
            Caja { x: s.x + x - sube * 0.6, y: s.y - cae - sube, ..s }
        };
        for z in 0..=pisos {
            let suyas = || self.orden.iter().copied().filter(|i| self.m.huecos()[*i].z == z && self.m.esta(*i));
            // Primero las sombras de todo el piso, para que no caigan sobre las de al lado.
            for i in suyas() {
                let f = &self.vistas[i];
                sombra_de_ficha(c, caja(i), f.alza * 0.10 + f.baja * 0.3, f.opaca * (1.0 - f.baja));
            }
            // Las encendidas, al final, para que su luz caiga sobre las de al lado.
            let brilla = |i: &usize| self.vistas[*i].realce > 0.05;
            for i in suyas().filter(|i| !brilla(i)).chain(suyas().filter(brilla)) {
                let f = &self.vistas[i];
                if f.opaca > 0.01 {
                    let aspecto =
                        Aspecto { fichas: v.fichas, realce: f.realce, apagada: f.apagada, opaca: f.opaca, escala: 1.0 };
                    pintar_ficha(c, caja(i), self.m.ficha(i), aspecto);
                }
            }
        }
        // Las que se van, por encima de todo.
        for i in (0..TOTAL).filter(|i| !self.m.esta(*i) && self.vistas[*i].se_va > 0.0) {
            let queda = self.vistas[i].opaca;
            let va = 1.0 - queda;
            let s = self.sitio(&p, i);
            let caja = Caja { y: s.y - va * 0.16 * p.h, ..s };
            let aspecto =
                Aspecto { fichas: v.fichas, realce: 1.0, apagada: 0.0, opaca: queda * queda, escala: 1.0 + va * 0.16 };
            pintar_ficha(c, caja, self.m.ficha(i), aspecto);
        }
    }

    fn letreros(&self, v: &Ventana, p: &mut Pluma) {
        self.globo_y_puntos(v, p);
        // Sin parejas libres: que se vea qué se puede hacer, aunque el aviso ya se haya ido.
        if !self.m.atascada() || v.con_guia {
            return;
        }
        let k = v.escala.max(v.u / 13.0);
        let (w, h) = (380.0 * k, 150.0 * k);
        let caja = Caja::new((v.tam.0 - w) / 2.0, v.cima + (v.abajo - v.cima - h) / 2.0, w, h);
        p.c.cortar();
        p.cristal(caja, 20.0 * k, 24.0 * k);
        p.zona(caja, Orden::Nada);
        let x = caja.centro().0;
        p.al_centro("No quedan parejas libres", x, caja.y + 34.0 * k, 22.0 * k, Peso::Carta, con(MARFIL, 1.0));
        let n = self.m.hasta_la_salida();
        let texto = format!("Volviendo {} atrás aún se puede acabar", cuantas(n as i64, "pareja", "parejas"));
        let cuerpo = p.encaja(&texto, w - 36.0 * k, 14.0 * k, Peso::Medio);
        p.al_centro(&texto, x, caja.y + 63.0 * k, cuerpo, Peso::Medio, con(MARFIL, 0.82));
        let (b, hueco) = (150.0 * k, 12.0 * k);
        let y = caja.y + h - 56.0 * k;
        p.boton(Caja::new(x - b - hueco / 2.0, y, b, 38.0 * k), "Nueva", 14.5 * k, Orden::Nueva, false);
        p.boton(Caja::new(x + hueco / 2.0, y, b, 38.0 * k), "Volver ahí", 14.5 * k, Orden::Volver(n), true);
    }

    fn viva(&self, v: &Ventana) -> bool {
        v.raton.and_then(|r| self.ficha_en(r, v)).is_some_and(|i| self.m.libre(i))
    }

    fn aprieta(&mut self, v: &Ventana) {
        self.apretada = v.raton.and_then(|r| self.ficha_en(r, v));
    }

    fn suelta(&mut self, v: &Ventana, efectos: &mut Vec<Efecto>) {
        let encima = v.raton.and_then(|r| self.ficha_en(r, v));
        if let Some(i) = self.apretada.take().filter(|i| encima == Some(*i)) {
            self.pulsa(i, v, efectos);
        }
    }

    fn cancela(&mut self) {
        self.apretada = None;
    }

    fn toca(&mut self, _: u8, _: &Ventana, _: &mut Vec<Efecto>) {}

    fn sigue(&mut self, _: &Ventana, _: &mut Vec<Efecto>) {
        (self.elegida, self.iguales, self.globo) = (None, None, None);
    }

    fn pista(&mut self) -> Option<(String, &'static str, Orden)> {
        if self.veredicto == Veredicto::NoSale && !self.m.ganada() {
            let n = self.m.hasta_la_salida();
            let texto = format!(
                "Por aquí ya no se puede acabar: hay que volver {} atrás",
                cuantas(n as i64, "pareja", "parejas")
            );
            return Some((texto, "Volver ahí", Orden::Volver(n)));
        }
        let consejos = self.m.consejos();
        // Si ya hay una elegida y su pareja está a mano, mejor esa.
        let con_la_elegida = |c: &&(Pareja, Motivo)| self.elegida.is_some_and(|i| c.0 .0 == i || c.0 .1 == i);
        let (pareja, motivo) = *consejos.iter().find(con_la_elegida).or(consejos.first())?;
        (self.pista, self.elegida) = (Some((pareja, 0.0)), None);
        (self.iguales, self.guino) = (None, None);
        let texto = format!("Quita {}: {}", self.m.ficha(pareja.0).las_dos(), Self::porque(motivo));
        Some((texto, "Hazla", Orden::Hazla))
    }

    /// Arriba si abajo tapa alguna de las encendidas.
    fn donde_avisar(&self, v: &Ventana) -> Option<f32> {
        let p = self.plano(v);
        let (a, b) = self.pista.map_or((None, None), |(p, _)| (Some(p.0), Some(p.1)));
        let iguales = self.iguales.iter().flat_map(|i| i.0.iter().copied());
        let tapada = [a, b, self.elegida].into_iter().flatten().chain(iguales).any(|i| {
            let c = self.sitio(&p, i);
            self.m.esta(i)
                && c.y + c.h > v.abajo - 58.0 * v.escala
                && (c.centro().0 - v.tam.0 / 2.0).abs() < 330.0 * v.escala
        });
        tapada.then_some(v.cima + 58.0 * v.escala)
    }

    fn guina(&mut self) {
        if self.elegida.is_none() {
            self.guino = self.m.consejos().first().map(|c| (c.0, DURA_EL_GUINO));
        }
    }

    fn derecho(&mut self, v: &Ventana, efectos: &mut Vec<Efecto>) -> bool {
        match v.raton.and_then(|r| self.ficha_en(r, v)) {
            Some(i) => {
                self.busca_pareja(i, v, efectos);
                false
            }
            None => true,
        }
    }

    fn hazla(&mut self, v: &Ventana, efectos: &mut Vec<Efecto>) {
        if let Some((pareja, _)) = self.pista {
            self.quita(pareja, v, efectos);
        }
    }

    fn leccion(&mut self, vistas: &mut Vec<Idea>) -> Leccion {
        let consejos = self.m.consejos();
        let nueva = |c: &&(Pareja, Motivo)| !vistas.contains(&self.idea(c.0, c.1));
        let Some(&(pareja, motivo)) = consejos.iter().find(nueva).or(consejos.first()) else {
            return Leccion::Mira("La mesa está vacía".into(), "No queda ni una ficha.".into());
        };
        let idea = if vistas.contains(&Idea::Libres) { self.idea(pareja, motivo) } else { Idea::Libres };
        self.pista = Some((pareja, 0.0));
        let porque = Self::porque(motivo);
        let conocida = vistas.contains(&idea);
        if !conocida {
            vistas.push(idea);
        }
        let texto = match idea {
            _ if conocida => mayuscula(&porque) + ".",
            Idea::Libres => "Son las fichas encendidas: iguales, sin nada encima y con un lado libre. Pulsa una y después la otra.".into(),
            Idea::Destapar => format!("Mira siempre qué hay debajo y al lado: al quitar estas, {porque}. Empieza por las que más estorban."),
            Idea::Familias if self.m.ficha(pareja.0).cara() < 38 => "Las cuatro flores son distintas, pero casan entre sí como si fueran iguales. Con las cuatro estaciones pasa lo mismo.".into(),
            Idea::Familias => "Las cuatro estaciones son distintas, pero casan entre sí como si fueran iguales. Con las cuatro flores pasa lo mismo.".into(),
            Idea::Seguras => "De cada ficha hay cuatro. Si todas las que quedan están libres, quítalas sin miedo: no dejas a ninguna sin pareja.".into(),
            _ => mayuscula(&porque) + ".",
        };
        Leccion::Haz(format!("Quita {}", self.m.ficha(pareja.0).las_dos()), texto)
    }

    fn parte(&self, v: &Ventana, cual: u8) -> Option<Caja> {
        let p = self.plano(v);
        let huecos = self.m.huecos();
        let juntas = |sitios: &mut dyn Iterator<Item = usize>, aire: f32| {
            sitios
                .map(|i| self.sitio(&p, i))
                .reduce(|a, b| {
                    let (x, y) = (a.x.min(b.x), a.y.min(b.y));
                    Caja::new(x, y, (a.x + a.w).max(b.x + b.w) - x, (a.y + a.h).max(b.y + b.h) - y)
                })
                .map(|c| Caja::new(c.x - aire, c.y - aire, c.w + p.canto.0 + aire * 2.0, c.h + p.canto.1 + aire * 2.0))
        };
        match cual {
            // Toda la torre, una de las libres y los pisos de arriba.
            0 => juntas(&mut (0..TOTAL), p.w * 0.12),
            1 => juntas(&mut (0..TOTAL).filter(|i| self.m.libre(*i)).max_by_key(|i| huecos[*i].x).into_iter(), 0.0),
            _ => juntas(&mut (0..TOTAL).filter(|i| huecos[*i].z >= 2), 0.0),
        }
    }
}

#[cfg(test)]
impl MesaDeMahjong {
    /// Dónde está cada ficha de la mesa, con su canto.
    pub fn cajas(&self, v: &Ventana) -> Vec<Caja> {
        let p = self.plano(v);
        let con_canto = |c: Caja| Caja::new(c.x, c.y, c.w + p.canto.0, c.h + p.canto.1);
        (0..TOTAL).filter(|i| self.m.esta(*i)).map(|i| con_canto(self.sitio(&p, i))).collect()
    }

    pub fn punto(&self, i: usize, v: &Ventana) -> (f32, f32) {
        self.sitio(&self.plano(v), i).centro()
    }

    pub fn iguales(&self) -> &[usize] {
        self.iguales.as_ref().map_or(&[], |i| &i.0)
    }

    pub fn debajo_de(&self, punto: (f32, f32), v: &Ventana) -> Option<usize> {
        self.ficha_en(punto, v)
    }

    #[cfg(test)]
    pub(crate) fn con_globo(&self) -> bool {
        self.globo.is_some()
    }

    pub fn elegida(&self) -> Option<usize> {
        self.elegida
    }

    pub fn encendidas(&self) -> Option<Pareja> {
        self.pista.map(|p| p.0)
    }

    pub fn mirando(&self) -> bool {
        self.busca.is_some()
    }

    pub fn sin_salida(&self) -> bool {
        self.veredicto == Veredicto::NoSale
    }
}
