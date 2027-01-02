//! El menú de juegos: una ventana a cada mesa, con lo que dejaste a medias. Al elegir una, crece hasta llenarlo todo.

use crate::aparte;
use crate::arte::{Mesa, Peso};
use crate::cuadro::{Caja, Clase, Pieza, BASE};
use crate::escena::{acerca, Escena, Orden};
use crate::guia::Guiado;
use crate::interfaz::{con, cuantas, reloj, Capa, Panel, Pluma, Tecla, BLANCO, MARFIL, ORO};
use crate::juego::Juego;
use crate::mahjong::{pintar_ficha, sombra_de_ficha, CANTO};
use crate::mallas::{Malla, FICHA, V3};
use crate::mesa_backgammon::cara;
use crate::minas::{pintar_casilla, Rejilla, Vista};
use crate::mundo3::{girado, y_luego, Camara, Cuerpo, Mundo3, Tablero, CUERPO};
use crate::NOMBRE;
use nucleo::mahjong::Ficha;
use nucleo::minas::{Campo, Casilla, Nivel};
use nucleo::partida::Partida;

const N: usize = Juego::TODOS.len();

pub(crate) struct Inicio {
    /// Segundos que lleva a la vista.
    pub t: f32,
    /// El juego elegido con el teclado.
    pub foco: Option<usize>,
    /// Lo encendida que está cada mesa.
    sobre: [f32; N],
    /// Cuánto se lleva jugado en la partida a medias de cada juego.
    esperan: [Option<u32>; N],
    /// El tablero que se ve en la mesa del Buscaminas.
    muestra: Campo,
}

impl Inicio {
    pub fn new() -> Self {
        let mut muestra = Campo::abierto(41, Nivel::Principiante).0;
        // Empezado y con las banderas puestas, para que se entienda qué es.
        for _ in 0..9 {
            let Some(d) = muestra.deducir() else { break };
            for i in d.casillas {
                if d.minas {
                    muestra.marcar(i, false);
                } else {
                    muestra.abrir(i);
                }
            }
        }
        Inicio { t: 0.0, foco: None, sobre: [0.0; N], esperan: [None; N], muestra }
    }
}

#[cfg(test)]
impl Inicio {
    /// Con una partida larguísima a medias en cada mesa.
    pub fn llenar(&mut self) {
        self.esperan = [Some(35_999); N];
    }
}

/// El paso del menú a una mesa, o al revés.
pub(crate) struct Telon {
    juego: Juego,
    t: f32,
    entra: bool,
    /// La mesa que había antes de elegir.
    fondo: Mesa,
}

/// Cuándo está todo tapado al entrar y al salir, y cuánto dura cada cosa.
const TAPA_AL_ENTRAR: f32 = 0.34;
const TAPA_AL_SALIR: f32 = 0.12;
const DURA: f32 = 0.56;

