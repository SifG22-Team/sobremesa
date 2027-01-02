//! Los dibujos: cartas, dorso y letras. Todo es vectorial y se pinta al tamaño justo de la pantalla.

use nucleo::baraja::{Carta, Palo};
use nucleo::mahjong::{Ficha, CARAS};
use resvg::tiny_skia::{FillRule, Paint, PathBuilder, Pixmap, Transform};
use resvg::usvg;
use std::fmt::Write;
use std::sync::OnceLock;
use ttf_parser::{Face, OutlineBuilder, Tag};

/// Las cartas se dibujan en una hoja de 360 × 540.
pub const HOJA: (f32, f32) = (360.0, 540.0);
/// Detrás de las 52 caras van los dorsos, uno por mesa…
pub const DORSO: usize = 52;
/// …y una carta de muestra de cada baraja.
pub const MUESTRA: usize = DORSO + Mesa::TODAS.len();
const DIBUJOS: usize = MUESTRA + Baraja::TODAS.len();

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Baraja {
    Cristal,
    Clasica,
    Grabado,
}

/// Las mesas en las que se juega. Cada una trae su dorso.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mesa {
    Tapete,
    Aurora,
    Caoba,
    Terciopelo,
    Marmol,
    Prisma,
    Estera,
    Pano,
}

impl Mesa {
    pub const TODAS: [Mesa; 8] = [
        Mesa::Tapete,
        Mesa::Aurora,
        Mesa::Caoba,
        Mesa::Terciopelo,
        Mesa::Marmol,
        Mesa::Prisma,
        Mesa::Estera,
        Mesa::Pano,
    ];

    pub fn nombre(self) -> &'static str {
        ["Tapete", "Aurora", "Caoba", "Terciopelo", "Mármol", "Prisma", "Estera", "Paño"][self as usize]
    }

    pub fn siguiente(self) -> Self {
        Self::TODAS[(self as usize + 1) % Self::TODAS.len()]
    }

    pub fn dorso(self) -> usize {
        DORSO + self as usize
    }

    /// El color de la mesa en la penumbra, para el borde de la ventana.
    pub fn sombra(self) -> (u8, u8, u8) {
        [(6, 40, 18), (4, 18, 26), (30, 10, 6), (34, 5, 12), (16, 16, 18), (12, 12, 24), (34, 21, 44), (5, 20, 44)]
            [self as usize]
    }

    /// De qué color es el vidrio del Buscaminas sobre esta mesa.
    pub fn vidrio(self) -> [f32; 3] {
        [
            [0.14, 0.60, 0.30],
            [0.08, 0.60, 0.52],
            [0.82, 0.46, 0.20],
            [0.80, 0.20, 0.32],
            [0.56, 0.60, 0.70],
            [0.46, 0.38, 0.94],
            [0.55, 0.40, 0.72],
            [0.16, 0.40, 0.80],
        ][self as usize]
    }
}

/// Los cinco colores de las figuras y los dos de los palos.
struct Tinta {
    negro: &'static str,
    azul: &'static str,
    rojo: &'static str,
    oro: &'static str,
    blanco: &'static str,
    palo: &'static str,
}

impl Baraja {
    pub const TODAS: [Baraja; 3] = [Baraja::Cristal, Baraja::Clasica, Baraja::Grabado];

    pub fn nombre(self) -> &'static str {
        match self {
            Baraja::Cristal => "Cristal",
            Baraja::Clasica => "Clásica",
            Baraja::Grabado => "Grabado",
        }
    }

    pub fn siguiente(self) -> Self {
        Self::TODAS[(self as usize + 1) % 3]
    }

    fn tinta(self, rojo: bool) -> Tinta {
        match (self, rojo) {
            (Baraja::Clasica, _) => Tinta {
                negro: "#16181d",
                azul: "#3d4fa6",
                rojo: "#d8262c",
                oro: "#f6c52e",
                blanco: "#ffffff",
                palo: if rojo { "#d8262c" } else { "#16181d" },
            },
            (Baraja::Cristal, _) => Tinta {
                negro: "#143a63",
                azul: "#4a93e2",
                rojo: "#ef5b4c",
                oro: "#ffc88c",
                blanco: "#ffffff",
                palo: if rojo { "#e2473f" } else { "#143a63" },
            },
            (Baraja::Grabado, true) => Tinta {
                negro: "#c93a35",
                azul: "#d9605b",
                rojo: "#eea39d",
                oro: "#fadcd7",
                blanco: "#fffaf9",
                palo: "#cf3d38",
            },
            (Baraja::Grabado, false) => Tinta {
                negro: "#173f69",
                azul: "#40678f",
                rojo: "#8fb0d0",
                oro: "#d5e4f2",
                blanco: "#f9fcff",
                palo: "#173f69",
            },
        }
    }
}

