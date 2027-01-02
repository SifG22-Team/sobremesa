// Sin consola detrás en Windows.
#![cfg_attr(windows, windows_subsystem = "windows")]

use nucleo::minas::Nivel;
use nucleo::salida::Salida;
use sobremesa::ajustes::{Ajustes, Interruptor};
use sobremesa::arte::{icono_del_programa, Letras, Mesa};
use sobremesa::escena::{Escena, Orden, Pedido};
use sobremesa::guia::Guiado;
use sobremesa::interfaz::{Panel, Tecla};
use sobremesa::juego::Juego;
use sobremesa::marcas;
use sobremesa::marco::Boton;
#[cfg(windows)]
use sobremesa::marco::Gesto;
#[cfg(not(windows))]
use sobremesa::marco::Toca;
use sobremesa::memoria::Carpeta;
use sobremesa::nueva::{self, Buscadora, Lista};
use sobremesa::pintor::{pedir_grafica, Pintor};
use sobremesa::sonido::Altavoz;
use sobremesa::unica::{pedir_turno, Turno};
use sobremesa::vigia::Vigia;
use sobremesa::{NOMBRE, VERSION};
use std::fs::File;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use wgpu::CurrentSurfaceTexture as Lienzo;
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalPosition};
use winit::event::{ElementState, KeyEvent, MouseButton, StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::keyboard::{Key, ModifiersState, NamedKey};
use winit::window::{CursorIcon, Fullscreen, Icon, Window, WindowId};

/// Con esto se vuelve a abrir después de cambiarse por otra versión.
const ACTUALIZADA: &str = "--actualizada";

enum Aviso {
    Respuesta(u64, usize, Salida),
    /// Alguien ha intentado abrir otra.
    Delante,
    /// Lo que se ha encontrado al buscar una versión nueva, y si se había pedido a mano.
    Buscado(bool, Result<Option<Lista>, String>),
    /// El sistema ya ha puesto el paquete nuevo o, si no ha podido, se devuelve para otra vez.
    Puesta(Result<(), Lista>),
    /// Lo que cuenta Windows de los botones de la barra.
    #[cfg(windows)]
    Gesto(Gesto),
}

struct Ventana {
    ventana: Arc<Window>,
    superficie: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    pintor: Pintor,
    visible: bool,
    /// De qué mesa lleva el color el borde.
    orla: Option<Mesa>,
    #[cfg(windows)]
    enganche: Option<sobremesa::marco::Enganche>,
}

/// Con `--comprobar` la ventana no se enseña: pinta la mesa, un menú y un panel, dice lo que tarda y se cierra.
#[derive(Default)]
struct Prueba {
    cuadros: u32,
    total: Duration,
    peor: Duration,
}

struct App {
    escena: Escena,
    letras: Rc<Letras>,
    vigia: Vigia,
    altavoz: Option<Altavoz>,
    ventana: Option<Ventana>,
    antes: Instant,
    teclas: ModifiersState,
    mensajero: EventLoopProxy<Aviso>,
    prueba: Option<Prueba>,
    fallo: Option<String>,

    /// Mientras se tenga, no se puede abrir otra.
    turno: Option<File>,
    /// Dónde está el programa. Se apunta al empezar: al cambiar de versión, el sistema puede dar el nombre de la vieja.
    programa: Option<PathBuf>,
    buscadora: Option<Buscadora>,
    nueva: Option<Lista>,
    /// Al cerrarse, ponerse la nueva y volver a abrirse.
    renacer: bool,

    #[cfg(not(windows))]
    asa: Asa,
}

/// Lo que hay que recordar para atender la barra propia donde no lo hace el sistema.
#[cfg(not(windows))]
#[derive(Default)]
struct Asa {
    raton: (f32, f32),
    pulsado: Option<Boton>,
    ultimo: Option<Instant>,
}

fn icono(lado: u32) -> Option<Icon> {
    let p = icono_del_programa(lado);
    let puntos = p.pixels().iter().flat_map(|c| {
        let c = c.demultiply();
        [c.red(), c.green(), c.blue(), c.alpha()]
    });
    Icon::from_rgba(puntos.collect(), lado, lado).ok()
}

impl App {
    fn new(mensajero: EventLoopProxy<Aviso>, comprobar: bool, turno: Option<File>) -> Self {
        let letras = Rc::new(Letras::default());
        let semilla = SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |t| t.as_millis() as u64);
        // Al comprobar no se toca nada de lo guardado.
        let carpeta = if comprobar { Carpeta::default() } else { Carpeta::del_usuario() };
        let (ajustes, semilla) = (Ajustes::leer(&carpeta), semilla % 1_000_000_000);
        let mut escena = if ajustes.esta(Interruptor::Inicio) {
            Escena::en_el_inicio(ajustes, letras.clone(), carpeta, semilla)
        } else {
            Escena::new(ajustes, letras.clone(), carpeta, semilla)
        };
        escena.actualizable = !comprobar && nueva::se_puede();
        escena.con_paquete = nueva::con_paquete();
        let encontrada = mensajero.clone();
        let buscadora = escena.actualizable.then(|| {
            Buscadora::new(escena.ajustes.esta(Interruptor::Nuevas), move |a_mano, lista| {
                let _ = encontrada.send_event(Aviso::Buscado(a_mano, lista));
            })
        });
        let aviso = mensajero.clone();
        App {
            escena,
            letras,
            vigia: Vigia::new(move |turno, hondo, salida| {
                let _ = aviso.send_event(Aviso::Respuesta(turno, hondo, salida));
            }),
            altavoz: Altavoz::abrir(),
            ventana: None,
            antes: Instant::now(),
            teclas: ModifiersState::empty(),
            mensajero,
            prueba: comprobar.then(Prueba::default),
            fallo: None,
            turno,
            programa: std::env::current_exe().ok(),
            buscadora,
            nueva: None,
            renacer: false,
            #[cfg(not(windows))]
            asa: Asa::default(),
        }
    }

    fn abrir(&mut self, bucle: &ActiveEventLoop) -> Result<Ventana, String> {
        let (w, h, maximizada) = self.escena.ajustes.ventana.unwrap_or((1180, 840, false));
        let mut tam = LogicalSize::new(w as f64, h as f64);
        let pantalla = bucle.primary_monitor().or_else(|| bucle.available_monitors().next());
        let mut forma = Window::default_attributes()
            .with_title(NOMBRE)
            .with_min_inner_size(LogicalSize::new(640.0, 470.0))
            .with_maximized(maximizada && self.prueba.is_none())
            .with_visible(false);
        if let Some(p) = pantalla {
            // Que quepa en la pantalla, y en medio.
            let (escala, cabe) = (p.scale_factor(), p.size().to_logical::<f64>(p.scale_factor()));
            tam = LogicalSize::new(tam.width.min(cabe.width * 0.96), tam.height.min(cabe.height * 0.90));
            let (en, todo) = (p.position(), p.size());
            let hueco = |todo: u32, w: f64| ((todo as f64 - w * escala) / 2.0) as i32;
            forma = forma.with_position(PhysicalPosition::new(
                en.x + hueco(todo.width, tam.width),
                en.y + (hueco(todo.height, tam.height) as f64 * 0.8) as i32,
            ));
        }
        forma = forma.with_inner_size(tam);
        #[cfg(windows)]
        {
            use winit::platform::windows::{CornerPreference, WindowAttributesExtWindows};
            forma = forma
                .with_decorations(false)
                .with_undecorated_shadow(true)
                .with_corner_preference(CornerPreference::Round)
                .with_class_name(NOMBRE);
        }
        #[cfg(target_os = "macos")]
        {
            // Los tres botones son los del sistema, encima de la barra del juego.
            use winit::platform::macos::WindowAttributesExtMacOS;
            forma = forma.with_titlebar_transparent(true).with_title_hidden(true).with_fullsize_content_view(true);
        }
        #[cfg(target_os = "linux")]
        {
            // El nombre une la ventana con su icono y su entrada en el menú de aplicaciones.
            use winit::platform::{wayland, x11};
            let nombre = NOMBRE.to_lowercase();
            forma = forma.with_decorations(false);
            forma = wayland::WindowAttributesExtWayland::with_name(forma, &nombre, &nombre);
            forma = x11::WindowAttributesExtX11::with_name(forma, &nombre, &nombre);
        }
        let ventana = Arc::new(bucle.create_window(forma).map_err(|e| e.to_string())?);
        let escala = ventana.scale_factor();
        ventana.set_window_icon(icono((16.0 * escala).round() as u32));
        #[cfg(windows)]
        let enganche = {
            use winit::platform::windows::WindowExtWindows;
            use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
            ventana.set_taskbar_icon(icono((32.0 * escala).round() as u32));
            let mensajero = self.mensajero.clone();
            match ventana.window_handle().map(|h| h.as_raw()) {
                Ok(RawWindowHandle::Win32(h)) => sobremesa::marco::Enganche::poner(h.hwnd.get(), move |gesto| {
                    let _ = mensajero.send_event(Aviso::Gesto(gesto));
                }),
                _ => None,
            }
        };
        #[cfg(windows)]
        if enganche.is_none() {
            // Sin poder atender a la barra propia, mejor la de siempre.
            ventana.set_decorations(true);
        }
        let instancia = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let superficie = instancia.create_surface(ventana.clone()).map_err(|e| e.to_string())?;
        let (adaptador, device, queue) = pedir_grafica(&instancia, Some(&superficie))?;
        let tam = ventana.inner_size();
        let mut config = superficie
            .get_default_config(&adaptador, tam.width.max(1), tam.height.max(1))
            .ok_or("la tarjeta gráfica no puede pintar en la ventana")?;
        // Los colores se mezclan tal cual, como en cualquier programa de dibujo.
        let formatos = superficie.get_capabilities(&adaptador).formats;
        config.format = formatos.iter().copied().find(|f| f.remove_srgb_suffix() == *f).unwrap_or(config.format);
        config.present_mode = wgpu::PresentMode::AutoVsync;
        config.desired_maximum_frame_latency = 1;
        superficie.configure(&device, &config);
        let pintor = Pintor::new(device, queue, config.format, self.letras.clone());
        self.escena.semaforo = cfg!(target_os = "macos");
        self.escena.medir(tam.width as f32, tam.height as f32, escala as f32);
        self.escena.aparecer();
        Ok(Ventana {
            ventana,
            superficie,
            config,
            pintor,
            visible: false,
            orla: None,
            #[cfg(windows)]
            enganche,
        })
    }

    /// Pone la escena en hora. Devuelve si algo se sigue moviendo.
    fn al_dia(&mut self) -> bool {
        let ahora = Instant::now();
        let dt = ahora - std::mem::replace(&mut self.antes, ahora);
        self.escena.avanza(dt.as_secs_f32())
    }

    fn sonar(&mut self) {
        let suena = self.escena.ajustes.esta(Interruptor::Sonido) && self.prueba.is_none();
        for (sonido, lado) in self.escena.sonidos.drain(..).filter(|_| suena) {
            if let Some(altavoz) = &mut self.altavoz {
                altavoz.toca(sonido, lado);
            }
        }
    }

    /// Le cuenta a la ventana lo que ha cambiado en la barra de arriba.
    fn marco(&mut self) {
        let Some(v) = &mut self.ventana else { return };
        let entera = v.ventana.fullscreen().is_some();
        self.escena.maximizada = v.ventana.is_maximized();
        #[cfg(windows)]
        if let Some(enganche) = &v.enganche {
            self.escena.ventana_propia = !entera;
            enganche.actualizar(self.escena.zonas_de_ventana(), entera);
        }
        #[cfg(not(windows))]
        {
            let mac = cfg!(target_os = "macos");
            self.escena.ventana_propia = !mac && !entera;
            if std::mem::replace(&mut self.escena.semaforo, mac && !entera) != self.escena.semaforo {
                // Sin los botones del Mac, la barra cambia de alto.
                let k = v.ventana.scale_factor() as f32;
                self.escena.medir(v.config.width as f32, v.config.height as f32, k);
            }
        }
        let mesa = self.escena.fondo();
        if v.orla.replace(mesa) != Some(mesa) {
            #[cfg(windows)]
            {
                use winit::platform::windows::{Color, WindowExtWindows};
                let (r, g, b) = mesa.sombra();
                let borde = |c: u8| c.saturating_add(26);
                v.ventana.set_border_color(Some(Color::from_rgb(borde(r), borde(g), borde(b))));
                v.ventana.set_title_background_color(Some(Color::from_rgb(r, g, b)));
            }
        }
    }

    fn pintar(&mut self, bucle: &ActiveEventLoop) {
        let sigue = self.al_dia();
        self.sonar();
        self.marco();
        let Some(v) = &mut self.ventana else { return };
        let tam = v.ventana.inner_size();
        if tam.width == 0 || tam.height == 0 {
            return;
        }
        let empieza = Instant::now();
        match v.superficie.get_current_texture() {
            Lienzo::Success(lienzo) | Lienzo::Suboptimal(lienzo) => {
                let vista = lienzo.texture.create_view(&Default::default());
                let escala = v.ventana.scale_factor() as f32;
                v.pintor.pintar(&self.escena, &vista, (v.config.width, v.config.height), escala);
                v.ventana.pre_present_notify();
                v.pintor.queue.present(lienzo);
            }
            Lienzo::Outdated | Lienzo::Lost => {
                v.superficie.configure(&v.pintor.device, &v.config);
                v.ventana.request_redraw();
            }
            Lienzo::Timeout | Lienzo::Occluded | Lienzo::Validation => {}
        }
        if let Some(prueba) = &mut self.prueba {
            prueba.cuadros += 1;
            let tarda = empieza.elapsed();
            prueba.total += tarda;
            prueba.peor = prueba.peor.max(tarda);
            return self.comprobar(bucle);
        }
        if !v.visible {
            // Se enseña con el primer cuadro ya pintado, para que no salga en blanco.
            v.visible = true;
            v.ventana.set_visible(true);
        }
        if sigue || v.pintor.espera() {
            v.ventana.request_redraw();
        } else if self.altavoz.as_mut().is_some_and(Altavoz::descansa) || self.escena.con_reloj() {
            bucle.set_control_flow(ControlFlow::WaitUntil(Instant::now() + Duration::from_millis(250)));
        } else {
            bucle.set_control_flow(ControlFlow::Wait);
        }
    }

    fn comprobar(&mut self, bucle: &ActiveEventLoop) {
        const TANDA: u32 = 60;
        let Some(prueba) = &mut self.prueba else { return };
        if prueba.cuadros % TANDA > 0 {
            return;
        }
        let tanda = prueba.cuadros / TANDA;
        let que = [
            "inicio",
            "mesa",
            "menú",
            "panel",
            "spider",
            "minas",
            "corazones",
            "mahjong",
            "ajedrez",
            "backgammon",
            "tintero",
        ][tanda as usize - 1];
        let ms = std::mem::take(&mut prueba.total).as_secs_f64() * 1000.0 / TANDA as f64;
        let peor = std::mem::take(&mut prueba.peor).as_secs_f64() * 1000.0;
        println!("{que}: {ms:.2} ms de media por cuadro, {peor:.0} el que más");
        // Sin esperar a que acabe lo anterior: aquí los cuadros pueden ir más deprisa que el reloj.
        self.escena.asentar();
        match tanda {
            1 => self.escena.orden(Orden::Juego(Juego::Solitario)),
            2 => self.escena.orden(Orden::Menu(0)),
            3 => self.escena.orden(Orden::Panel(Panel::Aspecto)),
            // Pasando de un juego a otro, con las dos barajas volando.
            4 => self.escena.orden(Orden::Juego(Juego::Spider)),
            6 => self.escena.orden(Orden::Juego(Juego::Corazones)),
            7 => self.escena.orden(Orden::Juego(Juego::Mahjong)),
            8 => {
                self.escena.orden(Orden::Juego(Juego::Ajedrez));
                self.escena.orden(Orden::Cerrar);
            }
            9 => {
                self.escena.orden(Orden::Juego(Juego::Backgammon));
                self.escena.orden(Orden::Cerrar);
            }
            10 => {
                // Con las bolas rodando, aunque la ventana no se vea.
                self.escena.orden(Orden::Juego(Juego::Tintero));
                self.escena.atendida = true;
                self.escena.orden(Orden::Toca(0));
            }
            5 => {
                // El tablero más grande, llegando.
                self.escena.ajustes.nivel = Nivel::Experto;
                self.escena.orden(Orden::Juego(Juego::Buscaminas));
            }
            _ => {
                self.marco();
                #[cfg(windows)]
                if let Some((v, e)) = self.ventana.as_ref().and_then(|v| Some((v, v.enganche.as_ref()?))) {
                    let k = v.ventana.scale_factor();
                    let (w, h) = (v.config.width as i32, v.config.height as i32);
                    let en = |x: f64| (x * k) as i32;
                    // Menú, barra, minimizar, maximizar, cerrar, mesa y dos bordes, con los números de Windows.
                    let puntos = [
                        (en(60.0), en(20.0), 1),
                        (en(330.0), en(20.0), 2),
                        (w - en(115.0), en(20.0), 8),
                        (w - en(69.0), en(20.0), 9),
                        (w - en(23.0), en(20.0), 20),
                        (w / 2, h / 2, 1),
                        (w / 2, h - 2, 15),
                        (w - 2, h - 2, 17),
                    ];
                    let mal: Vec<_> = puntos.into_iter().filter(|p| e.contesta(p.0, p.1) != p.2).collect();
                    println!("icono en la barra de tareas: {}", if e.con_icono() { "bien" } else { "falta" });
                    if mal.is_empty() {
                        println!("barra propia: bien");
                    } else {
                        self.fallo = Some(format!("la barra propia contesta mal en {mal:?}"));
                    }
                } else {
                    self.fallo = Some("la ventana no deja poner la barra propia".into());
                }
                #[cfg(not(windows))]
                {
                    let v = self.ventana.as_ref().expect("se está pintando en ella");
                    let (k, w) = (v.ventana.scale_factor() as f32, v.config.width as f32);
                    // Nada más acabar los menús, que en el Mac empiezan más a la derecha.
                    self.asa.raton = (self.escena.zonas_de_ventana().desde + 10.0 * k, 20.0 * k);
                    let barra = self.toca();
                    self.asa.raton = (w - 23.0 * k, 20.0 * k);
                    let esquina = self.toca();
                    let cierra = if self.escena.semaforo { Toca::Barra } else { Toca::Boton(Boton::Cerrar) };
                    if (barra, esquina) == (Toca::Barra, cierra) {
                        println!("barra propia: bien");
                    } else {
                        self.fallo = Some(format!("la barra propia contesta {barra:?} y {esquina:?}"));
                    }
                }
                bucle.exit();
            }
        }
    }

    fn pantalla_completa(&self, poner: Option<bool>) {
        if let Some(v) = &self.ventana {
            let entera = poner.unwrap_or(v.ventana.fullscreen().is_none());
            v.ventana.set_fullscreen(entera.then_some(Fullscreen::Borderless(None)));
        }
    }

    fn tecla(&mut self, bucle: &ActiveEventLoop, tecla: KeyEvent) {
        if tecla.state != ElementState::Pressed {
            return;
        }
        let nombre = tecla.logical_key.as_ref();
        let de_panel = match nombre {
            Key::Named(NamedKey::ArrowUp) => Some(Tecla::Arriba),
            Key::Named(NamedKey::ArrowDown) => Some(Tecla::Abajo),
            Key::Named(NamedKey::ArrowLeft) => Some(Tecla::Izquierda),
            Key::Named(NamedKey::ArrowRight) => Some(Tecla::Derecha),
            Key::Named(NamedKey::Enter | NamedKey::Space) => Some(Tecla::Entrar),
            Key::Named(NamedKey::Escape) => Some(Tecla::Escape),
            Key::Named(NamedKey::Backspace) => Some(Tecla::Borrar),
            Key::Character(c) => c.chars().next().filter(char::is_ascii_digit).map(Tecla::Cifra),
            _ => None,
        };
        if de_panel.is_some_and(|t| self.escena.teclea(t)) {
            return;
        }
        let (control, mayusculas) = (self.teclas.control_key() || self.teclas.super_key(), self.teclas.shift_key());
        let letra = match nombre {
            Key::Character(c) => c.to_lowercase(),
            _ => String::new(),
        };
        let orden = match (letra.as_str(), nombre) {
            ("z", _) if control && mayusculas => Orden::Rehacer,
            ("z", _) if control => Orden::Deshacer,
            ("y", _) if control => Orden::Rehacer,
            (_, Key::Named(NamedKey::Backspace)) => Orden::Deshacer,
            _ if tecla.repeat => return,
            ("w" | "q", _) if self.teclas.super_key() => return bucle.exit(),
            _ if control => return,
            (_, Key::Named(NamedKey::Escape)) => {
                self.escena.cancela();
                self.escena.orden(Orden::Parar);
                return self.pantalla_completa(Some(false));
            }
            ("n", _) | (_, Key::Named(NamedKey::F2)) => Orden::Nueva,
            ("r", _) => Orden::Repetir,
            ("d", _) => Orden::Dia(marcas::hoy()),
            ("e", _) | (_, Key::Named(NamedKey::F4)) => Orden::Panel(Panel::Marcas),
            ("h" | "p", _) => Orden::Pista,
            ("a", _) => Orden::Completar,
            ("j", _) => Orden::Inicio,
            ("g", _) => Orden::Guia(Guiado::Empieza(self.escena.ajustes.juego)),
            ("m", _) => Orden::Mesa(self.escena.ajustes.mesa().siguiente()),
            ("b", _) if self.escena.con_tablero() => Orden::Bandera,
            ("v", _) if self.escena.ajustes.juego.en_tres() => Orden::Interruptor(Interruptor::Arriba),
            ("b", _) if self.escena.ajustes.juego.en_tres() => {
                Orden::Material(self.escena.ajustes.material.siguiente())
            }
            ("b", _) => Orden::Baraja(self.escena.ajustes.baraja.siguiente()),
            ("s", _) => Orden::Interruptor(Interruptor::Sonido),
            (_, Key::Named(NamedKey::Space)) => Orden::Mazo,
            (_, Key::Named(NamedKey::F1)) => Orden::Panel(Panel::Ayuda),
            (_, Key::Named(NamedKey::F10)) => Orden::Menu(0),
            (_, Key::Named(NamedKey::F11)) => return self.pantalla_completa(None),
            _ => return,
        };
        self.escena.orden(orden);
    }

    /// Guarda la partida y el tamaño de la ventana.
    fn guardar(&mut self) {
        if let Some(v) = self.ventana.as_ref().filter(|v| v.ventana.fullscreen().is_none()) {
            let maximizada = v.ventana.is_maximized();
            let tam = v.ventana.inner_size().to_logical::<u32>(v.ventana.scale_factor());
            // Maximizada, lo que interesa es el tamaño que tenía antes.
            let antes = self.escena.ajustes.ventana.map_or((1180, 840), |(w, h, _)| (w, h));
            let (w, h) = if maximizada { antes } else { (tam.width, tam.height) };
            self.escena.ajustes.ventana = Some((w, h, maximizada));
            self.escena.guardar_ajustes();
        }
        self.escena.guardar();
    }

    fn gesto(&mut self, bucle: &ActiveEventLoop, boton: Boton) {
        self.escena.sobre_boton = None;
        match (boton, &self.ventana) {
            (Boton::Cerrar, _) => bucle.exit(),
            (Boton::Minimizar, Some(v)) => v.ventana.set_minimized(true),
            (Boton::Maximizar, Some(v)) => v.ventana.set_maximized(!v.ventana.is_maximized()),
            _ => {}
        }
    }

    /// Pone la versión nueva. Si es de un paquete, la cambia el sistema, que antes pide la contraseña.
    fn actualizar(&mut self, bucle: &ActiveEventLoop) {
        if !nueva::con_paquete() {
            self.renacer = self.nueva.is_some();
            return bucle.exit();
        }
        let Some(lista) = self.nueva.take() else { return };
        self.escena.nueva = None;
        let mensajero = self.mensajero.clone();
        std::thread::spawn(move || {
            let _ = mensajero.send_event(Aviso::Puesta(nueva::poner(&lista).map_err(|_| lista)));
        });
    }

    fn buscado(&mut self, a_mano: bool, encontrada: Result<Option<Lista>, String>) {
        match encontrada {
            Ok(Some(lista)) => {
                self.escena.hay_nueva(lista.version.clone(), a_mano);
                self.nueva = Some(lista);
            }
            Ok(None) if a_mano => self.escena.avisar(&format!("Ya tienes la última versión, la {VERSION}")),
            Err(_) if a_mano => self.escena.avisar("Ahora mismo no puedo mirarlo. ¿Hay internet?"),
            // Sin conexión no pasa nada: ya se buscará a la próxima.
            _ => {}
        }
    }
}

