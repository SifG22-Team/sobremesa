//! Corazones y Picas en pantalla: las cuatro manos, la baza en medio y lo que se dice de cada uno.
//! Las reglas y los rivales están en `nucleo::bazas`.

use crate::aparte::{Aparte, Efecto, Fin, Leccion, Ventana, DURA_EL_GUINO, DURA_LA_PISTA};
use crate::arte::{Dibujo, Peso};
use crate::cuadro::{Caja, Clase, Cosa, Cuadro, Pieza, Texto, BASE};
use crate::escena::{acerca, Orden, Sonido};
use crate::guia::Idea;
use crate::interfaz::{con, cuantas, miles, Dato, Pluma, BLANCO, MARFIL, ORO};
use crate::juego::{modo_de_bazas, Juego};
use crate::pistas::mayuscula;
use nucleo::baraja::{baraja, Carta, Palo};
use nucleo::bazas::{rango, Accion, Bazas, Clase as Cual, Fase, Motivo};

/// Quién se sienta en cada sitio: el jugador, a su izquierda, enfrente y a su derecha.
pub(crate) const NOMBRES: [&str; 4] = ["Tú", "Vera", "Hugo", "Nora"];
/// Cuántas veces se imagina cada rival el resto de la mano antes de jugar, y cuántas quien da los consejos.
const TRANQUILOS: usize = 3;
pub(crate) const LISTOS: usize = 200;
pub(crate) const CONSEJO: usize = 90;
/// A cuántos puntos se acaba.
const META_DE_CORAZONES: i32 = 100;
const META_DE_PICAS: i32 = 300;

/// Los botones de la mesa. Los de las apuestas van detrás, del 0 al 13.
pub(crate) const PASAR: u8 = 0;
pub(crate) const OTRA_MANO: u8 = 1;
pub(crate) const APUESTAS: u8 = 10;

const NARANJA: [f32; 3] = [1.0, 0.66, 0.44];

/// Cómo se ve una carta: su centro, adónde va, lo inclinada que está y lo grande que es.
#[derive(Clone, Copy)]
struct Naipe {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    a: (f32, f32),
    giro: f32,
    a_giro: f32,
    escala: f32,
    a_escala: f32,
    boca_arriba: bool,
    /// 0 de espaldas, 1 de cara.
    cara: f32,
    espera: f32,
    capa: u32,
    opaca: f32,
    a_opaca: f32,
    realce: f32,
    apagada: f32,
    tiembla: f32,
    suena: Option<Sonido>,
}

const NAIPE: Naipe = Naipe {
    x: 0.0,
    y: 0.0,
    vx: 0.0,
    vy: 0.0,
    a: (0.0, 0.0),
    giro: 0.0,
    a_giro: 0.0,
    escala: 1.0,
    a_escala: 1.0,
    boca_arriba: false,
    cara: 0.0,
    espera: 0.0,
    capa: 0,
    opaca: 1.0,
    a_opaca: 1.0,
    realce: 0.0,
    apagada: 0.0,
    tiembla: 0.0,
    suena: None,
};

pub(crate) struct MesaDeBazas {
    pub b: Bazas,
    listos: bool,
    /// Una por carta, según su dibujo.
    naipes: Vec<Naipe>,
    /// Lo que falta para que juegue el siguiente.
    espera: f32,
    /// Lo que le queda a la vista a la baza que se acaba de completar.
    recoge: f32,
    /// Las que se han elegido para pasar, y lo que siguen encendidas las que han llegado.
    elegidas: Vec<Carta>,
    recien: f32,
    apretada: Option<Carta>,
    /// Cuántas de las que van a pasar ha apartado ya cada uno de los demás.
    apartadas: [usize; 4],
    /// Lo que hace que se ha podido empezar a salir con corazones, o con picas.
    abiertos: f32,
    pista: Option<(Accion, f32)>,
    /// Una carta que se enciende un momento si el jugador lleva un rato parado.
    guino: Option<(Carta, f32)>,
    /// La guía solo deja hacer lo que pide.
    guiada: bool,
    t: f32,
}

/// Un velo oscuro detrás de lo que se escribe en la mesa, para que se lea sobre cualquier paño.
fn sombra_de_letras(caja: Caja, cuerpo: f32, p: &mut Pluma) {
    let radio = cuerpo * 0.75;
    let caja = Caja { y: caja.y + cuerpo * 0.08, ..caja };
    p.pieza(caja, Pieza { clase: Clase::Sombra, tinte: [0.0, 0.0, 0.0, 0.62], radio, ..BASE });
}

fn dibujar(p: &mut Pluma, cual: Dibujo, caja: Caja, escala: f32, opaca: f32) {
    let lado = caja.w.round();
    let (x, y) = caja.centro();
    p.c.cosas.push(Cosa::Texto(Texto {
        texto: cual.nombre().into(),
        cuerpo: lado,
        peso: Peso::Dibujo,
        en: (x - lado / 2.0, y - lado / 2.0),
        color: [1.0, 1.0, 1.0, opaca],
        escala,
    }));
}

/// Dónde va cada cosa, con la mesa encogida si no hay alto para todo.
struct Plano {
    u: f32,
    cx: f32,
    /// El centro de la baza.
    cy: f32,
    norte: f32,
    placas: [(f32, f32); 4],
    lados: [f32; 2],
    mano: f32,
    grande: (f32, f32),
}

/// Lo que miden las cartas de los demás y las de la baza, comparadas con las de la mano.
const DE_ELLOS: f32 = 0.58;
const DE_LA_BAZA: f32 = 0.82;
/// Las que se ha llevado cada uno, boca abajo en un montón.
const GANADAS: f32 = 0.42;
/// Segundos que dura la celebración al abrirse los corazones.
const SE_ABREN: f32 = 0.9;

fn plano(v: &Ventana) -> Plano {
    let u = v.u * ((v.abajo - v.cima) / v.u / 56.0).min(1.0);
    let alto = (v.abajo - v.cima) / u;
    let (cx, y) = (v.tam.0 / 2.0, |n: f32| v.cima + n * u);
    let grande = (v.m.ancho * u, v.m.alto * u);
    // Si falta alto, las de enfrente se meten un poco debajo de la barra.
    let sube = (61.0 - alto).max(0.0);
    let sobra = (alto - 61.0).max(0.0);
    let norte = y(1.0 + v.m.alto * DE_ELLOS / 2.0 - sube + sobra * 0.10);
    let mano = y(alto - 1.5 - v.m.alto / 2.0 - sobra * 0.06);
    let (de_hugo, mia) = (norte + 6.9 * u, mano - 12.1 * u);
    let cy = (de_hugo + mia) / 2.0;
    let izquierda = (cx - 50.0 * v.u).max(0.0);
    let lado = 7.4 * u;
    let (oeste, este) = (izquierda + lado, v.tam.0 - izquierda - lado);
    let bajas = cy + 13.5 * u;
    Plano {
        u,
        cx,
        cy,
        norte,
        placas: [(cx, mia), (oeste, bajas), (cx, de_hugo), (este, bajas)],
        lados: [oeste, este],
        mano,
        grande,
    }
}

impl Plano {
    /// Dónde va la carta `k` de las `n` que tiene en la mano quien está en ese sitio.
    fn en_mano(&self, j: usize, k: usize, n: usize) -> ((f32, f32), f32) {
        let u = self.u;
        let lejos = k as f32 - (n as f32 - 1.0) / 2.0;
        match j {
            // Las propias, un poco en abanico.
            0 => ((self.cx + lejos * 6.1 * u, self.mano + lejos * lejos * 0.028 * u), lejos * 0.0105),
            2 => ((self.cx + lejos * 2.1 * u, self.norte), 0.0),
            _ => {
                let giro = if j == 1 { 1.0 } else { -1.0 } * std::f32::consts::FRAC_PI_2;
                ((self.lados[j / 2], self.cy + lejos * 1.35 * u), giro)
            }
        }
    }

    /// El montón de las bazas que ha ganado cada uno: dónde cae la baza `i` de las `n` que lleva, y su giro.
    fn monton(&self, j: usize, i: usize, n: usize) -> ((f32, f32), f32) {
        let u = self.u;
        let (x, y) = match j {
            0 => (self.cx + 17.5 * u, self.placas[0].1 - 1.0 * u),
            1 => (self.lados[0] + 9.6 * u, self.cy - 9.6 * u),
            2 => (self.cx + 20.0 * u, self.norte),
            _ => (self.lados[1] - 9.6 * u, self.cy - 9.6 * u),
        };
        let paso = (7.0 / (n as f32 - 1.0).max(1.0)).min(1.25) * if j == 3 { -u } else { u };
        // Nadie las deja bien alineadas.
        let torcida = ((i * 7 + j * 5) % 9) as f32 / 4.0 - 1.0;
        ((x + paso * i as f32, y + torcida * 0.22 * u), torcida * 0.07)
    }

