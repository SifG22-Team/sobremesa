//! Lo que hay que pintar en un momento dado, de abajo arriba: la mesa, las cartas y las chispas.

use crate::arte::{Peso, DORSO};
use crate::escena::{Escena, Orden};
use crate::juego::Juego;
use crate::mundo3::Mundo3;
use crate::pistas::Pista;
use nucleo::partida::{Jugada, Sitio};

/// Cómo se pinta una pieza. Los números son los de `piezas.wgsl`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Clase {
    Mesa = 0,
    Sombra = 1,
    Cara = 2,
    Dorso = 3,
    Hueco = 4,
    /// Cristal ahumado.
    Barra = 6,
    Chispa = 8,
    /// Una mesa en pequeño.
    Muestra = 9,
    /// Un color sin más.
    Liso = 10,
    /// Una baldosa del Buscaminas.
    Vidrio = 11,
    /// Una ficha del Mahjong, con su canto.
    Ficha = 12,
    /// Una casilla abierta del Buscaminas.
    Suelo = 13,
    /// El trozo de la lámina de los tableros en tres dimensiones que cae justo ahí.
    Tablero = 14,
    /// El suelo del Tintero. En `hondo`, lo que mide una casilla.
    Papel = 18,
    /// Un muro del Tintero. En `cara`, de qué tipo es, una semilla y el destello de un golpe.
    Bloque = 19,
    /// Donde caen las bolas.
    Hoyo = 20,
    /// Una bola de vidrio. En `cara`, el eje sobre el que rueda y cuánto lleva girado.
    Bola = 21,
}

/// Un rectángulo que pintar. `dibujo` es el sitio en la lámina de cartas.
#[derive(Clone, Copy, Debug)]
pub struct Pieza {
    pub clase: Clase,
    pub centro: (f32, f32),
    pub medio: (f32, f32),
    pub dibujo: usize,
    pub tinte: [f32; 4],
    /// Radio de las esquinas o, en las sombras, lo borrosas que son.
    pub radio: f32,
    pub giro: f32,
    /// 1 de frente, 0 de canto.
    pub vuelta: f32,
    pub opaca: f32,
    /// En `Barra`, lo oscuro que es el cristal; en `Liso`, el grosor si solo se quiere el borde; en `Muestra`, cuánto
    /// se apaga por abajo.
    pub realce: f32,
    /// En `Ficha`, hacia dónde cae el canto y cuánto asoma.
    pub hondo: (f32, f32),
    /// En `Ficha`, el color de la cara y si es oscura. En lo del Tintero, lo que dice cada clase.
    pub cara: [f32; 4],
}

pub(crate) const BASE: Pieza = Pieza {
    clase: Clase::Mesa,
    centro: (0.0, 0.0),
    medio: (0.0, 0.0),
    dibujo: DORSO,
    tinte: [0.0; 4],
    radio: 0.0,
    giro: 0.0,
    vuelta: 1.0,
    opaca: 1.0,
    realce: 0.0,
    hondo: (0.0, 0.0),
    cara: [0.0; 4],
};

#[derive(Clone, Debug)]
pub struct Texto {
    pub texto: String,
    pub cuerpo: f32,
    pub peso: Peso,
    /// Borde izquierdo y línea de base. En un `Peso::Dibujo`, la esquina de arriba.
    pub en: (f32, f32),
    pub color: [f32; 4],
    /// Cuánto crece desde su centro, sin volver a pintarlo.
    pub escala: f32,
}

#[derive(Clone, Debug)]
pub enum Cosa {
    Pieza(Pieza),
    Texto(Texto),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Caja {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Caja {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Caja { x, y, w, h }
    }

    pub fn tiene(&self, p: (f32, f32)) -> bool {
        p.0 >= self.x && p.0 < self.x + self.w && p.1 >= self.y && p.1 < self.y + self.h
    }

    pub fn centro(&self) -> (f32, f32) {
        (self.x + self.w / 2.0, self.y + self.h / 2.0)
    }

    pub fn crece(&self, m: f32) -> Self {
        Caja { x: self.x - m, y: self.y - m, w: self.w + 2.0 * m, h: self.h + 2.0 * m }
    }
}

/// Un sitio que se puede pulsar.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Zona {
    pub caja: Caja,
    pub orden: Orden,
}