/// Los palos, en una casilla de 24 × 24.
const PALOS: [&str; 4] = [
    "M12 2C17 7.5 22 10.5 22 15a4.8 4.8 0 0 1-8.6 2.9c.2 2.1.9 3.4 2.1 4.6h-7c1.2-1.2 1.9-2.5 2.1-4.6A4.8 4.8 0 0 1 2 15C2 10.5 7 7.5 12 2Z",
    "M12 21.5C5 16 2 12.4 2 8.2A5.2 5.2 0 0 1 12 6a5.2 5.2 0 0 1 10 2.2c0 4.2-3 7.8-10 13.3Z",
    "M12 1.8a4.7 4.7 0 0 1 4.2 6.8 4.7 4.7 0 1 1-2.8 8.3c.1 2.4.8 4.1 2.1 5.6h-7c1.3-1.5 2-3.2 2.1-5.6a4.7 4.7 0 1 1-2.8-8.3A4.7 4.7 0 0 1 12 1.8Z",
    "M12 1.5c2 4.4 5 7.9 8.5 10.5-3.5 2.6-6.5 6.1-8.5 10.5C10 18.1 7 14.6 3.5 12 7 9.4 10 5.9 12 1.5Z",
];

/// Figuras de la baraja inglesa de Dmitry Fomin (CC0), por palo: sota, reina y rey.
const FIGURAS: [[&str; 3]; 4] = [
    [
        include_str!("../recursos/figuras/picas-11.txt"),
        include_str!("../recursos/figuras/picas-12.txt"),
        include_str!("../recursos/figuras/picas-13.txt"),
    ],
    [
        include_str!("../recursos/figuras/corazones-11.txt"),
        include_str!("../recursos/figuras/corazones-12.txt"),
        include_str!("../recursos/figuras/corazones-13.txt"),
    ],
    [
        include_str!("../recursos/figuras/treboles-11.txt"),
        include_str!("../recursos/figuras/treboles-12.txt"),
        include_str!("../recursos/figuras/treboles-13.txt"),
    ],
    [
        include_str!("../recursos/figuras/diamantes-11.txt"),
        include_str!("../recursos/figuras/diamantes-12.txt"),
        include_str!("../recursos/figuras/diamantes-13.txt"),
    ],
];

/// Dónde va cada símbolo en las cartas del 2 al 10, en columnas (-1, 0, 1) y alturas (de -3 a 3).
fn simbolos(valor: u8) -> &'static [(f32, f32)] {
    const L: f32 = -1.0;
    const R: f32 = 1.0;
    match valor {
        2 => &[(0.0, -3.0), (0.0, 3.0)],
        3 => &[(0.0, -3.0), (0.0, 0.0), (0.0, 3.0)],
        4 => &[(L, -3.0), (R, -3.0), (L, 3.0), (R, 3.0)],
        5 => &[(L, -3.0), (R, -3.0), (0.0, 0.0), (L, 3.0), (R, 3.0)],
        6 => &[(L, -3.0), (R, -3.0), (L, 0.0), (R, 0.0), (L, 3.0), (R, 3.0)],
        7 => &[(L, -3.0), (R, -3.0), (0.0, -1.5), (L, 0.0), (R, 0.0), (L, 3.0), (R, 3.0)],
        8 => &[(L, -3.0), (R, -3.0), (0.0, -1.5), (L, 0.0), (R, 0.0), (0.0, 1.5), (L, 3.0), (R, 3.0)],
        9 => &[(L, -3.0), (R, -3.0), (L, -1.0), (R, -1.0), (0.0, 0.0), (L, 1.0), (R, 1.0), (L, 3.0), (R, 3.0)],
        10 => &[
            (L, -3.0),
            (R, -3.0),
            (0.0, -2.0),
            (L, -1.0),
            (R, -1.0),
            (L, 1.0),
            (R, 1.0),
            (0.0, 2.0),
            (L, 3.0),
            (R, 3.0),
        ],
        _ => &[],
    }
}

fn simbolo(svg: &mut String, palo: Palo, x: f32, y: f32, lado: f32, invertido: bool) {
    let e = lado / 24.0 * if invertido { -1.0 } else { 1.0 };
    let _ = write!(
        svg,
        r#"<path d="{}" transform="translate({x} {y}) scale({e}) translate(-12 -12)"/>"#,
        PALOS[palo as usize]
    );
}