    /// Si ya se puede salir con corazones: el dibujo, y lo que se dice al lado.
    fn candado(&self) -> (Caja, f32) {
        let (u, y) = (self.u, self.placas[0].1);
        (Caja::new(self.cx - 34.0 * u, y - 2.2 * u, 4.4 * u, 4.4 * u), self.cx - 28.8 * u)
    }

    /// La flecha que dice a quién se pasan las cartas, y que las pasa.
    fn flecha(&self) -> Caja {
        let lado = 11.0 * self.u;
        Caja::new(self.cx - lado / 2.0, self.cy - lado / 2.0 - 1.4 * self.u, lado, lado)
    }

    /// La caja con los puntos de las dos parejas, y el tamaño de sus letras.
    fn parejas(&self, v: &Ventana) -> (Caja, f32) {
        let cuerpo = (1.34 * self.u).clamp(10.5 * v.escala, 20.0 * v.escala);
        let x = (self.cx - 50.0 * v.u).max(0.0) + 1.6 * self.u;
        (Caja::new(x, v.cima + 1.5 * self.u, cuerpo * 12.6, cuerpo * 3.8), cuerpo)
    }

    fn en_la_baza(&self, j: usize) -> (f32, f32) {
        let u = self.u;
        let (x, y) = [(0.0, 4.3), (-7.0, 0.0), (0.0, -4.3), (7.0, 0.0)][j];
        (self.cx + x * u, self.cy + y * u)
    }
}

fn clase_de(juego: Juego) -> Option<(Cual, i32)> {
    match juego {
        Juego::Corazones => Some((Cual::Corazones, META_DE_CORAZONES)),
        Juego::Picas => Some((Cual::Picas, META_DE_PICAS)),
        _ => None,
    }
}

fn bazas(n: i32) -> String {
    cuantas(n as i64, "baza", "bazas")
}

/// «el 4 de tréboles, la reina de picas y el as de corazones»
fn seguidas(cartas: &[Carta]) -> String {
    let nombres: Vec<String> = cartas.iter().map(|c| c.nombre()).collect();
    match &nombres[..] {
        [] => String::new(),
        [una] => una.clone(),
        [antes @ .., ultima] => format!("{} y {ultima}", antes.join(", ")),
    }
}

impl MesaDeBazas {
    pub fn con(b: Bazas, listos: bool) -> Self {
        MesaDeBazas {
            b,
            listos,
            naipes: vec![NAIPE; 52],
            espera: 0.0,
            recoge: 0.0,
            elegidas: Vec::new(),
            recien: 0.0,
            apretada: None,
            apartadas: [0; 4],
            abiertos: SE_ABREN,
            pista: None,
            guino: None,
            guiada: false,
            t: 0.0,
        }
    }

    pub fn nueva(juego: Juego, numero: u64, listos: bool) -> Option<Self> {
        let (clase, meta) = clase_de(juego)?;
        Some(Self::con(Bazas::new(numero, clase, meta), listos))
    }

    pub fn leida(juego: Juego, texto: &str) -> Option<Self> {
        let (clase, meta) = clase_de(juego)?;
        let (rivales, texto) = texto.split_once(' ')?;
        let b = Bazas::leido(texto).filter(|b| b.clase == clase && b.meta == meta && b.empezada() && !b.acabada())?;
        Some(Self::con(b, rivales == "listos"))
    }

    /// Una sola mano, con rivales que no aprietan.
    pub fn de_guia(juego: Juego, numero: u64) -> Option<Self> {
        let (clase, _) = clase_de(juego)?;
        let mut mesa = Self::con(Bazas::new(numero, clase, 1), false);
        mesa.guiada = true;
        Some(mesa)
    }

    fn corazones(&self) -> bool {
        self.b.clase == Cual::Corazones
    }

    fn ensayos(&self) -> usize {
        if self.listos {
            LISTOS
        } else {
            TRANQUILOS
        }
    }

    /// Si se está esperando al jugador y ya ha acabado lo anterior.
    fn me_toca(&self) -> bool {
        self.b.turno() == Some(0) && self.recoge <= 0.0 && self.espera <= 0.0
    }

    /// Si se enseñan las cuentas de la mano.
    fn en_cuentas(&self) -> bool {
        self.b.fase() == Fase::Recuento && self.recoge <= 0.0 && self.espera <= 0.0
    }

    /// Manda cada carta a su sitio.
    fn colocar(&mut self, v: &Ventana) {
        let p = plano(v);
        let pasando = matches!(self.b.fase(), Fase::Pase(_));
        let pon = |n: &mut Naipe, a: (f32, f32), giro: f32, escala: f32, boca_arriba: bool, capa: u32| {
            (n.a, n.a_giro, n.a_escala, n.boca_arriba, n.capa, n.a_opaca) = (a, giro, escala, boca_arriba, capa, 1.0);
        };
        for j in 0..4 {
            let mano = self.b.mano(j);
            for (k, c) in mano.iter().enumerate() {
                let (mut a, giro) = p.en_mano(j, k, mano.len());
                let asoma = if j == 0 {
                    self.elegidas.contains(c)
                } else {
                    pasando && self.huecos_apartados(j)[..self.apartadas[j]].contains(&k)
                };
                if asoma {
                    // Hacia el centro de la mesa.
                    let (x, y) = [(0.0, -2.0), (2.6, 0.0), (0.0, 2.6), (-2.6, 0.0)][j];
                    a = (a.0 + x * p.u, a.1 + y * p.u);
                }
                let escala = if j == 0 { 1.0 } else { DE_ELLOS };
                pon(&mut self.naipes[c.cara()], a, giro, escala, j == 0, k as u32);
            }
            // Las ya ganadas, boca abajo en el montón de quien se las ha llevado.
            let ganadas = self.b.ganadas(j);
            for (i, c) in ganadas.iter().enumerate() {
                let (a, giro) = p.monton(j, i / 4, ganadas.len() / 4);
                pon(&mut self.naipes[c.cara()], a, giro, GANADAS, false, i as u32);
            }
        }
        let (en_medio, sale) = self.b.en_medio();
        let a_la_vista = self.b.ultima().filter(|_| self.recoge > 0.0);
        let (cartas, sale) = a_la_vista.map_or((en_medio, sale), |b| (&b.cartas[..], b.sale));
        for (i, c) in cartas.iter().enumerate() {
            let j = (sale + i) % 4;
            // Cada una cae un poco a su manera.
            let suelta = |n: usize| (c.cara() * n % 11) as f32 / 5.0 - 1.0;
            let (x, y) = p.en_la_baza(j);
            let a = (x + suelta(17) * 0.45 * p.u, y + suelta(23) * 0.35 * p.u);
            pon(&mut self.naipes[c.cara()], a, suelta(37) * 0.085, DE_LA_BAZA, true, 100 + i as u32);
        }
    }

    /// Hace lo que sea, del jugador o de otro, y deja que se vea.
    fn hace(&mut self, accion: Accion, v: &Ventana, efectos: &mut Vec<Efecto>) {
        let turno = self.b.turno();
        let bazas = |b: &Bazas| (0..4).map(|j| b.bazas(j) as usize).sum::<usize>() + 13 * b.manos_jugadas();
        let (antes, cerrados) = (bazas(&self.b), !self.b.rotos());
        if !self.b.hacer(accion) {
            return;
        }
        (self.pista, self.guino) = (None, None);
        self.espera = 0.0;
        match accion {
            Accion::Jugar(c) => {
                self.naipes[c.cara()].suena = Some(Sonido::Carta);
                if cerrados && self.b.rotos() {
                    self.abiertos = 0.0;
                    let (caja, _) = plano(v).candado();
                    efectos.extend([Efecto::Suena(Sonido::Palo, caja.x), Efecto::Brilla(caja)]);
                }
                if bazas(&self.b) > antes {
                    self.recoge = if v.con_guia { 2.6 } else { 1.05 };
                } else {
                    self.espera = if v.con_guia { 0.62 } else { 0.42 };
                }
            }
            Accion::Pasar(_) => {
                let manos: Vec<Vec<Carta>> = (0..4).map(|j| self.b.mano(j).to_vec()).collect();
                while matches!(self.b.fase(), Fase::Pase(_)) {
                    let Some(otra) = self.b.pensar(0) else { break };
                    self.b.hacer(otra);
                }
                self.sale_de_lo_apartado(&manos);
                self.elegidas.clear();
                (self.recien, self.espera) = (2.6, 1.5);
                efectos.push(Efecto::Suena(Sonido::Roce, v.tam.0 / 2.0));
            }
            Accion::Apostar(_) => {
                self.espera = 0.55;
                if let Some(j) = turno.filter(|j| *j > 0) {
                    efectos.push(Efecto::Suena(Sonido::Clic, plano(v).placas[j].0));
                }
            }
            Accion::OtraMano => {}
        }
        if turno == Some(0) || turno.is_none() {
            efectos.push(Efecto::Jugado);
        }
        if accion == Accion::OtraMano {
            return self.entrada(v);
        }
        self.colocar(v);
        efectos.push(Efecto::Turno);
    }