#[derive(Default)]
pub struct Cuadro {
    pub cosas: Vec<Cosa>,
    /// Desde aquí va por encima del cristal: lo anterior se ve desenfocado a través de él.
    pub corte: Option<usize>,
    pub(crate) zonas: Vec<Zona>,
    /// Los tableros en tres dimensiones. Cada uno se ve donde haya una pieza de clase `Tablero`.
    pub(crate) mundos: Vec<Mundo3>,
}

impl Cuadro {
    pub(crate) fn pieza(&mut self, pieza: Pieza) {
        self.cosas.push(Cosa::Pieza(pieza));
    }

    pub(crate) fn cortar(&mut self) {
        self.corte.get_or_insert(self.cosas.len());
    }
}

impl Escena {
    pub fn cuadro(&self) -> Cuadro {
        let mut c = Cuadro::default();
        let medio = (self.tam.0 / 2.0, self.tam.1 / 2.0);
        c.pieza(Pieza { centro: medio, medio, ..BASE });
        let en_juego = !self.se_ve_el_inicio();
        if en_juego && self.minas.is_some() {
            self.pintar_tablero(&mut c);
        } else if let (true, Some(o)) = (en_juego, &self.otro) {
            o.pintar(&self.ventana(), &mut c);
        } else if en_juego {
            self.huecos(&mut c, 1.0 - self.fiesta.map_or(0.0, |t| (t / 0.8).min(1.0)));
            self.cartas(&mut c);
            self.fantasma(&mut c);
        }
        for ch in self.chispas.iter().filter(|_| en_juego) {
            let queda = 1.0 - ch.lleva / ch.dura;
            let brilla = (ch.lleva / 0.06).min(1.0) * queda * (0.75 + 0.25 * (ch.lleva * 31.0 + ch.x).sin());
            let [r, g, b] = ch.color;
            let lado = ch.tam * (0.6 + 0.4 * queda) * 2.2;
            let tinte = [r, g, b, brilla];
            c.pieza(Pieza { clase: Clase::Chispa, centro: (ch.x, ch.y), medio: (lado, lado), tinte, ..BASE });
        }
        self.interfaz(&mut c);
        c
    }

    fn cartas(&self, c: &mut Cuadro) {
        let en_mano =
            |i: usize| self.arrastre.as_ref().is_some_and(|a| a.movido && a.cartas.iter().any(|c| c.indice() == i));
        let capa = |i: usize| {
            let f = &self.fichas[i];
            (
                en_mano(i),
                f.vuela && f.espera <= 0.0,
                if f.espera > 0.0 || f.parada.is_some() { f.orden_antes } else { f.orden },
            )
        };
        let mut orden: Vec<usize> = (0..self.fichas.len()).collect();
        orden.sort_by_key(|&i| capa(i));
        if let Some(t) = self.fiesta {
            let cerca = |i: usize| match self.planea(i, t) {
                lleva if lleva > 0.0 => self.pose(i, lleva).cerca,
                _ => -2.0,
            };
            orden.sort_by(|&a, &b| cerca(a).total_cmp(&cerca(b)));
        }
        // De las que están quietas en el mismo punto solo se ve la de encima: pintar las demás sumaría sus sombras.
        let mut tapados = Vec::with_capacity(orden.len());
        orden.reverse();
        orden.retain(|&i| {
            let f = &self.fichas[i];
            if let Some(t) = self.fiesta {
                return self.planea(i, t) > 0.0 || f.encima.is_none_or(|i| self.planea(i, t) > 0.0);
            }
            let punto = (f.x.round() as i32, f.y.round() as i32);
            let quieta = (!f.vuela || f.espera > 0.0) && !en_mano(i);
            let oculta = quieta && tapados.contains(&punto);
            if quieta {
                tapados.push(punto);
            }
            !oculta
        });
        for i in orden.into_iter().rev() {
            self.carta(c, i);
        }
    }

