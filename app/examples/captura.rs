//! Fotos del juego sin abrir ninguna ventana: `cargo run --release --example captura -- carpeta`
//! Con `guia` detrás de la carpeta solo hace las de la guía, paso a paso; con un número más, las de ese juego.
//! Con `bazas`, las de Corazones y Picas. Con `mahjong`, las del Mahjong.
//! Con `tableros`, las del Ajedrez, las Damas y el Backgammon.
//! Con `nuevos` detrás de la carpeta solo hace las del menú de juegos, la Carta blanca y el Buscaminas.
//! Con `readme` detrás de la carpeta, las fotos del README: cada juego, cada mesa, la guía y una pista.
//! Con `pelicula` detrás de la carpeta, guarda cuadro a cuadro la animación del README.
use nucleo::damas;
use nucleo::mahjong::Forma;
use nucleo::minas::Nivel;
use nucleo::partida::{Jugada, Reglas, Sitio};
use nucleo::salida::con_salida;
use sobremesa::ajustes::{Ajustes, Interruptor};
use sobremesa::arte::{Fichas, Letras, Mesa};
use sobremesa::escena::{Escena, Orden};
use sobremesa::guia::Guiado;
use sobremesa::interfaz::Panel;
use sobremesa::juego::Juego;
use sobremesa::memoria::Carpeta;
use sobremesa::mundo3::Material;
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

/// Los ajustes de fábrica, con ese juego.
fn de(juego: Juego) -> Ajustes {
    let mut ajustes = Ajustes::default();
    ajustes.juego = juego;
    ajustes
}

/// Cada paso de las guías.
fn la_guia(foto: &mut Foto, carpeta: &Path, letras: &Rc<Letras>) {
    let (w, h) = foto.tam;
    let solo = std::env::args().nth(3).and_then(|n| n.parse::<usize>().ok());
    for juego in Juego::TODOS.into_iter().filter(|j| solo.is_none_or(|n| n == *j as usize)) {
        let mut e = Escena::new(de(juego), letras.clone(), Carpeta::default(), 5);
        e.ventana_propia = true;
        e.medir(w as f32, h as f32, w as f32 / ANCHO);
        e.orden(Orden::Guia(Guiado::Empieza(juego)));
        e.asentar();
        for n in 0.. {
            (0..48).for_each(|_| {
                e.avanza(1.0 / 60.0);
            });
            foto.hacer(&e, &carpeta.join(format!("guia-{}-{n:02}.png", juego as usize)));
            if !e.sigue_la_guia() {
                break;
            }
            // Que al rival le dé tiempo a pensar.
            std::thread::sleep(std::time::Duration::from_millis(40));
        }
    }
}

/// El Mahjong: las cuatro torres, una pista, una pareja que se va, un callejón y el final.
fn el_mahjong(foto: &mut Foto, carpeta: &Path, letras: &Rc<Letras>) {
    let (w, h) = foto.tam;
    let pasar = |e: &mut Escena, cuadros: usize| {
        (0..cuadros).for_each(|_| {
            e.avanza(1.0 / 60.0);
        })
    };
    let mut hacer = |e: &Escena, nombre: &str| foto.hacer(e, &carpeta.join(format!("mahjong-{nombre}.png")));
    for forma in Forma::TODAS {
        let mut ajustes = de(Juego::Mahjong);
        ajustes.forma = forma;
        let mut e = Escena::new(ajustes, letras.clone(), Carpeta::default(), 21);
        e.ventana_propia = true;
        e.medir(w as f32, h as f32, w as f32 / ANCHO);
        e.entrada();
        if forma == Forma::Tortuga {
            pasar(&mut e, 26);
            hacer(&e, "entrada");
        }
        pasar(&mut e, 120);
        hacer(&e, forma.nombre());
        if forma != Forma::Tortuga {
            continue;
        }
        // Buscar la pareja de la de arriba del todo, y de una atrapada.
        for (y, que) in [(0.46, "busca"), (0.60, "busca-atrapada")] {
            e.mueve(w as f32 * 0.495, h as f32 * y);
            e.orden(Orden::Todo);
            pasar(&mut e, 30);
            hacer(&e, que);
        }
        // Querer coger una que no se puede, y las mismas fichas de otras maneras.
        e.orden(Orden::Cerrar);
        e.mueve(w as f32 * 0.44, h as f32 * 0.66);
        e.aprieta();
        e.suelta();
        pasar(&mut e, 30);
        hacer(&e, "globo");
        pasar(&mut e, 400);
        for fichas in Fichas::TODAS {
            e.orden(Orden::Fichas(fichas));
            pasar(&mut e, 3);
            hacer(&e, &format!("fichas-{}", fichas.nombre()));
        }
        e.orden(Orden::Panel(Panel::Aspecto));
        pasar(&mut e, 20);
        hacer(&e, "aspecto");
        e.orden(Orden::Cerrar);
        e.orden(Orden::Fichas(Fichas::Marfil));
        e.orden(Orden::Panel(Panel::Torres));
        e.mueve(w as f32 * 0.5, h as f32 * 0.4);
        pasar(&mut e, 20);
        hacer(&e, "torres");
        e.orden(Orden::Cerrar);
        for n in 0..14 {
            e.orden(Orden::Pista);
            if n == 13 {
                pasar(&mut e, 30);
                hacer(&e, "pista");
            }
            e.orden(Orden::Hazla);
            pasar(&mut e, if n == 13 { 9 } else { 2 });
        }
        hacer(&e, "se-van");
        pasar(&mut e, 80);
        for (orden, que) in [
            (Orden::Menu(1), "opciones"),
            (Orden::Panel(Panel::Marcas), "marcas"),
            (Orden::Panel(Panel::Ayuda), "ayuda"),
        ] {
            e.orden(orden);
            pasar(&mut e, 20);
            hacer(&e, que);
        }
        e.orden(Orden::Cerrar);
        for n in 0.. {
            e.orden(Orden::Pista);
            e.orden(Orden::Hazla);
            pasar(&mut e, 3);
            if n == 34 {
                pasar(&mut e, 60);
                hacer(&e, "medias");
            }
            if e.en_fiesta() {
                break;
            }
        }
        pasar(&mut e, 160);
        hacer(&e, "final");
    }
}