    /// De qué sitios de su mano aparta cada uno las tres que va a pasar. No son las de verdad, para no dar pistas.
    fn huecos_apartados(&self, j: usize) -> [usize; 3] {
        let n = self.b.numero as usize % 97 + self.b.manos_jugadas() * 5 + j * 11;
        let (a, b) = (n % 4, 4 + n / 3 % 4);
        [a, b, 9 + n / 7 % 4]
    }

    /// Las que pasan los demás salen de las que tenían apartadas: por detrás son todas iguales.
    fn sale_de_lo_apartado(&mut self, manos: &[Vec<Carta>]) {
        for (j, mano) in manos.iter().enumerate().skip(1) {
            let pasadas = mano.iter().filter(|c| !self.b.mano(j).contains(c));
            let huecos = self.huecos_apartados(j);
            for (c, k) in pasadas.zip(huecos) {
                let (a, b) = (c.cara(), mano[k].cara());
                let (uno, otro) = (self.naipes[a], self.naipes[b]);
                (self.naipes[a].x, self.naipes[a].y) = (otro.x, otro.y);
                (self.naipes[b].x, self.naipes[b].y) = (uno.x, uno.y);
            }
        }
        self.apartadas = [0; 4];
    }

    /// Mientras el jugador elige, los demás van apartando las suyas.
    fn apartar(&mut self, v: &Ventana, efectos: &mut Vec<Efecto>) {
        if !matches!(self.b.fase(), Fase::Pase(_)) || self.espera > 0.0 {
            return;
        }
        let toca = |j: usize| ((self.t - 1.9 - j as f32 * 0.33) / 0.42).clamp(0.0, 3.0) as usize;
        let ahora = [0, toca(1), toca(2), toca(3)];
        if ahora != self.apartadas {
            self.apartadas = ahora;
            self.colocar(v);
            efectos.push(Efecto::Suena(Sonido::Roce, v.tam.0 / 2.0));
        }
    }

    /// Algo que intenta el jugador. Con la guía, solo vale lo que se ha pedido.
    fn intenta(&mut self, accion: Accion, v: &Ventana, efectos: &mut Vec<Efecto>) {
        let pedida = self.pista.map(|p| p.0).filter(|_| self.guiada);
        if pedida.is_none_or(|p| p == accion) {
            return self.hace(accion, v, efectos);
        }
        if let Accion::Jugar(c) = accion {
            self.niega(c, v, efectos);
        }
        efectos.push(Efecto::Avisa("También se puede, pero ahora prueba con lo que está encendido".into()));
    }

    fn niega(&mut self, c: Carta, v: &Ventana, efectos: &mut Vec<Efecto>) {
        self.naipes[c.cara()].tiembla = 0.32;
        if !v.con_guia {
            efectos.push(Efecto::Suena(Sonido::Fallo, self.naipes[c.cara()].x));
        }
    }

    /// Por qué no se puede jugar una carta.
    fn por_que_no(&self, c: Carta) -> String {
        let (baza, _) = self.b.en_medio();
        let mano = self.b.mano(0);
        let primera = self.b.ultima().is_none();
        match baza.first() {
            Some(p) if c.palo() != p.palo() && mano.iter().any(|m| m.palo() == p.palo()) => {
                format!("Hay que seguir el palo: se ha salido de {} y tienes", p.palo().nombre())
            }
            None if primera && self.corazones() => "La primera baza se abre siempre con el 2 de tréboles".into(),
            None if self.corazones() => {
                "Los corazones aún están cerrados: hay que esperar a que alguien suelte uno por no tener del palo"
                    .into()
            }
            None => "Las picas aún están cerradas: hay que esperar a que alguien falle con una".into(),
            _ => "En la primera baza no se pueden echar puntos".into(),
        }
    }

    /// La carta propia que hay en ese punto. Se cuenta con lo inclinada que está.
    fn carta_en(&self, p: (f32, f32), v: &Ventana) -> Option<Carta> {
        let (w, h) = plano(v).grande;
        let mano = self.b.mano(0);
        let dentro = |c: &&Carta| {
            let n = &self.naipes[c.cara()];
            let (s, k) = n.a_giro.sin_cos();
            let (dx, dy) = (p.0 - n.a.0, p.1 - n.a.1);
            let (x, y) = (dx * k + dy * s, dy * k - dx * s);
            // Por abajo llega hasta el borde, para que al levantarse no se escape del ratón.
            x.abs() <= w / 2.0 && y >= -h / 2.0 && y <= h / 2.0 + 2.0 * v.u
        };
        mano.iter().rev().find(dentro).copied()
    }

    /// Si tocar esa carta ahora sirve de algo.
    fn sirve(&self, c: Carta) -> bool {
        self.me_toca()
            && match self.b.fase() {
                Fase::Pase(_) => true,
                Fase::Juego => self.b.validas().contains(&c),
                _ => false,
            }
    }

    fn encendidas(&self) -> Vec<Carta> {
        let mut v = match self.pista {
            Some((Accion::Jugar(c), _)) => vec![c],
            Some((Accion::Pasar(tres), _)) => tres.iter().copied().filter(|c| !self.elegidas.contains(c)).collect(),
            _ => Vec::new(),
        };
        if self.recien > 0.0 {
            v.extend(self.b.recibidas(0).into_iter().flatten());
        }
        // Al acabar la baza, la que se la lleva.
        if let Some(b) = self.b.ultima().filter(|_| self.recoge > 0.0) {
            v.push(b.cartas[(b.gana + 4 - b.sale) % 4]);
        }
        v.extend(self.guino.map(|g| g.0));
        v
    }

    fn mover_naipes(&mut self, v: &Ventana, dt: f32, efectos: &mut Vec<Efecto>) -> bool {
        let p = plano(v);
        let encima = v.raton.and_then(|r| self.carta_en(r, v)).filter(|c| self.sirve(*c));
        let encendidas = self.encendidas();
        let validas = (self.me_toca() && self.b.fase() == Fase::Juego).then(|| self.b.validas());
        let late = self.pista.map_or(1.0, |(_, t)| 0.72 + 0.28 * (t * 5.0).cos());
        let mut movido = false;
        for c in baraja() {
            let mia = self.b.mano(0).contains(&c);
            let n = &mut self.naipes[c.cara()];
            if n.tiembla > 0.0 {
                n.tiembla -= dt;
                movido = true;
            }
            if n.espera > 0.0 {
                n.espera -= dt;
                movido = true;
                continue;
            }
            let (senalada, encendida) = (encima == Some(c), encendidas.contains(&c));
            let realce = if encendida {
                late
            } else if senalada {
                0.42
            } else {
                0.0
            };
            let apagada = f32::from(mia && validas.as_ref().is_some_and(|v| !v.contains(&c)));
            for (valor, meta, ritmo) in
                [(&mut n.realce, realce, 14.0), (&mut n.apagada, apagada, 12.0), (&mut n.opaca, n.a_opaca, 9.0)]
            {
                if (*valor - meta).abs() > 0.004 {
                    *valor = acerca(*valor, meta, ritmo, dt);
                    movido = true;
                }
            }
            let alza = if mia && (senalada || encendida) { 1.35 * p.u } else { 0.0 };
            let a = (n.a.0, n.a.1 - alza);
            let (k, freno) = (300.0f32, 2.0 * 300.0f32.sqrt() * 0.90);
            for _ in 0..3 {
                let h = dt / 3.0;
                n.vx += ((a.0 - n.x) * k - n.vx * freno) * h;
                n.vy += ((a.1 - n.y) * k - n.vy * freno) * h;
                (n.x, n.y) = (n.x + n.vx * h, n.y + n.vy * h);
            }
            n.giro = acerca(n.giro, n.a_giro, 13.0, dt);
            n.escala = acerca(n.escala, n.a_escala, 13.0, dt);
            let boca = f32::from(n.boca_arriba);
            n.cara += (boca - n.cara).clamp(-dt / 0.22, dt / 0.22);
            let lejos = (a.0 - n.x).abs() + (a.1 - n.y).abs();
            if lejos < 2.0 * p.u {
                efectos.extend(n.suena.take().map(|s| Efecto::Suena(s, n.a.0)));
            }
            let quieta = lejos < 0.4 && n.vx.abs() + n.vy.abs() < 6.0;
            let igual = (n.giro - n.a_giro).abs() < 0.002 && (n.escala - n.a_escala).abs() < 0.002;
            if quieta && igual && n.cara == boca {
                (n.x, n.y, n.vx, n.vy, n.giro, n.escala) = (a.0, a.1, 0.0, 0.0, n.a_giro, n.a_escala);
            } else {
                movido = true;
            }
        }
        movido
    }