    fn huecos(&self, c: &mut Cuadro, opaca: f32) {
        let u = self.u;
        let medio = (self.m.ancho * u / 2.0, self.m.alto * u / 2.0);
        let pista = self.pista.as_ref().map(|p| p.jugada);
        let marcado = |sitio: Sitio| {
            let va = |j: Option<Jugada>| matches!(j, Some(Jugada::Mover { a, .. }) if a == sitio);
            f32::from(va(self.caida()) || va(pista))
        };
        let mut hueco = |(x, y): (f32, f32), realce: f32| {
            let centro = (x + medio.0, y + medio.1);
            c.pieza(Pieza { clase: Clase::Hueco, centro, medio, radio: self.m.radio * u, realce, opaca, ..BASE });
        };
        let mesa = self.partida.mesa();
        if mesa.mazo.len() < 2 && self.juego() == Juego::Solitario {
            hueco(self.sitio_mazo(0), f32::from(mesa.mazo.is_empty() && pista == Some(Jugada::Robar)));
        }
        for i in 0..mesa.bases.len() {
            hueco(self.sitio_hueco(Sitio::Base(i)), marcado(Sitio::Base(i)));
        }
        for i in 0..mesa.celdas.len() {
            hueco(self.sitio_hueco(Sitio::Celda(i)), marcado(Sitio::Celda(i)));
        }
        for i in (0..mesa.columnas.len()).filter(|&i| mesa.columnas[i].vistas.is_empty()) {
            hueco(self.sitio_hueco(Sitio::Columna(i)), marcado(Sitio::Columna(i)));
        }
        if mesa.mazo.is_empty() && self.partida.vale(Jugada::Robar) {
            // Un aro: al pulsar, el descarte vuelve a ser mazo.
            let (x, y) = self.sitio_mazo(0);
            let r = 1.9 * u;
            let centro = (x + medio.0, y + medio.1);
            c.pieza(Pieza { clase: Clase::Hueco, centro, medio: (r, r), radio: r, opaca, ..BASE });
        }
    }

    fn carta(&self, c: &mut Cuadro, i: usize) {
        let f = &self.fichas[i];
        let u = self.u;
        let medio = (self.ancho_carta() / 2.0, (self.m.alto * u).round() / 2.0);
        let (mut x, mut y, mut giro, mut alza, mut escala) = (f.x, f.y, f.giro, f.alza, 1.0);
        if let Some(t) = self.fiesta.map(|t| self.planea(i, t)).filter(|t| *t > 0.0) {
            // La estela: la misma carta, un poco antes y más transparente.
            for k in (1..=6).rev() {
                let t = t - k as f32 * 0.028;
                if t > 0.0 {
                    let p = self.pose(i, t);
                    c.pieza(Pieza {
                        clase: Clase::Cara,
                        centro: (p.x + medio.0, p.y + medio.1),
                        medio: (medio.0 * p.escala, medio.1 * p.escala),
                        dibujo: f.dibujo,
                        radio: self.m.radio * u * p.escala,
                        giro: p.giro,
                        opaca: 0.42 - k as f32 * 0.060,
                        ..BASE
                    });
                }
            }
            let p = self.pose(i, t);
            (x, y, giro, alza, escala) = (p.x, p.y, p.giro, 0.6, p.escala);
            let m = 2.0 * self.m.alto * u;
            if x < -m || y < -m || x > self.tam.0 + m || y > self.tam.1 + m {
                return;
            }
        }
        if f.tiembla > 0.0 {
            x += (f.tiembla * 46.0).sin() * f.tiembla * 1.9 * u;
        }
        let vuelta = (f.cara * std::f32::consts::PI).cos();
        let clase = if vuelta < 0.0 { Clase::Cara } else { Clase::Dorso };
        let vuelta = vuelta.abs().max(0.02);
        // Se redondea para que quieta se vea nítida.
        let quieta = !f.vuela && alza < 0.01 && self.fiesta.is_none();
        if quieta {
            (x, y) = (x.round(), y.round());
        }
        let centro = (x + medio.0, y + medio.1);
        let enorme = escala * (1.0 + (alza - 0.25).max(0.0) * 0.045);
        let grande = (medio.0 * enorme, medio.1 * enorme);
        let tapada = quieta && self.tiene_encima(i);
        let (baja, borrosa, fuerza) =
            if tapada { (0.22, 0.60, 0.50) } else { (0.60 + alza * 2.6, 1.15 + alza * 2.2, 0.72 - alza * 0.10) };
        // La luz cuelga del centro: cuanto más lejos está la carta, más se le va la sombra hacia fuera.
        let lado = (centro.0 / self.tam.0 - 0.5) * 2.2 * baja;
        c.pieza(Pieza {
            clase: Clase::Sombra,
            centro: (centro.0 + lado * u, centro.1 + baja * u),
            medio: grande,
            tinte: [0.0, 0.0, 0.01, fuerza],
            radio: borrosa * u,
            giro,
            vuelta,
            ..BASE
        });
        if f.realce > 0.01 {
            let tinte = [1.0, 0.80, 0.42, 0.85 * f.realce];
            c.pieza(Pieza {
                clase: Clase::Sombra,
                centro,
                medio: grande,
                tinte,
                radio: 0.75 * u,
                giro,
                vuelta,
                ..BASE
            });
        }
        let dibujo = if clase == Clase::Cara { f.dibujo } else { self.ajustes.mesa().dorso() };
        let radio = self.m.radio * u * enorme;
        c.pieza(Pieza { clase, centro, medio: grande, dibujo, radio, giro, vuelta, realce: f.realce * 0.55, ..BASE });
    }