/// El Tintero en movimiento: cuadros seguidos desde un segundo dado, jugando con las pistas.
/// Argumentos: nivel de 0 a 4, número, desde qué cuadro, cuántos y cada cuántos.
fn tira_del_tintero(foto: &mut Foto, carpeta: &Path, letras: &Rc<Letras>) {
    let (w, h) = foto.tam;
    let n = |i: usize, si_no: usize| std::env::args().nth(i).and_then(|n| n.parse().ok()).unwrap_or(si_no);
    let mut ajustes = de(Juego::Tintero);
    ajustes.tinta = nucleo::tintero::Nivel::TODOS[n(3, 0).min(4)];
    let mut e = Escena::new(ajustes, letras.clone(), Carpeta::default(), n(4, 1) as u64);
    e.ventana_propia = true;
    e.medir(w as f32, h as f32, w as f32 / ANCHO);
    e.asentar();
    e.mueve(w as f32 * 0.5, h as f32 * 0.5);
    e.aprieta();
    e.suelta();
    let (desde, cuantos, cada) = (n(5, 0), n(6, 24), n(7, 2));
    for i in 0..desde + cuantos * cada {
        e.avanza(1.0 / 60.0);
        if i % 20 == 19 {
            e.orden(Orden::Pista);
            e.orden(Orden::Hazla);
        }
        if i >= desde && (i - desde) % cada == 0 {
            foto.hacer(&e, &carpeta.join(format!("tira-{:03}.png", (i - desde) / cada)));
        }
    }
}