    /// Lo que se aconseja y por qué, en dos frases.
    fn consejo_escrito(&self, accion: Accion, motivo: Motivo) -> (String, String) {
        let (baza, _) = self.b.en_medio();
        let sale = baza.first().map(|c| c.palo());
        let palo = sale.map_or("", Palo::nombre);
        let que = match accion {
            Accion::Pasar(tres) => format!("pasa {}", seguidas(&tres)),
            Accion::Apostar(0) => "no pidas ninguna baza".into(),
            Accion::Apostar(n) => format!("pide {}", bazas(n as i32)),
            Accion::Jugar(c) if sale.is_none() => format!("sal con {}", c.nombre()),
            Accion::Jugar(c) if sale != Some(c.palo()) && self.corazones() => format!("suelta {}", c.nombre()),
            Accion::Jugar(c) => format!("juega {}", c.nombre()),
            Accion::OtraMano => "reparte otra mano".into(),
        };
        let puntos = baza.iter().any(|c| c.palo() == Palo::Corazones || *c == Carta::new(12, Palo::Picas));
        let por_debajo = || {
            let gana = baza.iter().filter(|c| Some(c.palo()) == sale).map(|c| rango(*c)).max().unwrap_or(0);
            self.b.validas().iter().any(|c| rango(*c) < gana)
        };
        let porque = match motivo {
            Motivo::Unica => "es la única que puedes jugar".into(),
            Motivo::PrimeraBaza => "en la primera baza no caen puntos, así que llevártela no te cuesta nada".into(),
            Motivo::SalirBaja if self.corazones() => "es baja, así que lo normal es que se la lleve otro".into(),
            Motivo::SalirBaja => "es baja, y así guardas las buenas para después".into(),
            Motivo::SalirAlta => "es un buen momento para quitártela de encima".into(),
            Motivo::BuscarLaReina => "saliendo de picas bajas, quien tenga la reina acabará soltándola".into(),
            Motivo::PorDebajo(c) => format!("queda por debajo de {}, así que no te la llevas", c.nombre_sin_palo())
                .replace("de el ", "del "),
            Motivo::Aprovechar if !puntos => "no hay puntos en la mesa, así que llevártela no te cuesta nada".into(),
            Motivo::Aprovechar if !por_debajo() => "no tienes ninguna más baja que las de la mesa".into(),
            Motivo::Aprovechar => "te llevas poco ahora para no llevarte más después".into(),
            Motivo::SoltarReina => "son trece puntos, y se los lleva otro".into(),
            Motivo::SoltarCorazon => format!("como no tienes {palo}, el punto se lo lleva otro"),
            Motivo::SoltarAlta => format!("como no tienes {palo}, aprovecha para quitarte una que estorba"),
            Motivo::SalirSegura => "ya no queda ninguna más alta de ese palo".into(),
            Motivo::SalirPica => "saliendo de picas les quitas las suyas a los demás".into(),
            Motivo::Ganar => "supera lo que hay en la mesa".into(),
            Motivo::Fallar => format!("no tienes {palo}, y una pica gana a cualquier otro palo"),
            Motivo::DeLaPareja(c) => {
                format!("{} ya va ganando con {}: guarda las buenas", NOMBRES[2], c.nombre_sin_palo())
            }
            Motivo::Perder => "no te conviene ganarla, así que gasta la que menos vale".into(),
            Motivo::NoQuiero => "no has pedido ninguna baza, y con esa no te la llevas".into(),
            Motivo::YaEsta => "ya tenéis las bazas que pedisteis, y las de más acaban costando".into(),
            Motivo::Cuenta => self.cuentas_de_la_apuesta(),
            Motivo::Pase => "son las que más puntos te pueden costar".into(),
        };
        (que, porque)
    }

    /// Lo que hay en la mano para ganar bazas.
    fn cuentas_de_la_apuesta(&self) -> String {
        let mano = self.b.mano(0);
        let picas = mano.iter().filter(|c| c.palo() == Palo::Picas).count() as i64;
        let altas = mano.iter().filter(|c| c.palo() != Palo::Picas && rango(**c) >= 13).count() as i64;
        let altas = match altas {
            0 => "ningún as ni rey fuera de las picas".to_owned(),
            n => format!("{} fuera de las picas", cuantas(n, "as o rey", "ases y reyes")),
        };
        format!("tienes {} y {altas}", cuantas(picas, "pica", "picas"))
    }

    fn idea(motivo: Motivo) -> Idea {
        match motivo {
            Motivo::Pase => Idea::Pase,
            Motivo::Cuenta => Idea::Apuesta,
            Motivo::PrimeraBaza => Idea::PrimeraBaza,
            Motivo::PorDebajo(_) => Idea::PorDebajo,
            Motivo::SalirBaja | Motivo::SalirAlta | Motivo::BuscarLaReina | Motivo::SalirSegura | Motivo::SalirPica => {
                Idea::Salir
            }
            Motivo::SoltarReina | Motivo::SoltarCorazon | Motivo::SoltarAlta => Idea::Soltar,
            Motivo::Ganar => Idea::Ganar,
            Motivo::Fallar => Idea::Fallar,
            Motivo::DeLaPareja(_) => Idea::Pareja,
            Motivo::Aprovechar | Motivo::Perder | Motivo::NoQuiero | Motivo::YaEsta | Motivo::Unica => Idea::Otra,
        }
    }

    /// La explicación larga, la primera vez que sale algo.
    fn leccion_de(&self, idea: Idea, porque: &str) -> String {
        let porque = mayuscula(porque);
        let palo = self.b.en_medio().0.first().map_or("", |c| c.palo().nombre());
        match idea {
            Idea::Pase => format!("Antes de empezar se pasan tres cartas a quien tienes a la izquierda. Te conviene dar las más peligrosas: {}. Púlsalas y dale a la flecha.", porque.to_lowercase()),
            Idea::PrimeraBaza => format!("Se ha salido de {palo} y hay que seguir el palo siempre que se pueda. {porque}."),
            Idea::PorDebajo => format!("Se la lleva la más alta del palo con el que se sale, {palo}. {porque}."),
            Idea::Salir if self.corazones() => format!("Te has llevado la última, así que ahora empiezas tú, con la que quieras. {porque}."),
            Idea::Salir => format!("Ahora empiezas tú, y los demás tendrán que seguir tu palo. {porque}."),
            Idea::Soltar => format!("Si no tienes del palo que se ha salido, puedes tirar lo que quieras: es el mejor momento para librarte de lo malo. {porque}."),
            Idea::Apuesta => format!("Cada uno dice cuántas bazas cree que va a ganar, y lo tuyo se suma a lo de {}. Ahora mismo {}.", NOMBRES[2], porque.to_lowercase()),
            Idea::Ganar => format!("Hay que seguir el palo, y gana la más alta. {porque}, y así sumas una de las que has pedido."),
            Idea::Fallar => format!("Las picas mandan. {porque}, por alta que sea."),
            Idea::Pareja => format!("{}. Las bazas de los dos se suman, así que no hace falta pisarle.", porque),
            _ => format!("{porque}."),
        }
    }

    /// Quién se ha llevado la última baza, con qué y qué había en ella.
    fn baza_contada(&self) -> Option<(String, String)> {
        let b = self.b.ultima()?;
        let titulo =
            if b.gana == 0 { "Te la llevas tú".to_owned() } else { format!("Se la lleva {}", NOMBRES[b.gana]) };
        let suya = b.cartas[(b.gana + 4 - b.sale) % 4];
        let sale = b.cartas[0].palo();
        let como = if suya.palo() == sale {
            format!("{} es la más alta de {}.", mayuscula(&suya.nombre()), sale.nombre())
        } else {
            format!("{} gana a cualquiera de {}.", mayuscula(&suya.nombre()), sale.nombre())
        };
        let corazones = b.cartas.iter().filter(|c| c.palo() == Palo::Corazones).count() as i64;
        let reina = b.cartas.contains(&Carta::new(12, Palo::Picas));
        let resto = if !self.corazones() {
            let (mias, suyas) = (self.b.bazas(0) + self.b.bazas(2), self.b.bazas(1) + self.b.bazas(3));
            format!("Lleváis {} y ellos {suyas}.", bazas(mias as i32))
        } else {
            match (corazones, reina) {
                (0, false) => "No había puntos.".to_owned(),
                (0, true) => "¡Y con la reina de picas dentro: trece puntos!".to_owned(),
                (n, true) => {
                    format!("¡Con la reina de picas y {}: {} puntos!", cuantas(n, "corazón", "corazones"), n + 13)
                }
                (n, false) => {
                    format!("Había {}: {}.", cuantas(n, "corazón", "corazones"), cuantas(n, "punto", "puntos"))
                }
            }
        };
        Some((titulo, format!("{como} {resto}")))
    }

