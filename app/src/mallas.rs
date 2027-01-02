//! Las figuras en tres dimensiones: las piezas del ajedrez, las fichas, los dados y los tableros.
//! Aquí no hay ningún modelo cargado de fuera: las que son redondas salen de girar un perfil, como en un torno, y el
//! caballo de dar volumen a una silueta. La medida es una casilla y el suelo está en 0.

use std::f32::consts::{PI, TAU};

pub(crate) type V3 = [f32; 3];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Malla {
    Peon,
    Caballo,
    Alfil,
    Torre,
    Dama,
    Rey,
    /// La de las damas y el backgammon.
    Ficha,
    /// La corona que lleva encima una ficha que es dama.
    Corona,
    Dado,
    /// La cara de arriba del tablero, de lado 1.
    Tapa,
    /// El marco de las damas y del ajedrez, con lo de debajo.
    Marco,
    /// El del backgammon.
    Caja,
    /// La mesa, donde cae la sombra.
    Suelo,
}

pub(crate) const MALLAS: [Malla; 13] = [
    Malla::Peon,
    Malla::Caballo,
    Malla::Alfil,
    Malla::Torre,
    Malla::Dama,
    Malla::Rey,
    Malla::Ficha,
    Malla::Corona,
    Malla::Dado,
    Malla::Tapa,
    Malla::Marco,
    Malla::Caja,
    Malla::Suelo,
];

/// Medio lado de la parte que se juega, y lo que sobresale el marco.
pub(crate) const MEDIO: f32 = 4.0;
pub(crate) const BORDE: f32 = 0.62;
/// Lo alto que es el tablero.
pub(crate) const GRUESO: f32 = 0.42;
/// El backgammon por dentro: medio ancho, medio fondo y lo que suben las paredes.
pub(crate) const BG: (f32, f32) = (7.6, 5.4);
pub(crate) const PARED: f32 = 0.34;
/// La barra del medio y la pared de la bandeja de la derecha: dónde están y su medio ancho.
pub(crate) const BARRA: (f32, f32) = (-0.55, 0.45);
pub(crate) const BANDEJA: (f32, f32) = (6.15, 0.10);
/// Las fichas, en medio ancho y alto.
pub(crate) const FICHA: (f32, f32) = (0.40, 0.17);