fn cara(letras: &Letras, carta: Carta, baraja: Baraja) -> String {
    let (palo, valor) = (carta.palo(), carta.valor());
    let tinta = baraja.tinta(palo.rojo());
    let mut svg = String::with_capacity(200_000);
    let (w, h) = HOJA;
    let _ = write!(svg, r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}">"#);
    if valor > 10 {
        let figura = FIGURAS[palo as usize][valor as usize - 11];
        let figura =
            [("@N", tinta.negro), ("@B", tinta.azul), ("@R", tinta.rojo), ("@Y", tinta.oro), ("@W", tinta.blanco)]
                .iter()
                .fold(figura.to_owned(), |texto, (clave, color)| texto.replace(clave, color));
        svg.push_str(&figura);
    }
    let _ = write!(svg, r#"<g fill="{}">"#, tinta.palo);
    if valor == 1 {
        simbolo(&mut svg, palo, 180.0, 270.0, 210.0, false);
    }
    for &(x, y) in simbolos(valor) {
        simbolo(&mut svg, palo, 180.0 + x * 80.0, 270.0 + y * 42.0, 72.0, y > 0.0);
    }
    let nombre = ["A", "2", "3", "4", "5", "6", "7", "8", "9", "10", "J", "Q", "K"][valor as usize - 1];
    let (trazo, ancho) = letras.trazo(nombre, if valor > 10 { 84.0 } else { 98.0 }, Peso::Carta);
    for vuelta in ["", r#" transform="rotate(180 180 270)""#] {
        let _ = write!(
            svg,
            r#"<g{vuelta}><path d="{trazo}" transform="translate(19 {})"/>"#,
            if valor > 10 { 80 } else { 88 }
        );
        simbolo(
            &mut svg,
            palo,
            19.0 + ancho + if valor > 10 { 23.0 } else { 30.0 },
            if valor > 10 { 52.0 } else { 56.0 },
            if valor > 10 { 40.0 } else { 50.0 },
            false,
        );
        svg.push_str("</g>");
    }
    svg.push_str("</g></svg>");
    svg
}

/// Una curva de guilloché, como las de los billetes: un círculo que rueda dentro de otro.
fn guilloche(vueltas: u32, puntas: f32, fuera: f32, onda: f32, desfase: f32) -> String {
    let n = 240 * vueltas;
    let mut d = String::new();
    for i in 0..=n {
        let a = i as f32 / n as f32 * vueltas as f32 * std::f32::consts::TAU;
        let r = fuera + onda * (a * puntas + desfase).cos();
        let _ = write!(d, "{}{:.1} {:.1}", if i == 0 { "M" } else { "L" }, 180.0 + r * a.cos(), 270.0 + r * a.sin());
    }
    d
}

fn dorso(mesa: Mesa) -> String {
    let (w, h) = HOJA;
    // Claro, oscuro, tinta y tinta viva.
    let (claro, oscuro, tinta, viva) = match mesa {
        Mesa::Tapete => ("#3c68c0", "#152f74", "#dbe7ff", "#ffffff"),
        Mesa::Aurora => ("#1b8f7c", "#06242f", "#a8f0d4", "#effff8"),
        Mesa::Caoba => ("#26222a", "#08070a", "#d9ac5b", "#ffe7b0"),
        Mesa::Terciopelo => ("#26397c", "#090d2b", "#e5c582", "#fff1c9"),
        Mesa::Marmol => ("#f3ead6", "#cdbb94", "#8f6a22", "#6b4c12"),
        Mesa::Prisma => ("#6a35c9", "#150833", "#9beeff", "#ffffff"),
        Mesa::Estera => ("#1f6b52", "#08281f", "#e8d29a", "#fff3cf"),
        Mesa::Pano => ("#a3202b", "#4d0a14", "#f3d9a4", "#fff3d2"),
    };
    let mut svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}"><defs>
<radialGradient id="f" gradientUnits="userSpaceOnUse" cx="180" cy="250" r="330"><stop offset="0" stop-color="{claro}"/><stop offset="1" stop-color="{oscuro}"/></radialGradient>
<radialGradient id="g" gradientUnits="userSpaceOnUse" cx="180" cy="270" r="120"><stop offset="0" stop-color="{viva}" stop-opacity=".55"/><stop offset="1" stop-color="{viva}" stop-opacity="0"/></radialGradient>
<clipPath id="m"><rect x="30" y="30" width="300" height="480" rx="14"/></clipPath></defs>
<rect width="{w}" height="{h}" fill="#fbf7ee"/><rect x="17" y="17" width="326" height="506" rx="22" fill="url(#f)"/><g fill="none" stroke="{tinta}">"##
    );
    let _ = write!(
        svg,
        r#"<rect x="26" y="26" width="308" height="488" rx="16" stroke-width="2.4"/><rect x="33" y="33" width="294" height="474" rx="11" stroke-width="1" stroke-opacity=".7"/><g clip-path="url(#m)">"#
    );
    // Fondo de rombos finos.
    for i in -14..26 {
        let x = i as f32 * 26.0;
        let _ = write!(
            svg,
            r#"<path d="M{x} 30l480 480M{} 30l-480 480" stroke-width=".9" stroke-opacity=".20"/>"#,
            360.0 - x
        );
    }
    svg.push_str("</g>");
    let _ = write!(
        svg,
        r#"<circle cx="180" cy="270" r="136" fill="url(#f)" stroke-width="2"/><circle cx="180" cy="270" r="120" fill="url(#g)" stroke="none"/>"#
    );
    for k in 0..6 {
        let f = k as f32 * std::f32::consts::TAU / 6.0;
        let _ = write!(
            svg,
            r#"<path d="{}" stroke-width="1.15" stroke-opacity=".8"/>"#,
            guilloche(1, 12.0, 100.0, 30.0, f)
        );
        let _ =
            write!(svg, r#"<path d="{}" stroke-width="1" stroke-opacity=".75"/>"#, guilloche(1, 8.0, 52.0, 17.0, f));
    }
    let _ = write!(svg, r#"<circle cx="180" cy="270" r="31" fill="{oscuro}" stroke-width="1.8"/>"#);
    // Dos arcos con cuentas arriba y abajo cierran el dibujo.
    for giro in [0, 180] {
        let _ = write!(
            svg,
            r#"<g transform="rotate({giro} 180 270)"><path d="M46 128A150 150 0 0 1 314 128M58 116A142 142 0 0 1 302 116" stroke-width="1.6" stroke-opacity=".85"/>"#
        );
        for i in 0..11 {
            let a = (210.0 + i as f32 * 12.0f32).to_radians();
            let _ = write!(
                svg,
                r#"<circle cx="{:.1}" cy="{:.1}" r="3" fill="{tinta}" stroke="none"/>"#,
                180.0 + a.cos() * 164.0,
                208.0 + a.sin() * 164.0
            );
        }
        svg.push_str("</g>");
    }
    let _ = write!(svg, r#"</g><g fill="{viva}">"#);
    simbolo(&mut svg, Palo::Picas, 180.0, 269.0, 38.0, false);
    svg.push_str(&format!(r#"</g><g fill="{tinta}">"#));
    for (palo, x, y) in [
        (Palo::Corazones, 56.0, 56.0),
        (Palo::Treboles, 304.0, 56.0),
        (Palo::Diamantes, 56.0, 484.0),
        (Palo::Picas, 304.0, 484.0),
    ] {
        simbolo(&mut svg, palo, x, y, 25.0, y > 270.0);
    }
    svg.push_str("</g></svg>");
    svg
}

/// Todas las cartas en una lámina, con dos puntos de aire entre ellas.
pub struct Lamina {
    pub imagen: Pixmap,
    /// Dónde está cada una: x, y, ancho y alto, de 0 a 1.
    pub sitios: Vec<[f32; 4]>,
}

const POR_FILA: usize = 9;

pub fn lamina(letras: &Letras, baraja: Baraja, ancho: u32) -> Lamina {
    let alto = (ancho as f32 * HOJA.1 / HOJA.0).round() as u32;
    let (paso_x, paso_y) = (ancho + 2, alto + 2);
    let filas = DIBUJOS.div_ceil(POR_FILA) as u32;
    let mut imagen = Pixmap::new(paso_x * POR_FILA as u32, paso_y * filas).expect("la lámina cabe en memoria");
    let (w, h) = (imagen.width() as f32, imagen.height() as f32);
    let mut cartas: Vec<Carta> = Palo::TODOS.iter().flat_map(|&p| (1..=13).map(move |v| Carta::new(v, p))).collect();
    cartas.sort_by_key(|c| c.indice());

    let hilos = std::thread::available_parallelism().map_or(4, |n| n.get()).min(8);
    let mut pintadas: Vec<(usize, Pixmap)> = std::thread::scope(|ambito| {
        let faenas: Vec<_> = (0..hilos)
            .map(|hilo| {
                let cartas = &cartas;
                ambito.spawn(move || {
                    let pintar = |i: usize| {
                        let svg = match i {
                            ..DORSO => cara(letras, cartas[i], baraja),
                            DORSO..MUESTRA => dorso(Mesa::TODAS[i - DORSO]),
                            _ => cara(letras, Carta::new(12, Palo::Corazones), Baraja::TODAS[i - MUESTRA]),
                        };
                        let arbol =
                            usvg::Tree::from_str(&svg, &usvg::Options::default()).expect("el dibujo es correcto");
                        let mut p = Pixmap::new(ancho, alto).expect("la carta cabe en memoria");
                        let e = Transform::from_scale(ancho as f32 / HOJA.0, alto as f32 / HOJA.1);
                        resvg::render(&arbol, e, &mut p.as_mut());
                        (i, p)
                    };
                    (hilo..DIBUJOS).step_by(hilos).map(pintar).collect::<Vec<_>>()
                })
            })
            .collect();
        faenas.into_iter().flat_map(|f| f.join().expect("se pintan todas")).collect()
    });
    pintadas.sort_by_key(|p| p.0);

    let mut sitios = Vec::with_capacity(DIBUJOS);
    let fila = imagen.width() as usize * 4;
    for (i, p) in &pintadas {
        let (x, y) = ((i % POR_FILA) as u32 * paso_x + 1, (i / POR_FILA) as u32 * paso_y + 1);
        for (j, linea) in p.data().chunks_exact(ancho as usize * 4).enumerate() {
            let desde = (y as usize + j) * fila + x as usize * 4;
            imagen.data_mut()[desde..desde + linea.len()].copy_from_slice(linea);
        }
        sitios.push([x as f32 / w, y as f32 / h, ancho as f32 / w, alto as f32 / h]);
    }
    Lamina { imagen, sitios }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Peso {
    Medio,
    Fuerte,
    /// La serifa de los índices.
    Carta,
    /// No es una letra: el texto es el nombre de un `Dibujo` o de una ficha.
    Dibujo,
}

/// Lo que se pinta a color y no es una carta.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dibujo {
    Icono,
    Bandera,
    Mina,
    /// Hacia dónde se pasan las cartas en Corazones, sin elegir y con las tres elegidas.
    FlechaIzquierda,
    FlechaArriba,
    FlechaDerecha,
    OroIzquierda,
    OroArriba,
    OroDerecha,
    /// Si ya se puede salir con corazones o con picas.
    CorazonCerrado,
    CorazonAbierto,
    PicaCerrada,
    PicaAbierta,
}

impl Dibujo {
    const TODOS: [Dibujo; 13] = [
        Dibujo::Icono,
        Dibujo::Bandera,
        Dibujo::Mina,
        Dibujo::FlechaIzquierda,
        Dibujo::FlechaArriba,
        Dibujo::FlechaDerecha,
        Dibujo::OroIzquierda,
        Dibujo::OroArriba,
        Dibujo::OroDerecha,
        Dibujo::CorazonCerrado,
        Dibujo::CorazonAbierto,
        Dibujo::PicaCerrada,
        Dibujo::PicaAbierta,
    ];

    /// Cómo se pide en un `Texto`.
    pub fn nombre(self) -> &'static str {
        [
            "icono",
            "bandera",
            "mina",
            "flecha-izquierda",
            "flecha-arriba",
            "flecha-derecha",
            "flecha-izquierda-oro",
            "flecha-arriba-oro",
            "flecha-derecha-oro",
            "corazon-cerrado",
            "corazon-abierto",
            "pica-cerrado",
            "pica-abierto",
        ][self as usize]
    }

    fn svg(self, lado: u32) -> &'static str {
        match self {
            Dibujo::Icono if lado <= 32 => include_str!("../recursos/marca/icono-pequeno.svg"),
            Dibujo::Icono => include_str!("../recursos/marca/icono.svg"),
            Dibujo::Bandera => include_str!("../recursos/minas/bandera.svg"),
            Dibujo::Mina => include_str!("../recursos/minas/mina.svg"),
            Dibujo::FlechaIzquierda => include_str!("../recursos/bazas/flecha-izquierda.svg"),
            Dibujo::FlechaArriba => include_str!("../recursos/bazas/flecha-arriba.svg"),
            Dibujo::FlechaDerecha => include_str!("../recursos/bazas/flecha-derecha.svg"),
            Dibujo::OroIzquierda => include_str!("../recursos/bazas/flecha-izquierda-oro.svg"),
            Dibujo::OroArriba => include_str!("../recursos/bazas/flecha-arriba-oro.svg"),
            Dibujo::OroDerecha => include_str!("../recursos/bazas/flecha-derecha-oro.svg"),
            Dibujo::CorazonCerrado => include_str!("../recursos/bazas/corazon-cerrado.svg"),
            Dibujo::CorazonAbierto => include_str!("../recursos/bazas/corazon-abierto.svg"),
            Dibujo::PicaCerrada => include_str!("../recursos/bazas/pica-cerrado.svg"),
            Dibujo::PicaAbierta => include_str!("../recursos/bazas/pica-abierto.svg"),
        }
    }
}

/// El icono del programa, a color y al tamaño justo.
pub fn icono_del_programa(lado: u32) -> Pixmap {
    dibujar(Dibujo::Icono, lado)
}

/// Los dibujos de las fichas del Mahjong, en el orden de `Ficha::cara`.
const FICHAS: [(&str, &str); CARAS] = [
    ("caracter-1", include_str!("../recursos/mahjong/caracter-1.svg")),
    ("caracter-2", include_str!("../recursos/mahjong/caracter-2.svg")),
    ("caracter-3", include_str!("../recursos/mahjong/caracter-3.svg")),
    ("caracter-4", include_str!("../recursos/mahjong/caracter-4.svg")),
    ("caracter-5", include_str!("../recursos/mahjong/caracter-5.svg")),
    ("caracter-6", include_str!("../recursos/mahjong/caracter-6.svg")),
    ("caracter-7", include_str!("../recursos/mahjong/caracter-7.svg")),
    ("caracter-8", include_str!("../recursos/mahjong/caracter-8.svg")),
    ("caracter-9", include_str!("../recursos/mahjong/caracter-9.svg")),
    ("circulo-1", include_str!("../recursos/mahjong/circulo-1.svg")),
    ("circulo-2", include_str!("../recursos/mahjong/circulo-2.svg")),
    ("circulo-3", include_str!("../recursos/mahjong/circulo-3.svg")),
    ("circulo-4", include_str!("../recursos/mahjong/circulo-4.svg")),
    ("circulo-5", include_str!("../recursos/mahjong/circulo-5.svg")),
    ("circulo-6", include_str!("../recursos/mahjong/circulo-6.svg")),
    ("circulo-7", include_str!("../recursos/mahjong/circulo-7.svg")),
    ("circulo-8", include_str!("../recursos/mahjong/circulo-8.svg")),
    ("circulo-9", include_str!("../recursos/mahjong/circulo-9.svg")),
    ("bambu-1", include_str!("../recursos/mahjong/bambu-1.svg")),
    ("bambu-2", include_str!("../recursos/mahjong/bambu-2.svg")),
    ("bambu-3", include_str!("../recursos/mahjong/bambu-3.svg")),
    ("bambu-4", include_str!("../recursos/mahjong/bambu-4.svg")),
    ("bambu-5", include_str!("../recursos/mahjong/bambu-5.svg")),
    ("bambu-6", include_str!("../recursos/mahjong/bambu-6.svg")),
    ("bambu-7", include_str!("../recursos/mahjong/bambu-7.svg")),
    ("bambu-8", include_str!("../recursos/mahjong/bambu-8.svg")),
    ("bambu-9", include_str!("../recursos/mahjong/bambu-9.svg")),
    ("este", include_str!("../recursos/mahjong/este.svg")),
    ("sur", include_str!("../recursos/mahjong/sur.svg")),
    ("oeste", include_str!("../recursos/mahjong/oeste.svg")),
    ("norte", include_str!("../recursos/mahjong/norte.svg")),
    ("rojo", include_str!("../recursos/mahjong/rojo.svg")),
    ("verde", include_str!("../recursos/mahjong/verde.svg")),
    ("blanco", include_str!("../recursos/mahjong/blanco.svg")),
    ("ciruelo", include_str!("../recursos/mahjong/ciruelo.svg")),
    ("orquidea", include_str!("../recursos/mahjong/orquidea.svg")),
    ("crisantemo", include_str!("../recursos/mahjong/crisantemo.svg")),
    ("loto", include_str!("../recursos/mahjong/loto.svg")),
    ("primavera", include_str!("../recursos/mahjong/primavera.svg")),
    ("verano", include_str!("../recursos/mahjong/verano.svg")),
    ("otono", include_str!("../recursos/mahjong/otono.svg")),
    ("invierno", include_str!("../recursos/mahjong/invierno.svg")),
];

/// Lo que se añade al nombre de una ficha para pedirla con las tintas claras.
const CLARA: &str = "-clara";
/// Cada tinta de `herramientas/fichas.py`, y la que lleva en las fichas negras.
const TINTAS_CLARAS: [(&str, &str); 5] = [
    ("#1c1f2b", "#f4e7c4"),
    ("#1d4e9e", "#6db4ff"),
    ("#14713f", "#52d784"),
    ("#c2272d", "#ff6257"),
    ("#fdf6e4", "#16141a"),
];

/// De qué son las fichas del Mahjong y cómo va su dibujo.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fichas {
    Marfil,
    Ebano,
    Pastel,
    Grandes,
}

impl Fichas {
    pub const TODAS: [Fichas; 4] = [Fichas::Marfil, Fichas::Ebano, Fichas::Pastel, Fichas::Grandes];

    pub fn nombre(self) -> &'static str {
        ["Marfil", "Ébano", "Pastel", "Letra grande"][self as usize]
    }

    /// Cómo se escribe en los ajustes.
    pub(crate) fn clave(self) -> &'static str {
        ["marfil", "ébano", "pastel", "grandes"][self as usize]
    }

    pub(crate) fn oscuras(self) -> bool {
        self == Fichas::Ebano
    }

    /// El color de la cara. En las de color pastel, cada familia lleva el suyo.
    pub(crate) fn cara(self, ficha: Ficha) -> [f32; 3] {
        match self {
            Fichas::Marfil => [1.0, 0.972, 0.902],
            Fichas::Ebano => [0.120, 0.112, 0.130],
            Fichas::Grandes => [1.0, 0.962, 0.862],
            Fichas::Pastel => [
                [1.0, 0.945, 0.690],
                [0.800, 0.900, 1.0],
                [0.780, 0.945, 0.780],
                [0.895, 0.845, 1.0],
                [1.0, 0.820, 0.830],
                [1.0, 0.985, 0.960],
                [1.0, 0.985, 0.960],
            ][ficha.familia()],
        }
    }

    /// El de la mitad de abajo.
    pub(crate) fn base(self, ficha: Ficha) -> [f32; 3] {
        match self {
            Fichas::Marfil => [0.090, 0.340, 0.235],
            Fichas::Ebano => [0.760, 0.560, 0.290],
            Fichas::Grandes => [0.460, 0.130, 0.100],
            Fichas::Pastel => self.cara(ficha).map(|c| (c * c * 0.66).min(0.62)),
        }
    }

    /// El del número o la letra.
    pub(crate) fn marca(self) -> [f32; 3] {
        match self {
            Fichas::Ebano => [0.95, 0.88, 0.70],
            Fichas::Grandes => [0.720, 0.090, 0.090],
            _ => [0.16, 0.19, 0.30],
        }
    }

    /// Con qué nombre se pide su dibujo en un `Texto`.
    pub(crate) fn dibujo(self, ficha: Ficha) -> String {
        format!("{}{}", dibujo_de_ficha(ficha), if self.oscuras() { CLARA } else { "" })
    }
}