    /// Lo que ha pasado en la mano que se acaba de terminar.
    fn mano_contada(&self) -> String {
        let Some(mano) = self.b.historia().last() else { return String::new() };
        if self.corazones() {
            if let Some(j) = mano.iter().position(|p| *p == 0).filter(|_| mano.iter().sum::<i32>() == 78) {
                return match j {
                    0 => "¡Te has llevado los 26 puntos! Se los apuntan los demás".into(),
                    _ => format!("{} se ha llevado los 26 y se los apuntan los demás", NOMBRES[j]),
                };
            }
            return match mano[0] {
                0 => "No te has llevado ni un punto".into(),
                n => format!("Te has llevado {}", cuantas(n as i64, "punto", "puntos")),
            };
        }
        let pide = |j: usize| self.b.apuesta(j).unwrap_or(0) as i32;
        let (pedidas, hechas) = (pide(0) + pide(2), (self.b.bazas(0) + self.b.bazas(2)) as i32);
        format!("Pedisteis {} y habéis hecho {hechas}", bazas(pedidas))
    }

    /// Lo que se lee al lado de cada nombre, y si es para preocuparse.
    fn nota(&self, j: usize) -> Vec<(String, bool)> {
        if self.corazones() {
            let (puntos, ahora) = (self.b.puntos()[j], self.b.penas(j));
            let en_mano = !matches!(self.b.fase(), Fase::Recuento | Fase::Fin) && ahora > 0;
            let extra = en_mano.then(|| (format!("+{ahora}"), true));
            return [(miles(puntos as i64), false)].into_iter().chain(extra).collect();
        }
        match self.b.apuesta(j) {
            Some(n) if matches!(self.b.fase(), Fase::Apuesta) => vec![(format!("pide {n}"), false)],
            Some(n) => vec![(format!("{} de {n}", self.b.bazas(j)), false)],
            None => vec![("…".into(), false)],
        }
    }

    /// El nombre de cada uno y cómo va, escrito sobre el paño. Se enciende cuando le toca.
    fn placa(&self, j: usize, pl: &Plano, p: &mut Pluma) {
        let k = p.e.escala;
        let cuerpo = (1.46 * pl.u).clamp(11.0 * k, 22.0 * k);
        let nota = self.nota(j);
        let aire = cuerpo * 0.50;
        let ancho = p.ancho(NOMBRES[j], cuerpo, Peso::Fuerte)
            + nota.iter().map(|(t, _)| p.ancho(t, cuerpo, Peso::Fuerte) + aire).sum::<f32>();
        let (x, mut y) = pl.placas[j];
        // Deja sitio a las cartas que aparta quien está enfrente.
        if j == 2 && matches!(self.b.fase(), Fase::Pase(_)) {
            y += 2.3 * pl.u;
        }
        let x = (x - ancho / 2.0).min(p.e.tam.0 - ancho - 6.0 * k).max(6.0 * k);
        let le_toca = self.b.turno() == Some(j) && self.recoge <= 0.0;
        let letras = Caja::new(x, y - cuerpo * 0.36, ancho, cuerpo * 0.72);
        sombra_de_letras(letras, cuerpo, p);
        if le_toca {
            let luz = Pieza { clase: Clase::Sombra, tinte: con(ORO, 0.34), radio: cuerpo * 1.1, ..BASE };
            p.pieza(letras.crece(cuerpo * 0.35), luz);
        }
        p.texto(NOMBRES[j], x, y, cuerpo, Peso::Fuerte, if le_toca { con(ORO, 1.0) } else { con(BLANCO, 1.0) });
        let mut x = x + p.ancho(NOMBRES[j], cuerpo, Peso::Fuerte) + aire;
        for (t, malo) in nota {
            p.texto(&t, x, y, cuerpo, Peso::Fuerte, if malo { con(NARANJA, 1.0) } else { con(MARFIL, 0.84) });
            x += p.ancho(&t, cuerpo, Peso::Fuerte) + aire;
        }
    }

    /// Un corazón con candado mientras no se pueda salir con ellos, y partido desde que alguien suelta uno.
    fn candado(&self, pl: &Plano, p: &mut Pluma) {
        let abiertos = self.b.rotos();
        let dibujo = match (self.corazones(), abiertos) {
            (true, false) => Dibujo::CorazonCerrado,
            (true, true) => Dibujo::CorazonAbierto,
            (false, false) => Dibujo::PicaCerrada,
            (false, true) => Dibujo::PicaAbierta,
        };
        let (caja, x) = pl.candado();
        let t = (self.abiertos / SE_ABREN).clamp(0.0, 1.0);
        // Al abrirse crece de golpe y vuelve a su sitio.
        let crece = 1.0 + (1.0 - t).powi(2) * 0.85 * (t * 8.0).min(1.0);
        let negra = Pieza { clase: Clase::Sombra, tinte: [0.0, 0.0, 0.0, 0.45], radio: 1.0 * pl.u, ..BASE };
        p.pieza(Caja { y: caja.y + 0.35 * pl.u, ..caja }.crece(-0.5 * pl.u), negra);
        dibujar(p, dibujo, caja, crece, 1.0);
        let que = if self.corazones() { "corazones" } else { "picas" };
        let texto = match abiertos {
            true => format!("Ya se puede salir con {que}"),
            false => format!("Aún no se puede salir con {que}"),
        };
        let k = p.e.escala;
        let cabe = pl.cx - 9.0 * pl.u - x;
        let cuerpo = p.encaja(&texto, cabe, (1.14 * pl.u).clamp(10.0 * k, 17.0 * k), Peso::Medio);
        let y = caja.centro().1;
        sombra_de_letras(
            Caja::new(x, y - cuerpo * 0.36, p.ancho(&texto, cuerpo, Peso::Medio), cuerpo * 0.72),
            cuerpo,
            p,
        );
        p.texto(&texto, x, y, cuerpo, Peso::Medio, con(MARFIL, if abiertos { 1.0 } else { 0.80 }));
    }

    /// En Picas, cómo van las dos parejas, arriba a la izquierda.
    fn parejas(&self, pl: &Plano, v: &Ventana, p: &mut Pluma) {
        let k = v.escala;
        let (caja, cuerpo) = pl.parejas(v);
        let salto = cuerpo * 1.55;
        let filas = [(format!("{} y {}", NOMBRES[0], NOMBRES[2]), 0), (format!("{} y {}", NOMBRES[1], NOMBRES[3]), 1)];
        let de = |i: usize| (miles(self.b.puntos()[i] as i64), self.b.sobras()[i]);
        p.liso(caja, cuerpo * 0.9, [0.0, 0.0, 0.01, 0.52]);
        p.borde(caja, cuerpo * 0.9, 1.4 * k, con(BLANCO, 0.10));
        for (nombre, i) in filas {
            let y = caja.y + cuerpo * 0.35 + salto * (i as f32 + 0.5);
            let (puntos, sobras) = de(i);
            p.texto(
                &nombre,
                caja.x + cuerpo * 0.7,
                y,
                cuerpo,
                Peso::Fuerte,
                con(MARFIL, if i == 0 { 1.0 } else { 0.78 }),
            );
            let fin = caja.x + caja.w - cuerpo * 0.7;
            if sobras > 0 {
                let texto = format!("+{sobras}");
                p.a_la_derecha(&texto, fin, y, cuerpo * 0.86, Peso::Medio, con(NARANJA, 0.95));
            }
            p.a_la_derecha(&puntos, fin - cuerpo * 1.5, y, cuerpo, Peso::Medio, con(MARFIL, 0.92));
        }
    }

    /// Una lámina en medio de la mesa, de ese tamaño en centésimas.
    fn lamina(&self, w: f32, h: f32, pl: &Plano, p: &mut Pluma) -> Caja {
        let u = pl.u;
        let caja = Caja::new(pl.cx - w * u / 2.0, pl.cy - h * u / 2.0, w * u, h * u);
        p.c.cortar();
        p.cristal(caja, 1.8 * u, 1.6 * u);
        p.zona(caja, Orden::Nada);
        caja
    }