/// El Tintero: cada nivel, una pista y cómo queda al jugar un rato.
fn el_tintero(foto: &mut Foto, carpeta: &Path, letras: &Rc<Letras>) {
    let (w, h) = foto.tam;
    let numero = std::env::args().nth(3).and_then(|n| n.parse::<u64>().ok()).unwrap_or(1);
    let pasar = |e: &mut Escena, cuadros: usize| {
        (0..cuadros).for_each(|_| {
            e.avanza(1.0 / 60.0);
        })
    };
    let mut hacer = |e: &Escena, nombre: &str| foto.hacer(e, &carpeta.join(format!("tintero-{nombre}.png")));
    for nivel in nucleo::tintero::Nivel::TODOS {
        let mut ajustes = de(Juego::Tintero);
        ajustes.tinta = nivel;
        let mut e = Escena::new(ajustes, letras.clone(), Carpeta::default(), numero);
        e.ventana_propia = true;
        e.medir(w as f32, h as f32, w as f32 / ANCHO);
        e.asentar();
        pasar(&mut e, 10);
        if nivel as u8 == 0 {
            hacer(&e, "espera");
        }
        let raton = |e: &mut Escena, x: f32, y: f32| e.mueve(w as f32 * x, h as f32 * y);
        raton(&mut e, 0.5, 0.5);
        e.aprieta();
        e.suelta();
        pasar(&mut e, 130);
        raton(&mut e, 0.36, 0.60);
        e.aprieta();
        for i in 0..40 {
            let t = i as f32 / 40.0;
            raton(&mut e, 0.36 + 0.13 * t, 0.60 + 0.05 * (t * 5.0).sin());
            pasar(&mut e, 1);
        }
        hacer(&e, nivel.nombre());
        e.suelta();
        e.orden(Orden::Pista);
        pasar(&mut e, 40);
        hacer(&e, &format!("{}-pista", nivel.nombre()));
        for n in 0..400 {
            e.orden(Orden::Hazla);
            pasar(&mut e, 14);
            if e.en_fiesta() {
                break;
            }
            if n % 12 == 11 && n < 40 {
                hacer(&e, &format!("{}-{n}", nivel.nombre()));
            }
            e.orden(Orden::Pista);
        }
        pasar(&mut e, 130);
        hacer(&e, &format!("{}-final", nivel.nombre()));
        if nivel as u8 == 0 {
            e.orden(Orden::Panel(Panel::Ayuda));
            pasar(&mut e, 20);
            hacer(&e, "ayuda");
            e.orden(Orden::Panel(Panel::Aspecto));
            pasar(&mut e, 20);
            hacer(&e, "aspecto");
        }
    }
}