/// Con qué nombre se pide el dibujo de una ficha en un `Texto`.
pub(crate) fn dibujo_de_ficha(ficha: Ficha) -> &'static str {
    FICHAS[ficha.cara()].0
}

fn entender(svg: &str) -> usvg::Tree {
    usvg::Tree::from_str(svg, &usvg::Options::default()).expect("el dibujo es correcto")
}

fn dibujar(dibujo: Dibujo, lado: u32) -> Pixmap {
    en_un_cuadrado(&entender(dibujo.svg(lado)), lado)
}

/// Qué ficha es, y si va con las tintas claras de las fichas negras.
fn cual_ficha(nombre: &str) -> Option<(usize, bool)> {
    let (corto, clara) = nombre.strip_suffix(CLARA).map_or((nombre, false), |n| (n, true));
    Some((FICHAS.iter().position(|f| f.0 == corto)?, clara))
}

pub(crate) fn es_ficha(nombre: &str) -> bool {
    cual_ficha(nombre).is_some()
}

/// Las fichas cambian de tamaño con la ventana: se entienden una vez y se pintan muchas.
fn dibujar_ficha(nombre: &str, lado: u32) -> Option<Pixmap> {
    static ARBOLES: [[OnceLock<usvg::Tree>; 2]; CARAS] = [const { [const { OnceLock::new() }; 2] }; CARAS];
    let (i, clara) = cual_ficha(nombre)?;
    let arbol = ARBOLES[i][usize::from(clara)].get_or_init(|| {
        let svg = FICHAS[i].1;
        if !clara {
            return entender(svg);
        }
        entender(&TINTAS_CLARAS.iter().fold(svg.to_owned(), |svg, (de, a)| svg.replace(de, a)))
    });
    Some(en_un_cuadrado(arbol, lado))
}