fn suave(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

impl Escena {
    /// La mesa que hay que pintar detrás de todo.
    pub fn fondo(&self) -> Mesa {
        match &self.telon {
            Some(t) if t.entra && t.t < TAPA_AL_ENTRAR => t.fondo,
            _ => self.ajustes.mesa(),
        }
    }

    /// Si lo que se ve es el menú. Mientras se entra o se sale, hasta que una mesa lo tapa todo sigue lo de antes.
    pub(crate) fn se_ve_el_inicio(&self) -> bool {
        match &self.telon {
            Some(t) if t.entra => t.t < TAPA_AL_ENTRAR,
            Some(t) => t.t >= TAPA_AL_SALIR,
            None => self.en_inicio,
        }
    }

    /// Se está cambiando de sitio y aún no se puede tocar nada.
    pub(crate) fn de_paso(&self) -> bool {
        self.telon.as_ref().is_some_and(|t| !t.entra || t.t < TAPA_AL_ENTRAR)
    }

    /// Enseña el menú de juegos. La partida se queda guardada como está.
    pub fn ir_al_inicio(&mut self) {
        if self.en_inicio {
            return;
        }
        self.rematar();
        self.guardar();
        // La partida de la guía no se guarda: al volver a este juego se sigue con la que hubiera.
        let de_la_guia = self.guia.take().is_some();
        self.cancela();
        self.parar();
        self.cerrar();
        (self.aviso, self.por_confirmar, self.pista) = (None, None, None);
        self.telon =
            (!self.sin_cargar).then(|| Telon { juego: self.juego(), t: 0.0, entra: false, fondo: self.ajustes.mesa() });
        self.en_inicio = true;
        self.sin_cargar |= de_la_guia;
        self.inicio.t = if self.telon.is_some() { 1.0 } else { 0.0 };
        self.inicio.foco = None;
        self.inicio.esperan = Juego::TODOS.map(|j| self.a_medias_en(j));
    }

    /// Cuánto se lleva jugado en la partida que espera en ese juego, si la hay.
    fn a_medias_en(&self, juego: Juego) -> Option<u32> {
        let texto = self.leer_partida(juego)?;
        match juego {
            Juego::Solitario | Juego::Spider | Juego::CartaBlanca => {
                Partida::leida(&texto).filter(|p| p.jugadas() > 0 && !p.ganada()).map(|p| p.segundos())
            }
            Juego::Buscaminas => Campo::leido(&texto).map(|c| c.segundos()),
            _ => aparte::leida(juego, &texto).map(|o| o.segundos()),
        }
    }

    /// Se sienta a una mesa: sigue lo que hubiera en ella o reparte.
    pub(crate) fn entrar(&mut self, juego: Juego) {
        let fondo = self.ajustes.mesa();
        let desde_el_menu = std::mem::take(&mut self.en_inicio);
        self.cerrar();
        self.sin_cargar |= self.guia.take().is_some();
        // Si la que se dejó ya estaba acabada, se reparte otra.
        if self.sin_cargar || juego != self.juego() || self.acabada() {
            self.cambiar(juego);
        } else if desde_el_menu {
            self.entrada();
        }
        self.correr_telon(desde_el_menu, fondo);
        if juego == Juego::Mahjong && !self.empezada {
            self.abrir(Capa::Panel(Panel::Torres));
        }
        if juego.en_tres() && !self.empezada {
            self.abrir(Capa::Panel(Panel::Rival));
        }
        let nunca = self.marcas.de[juego.modos()].iter().all(|m| m.jugadas == 0);
        if nunca && !self.empezada {
            let texto = format!("¿Nunca has jugado {}? Te enseño con una partida", juego.al());
            self.avisar_con(texto, "Enséñame", Orden::Guia(Guiado::Empieza(juego)), 12.0);
        }
    }

    pub(crate) fn correr_telon(&mut self, desde_el_menu: bool, fondo: Mesa) {
        let juego = self.juego();
        self.telon = desde_el_menu.then_some(Telon { juego, t: 0.0, entra: true, fondo });
    }

    pub(crate) fn mover_inicio(&mut self, dt: f32) -> bool {
        let mut movido = false;
        if let Some(t) = &mut self.telon {
            t.t += dt;
            movido = true;
            if t.t > DURA {
                self.telon = None;
            }
        }
        if !self.en_inicio {
            return movido;
        }
        self.inicio.t += dt;
        let encima = match self.orden_en(self.raton) {
            Some(Orden::Juego(j) | Orden::Guia(Guiado::Empieza(j))) => Some(j as usize),
            _ => None,
        };
        for i in 0..N {
            let meta = if encima.or(self.inicio.foco) == Some(i) { 1.0 } else { 0.0 };
            let v = &mut self.inicio.sobre[i];
            if (*v - meta).abs() > 0.003 {
                *v = acerca(*v, meta, 13.0, dt);
                movido = true;
            }
        }
        movido || self.inicio.t < 1.0
    }

    /// Las teclas del menú: flechas, Intro o el número del juego.
    pub(crate) fn teclea_en_inicio(&mut self, tecla: Tecla) -> bool {
        let columnas = self.reparto_de_mesas().0;
        let en = self.inicio.foco;
        let mover = |paso: i32| {
            let n = en.map_or(0, |i| i as i32 + paso);
            Some(if (0..N as i32).contains(&n) { n as usize } else { en.unwrap_or(0) })
        };
        match tecla {
            Tecla::Izquierda => self.inicio.foco = mover(-1),
            Tecla::Derecha => self.inicio.foco = mover(1),
            Tecla::Arriba => self.inicio.foco = mover(-(columnas as i32)),
            Tecla::Abajo => self.inicio.foco = mover(columnas as i32),
            Tecla::Entrar => {
                if let Some(i) = en {
                    self.orden(Orden::Juego(Juego::TODOS[i]));
                }
            }
            Tecla::Cifra(c) => {
                // El diez es el 0, que en el teclado va detrás del 9.
                let n = c.to_digit(10).map_or(0, |n| (n as usize + 9) % 10);
                let elegido = Juego::TODOS.get(n);
                if let Some(juego) = elegido {
                    self.orden(Orden::Juego(*juego));
                }
            }
            _ => return false,
        }
        true
    }

    /// Cuántas mesas por fila, lo que mide cada una y dónde empieza la primera: las más grandes que quepan.
    fn reparto_de_mesas(&self) -> (usize, (f32, f32), (f32, f32)) {
        let k = self.escala_de_inicio();
        let (lado, hueco, cabecera) = (36.0 * k, 22.0 * k, 104.0 * k);
        let (ancho, alto) = (self.tam.0 - 2.0 * lado, self.tam.1 - self.cima - cabecera - lado);
        let medir = |columnas: usize| {
            let filas = N.div_ceil(columnas);
            let w = (ancho - hueco * (columnas - 1) as f32) / columnas as f32;
            let h = (alto - hueco * (filas - 1) as f32) / filas as f32;
            // Ni muy apaisadas ni muy altas.
            let w = w.min(h * 1.72);
            (columnas, (w, h.min(w / 0.95)), filas)
        };
        // Mejor si la última fila no se queda medio vacía.
        let vale = |m: &(usize, (f32, f32), usize)| m.1 .0 * m.1 .1 * N as f32 / (m.0 * m.2) as f32;
        let mejor = (1..=N).map(medir).max_by(|a, b| vale(a).total_cmp(&vale(b)));
        let (columnas, (w, h), filas) = mejor.expect("hay al menos un juego");
        let (todo_w, todo_h) =
            (w * columnas as f32 + hueco * (columnas - 1) as f32, h * filas as f32 + hueco * (filas - 1) as f32);
        let x = (self.tam.0 - todo_w) / 2.0;
        let y = self.cima + cabecera + (alto - todo_h) / 2.0;
        (columnas, (w, h), (x, y))
    }

    fn escala_de_inicio(&self) -> f32 {
        self.escala * (self.u / self.escala / 11.8).clamp(0.62, 1.5)
    }

    fn mesa_de_juego(&self, i: usize) -> Caja {
        let (columnas, (w, h), (x, y)) = self.reparto_de_mesas();
        let hueco = 22.0 * self.escala_de_inicio();
        let fila = i / columnas;
        // Las de la última fila, centradas.
        let faltan = ((fila + 1) * columnas).saturating_sub(N) as f32;
        let x = x + (faltan / 2.0 + (i % columnas) as f32) * (w + hueco);
        Caja::new(x, y + fila as f32 * (h + hueco), w, h)
    }
}

impl Pluma<'_> {
    pub(crate) fn inicio(&mut self) {
        let e = self.e;
        let k = e.escala_de_inicio();
        let ver = suave(e.inicio.t / 0.4);
        let x = e.mesa_de_juego(0).x;
        let y = e.cima + 56.0 * k;
        self.opaca = ver;
        let lado = (58.0 * k).round();
        self.programa(x.round(), (y - lado / 2.0).round(), lado);
        self.texto(NOMBRE, x + lado + 16.0 * k, y - 11.0 * k, 38.0 * k, Peso::Carta, con(MARFIL, 1.0));
        self.texto("¿A qué jugamos?", x + lado + 18.0 * k, y + 21.0 * k, 15.0 * k, Peso::Medio, con(MARFIL, 0.72));
        for (i, juego) in Juego::TODOS.into_iter().enumerate() {
            // Van llegando una detrás de otra.
            let llega = suave((e.inicio.t - 0.08 - i as f32 * 0.07) / 0.42);
            self.opaca = llega;
            self.baja = (1.0 - llega) * 26.0 * k;
            self.una_mesa(juego, e.mesa_de_juego(i), e.inicio.sobre[i], k);
        }
        (self.opaca, self.baja) = (1.0, 0.0);
    }

    fn una_mesa(&mut self, juego: Juego, caja: Caja, sobre: f32, k: f32) {
        let e = self.e;
        let i = juego as usize;
        self.zona(caja, Orden::Juego(juego));
        let c = caja.crece(3.5 * k * sobre);
        let radio = 18.0 * k;
        let sombra = Caja { y: c.y + (9.0 + 5.0 * sobre) * k, ..c };
        let negra = [0.0, 0.0, 0.0, 0.62];
        self.pieza(sombra, Pieza { clase: Clase::Sombra, radio: (17.0 + 9.0 * sobre) * k, tinte: negra, ..BASE });
        if sobre > 0.01 {
            let halo = Pieza { clase: Clase::Sombra, radio: 15.0 * k, tinte: con(ORO, 0.34 * sobre), ..BASE };
            self.pieza(c, halo);
        }
        let mesa = e.ajustes.mesas[i];
        self.pieza(c, Pieza { clase: Clase::Muestra, dibujo: mesa as usize, radio, realce: 0.62, ..BASE });
        // El dibujo del juego va entre los botones y el letrero.
        let arte = Caja { y: c.y + 42.0 * k, h: c.h - 108.0 * k, ..c };
        if juego == Juego::Mahjong {
            self.fichas_de_muestra(arte, sobre);
        } else if juego.en_tres() {
            self.figuras_de_muestra(juego, c, arte, sobre);
        } else if juego == Juego::Tintero {
            let arte = Caja { y: arte.y + self.baja, ..arte };
            crate::mesa_tintero::tablero_de_muestra(self.c, arte, sobre, self.opaca);
        } else if juego.con_cartas() {
            self.abanico(juego, arte, sobre);
        } else {
            self.tablero_de_muestra(arte, mesa.vidrio(), sobre);
        }
        self.borde(c, radio, 2.0 * k, con(ORO, sobre));
        let (izquierda, derecha) = (c.x + 22.0 * k, c.x + c.w - 22.0 * k);
        let (y_1, y_2) = (c.y + c.h - 44.0 * k, c.y + c.h - 20.0 * k);
        self.texto(juego.nombre(), izquierda, y_1, 27.0 * k, Peso::Carta, con(MARFIL, 1.0));
        let (estado, color) = match e.inicio.esperan[i] {
            Some(segundos) => (format!("A medias  ·  {}", reloj(segundos)), con(ORO, 1.0)),
            None => (juego.lema().to_owned(), con(MARFIL, 0.74)),
        };
        let cuerpo = self.encaja(&estado, c.w - 40.0 * k, 13.5 * k, Peso::Medio);
        self.texto(&estado, izquierda, y_2, cuerpo, Peso::Medio, color);
        let ganadas: u32 = e.marcas.de[juego.modos()].iter().map(|m| m.ganadas).sum();
        if ganadas > 0 {
            let texto = cuantas(ganadas as i64, "ganada", "ganadas");
            // En una mesa estrecha, lo primero es lo que se dejó a medias.
            let ocupa = self.ancho(&estado, 13.5 * k, Peso::Medio) + self.ancho(&texto, 13.5 * k, Peso::Medio);
            if ocupa + 60.0 * k < c.w {
                self.a_la_derecha(&texto, derecha, y_2, 13.5 * k, Peso::Medio, con(MARFIL, 0.60));
            }
        }
        let mut numero = Caja::new(c.x + c.w - 38.0 * k, c.y + 14.0 * k, 24.0 * k, 24.0 * k);
        if i < 10 {
            let letra = con(MARFIL, 0.55 + 0.35 * sobre);
            self.liso(numero, 7.0 * k, con(BLANCO, 0.08 + 0.08 * sobre));
            let (x, y) = numero.centro();
            self.al_centro(&((i + 1) % 10).to_string(), x, y, 12.5 * k, Peso::Fuerte, letra);
        } else {
            // No hay más cifras en el teclado.
            numero.x += numero.w + 7.0 * k;
        }
        // Quien no sepa jugar empieza por aquí.
        let w = self.ancho("Aprender", 12.5 * k, Peso::Fuerte) + 20.0 * k;
        let aprender = Caja::new(numero.x - w - 7.0 * k, numero.y, w, numero.h);
        let encima = self.zona(aprender, Orden::Guia(Guiado::Empieza(juego)));
        let (fondo, letra) = if encima {
            (con(ORO, 0.95), con([0.09, 0.07, 0.04], 1.0))
        } else {
            (con(BLANCO, 0.08 + 0.08 * sobre), con(MARFIL, 0.55 + 0.35 * sobre))
        };
        self.liso(aprender, 7.0 * k, fondo);
        let (x, y) = aprender.centro();
        self.al_centro("Aprender", x, y, 12.5 * k, Peso::Fuerte, letra);
    }

    /// Las cartas de cada juego, en abanico. Se abren al pasar por encima.
    fn abanico(&mut self, juego: Juego, caja: Caja, sobre: f32) {
        // Cuatro ases, una escalera de picas, una tira de colores alternos…
        let (cartas, abre): (&[usize], f32) = match juego {
            Juego::Solitario => (&[0, 13, 26, 39], 0.44),
            Juego::Spider => (&[12, 11, 10, 9, 8, 7, 6], 0.52),
            // La reina de picas entre corazones, y un triunfo que gana a lo más alto.
            Juego::Corazones => (&[25, 13, 11, 24, 23], 0.50),
            Juego::Picas => (&[50, 51, 39, 1], 0.44),
            _ => (&[38, 11, 23, 48, 34, 7], 0.50),
        };
        // Las de los lados bajan, y no deben llegar al letrero.
        let lejos = 1.35;
        let (s, c) = (abre * 1.16).sin_cos();
        let medio = s * lejos + c / 3.0 + s / 2.0;
        let alto = (caja.h / (1.0 + lejos * (1.0 - c))).min(caja.w * 0.455 / medio);
        let (w, h) = (alto / 1.5, alto);
        let (x, y) = (caja.centro().0, caja.centro().1 - h * lejos * (1.0 - c) / 2.0);
        let lejos = h * lejos;
        for (n, &dibujo) in cartas.iter().enumerate() {
            let t = n as f32 / (cartas.len() - 1) as f32 * 2.0 - 1.0;
            let giro = t * abre * (1.0 + 0.16 * sobre);
            // Todas giran alrededor de un punto que queda por debajo, como en la mano.
            let centro = (x + giro.sin() * lejos, y + (1.0 - giro.cos()) * lejos - sobre * h * 0.035);
            let carta = Caja::new(centro.0 - w / 2.0, centro.1 - h / 2.0, w, h);
            let negra = [0.0, 0.0, 0.0, 0.58];
            let sombra = Pieza { clase: Clase::Sombra, radio: h * 0.065, tinte: negra, giro, ..BASE };
            self.pieza(Caja { y: carta.y + h * 0.03, ..carta }, sombra);
            self.pieza(carta, Pieza { clase: Clase::Cara, dibujo, radio: w * 0.083, giro, ..BASE });
        }
    }

    /// Una torre pequeña: dos filas de cinco y tres encima.
    fn fichas_de_muestra(&mut self, caja: Caja, sobre: f32) {
        let w = ((caja.w * 0.80 / 5.0).min(caja.h * 0.94 / 2.0 / 1.34) / 2.0).floor() * 2.0;
        let h = (w * 1.34 / 2.0).floor() * 2.0;
        let (x, y) = ((caja.centro().0 - w * 2.5).round(), (caja.centro().1 - h + self.baja).round());
        let canto = ((w * CANTO.0).round(), (w * CANTO.1).round());
        let abajo = [18, 33, 4, 38, 10, 27, 13, 34, 22, 31].into_iter().enumerate();
        let abajo = abajo.map(|(i, cara)| ((i % 5) as f32, (i / 5) as f32, 0.0, cara));
        let arriba = [9, 40, 37].into_iter().enumerate().map(|(i, cara)| (1.0 + i as f32, 0.5, 1.0, cara));
        for piso in [abajo.collect::<Vec<_>>(), arriba.collect()] {
            let sitio = |(a, b, z, _): (f32, f32, f32, usize)| {
                let sube = z * (1.0 + 0.9 * sobre);
                Caja::new(x + a * w - sube * canto.0, y + b * h - sube * canto.1, w, h)
            };
            for f in &piso {
                sombra_de_ficha(self.c, sitio(*f), 0.10 * f.2 * sobre, self.opaca);
            }
            for f in &piso {
                pintar_ficha(self.c, sitio(*f), Ficha::new(f.3), self.como_son(self.e.ajustes.fichas));
            }
        }
    }

    /// Unas piezas de verdad encima de la mesa, sin tablero. Giran un poco al pasar por encima.
    fn figuras_de_muestra(&mut self, juego: Juego, mesa: Caja, caja: Caja, sobre: f32) {
        let mut cuerpos: Vec<Cuerpo> = Vec::new();
        let mut pon = |malla: Malla, en: V3, lado: f32, vuelta: f32| {
            let semilla = cuerpos.len() as f32;
            cuerpos.push(Cuerpo { malla, en, lado, vuelta, semilla, ..CUERPO });
        };
        let pila = |pon: &mut dyn FnMut(Malla, V3, f32, f32), x: f32, z: f32, lado: f32, n: usize| {
            for i in 0..n {
                // Nadie apila las fichas del todo derechas.
                let torcida = [0.0, 0.03, -0.02, 0.015][i % 4];
                pon(Malla::Ficha, [x + torcida, i as f32 * FICHA.1, z - torcida], lado, i as f32);
            }
        };
        let (ancho, alto) = match juego {
            Juego::Ajedrez => {
                pon(Malla::Rey, [-0.28, 0.0, 0.02], 0.0, 0.0);
                pon(Malla::Dama, [0.52, 0.0, -0.30], 1.0, 0.0);
                pon(Malla::Caballo, [1.18, 0.0, 0.28], 0.0, 2.75);
                pon(Malla::Torre, [-1.14, 0.0, -0.22], 1.0, 0.0);
                pon(Malla::Peon, [0.36, 0.0, 0.62], 1.0, 0.0);
                (1.55, 1.62)
            }
            Juego::Damas => {
                pila(&mut pon, -0.78, -0.18, 0.0, 4);
                pila(&mut pon, 0.34, -0.34, 1.0, 3);
                pon(Malla::Corona, [0.32, 3.0 * FICHA.1 - 0.02, -0.32], 1.0, 0.3);
                pon(Malla::Ficha, [1.14, 0.0, 0.14], 1.0, 0.0);
                pon(Malla::Ficha, [-0.12, 0.0, 0.58], 0.0, 1.0);
                (1.55, 0.72)
            }
            _ => {
                pila(&mut pon, -1.02, -0.22, 1.0, 3);
                pila(&mut pon, 1.02, -0.30, 0.0, 2);
                for (valor, x, z, g) in [(6, -0.18, 0.30, 0.35), (5, 0.56, 0.42, -0.25)] {
                    let ejes = y_luego(cara(valor), girado([0.0, 1.0, 0.0], g));
                    let en = [x, 0.29, z];
                    cuerpos.push(Cuerpo { malla: Malla::Dado, en, ejes, escala: 0.58, ..CUERPO });
                }
                (1.55, 0.72)
            }
        };
        let aire = if juego == Juego::Ajedrez { 0.05 } else { -0.03 };
        let zona = Caja { y: caja.y + self.baja, ..caja }.crece(caja.h * aire);
        let puntos: Vec<V3> = [[-ancho, 0.0, 0.0], [ancho, 0.0, 0.0], [0.0, 0.0, 0.82], [0.0, alto, -0.3]].into();
        let camara = Camara::encajar([0.0, alto * 0.35, 0.0], 11.0, 0.50, 0.30 * sobre, zona, &puntos);
        // La sombra puede salirse del dibujo, pero no de la mesa.
        let mesa = Caja { y: mesa.y + self.baja, ..mesa };
        let (material, tablero) = (self.e.ajustes.material, Tablero::Nada);
        self.c.mundos.push(Mundo3 { camara, zona: mesa, tablero, material, cuerpos, casillas: [[0.0; 4]; 64] });
        let medio = (mesa.w / 2.0, mesa.h / 2.0);
        self.c.pieza(Pieza { clase: Clase::Tablero, centro: mesa.centro(), medio, opaca: self.opaca, ..BASE });
    }

    fn tablero_de_muestra(&mut self, caja: Caja, tono: [f32; 3], sobre: f32) {
        let campo = &self.e.inicio.muestra;
        let (ancho, filas) = (campo.nivel.medidas().0, 5);
        let lado = ((caja.h * 0.96) / filas as f32).min(caja.w * 0.84 / ancho as f32).floor();
        let (w, h) = (lado * ancho as f32, lado * filas as f32);
        let en = (caja.centro().0 - w / 2.0, caja.centro().1 - h / 2.0 + self.baja);
        let r = Rejilla { x: en.0.round(), y: en.1.round(), lado, ancho };
        let losa = Caja::new(r.x, r.y - self.baja, w, h).crece(lado * 0.20);
        let negra = [0.0, 0.0, 0.0, 0.60];
        self.pieza(
            Caja { y: losa.y + lado * 0.16, ..losa },
            Pieza { clase: Clase::Sombra, radio: lado * 0.5, tinte: negra, ..BASE },
        );
        self.liso(losa, lado * 0.34, [0.0, 0.01, 0.03, 0.46]);
        let desde = 2 * ancho;
        for i in 0..ancho * filas {
            let casilla = campo.casilla(desde + i);
            let abierta = casilla == Casilla::Abierta;
            let v = Vista {
                vidrio: if abierta { 0.0 } else { 1.0 },
                suelo: if abierta { 1.0 } else { 0.0 },
                numero: if abierta { campo.minas_cerca(desde + i) } else { 0 },
                bandera: if casilla == Casilla::Bandera { 1.0 } else { 0.0 },
                realce: if abierta { 0.0 } else { 0.10 * sobre },
                ..Vista::default()
            };
            pintar_casilla(self.c, r.caja(i), tono, v, self.opaca);
        }
    }

    /// La mesa elegida crece hasta llenar la ventana y se funde con la de verdad. Al salir, al revés.
    pub(crate) fn telon(&mut self) {
        let e = self.e;
        let Some(t) = &e.telon else { return };
        let (grande, opaca) = if t.entra {
            (suave(t.t / TAPA_AL_ENTRAR), 1.0 - suave((t.t - TAPA_AL_ENTRAR) / (DURA - TAPA_AL_ENTRAR)))
        } else {
            let va = (t.t - TAPA_AL_SALIR) / (DURA - TAPA_AL_SALIR);
            (1.0 - suave(va), (t.t / TAPA_AL_SALIR).min(1.0) * (1.0 - suave((va - 0.72) / 0.28)))
        };
        let desde = e.mesa_de_juego(t.juego as usize);
        let mezcla = |a: f32, b: f32| a + (b - a) * grande;
        let caja =
            Caja::new(mezcla(desde.x, 0.0), mezcla(desde.y, 0.0), mezcla(desde.w, e.tam.0), mezcla(desde.h, e.tam.1));
        let radio = 18.0 * e.escala_de_inicio() * (1.0 - grande);
        let mesa = e.ajustes.mesas[t.juego as usize] as usize;
        self.pieza(caja, Pieza { clase: Clase::Muestra, dibujo: mesa, radio, opaca, ..BASE });
    }
}