/// Los de tablero: cómo empiezan, una pista, a medias, desde arriba, con otros materiales y el final.
fn los_tableros(foto: &mut Foto, carpeta: &Path, letras: &Rc<Letras>) {
    let (w, h) = foto.tam;
    let pasar = |e: &mut Escena, cuadros: usize| {
        (0..cuadros).for_each(|_| {
            e.avanza(1.0 / 60.0);
        })
    };
    // El rival piensa aparte, a su ritmo: hay que darle tiempo de verdad.
    let esperar = |e: &mut Escena| {
        for _ in 0..4000 {
            e.avanza(1.0 / 60.0);
            if e.me_toca() || e.en_fiesta() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    };
    let solo = std::env::args().nth(3).and_then(|n| n.parse::<usize>().ok());
    for juego in [Juego::Ajedrez, Juego::Damas, Juego::Backgammon] {
        if solo.is_some_and(|n| n != juego as usize) {
            continue;
        }
        let nombre = juego.nombre().to_lowercase();
        let mut hacer = |e: &Escena, que: &str| foto.hacer(e, &carpeta.join(format!("{nombre}-{que}.png")));
        let mut e = Escena::new(de(juego), letras.clone(), Carpeta::default(), 21);
        e.ventana_propia = true;
        e.medir(w as f32, h as f32, w as f32 / ANCHO);
        e.entrada();
        pasar(&mut e, 24);
        hacer(&e, "entrada");
        pasar(&mut e, if juego == Juego::Backgammon { 52 } else { 60 });
        hacer(&e, "empieza");
        esperar(&mut e);
        pasar(&mut e, 30);
        e.orden(Orden::Pista);
        pasar(&mut e, 45);
        hacer(&e, "pista");
        e.orden(Orden::Cerrar);
        for n in 1..=12 {
            esperar(&mut e);
            e.orden(Orden::Pista);
            e.orden(Orden::Hazla);
            if n == 12 {
                esperar(&mut e);
                pasar(&mut e, 200);
                hacer(&e, "medias");
                e.mueve(w as f32 * 0.38, h as f32 * 0.55);
                e.orden(Orden::Todo);
                pasar(&mut e, 12);
                hacer(&e, "derecho");
            }
        }
        pasar(&mut e, 400);
        for material in Material::TODOS {
            e.orden(Orden::Material(material));
            pasar(&mut e, 2);
            hacer(&e, material.nombre());
        }
        e.orden(Orden::Interruptor(Interruptor::Arriba));
        pasar(&mut e, 120);
        hacer(&e, "arriba");
        e.orden(Orden::Interruptor(Interruptor::Arriba));
        pasar(&mut e, 120);
        for (que, (x, y)) in [("girado-1", (-260.0, 0.0)), ("girado-2", (-420.0, -190.0))] {
            e.mueve(900.0, 600.0);
            e.aprieta_derecho();
            e.mueve(900.0 + x, 600.0 + y);
            e.suelta_derecho();
            pasar(&mut e, 2);
            hacer(&e, que);
        }
        e.orden(Orden::Interruptor(Interruptor::Arriba));
        pasar(&mut e, 120);
        e.orden(Orden::Interruptor(Interruptor::Arriba));
        e.orden(Orden::Material(Material::Madera));
        if juego != Juego::Backgammon {
            // Del otro lado, y con una ficha cogida.
            e.orden(Orden::Claras(false));
            e.orden(Orden::Empezar);
            e.orden(Orden::Empezar);
            esperar(&mut e);
            e.mueve(w as f32 * 0.40, h as f32 * 0.72);
            e.aprieta();
            e.suelta();
            pasar(&mut e, 40);
            hacer(&e, "oscuras");
            e.orden(Orden::Claras(true));
            e.orden(Orden::Empezar);
            e.orden(Orden::Empezar);
        }
        for (orden, que) in [
            (Orden::Nueva, "rival"),
            (Orden::Menu(1), "opciones"),
            (Orden::Panel(Panel::Aspecto), "aspecto"),
            (Orden::Panel(Panel::Marcas), "marcas"),
            (Orden::Panel(Panel::Ayuda), "ayuda"),
        ] {
            e.orden(orden);
            pasar(&mut e, 30);
            hacer(&e, que);
        }
        e.orden(Orden::Cerrar);
        for _ in 0..260 {
            esperar(&mut e);
            if e.en_fiesta() {
                break;
            }
            e.orden(Orden::Pista);
            e.orden(Orden::Hazla);
        }
        pasar(&mut e, 200);
        hacer(&e, "final");
    }
    if solo.is_some_and(|n| n < Juego::TODOS.len()) {
        return;
    }
    let mut ajustes = de(Juego::Damas);
    ajustes.damas = damas::Reglas::Inglesas;
    let mut e = Escena::new(ajustes, letras.clone(), Carpeta::default(), 21);
    e.medir(w as f32, h as f32, w as f32 / ANCHO);
    e.asentar();
    pasar(&mut e, 10);
    foto.hacer(&e, &carpeta.join("damas-inglesas.png"));
    let mut e = Escena::en_el_inicio(Ajustes::default(), letras.clone(), Carpeta::default(), 5);
    e.ventana_propia = true;
    e.medir(w as f32, h as f32, w as f32 / ANCHO);
    pasar(&mut e, 120);
    foto.hacer(&e, &carpeta.join("inicio-tableros.png"));
}

/// Corazones y Picas: pasando cartas, pidiendo, jugando y con las cuentas.
fn las_bazas(foto: &mut Foto, carpeta: &Path, letras: &Rc<Letras>) {
    let (w, h) = foto.tam;
    let pasar = |e: &mut Escena, cuadros: usize| {
        (0..cuadros).for_each(|_| {
            e.avanza(1.0 / 60.0);
        })
    };
    let mut hacer = |e: &Escena, nombre: &str| foto.hacer(e, &carpeta.join(format!("{nombre}.png")));
    let seguir = |e: &mut Escena, veces: usize| {
        for _ in 0..veces {
            e.orden(Orden::Pista);
            e.orden(Orden::Hazla);
            pasar(e, 40);
        }
    };
    for (juego, nombre) in [(Juego::Corazones, "corazones"), (Juego::Picas, "picas")] {
        let mut e = Escena::new(de(juego), letras.clone(), Carpeta::default(), 21);
        e.ventana_propia = true;
        e.medir(w as f32, h as f32, w as f32 / ANCHO);
        e.entrada();
        pasar(&mut e, 36);
        hacer(&e, &format!("{nombre}-reparto"));
        pasar(&mut e, 160);
        hacer(&e, &format!("{nombre}-empieza"));
        e.orden(Orden::Pista);
        pasar(&mut e, 40);
        hacer(&e, &format!("{nombre}-pista-1"));
        e.orden(Orden::Hazla);
        pasar(&mut e, 60);
        hacer(&e, &format!("{nombre}-luego"));
        let mut n = 0;
        while n < 7 {
            seguir(&mut e, 1);
            pasar(&mut e, 17);
            hacer(&e, &format!("{nombre}-juego-{n}"));
            n += 1;
        }
        pasar(&mut e, 300);
        e.orden(Orden::Pista);
        e.mueve(w as f32 * 0.5, h as f32 * 0.80);
        pasar(&mut e, 40);
        hacer(&e, &format!("{nombre}-pista-2"));
        for (orden, que) in [
            (Orden::Menu(0), "menu"),
            (Orden::Menu(1), "opciones"),
            (Orden::Panel(Panel::Marcas), "marcas"),
            (Orden::Panel(Panel::Ayuda), "ayuda"),
        ] {
            e.orden(orden);
            pasar(&mut e, 20);
            hacer(&e, &format!("{nombre}-{que}"));
        }
        e.orden(Orden::Cerrar);
        // Tres manos, hasta las cuentas, y el final.
        for _ in 0..3 {
            let antes = e.manos();
            while e.manos() == antes {
                seguir(&mut e, 1);
            }
            pasar(&mut e, 200);
            hacer(&e, &format!("{nombre}-cuentas-{}", e.manos()));
            e.orden(Orden::Mazo);
            pasar(&mut e, 100);
        }
        while !e.en_fiesta() {
            seguir(&mut e, 1);
            pasar(&mut e, 60);
            if !e.en_fiesta() && e.manos_acabadas() {
                e.orden(Orden::Mazo);
            }
        }
        pasar(&mut e, 200);
        hacer(&e, &format!("{nombre}-final"));
    }
}

/// El menú de juegos, la Carta blanca y el Buscaminas.
fn los_nuevos(foto: &mut Foto, carpeta: &Path, letras: &Rc<Letras>) {
    let (w, h) = foto.tam;
    let escala = w as f32 / ANCHO;
    let medir = |e: &mut Escena| {
        e.ventana_propia = true;
        e.medir(w as f32, h as f32, escala);
    };
    let pasar = |e: &mut Escena, cuadros: usize| {
        (0..cuadros).for_each(|_| {
            e.avanza(1.0 / 60.0);
        })
    };
    let mut hacer = |e: &Escena, nombre: &str| foto.hacer(e, &carpeta.join(format!("{nombre}.png")));

    // El menú, con cosas a medias y el ratón encima de una mesa.
    let guardado = std::env::temp_dir().join(format!("sobremesa-fotos-{}", std::process::id()));
    let guarda = || Carpeta::en(guardado.clone());
    let marcas = "robar 1 = 31 19 4 6 142 5210 98\nspider 1 = 9 6 2 3 300 1100 120\nminas 1 = 12 8 3 5 41 - 30\n";
    guarda().escribir("marcas.txt", marcas);
    for juego in [Juego::Solitario, Juego::Buscaminas] {
        let mut ajustes = de(juego);
        ajustes.nivel = Nivel::Intermedio;
        let mut e = Escena::new(ajustes, letras.clone(), guarda(), 5);
        if juego == Juego::Solitario {
            (0..3).for_each(|_| assert!(e.hacer(Jugada::Robar)));
            (0..214).for_each(|_| e.partida.tic());
        } else {
            e.toca_casilla(136, false);
        }
        e.guardar();
    }
    let mut e = Escena::en_el_inicio(Ajustes::default(), letras.clone(), guarda(), 5);
    medir(&mut e);
    hacer(&e, "inicio");
    e.mueve(w as f32 * 0.68, h as f32 * 0.38);
    pasar(&mut e, 50);
    hacer(&e, "inicio-encima");
    for i in 0..3 {
        e.orden(Orden::Menu(i));
        pasar(&mut e, 20);
        hacer(&e, &format!("inicio-menu-{i}"));
    }
    e.orden(Orden::Cerrar);
    pasar(&mut e, 20);
    e.orden(Orden::Juego(Juego::Spider));
    for n in 0..4 {
        pasar(&mut e, 9);
        hacer(&e, &format!("entrar-{n}"));
    }
    pasar(&mut e, 200);
    e.orden(Orden::Inicio);
    for n in 0..3 {
        pasar(&mut e, 9);
        hacer(&e, &format!("salir-{n}"));
    }
    std::fs::remove_dir_all(&guardado).expect("era solo para las fotos");

    // La Carta blanca.
    let ajustes = de(Juego::CartaBlanca);
    let (semilla, jugadas) = con_salida(3, Reglas::CartaBlanca);
    let mut e = Escena::new(ajustes, letras.clone(), Carpeta::default(), semilla);
    medir(&mut e);
    e.entrada();
    pasar(&mut e, 45);
    hacer(&e, "blanca-reparto");
    pasar(&mut e, 200);
    hacer(&e, "blanca-empieza");
    for (n, &j) in jugadas.iter().enumerate() {
        e.hacer(j);
        e.partida.tic();
        if n == jugadas.len() * 2 / 5 {
            pasar(&mut e, 200);
            hacer(&e, "blanca");
            e.orden(Orden::Pista);
            pasar(&mut e, 42);
            hacer(&e, "blanca-pista");
        }
        if e.se_acaba_sola() {
            pasar(&mut e, 90);
            hacer(&e, "blanca-lista");
            break;
        }
    }
    for (orden, nombre) in [
        (Orden::Menu(0), "blanca-menu"),
        (Orden::Menu(1), "blanca-opciones"),
        (Orden::Panel(Panel::Marcas), "blanca-marcas"),
        (Orden::Panel(Panel::Ayuda), "blanca-ayuda"),
    ] {
        e.orden(orden);
        pasar(&mut e, 20);
        hacer(&e, nombre);
    }

    // El Buscaminas, en sus tres tamaños y en todas las mesas.
    let jugar = |e: &mut Escena, hasta: f32| {
        // Siguiendo las pistas hasta tener abierta esa parte.
        while !e.ha_acabado() && e.parte_abierta() < hasta {
            e.orden(Orden::Pista);
            e.orden(Orden::Hazla);
        }
    };
    let de_minas = |nivel, mesa| {
        let mut ajustes = de(Juego::Buscaminas);
        ajustes.nivel = nivel;
        ajustes.mesas[Juego::Buscaminas as usize] = mesa;
        let mut e = Escena::new(ajustes, letras.clone(), Carpeta::default(), 77);
        medir(&mut e);
        e
    };
    for (i, mesa) in Mesa::TODAS.into_iter().enumerate() {
        let nivel = Nivel::TODOS[2 - i % 3];
        let mut e = de_minas(nivel, mesa);
        let (ancho, alto, _) = nivel.medidas();
        e.toca_casilla(alto / 2 * ancho + ancho / 2, false);
        jugar(&mut e, 0.45);
        pasar(&mut e, 700);
        hacer(&e, &format!("minas-{}", mesa.nombre()));
    }
    let mut e = de_minas(Nivel::Experto, Mesa::Aurora);
    e.entrada();
    pasar(&mut e, 24);
    hacer(&e, "minas-entrada");
    pasar(&mut e, 90);
    hacer(&e, "minas-cerrado");
    for (i, veces) in [(40, 1), (41, 2), (73, 2)] {
        (0..veces).for_each(|_| e.toca_casilla(i, true));
    }
    e.toca_casilla(8 * 30 + 15, false);
    pasar(&mut e, 9);
    hacer(&e, "minas-abriendo");
    jugar(&mut e, 0.3);
    e.orden(Orden::Pista);
    pasar(&mut e, 40);
    hacer(&e, "minas-pista");
    for (orden, nombre) in [
        (Orden::Menu(0), "minas-menu"),
        (Orden::Menu(1), "minas-opciones"),
        (Orden::Menu(2), "minas-ayudas"),
        (Orden::Panel(Panel::Medidas), "minas-medidas"),
        (Orden::Panel(Panel::Aspecto), "minas-aspecto"),
        (Orden::Panel(Panel::Marcas), "minas-marcas"),
        (Orden::Panel(Panel::Ayuda), "minas-ayuda"),
    ] {
        e.orden(orden);
        pasar(&mut e, 20);
        hacer(&e, nombre);
    }
    e.orden(Orden::Cerrar);
    pasar(&mut e, 20);
    let mina = e.una_mina();
    e.toca_casilla(mina, false);
    for (n, cuadros) in [10, 28, 80, 130].into_iter().enumerate() {
        pasar(&mut e, cuadros);
        hacer(&e, &format!("minas-pierde-{n}"));
    }
    let mut e = de_minas(Nivel::Intermedio, Mesa::Aurora);
    e.toca_casilla(136, false);
    jugar(&mut e, 2.0);
    for (n, cuadros) in [26, 110, 130].into_iter().enumerate() {
        pasar(&mut e, cuadros);
        hacer(&e, &format!("minas-gana-{n}"));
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
    // Con `ancha` al final, como con la ventana maximizada en un portátil.
    let ancha = std::env::args().nth(3).is_some_and(|a| a == "ancha");
    let tam = match (pelicula, ancha) {
        (true, _) => (1180, 840),
        (_, true) => (1440, 860),
        _ => (1770, 1260),
    };
    let mut foto = Foto { pintor: Pintor::new(device, queue, TextureFormat::Rgba8Unorm, letras.clone()), tam };
    foto.pintor.sin_prisa = true;

    if modo == "guia" {
        return la_guia(&mut foto, carpeta, &letras);
    }
    if modo == "tableros" || modo.is_empty() {
        los_tableros(&mut foto, carpeta, &letras);
        if modo == "tableros" {
            return;
        }
    }
    if modo == "mahjong" || modo.is_empty() {
        el_mahjong(&mut foto, carpeta, &letras);
        if modo == "mahjong" {
            return;
        }
    }
    if modo == "tintero-tira" {
        return tira_del_tintero(&mut foto, carpeta, &letras);
    }
    if modo == "tintero" || modo.is_empty() {
        el_tintero(&mut foto, carpeta, &letras);
        if modo == "tintero" {
            return;
        }
    }
    if modo == "bazas" || modo.is_empty() {
        las_bazas(&mut foto, carpeta, &letras);
        if modo == "bazas" {
            return;
        }
    }
    if modo == "nuevos" || modo.is_empty() {
        los_nuevos(&mut foto, carpeta, &letras);
        if modo == "nuevos" {
            return;
        }
    }
    // Las que se resuelven en menos jugadas, para que las fotos parezcan de una partida normal.
    let corta = |ajustes: &Ajustes, cuantas: u64| {
        let reglas = ajustes.reglas().expect("es de cartas");
        let salidas = (0..cuantas).map(|s| con_salida(s, reglas));
        salidas.min_by_key(|(_, j)| j.len()).expect("hay muchas")
    };
    let de_solitario = Ajustes::default();
    let mut de_spider = Ajustes::default();
    (de_spider.juego, de_spider.palos) = (Juego::Spider, 4);
    let ((semilla, jugadas), (semilla_spider, jugadas_spider)) = (corta(&de_solitario, 400), corta(&de_spider, 24));
    let mesa_de = |ajustes: &Ajustes, mesa, semilla| {
        let mut ajustes = *ajustes;
        ajustes.mesas[ajustes.juego as usize] = mesa;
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
    if modo == "readme" {
        let mut hacer = |e: &Escena, nombre: &str| foto.hacer(e, &carpeta.join(format!("{nombre}.png")));
        let ayudar = |e: &mut Escena, veces: usize, cuadros: usize| {
            for _ in 0..veces {
                // Al rival hay que darle tiempo a pensar.
                for _ in 0..4000 {
                    if e.me_toca() {
                        break;
                    }
                    e.avanza(1.0 / 60.0);
                    std::thread::sleep(std::time::Duration::from_millis(1));
                }
                e.orden(Orden::Pista);
                e.orden(Orden::Hazla);
                pasar(e, cuadros);
            }
        };
        hacer(&a_medias(Mesa::Tapete), "juego-00");
        hacer(&spider_a_medias(Mesa::Terciopelo), "juego-01");
        for (juego, veces, cuadros) in [
            (Juego::CartaBlanca, 26, 30),
            (Juego::Buscaminas, 60, 20),
            (Juego::Corazones, 7, 60),
            (Juego::Picas, 9, 60),
            (Juego::Mahjong, 16, 40),
            (Juego::Ajedrez, 9, 90),
            (Juego::Damas, 7, 90),
            (Juego::Backgammon, 9, 90),
        ] {
            let mut ajustes = de(juego);
            ajustes.nivel = Nivel::Intermedio;
            let mut e = mesa_de(&ajustes, ajustes.mesa(), 21);
            e.asentar();
            if juego == Juego::Buscaminas {
                e.toca_casilla(136, false);
            }
            ayudar(&mut e, veces, cuadros);
            pasar(&mut e, 330);
            hacer(&e, &format!("juego-{:02}", juego as usize));
        }
        let mut ajustes = de(Juego::Tintero);
        ajustes.tinta = nucleo::tintero::Nivel::Vertigo;
        let mut e = Escena::new(ajustes, letras.clone(), Carpeta::default(), 9);
        e.ventana_propia = true;
        e.medir(tam.0 as f32, tam.1 as f32, tam.0 as f32 / ANCHO);
        e.asentar();
        e.orden(Orden::Mazo);
        ayudar(&mut e, 14, 20);
        pasar(&mut e, 12);
        hacer(&e, &format!("juego-{:02}", Juego::Tintero as usize));
        for (i, mesa) in Mesa::TODAS.into_iter().enumerate() {
            hacer(&a_medias(mesa), &format!("mesa-{i}"));
        }
        let mut e = a_medias(Mesa::Marmol);
        e.orden(Orden::Pista);
        pasar(&mut e, 40);
        hacer(&e, "pista");
        let mut e = Escena::new(de(Juego::Ajedrez), letras.clone(), Carpeta::default(), 5);
        e.ventana_propia = true;
        e.medir(tam.0 as f32, tam.1 as f32, tam.0 as f32 / ANCHO);
        e.orden(Orden::Guia(Guiado::Empieza(Juego::Ajedrez)));
        e.asentar();
        for n in 0..9 {
            pasar(&mut e, 48);
            hacer(&e, &format!("guia-{n}"));
            e.sigue_la_guia();
            std::thread::sleep(std::time::Duration::from_millis(40));
        }
        return;
    }
    if pelicula {
        let mut n = 0;
        // Uno de cada tres cuadros: la animación va a veinte por segundo.
        let mut rodar = |e: &mut Escena, cuadros: usize| {
            for _ in 0..cuadros {
                pasar(e, 3);
                foto.hacer(e, &carpeta.join(format!("{n:04}.png")));
                n += 1;
            }
        };
        let en = |x: f32, y: f32| (tam.0 as f32 * x, tam.1 as f32 * y);
        // El menú, con el ratón paseándose por las mesas.
        let mut e = Escena::en_el_inicio(Ajustes::default(), letras.clone(), Carpeta::default(), 5);
        e.ventana_propia = true;
        e.medir(tam.0 as f32, tam.1 as f32, tam.0 as f32 / ANCHO);
        e.aparecer();
        for i in 0..38 {
            let t = (i as f32 / 30.0).min(1.0);
            let (x, y) = en(0.85 - 0.72 * t, 0.62 - 0.34 * t);
            e.mueve(x, y);
            rodar(&mut e, 1);
        }
        e.orden(Orden::Juego(Juego::Solitario));
        rodar(&mut e, 6);
        // El Solitario: se reparte, unas jugadas y una pista.
        let mut e = nueva(Mesa::Tapete);
        e.entrada();
        rodar(&mut e, 34);
        for &j in &jugadas[..3] {
            e.hacer(j);
            rodar(&mut e, 6);
        }
        e.orden(Orden::Pista);
        rodar(&mut e, 22);
        // Una torre del Mahjong y unas parejas que se van.
        let mut ajustes = de(Juego::Mahjong);
        ajustes.forma = Forma::Barco;
        let mut e = Escena::new(ajustes, letras.clone(), Carpeta::default(), 21);
        e.ventana_propia = true;
        e.medir(tam.0 as f32, tam.1 as f32, tam.0 as f32 / ANCHO);
        e.entrada();
        rodar(&mut e, 30);
        for _ in 0..3 {
            e.orden(Orden::Pista);
            rodar(&mut e, 4);
            e.orden(Orden::Hazla);
            rodar(&mut e, 7);
        }
        // El Ajedrez, a media partida.
        let mut e = Escena::new(de(Juego::Ajedrez), letras.clone(), Carpeta::default(), 21);
        e.ventana_propia = true;
        e.medir(tam.0 as f32, tam.1 as f32, tam.0 as f32 / ANCHO);
        let esperar = |e: &mut Escena| {
            for _ in 0..4000 {
                e.avanza(1.0 / 60.0);
                if e.me_toca() {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
        };
        for _ in 0..8 {
            esperar(&mut e);
            e.orden(Orden::Pista);
            e.orden(Orden::Hazla);
        }
        esperar(&mut e);
        pasar(&mut e, 300);
        for _ in 0..2 {
            e.orden(Orden::Pista);
            e.orden(Orden::Hazla);
            rodar(&mut e, 26);
            esperar(&mut e);
        }
        // El Tintero, con las bolas rodando.
        let mut ajustes = de(Juego::Tintero);
        ajustes.tinta = nucleo::tintero::Nivel::Vertigo;
        let mut e = Escena::new(ajustes, letras.clone(), Carpeta::default(), 9);
        e.ventana_propia = true;
        e.medir(tam.0 as f32, tam.1 as f32, tam.0 as f32 / ANCHO);
        e.asentar();
        e.orden(Orden::Mazo);
        for i in 0..260 {
            pasar(&mut e, 1);
            if i % 20 == 19 {
                e.orden(Orden::Pista);
                e.orden(Orden::Hazla);
            }
        }
        for i in 0..52 {
            rodar(&mut e, 1);
            if i % 7 == 6 {
                e.orden(Orden::Pista);
                e.orden(Orden::Hazla);
            }
        }
        // Y el final del Solitario.
        let mut e = nueva(Mesa::Tapete);
        for &j in &jugadas {
            if e.se_acaba_sola() {
                break;
            }
            e.hacer(j);
        }
        (0..jugadas.len()).for_each(|_| e.partida.tic());
        pasar(&mut e, 400);
        e.orden(Orden::Completar);
        rodar(&mut e, 12);
        while !e.en_fiesta() {
            pasar(&mut e, 1);
        }
        e.elegir_fiesta(0);
        rodar(&mut e, 92);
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