#[cfg(not(windows))]
impl App {
    fn toca(&self) -> Toca {
        let Some(v) = self.ventana.as_ref().filter(|v| v.ventana.fullscreen().is_none()) else { return Toca::Juego };
        // El Mac ya estira sus ventanas por los bordes.
        let suelta = self.escena.ventana_propia && !v.ventana.is_maximized();
        let tam = (v.config.width as f32, v.config.height as f32);
        self.escena.zonas_de_ventana().toca(self.asa.raton, tam, suelta)
    }

    /// Si se ha pulsado en la barra o en un borde, se encarga la ventana. Devuelve si era eso.
    fn coge_la_ventana(&mut self) -> bool {
        let toca = self.toca();
        let Some(v) = &self.ventana else { return false };
        match toca {
            Toca::Juego => return false,
            Toca::Boton(boton) => self.asa.pulsado = Some(boton),
            Toca::Borde(x, y) => {
                let _ = v.ventana.drag_resize_window(hacia(x, y));
            }
            Toca::Barra if self.asa.ultimo.take().is_some_and(|t| t.elapsed() < Duration::from_millis(400)) => {
                v.ventana.set_maximized(!v.ventana.is_maximized());
            }
            Toca::Barra => {
                self.asa.ultimo = Some(Instant::now());
                let _ = v.ventana.drag_window();
            }
        }
        true
    }
}