    /// La flecha de la mesa: dice a quién van las cartas y, con las tres elegidas, se pulsa para pasarlas.
    fn pedir_el_pase(&self, lejos: usize, pl: &Plano, p: &mut Pluma) {
        let u = pl.u;
        let caja = pl.flecha();
        let listas = self.elegidas.len() == 3;
        let sobre = listas && p.zona(caja, Orden::Toca(PASAR));
        let dibujo = match (lejos, listas) {
            (1, false) => Dibujo::FlechaIzquierda,
            (2, false) => Dibujo::FlechaArriba,
            (_, false) => Dibujo::FlechaDerecha,
            (1, true) => Dibujo::OroIzquierda,
            (2, true) => Dibujo::OroArriba,
            (_, true) => Dibujo::OroDerecha,
        };
        if listas {
            let late = 0.55 + 0.20 * (self.t * 4.0).sin();
            p.pieza(caja.crece(5.0 * u), Pieza { clase: Clase::Chispa, tinte: con(ORO, late), ..BASE });
        }
        let negra = Pieza { clase: Clase::Sombra, tinte: [0.0, 0.0, 0.0, 0.50], radio: 1.6 * u, ..BASE };
        p.pieza(Caja { y: caja.y + 0.9 * u, ..caja }.crece(-2.2 * u), negra);
        dibujar(p, dibujo, caja, if sobre { 1.07 } else { 1.0 }, if listas { 1.0 } else { 0.80 });
        let quien = NOMBRES[lejos];
        let texto = match 3 - self.elegidas.len() {
            0 => format!("Pulsa la flecha para pasárselas a {quien}"),
            1 => format!("Elige una más para {quien}"),
            2 => format!("Elige dos más para {quien}"),
            _ => format!("Elige tres cartas para {quien}"),
        };
        let cuerpo = p.encaja(&texto, 46.0 * u, 1.9 * u, Peso::Fuerte);
        let (ancho, y) = (p.ancho(&texto, cuerpo, Peso::Fuerte), caja.y + caja.h + 1.9 * u);
        sombra_de_letras(Caja::new(pl.cx - ancho / 2.0, y - cuerpo * 0.36, ancho, cuerpo * 0.72), cuerpo, p);
        p.al_centro(&texto, pl.cx, y, cuerpo, Peso::Fuerte, if listas { con(ORO, 1.0) } else { con(BLANCO, 1.0) });
    }

    fn pedir_la_apuesta(&self, pl: &Plano, p: &mut Pluma) {
        let u = pl.u;
        let caja = self.lamina(50.0, 18.6, pl, p);
        p.al_centro("¿Cuántas bazas vas a ganar?", pl.cx, caja.y + 2.9 * u, 2.1 * u, Peso::Fuerte, con(MARFIL, 1.0));
        let (lado, hueco) = (5.7 * u, 0.9 * u);
        let x = pl.cx - (lado * 7.0 + hueco * 6.0) / 2.0;
        let pedida = match self.pista {
            Some((Accion::Apostar(n), _)) => Some(n),
            _ => None,
        };
        for n in 0..14u8 {
            let (i, fila) = ((n % 7) as f32, (n / 7) as f32);
            let b = Caja::new(x + i * (lado + hueco), caja.y + (5.3 + fila * 5.0) * u, lado, 4.2 * u);
            p.boton(b, &n.to_string(), 1.8 * u, Orden::Toca(APUESTAS + n), pedida == Some(n));
        }
        let pie = "Sin ninguna son 100 puntos, pero si haces una los pierdes";
        let cuerpo = p.encaja(pie, caja.w - 4.0 * u, 1.3 * u, Peso::Medio);
        p.al_centro(pie, pl.cx, caja.y + 16.7 * u, cuerpo, Peso::Medio, con(MARFIL, 0.70));
    }

    /// Las cuentas: lo de las últimas manos y el total.
    fn cuentas(&self, v: &Ventana, p: &mut Pluma) {
        let historia = self.b.historia();
        let desde = historia.len().saturating_sub(5);
        let filas = historia.len() - desde;
        let (w, h) = (470.0, 214.0 + 27.0 * filas as f32);
        let alto = v.abajo - v.cima;
        let k = v.escala.max(v.u / 13.0).min((v.tam.0 - 16.0) / w).min((alto - 12.0) / h);
        let caja = Caja::new((v.tam.0 - w * k) / 2.0, v.cima + (alto - h * k) / 2.0, w * k, h * k);
        p.c.cortar();
        p.cristal(caja, 22.0 * k, 28.0 * k);
        p.zona(caja, Orden::Nada);
        let x = caja.centro().0;
        let titulo = format!("Mano {}", historia.len());
        p.al_centro(&titulo, x, caja.y + 38.0 * k, 32.0 * k, Peso::Carta, con(MARFIL, 1.0));
        let texto = self.mano_contada();
        let cuerpo = p.encaja(&texto, caja.w - 40.0 * k, 15.0 * k, Peso::Medio);
        p.al_centro(&texto, x, caja.y + 70.0 * k, cuerpo, Peso::Medio, con(MARFIL, 0.84));
        let parejas = [format!("{} y {}", NOMBRES[0], NOMBRES[2]), format!("{} y {}", NOMBRES[1], NOMBRES[3])];
        let nombres: Vec<&str> =
            if self.corazones() { NOMBRES.to_vec() } else { parejas.iter().map(String::as_str).collect() };
        let n = nombres.len();
        let (izquierda, paso) = (caja.x + 84.0 * k, (caja.w - 108.0 * k) / n as f32);
        let centro = |i: usize| izquierda + (i as f32 + 0.5) * paso;
        let y = caja.y + 104.0 * k;
        for (i, nombre) in nombres.iter().enumerate() {
            p.al_centro(nombre, centro(i), y, 14.0 * k, Peso::Fuerte, con(ORO, if i == 0 { 1.0 } else { 0.80 }));
        }
        let total = self.b.puntos();
        // Gana quien tiene menos en Corazones y quien tiene más en Picas.
        let va_ganando = |i: usize| match self.corazones() {
            true => total.iter().all(|otro| total[i] <= *otro),
            false => total[i] >= total[1 - i],
        };
        for (fila, mano) in historia[desde..].iter().enumerate() {
            let y = y + (fila as f32 + 1.0) * 27.0 * k;
            let cual = format!("Mano {}", desde + fila + 1);
            p.texto(&cual, caja.x + 26.0 * k, y, 12.5 * k, Peso::Medio, con(MARFIL, 0.50));
            let fuerza = if fila + 1 == filas { 1.0 } else { 0.62 };
            for (i, puntos) in mano.iter().take(n).enumerate() {
                p.al_centro(&miles(*puntos as i64), centro(i), y, 15.0 * k, Peso::Medio, con(MARFIL, fuerza));
            }
        }
        let y = y + (filas as f32 + 1.0) * 27.0 * k + 8.0 * k;
        p.liso(Caja::new(caja.x + 24.0 * k, y - 18.0 * k, caja.w - 48.0 * k, k.max(1.0)), 0.0, con(BLANCO, 0.16));
        p.texto("Total", caja.x + 26.0 * k, y, 13.5 * k, Peso::Fuerte, con(MARFIL, 0.80));
        for (i, puntos) in total.iter().enumerate().take(n) {
            let color = if va_ganando(i) { ORO } else { MARFIL };
            p.al_centro(&miles(*puntos as i64), centro(i), y, 22.0 * k, Peso::Fuerte, con(color, 1.0));
        }
        let b = Caja::new(x - 83.0 * k, caja.y + caja.h - 54.0 * k, 166.0 * k, 38.0 * k);
        p.boton(b, "Otra mano", 15.0 * k, Orden::Toca(OTRA_MANO), true);
    }
}

impl Aparte for MesaDeBazas {
    #[cfg(test)]
    fn de_bazas(&self) -> Option<&MesaDeBazas> {
        Some(self)
    }

    fn modo(&self) -> usize {
        modo_de_bazas(self.corazones(), self.listos)
    }

    fn numero(&self) -> u64 {
        self.b.numero
    }

    fn segundos(&self) -> u32 {
        self.b.segundos()
    }

    fn tic(&mut self) {
        self.b.tic();
    }

    fn jugadas(&self) -> usize {
        self.b.manos_jugadas()
    }

    fn en_pausa(&self) -> bool {
        self.en_cuentas()
    }

    fn visto(&self) -> bool {
        self.recoge <= 0.0 && self.espera <= 0.0
    }

    fn desenlace(&self) -> Option<Fin> {
        if !self.b.acabada() {
            return None;
        }
        let (p, ganada) = (self.b.puntos(), self.b.ganada());
        let puntos = |n: i32| miles(n as i64);
        if !self.corazones() {
            let titulo = if ganada { "Partida ganada" } else { "Partida perdida" };
            let linea = format!("{} a {}", puntos(p[0]), puntos(p[1]));
            return Some(Fin { ganada, empate: false, titulo, puntos: None, lineas: vec![linea] });
        }
        let mut orden: Vec<usize> = (0..4).collect();
        orden.sort_by_key(|j| (p[*j], *j));
        let linea =
            orden.iter().map(|j| format!("{} {}", NOMBRES[*j], puntos(p[*j]))).collect::<Vec<_>>().join("  ·  ");
        let titulo = match orden[0] {
            0 => "Partida ganada",
            1 => "Gana Vera",
            2 => "Gana Hugo",
            _ => "Gana Nora",
        };
        Some(Fin { ganada, empate: false, titulo, puntos: None, lineas: vec![linea] })
    }

    fn escrita(&self) -> String {
        format!("{} {}", if self.listos { "listos" } else { "tranquilos" }, self.b.escrito())
    }

