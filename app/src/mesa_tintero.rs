//! El Tintero en pantalla: el tablero de porcelana, las bolas que ruedan y la pluma.
//! Las reglas están en `nucleo::tintero`; aquí se ve, se oye y se dibuja con el ratón.

use crate::aparte::{Aparte, Efecto, Fin, Leccion, Ventana, DURA_EL_GUINO, DURA_LA_PISTA};
use crate::arte::{icono, Peso};
use crate::cuadro::{Caja, Clase, Cuadro, Pieza, BASE};
use crate::escena::{Orden, Sonido};
use crate::guia::Idea;
use crate::interfaz::{con, cuantas, miles, Dato, Pluma, BLANCO, MARFIL, ORO};
use crate::juego::modo_de_tintero;
use nucleo::tintero::{
    Borrada, Caida, Celda, Color, Consejo, Motivo, Nivel, Punto, Suceso, Tintero, GROSOR, LADO, PLANOS_DE_MUESTRA,
    RADIO,
};

/// Los bloques, el suelo y la tinta.
const PORCELANA: [f32; 3] = [0.800, 0.795, 0.875];
const PLIEGO: [f32; 3] = [0.885, 0.880, 0.930];
const TINTA: [f32; 3] = [0.055, 0.075, 0.205];
const RELOJ: [f32; 3] = [0.700, 0.610, 0.880];
const FLECHA: [f32; 3] = [0.440, 0.400, 0.640];
const CUESTA: [f32; 3] = [0.300, 0.320, 0.560];
/// Lo que tardan en irse una raya, un muro y una bola en su hoyo, y en subir los puntos.
const SE_BORRA: f32 = 0.42;
const SE_ROMPE: f32 = 0.34;
const SE_HUNDE: f32 = 0.55;
const SUBE: f32 = 1.2;
/// Lo que tarda una bola en asomar por la boca, y en volver a rodar sin resbalar después de un golpe.
const ASOMA: f32 = 0.30;
const RESBALA: f32 = 0.10;
/// Lo que se ve el final antes de contarlo.
const FINAL: f32 = 1.1;
/// Cada cuánto mira la guía si hace falta una raya.
const MIRA: f32 = 0.35;
/// Lo que ocupa la barra de arriba del tablero, en casillas.
const CABECERA: f32 = 1.5;

pub(crate) fn tono(color: Color) -> [f32; 3] {
    match color {
        Color::Gris => [0.640, 0.650, 0.720],
        Color::Fucsia => [0.900, 0.090, 0.450],
        Color::Celeste => [0.020, 0.580, 0.880],
        Color::Verde => [0.250, 0.640, 0.100],
        Color::Naranja => [1.000, 0.470, 0.030],
    }
}

/// Dónde está el tablero y cuánto mide una casilla.
#[derive(Clone, Copy)]
struct Plano {
    x: f32,
    y: f32,
    lado: f32,
}

impl Plano {
    fn en(&self, p: Punto) -> (f32, f32) {
        (self.x + p.0 * self.lado, self.y + p.1 * self.lado)
    }

    fn caja(&self, x: usize, y: usize, lados: f32) -> Caja {
        Caja::new(self.x + x as f32 * self.lado, self.y + y as f32 * self.lado, self.lado * lados, self.lado * lados)
    }

    /// El punto del tablero que hay debajo del ratón, sin salirse de los muros de fuera.
    fn punto(&self, r: (f32, f32)) -> Option<Punto> {
        let p = ((r.0 - self.x) / self.lado, (r.1 - self.y) / self.lado);
        let dentro = |v: f32| v > 0.4 && v < LADO as f32 - 0.4;
        (dentro(p.0) && dentro(p.1)).then_some(p)
    }

    fn cabecera(&self) -> Caja {
        Caja::new(self.x, self.y - CABECERA * self.lado, self.lado * LADO as f32, CABECERA * self.lado)
    }
}

/// Cómo está girada una bola y lo que gira, en vueltas de verdad.
#[derive(Clone, Copy)]
struct Rueda {
    cual: u8,
    en: Punto,
    giro: [f32; 4],
    gira: [f32; 3],
}

/// Un giro de ese ángulo alrededor de un eje tumbado en el tablero.
fn girada(eje: (f32, f32), angulo: f32) -> [f32; 4] {
    let (s, c) = (angulo / 2.0).sin_cos();
    let l = eje.0.hypot(eje.1).max(1e-6);
    [eje.0 / l * s, eje.1 / l * s, 0.0, c]
}

impl Rueda {
    /// Lo que gira una bola que rueda a esa velocidad.
    fn de(v: Punto) -> [f32; 3] {
        [-v.1 / RADIO, v.0 / RADIO, 0.0]
    }

    /// Tras un golpe sigue girando como antes un momento, hasta que el suelo la agarra.
    fn pasa(&mut self, v: Punto, dt: f32) {
        let agarra = 1.0 - (-dt / RESBALA).exp();
        for (g, quiere) in self.gira.iter_mut().zip(Rueda::de(v)) {
            *g += (quiere - *g) * agarra;
        }
        let [a, b, c] = self.gira.map(|g| g * dt / 2.0);
        let [x, y, z, w] = self.giro;
        let q = [
            x + a * w + b * z - c * y,
            y + b * w + c * x - a * z,
            z + c * w + a * y - b * x,
            w - a * x - b * y - c * z,
        ];
        let l = q.iter().map(|x| x * x).sum::<f32>().sqrt();
        self.giro = q.map(|x| x / l);
    }
}

/// Una bola cayendo por un hoyo: da contra las paredes y se pierde en lo negro.
struct Hundida {
    color: Color,
    centro: Punto,
    /// Desde el centro del hoyo.
    en: Punto,
    v: Punto,
    rueda: Rueda,
    lleva: f32,
}

impl Hundida {
    fn cae(&mut self, dt: f32) {
        const TROZOS: usize = 4;
        let dt = dt / TROZOS as f32;
        for _ in 0..TROZOS {
            self.lleva += dt;
            // El fondo del embudo la lleva al centro, y el pozo se estrecha.
            self.v = (self.v.0 - self.en.0 * 70.0 * dt, self.v.1 - self.en.1 * 70.0 * dt);
            self.v = (self.v.0 * (1.0 - 2.2 * dt), self.v.1 * (1.0 - 2.2 * dt));
            self.en = (self.en.0 + self.v.0 * dt, self.en.1 + self.v.1 * dt);
            let cabe = 0.42 - 0.27 * suave(self.lleva / 0.26);
            let lejos = self.en.0.hypot(self.en.1);
            if lejos > cabe {
                let n = (self.en.0 / lejos, self.en.1 / lejos);
                self.en = (n.0 * cabe, n.1 * cabe);
                let sale = (self.v.0 * n.0 + self.v.1 * n.1).max(0.0) * 1.5;
                self.v = (self.v.0 - n.0 * sale, self.v.1 - n.1 * sale);
            }
            self.rueda.pasa(self.v, dt);
        }
    }
}

