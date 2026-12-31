//! Saca las doce figuras de la baraja de Dmitry Fomin y las deja listas para teñir.
//! `cargo run --example figuras -- baraja.svg recursos/figuras`
//!
//! Cada color pasa a ser una clave (@N, @B, @R, @Y, @W). Se quitan el papel, los números y los símbolos de
//! las esquinas, que pone el juego con su letra.
use resvg::tiny_skia::PathSegment as S;
use resvg::usvg::{self, Node, Paint};
use std::fmt::Write;

struct Trozo {
    caja: usvg::Rect,
    d: Box<dyn Fn(f32, f32) -> String>,
    relleno: Option<([u8; 3], bool)>,
    trazo: Option<([u8; 3], f32)>,
}

fn color(p: &Paint) -> [u8; 3] {
    match p {
        Paint::Color(c) => [c.red, c.green, c.blue],
        _ => panic!("solo hay colores lisos"),
    }
}

fn clave(c: [u8; 3]) -> &'static str {
    let [r, g, b] = c.map(|v| v > 200);
    match (r, g, b) {
        (true, true, true) => "@W",
        (true, true, false) => "@Y",
        (true, false, false) => "@R",
        _ if c[2] > 120 => "@B",
        _ => "@N",
    }
}

fn recoger(grupo: &usvg::Group, trozos: &mut Vec<Trozo>) {
    for nodo in grupo.children() {
        match nodo {
            Node::Group(g) => recoger(g, trozos),
            Node::Path(p) if p.is_visible() => {
                let t = p.abs_transform();
                let camino = p.data().clone().transform(t).expect("camino válido");
                let caja = camino.bounds();
                let d = move |ox: f32, oy: f32| {
                    let mut d = String::new();
                    let n = |v: f32| ((v * 10.0).round() / 10.0).to_string();
                    for s in camino.segments() {
                        let _ = match s {
                            S::MoveTo(p) => write!(d, "M{} {}", n(p.x - ox), n(p.y - oy)),
                            S::LineTo(p) => write!(d, "L{} {}", n(p.x - ox), n(p.y - oy)),
                            S::QuadTo(a, p) => {
                                write!(d, "Q{} {} {} {}", n(a.x - ox), n(a.y - oy), n(p.x - ox), n(p.y - oy))
                            }
                            S::CubicTo(a, b, p) => write!(
                                d,
                                "C{} {} {} {} {} {}",
                                n(a.x - ox),
                                n(a.y - oy),
                                n(b.x - ox),
                                n(b.y - oy),
                                n(p.x - ox),
                                n(p.y - oy)
                            ),
                            S::Close => write!(d, "Z"),
                        };
                    }
                    d
                };
                let escala = (t.sx * t.sy - t.kx * t.ky).abs().sqrt();
                trozos.push(Trozo {
                    caja,
                    d: Box::new(d),
                    relleno: p.fill().map(|f| (color(f.paint()), f.rule() == usvg::FillRule::EvenOdd)),
                    trazo: p.stroke().map(|s| (color(s.paint()), s.width().get() * escala)),
                });
            }
            _ => {}
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [entrada, salida] = &args[..] else { panic!("faltan el archivo y la carpeta") };
    let svg = std::fs::read_to_string(entrada).expect("se lee la baraja");
    let arbol = usvg::Tree::from_str(&svg, &usvg::Options::default()).expect("es un SVG");
    let mut trozos = Vec::new();
    recoger(arbol.root(), &mut trozos);

    // Cada carta empieza con su papel: un rectángulo blanco de 359 × 539.
    let papeles: Vec<usvg::Rect> = trozos
        .iter()
        .map(|t| t.caja)
        .filter(|c| (c.width() - 359.0).abs() < 2.0 && (c.height() - 539.0).abs() < 2.0)
        .collect();
    println!("{} cartas y {} trozos", papeles.len(), trozos.len());
    for papel in &papeles {
        let (ox, oy) = (papel.left() - 0.5, papel.top() - 0.5);
        let dentro: Vec<(&Trozo, [f32; 4])> = trozos
            .iter()
            .map(|t| (t, [t.caja.left() - ox, t.caja.top() - oy, t.caja.right() - ox, t.caja.bottom() - oy]))
            .filter(|(t, c)| {
                let (x, y) = ((c[0] + c[2]) / 2.0, (c[1] + c[3]) / 2.0);
                x > 0.0 && x < 360.0 && y > 0.0 && y < 540.0 && t.caja != *papel
            })
            .collect();
        println!("\ncarta en {ox:.0},{oy:.0}: {} trozos", dentro.len());
        let mut fuera = String::new();
        let mut esquinas = 0;
        for (t, c) in &dentro {
            let (w, h) = (c[2] - c[0], c[3] - c[1]);
            // Lo que está en la esquina de arriba a la izquierda, o en su gemela, es el índice o el símbolo grande.
            let arriba = c[2] < 122.0 && c[3] < 140.0;
            let abajo = c[0] > 238.0 && c[1] > 400.0;
            if t.trazo.is_none() && (arriba || abajo) && w > 12.0 && h > 20.0 {
                esquinas += 1;
                println!("  quito {} {:.0?}", t.relleno.map_or("", |r| clave(r.0)), c);
                continue;
            }
            let _ = write!(fuera, r#"<path d="{}""#, (t.d)(ox, oy));
            match t.relleno {
                Some((c, par)) => {
                    let _ =
                        write!(fuera, r#" fill="{}"{}"#, clave(c), if par { r#" fill-rule="evenodd""# } else { "" });
                }
                None => fuera.push_str(r#" fill="none""#),
            }
            if let Some((c, w)) = t.trazo {
                let _ = write!(fuera, r#" stroke="{}" stroke-width="{:.2}""#, clave(c), w);
            }
            fuera.push_str("/>\n");
        }
        println!("  {esquinas} quitados, {} kB", fuera.len() / 1000);
        if dentro.len() > 100 {
            let nombre = format!("{salida}/{ox:.0}-{oy:.0}.txt");
            std::fs::write(&nombre, fuera).expect("se escribe la figura");
        }
    }
}