impl Malla {
    /// Radio y altura de lo que se puede señalar con el ratón.
    pub fn bulto(self) -> (f32, f32) {
        match self {
            Malla::Peon => (0.27, 0.82),
            Malla::Caballo => (0.31, 1.12),
            Malla::Alfil => (0.28, 1.22),
            Malla::Torre => (0.31, 0.98),
            Malla::Dama => (0.31, 1.46),
            Malla::Rey => (0.32, 1.66),
            _ => FICHA,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Punto {
    pub en: V3,
    pub normal: V3,
}

#[derive(Default)]
pub(crate) struct Solido {
    pub puntos: Vec<Punto>,
    pub indices: Vec<u32>,
    /// Los mismos puntos, saltándose la mitad: para la sombra y el reflejo sobra.
    pub de_lejos: Vec<u32>,
}

pub(crate) fn resta(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(crate) fn suma(a: V3, b: V3, k: f32) -> V3 {
    [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k]
}

pub(crate) fn escalar(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(crate) fn cruz(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

pub(crate) fn unidad(a: V3) -> V3 {
    let n = escalar(a, a).sqrt();
    if n < 1e-9 {
        [0.0, 1.0, 0.0]
    } else {
        [a[0] / n, a[1] / n, a[2] / n]
    }
}

/// Un tramo suave del perfil: pasa por los puntos (radio, altura). Entre tramo y tramo queda una arista.
type Tramo<'a> = &'a [(f32, f32)];

/// Curva que pasa por los puntos sin picos.
fn por_la_curva(t: Tramo, x: f32) -> (f32, f32) {
    let n = t.len() - 1;
    let x = (x * n as f32).clamp(0.0, n as f32);
    let i = (x as usize).min(n - 1);
    let f = x - i as f32;
    let en = |i: isize| {
        // Fuera de los extremos se sigue recto.
        let lejos = |a: (f32, f32), b: (f32, f32)| (2.0 * a.0 - b.0, 2.0 * a.1 - b.1);
        match i {
            i if i < 0 => lejos(t[0], t[1]),
            i if i as usize > n => lejos(t[n], t[n - 1]),
            i => t[i as usize],
        }
    };
    let i = i as isize;
    let (a, b, c, d) = (en(i - 1), en(i), en(i + 1), en(i + 2));
    let mezcla = |a: f32, b: f32, c: f32, d: f32| {
        0.5 * (2.0 * b
            + (c - a) * f
            + (2.0 * a - 5.0 * b + 4.0 * c - d) * f * f
            + (3.0 * b - a - 3.0 * c + d) * f * f * f)
    };
    (mezcla(a.0, b.0, c.0, d.0).max(0.0), mezcla(a.1, b.1, c.1, d.1))
}

impl Solido {
    /// Una malla cuadriculada sobre una superficie dada por dos números de 0 a 1.
    fn superficie(&mut self, nu: usize, nv: usize, en: impl Fn(f32, f32) -> V3) {
        let base = self.puntos.len() as u32;
        let e = 0.002;
        for j in 0..=nv {
            for i in 0..=nu {
                let (u, v) = (i as f32 / nu as f32, j as f32 / nv as f32);
                // La normal sale de lo que cambia la superficie alrededor.
                let du = resta(en((u + e).min(1.0), v), en((u - e).max(0.0), v));
                let mut dv = resta(en(u, (v + e).min(1.0)), en(u, (v - e).max(0.0)));
                let mut normal = cruz(dv, du);
                if escalar(du, du) < 1e-10 {
                    // En la punta no hay vuelta que medir: se mira un poco antes.
                    let w = if v < 0.5 { v + 0.02 } else { v - 0.02 };
                    dv = resta(en(u, (w + e).min(1.0)), en(u, (w - e).max(0.0)));
                    normal = cruz(dv, resta(en((u + e).min(1.0), w), en((u - e).max(0.0), w)));
                }
                self.puntos.push(Punto { en: en(u, v), normal: unidad(normal) });
            }
        }
        let fila = nu as u32 + 1;
        for j in 0..nv as u32 {
            for i in 0..nu as u32 {
                let a = base + j * fila + i;
                self.indices.extend([a, a + fila, a + 1, a + 1, a + fila, a + fila + 1]);
            }
        }
        for j in (0..nv).step_by(2) {
            for i in (0..nu).step_by(2) {
                let en = |i: usize, j: usize| base + j.min(nv) as u32 * fila + i.min(nu) as u32;
                let (a, b, c, d) = (en(i, j), en(i + 2, j), en(i, j + 2), en(i + 2, j + 2));
                self.de_lejos.extend([a, c, b, b, c, d]);
            }
        }
    }

    /// Gira un perfil. `deforma` puede mover cada punto: así se abren la corona de la dama o la raja del alfil.
    fn torno(&mut self, vueltas: usize, tramos: &[Tramo], deforma: impl Fn(V3, f32) -> V3) {
        for t in tramos {
            // Las normales salen de la curva, así que con pocos pasos ya se ve redondo.
            let pasos = (t.len() - 1) * 2;
            self.superficie(vueltas, pasos, |u, v| {
                let ((r, y), g) = (por_la_curva(t, v), u * TAU);
                deforma([r * g.cos(), y, r * g.sin()], g)
            });
        }
    }

    /// Una caja con los cantos redondeados, centrada en `c`.
    fn caja(&mut self, c: V3, medio: V3, canto: f32, pasos: usize) {
        let dentro = [medio[0] - canto, medio[1] - canto, medio[2] - canto];
        for eje in 0..3 {
            for signo in [-1.0f32, 1.0] {
                let (a, b) = ((eje + 1) % 3, (eje + 2) % 3);
                // Más puntos cerca de los bordes, que es donde se curva.
                let en = |t: f32, lado: usize| {
                    let n = t * 2.0 - 1.0;
                    let curva = canto / medio[lado] * 1.2;
                    let m =
                        if n.abs() > 0.5 { 1.0 - (1.0 - n.abs()) * 2.0 * curva } else { n.abs() * 2.0 * (1.0 - curva) };
                    m * n.signum() * medio[lado]
                };
                let sentido = if signo > 0.0 { 1.0 } else { -1.0 };
                let redondea = |mut p: V3| {
                    let nucleo: V3 = std::array::from_fn(|i| p[i].clamp(-dentro[i], dentro[i]));
                    p = suma(nucleo, unidad(resta(p, nucleo)), canto);
                    [p[0] + c[0], p[1] + c[1], p[2] + c[2]]
                };
                self.superficie(pasos, pasos, |u, v| {
                    let u = if sentido > 0.0 { 1.0 - u } else { u };
                    let mut p = [0.0; 3];
                    (p[eje], p[a], p[b]) = (signo * medio[eje], en(u, a), en(v, b));
                    redondea(p)
                });
            }
        }
    }

    fn mover(&mut self, desde: usize, giro: f32, a: V3) {
        let (s, c) = giro.sin_cos();
        for p in &mut self.puntos[desde..] {
            for (v, mas) in [(&mut p.en, a), (&mut p.normal, [0.0; 3])] {
                *v = [v[0] * c + v[2] * s + mas[0], v[1] + mas[1], -v[0] * s + v[2] * c + mas[2]];
            }
        }
    }
}

fn igual(p: V3, _: f32) -> V3 {
    p
}

const VUELTAS: usize = 40;

/// El pie que comparten todas: un zócalo, una moldura y el tallo que sube hasta el collar.
fn pie(s: &mut Solido, r: f32, tallo: f32, alto: f32, collar: f32) {
    let zocalo = [(0.0, 0.0), (r - 0.05, 0.0), (r - 0.012, 0.004), (r, 0.022), (r, 0.062), (r - 0.018, 0.082)];
    let moldura = [(r - 0.030, 0.082), (r - 0.034, 0.112), (r - 0.062, 0.152), (r - 0.108, 0.178)];
    let anillo = [(r - 0.108, 0.178), (r - 0.096, 0.190), (r - 0.100, 0.206), (r - 0.122, 0.212)];
    let sube = [
        (r - 0.130, 0.212),
        (tallo + (r - 0.130 - tallo) * 0.42, 0.212 + (alto - 0.212) * 0.20),
        (tallo + (r - 0.130 - tallo) * 0.12, 0.212 + (alto - 0.212) * 0.52),
        (tallo, alto),
    ];
    let borde = [
        (tallo, alto),
        (collar * 0.90, alto + 0.008),
        (collar, alto + 0.026),
        (collar * 0.92, alto + 0.044),
        (tallo * 1.15, alto + 0.056),
    ];
    s.torno(VUELTAS, &[&zocalo[..2], &zocalo[1..], &moldura, &anillo, &sube, &borde], igual);
}

/// Una bola, como perfil: de abajo arriba.
fn bola(y: f32, r: f32) -> [(f32, f32); 9] {
    std::array::from_fn(|i| {
        let g = -PI * 0.42 + (PI * 0.92) * i as f32 / 8.0;
        (if i == 8 { 0.0 } else { r * g.cos() }, y + r * if i == 8 { 1.0 } else { g.sin() })
    })
}

fn peon() -> Solido {
    let mut s = Solido::default();
    pie(&mut s, 0.285, 0.078, 0.50, 0.158);
    s.torno(VUELTAS, &[&bola(0.672, 0.135)], igual);
    s
}

fn torre() -> Solido {
    let mut s = Solido::default();
    pie(&mut s, 0.325, 0.150, 0.66, 0.215);
    // El cuenco y el suelo de arriba.
    let cuenco = [(0.172, 0.716), (0.190, 0.745), (0.228, 0.782), (0.232, 0.83), (0.232, 0.862)];
    let dentro = [(0.232, 0.862), (0.165, 0.862)];
    let pozo = [(0.165, 0.862), (0.162, 0.835), (0.0, 0.835)];
    s.torno(VUELTAS, &[&cuenco, &dentro, &pozo[..2], &pozo[1..]], igual);
    // Seis almenas.
    for i in 0..6 {
        let en = (i as f32 + 0.5) * TAU / 6.0;
        let medio = TAU / 6.0 * 0.33;
        let (r0, r1, y0, y1) = (0.166, 0.232, 0.855, 0.958);
        // Un trozo de anillo: por fuera, por dentro, por arriba y los dos costados.
        let punto = |r: f32, g: f32, y: f32| [r * g.cos(), y, r * g.sin()];
        let g = |u: f32| en - medio + 2.0 * medio * u;
        s.superficie(6, 1, |u, v| punto(r1, g(u), y0 + (y1 - y0) * v));
        s.superficie(6, 1, |u, v| punto(r0, g(1.0 - u), y0 + (y1 - y0) * v));
        s.superficie(6, 1, |u, v| punto(r1 + (r0 - r1) * v, g(u), y1));
        s.superficie(1, 1, |u, v| punto(r0 + (r1 - r0) * u, en - medio, y0 + (y1 - y0) * v));
        s.superficie(1, 1, |u, v| punto(r1 + (r0 - r1) * u, en + medio, y0 + (y1 - y0) * v));
    }
    s
}

fn alfil() -> Solido {
    let mut s = Solido::default();
    pie(&mut s, 0.305, 0.080, 0.70, 0.172);
    let segundo = [(0.092, 0.756), (0.128, 0.766), (0.134, 0.780), (0.122, 0.794), (0.088, 0.802)];
    let mitra = [
        (0.080, 0.802),
        (0.132, 0.850),
        (0.152, 0.915),
        (0.142, 0.985),
        (0.106, 1.055),
        (0.060, 1.110),
        (0.028, 1.138),
    ];
    s.torno(VUELTAS, &[&segundo], igual);
    // La raja, inclinada y solo por un lado.
    let base = s.puntos.len();
    let corte = |p: V3, _: f32| {
        let lejos = (p[1] - 1.005) * 0.80 - p[0] * 0.60;
        let hondo = (1.0 - (lejos / 0.017).powi(4)).clamp(0.0, 1.0) * if p[0] > -0.02 { 1.0 } else { 0.0 };
        let k = 1.0 - 0.42 * hondo;
        [p[0] * k, p[1], p[2] * k]
    };
    s.superficie(64, 56, |u, v| {
        let ((r, y), g) = (por_la_curva(&mitra, v), u * TAU);
        corte([r * g.cos(), y, r * g.sin()], g)
    });
    s.mover(base, 0.5, [0.0; 3]);
    s.torno(28, &[&bola(1.168, 0.040)], igual);
    s
}

fn dama() -> Solido {
    let mut s = Solido::default();
    pie(&mut s, 0.345, 0.096, 0.88, 0.205);
    let segundo = [(0.110, 0.936), (0.152, 0.948), (0.158, 0.964), (0.144, 0.980), (0.104, 0.988)];
    s.torno(VUELTAS, &[&segundo], igual);
    // La copa se abre y acaba en nueve picos.
    let copa = [(0.098, 0.988), (0.112, 1.060), (0.142, 1.150), (0.186, 1.235), (0.222, 1.290)];
    let labio = [(0.222, 1.290), (0.206, 1.297), (0.186, 1.285)];
    let fondo = [(0.186, 1.285), (0.150, 1.262), (0.090, 1.268), (0.0, 1.330)];
    let picos = |p: V3, g: f32| {
        let arriba = ((p[1] - 1.20) / 0.09).clamp(0.0, 1.0);
        let r = (p[0] * p[0] + p[2] * p[2]).sqrt();
        let fuera = ((r - 0.13) / 0.05).clamp(0.0, 1.0);
        let onda = (g * 4.5).cos().abs();
        [p[0], p[1] + (onda.powf(0.75) - 0.62) * 0.058 * arriba * fuera, p[2]]
    };
    s.torno(108, &[&copa, &labio, &fondo], picos);
    s.torno(28, &[&bola(1.372, 0.058)], igual);
    s
}

fn rey() -> Solido {
    let mut s = Solido::default();
    pie(&mut s, 0.365, 0.108, 0.98, 0.222);
    let segundo = [(0.122, 1.036), (0.164, 1.048), (0.170, 1.064), (0.156, 1.080), (0.116, 1.088)];
    let copa = [(0.110, 1.088), (0.128, 1.170), (0.162, 1.260), (0.200, 1.335), (0.206, 1.352)];
    let labio = [(0.206, 1.352), (0.204, 1.372), (0.186, 1.380)];
    let tapa = [(0.186, 1.380), (0.150, 1.412), (0.086, 1.438), (0.036, 1.452), (0.030, 1.470)];
    s.torno(VUELTAS, &[&segundo, &copa, &labio, &tapa], igual);
    // La cruz: dos barras con los cantos suaves, de cara a los jugadores.
    s.caja([0.0, 1.560, 0.0], [0.028, 0.098, 0.031], 0.011, 6);
    s.caja([0.0, 1.578, 0.0], [0.028, 0.030, 0.082], 0.011, 6);
    s
}

/// La silueta del caballo mirando a la derecha: el hocico, la frente, las orejas, la crin y el pecho.
const SILUETA: [(f32, f32); 33] = [
    (-0.205, 0.245),
    (-0.232, 0.330),
    (-0.246, 0.430),
    (-0.244, 0.540),
    (-0.226, 0.650),
    (-0.196, 0.750),
    (-0.152, 0.840),
    (-0.098, 0.915),
    (-0.056, 0.962),
    (-0.046, 1.030),
    (-0.026, 1.092),
    (0.004, 1.040),
    (0.026, 0.985),
    (0.066, 0.958),
    (0.112, 0.910),
    (0.156, 0.852),
    (0.206, 0.790),
    (0.258, 0.732),
    (0.292, 0.682),
    (0.296, 0.632),
    (0.270, 0.594),
    (0.232, 0.580),
    (0.196, 0.596),
    (0.164, 0.622),
    (0.128, 0.634),
    (0.090, 0.622),
    (0.066, 0.596),
    (0.082, 0.540),
    (0.122, 0.470),
    (0.162, 0.395),
    (0.190, 0.320),
    (0.202, 0.245),
    (0.0, 0.225),
];

/// Distancia al borde de la silueta: positiva por dentro.
fn a_la_silueta(x: f32, y: f32) -> f32 {
    let (mut lejos, mut dentro) = (f32::MAX, false);
    for i in 0..SILUETA.len() {
        let (a, b) = (SILUETA[i], SILUETA[(i + 1) % SILUETA.len()]);
        let (ex, ey) = (b.0 - a.0, b.1 - a.1);
        let t = (((x - a.0) * ex + (y - a.1) * ey) / (ex * ex + ey * ey)).clamp(0.0, 1.0);
        let (dx, dy) = (x - a.0 - ex * t, y - a.1 - ey * t);
        lejos = lejos.min(dx * dx + dy * dy);
        if (a.1 > y) != (b.1 > y) && x < ex * (y - a.1) / ey + a.0 {
            dentro = !dentro;
        }
    }
    lejos.sqrt() * if dentro { 1.0 } else { -1.0 }
}

fn escalon(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Lo gordo que es el caballo en cada punto de la silueta, la mitad para cada lado.
fn grosor(x: f32, y: f32) -> f32 {
    let d = a_la_silueta(x, y);
    if d <= 0.0 {
        return d;
    }
    // El cuello es ancho abajo, la cabeza más fina y el hocico más todavía.
    let cabeza = escalon(0.58, 0.80, y);
    let hocico = escalon(0.10, 0.27, x) * escalon(0.52, 0.60, y);
    let gordo = (0.178 - 0.066 * cabeza) * (1.0 - 0.30 * hocico);
    let ancho = 0.125 - 0.035 * cabeza;
    let t = (1.0 - d / ancho).clamp(0.0, 1.0);
    let mut g = gordo * (1.0 - t * t).sqrt();
    // Las orejas, separadas en dos: por el medio se hunden.
    let oreja = escalon(0.955, 1.010, y);
    g *= 1.0 - 0.25 * oreja;
    // La crin: surcos en la parte de atrás del cuello.
    let crin = (1.0 - escalon(0.050, 0.100, d)) * (1.0 - escalon(-0.07, -0.01, x)) * escalon(0.34, 0.42, y);
    g += crin * (0.010 * ((y * 1.0 - x * 0.9) * 62.0).sin() + 0.008);
    // La quijada, el ojo y el ollar.
    let lejos = |cx: f32, cy: f32| ((x - cx).powi(2) + (y - cy).powi(2)).sqrt();
    g += 0.020 * (1.0 - escalon(0.0, 0.105, lejos(0.070, 0.715)));
    g -= 0.022 * (1.0 - escalon(0.010, 0.032, lejos(0.098, 0.838)));
    g += 0.016 * (1.0 - escalon(0.0, 0.020, lejos(0.098, 0.838)));
    g -= 0.020 * (1.0 - escalon(0.006, 0.022, lejos(0.256, 0.674)));
    // La boca.
    let boca = (y - 0.622 - (x - 0.20) * 0.18).abs();
    g -= 0.014 * (1.0 - escalon(0.003, 0.012, boca)) * escalon(0.165, 0.19, x);
    g.max(0.004)
}

fn caballo() -> Solido {
    /// A cuántos pasos de la silueta se traen al borde los puntos de fuera.
    const FUERA: f32 = 3.2;
    let mut s = Solido::default();
    let r = 0.325;
    let zocalo = [(0.0, 0.0), (r - 0.05, 0.0), (r - 0.012, 0.004), (r, 0.022), (r, 0.062), (r - 0.018, 0.082)];
    let moldura = [(r - 0.030, 0.082), (r - 0.034, 0.112), (r - 0.062, 0.152), (r - 0.092, 0.178)];
    let anillo = [(r - 0.092, 0.178), (r - 0.074, 0.196), (r - 0.074, 0.224), (r - 0.096, 0.246), (0.0, 0.252)];
    s.torno(VUELTAS, &[&zocalo[..2], &zocalo[1..], &moldura, &anillo], igual);
    // Una rejilla sobre la silueta: cada cara es un relieve, y las dos se juntan en el borde.
    let (x0, x1, y0, y1) = (-0.262, 0.312, 0.215, 1.105);
    let (nx, ny) = (64usize, 96usize);
    let punto = |i: usize, j: usize| (x0 + (x1 - x0) * i as f32 / nx as f32, y0 + (y1 - y0) * j as f32 / ny as f32);
    let valor: Vec<f32> = (0..=ny)
        .flat_map(|j| (0..=nx).map(move |i| (i, j)))
        .map(|(i, j)| {
            let (x, y) = punto(i, j);
            grosor(x, y)
        })
        .collect();
    let v = |i: usize, j: usize| valor[j * (nx + 1) + i];
    let paso = ((x1 - x0) / nx as f32).max((y1 - y0) / ny as f32);
    for lado in [1.0f32, -1.0] {
        let base = s.puntos.len() as u32;
        for j in 0..=ny {
            for i in 0..=nx {
                let (mut x, mut y) = punto(i, j);
                let mut g = v(i, j);
                let e = 0.004;
                let pende = |x: f32, y: f32| (grosor(x + e, y) - grosor(x - e, y), grosor(x, y + e) - grosor(x, y - e));
                let mut normal = [0.0, 0.0, lado];
                if g <= 0.0 && g > -FUERA * paso {
                    // Justo fuera: se trae al borde, para que la silueta salga lisa.
                    let (dx, dy) = (
                        a_la_silueta(x + e, y) - a_la_silueta(x - e, y),
                        a_la_silueta(x, y + e) - a_la_silueta(x, y - e),
                    );
                    let n = (dx * dx + dy * dy).sqrt().max(1e-6);
                    (x, y) = (x - dx / n * g, y - dy / n * g);
                    (g, normal) = (0.0, unidad([-dx / n, -dy / n, lado * 0.05]));
                } else if g > 0.0 {
                    let (dx, dy) = pende(x, y);
                    normal = unidad([-dx / (2.0 * e), -dy / (2.0 * e), lado]);
                }
                s.puntos.push(Punto { en: [x, y, lado * g.max(0.0)], normal });
            }
        }
        let fila = nx as u32 + 1;
        for (salto, indices) in [(1, &mut s.indices), (2, &mut s.de_lejos)] {
            for (i, j) in (0..ny).step_by(salto).flat_map(|j| (0..nx).step_by(salto).map(move |i| (i, j))) {
                let esquinas = [v(i, j), v(i + salto, j), v(i, j + salto), v(i + salto, j + salto)];
                if esquinas.iter().all(|g| *g <= 0.0) || esquinas.iter().any(|g| *g < -FUERA * paso) {
                    continue;
                }
                let a = base + j as u32 * fila + i as u32;
                let (b, c) = (a + salto as u32, a + salto as u32 * fila);
                let d = c + salto as u32;
                indices.extend(if lado > 0.0 { [a, b, c, b, d, c] } else { [a, c, b, b, c, d] });
            }
        }
    }
    s
}

fn ficha() -> Solido {
    let (r, h) = FICHA;
    let mut s = Solido::default();
    let canto =
        [(r - 0.030, 0.0), (r - 0.006, 0.008), (r, 0.030), (r, h - 0.030), (r - 0.006, h - 0.008), (r - 0.030, h)];
    // Arriba, dos surcos alrededor y un poco de cuenco en el medio.
    let arriba = [
        (r - 0.030, h),
        (r - 0.070, h - 0.002),
        (r - 0.085, h - 0.020),
        (r - 0.100, h - 0.002),
        (r - 0.150, h - 0.002),
        (r - 0.165, h - 0.020),
        (r - 0.180, h - 0.004),
        (r - 0.240, h - 0.016),
        (0.0, h - 0.024),
    ];
    s.torno(56, &[&[(0.0, 0.0), (r - 0.030, 0.0)], &canto, &arriba], igual);
    s
}

/// Una corona pequeña, tumbada sobre la ficha.
fn corona() -> Solido {
    let mut s = Solido::default();
    let fuera = [(0.170, 0.0), (0.172, 0.030), (0.186, 0.085)];
    let canto = [(0.186, 0.085), (0.174, 0.090), (0.162, 0.085)];
    let dentro = [(0.162, 0.085), (0.150, 0.030), (0.148, 0.0)];
    let picos = |p: V3, g: f32| [p[0], p[1] * (0.58 + 0.72 * (g * 2.5).cos().abs().powf(1.3)), p[2]];
    s.torno(100, &[&fuera, &canto, &dentro], picos);
    for i in 0..5 {
        let g = i as f32 * TAU / 5.0;
        let desde = s.puntos.len();
        s.torno(16, &[&bola(0.0, 0.021)], igual);
        s.mover(desde, 0.0, [0.178 * g.cos(), 0.122, 0.178 * g.sin()]);
    }
    s
}

fn tapa() -> Solido {
    let mut s = Solido::default();
    s.superficie(1, 1, |u, v| [0.5 - u, 0.0, v - 0.5]);
    s
}

/// Cuatro listones a inglete alrededor de un hueco.
fn cerco(s: &mut Solido, medio: (f32, f32), ancho: f32, arriba: f32, abajo: f32) {
    let c = 0.05;
    // El perfil del listón, de dentro afuera: lo que se separa del hueco y su altura.
    let perfil: [&[(f32, f32)]; 3] = [
        &[(0.0, -0.02), (0.0, arriba - c), (c * 0.3, arriba - c * 0.3), (c, arriba)],
        &[(c, arriba), (ancho - c * 1.6, arriba)],
        &[(ancho - c * 1.6, arriba), (ancho - c * 0.45, arriba - c * 0.45), (ancho, arriba - c * 1.6), (ancho, abajo)],
    ];
    for lado in 0..4 {
        let (g, largo, lejos) = [
            (0.0f32, medio.0, medio.1),
            (PI / 2.0, medio.1, medio.0),
            (PI, medio.0, medio.1),
            (-PI / 2.0, medio.1, medio.0),
        ][lado];
        let (sin, cos) = g.sin_cos();
        for t in perfil {
            s.superficie(1, if t.len() > 2 { 12 } else { 1 }, |u, v| {
                let (fuera, y) = por_la_curva(t, v);
                let x = (2.0 * u - 1.0) * (largo + fuera);
                let z = lejos + fuera;
                [x * cos + z * sin, y, -x * sin + z * cos]
            });
        }
    }
}

fn marco() -> Solido {
    let mut s = Solido::default();
    cerco(&mut s, (MEDIO, MEDIO), BORDE, 0.035, -GRUESO);
    s
}

fn caja() -> Solido {
    let mut s = Solido::default();
    cerco(&mut s, BG, 0.55, PARED, -GRUESO);
    let alto = (PARED + 0.02) / 2.0;
    for (x, medio) in [BARRA, BANDEJA] {
        s.caja([x, alto - 0.02, 0.0], [medio, alto, BG.1 + 0.02], 0.045, 6);
    }
    s
}

/// Hace una figura.
pub(crate) fn hacer(malla: Malla) -> Solido {
    match malla {
        Malla::Peon => peon(),
        Malla::Caballo => caballo(),
        Malla::Alfil => alfil(),
        Malla::Torre => torre(),
        Malla::Dama => dama(),
        Malla::Rey => rey(),
        Malla::Ficha => ficha(),
        Malla::Corona => corona(),
        Malla::Dado => {
            let mut s = Solido::default();
            s.caja([0.0; 3], [0.5; 3], 0.13, 12);
            s
        }
        Malla::Tapa | Malla::Suelo => tapa(),
        Malla::Marco => marco(),
        Malla::Caja => caja(),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Las normales miran hacia el mismo lado que los triángulos, y no hay nada del revés ni sin número.
    #[test]
    fn las_figuras_miran_hacia_fuera() {
        for malla in MALLAS {
            let s = hacer(malla);
            assert!(!s.indices.is_empty() && s.indices.len().is_multiple_of(3), "{malla:?}");
            let (mut bien, mut mal) = (0.0, 0.0);
            for t in s.indices.chunks(3) {
                let [a, b, c] = [t[0], t[1], t[2]].map(|i| s.puntos[i as usize]);
                let n = cruz(resta(b.en, a.en), resta(c.en, a.en));
                assert!(n.iter().all(|x| x.is_finite()), "{malla:?}");
                let con = suma(suma(a.normal, b.normal, 1.0), c.normal, 1.0);
                let area = escalar(n, n).sqrt();
                if escalar(n, con) >= 0.0 {
                    bien += area;
                } else {
                    mal += area;
                }
            }
            println!("{malla:?}: {} triángulos, del revés {:.2} %", s.indices.len() / 3, mal / (bien + mal) * 100.0);
            assert!(mal < (bien + mal) * 0.02, "{malla:?}: {mal} de {}", bien + mal);
        }
    }

    /// Lo más alto de cada cosa mira hacia arriba: si no, está vuelta como un guante y no se ve.
    #[test]
    fn nada_esta_del_reves() {
        for malla in &MALLAS[..12] {
            let s = hacer(*malla);
            let alto = s.puntos.iter().map(|p| p.en[1]).fold(f32::MIN, f32::max);
            let cima: Vec<f32> = s.puntos.iter().filter(|p| alto - p.en[1] < 0.03).map(|p| p.normal[1]).collect();
            let media = cima.iter().sum::<f32>() / cima.len() as f32;
            // Del caballo lo más alto son las puntas de las orejas, que casi no miran a ningún lado.
            let minimo = if *malla == Malla::Caballo { 0.0 } else { 0.4 };
            assert!(media > minimo || *malla == Malla::Tapa, "{malla:?}: {media}");
        }
    }

    #[test]
    fn las_piezas_miden_lo_que_dicen() {
        for malla in &MALLAS[..7] {
            let s = hacer(*malla);
            let alto = s.puntos.iter().map(|p| p.en[1]).fold(0.0, f32::max);
            assert!((alto - malla.bulto().1).abs() < 0.06, "{malla:?} mide {alto}");
            assert!(s.puntos.iter().all(|p| p.en[1] > -0.001 && p.en[0].hypot(p.en[2]) < 0.45), "{malla:?}");
        }
    }
}