pub(crate) struct MesaDeTintero {
    t: Tintero,
    guiada: bool,
    segundos: u32,
    ahora: f32,
    /// Lo que lleva montándose el tablero, de 0 a 1.
    llega: f32,
    /// En pausa, o esperando a que se empiece.
    parada: bool,
    empezada: bool,
    /// Si ya se ha dicho que la partida ha echado a andar.
    contada: bool,
    /// Lo que se aconseja, por dónde va la bola y lo que lleva a la vista. Mientras tanto, nada se mueve.
    pista: Option<(Consejo, Vec<Punto>, f32)>,
    guino: f32,
    ruedas: Vec<Rueda>,
    /// Lo que se está yendo: rayas, muros rotos y bolas que caen, con el tiempo que llevan.
    borradas: Vec<(Borrada, f32)>,
    rotos: Vec<(usize, usize, Color, f32)>,
    hundidas: Vec<Hundida>,
    /// Los puntos que suben, de qué color y desde dónde.
    sumas: Vec<(u32, Color, Punto, f32)>,
    /// El último golpe en cada sitio y lo fuerte que ha sido, para el destello.
    golpes: Vec<(Punto, f32, f32)>,
    callado: f32,
    /// Lo que se ve de los muros de reloj de cada fase.
    relojes: [f32; 2],
    fin_visto: f32,
    /// Cuánto falta para volver a mirar si la guía tiene algo que decir, y lo último que ha dicho.
    mira: f32,
    van_solas: bool,
}

