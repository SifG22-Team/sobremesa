//! El Buscaminas en pantalla: las baldosas de vidrio, lo que hacen al abrirse y lo que entiende el ratón.
//! Las reglas están en `nucleo::minas`; aquí cada baldosa solo recuerda a qué hora le pasa cada cosa.

use crate::ajustes::Interruptor;
use crate::aparte::DURA_EL_GUINO;
use crate::arte::{icono, Dibujo, Peso};
use crate::cuadro::{Caja, Clase, Cosa, Cuadro, Pieza, Texto, BASE};
use crate::escena::{acerca, Escena, Orden, Sonido};
use nucleo::minas::{Campo, Casilla, Deduccion, Porque};

/// Los colores de los números, del 1 al 8. Son los de siempre.
const NUMEROS: [[f32; 3]; 8] = [
    [0.18, 0.30, 0.76],
    [0.08, 0.42, 0.10],
    [0.74, 0.06, 0.09],
    [0.04, 0.05, 0.50],
    [0.48, 0.03, 0.05],
    [0.02, 0.45, 0.48],
    [0.36, 0.08, 0.40],
    [0.24, 0.26, 0.30],
];
/// Lo que tarda una baldosa en irse y una bandera en clavarse.
const ABRE: f32 = 0.20;
const CLAVA: f32 = 0.26;
const PISTA_DURA: f32 = 9.0;

/// A qué hora le pasa cada cosa, según el reloj del tablero.
#[derive(Clone, Copy, Default)]
struct Baldosa {
    llega: f32,
    abre: Option<f32>,
    bandera: Option<f32>,
    /// Cuándo se ve la mina que tapaba, al perder.
    estalla: Option<f32>,
    /// Cuándo pasa por ella la ola de luz del final.
    ola: Option<f32>,
    realce: f32,
}

pub(crate) struct Tablero {
    pub campo: Campo,
    baldosas: Vec<Baldosa>,
    ahora: f32,
    /// Cuándo habrá acabado de moverse todo.
    quieto: f32,
    /// El botón izquierdo pone banderas en lugar de abrir.
    pub con_bandera: bool,
    pista: Option<(Deduccion, f32)>,
    guino: Option<(Vec<usize>, f32)>,
    apretada: Option<usize>,
    /// Lo que aún tiene que sonar: cuándo, qué y a qué altura de la ventana.
    suenan: Vec<(f32, Sonido, f32)>,
    /// Las chispas que faltan: cuándo y de qué casilla.
    chispas: Vec<(f32, usize)>,
}

/// Dónde está el tablero y cuánto mide cada casilla.
#[derive(Clone, Copy)]
pub(crate) struct Rejilla {
    pub x: f32,
    pub y: f32,
    pub lado: f32,
    pub ancho: usize,
}

impl Rejilla {
    pub fn caja(&self, i: usize) -> Caja {
        let (x, y) = ((i % self.ancho) as f32, (i / self.ancho) as f32);
        Caja::new(self.x + x * self.lado, self.y + y * self.lado, self.lado, self.lado)
    }
}

/// Cómo se ve una casilla en un momento dado.
#[derive(Clone, Copy, Default)]
pub(crate) struct Vista {
    /// Cuánto queda de la baldosa: 1 entera, 0 nada.
    pub vidrio: f32,
    /// Lo que se ve de la casilla abierta que tapa.
    pub suelo: f32,
    pub numero: u8,
    pub bandera: f32,
    pub duda: f32,
    /// La bandera estaba mal puesta.
    pub cruz: bool,
    pub mina: f32,
    pub pisada: bool,
    pub realce: f32,
}