/// Centrado, y tan grande como quepa.
fn en_un_cuadrado(arbol: &usvg::Tree, lado: u32) -> Pixmap {
    let mut p = Pixmap::new(lado.max(1), lado.max(1)).expect("el dibujo cabe en memoria");
    let (w, h) = (arbol.size().width(), arbol.size().height());
    let e = lado as f32 / w.max(h);
    let t = Transform::from_translate((lado as f32 - w * e) / 2.0, (lado as f32 - h * e) / 2.0).pre_scale(e, e);
    resvg::render(arbol, t, &mut p.as_mut());
    p
}

/// Los iconos se escriben como una letra más, en la zona del alfabeto que queda libre para uso propio.
pub mod icono {
    pub const NUEVA: char = '\u{E000}';
    pub const DESHACER: char = '\u{E001}';
    pub const REHACER: char = '\u{E002}';
    pub const PISTA: char = '\u{E003}';
    pub const SOLA: char = '\u{E004}';
    pub const PARAR: char = '\u{E005}';
    pub const SONIDO: char = '\u{E006}';
    pub const MUDO: char = '\u{E007}';
    pub const MARCA: char = '\u{E008}';
    pub const CERRAR: char = '\u{E009}';
    pub const ANTES: char = '\u{E00A}';
    pub const DESPUES: char = '\u{E00B}';
    pub const MINIMIZAR: char = '\u{E00C}';
    pub const MAXIMIZAR: char = '\u{E00D}';
    pub const RESTAURAR: char = '\u{E00E}';
    pub const BANDERA: char = '\u{E00F}';
}