    fn avance(&self) -> f32 {
        let puntos = self.b.puntos();
        let lleva = puntos.iter().map(|p| *p as f32).fold(0.0, f32::max);
        (lleva / self.b.meta as f32).clamp(0.0, 1.0)
    }

    fn estado(&self) -> ([f32; 3], String) {
        let meta = self.b.meta;
        let texto = if self.corazones() {
            format!("Gana quien tenga menos puntos cuando alguien llegue a {meta}")
        } else {
            format!("Gana la pareja que llegue a {meta}")
        };
        ([0.36, 0.90, 0.56], texto)
    }

    fn datos(&self) -> Vec<Dato> {
        let mano = (self.b.manos_jugadas() + usize::from(!self.b.acabada() && !self.en_cuentas())).max(1);
        let suyo = if self.corazones() {
            Dato { que: "Puntos en esta mano", cuanto: self.b.penas(0).to_string(), molde: "00" }
        } else {
            let pedidas: Option<u8> = self.b.apuesta(0).zip(self.b.apuesta(2)).map(|(a, b)| a + b);
            let hechas = self.b.bazas(0) + self.b.bazas(2);
            let cuanto = pedidas.map_or("—".into(), |n| format!("{hechas} de {n}"));
            Dato { que: "Vuestras bazas", cuanto, molde: "00 de 00" }
        };
        vec![suyo, Dato { que: "Mano", cuanto: mano.to_string(), molde: "00" }]
    }

    fn entrada(&mut self, v: &Ventana) {
        // Salen del centro de la mesa, una para cada uno.
        let p = plano(v);
        let mitad = (p.cx, p.cy);
        let (x, y) = mitad;
        self.naipes.fill(Naipe { x, y, a: mitad, escala: DE_ELLOS, a_escala: DE_ELLOS, ..NAIPE });
        (self.recoge, self.recien, self.t) = (0.0, 0.0, 0.0);
        (self.apartadas, self.abiertos, self.guino) = ([0; 4], SE_ABREN, None);
        self.elegidas.clear();
        self.colocar(v);
        for j in 0..4 {
            for (k, c) in self.b.mano(j).iter().enumerate() {
                let n = &mut self.naipes[c.cara()];
                n.espera = 0.10 + (k * 4 + j) as f32 * 0.021;
                n.suena = (j % 2 == 0).then_some(Sonido::Reparto);
            }
            for c in self.b.ganadas(j) {
                self.naipes[c.cara()].opaca = 0.0;
            }
        }
        self.espera = 1.45;
    }

    fn asentar(&mut self, v: &Ventana) {
        (self.apartadas, self.t, self.abiertos) = ([0, 3, 3, 3], self.t.max(10.0), SE_ABREN);
        self.colocar(v);
        for n in &mut self.naipes {
            (n.x, n.y, n.vx, n.vy, n.giro, n.escala) = (n.a.0, n.a.1, 0.0, 0.0, n.a_giro, n.a_escala);
            (n.opaca, n.cara, n.espera, n.suena) = (n.a_opaca, f32::from(n.boca_arriba), 0.0, None);
        }
    }

    fn mover(&mut self, v: &Ventana, dt: f32, efectos: &mut Vec<Efecto>) -> bool {
        self.t += dt;
        let mut movido = self.mover_naipes(v, dt, efectos);
        if let Some(p) = &mut self.pista {
            p.1 += dt;
            movido = true;
            if p.1 > DURA_LA_PISTA && !self.guiada {
                self.pista = None;
            }
        }
        if let Some(g) = &mut self.guino {
            g.1 -= dt;
            movido = true;
            self.guino = self.guino.filter(|g| g.1 > 0.0);
        }
        if self.abiertos < SE_ABREN {
            self.abiertos += dt;
            movido = true;
        }
        self.apartar(v, efectos);
        // La flecha late mientras espera.
        movido |= self.elegidas.len() == 3 || matches!(self.b.fase(), Fase::Pase(_)) && self.apartadas != [0, 3, 3, 3];
        if v.quieta {
            // Mientras se lee no juega nadie, pero el reparto sí termina.
            if self.espera > 0.0 {
                self.espera = (self.espera - dt).max(0.0);
                if self.espera == 0.0 && matches!(self.b.turno(), None | Some(0)) {
                    efectos.push(Efecto::Turno);
                }
            }
            return movido;
        }
        if self.recien > 0.0 {
            self.recien -= dt;
            movido = true;
        }
        if self.recoge > 0.0 {
            self.recoge -= dt;
            if self.recoge <= 0.0 {
                (self.recoge, self.espera) = (0.0, 0.34);
                self.colocar(v);
                let gana = self.b.ultima().map_or(0, |b| b.gana);
                efectos.push(Efecto::Suena(Sonido::Roce, plano(v).placas[gana].0));
            }
            return true;
        }
        if self.espera > 0.0 {
            self.espera -= dt;
            if self.espera <= 0.0 {
                self.espera = 0.0;
                if matches!(self.b.turno(), None | Some(0)) {
                    efectos.push(Efecto::Turno);
                }
            }
            return true;
        }
        if self.b.turno().is_some_and(|j| j > 0) {
            if let Some(accion) = self.b.pensar(self.ensayos()) {
                self.hace(accion, v, efectos);
            }
            return true;
        }
        movido
    }

    fn pintar(&self, v: &Ventana, c: &mut Cuadro) {
        let p = plano(v);
        let (u, grande) = (p.u, p.grande);
        let mut orden: Vec<usize> = (0..52).filter(|i| self.naipes[*i].opaca > 0.01).collect();
        orden.sort_by_key(|i| self.naipes[*i].capa);
        for i in orden {
            let n = &self.naipes[i];
            let vuelta = (n.cara * std::f32::consts::PI).cos();
            let clase = if vuelta < 0.0 { Clase::Cara } else { Clase::Dorso };
            let vuelta = vuelta.abs().max(0.02);
            let medio = (grande.0 * n.escala / 2.0, grande.1 * n.escala / 2.0);
            let quieta = n.vx == 0.0 && n.vy == 0.0;
            let mut centro = if quieta && n.giro == 0.0 {
                // Que los bordes caigan en un punto entero.
                let (w, h) = ((medio.0 * 2.0).round() / 2.0, (medio.1 * 2.0).round() / 2.0);
                ((n.x - w).round() + w, (n.y - h).round() + h)
            } else {
                (n.x, n.y)
            };
            if n.tiembla > 0.0 {
                centro.0 += (n.tiembla * 46.0).sin() * n.tiembla * 1.9 * u;
            }
            let alza = ((n.vx.abs() + n.vy.abs()) / (u * 60.0)).min(1.0);
            let baja = (0.35 + alza * 1.6) * u;
            let base = Pieza { centro, medio, giro: n.giro, vuelta, opaca: n.opaca, ..BASE };
            let negra = [0.0, 0.0, 0.01, 0.62];
            let radio = (0.85 + alza * 1.6) * u;
            c.pieza(Pieza { clase: Clase::Sombra, centro: (centro.0, centro.1 + baja), tinte: negra, radio, ..base });
            if n.realce > 0.01 {
                let tinte = [1.0, 0.80, 0.42, 0.85 * n.realce];
                c.pieza(Pieza { clase: Clase::Sombra, tinte, radio: 0.75 * u, ..base });
            }
            let radio = v.m.radio * u * n.escala;
            let dibujo = if clase == Clase::Cara { i } else { v.dorso };
            c.pieza(Pieza { clase, dibujo, radio, realce: n.realce * 0.55, ..base });
            if n.apagada > 0.01 {
                let tinte = [0.02, 0.02, 0.05, 0.40 * n.apagada];
                c.pieza(Pieza { clase: Clase::Liso, tinte, radio, vuelta: 1.0, ..base });
            }
        }
    }

    fn letreros(&self, v: &Ventana, p: &mut Pluma) {
        let pl = plano(v);
        for j in 0..4 {
            self.placa(j, &pl, p);
        }
        if !self.corazones() {
            self.parejas(&pl, v, p);
        }
        if self.b.fase() == Fase::Juego {
            self.candado(&pl, p);
        }
        if self.en_cuentas() {
            return self.cuentas(v, p);
        }
        let leyendo = v.con_guia && v.quieta;
        if self.me_toca() && !leyendo {
            match self.b.fase() {
                Fase::Pase(lejos) => self.pedir_el_pase(lejos, &pl, p),
                Fase::Apuesta => self.pedir_la_apuesta(&pl, p),
                _ => {}
            }
        }
    }

    fn viva(&self, v: &Ventana) -> bool {
        v.raton.and_then(|r| self.carta_en(r, v)).is_some_and(|c| self.sirve(c))
    }

    fn aprieta(&mut self, v: &Ventana) {
        self.apretada = v.raton.and_then(|r| self.carta_en(r, v));
    }