fn suave(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Se pasa un poco y vuelve, como algo que se clava.
fn rebote(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.7 * x * x * x + 1.7 * x * x
}

fn dibujo(c: &mut Cuadro, cual: Dibujo, centro: (f32, f32), lado: f32, escala: f32, opaca: f32) {
    let lado = lado.round();
    c.cosas.push(Cosa::Texto(Texto {
        texto: cual.nombre().into(),
        cuerpo: lado,
        peso: Peso::Dibujo,
        en: (centro.0 - lado / 2.0, centro.1 - lado / 2.0),
        color: [1.0, 1.0, 1.0, opaca],
        escala,
    }));
}

/// Una casilla, en el tablero o en el menú de juegos.
pub(crate) fn pintar_casilla(c: &mut Cuadro, caja: Caja, tono: [f32; 3], v: Vista, opaca: f32) {
    let (lado, centro) = (caja.w, caja.centro());
    let medio = |parte: f32| (lado * parte / 2.0, lado * parte / 2.0);
    if v.suelo > 0.0 {
        // Debajo está la casilla abierta, clara. Encendida si es la que explica una pista, y roja si se ha pisado.
        let [r, g, b] = if v.pisada { [0.86, 0.10, 0.09] } else { tono };
        let rojo = if v.pisada { v.mina } else { 0.0 };
        c.pieza(Pieza {
            clase: Clase::Suelo,
            centro,
            medio: medio(0.95),
            radio: lado * 0.07,
            tinte: [r, g, b, rojo],
            realce: if v.numero > 0 { v.realce } else { 0.0 },
            opaca: v.suelo * opaca,
            ..BASE
        });
        if v.numero > 0 && v.mina == 0.0 {
            let ver = 1.0 - v.vidrio;
            let [r, g, b] = NUMEROS[v.numero as usize - 1];
            let cuerpo = lado * 0.72;
            let texto = v.numero.to_string();
            // Todas las cifras de la letra mediana ocupan lo mismo: 0,62 de su cuerpo.
            let en = (centro.0 - cuerpo * 0.31, centro.1 + cuerpo * 0.355);
            let color = [r, g, b, ver * opaca];
            c.cosas.push(Cosa::Texto(Texto { texto, cuerpo, peso: Peso::Fuerte, en, color, escala: 1.0 }));
        }
    }
    if v.mina > 0.0 {
        dibujo(c, Dibujo::Mina, centro, lado * 0.80, rebote(v.mina), (v.mina * 3.0).min(1.0) * opaca);
    }
    if v.vidrio > 0.0 {
        let (x, y) = medio(0.93 * (0.60 + 0.40 * v.vidrio));
        c.pieza(Pieza {
            clase: Clase::Vidrio,
            centro,
            medio: (x, y),
            radio: lado * 0.15,
            tinte: [tono[0], tono[1], tono[2], 1.0],
            realce: v.realce,
            opaca: v.vidrio * opaca,
            ..BASE
        });
    }
    if v.duda > 0.0 {
        let cuerpo = lado * 0.70;
        for (baja, color) in [(lado * 0.035, [0.0, 0.05, 0.20, 0.55]), (0.0, [1.0, 1.0, 1.0, 0.96])] {
            let en = (centro.0 - cuerpo * 0.25, centro.1 + cuerpo * 0.355 + baja);
            let color = [color[0], color[1], color[2], color[3] * v.duda * opaca];
            let texto = "?".to_owned();
            c.cosas.push(Cosa::Texto(Texto { texto, cuerpo, peso: Peso::Fuerte, en, color, escala: 1.0 }));
        }
    }
    if v.bandera > 0.0 {
        let baja = (1.0 - v.bandera.min(1.0)).powi(2) * lado * 0.35;
        let en = (centro.0, centro.1 - baja);
        dibujo(c, Dibujo::Bandera, en, lado * 0.74, 0.6 + 0.4 * rebote(v.bandera), (v.bandera * 3.0).min(1.0) * opaca);
        if v.cruz {
            let cuerpo = lado * 0.78;
            let en = (centro.0 - cuerpo * 0.625, centro.1 + cuerpo * 0.355);
            let color = [1.0, 0.95, 0.90, opaca];
            let texto = icono::CERRAR.to_string();
            c.cosas.push(Cosa::Texto(Texto { texto, cuerpo, peso: Peso::Fuerte, en, color, escala: 1.0 }));
        }
    }
}

impl Tablero {
    pub fn new(campo: Campo) -> Self {
        let baldosas = vec![Baldosa::default(); campo.len()];
        Tablero {
            campo,
            baldosas,
            ahora: 0.0,
            quieto: 0.0,
            con_bandera: false,
            pista: None,
            guino: None,
            apretada: None,
            suenan: Vec::new(),
            chispas: Vec::new(),
        }
    }

    fn ancho(&self) -> usize {
        self.campo.nivel.medidas().0
    }

    /// Enciende unas casillas y los números que las explican.
    pub fn ensenar(&mut self, d: Deduccion) {
        self.pista = Some((d, 0.0));
    }

    /// Cuántas casillas hay de una a otra, en línea recta.
    fn lejos(&self, i: usize, j: usize) -> f32 {
        let n = self.ancho();
        let (x, y) = ((i % n) as f32 - (j % n) as f32, (i / n) as f32 - (j / n) as f32);
        (x * x + y * y).sqrt()
    }

    /// Las baldosas llegan en diagonal. Las que ya estaban abiertas no se ven llegar.
    fn entrada(&mut self) {
        let (n, total) = (self.ancho(), self.campo.len());
        (self.ahora, self.quieto) = (0.0, 0.0);
        for i in 0..total {
            let paso = (i % n + i / n) as f32 / (n + total / n) as f32;
            let llega = 0.05 + paso * 0.55;
            let abierta = self.campo.casilla(i) == Casilla::Abierta;
            let bandera = (self.campo.casilla(i) == Casilla::Bandera).then_some(llega + 0.20);
            self.baldosas[i] = Baldosa { llega, bandera, abre: abierta.then_some(llega), ..Baldosa::default() };
            self.quieto = self.quieto.max(llega + 0.5);
        }
    }

    fn asentar(&mut self) {
        self.ahora = self.ahora.max(self.quieto);
        self.suenan.clear();
        self.chispas.clear();
    }

    fn vista(&self, i: usize) -> Vista {
        let (b, t) = (&self.baldosas[i], self.ahora);
        let va = |desde: Option<f32>, dura: f32| desde.map_or(0.0, |d| ((t - d) / dura).clamp(0.0, 1.0));
        let llega = suave((t - b.llega) / 0.22);
        let (abre, estalla) = (suave(va(b.abre, ABRE)), va(b.estalla, 0.30));
        // La ola del final: sube y baja al pasar.
        let ola = b.ola.map_or(0.0, |o| (-((t - o) / 0.16).powi(2)).exp());
        let (casilla, mina) = (self.campo.casilla(i), self.campo.mina(i));
        let perdido = self.campo.pisada().is_some();
        Vista {
            vidrio: llega * (1.0 - abre) * (1.0 - suave(estalla * 2.0)),
            suelo: llega * (abre * 3.0).max(estalla * 6.0).min(1.0),
            numero: if casilla == Casilla::Abierta && !mina { self.campo.minas_cerca(i) } else { 0 },
            bandera: va(b.bandera, CLAVA),
            duda: if casilla == Casilla::Duda && !self.campo.acabado() { llega } else { 0.0 },
            cruz: perdido && casilla == Casilla::Bandera && !mina,
            mina: estalla,
            pisada: self.campo.pisada() == Some(i),
            realce: (b.realce + ola * 0.9).min(1.0),
        }
    }

    /// Lo que se ha abierto cae del centro hacia fuera.
    fn caen(&mut self, abiertas: &[(usize, u32)], x: impl Fn(usize) -> f32) {
        let mut ultimo = None;
        for &(i, pasos) in abiertas {
            let cuando = self.ahora + pasos as f32 * 0.030;
            self.baldosas[i].abre = Some(cuando);
            self.baldosas[i].bandera = None;
            self.quieto = self.quieto.max(cuando + ABRE);
            if ultimo != Some(pasos) && pasos < 14 {
                ultimo = Some(pasos);
                self.suenan.push((cuando, Sonido::Vidrio(pasos as u8), x(i)));
            }
        }
    }

    /// Si el jugador puede hacer algo con esa casilla.
    fn sirve(&self, i: usize) -> bool {
        match self.campo.casilla(i) {
            Casilla::Abierta => !self.campo.por_abrir(i).is_empty(),
            _ => !self.campo.acabado(),
        }
    }
}

impl Escena {
    pub(crate) fn rejilla(&self, t: &Tablero) -> Rejilla {
        let (ancho, alto, _) = t.campo.nivel.medidas();
        let (arriba, abajo) = (self.cima + 1.8 * self.u, self.alto_de_mandos() - 1.5 * self.u);
        let cabe = ((self.tam.0 - 3.6 * self.u) / ancho as f32).min((abajo - arriba) / alto as f32);
        let lado = cabe.min(5.7 * self.u).floor().max(1.0);
        Rejilla {
            x: ((self.tam.0 - lado * ancho as f32) / 2.0).round(),
            y: ((arriba + abajo - lado * alto as f32) / 2.0).round(),
            lado,
            ancho,
        }
    }

    /// La casilla que hay en ese punto, si no la tapa nada.
    pub(crate) fn casilla_en(&self, p: (f32, f32)) -> Option<usize> {
        let t = self.minas.as_ref().filter(|_| self.fiesta.is_none() && self.orden_en(p).is_none())?;
        let r = self.rejilla(t);
        let (x, y) = ((p.0 - r.x) / r.lado, (p.1 - r.y) / r.lado);
        let i = y as usize * r.ancho + x as usize;
        (x >= 0.0 && y >= 0.0 && (x as usize) < r.ancho && i < t.campo.len()).then_some(i)
    }

    /// Si en ese punto hay una casilla que se pueda pulsar.
    pub(crate) fn casilla_viva(&self, p: (f32, f32)) -> bool {
        self.casilla_en(p).zip(self.minas.as_ref()).is_some_and(|(i, t)| t.sirve(i))
    }

    pub(crate) fn entrada_del_tablero(&mut self) {
        if let Some(t) = &mut self.minas {
            t.entrada();
        }
    }

    pub(crate) fn asentar_tablero(&mut self) {
        if let Some(t) = &mut self.minas {
            t.asentar();
        }
    }

    pub(crate) fn mover_tablero(&mut self, dt: f32) -> bool {
        let encima = self.casilla_en(self.raton).filter(|_| !self.capa_abierta);
        let con_guia = self.guia.is_some();
        let Some(t) = &mut self.minas else { return false };
        t.ahora += dt;
        let (ahora, acabado) = (t.ahora, t.campo.acabado());
        let mut movido = ahora < t.quieto;
        if t.pista.as_mut().is_some_and(|p| {
            p.1 += dt;
            p.1 > PISTA_DURA && !con_guia
        }) {
            t.pista = None;
        }
        if t.guino.as_mut().is_some_and(|g| {
            g.1 -= dt;
            g.1 <= 0.0
        }) {
            t.guino = None;
        }
        movido |= t.pista.is_some() || t.guino.is_some();
        // Con un número apretado se encienden las que se abrirían.
        let apretadas = t.apretada.filter(|a| Some(*a) == encima).map_or(Vec::new(), |a| match t.campo.casilla(a) {
            Casilla::Abierta => {
                let tapada = |v: &usize| matches!(t.campo.casilla(*v), Casilla::Cerrada | Casilla::Duda);
                t.campo.vecinas(a).filter(tapada).collect()
            }
            _ => vec![a],
        });
        for i in 0..t.baldosas.len() {
            let pista = t.pista.as_ref().map_or(0.0, |(d, lleva)| {
                let late = 0.5 + 0.5 * (lleva * 5.0).cos();
                match d.porque {
                    _ if d.casillas.contains(&i) => 0.55 + 0.45 * late,
                    Porque::Uno(a) | Porque::Cuenta(Some(a)) if a == i => 1.0,
                    Porque::Dos(a, b) if a == i || b == i => 1.0,
                    _ => 0.0,
                }
            });
            let meta: f32 = if acabado {
                0.0
            } else if apretadas.contains(&i) {
                0.55
            } else if encima == Some(i) && t.sirve(i) {
                0.26
            } else {
                0.0
            };
            let guino = if t.guino.as_ref().is_some_and(|g| g.0.contains(&i)) { 1.0 } else { 0.0 };
            let (b, meta) = (&mut t.baldosas[i], meta.max(pista).max(guino));
            if (b.realce - meta).abs() > 0.004 {
                b.realce = acerca(b.realce, meta, 18.0, dt);
                movido = true;
            }
        }
        let suenan: Vec<_> = t.suenan.extract_if(.., |s| s.0 <= ahora).collect();
        let chispas: Vec<_> = t.chispas.extract_if(.., |c| c.0 <= ahora).map(|c| c.1).collect();
        suenan.into_iter().for_each(|(_, sonido, x)| self.suena(sonido, x));
        if let Some(r) = self.minas.as_ref().map(|t| self.rejilla(t)) {
            for i in chispas {
                let (x, y) = r.caja(i).centro();
                self.ascuas(x, y, r.lado, 14);
            }
        }
        if acabado && !movido && self.fiesta.is_none() {
            self.acabar_el_tablero();
            return true;
        }
        movido
    }

    pub(crate) fn pintar_tablero(&self, c: &mut Cuadro) {
        let Some(t) = &self.minas else { return };
        let mut r = self.rejilla(t);
        let (ancho, alto, _) = t.campo.nivel.medidas();
        // Al pisar una mina tiembla todo un momento.
        if let Some(desde) = t.campo.pisada().and_then(|i| t.baldosas[i].estalla) {
            let lleva = t.ahora - desde;
            let fuerza = (1.0 - lleva / 0.45).clamp(0.0, 1.0).powi(2) * r.lado * 0.16;
            (r.x, r.y) = (r.x + (lleva * 71.0).sin() * fuerza, r.y + (lleva * 93.0).cos() * fuerza);
        }
        let losa = Caja::new(r.x, r.y, r.lado * ancho as f32, r.lado * alto as f32).crece(r.lado * 0.20);
        let (centro, medio) = (losa.centro(), (losa.w / 2.0, losa.h / 2.0));
        let ver = suave(t.ahora / 0.25);
        let sombra = Pieza { clase: Clase::Sombra, radio: 2.4 * self.u, tinte: [0.0, 0.0, 0.0, 0.62], ..BASE };
        c.pieza(Pieza { centro: (centro.0, centro.1 + 0.9 * self.u), medio, opaca: ver, ..sombra });
        let radio = r.lado * 0.34;
        c.pieza(Pieza { clase: Clase::Barra, centro, medio, radio, realce: 0.55, opaca: ver, ..BASE });
        let tono = self.ajustes.mesa().vidrio();
        for i in 0..t.campo.len() {
            pintar_casilla(c, r.caja(i), tono, t.vista(i), ver);
        }
    }

    pub(crate) fn aprieta_casilla(&mut self) {
        let en = self.casilla_en(self.raton);
        if let Some(t) = &mut self.minas {
            t.apretada = en;
        }
    }

    pub(crate) fn suelta_casilla(&mut self) {
        let en = self.casilla_en(self.raton);
        let Some(t) = &mut self.minas else { return };
        let Some(i) = t.apretada.take().filter(|a| Some(*a) == en) else { return };
        let (casilla, marca) = (t.campo.casilla(i), t.con_bandera && t.campo.inicio().is_some());
        if !self.casilla_guiada(i, marca) {
            return;
        }
        match casilla {
            Casilla::Abierta => self.abrir_alrededor(i),
            _ if marca => self.marcar(i),
            _ => self.abrir_casilla(i),
        }
    }

    pub(crate) fn suelta_la_casilla_apretada(&mut self) {
        if let Some(t) = &mut self.minas {
            t.apretada = None;
        }
    }

    /// El botón derecho: una bandera o, sobre un número, abrir lo que le queda.
    pub(crate) fn boton_derecho(&mut self) {
        let Some((i, t)) = self.casilla_en(self.raton).zip(self.minas.as_ref()) else { return };
        let casilla = t.campo.casilla(i);
        if !self.casilla_guiada(i, true) {
            return;
        }
        match casilla {
            Casilla::Abierta => self.abrir_alrededor(i),
            _ => self.marcar(i),
        }
    }

    fn x_de(&self) -> impl Fn(usize) -> f32 {
        let r = self.minas.as_ref().map(|t| self.rejilla(t));
        move |i| r.map_or(0.0, |r| r.caja(i).centro().0)
    }

    pub(crate) fn abrir_casilla(&mut self, i: usize) {
        let x = self.x_de();
        let Some(t) = &mut self.minas else { return };
        if t.campo.casilla(i) == Casilla::Bandera {
            return self.suena(Sonido::Fallo, x(i));
        }
        let abiertas = t.campo.abrir(i);
        self.tras_abrir(abiertas);
    }

    fn abrir_alrededor(&mut self, i: usize) {
        let Some(t) = &mut self.minas else { return };
        let abiertas = t.campo.abrir_alrededor(i);
        self.tras_abrir(abiertas);
    }

    fn tras_abrir(&mut self, abiertas: Vec<(usize, u32)>) {
        let x = self.x_de();
        let Some(t) = self.minas.as_mut().filter(|_| !abiertas.is_empty()) else { return };
        t.caen(&abiertas, &x);
        t.pista = None;
        let ahora = t.ahora;
        let desde = t.campo.pisada().unwrap_or(abiertas[0].0);
        if t.campo.pisada().is_some() {
            t.suenan.push((ahora, Sonido::Bum, x(desde)));
            let mut estallidos = 0;
            for i in (0..t.campo.len()).filter(|&i| t.campo.mina(i)) {
                let lejos = t.lejos(i, desde);
                let cuando = ahora + if i == desde { 0.0 } else { 0.30 + lejos * 0.045 };
                if t.campo.casilla(i) == Casilla::Bandera {
                    continue;
                }
                t.baldosas[i].estalla = Some(cuando);
                t.quieto = t.quieto.max(cuando + 0.7);
                t.chispas.push((cuando, i));
                if i != desde && estallidos < 12 {
                    estallidos += 1;
                    t.suenan.push((cuando, Sonido::Estallido, x(i)));
                }
            }
        } else if t.campo.ganado() {
            // Las minas que queden se marcan solas y una ola de luz recorre el tablero.
            for i in 0..t.campo.len() {
                let cuando = ahora + 0.15 + t.lejos(i, desde) * 0.035;
                t.baldosas[i].ola = Some(cuando);
                if t.campo.mina(i) && t.campo.casilla(i) != Casilla::Bandera {
                    t.baldosas[i].bandera = Some(cuando);
                }
                t.quieto = t.quieto.max(cuando + 0.5);
            }
        }
        self.jugado();
    }

    pub(crate) fn marcar(&mut self, i: usize) {
        let x = self.x_de();
        let dudas = self.ajustes.esta(Interruptor::Dudas) && self.guia.is_none();
        let Some(t) = &mut self.minas else { return };
        if !t.campo.marcar(i, dudas) {
            return;
        }
        let puesta = t.campo.casilla(i) == Casilla::Bandera;
        t.baldosas[i].bandera = puesta.then_some(t.ahora);
        t.quieto = t.quieto.max(t.ahora + CLAVA);
        t.pista = None;
        self.suena(if puesta { Sonido::Bandera } else { Sonido::Roce }, x(i));
        self.jugado();
    }

    /// Lo que pasa después de cualquier clic que cuente.
    fn jugado(&mut self) {
        (self.empezada, self.quieto, self.sin_guardar) = (true, 0.0, Some(0.0));
        (self.aviso, self.por_confirmar) = (None, None);
        self.casilla_hecha();
    }

    pub(crate) fn pista_de_minas(&mut self) {
        let Some(t) = &self.minas else { return };
        if t.campo.acabado() {
            return;
        }
        let Some(d) = t.campo.deducir() else {
            return self.avisar(match t.campo.inicio() {
                None => "Empieza por donde quieras: el primer clic siempre abre un claro",
                Some(_) => "Aquí no hay nada seguro: con tantas minas, toca arriesgar",
            });
        };
        let texto = explicar(&t.campo, &d);
        self.pistas += 1;
        if let Some(t) = &mut self.minas {
            t.pista = Some((d, 0.0));
        }
        self.avisar_con(texto, "Hazla", Orden::Hazla, PISTA_DURA);
        self.suena(Sonido::Pista, self.tam.0 / 2.0);
    }

    /// Un destello en los números que toca mirar. No dice si al lado hay mina: eso ya sería una pista.
    pub(crate) fn guinar(&mut self) {
        if let Some(t) = self.minas.as_mut().filter(|t| !t.campo.acabado()) {
            let numeros = match t.campo.deducir().map(|d| d.porque) {
                Some(Porque::Uno(a) | Porque::Cuenta(Some(a))) => vec![a],
                Some(Porque::Dos(a, b)) => vec![a, b],
                _ => Vec::new(),
            };
            t.guino = Some((numeros, DURA_EL_GUINO));
        } else if let Some(o) = &mut self.otro {
            o.guina();
        }
    }

    pub(crate) fn hacer_la_pista_de_minas(&mut self) {
        let Some((d, _)) = self.minas.as_mut().and_then(|t| t.pista.take()) else { return };
        for i in d.casillas {
            let de = |e: &Self| e.minas.as_ref().map(|t| t.campo.casilla(i));
            if d.minas {
                // Si tenía una interrogación, primero se quita.
                (0..2).for_each(|_| {
                    if de(self) != Some(Casilla::Bandera) {
                        self.marcar(i);
                    }
                });
                continue;
            }
            // Si tenía una bandera que sobraba, se quita antes.
            if de(self) == Some(Casilla::Bandera) {
                self.marcar(i);
            }
            if matches!(de(self), Some(Casilla::Cerrada | Casilla::Duda)) {
                self.abrir_casilla(i);
            }
        }
    }
}

/// Por qué se sabe lo que dice la pista. Lo que se nombra es lo que está encendido.
pub(crate) fn explicar(campo: &Campo, d: &Deduccion) -> String {
    let n = |i: usize| campo.minas_cerca(i);
    let varias = d.casillas.len() > 1;
    let sobra = !d.minas && d.casillas.iter().any(|&i| campo.casilla(i) == Casilla::Bandera);
    let que = match (d.minas, varias, sobra) {
        (true, false, _) => "Ahí hay una mina",
        (true, true, _) => "Ahí todo son minas",
        (false, _, true) => "Ahí sobra una bandera",
        (false, false, _) => "Esa se puede abrir",
        (false, true, _) => "Esas se pueden abrir",
    };
    let porque = match (d.porque, d.minas) {
        (Porque::Uno(i), true) => format!("al {} no le quedan más casillas", n(i)),
        (Porque::Uno(i), false) if n(i) == 1 => "el 1 ya tiene su mina".to_owned(),
        (Porque::Uno(i), false) => format!("el {0} ya tiene sus {0} minas", n(i)),
        (Porque::Dos(a, b), _) => {
            let (a, b) = (n(a).min(n(b)), n(a).max(n(b)));
            if a == b {
                format!("compara los dos {a} encendidos")
            } else {
                format!("compara el {a} y el {b} encendidos")
            }
        }
        (Porque::Cuenta(None), true) => "quedan tantas casillas como minas".to_owned(),
        (Porque::Cuenta(None), false) => "ya están todas las minas".to_owned(),
        (Porque::Cuenta(Some(i)), _) => format!("cuenta las minas que quedan y mira el {} encendido", n(i)),
    };
    format!("{que}: {porque}")
}
