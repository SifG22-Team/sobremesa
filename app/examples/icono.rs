//! Prueba y prepara los iconos. `cargo run --example icono -- hoja salida.png a.svg b.svg…` los enseña a tamaño real;
//! `cargo run --example icono -- ico salida.ico grande.svg pequeno.svg` hace el archivo de Windows;
//! `… -- icns salida.icns dibujo.svg`, el del Mac, y `… -- 512 salida.png dibujo.svg`, una imagen de ese lado.
use resvg::tiny_skia::{Color, Pixmap, PixmapPaint, Transform};
use resvg::usvg;

const TAMANOS: [u32; 9] = [16, 20, 24, 32, 40, 48, 64, 128, 256];

fn pintar(archivo: &str, lado: u32) -> Pixmap {
    let svg = std::fs::read_to_string(archivo).expect("se lee el dibujo");
    let arbol = usvg::Tree::from_str(&svg, &usvg::Options::default()).expect("el dibujo es correcto");
    let mut p = Pixmap::new(lado, lado).expect("cabe");
    let e = lado as f32 / arbol.size().width();
    resvg::render(&arbol, Transform::from_scale(e, e), &mut p.as_mut());
    p
}

fn png(p: &Pixmap) -> Vec<u8> {
    let sueltos: Vec<u8> = p
        .pixels()
        .iter()
        .flat_map(|c| {
            let c = c.demultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        })
        .collect();
    let mut datos = Vec::new();
    let mut e = png::Encoder::new(&mut datos, p.width(), p.height());
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    e.write_header().and_then(|mut e| e.write_image_data(&sueltos)).expect("se escribe");
    datos
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (que, salida, dibujos) = (&args[0], &args[1], &args[2..]);
    if que == "ico" {
        let imagenes: Vec<(u32, Vec<u8>)> = TAMANOS
            .iter()
            .map(|&t| (t, png(&pintar(&dibujos[usize::from(t <= 32 && dibujos.len() > 1)], t))))
            .collect();
        let mut ico: Vec<u8> = vec![0, 0, 1, 0, imagenes.len() as u8, 0];
        let mut desde = 6 + 16 * imagenes.len() as u32;
        for (t, datos) in &imagenes {
            let lado = if *t == 256 { 0 } else { *t as u8 };
            ico.extend([lado, lado, 0, 0, 1, 0, 32, 0]);
            ico.extend((datos.len() as u32).to_le_bytes());
            ico.extend(desde.to_le_bytes());
            desde += datos.len() as u32;
        }
        imagenes.iter().for_each(|(_, datos)| ico.extend(datos));
        return std::fs::write(salida, ico).expect("se guarda");
    }
    if que == "icns" {
        // Cada tamaño tiene su nombre; los del 11 al 14 son para pantallas de doble resolución.
        let tamanos = [
            ("ic11", 32),
            ("ic12", 64),
            ("ic07", 128),
            ("ic13", 256),
            ("ic08", 256),
            ("ic14", 512),
            ("ic09", 512),
            ("ic10", 1024),
        ];
        let mut dentro = Vec::new();
        for (nombre, lado) in tamanos {
            let datos = png(&pintar(&dibujos[0], lado));
            dentro.extend(nombre.as_bytes());
            dentro.extend((datos.len() as u32 + 8).to_be_bytes());
            dentro.extend(datos);
        }
        let todo = [b"icns".as_slice(), &(dentro.len() as u32 + 8).to_be_bytes(), &dentro].concat();
        return std::fs::write(salida, todo).expect("se guarda");
    }
    if let Ok(lado) = que.parse() {
        return std::fs::write(salida, png(&pintar(&dibujos[0], lado))).expect("se guarda");
    }
    // Cada dibujo en una fila, sobre barra de tareas oscura y clara, y los pequeños también ampliados.
    let mut hoja = Pixmap::new(1500, 300 * dibujos.len() as u32).expect("cabe");
    hoja.fill(Color::from_rgba8(32, 34, 38, 255));
    for (i, d) in dibujos.iter().enumerate() {
        let y = i as i32 * 300 + 20;
        let mut claro = Pixmap::new(430, 260).expect("cabe");
        claro.fill(Color::from_rgba8(238, 240, 244, 255));
        hoja.draw_pixmap(1050, y, claro.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
        let mut poner = |x: i32, y: i32, lado: u32, aumento: f32| {
            let e = Transform::from_row(aumento, 0.0, 0.0, aumento, x as f32, y as f32);
            hoja.draw_pixmap(0, 0, pintar(d, lado).as_ref(), &PixmapPaint::default(), e, None);
        };
        poner(20, y, 256, 1.0);
        poner(310, y + 60, 128, 1.0);
        for (x, lado) in [(470, 64), (550, 48), (610, 32), (655, 24), (690, 16)] {
            poner(x, y + 100, lado, 1.0);
        }
        poner(740, y + 50, 24, 6.0);
        poner(900, y + 50, 16, 8.0);
        poner(1070, y + 30, 200, 1.0);
        for (x, lado) in [(1300, 48), (1365, 32), (1412, 24)] {
            poner(x, y + 100, lado, 1.0);
        }
    }
    std::fs::write(salida, png(&hoja)).expect("se guarda");
}