/// En una casilla de 24 × 24, a línea.
const ICONOS: [&str; 16] = [
    "M12 5v14M5 12h14",
    "M8.5 4.5 4 9l4.5 4.5M4 9h10a5.2 5.2 0 0 1 0 10.4H9",
    "M15.5 4.5 20 9l-4.5 4.5M20 9H10a5.2 5.2 0 0 0 0 10.4h5",
    "M9.5 18.2h5M10.3 21.2h3.4M12 2.8a6.4 6.4 0 0 0-3.9 11.5c.7.6 1.1 1.3 1.1 2.1h5.6c0-.8.4-1.5 1.1-2.1A6.4 6.4 0 0 0 12 2.8Z",
    "M4 5.5v13l8-6.5ZM12.5 5.5v13l8-6.5Z",
    "M8 5v14M16 5v14",
    "M4 9.5v5h3.5l5 4v-13l-5 4H4ZM16 9a4.2 4.2 0 0 1 0 6M18.6 6.2a8.2 8.2 0 0 1 0 11.6",
    "M4 9.5v5h3.5l5 4v-13l-5 4H4ZM16.5 9.5l5 5M21.5 9.5l-5 5",
    "M4.5 12.5l5 5 10-11",
    "M6 6l12 12M18 6L6 18",
    "M14.5 5.5 8 12l6.5 6.5",
    "M9.5 5.5 16 12l-6.5 6.5",
    "M5 12h14",
    "M6.5 5h11A1.5 1.5 0 0 1 19 6.5v11a1.5 1.5 0 0 1-1.5 1.5h-11A1.5 1.5 0 0 1 5 17.5v-11A1.5 1.5 0 0 1 6.5 5Z",
    "M6 8.5h8a1.5 1.5 0 0 1 1.5 1.5v8a1.5 1.5 0 0 1-1.5 1.5H6A1.5 1.5 0 0 1 4.5 18v-8A1.5 1.5 0 0 1 6 8.5ZM8.8 5h8.7A1.9 1.9 0 0 1 19.4 6.9v8.4",
    "M6.5 21V3.8M6.5 4.6c3.6-1.8 7 1.9 11.5.2v8.4c-4.5 1.7-7.9-2-11.5-.2",
];