#[cfg(not(windows))]
fn hacia(x: i8, y: i8) -> winit::window::ResizeDirection {
    use winit::window::ResizeDirection as R;
    match (x, y) {
        (-1, -1) => R::NorthWest,
        (1, -1) => R::NorthEast,
        (-1, 1) => R::SouthWest,
        (1, 1) => R::SouthEast,
        (-1, _) => R::West,
        (1, _) => R::East,
        (_, -1) => R::North,
        _ => R::South,
    }
}

impl ApplicationHandler<Aviso> for App {
    fn resumed(&mut self, bucle: &ActiveEventLoop) {
        if self.ventana.is_some() {
            return;
        }
        match self.abrir(bucle) {
            Ok(v) => {
                self.antes = Instant::now();
                self.ventana = Some(v);
                // Una ventana oculta no recibe el aviso de pintar, así que el primero va a mano.
                self.pintar(bucle);
            }
            Err(error) => {
                self.fallo = Some(error);
                bucle.exit();
            }
        }
    }

    fn new_events(&mut self, _: &ActiveEventLoop, causa: StartCause) {
        if let (StartCause::ResumeTimeReached { .. }, Some(v)) = (causa, &self.ventana) {
            v.ventana.request_redraw();
        }
    }

    fn user_event(&mut self, bucle: &ActiveEventLoop, aviso: Aviso) {
        // Que el rato que se llevaba sin pintar no se coma lo que se vaya a avisar ahora.
        self.al_dia();
        match aviso {
            Aviso::Respuesta(turno, hondo, salida) => self.escena.respuesta(turno, hondo, salida),
            #[cfg(windows)]
            Aviso::Gesto(Gesto::Sobre(boton)) => self.escena.sobre_boton = boton,
            #[cfg(windows)]
            Aviso::Gesto(Gesto::Pulsa(boton)) => self.gesto(bucle, boton),
            Aviso::Delante => {
                if let Some(v) = &self.ventana {
                    v.ventana.set_minimized(false);
                    v.ventana.focus_window();
                }
            }
            Aviso::Buscado(a_mano, encontrada) => self.buscado(a_mano, encontrada),
            Aviso::Puesta(Ok(())) => {
                self.renacer = true;
                bucle.exit();
            }
            Aviso::Puesta(Err(lista)) => {
                // Si ha cancelado la contraseña, que pueda volver a pulsarlo.
                self.escena.nueva = Some(lista.version.clone());
                self.nueva = Some(lista);
                self.escena.avisar("No se ha puesto la versión nueva");
            }
        }
        if let Some(v) = &self.ventana {
            v.ventana.request_redraw();
        }
    }