fn suave(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn lejos(a: Punto, b: Punto) -> f32 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

impl MesaDeTintero {
    pub fn nueva(numero: u64, nivel: Nivel) -> Self {
        let t = Tintero::new(numero, nivel);
        let relojes = [0, 1].map(|f| f32::from(u8::from(t.esta_el_reloj(f))));
        MesaDeTintero {
            t,
            guiada: false,
            segundos: 0,
            ahora: 0.0,
            llega: 1.0,
            parada: true,
            empezada: false,
            contada: false,
            pista: None,
            guino: 0.0,
            ruedas: Vec::new(),
            borradas: Vec::new(),
            rotos: Vec::new(),
            hundidas: Vec::new(),
            sumas: Vec::new(),
            golpes: Vec::new(),
            callado: 0.0,
            relojes,
            fin_visto: 0.0,
            mira: 0.0,
            van_solas: false,
        }
    }

    pub fn de_guia(numero: u64) -> Self {
        MesaDeTintero { guiada: true, parada: false, empezada: true, ..Self::nueva(numero, Nivel::Tranquilo) }
    }

    pub fn leida(texto: &str) -> Option<Self> {
        let (segundos, resto) = texto.split_once(' ')?;
        let t = Tintero::leido(resto)?;
        let mut m = MesaDeTintero::nueva(t.numero, t.nivel);
        m.relojes = [0, 1].map(|f| f32::from(u8::from(t.esta_el_reloj(f))));
        (m.t, m.segundos, m.empezada) = (t, segundos.parse().ok()?, true);
        Some(m)
    }

    fn plano(&self, v: &Ventana) -> Plano {
        let (arriba, abajo) = (v.cima + 1.1 * v.u, v.abajo - 1.1 * v.u);
        let n = LADO as f32;
        let lado = ((abajo - arriba) / (n + CABECERA)).min((v.tam.0 - 2.0 * v.u) / n).floor().max(4.0);
        let alto = lado * (n + CABECERA);
        Plano {
            x: ((v.tam.0 - lado * n) / 2.0).round(),
            y: ((arriba + abajo - alto) / 2.0 + CABECERA * lado).round(),
            lado,
        }
    }

    /// Si ahora mismo ruedan las bolas.
    fn rueda(&self, v: &Ventana) -> bool {
        self.llega >= 1.0 && !self.parada && self.pista.is_none() && !v.quieta && self.t.fin().is_none()
    }

    fn mover_lo_que_se_va(&mut self, dt: f32) -> bool {
        self.borradas.extend(self.t.borradas().into_iter().map(|r| (r, 0.0)));
        fn pasa<T>(lista: &mut Vec<T>, dt: f32, tope: f32, lleva: fn(&mut T) -> &mut f32) {
            lista.iter_mut().for_each(|x| *lleva(x) += dt);
            lista.retain_mut(|x| *lleva(x) < tope);
        }
        pasa(&mut self.borradas, dt, SE_BORRA, |x| &mut x.1);
        pasa(&mut self.rotos, dt, SE_ROMPE, |x| &mut x.3);
        self.hundidas.iter_mut().for_each(|h| h.cae(dt));
        self.hundidas.retain(|h| h.lleva < SE_HUNDE);
        pasa(&mut self.sumas, dt, SUBE, |x| &mut x.3);
        pasa(&mut self.golpes, dt, 0.22, |x| &mut x.1);
        self.callado = (self.callado - dt).max(0.0);
        let mut movido = false;
        for (fase, visto) in self.relojes.iter_mut().enumerate() {
            let meta = f32::from(u8::from(self.t.esta_el_reloj(fase as u8)));
            movido |= *visto != meta;
            *visto += (meta - *visto).clamp(-dt * 6.0, dt * 6.0);
        }
        movido
            || !self.borradas.is_empty()
            || !self.rotos.is_empty()
            || !self.hundidas.is_empty()
            || !self.sumas.is_empty()
            || !self.golpes.is_empty()
    }

    /// Cada bola sigue girando desde donde estaba.
    fn girar(&mut self, dt: f32) {
        let antes = std::mem::take(&mut self.ruedas);
        for (i, b) in self.t.bolas().iter().enumerate() {
            let nueva = || Rueda {
                cual: b.cual,
                en: b.p,
                giro: girada((0.6, 0.8), 0.7 + 1.7 * b.cual as f32),
                gira: Rueda::de(b.v),
            };
            let mut r = antes.iter().find(|r| r.cual == b.cual).copied().unwrap_or_else(nueva);
            r.en = self.t.donde(i);
            r.pasa(b.v, dt);
            self.ruedas.push(r);
        }
        for Caida { bola, centro } in self.t.caidas() {
            let rueda = antes.iter().find(|r| r.cual == bola.cual).copied();
            let Some(rueda) = rueda else { continue };
            let en = (rueda.en.0 - centro.0, rueda.en.1 - centro.1);
            self.hundidas.push(Hundida { color: bola.color, centro, en, v: bola.v, rueda, lleva: 0.0 });
        }
    }

    fn contar(&mut self, sucesos: Vec<Suceso>, p: &Plano, efectos: &mut Vec<Efecto>) {
        for s in sucesos {
            match s {
                Suceso::Sale(_) => efectos.push(Efecto::Suena(Sonido::Bote, p.x + p.lado * 8.0)),
                Suceso::Golpe(en, fuerza) => {
                    self.golpes.push((en, 0.0, fuerza));
                    if self.callado <= 0.0 && fuerza > 0.06 {
                        self.callado = 0.04;
                        efectos.push(Efecto::Suena(Sonido::Canica((fuerza * 10.0) as u8), p.en(en).0));
                    }
                }
                Suceso::Chocan(en, fuerza) => {
                    if fuerza > 0.06 {
                        efectos.push(Efecto::Suena(Sonido::Choque((fuerza * 10.0) as u8), p.en(en).0));
                    }
                }
                Suceso::Rebota(en) => efectos.push(Efecto::Suena(Sonido::Tinta, p.en(en).0)),
                Suceso::Rompe(x, y, color) => {
                    self.rotos.push((x, y, color, 0.0));
                    efectos.push(Efecto::Suena(Sonido::Vidrio(5), p.caja(x, y, 1.0).centro().0));
                }
                Suceso::Tine(en, _) => efectos.push(Efecto::Suena(Sonido::Vuelta, p.en(en).0)),
                Suceso::Emboca { bola, hoyo, puntos } => {
                    let centro = self.t.hoyos()[hoyo].centro();
                    self.sumas.push((puntos, bola, centro, 0.0));
                    let (x, y) = p.en(centro);
                    let medio = p.lado * 0.7;
                    efectos.push(Efecto::Suena(Sonido::Base(4 + self.t.metidas() as u8), x));
                    efectos.push(Efecto::Brilla(Caja::new(x - medio, y - medio, medio * 2.0, medio * 2.0)));
                    efectos.push(Efecto::Turno);
                }
                Suceso::Abre(_) => efectos.push(Efecto::Suena(Sonido::Bandera, p.x + p.lado * 8.0)),
                Suceso::Tic => efectos.push(Efecto::Suena(Sonido::Clic, p.x + p.lado * 8.0)),
                Suceso::Gana => {}
                Suceso::Pierde(_) => efectos.push(Efecto::Suena(Sonido::Bum, p.x + p.lado * 8.0)),
            }
        }
    }

    /// Lo que conviene hacer con la bola que antes lo necesite.
    fn aconsejar(&self, reflejos: f32) -> Option<Consejo> {
        let todos = (0..self.t.bolas().len()).filter_map(|i| self.t.consejo(i, reflejos));
        let (rayas, solas): (Vec<Consejo>, Vec<Consejo>) = todos.partition(|c| matches!(c, Consejo::Raya { .. }));
        rayas.first().or(solas.first()).copied()
    }

    fn ensenar(&mut self, c: Consejo) {
        let (Consejo::Raya { bola, .. } | Consejo::Deja { bola, .. }) = c;
        let mut camino = self.t.camino(bola, 3.0);
        if let Consejo::Raya { desde, hasta, .. } = c {
            // Hasta la raya, que es donde va a cambiar.
            let medio = ((desde.0 + hasta.0) / 2.0, (desde.1 + hasta.1) / 2.0);
            let llega = camino.iter().position(|en| lejos(*en, medio) < RADIO + GROSOR + 0.12);
            camino.truncate(llega.map_or(camino.len(), |i| i + 1));
        }
        self.pista = Some((c, camino, 0.0));
    }

    /// Con la guía, se para todo cuando hace falta una raya.
    fn mirar_por_la_guia(&mut self, dt: f32, efectos: &mut Vec<Efecto>) {
        self.mira -= dt;
        if self.mira > 0.0 || self.t.bolas().is_empty() {
            return;
        }
        self.mira = MIRA;
        match self.aconsejar(0.7) {
            Some(c @ Consejo::Raya { .. }) => {
                self.ensenar(c);
                self.van_solas = false;
                efectos.extend([Efecto::Turno, Efecto::Suena(Sonido::Pista, 0.0)]);
            }
            Some(_) if !self.van_solas => {
                self.van_solas = true;
                efectos.push(Efecto::Turno);
            }
            _ => {}
        }
    }

    /// Si la raya que se acaba de dibujar hace lo mismo que la de puntos.
    fn bien_dibujada(&self) -> bool {
        let Some((Consejo::Raya { desde, hasta, .. }, _, _)) = &self.pista else { return true };
        let Some(r) = self.t.rayas().last() else { return false };
        let (a, b) = (r.puntos[0], *r.puntos.last().expect("tiene dos puntos"));
        let cerca = |a: Punto, b: Punto| lejos(a, *desde) < 1.3 && lejos(b, *hasta) < 1.3;
        cerca(a, b) || cerca(b, a)
    }

    fn pintar_las_bolas(&self, p: &Plano, c: &mut Cuadro, ver: f32) {
        for h in &self.hundidas {
            let t = h.lleva / SE_HUNDE;
            let radio = RADIO * p.lado * (1.0 - 0.50 * suave(t * 1.1));
            let centro = p.en((h.centro.0 + h.en.0, h.centro.1 + h.en.1));
            let opaca = ver * (5.0 * (1.0 - t)).min(1.0);
            let medio = (radio, radio);
            c.pieza(Pieza { centro, medio, realce: 0.92 * suave(t * 1.15), opaca, ..bola(h.color, h.rueda.giro) });
        }
        for (b, r) in self.t.bolas().iter().zip(&self.ruedas) {
            // Al salir, sube desde lo hondo de la boca.
            let sube = suave(b.edad / ASOMA);
            let radio = RADIO * p.lado * (0.62 + 0.38 * sube);
            let en = p.en(r.en);
            let baja = (en.0 + radio * 0.34 * sube, en.1 + radio * 0.46 * sube);
            sombra(c, baja, radio * 0.92, radio * 0.42, 0.42 * ver * sube);
            let realce = 0.75 * (1.0 - sube);
            c.pieza(Pieza { centro: en, medio: (radio, radio), realce, opaca: ver, ..bola(b.color, r.giro) });
        }
    }
}

fn bola(color: Color, giro: [f32; 4]) -> Pieza {
    let [cr, cg, cb] = tono(color);
    Pieza { clase: Clase::Bola, tinte: [cr, cg, cb, 1.0], cara: giro, ..BASE }
}

fn sombra(c: &mut Cuadro, centro: (f32, f32), medio: f32, blanda: f32, fuerza: f32) {
    let tinte = [0.10, 0.09, 0.22, fuerza];
    c.pieza(Pieza { clase: Clase::Sombra, centro, medio: (medio, medio), radio: blanda, tinte, ..BASE });
}

/// Un trazo de tinta mojada. `gorda` es lo que mide de grueso en cada punto, en veces lo normal.
fn pintar_raya(c: &mut Cuadro, p: &Plano, puntos: &[Punto], gorda: &dyn Fn(usize) -> f32, opaca: f32) {
    let tramo = |c: &mut Cuadro, a: Punto, b: Punto, medio: f32, sube: f32, tinte: [f32; 4]| {
        let ((ax, ay), (bx, by)) = (p.en(a), p.en(b));
        let (dx, dy) = (bx - ax, by - ay);
        c.pieza(Pieza {
            clase: Clase::Liso,
            centro: ((ax + bx) / 2.0 - sube, (ay + by) / 2.0 - sube),
            medio: (dx.hypot(dy) / 2.0 + medio, medio),
            radio: medio,
            giro: dy.atan2(dx),
            tinte,
            opaca,
            ..BASE
        });
    };
    // Empieza y acaba en punta, como la de una pluma.
    let medio = |i: usize| {
        let punta = i.min(puntos.len() - 1 - i).min(3) as f32 / 3.0;
        GROSOR * p.lado * (0.55 + 0.45 * punta) * gorda(i)
    };
    for (grosor, sube, tinte) in [
        (1.0, 0.0, con(TINTA, 1.0)),
        // El brillo de lo que aún está mojado.
        (0.34, 0.32, con([0.26, 0.35, 0.69], 1.0)),
    ] {
        for (i, t) in puntos.windows(2).enumerate() {
            let medio = (medio(i) + medio(i + 1)) / 2.0;
            if medio > 0.3 {
                tramo(c, t[0], t[1], (medio * grosor).max(0.6), medio * sube, tinte);
            }
        }
    }
}

/// Una raya que se va: se comba donde le han dado, salpica, y desde ahí se va recogiendo.
fn pintar_borrada(c: &mut Cuadro, p: &Plano, b: &Borrada, t: f32, opaca: f32) {
    let Some((en, empuje)) = b.golpe else {
        return pintar_raya(c, p, &b.raya.puntos, &|_| 1.0 - t / SE_BORRA, opaca);
    };
    let comba = 0.55 * ((t / 0.13).min(1.0) * std::f32::consts::PI).sin();
    let puntos: Vec<Punto> = b
        .raya
        .puntos
        .iter()
        .map(|q| {
            let k = comba * (-lejos(*q, en).powi(2) / 0.45).exp();
            (q.0 + empuje.0 * k, q.1 + empuje.1 * k)
        })
        .collect();
    let gorda = |i: usize| {
        let lleva = (t - 0.05 - 0.012 * lejos(b.raya.puntos[i], en)) / 0.18;
        1.0 - suave(lleva)
    };
    pintar_raya(c, p, &puntos, &gorda, opaca);
    let t = t / SE_BORRA;
    for i in 0..7 {
        // Gotas, hacia donde iba la bola.
        let abre = (i as f32 - 3.0) * 0.34;
        let (s, k) = abre.sin_cos();
        let d = (empuje.0 * k - empuje.1 * s, empuje.0 * s + empuje.1 * k);
        let corre = (0.55 + 0.32 * ((i * 5) % 7) as f32 / 3.0) * (1.0 - (1.0 - t) * (1.0 - t));
        let medio = p.lado * (0.045 + 0.012 * ((i * 3) % 4) as f32) * (1.0 - t);
        let centro = p.en((en.0 + d.0 * corre, en.1 + d.1 * corre));
        let gota = Pieza { clase: Clase::Liso, centro, medio: (medio, medio), radio: medio, ..BASE };
        c.pieza(Pieza { tinte: con(TINTA, 1.0), opaca, ..gota });
    }
}

fn bloque(color: [f32; 3], tipo: u8, i: usize) -> Pieza {
    let [r, g, b] = color;
    let cara = [tipo as f32, (i * 37 % 100) as f32 / 100.0, 0.0, 0.0];
    Pieza { clase: Clase::Bloque, tinte: [r, g, b, 1.0], cara, ..BASE }
}

/// Una casilla del tablero. `presente` es lo que se ve de un muro de reloj, o por dónde van las marcas de una cuesta.
fn pintar_celda(c: &mut Cuadro, caja: Caja, celda: Celda, i: usize, presente: f32, destello: f32, opaca: f32) {
    let (color, tipo) = match celda {
        Celda::Nada => return,
        Celda::Muro => (PORCELANA, 0),
        Celda::Grieta(Color::Gris) => ([0.86, 0.86, 0.91], 1),
        Celda::Grieta(color) => (tono(color), 1),
        Celda::Pintura(color) => (tono(color), 2),
        Celda::Filtro(color) => (tono(color), 3),
        Celda::Cerrojo(color) => (tono(color), 4),
        Celda::Reloj(_) => (RELOJ, 5),
        Celda::Flecha(..) => (FLECHA, 6),
        Celda::Cuesta(..) => (CUESTA, 7),
    };
    let giro = match celda {
        Celda::Flecha(dx, dy) | Celda::Cuesta(dx, dy) => (dy as f32).atan2(dx as f32),
        _ => 0.0,
    };
    let mut pieza = bloque(color, tipo, i);
    pieza.cara[2] = destello;
    let lado = caja.w * if tipo >= 6 { 1.0 } else { 0.965 };
    let medio = (lado / 2.0, lado / 2.0);
    c.pieza(Pieza { centro: caja.centro(), medio, radio: caja.w * 0.10, giro, realce: presente, opaca, ..pieza });
}

fn pintar_hoyo(c: &mut Cuadro, caja: Caja, color: Color, realce: f32, opaca: f32) {
    let [r, g, b] = tono(color);
    let (medio, tinte) = ((caja.w * 0.485, caja.h * 0.485), [r, g, b, 1.0]);
    c.pieza(Pieza {
        clase: Clase::Hoyo,
        centro: caja.centro(),
        medio,
        radio: caja.w * 0.07,
        tinte,
        realce,
        opaca,
        ..BASE
    });
}

/// Un trozo de tablero, para el menú de juegos.
pub(crate) fn tablero_de_muestra(c: &mut Cuadro, caja: Caja, sobre: f32, opaca: f32) {
    let (ancho, alto) = (PLANOS_DE_MUESTRA[0].len(), PLANOS_DE_MUESTRA.len());
    let lado = (caja.w * 0.86 / ancho as f32).min(caja.h * 0.96 / alto as f32).floor();
    let (w, h) = (lado * ancho as f32, lado * alto as f32);
    let p = Plano { x: (caja.centro().0 - w / 2.0).round(), y: (caja.centro().1 - h / 2.0).round(), lado };
    let losa = Caja::new(p.x, p.y, w, h);
    let (centro, medio) = (losa.centro(), (w / 2.0 + lado * 0.16, h / 2.0 + lado * 0.16));
    let negra = [0.0, 0.0, 0.0, 0.62];
    let abajo = (centro.0, centro.1 + lado * 0.24);
    c.pieza(Pieza { clase: Clase::Sombra, centro: abajo, medio, radio: lado * 0.5, tinte: negra, opaca, ..BASE });
    let [r, g, b] = PLIEGO;
    let tinte = [r, g, b, 1.0];
    c.pieza(Pieza { clase: Clase::Papel, centro, medio, radio: lado * 0.2, tinte, hondo: (lado, 0.0), opaca, ..BASE });
    for (y, fila) in PLANOS_DE_MUESTRA.iter().enumerate() {
        for (x, letra) in fila.bytes().enumerate() {
            let celda = match letra {
                b'#' => Celda::Muro,
                b'a' => Celda::Grieta(Color::Naranja),
                _ => Celda::Nada,
            };
            pintar_celda(c, p.caja(x, y, 1.0), celda, y * 31 + x, 1.0, 0.0, opaca);
            let color = match letra {
                b'1' => Color::Celeste,
                b'2' => Color::Naranja,
                _ => continue,
            };
            pintar_hoyo(c, p.caja(x, y, 2.0), color, 0.25 * sobre, opaca);
        }
    }
    let arco: Vec<Punto> = (0..=14).map(|i| i as f32 / 14.0).map(|t| (3.9 + t * 1.9, 3.95 - 1.2 * t * t)).collect();
    pintar_raya(c, &p, &arco, &|_| 1.0, opaca);
    let radio = RADIO * lado;
    for (x, y, color) in
        [(4.0 + 0.5 * sobre, 2.5 - 0.35 * sobre, Color::Celeste), (7.6, 3.6 - 0.5 * sobre, Color::Naranja)]
    {
        let en = p.en((x, y));
        sombra(c, (en.0 + radio * 0.34, en.1 + radio * 0.46), radio * 0.92, radio * 0.42, 0.42 * opaca);
        let [r, g, b] = tono(color);
        let (cara, tinte) = (girada((0.5, 0.86), 0.6 + x + sobre), [r, g, b, 1.0]);
        c.pieza(Pieza { clase: Clase::Bola, centro: en, medio: (radio, radio), tinte, cara, opaca, ..BASE });
    }
}

impl Aparte for MesaDeTintero {
    #[cfg(test)]
    fn de_tintero(&self) -> Option<&MesaDeTintero> {
        Some(self)
    }

    fn modo(&self) -> usize {
        modo_de_tintero(self.t.nivel)
    }

    fn numero(&self) -> u64 {
        self.t.numero
    }

    fn segundos(&self) -> u32 {
        self.segundos
    }

    fn tic(&mut self) {
        if !self.en_pausa() {
            self.segundos += 1;
        }
    }

    fn jugadas(&self) -> usize {
        self.t.metidas() as usize
    }

    fn en_pausa(&self) -> bool {
        self.parada || self.pista.is_some()
    }

    fn visto(&self) -> bool {
        self.fin_visto >= FINAL
    }

    fn desenlace(&self) -> Option<Fin> {
        let fin = self.t.fin()?;
        let puntos = self.t.puntos();
        let lineas = match fin {
            None => {
                let sobran = cuantas(self.t.queda().ceil() as i64, "punto", "puntos");
                vec![format!("{} puntos", miles(puntos as i64)), format!("{sobran} por el tiempo que sobraba")]
            }
            Some(Motivo::Color(bola, hoyo)) => {
                vec![format!("La bola {} ha caído en el hoyo {}", bola.de_bola(), hoyo.de_hoyo())]
            }
            Some(Motivo::Tiempo) => {
                let faltan = self.t.nivel.bolas() as i64 - self.t.metidas() as i64;
                let verbo = if faltan == 1 { "Faltaba" } else { "Faltaban" };
                vec![format!("{verbo} {} por meter", cuantas(faltan, "bola", "bolas"))]
            }
        };
        let titulo = match fin {
            None => "Todas en su sitio",
            Some(Motivo::Color(..)) => "Ese no era su hoyo",
            Some(Motivo::Tiempo) => "Se acabó el tiempo",
        };
        Some(Fin { ganada: fin.is_none(), empate: false, titulo, puntos: Some(puntos), lineas })
    }

    fn escrita(&self) -> String {
        format!("{} {}", self.segundos, self.t.escrito())
    }

    fn avance(&self) -> f32 {
        self.t.metidas() as f32 / self.t.nivel.bolas() as f32
    }

    fn estado(&self) -> ([f32; 3], String) {
        if self.parada && self.empezada {
            return (ORO, "En pausa".into());
        }
        ([0.36, 0.90, 0.56], self.t.nivel.nombre().into())
    }

    fn datos(&self) -> Vec<Dato> {
        vec![
            Dato { que: "Bolas", cuanto: format!("{} de {}", self.t.metidas(), self.t.nivel.bolas()), molde: "0 de 0" },
            Dato { que: "Muros rotos", cuanto: self.t.rotos().to_string(), molde: "00" },
            Dato { que: "Puntos", cuanto: miles(self.t.puntos() as i64), molde: "00.000" },
        ]
    }

    fn entrada(&mut self, _: &Ventana) {
        self.llega = 0.0;
    }

    fn asentar(&mut self, _: &Ventana) {
        self.llega = 1.0;
    }

    fn mover(&mut self, v: &Ventana, dt: f32, efectos: &mut Vec<Efecto>) -> bool {
        self.ahora += dt;
        let mut movido = self.llega < 1.0;
        self.llega = (self.llega + dt / 0.55).min(1.0);
        self.guino = (self.guino - dt).max(0.0);
        movido |= self.guino > 0.0;
        if self.empezada && !self.guiada && !std::mem::replace(&mut self.contada, true) {
            efectos.push(Efecto::Empieza);
        }
        if !v.atendida && self.empezada && !self.guiada && self.t.fin().is_none() {
            // Se ha ido a otra ventana: que no le pase nada mientras.
            self.parada = true;
        }
        if let Some(p) = &mut self.pista {
            p.2 += dt;
            movido = true;
            if p.2 > DURA_LA_PISTA && !self.guiada {
                self.pista = None;
            }
        }
        let p = self.plano(v);
        if self.t.dibujando() {
            match v.raton.and_then(|r| p.punto(r)) {
                Some(en) => self.t.sigue(en),
                // Al salirse del tablero se levanta la pluma.
                None => {
                    self.suelta(v, efectos);
                }
            }
            movido = true;
        }
        if self.rueda(v) {
            let sucesos = self.t.avanza(dt);
            self.contar(sucesos, &p, efectos);
            self.girar(dt);
            if self.guiada && self.t.fin().is_none() {
                self.mirar_por_la_guia(dt, efectos);
            }
            movido = true;
        } else if self.ruedas.len() != self.t.bolas().len() {
            self.girar(0.0);
        }
        movido |= self.mover_lo_que_se_va(dt);
        if self.t.fin().is_some() && self.fin_visto < FINAL {
            self.fin_visto += dt;
            return true;
        }
        movido
    }

    fn pintar(&self, v: &Ventana, c: &mut Cuadro) {
        let p = self.plano(v);
        let ver = suave(self.llega * 2.2);
        let todo = Caja::new(p.x, p.y - CABECERA * p.lado, p.lado * LADO as f32, p.lado * (LADO as f32 + CABECERA));
        let marco = todo.crece(p.lado * 0.14);
        let (centro, medio) = (marco.centro(), (marco.w / 2.0, marco.h / 2.0));
        let negra = [0.0, 0.0, 0.0, 0.66];
        let abajo = (centro.0, centro.1 + 0.9 * v.u);
        c.pieza(Pieza {
            clase: Clase::Sombra,
            centro: abajo,
            medio,
            radio: 2.4 * v.u,
            tinte: negra,
            opaca: ver,
            ..BASE
        });
        let radio = p.lado * 0.26;
        c.pieza(Pieza { clase: Clase::Barra, centro, medio, radio, realce: 0.62, opaca: ver, ..BASE });
        let suelo = Caja::new(p.x, p.y, todo.w, p.lado * LADO as f32);
        let (centro, medio) = (suelo.centro(), (suelo.w / 2.0, suelo.h / 2.0));
        let ([r, g, b], hondo) = (PLIEGO, (p.lado, 0.0));
        let tinte = [r, g, b, 1.0];
        let radio = p.lado * 0.12;
        c.pieza(Pieza { clase: Clase::Papel, centro, medio, radio, tinte, hondo, opaca: ver, ..BASE });

        // La boca por la que salen.
        for (x, y) in self.t.entradas() {
            let caja = p.caja(*x, *y, 1.0);
            let (x, y) = caja.centro();
            let pronto = self.t.falta().map_or(0.0, |f| (1.0 - f / 1.2).clamp(0.0, 1.0));
            let medio = p.lado * 0.40;
            for (lado, tinte) in [
                (medio, [0.55, 0.53, 0.68, ver]),
                (medio * 0.86, [0.93, 0.93, 0.97, ver]),
                (medio * (0.50 + 0.30 * pronto), [0.06, 0.06, 0.12, ver]),
            ] {
                c.pieza(Pieza { clase: Clase::Liso, centro: (x, y), medio: (lado, lado), radio: lado, tinte, ..BASE });
            }
        }
        for h in self.t.hoyos() {
            let cerca = self.t.bolas().iter().filter(|b| b.color == h.color).map(|b| lejos(b.p, h.centro()));
            let cerca = cerca.fold(9.0f32, f32::min);
            let senala = self.pista.as_ref().is_some_and(|(c, _, _)| {
                let (Consejo::Raya { hoyo, .. } | Consejo::Deja { hoyo, .. }) = c;
                self.t.hoyos()[*hoyo] == *h
            });
            let late = 0.5 + 0.5 * (self.ahora * 5.0).cos();
            let realce = if senala { 0.45 + 0.45 * late } else { 0.45 * (1.0 - cerca / 2.6).clamp(0.0, 1.0) };
            pintar_hoyo(c, p.caja(h.en.0, h.en.1, 2.0), h.color, realce, ver);
        }
        // Primero las sombras, para que no caigan unas encima de otras.
        let celda = |i: usize| (i % LADO, i / LADO, self.t.celda(i % LADO, i / LADO));
        let en_pie = |i: usize| {
            let (x, y, que) = celda(i);
            let llega = suave((self.llega * 1.9 - (x + y) as f32 / (2 * LADO) as f32) / 0.6);
            let hay = match que {
                Celda::Nada | Celda::Flecha(..) | Celda::Cuesta(..) => 0.0,
                Celda::Reloj(fase) => self.relojes[fase as usize],
                Celda::Filtro(_) => 0.5,
                _ => 1.0,
            };
            (llega, hay)
        };
        for i in 0..LADO * LADO {
            let ((x, y, _), (llega, hay)) = (celda(i), en_pie(i));
            if hay > 0.0 && (1..LADO - 1).contains(&x) && (1..LADO - 1).contains(&y) {
                let (cx, cy) = p.caja(x, y, 1.0).centro();
                sombra(c, (cx + p.lado * 0.10, cy + p.lado * 0.14), p.lado * 0.45, p.lado * 0.13, 0.36 * hay * llega);
            }
        }
        // El borde es un marco de una pieza, que da sombra por arriba y por la izquierda.
        let (n, grueso) = (LADO as f32 * p.lado, p.lado * 0.965);
        let canto = p.lado - grueso;
        let (largo, corto, baja) = (n / 2.0 - p.lado * 0.5, p.lado * 0.45, p.lado * 0.12);
        for (centro, medio) in [
            ((p.x + n / 2.0, p.y + p.lado * 0.5 + baja), (largo, corto)),
            ((p.x + p.lado * 0.5 + baja, p.y + n / 2.0), (corto, largo)),
        ] {
            let tinte = [0.10, 0.09, 0.22, 0.36 * ver];
            c.pieza(Pieza { clase: Clase::Sombra, centro, medio, radio: p.lado * 0.13, tinte, ..BASE });
        }
        for (x, y, w, h) in [
            (0.0, 0.0, n, grueso),
            (0.0, n - grueso, n, grueso),
            (0.0, grueso + canto, grueso, n - 2.0 * p.lado),
            (n - grueso, grueso + canto, grueso, n - 2.0 * p.lado),
        ] {
            let caja = Caja::new(p.x + x, p.y + y, w, h);
            let (centro, medio) = (caja.centro(), (w / 2.0, h / 2.0));
            c.pieza(Pieza { centro, medio, radio: p.lado * 0.10, realce: 1.0, opaca: ver, ..bloque(PORCELANA, 0, 0) });
        }
        for i in 0..LADO * LADO {
            let ((x, y, que), (llega, hay)) = (celda(i), en_pie(i));
            if x == 0 || y == 0 || x + 1 == LADO || y + 1 == LADO {
                continue;
            }
            let caja = p.caja(x, y, 1.0);
            let caja = caja.crece(-p.lado * 0.5 * (1.0 - llega));
            // Las marcas de las cuestas corren hacia abajo mientras corre el tiempo.
            let hay = if matches!(que, Celda::Cuesta(..)) { 1.0 - (self.t.queda() * 1.3).fract() } else { hay };
            let golpe = self.golpes.iter().map(|(en, t, fuerza)| {
                let (dx, dy) = (en.0 - x as f32 - 0.5, en.1 - y as f32 - 0.5);
                if dx.abs() < 0.62 && dy.abs() < 0.62 {
                    (0.10 + 0.50 * fuerza) * (1.0 - t / 0.22)
                } else {
                    0.0
                }
            });
            pintar_celda(c, caja, que, i, hay, golpe.fold(0.0, f32::max), llega);
        }
        for (en, t, fuerza) in &self.golpes {
            // Un destello donde ha dado.
            let (medio, va) = (p.lado * (0.16 + 0.9 * t), 1.0 - t / 0.22);
            let tinte = [1.0, 1.0, 1.0, (0.25 + 0.65 * fuerza) * va];
            let radio = p.lado * 0.22;
            c.pieza(Pieza { clase: Clase::Sombra, centro: p.en(*en), medio: (medio, medio), radio, tinte, ..BASE });
        }
        for (x, y, color, t) in &self.rotos {
            // Se parte en cuatro trozos que se apartan.
            let t = t / SE_ROMPE;
            let (cx, cy) = p.caja(*x, *y, 1.0).centro();
            for (dx, dy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0f32)] {
                let aparta = p.lado * (0.24 + 0.34 * t);
                let lado = p.lado * 0.46 * (1.0 - 0.6 * t);
                let trozo = Caja::new(cx + dx * aparta - lado / 2.0, cy + dy * aparta - lado / 2.0, lado, lado);
                pintar_celda(c, trozo, Celda::Grieta(*color), x * 7 + y, 1.0, 0.3 * (1.0 - t), 1.0 - t);
            }
        }
        for (i, r) in self.t.rayas().iter().enumerate() {
            let mut puntos = r.puntos.clone();
            if self.t.dibujando() && i + 1 == self.t.rayas().len() {
                // Lo último, hasta la pluma.
                puntos.push(r.punta);
            }
            pintar_raya(c, &p, &puntos, &|_| 1.0, ver);
        }
        for (b, t) in &self.borradas {
            pintar_borrada(c, &p, b, *t, ver);
        }
        if let Some((consejo, camino, t)) = &self.pista {
            self.pintar_la_pista(&p, c, consejo, camino, *t);
        }
        self.pintar_las_bolas(&p, c, ver);
        // La punta de la pluma.
        if let Some(en) = v.raton.filter(|r| !self.parada && p.punto(*r).is_some() && self.t.fin().is_none()) {
            let medio = GROSOR * p.lado * 1.15;
            let punta = Pieza { clase: Clase::Liso, centro: en, medio: (medio, medio), radio: medio, ..BASE };
            c.pieza(Pieza { tinte: con(TINTA, 0.9), ..punta });
        }
    }

    fn letreros(&self, v: &Ventana, p: &mut Pluma) {
        let plano = self.plano(v);
        let (caja, lado) = (plano.cabecera(), plano.lado);
        let medio = caja.centro().1 - lado * 0.04;
        let opaca = std::mem::replace(&mut p.opaca, suave(self.llega * 2.2));
        // Las que esperan, en un tubo oscuro.
        let n = self.t.nivel.bolas();
        let tubo = Caja::new(caja.x + lado * 0.3, medio - lado * 0.46, lado * (0.35 + 0.80 * n as f32), lado * 0.92);
        p.liso(tubo, tubo.h / 2.0, [0.0, 0.0, 0.02, 0.62]);
        p.borde(tubo, tubo.h / 2.0, 1.2 * v.escala, con(BLANCO, 0.16));
        let saliendo = self.t.falta().map_or(0.0, |f| (1.0 - f / 1.2).clamp(0.0, 1.0));
        for (i, color) in self.t.cola().iter().enumerate() {
            let x = tubo.x + lado * (0.575 + 0.80 * i as f32) - if i == 0 { lado * 0.25 * saliendo } else { 0.0 };
            let [r, g, b] = tono(*color);
            // La misma que se verá al salir.
            let cual = n - self.t.cola().len() + i + 1;
            let (cara, tinte) = (girada((0.6, 0.8), 0.7 + 1.7 * cual as f32), [r, g, b, 1.0]);
            let radio = lado * 0.33;
            let bola = Pieza { clase: Clase::Bola, tinte, cara, ..BASE };
            p.pieza(Caja::new(x - radio, medio - radio, radio * 2.0, radio * 2.0), bola);
        }
        // El tiempo, en rojo cuando aprieta.
        let queda = self.t.queda().ceil() as i64;
        let poco = queda <= 20;
        let reloj = Caja::new(caja.x + caja.w - lado * 2.35, medio - lado * 0.46, lado * 2.05, lado * 0.92);
        let late = if poco { 0.5 + 0.5 * (self.t.queda() * std::f32::consts::TAU).cos() } else { 0.0 };
        let fondo = if poco { [0.80 + 0.15 * late, 0.10, 0.07] } else { [0.62, 0.10, 0.09] };
        p.liso(reloj, lado * 0.22, con(fondo, 1.0));
        p.borde(reloj, lado * 0.22, 1.2 * v.escala, con(BLANCO, 0.22));
        let cuerpo = lado * 0.62;
        let x = reloj.centro().0;
        p.al_centro(&format!("{}:{:02}", queda / 60, queda % 60), x, medio, cuerpo, Peso::Fuerte, con(BLANCO, 1.0));
        // Entre medias, el botón de parar.
        if self.t.fin().is_none() && !self.guiada && self.empezada {
            let boton = Caja::new(reloj.x - lado * 1.22, medio - lado * 0.46, lado * 0.92, lado * 0.92);
            let sobre = p.zona(boton, Orden::Toca(0));
            p.liso(boton, boton.h / 2.0, con(BLANCO, if sobre { 0.24 } else { 0.10 }));
            let que = if self.parada { icono::DESPUES } else { icono::PARAR };
            p.icono(que, boton.centro(), lado * 0.46, con(MARFIL, 1.0));
        }
        p.opaca = opaca;
        for (puntos, color, en, t) in self.sumas.iter().filter(|s| s.0 > 0) {
            let t = t / SUBE;
            let (x, y) = plano.en((en.0, en.1 - 1.15 - 0.9 * (1.0 - (1.0 - t) * (1.0 - t))));
            let a = (2.6 * (1.0 - t)).min(1.0);
            let cuerpo = lado * 0.86;
            let claro = tono(*color).map(|c| 0.55 + 0.45 * c);
            for (d, tinte) in [(0.05, con([0.05, 0.04, 0.12], a * 0.8)), (0.0, con(claro, a))] {
                p.al_centro(&format!("+{puntos}"), x + cuerpo * d, y + cuerpo * d, cuerpo, Peso::Fuerte, tinte);
            }
        }
        if self.parada && self.t.fin().is_none() && !v.tapada {
            self.letrero_de_pausa(&plano, v, p);
        }
    }

    fn viva(&self, v: &Ventana) -> bool {
        self.parada && v.raton.is_some_and(|r| self.plano(v).punto(r).is_some())
    }

    fn aprieta(&mut self, v: &Ventana) {
        let Some(en) = v.raton.and_then(|r| self.plano(v).punto(r)).filter(|_| self.t.fin().is_none()) else { return };
        if self.parada {
            (self.parada, self.empezada) = (false, true);
            return;
        }
        if !self.guiada {
            self.pista = None;
        }
        self.t.apoya(en);
    }

    fn suelta(&mut self, v: &Ventana, efectos: &mut Vec<Efecto>) {
        if let Some(en) = v.raton.and_then(|r| self.plano(v).punto(r)) {
            self.t.sigue(en);
        }
        if !self.t.levanta() {
            return;
        }
        let x = v.raton.map_or(v.tam.0 / 2.0, |r| r.0);
        if self.guiada {
            let buena = self.bien_dibujada();
            if let Some((Consejo::Raya { desde, hasta, .. }, _, _)) = self.pista.clone() {
                // La de verdad, que la mano tiembla.
                let medio = self.t.rayas().last().map(|r| r.puntos[r.puntos.len() / 2]);
                if let Some(medio) = medio {
                    self.t.borra(medio);
                }
                if !buena {
                    efectos.extend([
                        Efecto::Suena(Sonido::Fallo, x),
                        Efecto::Avisa("Casi. Repasa la línea de puntos, de una punta a la otra".into()),
                    ]);
                    return;
                }
                self.t.borradas();
                self.t.traza(desde, hasta);
                (self.pista, self.mira) = (None, MIRA);
                efectos.push(Efecto::Turno);
            }
        }
        efectos.extend([Efecto::Suena(Sonido::Roce, x), Efecto::Jugado]);
    }

    fn cancela(&mut self) {
        if self.t.dibujando() {
            self.t.levanta();
        }
        self.pista = self.pista.take().filter(|_| self.guiada);
    }

    fn toca(&mut self, _: u8, v: &Ventana, efectos: &mut Vec<Efecto>) {
        self.sigue(v, efectos);
    }

    fn sigue(&mut self, _: &Ventana, _: &mut Vec<Efecto>) {
        if self.guiada || self.t.fin().is_some() {
            return;
        }
        if self.pista.take().is_none() {
            self.parada = !self.parada;
            self.empezada = true;
        }
    }

    fn pista(&mut self) -> Option<(String, &'static str, Orden)> {
        if self.t.fin().is_some() {
            return None;
        }
        (self.parada, self.empezada) = (false, true);
        let Some(c) = self.aconsejar(0.35) else {
            let texto = match self.t.bolas().is_empty() {
                true => "Aún no ha salido ninguna bola. Vigila la boca redonda",
                false => "Ahora no veo una raya buena. Espera a que rebote",
            };
            return Some((texto.into(), "Seguir", Orden::Nada));
        };
        self.ensenar(c);
        let (Consejo::Raya { bola, .. } | Consejo::Deja { bola, .. }) = c;
        let color = self.t.bolas()[bola].color.de_bola();
        Some(match c {
            Consejo::Raya { .. } => (format!("Con esta raya, la bola {color} va a su hoyo"), "Dibújala", Orden::Hazla),
            Consejo::Deja { .. } => (format!("Deja la bola {color}: va sola a su hoyo"), "Seguir", Orden::Mazo),
        })
    }

    fn hazla(&mut self, v: &Ventana, efectos: &mut Vec<Efecto>) {
        if let Some((Consejo::Raya { desde, hasta, .. }, _, _)) = self.pista.take() {
            self.t.traza(desde, hasta);
            self.mira = MIRA;
            efectos.extend([Efecto::Suena(Sonido::Roce, v.tam.0 / 2.0), Efecto::Jugado, Efecto::Turno]);
        }
    }

    fn guina(&mut self) {
        self.guino = DURA_EL_GUINO;
    }

    fn derecho(&mut self, v: &Ventana, efectos: &mut Vec<Efecto>) -> bool {
        let Some((r, en)) = v.raton.and_then(|r| self.plano(v).punto(r).map(|p| (r, p))) else { return true };
        if !self.guiada && self.t.borra(en) {
            efectos.push(Efecto::Suena(Sonido::Roce, r.0));
        }
        false
    }

    fn leccion(&mut self, vistas: &mut Vec<Idea>) -> Leccion {
        let mut nueva = |idea: Idea| {
            let falta = !vistas.contains(&idea);
            if falta {
                vistas.push(idea);
            }
            falta
        };
        let Some((Consejo::Raya { bola, .. }, _, _)) = &self.pista else {
            return match self.t.bolas().last() {
                None => {
                    Leccion::Mira("Ahora sale una bola".into(), "Fíjate en la boca redonda: de ahí salen todas.".into())
                }
                Some(b) => Leccion::Mira(
                    format!("La bola {} va a su hoyo", b.color.de_bola()),
                    "Ahora no hay que hacer nada. Sigue con la vista a la que rueda.".into(),
                ),
            };
        };
        let color = self.t.bolas()[*bola].color;
        let titulo = format!("Dibuja la raya para la bola {}", color.de_bola());
        let texto = if nueva(Idea::Raya) {
            "He parado el tiempo. Mantén pulsado el ratón y repasa la línea de puntos: la bola rebotará en la tinta como en un espejo, y la raya se borrará."
        } else if nueva(Idea::SuColor) {
            "Cada bola tiene que caer en el hoyo de su color. Si cae en otro, se acaba la partida, así que a veces la raya sirve para apartarla."
        } else if nueva(Idea::Tiempo) {
            "Arriba están las que esperan y el tiempo que queda. Cada segundo que sobre son cinco puntos más, y las verdes y las naranjas son las que más valen."
        } else {
            "Repasa la línea de puntos antes de que llegue."
        };
        Leccion::Haz(titulo, texto.into())
    }

    fn parte(&self, v: &Ventana, cual: u8) -> Option<Caja> {
        let p = self.plano(v);
        Some(match cual {
            0 => {
                let (x, y) = *self.t.entradas().first()?;
                p.caja(x, y, 1.0)
            }
            1 => {
                let h = self.t.hoyos().first()?;
                p.caja(h.en.0, h.en.1, 2.0)
            }
            _ => p.cabecera(),
        })
    }
}