    /// La pista: una copia transparente de la carta hace el camino una y otra vez.
    fn fantasma(&self, c: &mut Cuadro) {
        let Some(p) = &self.pista else { return };
        let u = self.u;
        let t = (p.t % Pista::VUELTA) / Pista::VUELTA;
        let suave = |x: f32| {
            let x = x.clamp(0.0, 1.0);
            x * x * (3.0 - 2.0 * x)
        };
        let va = suave((t - 0.12) / 0.55);
        let opaca = suave(t / 0.12) * suave((1.0 - t) / 0.22) * 0.88;
        let punto = |c: &nucleo::baraja::Carta| self.fichas[c.indice()].a;
        // De cada una: el dibujo, de dónde sale y adónde va.
        let (copias, clase): (Vec<_>, _) = match p.jugada {
            Jugada::Mover { de, a, cuantas } => {
                let pila = self.pila(de);
                let (cogidas, fin) = (&pila[pila.len() - cuantas..], self.sitio_libre(a));
                let baja = |k: usize| k as f32 * self.m.vista * u;
                let copia = |(k, c): (usize, &nucleo::baraja::Carta)| {
                    (
                        self.fichas[c.indice()].dibujo,
                        (punto(&cogidas[0]).0, punto(&cogidas[0]).1 + baja(k)),
                        (fin.0, fin.1 + baja(k)),
                    )
                };
                (cogidas.iter().enumerate().map(copia).collect(), Clase::Cara)
            }
            Jugada::Robar => {
                let mazo = &self.partida.mesa().mazo;
                let Some(encima) = mazo.last().map(punto) else { return };
                let adonde: Vec<_> = match self.juego() {
                    Juego::Solitario => vec![self.sitio_hueco(Sitio::Descarte)],
                    _ => (0..self.m.columnas).map(|i| self.sitio_libre(Sitio::Columna(i))).collect(),
                };
                (adonde.into_iter().map(|a| (self.ajustes.mesa().dorso(), encima, a)).collect(), Clase::Dorso)
            }
        };
        let medio = (self.ancho_carta() / 2.0, (self.m.alto * u).round() / 2.0);
        let sube = (va * (1.0 - va)) * 4.0;
        for (dibujo, desde, hasta) in copias {
            let x = desde.0 + (hasta.0 - desde.0) * va;
            let y = desde.1 + (hasta.1 - desde.1) * va - sube * 2.0 * u;
            let centro = (x + medio.0, y + medio.1);
            let sombra = [0.0, 0.0, 0.0, 0.6];
            let radio = (1.2 + sube) * u;
            let baja = (centro.0, centro.1 + (0.5 + sube) * u);
            c.pieza(Pieza { clase: Clase::Sombra, centro: baja, medio, tinte: sombra, radio, opaca, ..BASE });
            let radio = self.m.radio * u;
            c.pieza(Pieza { clase, centro, medio, dibujo, radio, opaca, realce: 0.30, ..BASE });
        }
    }

    fn tiene_encima(&self, i: usize) -> bool {
        self.partida.mesa().columnas.iter().any(|c| {
            let ultima = c.vistas.last().map(|c| c.indice());
            ultima != Some(i) && c.tapadas.iter().chain(&c.vistas).any(|c| c.indice() == i)
        })
    }
}