    fn about_to_wait(&mut self, bucle: &ActiveEventLoop) {
        if let Some(pregunta) = self.escena.pregunta() {
            self.vigia.preguntar(pregunta);
        }
        for pedido in std::mem::take(&mut self.escena.pedidos) {
            match pedido {
                Pedido::Pantalla => self.pantalla_completa(None),
                Pedido::Actualizar => self.actualizar(bucle),
                Pedido::BuscarNueva => {
                    if let Some(b) = &self.buscadora {
                        b.ya();
                    }
                }
                Pedido::Salir => bucle.exit(),
            }
        }
        if let Some(b) = &self.buscadora {
            b.sola(self.escena.ajustes.esta(Interruptor::Nuevas));
        }
        if self.prueba.is_some() {
            bucle.set_control_flow(ControlFlow::Poll);
            self.pintar(bucle);
        }
    }

    fn window_event(&mut self, bucle: &ActiveEventLoop, _: WindowId, evento: WindowEvent) {
        match evento {
            WindowEvent::RedrawRequested => return self.pintar(bucle),
            WindowEvent::CloseRequested => return bucle.exit(),
            WindowEvent::ModifiersChanged(teclas) => return self.teclas = teclas.state(),
            WindowEvent::Resized(tam) if tam.width > 0 && tam.height > 0 => {
                let Some(v) = &mut self.ventana else { return };
                (v.config.width, v.config.height) = (tam.width, tam.height);
                v.superficie.configure(&v.pintor.device, &v.config);
                self.escena.medir(tam.width as f32, tam.height as f32, v.ventana.scale_factor() as f32);
            }
            WindowEvent::Focused(dentro) => {
                self.al_dia();
                self.escena.atendida = dentro;
                if !dentro {
                    if self.escena.sin_arrastrar() {
                        self.escena.cancela();
                    }
                    self.escena.suelta();
                    self.escena.guardar();
                }
            }
            WindowEvent::CursorMoved { position: p, .. } => {
                self.al_dia();
                self.escena.mueve(p.x as f32, p.y as f32);
                #[cfg(not(windows))]
                {
                    self.asa.raton = (p.x as f32, p.y as f32);
                    self.escena.sobre_boton = match self.toca() {
                        Toca::Boton(boton) => Some(boton),
                        _ => None,
                    };
                }
            }
            WindowEvent::CursorLeft { .. } => {
                // En Windows, pasar a los botones también es «salir», y ya avisa él de cuál se toca.
                #[cfg(not(windows))]
                {
                    self.escena.sobre_boton = None;
                }
                self.escena.se_va();
            }
            WindowEvent::MouseInput { state, button, .. } => {
                self.al_dia();
                #[cfg(not(windows))]
                if button == MouseButton::Left {
                    if state == ElementState::Pressed && self.coge_la_ventana() {
                        return;
                    }
                    if let Some(boton) = self.asa.pulsado.take() {
                        if self.toca() == Toca::Boton(boton) {
                            self.gesto(bucle, boton);
                        }
                        return;
                    }
                }
                match (button, state) {
                    (MouseButton::Left, ElementState::Pressed) => self.escena.aprieta(),
                    (MouseButton::Left, ElementState::Released) => self.escena.suelta(),
                    (MouseButton::Right, ElementState::Pressed) => self.escena.aprieta_derecho(),
                    (MouseButton::Right, ElementState::Released) => self.escena.suelta_derecho(),
                    // Quien viene de otros Buscaminas abre alrededor con la rueda.
                    (MouseButton::Middle, ElementState::Pressed) if self.escena.con_tablero() => {
                        self.escena.orden(Orden::Todo)
                    }
                    _ => {}
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                self.al_dia();
                self.tecla(bucle, event);
            }
            _ => return,
        }
        self.marco();
        if let Some(v) = &self.ventana {
            #[allow(unused_mut)]
            let mut cursor = if self.escena.mano() { CursorIcon::Pointer } else { CursorIcon::Default };
            #[cfg(not(windows))]
            if let Toca::Borde(x, y) = self.toca() {
                cursor = hacia(x, y).into();
            }
            v.ventana.set_cursor(cursor);
            v.ventana.request_redraw();
        }
    }

    /// Lo último, se cierre como se cierre: guardar y, si hay una versión nueva, dejarla puesta.
    fn exiting(&mut self, _: &ActiveEventLoop) {
        self.escena.rematar();
        self.guardar();
        let sola = self.escena.ajustes.esta(Interruptor::Nuevas) && !nueva::con_paquete();
        let mut puesta = self.renacer;
        if let Some(lista) = self.nueva.take().filter(|_| self.renacer || sola) {
            // Si no se puede, sigue estando la de siempre.
            puesta = nueva::poner(&lista).is_ok();
        }
        if self.renacer {
            // Primero se suelta el sitio, para que la nueva lo encuentre libre.
            self.turno = None;
            if let Some(programa) = &self.programa {
                let _ = std::process::Command::new(programa).args(puesta.then_some(ACTUALIZADA)).spawn();
            }
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let argumentos: Vec<String> = std::env::args().skip(1).collect();
    let pide = |que: &str| argumentos.iter().any(|a| a == que);
    if pide("--version") {
        println!("{}", nueva::presentacion(VERSION));
        return Ok(());
    }
    let comprobar = pide("--comprobar");
    let bucle = EventLoop::<Aviso>::with_user_event().build()?;
    let turno = if comprobar {
        None
    } else {
        let otra = bucle.create_proxy();
        let Turno::Primera(turno) = pedir_turno(move || drop(otra.send_event(Aviso::Delante))) else { return Ok(()) };
        nueva::limpiar();
        #[cfg(windows)]
        nueva::anotar_version();
        turno
    };
    let mut app = App::new(bucle.create_proxy(), comprobar, turno);
    if pide(ACTUALIZADA) {
        app.escena.actualizada(VERSION);
    }
    bucle.run_app(&mut app)?;
    app.fallo.map_or(Ok(()), |error| Err(error.into()))
}