impl MesaDeTintero {
    /// Por dónde va la bola, y la raya que le conviene, en puntos.
    fn pintar_la_pista(&self, p: &Plano, c: &mut Cuadro, consejo: &Consejo, camino: &[Punto], t: f32) {
        let ver = (t / 0.2).min(1.0);
        let mut punto = |en: Punto, medio: f32, tinte: [f32; 4]| {
            let medio = medio * p.lado;
            c.pieza(Pieza {
                clase: Clase::Liso,
                centro: p.en(en),
                medio: (medio, medio),
                radio: medio,
                tinte,
                opaca: ver,
                ..BASE
            });
        };
        for (i, en) in camino.iter().enumerate().skip(2).step_by(2) {
            let va = 1.0 - i as f32 / camino.len().max(1) as f32;
            punto(*en, 0.05, [0.35, 0.33, 0.52, 0.30 + 0.5 * va]);
        }
        let Consejo::Raya { desde, hasta, .. } = consejo else { return };
        const PUNTOS: usize = 9;
        let corre = (t * 0.9).fract() * PUNTOS as f32;
        for i in 0..=PUNTOS {
            let x = i as f32 / PUNTOS as f32;
            let en = (desde.0 + (hasta.0 - desde.0) * x, desde.1 + (hasta.1 - desde.1) * x);
            let cerca = (-(i as f32 - corre).powi(2) / 2.0).exp();
            punto(en, 0.17 + 0.05 * cerca, [0.35, 0.65, 1.0, 0.35]);
            punto(en, 0.085 + 0.035 * cerca, [0.06, 0.30 + 0.25 * cerca, 0.90, 1.0]);
        }
    }

