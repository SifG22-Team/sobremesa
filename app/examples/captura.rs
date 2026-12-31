//! Fotos del juego sin abrir ninguna ventana: `cargo run --release --example captura -- carpeta`
//! Con `pelicula` detrás de la carpeta, guarda cuadro a cuadro la animación del README.
use nucleo::salida::con_salida;
use sobremesa::ajustes::Ajustes;
use sobremesa::arte::{Letras, Mesa};
use sobremesa::escena::{Escena, Orden};
use sobremesa::interfaz::Panel;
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
    let pelicula = std::env::args().nth(2).as_deref() == Some("pelicula");
    let tam = if pelicula { (1180, 840) } else { (1770, 1260) };
    let mut foto = Foto { pintor: Pintor::new(device, queue, TextureFormat::Rgba8Unorm, letras.clone()), tam };

    // La que se resuelve en menos jugadas, para que las fotos parezcan de una partida normal.
    let semilla = (0..400).map(|s| con_salida(s, 1)).min_by_key(|(_, j)| j.len()).expect("hay muchas").0;
    let nueva = |mesa| {
        let mut ajustes = Ajustes::default();
        ajustes.mesa = mesa;
        let mut e = Escena::new(ajustes, letras.clone(), Carpeta::default(), semilla);
        e.ventana_propia = true;
        e.medir(tam.0 as f32, tam.1 as f32, tam.0 as f32 / ANCHO);
        e
    };
    let (_, jugadas) = con_salida(semilla, 1);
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
        let mut e = nueva(Mesa::Tapete);
        rodar(&mut e, 62);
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
    for mesa in Mesa::TODAS {
        hacer(&a_medias(mesa), mesa.nombre());
    }

    // Menús, paneles y avisos.
    let mut e = a_medias(Mesa::Tapete);
    e.actualizable = true;
    e.hay_nueva("0.4.0".into(), true);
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