fn icono_de(texto: &str) -> Option<&'static str> {
    texto.chars().next().and_then(|c| ICONOS.get((c as usize).wrapping_sub(0xE000))).copied()
}

pub struct Letras([Face<'static>; 3]);

impl Default for Letras {
    fn default() -> Self {
        let figtree = |peso| {
            let mut cara = Face::parse(include_bytes!("../recursos/Figtree.ttf"), 0).expect("la letra va dentro");
            cara.set_variation(Tag::from_bytes(b"wght"), peso);
            cara
        };
        let serifa = Face::parse(include_bytes!("../recursos/DMSerifDisplay.ttf"), 0).expect("la letra va dentro");
        Letras([figtree(500.0), figtree(600.0), serifa])
    }
}

struct Pluma<'a> {
    camino: &'a mut PathBuilder,
    x: f32,
    e: f32,
}

impl OutlineBuilder for Pluma<'_> {
    fn move_to(&mut self, x: f32, y: f32) {
        self.camino.move_to(self.x + x * self.e, -y * self.e);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.camino.line_to(self.x + x * self.e, -y * self.e);
    }
    fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) {
        self.camino.quad_to(self.x + a * self.e, -b * self.e, self.x + x * self.e, -y * self.e);
    }
    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
        let (e, o) = (self.e, self.x);
        self.camino.cubic_to(o + a * e, -b * e, o + c * e, -d * e, o + x * e, -y * e);
    }
    fn close(&mut self) {
        self.camino.close();
    }
}