    fn letrero_de_pausa(&self, plano: &Plano, v: &Ventana, p: &mut Pluma) {
        let k = v.escala.max(v.u / 13.0);
        let (titulo, texto) = match self.empezada {
            true => ("En pausa", "Haz clic para seguir"),
            false => (self.t.nivel.nombre(), "Haz clic para empezar"),
        };
        let ancho = (p.ancho(titulo, 34.0 * k, Peso::Carta)).max(p.ancho(texto, 16.0 * k, Peso::Medio)) + 72.0 * k;
        let (x, y) = plano.en((LADO as f32 / 2.0, LADO as f32 / 2.0));
        let caja = Caja::new(x - ancho / 2.0, y - 56.0 * k, ancho, 112.0 * k);
        let opaca = std::mem::replace(&mut p.opaca, suave(self.llega * 3.0 - 2.0));
        p.cristal(caja, 18.0 * k, 0.8);
        p.al_centro(titulo, x, y - 18.0 * k, 34.0 * k, Peso::Carta, con(MARFIL, 1.0));
        let late = 0.80 + 0.20 * (self.ahora * 3.0).cos();
        p.al_centro(texto, x, y + 25.0 * k, 16.0 * k, Peso::Medio, con(ORO, late));
        p.opaca = opaca;
    }
}