    fn suelta(&mut self, v: &Ventana, efectos: &mut Vec<Efecto>) {
        let encima = v.raton.and_then(|r| self.carta_en(r, v));
        let Some(c) = self.apretada.take() else {
            // Un clic en la mesa es no querer esperar más.
            if self.recoge > 0.0 && v.raton.is_some() {
                self.recoge = self.recoge.min(0.01);
            }
            return;
        };
        // También vale arrastrarla hacia el medio.
        let fuera = v.raton.is_some_and(|r| r.1 < plano(v).mano - 9.0 * v.u);
        if encima != Some(c) && !fuera || !self.me_toca() {
            return;
        }
        match self.b.fase() {
            Fase::Pase(_) => {
                let pedidas = match self.pista {
                    Some((Accion::Pasar(tres), _)) if self.guiada => Some(tres),
                    _ => None,
                };
                if let Some(i) = self.elegidas.iter().position(|e| *e == c) {
                    self.elegidas.remove(i);
                } else if pedidas.is_some_and(|tres| !tres.contains(&c)) {
                    self.niega(c, v, efectos);
                    efectos.push(Efecto::Avisa("Esa es mejor quedársela. Elige las que están encendidas".into()));
                    return;
                } else {
                    // Con tres elegidas, la primera deja su sitio.
                    if self.elegidas.len() == 3 {
                        self.elegidas.remove(0);
                    }
                    self.elegidas.push(c);
                }
                efectos.push(Efecto::Suena(Sonido::Roce, self.naipes[c.cara()].x));
                self.colocar(v);
            }
            Fase::Juego if self.b.validas().contains(&c) => self.intenta(Accion::Jugar(c), v, efectos),
            Fase::Juego => {
                self.niega(c, v, efectos);
                efectos.push(Efecto::Avisa(self.por_que_no(c)));
            }
            _ => {}
        }
    }

    fn cancela(&mut self) {
        self.apretada = None;
    }

    fn toca(&mut self, boton: u8, v: &Ventana, efectos: &mut Vec<Efecto>) {
        match boton {
            PASAR => {
                if let (true, [a, b, c]) = (self.me_toca(), &self.elegidas[..]) {
                    self.hace(Accion::Pasar([*a, *b, *c]), v, efectos);
                }
            }
            OTRA_MANO if self.en_cuentas() => self.hace(Accion::OtraMano, v, efectos),
            n if n >= APUESTAS && self.me_toca() => self.intenta(Accion::Apostar(n - APUESTAS), v, efectos),
            _ => {}
        }
    }

    fn sigue(&mut self, v: &Ventana, efectos: &mut Vec<Efecto>) {
        if self.recoge > 0.0 {
            self.recoge = self.recoge.min(0.01);
        } else if self.en_cuentas() {
            self.toca(OTRA_MANO, v, efectos);
        } else {
            self.toca(PASAR, v, efectos);
        }
    }

    fn pista(&mut self) -> Option<(String, &'static str, Orden)> {
        if !self.me_toca() {
            return None;
        }
        let (accion, motivo) = self.b.consejo(CONSEJO)?;
        let (que, porque) = self.consejo_escrito(accion, motivo);
        self.pista = Some((accion, 0.0));
        Some((format!("{}: {porque}", mayuscula(&que)), "Hazla", Orden::Hazla))
    }

    fn guina(&mut self) {
        if self.me_toca() && self.b.fase() == Fase::Juego {
            if let Some((Accion::Jugar(c), _)) = self.b.consejo(CONSEJO) {
                self.guino = Some((c, DURA_EL_GUINO));
            }
        }
    }

    /// Por encima de la mano, para no tapar las cartas.
    fn donde_avisar(&self, v: &Ventana) -> Option<f32> {
        let p = plano(v);
        Some(p.placas[0].1 - 2.9 * p.u)
    }

    fn hazla(&mut self, v: &Ventana, efectos: &mut Vec<Efecto>) {
        if let Some((accion, _)) = self.pista.filter(|_| self.me_toca()) {
            self.hace(accion, v, efectos);
        }
    }

    fn leccion(&mut self, vistas: &mut Vec<Idea>) -> Leccion {
        if let Some((titulo, texto)) = self.baza_contada().filter(|_| self.recoge > 0.0) {
            return Leccion::Mira(titulo, texto);
        }
        if self.me_toca() {
            let (accion, motivo) = self.b.consejo(CONSEJO).expect("le toca al jugador");
            let (que, porque) = self.consejo_escrito(accion, motivo);
            self.pista = Some((accion, 0.0));
            let idea = Self::idea(motivo);
            let nueva = !vistas.contains(&idea);
            if nueva {
                vistas.push(idea);
            }
            let texto = if nueva { self.leccion_de(idea, &porque) } else { mayuscula(&porque) + "." };
            return Leccion::Haz(mayuscula(&que), texto);
        }
        let (titulo, texto) = match self.b.fase() {
            Fase::Apuesta => ("Ahora piden los demás", "Cada uno cuenta las bazas que cree que va a ganar."),
            Fase::Juego if self.b.en_medio().0.is_empty() && self.recien > 0.0 => (
                "Estas son las que te han pasado",
                "Las encendidas son las nuevas. Empieza quien tiene el 2 de tréboles. Y fíjate en el corazón con candado: no se puede salir con corazones hasta que alguien suelte uno.",
            ),
            _ => ("Juegan los demás", "Cada uno echa una carta, siguiendo el palo si puede."),
        };
        Leccion::Mira(titulo.into(), texto.into())
    }

    fn parte(&self, v: &Ventana, cual: u8) -> Option<Caja> {
        let p = plano(v);
        let u = p.u;
        let (w, h) = p.grande;
        Some(match cual {
            // La mano, la baza, los demás, el nombre propio y los puntos de las parejas.
            0 => Caja::new(p.cx - 6.0 * 6.1 * u - w / 2.0, p.mano - h / 2.0, 12.0 * 6.1 * u + w, h + 1.0 * u),
            1 => Caja::new(p.cx - 12.5 * u, p.cy - 11.6 * u, 25.0 * u, 23.2 * u),
            2 => Caja::new(p.cx - 20.0 * u, v.cima + 0.6 * u, 40.0 * u, p.placas[2].1 + 1.4 * u - v.cima),
            4 => {
                let (c, aire) = (p.parejas(v).0, 0.5 * u);
                Caja::new(c.x - aire, c.y - aire, c.w + aire * 2.0, c.h + aire * 2.0)
            }
            _ => {
                let (x, y) = p.placas[0];
                Caja::new(x - 10.0 * u, y - 1.6 * u, 20.0 * u, 3.2 * u)
            }
        })
    }
}

#[cfg(test)]
impl MesaDeBazas {
    /// Las ideas que se van viendo al jugar entera la partida de la guía siguiendo los consejos, y si se gana.
    pub fn ensayo_de_guia(juego: Juego, numero: u64) -> (Vec<(Accion, Motivo)>, bool) {
        let mut b = Self::de_guia(juego, numero).expect("es de bazas").b;
        let mut hechas = Vec::new();
        while !b.acabada() && b.manos_jugadas() < 2 {
            let accion = match b.turno() {
                Some(0) => {
                    let (accion, motivo) = b.consejo(CONSEJO).expect("le toca");
                    hechas.push((accion, motivo));
                    accion
                }
                Some(_) => b.pensar(TRANQUILOS).expect("le toca"),
                None => Accion::OtraMano,
            };
            b.hacer(accion);
        }
        (hechas, b.ganada() && b.manos_jugadas() == 1)
    }

    /// Si espera a que el jugador haga algo.
    pub fn espera_al_jugador(&self) -> bool {
        self.me_toca() || self.en_cuentas()
    }

    /// Dónde está una carta de la mano, por el lado que siempre se ve.
    pub fn punto(&self, c: Carta, v: &Ventana) -> (f32, f32) {
        let n = &self.naipes[c.cara()];
        (n.a.0 - plano(v).grande.0 * 0.40, n.a.1)
    }

    pub fn elegidas(&self) -> &[Carta] {
        &self.elegidas
    }

    pub fn idea_de(motivo: Motivo) -> Idea {
        Self::idea(motivo)
    }

    /// Lo que ocupa cada carta a la vista.
    pub fn cajas(&self, v: &Ventana) -> Vec<Caja> {
        let (w, h) = plano(v).grande;
        let visibles = self.naipes.iter().filter(|n| n.a_opaca > 0.0);
        let de = |n: &Naipe| {
            let (s, k) = n.a_giro.sin_cos();
            let (w, h) = (w * n.a_escala, h * n.a_escala);
            let (w, h) = (w * k.abs() + h * s.abs(), h * k.abs() + w * s.abs());
            Caja::new(n.a.0 - w / 2.0, n.a.1 - h / 2.0, w, h)
        };
        visibles.map(de).collect()
    }
}