impl Letras {
    /// El contorno de un texto, con la línea de base en y = 0, y lo que ocupa a lo ancho.
    fn contorno(&self, texto: &str, cuerpo: f32, peso: Peso) -> (Option<resvg::tiny_skia::Path>, f32) {
        let letra = &self.0[peso as usize];
        let e = cuerpo / letra.units_per_em() as f32;
        // Las cifras del reloj ocupan todas lo mismo, para que el texto no baile.
        let cifra = letra.glyph_index('0').and_then(|g| letra.glyph_hor_advance(g)).unwrap_or(0) as f32;
        let mut camino = PathBuilder::new();
        let mut x = 0.0;
        for c in texto.chars() {
            let Some(g) = letra.glyph_index(c) else { continue };
            let propio = letra.glyph_hor_advance(g).unwrap_or(0) as f32;
            let ancho = if peso == Peso::Medio && c.is_ascii_digit() { cifra } else { propio };
            letra.outline_glyph(g, &mut Pluma { camino: &mut camino, x: x + (ancho - propio) / 2.0 * e, e });
            x += ancho * e;
        }
        (camino.finish(), x)
    }

    pub fn ancho(&self, texto: &str, cuerpo: f32, peso: Peso) -> f32 {
        if peso == Peso::Dibujo {
            return cuerpo;
        }
        if icono_de(texto).is_some() {
            return cuerpo * 1.25;
        }
        let letra = &self.0[peso as usize];
        let de = |c| letra.glyph_index(c).and_then(|g| letra.glyph_hor_advance(g)).unwrap_or(0) as f32;
        let suma: f32 =
            texto.chars().map(|c| if peso == Peso::Medio && c.is_ascii_digit() { de('0') } else { de(c) }).sum();
        suma * cuerpo / letra.units_per_em() as f32
    }

    fn trazo(&self, texto: &str, cuerpo: f32, peso: Peso) -> (String, f32) {
        use resvg::tiny_skia::PathSegment as S;
        let (camino, ancho) = self.contorno(texto, cuerpo, peso);
        let mut d = String::new();
        for s in camino.iter().flat_map(|c| c.segments()) {
            let _ = match s {
                S::MoveTo(p) => write!(d, "M{} {}", p.x, p.y),
                S::LineTo(p) => write!(d, "L{} {}", p.x, p.y),
                S::QuadTo(a, p) => write!(d, "Q{} {} {} {}", a.x, a.y, p.x, p.y),
                S::CubicTo(a, b, p) => write!(d, "C{} {} {} {} {} {}", a.x, a.y, b.x, b.y, p.x, p.y),
                S::Close => write!(d, "Z"),
            };
        }
        (d, ancho)
    }

    /// Un texto en blanco sobre nada. La línea de base queda a `cuerpo` del borde de arriba.
    pub fn pintar(&self, texto: &str, cuerpo: f32, peso: Peso) -> Option<Pixmap> {
        if peso == Peso::Dibujo {
            let lado = cuerpo.round() as u32;
            let dibujo = Dibujo::TODOS.into_iter().find(|d| d.nombre() == texto);
            return dibujo.map_or_else(|| dibujar_ficha(texto, lado), |d| Some(dibujar(d, lado)));
        }
        if let Some(d) = icono_de(texto) {
            let lado = cuerpo * 1.25;
            let svg = format!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24"><path d="{d}" fill="none" stroke="#fff" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/></svg>"##
            );
            let arbol = usvg::Tree::from_str(&svg, &usvg::Options::default()).ok()?;
            let mut p = Pixmap::new(lado.ceil() as u32 + 4, (cuerpo * 1.4).ceil() as u32)?;
            // Centrado con la altura de las mayúsculas del texto que lo acompaña.
            let e = Transform::from_translate(2.0, cuerpo * 0.65 - lado / 2.0).pre_scale(lado / 24.0, lado / 24.0);
            resvg::render(&arbol, e, &mut p.as_mut());
            return Some(p);
        }
        let (camino, ancho) = self.contorno(texto, cuerpo, peso);
        let mut p = Pixmap::new(ancho.ceil() as u32 + 4, (cuerpo * 1.4).ceil() as u32)?;
        let mut pintura = Paint::default();
        pintura.set_color_rgba8(255, 255, 255, 255);
        p.fill_path(&camino?, &pintura, FillRule::Winding, Transform::from_translate(2.0, cuerpo.round()), None);
        Some(p)
    }
}