/// Al rodar una vuelta entera en línea recta queda como estaba, y a media vuelta, del revés.
#[test]
fn las_bolas_ruedan_de_verdad() {
    let (giro, v) = (girada((0.6, 0.8), 0.9), (1.8, -2.4));
    let mut r = Rueda { cual: 0, en: (0.0, 0.0), giro, gira: Rueda::de(v) };
    let vuelta = std::f32::consts::TAU * RADIO / 3.0;
    let igual = |r: &Rueda| r.giro.iter().zip(giro).map(|(a, b)| a * b).sum::<f32>().abs();
    for i in 1..=200 {
        r.pasa(v, vuelta / 200.0);
        if i == 100 {
            assert!(igual(&r) < 0.02, "{}", igual(&r));
        }
    }
    assert!(igual(&r) > 0.999, "{}", igual(&r));
    // Tras un golpe tarda un poco en rodar hacia el otro lado.
    r.pasa((-1.8, 2.4), 0.02);
    assert!(r.gira[1] > 0.0 && r.gira[1] < Rueda::de(v)[1]);
}

#[cfg(test)]
impl MesaDeTintero {
    pub(crate) fn tintero(&self) -> &Tintero {
        &self.t
    }

    /// De dónde a dónde va la raya que se aconseja, en la ventana.
    pub(crate) fn raya_de_puntos(&self, v: &Ventana) -> Option<((f32, f32), (f32, f32))> {
        let p = self.plano(v);
        match &self.pista {
            Some((Consejo::Raya { desde, hasta, .. }, _, _)) => Some((p.en(*desde), p.en(*hasta))),
            _ => None,
        }
    }

    pub(crate) fn en_la_ventana(&self, en: Punto, v: &Ventana) -> (f32, f32) {
        self.plano(v).en(en)
    }
}
