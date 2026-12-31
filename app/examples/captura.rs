//! Fotos del juego sin abrir ninguna ventana: `cargo run --release --example captura -- carpeta`
//! Con `pelicula` o `pelicula-spider` detrás de la carpeta, guarda cuadro a cuadro las animaciones del README.
use nucleo::partida::{Jugada, Sitio};
use nucleo::salida::con_salida;
use sobremesa::ajustes::Ajustes;
use sobremesa::arte::{Letras, Mesa};
use sobremesa::escena::{Escena, Orden};
use sobremesa::interfaz::Panel;
use sobremesa::juego::Juego;
use sobremesa::memoria::Carpeta;
use sobremesa::pintor::{pedir_grafica, Pintor};
use std::path::Path;
use std::rc::Rc;
use wgpu::*;

/// Lo que mide la ventana sin contar la escala.
const ANCHO: f32 = 1180.0;

struct Foto {
    pintor: Pintor,
    tam: (u32, u32),
}

impl Foto {
    fn hacer(&mut self, escena: &Escena, archivo: &Path) {
        let (w, h) = self.tam;
        let t = self.pintor.device.create_texture(&TextureDescriptor {
            label: None,
            size: Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::Rgba8Unorm,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        self.pintor.pintar(escena, &t.create_view(&Default::default()), self.tam, w as f32 / ANCHO);
        let fila = (w * 4).next_multiple_of(256);
        let b = self.pintor.device.create_buffer(&BufferDescriptor {
            label: None,
            size: (fila * h) as u64,
            usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut orden = self.pintor.device.create_command_encoder(&Default::default());
        orden.copy_texture_to_buffer(
            t.as_image_copy(),
            TexelCopyBufferInfo {
                buffer: &b,
                layout: TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(fila), rows_per_image: None },
            },
            t.size(),
        );
        self.pintor.queue.submit([orden.finish()]);
        b.map_async(MapMode::Read, .., |r| r.expect("se puede leer"));
        self.pintor.device.poll(PollType::wait_indefinitely()).expect("la gráfica acaba");
        let datos = b.get_mapped_range(..).expect("ya está leído");
        let puntos: Vec<u8> = datos.chunks(fila as usize).flat_map(|f| &f[..w as usize * 4]).copied().collect();
        let mut png = png::Encoder::new(std::fs::File::create(archivo).expect("se crea el archivo"), w, h);
        png.set_color(png::ColorType::Rgba);
        png.set_depth(png::BitDepth::Eight);
        png.set_compression(png::Compression::Fast);
        png.write_header().and_then(|mut e| e.write_image_data(&puntos)).expect("se guarda la foto");
    }
}

fn main() {
    let carpeta = std::env::args().nth(1).expect("falta la carpeta");
    let carpeta = Path::new(&carpeta);
    std::fs::create_dir_all(carpeta).expect("se crea la carpeta");
    let instancia = Instance::new(InstanceDescriptor::new_without_display_handle());
    let (adaptador, device, queue) = pedir_grafica(&instancia, None).expect("hay tarjeta gráfica");
    println!("{:?}", adaptador.get_info());
    let letras = Rc::new(Letras::default());
    let modo = std::env::args().nth(2).unwrap_or_default();
    let pelicula = modo.starts_with("pelicula");
    let tam = if pelicula { (1180, 840) } else { (1770, 1260) };
    let mut foto = Foto { pintor: Pintor::new(device, queue, TextureFormat::Rgba8Unorm, letras.clone()), tam };

    // Las que se resuelven en menos jugadas, para que las fotos parezcan de una partida normal.
    let corta = |ajustes: &Ajustes, cuantas: u64| {
        let salidas = (0..cuantas).map(|s| con_salida(s, ajustes.reglas()));
        salidas.min_by_key(|(_, j)| j.len()).expect("hay muchas")
    };
    let de_solitario = Ajustes::default();
    let mut de_spider = Ajustes::default();
    (de_spider.juego, de_spider.palos) = (Juego::Spider, 4);
    let ((semilla, jugadas), (semilla_spider, jugadas_spider)) = (corta(&de_solitario, 400), corta(&de_spider, 24));
    let mesa_de = |ajustes: &Ajustes, mesa, semilla| {
        let mut ajustes = *ajustes;
        ajustes.mesa = mesa;
        let mut e = Escena::new(ajustes, letras.clone(), Carpeta::default(), semilla);
        e.ventana_propia = true;
        e.medir(tam.0 as f32, tam.1 as f32, tam.0 as f32 / ANCHO);
        e
    };
    let nueva = |mesa| mesa_de(&de_solitario, mesa, semilla);
    let nueva_spider = |mesa| mesa_de(&de_spider, mesa, semilla_spider);
    let mitad = jugadas.len() * 11 / 20;
    let pasar = |e: &mut Escena, cuadros: usize| {
        (0..cuadros).for_each(|_| {
            e.avanza(1.0 / 60.0);
        })
    };
    let a_medias = |mesa| {
        let mut e = nueva(mesa);
        jugadas[..mitad].iter().for_each(|&j| assert!(e.hacer(j)));
        (0..mitad).for_each(|_| e.partida.tic());
        pasar(&mut e, 200);
        e
    };
    // Hasta que haya dos escaleras hechas.
    let spider_a_medias = |mesa| {
        let mut e = nueva_spider(mesa);
        for &j in &jugadas_spider {
            e.hacer(j);
            (0..3).for_each(|_| e.partida.tic());
            if e.partida.mesa().bases.iter().flatten().count() == 26 {
                break;
            }
        }
        pasar(&mut e, 300);
        e
    };
    if pelicula {
        let mut n = 0;
        // Uno de cada dos cuadros: la animación va a treinta por segundo.
        let mut rodar = |e: &mut Escena, cuadros: usize| {
            for _ in 0..cuadros {
                pasar(e, 2);
                foto.hacer(e, &carpeta.join(format!("{n:04}.png")));
                n += 1;
            }
        };
        if modo == "pelicula-spider" {
            let puestas = |e: &Escena| e.partida.mesa().bases.iter().flatten().count();
            let mut e = nueva_spider(Mesa::Aurora);
            e.entrada();
            rodar(&mut e, 66);
            // Dónde se completa cada escalera, y la que llega antes después de un reparto.
            let (mut repartida, mut mejor) = (0, (usize::MAX, 0, 0));
            for (i, &j) in jugadas_spider.iter().enumerate() {
                let antes = puestas(&e);
                e.hacer(j);
                if j == Jugada::Robar {
                    repartida = i;
                } else if puestas(&e) > antes && repartida > 0 {
                    mejor = mejor.min((i - repartida, repartida, i));
                }
            }
            println!("del reparto a la escalera: {mejor:?}");
            let hasta = |n: usize| {
                let mut e = nueva_spider(Mesa::Aurora);
                jugadas_spider[..n].iter().for_each(|&j| assert!(e.hacer(j)));
                (0..n * 3).for_each(|_| e.partida.tic());
                pasar(&mut e, 300);
                e
            };
            let mut e = hasta(mejor.1);
            rodar(&mut e, 8);
            for &j in &jugadas_spider[mejor.1..=mejor.2] {
                e.hacer(j);
                rodar(&mut e, if j == Jugada::Robar { 26 } else { 9 });
            }
            rodar(&mut e, 34);
            e.orden(Orden::Pista);
            rodar(&mut e, 34);
            let mut e = hasta(jugadas_spider.len() - 1);
            rodar(&mut e, 5);
            e.hacer(jugadas_spider[jugadas_spider.len() - 1]);
            while !e.en_fiesta() {
                rodar(&mut e, 1);
            }
            e.elegir_fiesta(1);
            rodar(&mut e, 105);
            return println!("{n} cuadros");
        }
        let mut e = nueva(Mesa::Tapete);
        e.entrada();
        rodar(&mut e, 66);
        for &j in &jugadas[..5] {
            e.hacer(j);
            rodar(&mut e, 9);
        }
        e.orden(Orden::Pista);
        rodar(&mut e, 55);
        let mut e = nueva(Mesa::Tapete);
        for &j in &jugadas {
            if e.se_acaba_sola() {
                break;
            }
            e.hacer(j);
        }
        (0..jugadas.len()).for_each(|_| e.partida.tic());
        e.orden(Orden::Pista);
        pasar(&mut e, 400);
        rodar(&mut e, 14);
        e.orden(Orden::Completar);
        while !e.en_fiesta() {
            rodar(&mut e, 1);
        }
        e.elegir_fiesta(0);
        rodar(&mut e, 135);
        return println!("{n} cuadros");
    }
    let mut hacer = |e: &Escena, nombre: &str| foto.hacer(e, &carpeta.join(format!("{nombre}.png")));

    // El Spider.
    for (mesa, nombre) in [(Mesa::Tapete, "spider"), (Mesa::Aurora, "spider-aurora")] {
        hacer(&spider_a_medias(mesa), nombre);
    }
    let mut e = nueva_spider(Mesa::Tapete);
    pasar(&mut e, 200);
    hacer(&e, "spider-empieza");
    e.entrada();
    pasar(&mut e, 48);
    hacer(&e, "spider-reparto");
    let mut e = spider_a_medias(Mesa::Terciopelo);
    e.orden(Orden::Pista);
    pasar(&mut e, 42);
    hacer(&e, "spider-pista");
    for (orden, nombre) in [
        (Orden::Panel(Panel::Juegos), "panel-juegos"),
        (Orden::Menu(0), "spider-menu"),
        (Orden::Menu(1), "spider-opciones"),
        (Orden::Panel(Panel::Marcas), "spider-marcas"),
        (Orden::Panel(Panel::Ayuda), "spider-ayuda"),
    ] {
        e.orden(orden);
        pasar(&mut e, 20);
        hacer(&e, nombre);
    }
    // Repartiendo, con la pista del reparto y con una escalera subiendo.
    let (mut repartida, mut subida) = (false, false);
    let mut e = nueva_spider(Mesa::Prisma);
    for &j in &jugadas_spider {
        pasar(&mut e, 40);
        let antes = e.partida.mesa().bases.iter().flatten().count();
        if j == Jugada::Robar && !repartida {
            e.orden(Orden::Pista);
            pasar(&mut e, 60);
            hacer(&e, "spider-pista-reparto");
            e.hacer(j);
            pasar(&mut e, 14);
            hacer(&e, "spider-repartiendo");
            repartida = true;
            continue;
        }
        e.hacer(j);
        if e.partida.mesa().bases.iter().flatten().count() > antes && !subida {
            pasar(&mut e, 12);
            hacer(&e, "spider-escalera-1");
            pasar(&mut e, 22);
            hacer(&e, "spider-escalera-2");
            subida = true;
        }
    }
    // Una columna larguísima.
    let mut facil = Ajustes::default();
    (facil.juego, facil.palos) = (Juego::Spider, 1);
    let mut e = mesa_de(&facil, Mesa::Marmol, 300);
    for _ in 0..90 {
        let (sitios, n) = (1..10, 1..=13);
        let todas = sitios.flat_map(|de| n.clone().rev().map(move |cuantas| (Sitio::Columna(de), cuantas)));
        let jugada = todas.map(|(de, cuantas)| Jugada::Mover { de, a: Sitio::Columna(0), cuantas });
        match jugada.chain([Jugada::Robar]).find(|j| e.partida.vale(*j)) {
            Some(j) => e.hacer(j),
            None => break,
        };
    }
    pasar(&mut e, 200);
    hacer(&e, "spider-larga");
    let mut e = nueva_spider(Mesa::Tapete);
    jugadas_spider.iter().for_each(|&j| assert!(e.hacer(j)));
    while !e.en_fiesta() {
        e.avanza(1.0 / 60.0);
    }
    for (cual, cuadros) in [(0, 150), (0, 200), (1, 150)] {
        e.elegir_fiesta(cual);
        pasar(&mut e, cuadros);
        hacer(&e, &format!("spider-final-{cual}-{cuadros}"));
    }
    if modo == "spider" {
        return;
    }
    for mesa in Mesa::TODAS {
        hacer(&a_medias(mesa), mesa.nombre());
    }

    // Menús, paneles y avisos.
    let mut e = a_medias(Mesa::Tapete);
    e.actualizable = true;
    e.hay_nueva("0.5.0".into(), true);
    pasar(&mut e, 30);
    hacer(&e, "version-nueva");
    e.semaforo = true;
    e.ventana_propia = false;
    hacer(&e, "version-nueva-mac");
    (e.semaforo, e.ventana_propia, e.nueva) = (false, true, None);
    pasar(&mut e, 700);
    for (i, nombre) in ["menu-juego", "menu-opciones", "menu-ayuda"].into_iter().enumerate() {
        e.orden(Orden::Menu(i));
        pasar(&mut e, 20);
        hacer(&e, nombre);
    }
    let paneles = [
        (Panel::Aspecto, "panel-aspecto"),
        (Panel::Marcas, "panel-marcas"),
        (Panel::Dias, "panel-dias"),
        (Panel::Ayuda, "panel-ayuda"),
        (Panel::Acerca, "panel-acerca"),
        (Panel::Numero, "panel-numero"),
    ];
    for (panel, nombre) in paneles {
        e.orden(Orden::Panel(panel));
        pasar(&mut e, 20);
        hacer(&e, nombre);
    }
    let mut e = a_medias(Mesa::Marmol);
    e.orden(Orden::Pista);
    pasar(&mut e, 42);
    hacer(&e, "pista");

    // Con una carta en la mano.
    let mut e = nueva(Mesa::Prisma);
    pasar(&mut e, 150);
    e.mueve(tam.0 as f32 * 0.86, tam.1 as f32 * 0.62);
    e.aprieta();
    for i in 0..40 {
        e.mueve(tam.0 as f32 * (0.86 - i as f32 * 0.004), tam.1 as f32 * (0.62 + i as f32 * 0.002));
        e.avanza(1.0 / 60.0);
    }
    hacer(&e, "mano");

    let mut e = nueva(Mesa::Terciopelo);
    e.entrada();
    pasar(&mut e, 52);
    hacer(&e, "reparto");

    // Los dos finales.
    for (cual, mesa) in [Mesa::Tapete, Mesa::Aurora].into_iter().enumerate() {
        let mut e = nueva(mesa);
        for &j in &jugadas {
            if e.se_acaba_sola() {
                break;
            }
            e.hacer(j);
        }
        pasar(&mut e, 90);
        hacer(&e, &format!("lista-{}", mesa.nombre()));
        e.orden(Orden::Completar);
        while !e.en_fiesta() {
            e.avanza(1.0 / 60.0);
        }
        e.elegir_fiesta(cual as u8);
        for (n, cuadros) in [(1, 100), (2, 110), (3, 140)] {
            pasar(&mut e, cuadros);
            hacer(&e, &format!("final-{}-{n}", mesa.nombre()));
        }
    }
}
