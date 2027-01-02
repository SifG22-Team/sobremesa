//! Un mono que aporrea los juegos: clics, arrastres, teclas, ventanas de cualquier tamaño y cierres a destiempo.
//! Con `MONO=veces` insiste más y con `MONO_JUEGO=número` va solo a uno.
use super::*;
use crate::ajustes::{Ajustes, Interruptor};
use crate::cuadro::Cuadro;
use crate::guia::Guiado;
use crate::interfaz::Panel;

struct Mono(u64);

impl Mono {
    fn hasta(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as usize % n.max(1)
    }

    fn parte(&mut self) -> f32 {
        self.hasta(10_001) as f32 / 10_000.0
    }

    /// Un punto cualquiera de la ventana, mejor si hay algo que tocar.
    fn punto(&mut self, e: &Escena) -> (f32, f32) {
        let (w, h) = e.tam;
        match self.hasta(3) {
            0 if !e.fichas.is_empty() => {
                let f = &e.fichas[self.hasta(e.fichas.len())];
                (f.a.0 + e.u * (0.5 + 8.0 * self.parte()), f.a.1 + e.u * (0.5 + 2.0 * self.parte()))
            }
            1 => (w * (0.15 + 0.7 * self.parte()), h * (0.1 + 0.8 * self.parte())),
            _ => (w * (1.1 * self.parte() - 0.05), h * (1.1 * self.parte() - 0.05)),
        }
    }

    fn orden(&mut self, e: &Escena) -> Orden {
        let n = [1, 2, 7, 40][self.hasta(4)];
        match self.hasta(44) {
            0 => Orden::Nueva,
            1 => Orden::Repetir,
            2..=8 => Orden::Deshacer,
            9..=12 => Orden::Rehacer,
            13 => Orden::Volver(n),
            14..=17 => Orden::Pista,
            18..=21 => Orden::Hazla,
            22 => Orden::Completar,
            23 => Orden::Resolver,
            24 => Orden::Parar,
            25..=30 => Orden::Mazo,
            31..=33 => Orden::Todo,
            34 => Orden::Inicio,
            35 => Orden::Guia(Guiado::Empieza(e.juego())),
            36 => Orden::Dia(crate::marcas::hoy() - self.hasta(3) as i32),
            37 => Orden::Interruptor([Interruptor::Subir, Interruptor::Acabar, Interruptor::Arriba][self.hasta(3)]),
            38 => {
                Orden::Panel([Panel::Aspecto, Panel::Marcas, Panel::Dias, Panel::Ayuda, Panel::Numero][self.hasta(5)])
            }
            39 => Orden::Menu(self.hasta(3)),
            40 => Orden::Bandera,
            _ => Orden::Cerrar,
        }
    }

    fn tecla(&mut self) -> Tecla {
        match self.hasta(8) {
            0 => Tecla::Arriba,
            1 => Tecla::Abajo,
            2 => Tecla::Izquierda,
            3 => Tecla::Derecha,
            4 => Tecla::Entrar,
            5 => Tecla::Escape,
            6 => Tecla::Borrar,
            _ => Tecla::Cifra((b'0' + self.hasta(10) as u8) as char),
        }
    }

    fn pasa(&mut self, e: &mut Escena, cuadros: usize) {
        for _ in 0..cuadros {
            e.avanza([1.0 / 60.0, 1.0 / 60.0, 1.0 / 144.0, 0.2][self.hasta(4)]);
            e.sonidos.clear();
            e.pedidos.clear();
        }
    }

    fn arrastra(&mut self, e: &mut Escena, derecho: bool) {
        let (de, a) = (self.punto(e), self.punto(e));
        e.mueve(de.0, de.1);
        if derecho {
            e.aprieta_derecho();
        } else {
            e.aprieta();
        }
        for i in 1..=6 {
            let t = i as f32 / 6.0;
            e.mueve(de.0 + (a.0 - de.0) * t, de.1 + (a.1 - de.1) * t);
            self.pasa(e, 1);
            // A veces pasa otra cosa con el botón apretado.
            match self.hasta(90) {
                0 => e.orden(self.orden(e)),
                1 => e.cancela(),
                2 => e.se_va(),
                3 => medir(e, self),
                _ => {}
            }
        }
        if derecho {
            e.suelta_derecho();
        } else {
            e.suelta();
        }
    }

    fn hace(&mut self, e: &mut Escena) {
        match self.hasta(40) {
            0..=9 => {
                let (x, y) = self.punto(e);
                e.mueve(x, y);
                e.aprieta();
                if self.hasta(3) > 0 {
                    self.pasa(e, 1);
                }
                e.suelta();
            }
            10..=14 => self.arrastra(e, false),
            15 => self.arrastra(e, true),
            16..=21 => {
                // Algo de lo que se puede pulsar.
                let mut c = Cuadro::default();
                e.interfaz(&mut c);
                if !c.zonas.is_empty() {
                    let (x, y) = c.zonas[self.hasta(c.zonas.len())].caja.centro();
                    e.mueve(x, y);
                    e.aprieta();
                    e.suelta();
                }
            }
            22..=30 => e.orden(self.orden(e)),
            31..=32 => {
                e.teclea(self.tecla());
            }
            33 => medir(e, self),
            34 => e.cancela(),
            35 => e.se_va(),
            _ => {
                let cuadros = self.hasta(90);
                self.pasa(e, cuadros);
            }
        }
    }
}

fn medir(e: &mut Escena, mono: &mut Mono) {
    let (w, h, k) =
        [(1180.0, 840.0, 1.0), (640.0, 470.0, 1.0), (3440.0, 1440.0, 1.5), (700.0, 1400.0, 1.0), (1.0, 1.0, 1.0)]
            [mono.hasta(5)];
    e.medir(w, h, k);
}

/// Todo lo que se va a pintar son números de verdad y las cartas siguen siendo las que eran.
fn esta_sana(e: &Escena) {
    let c = e.cuadro();
    for cosa in &c.cosas {
        match cosa {
            Cosa::Pieza(p) => {
                let n = [p.centro.0, p.centro.1, p.medio.0, p.medio.1, p.radio, p.giro, p.vuelta, p.opaca, p.realce];
                let todos = n.iter().chain(&p.tinte).chain(&p.cara).chain([&p.hondo.0, &p.hondo.1]);
                assert!(todos.copied().all(f32::is_finite), "{p:?}");
            }
            Cosa::Texto(t) => {
                let n = [t.cuerpo, t.en.0, t.en.1, t.escala];
                assert!(n.iter().chain(&t.color).copied().all(f32::is_finite), "{t:?}");
            }
        }
    }
    if e.con_columnas() {
        let mesa = e.partida.mesa();
        let mut vistas = vec![0; e.fichas.len()];
        let montones = mesa.bases.iter().chain(&mesa.celdas).chain([&mesa.mazo, &mesa.descarte]).flatten();
        let columnas = mesa.columnas.iter().flat_map(|c| c.tapadas.iter().chain(&c.vistas));
        montones.chain(columnas).for_each(|c| vistas[c.indice()] += 1);
        assert!(vistas.iter().all(|n| *n == 1), "faltan o sobran cartas: {vistas:?}");
    }
}

/// Cerrar y volver a abrir deja la partida como estaba.
fn vuelve_igual(e: &mut Escena, carpeta: &Carpeta) {
    if e.en_inicio || e.guia.is_some() {
        return;
    }
    e.guardar_ajustes();
    e.guardar();
    let archivo = e.juego().archivo();
    let antes = carpeta.leer(archivo);
    if antes.is_empty() {
        return;
    }
    let mut otra = Escena::new(Ajustes::leer(carpeta), Rc::new(Letras::default()), carpeta.clone(), 5);
    assert_eq!(otra.juego(), e.juego());
    esta_sana(&otra);
    otra.guardar();
    // Con todo deshecho es como si no se hubiera empezado.
    if !otra.empezada {
        return;
    }
    assert_eq!(carpeta.leer(archivo), antes, "{:?} no vuelve igual", e.juego());
}

/// Si no le toca a uno, alguien tiene que acabar moviendo.
fn no_se_atasca(e: &mut Escena) {
    if e.en_inicio || e.guia.is_some() || e.otro.is_none() {
        return;
    }
    e.suelta();
    e.cancela();
    // Mientras entra en la mesa no hace caso a nada.
    while e.de_paso() {
        e.avanza(1.0 / 60.0);
    }
    e.orden(Orden::Cerrar);
    // En un ordenador cargado cada cuadro tarda lo suyo: hacen falta las dos cosas para darla por parada.
    let (empieza, mut cuadros) = (Instant::now(), 0);
    let lento = Duration::from_micros(if std::env::var("MONO_LENTO").is_ok() { 15_000 } else { 200 });
    while !(e.me_toca() || e.acabada() || e.otro.as_ref().is_some_and(|o| o.en_pausa())) {
        let o = e.otro.as_ref().expect("la hay");
        let como = (e.tam, e.capa_abierta, e.capa, e.de_paso(), e.fiesta, o.estado().1, o.escrita());
        let dentro = || o.de_backgammon().map(|m| m.por_dentro());
        let lleva = empieza.elapsed().as_secs();
        cuadros += 1;
        assert!(
            lleva < 12 || cuadros < 3600 && lleva < 90,
            "{:?} se queda esperando a nadie: {como:?} {:?}",
            e.juego(),
            (cuadros, dentro())
        );
        e.avanza(1.0 / 60.0);
        std::thread::sleep(lento);
    }
}

fn aporrea(juego: Juego, semilla: u64) {
    println!("{juego:?}, semilla {semilla}");
    let ruta = std::env::temp_dir().join(format!("sobremesa-mono-{}-{}-{semilla}", std::process::id(), juego as u8));
    let carpeta = Carpeta::en(ruta.clone());
    let mut mono = Mono(0x9E37_79B9_7F4A_7C15 ^ (semilla * 131 + juego as u64 + 1));
    (0..8).for_each(|_| {
        mono.hasta(2);
    });
    let mut e =
        Escena::new(Ajustes { juego, ..Ajustes::default() }, Rc::new(Letras::default()), carpeta.clone(), semilla);
    e.medir(1180.0, 840.0, 1.0);
    for n in 0..900 {
        if n % 60 == 0 && (e.juego() != juego || e.en_inicio || e.guia.is_some()) {
            e.suelta();
            e.medir(1180.0, 840.0, 1.0);
            e.orden(Orden::Cerrar);
            e.orden(Orden::Juego(juego));
            mono.pasa(&mut e, 90);
        }
        mono.hace(&mut e);
        if let Some(p) = e.pregunta() {
            let hasta = Instant::now() + Duration::from_millis(4);
            let salida = buscar(&p.mesa, p.reglas, Empeno::Poco, &|| Instant::now() < hasta);
            e.respuesta(p.turno, p.hondo, salida);
        }
        esta_sana(&e);
        if n % 45 == 44 {
            vuelve_igual(&mut e, &carpeta);
        }
        if n % 150 == 149 {
            no_se_atasca(&mut e);
        }
    }
    let _ = std::fs::remove_dir_all(&ruta);
}

fn veces() -> u64 {
    std::env::var("MONO").ok().and_then(|n| n.parse().ok()).unwrap_or(1)
}

#[test]
fn el_mono_no_rompe_nada() {
    let solo = std::env::var("MONO_JUEGO").ok().and_then(|n| n.parse::<usize>().ok());
    for semilla in 1..=veces() {
        for (_, juego) in Juego::TODOS.into_iter().enumerate().filter(|(i, _)| solo.is_none_or(|s| s == *i)) {
            aporrea(juego, semilla);
        }
    }
}

/// Los archivos de una partida, estropeados de todas las maneras, no cierran el juego ni lo dejan colgado.
#[test]
fn los_archivos_rotos_no_rompen_nada() {
    let ruta = std::env::temp_dir().join(format!("sobremesa-rotos-{}", std::process::id()));
    let carpeta = Carpeta::en(ruta.clone());
    let mut mono = Mono(77);
    let solo = std::env::var("MONO_JUEGO").ok().and_then(|n| n.parse::<usize>().ok());
    for (_, juego) in Juego::TODOS.into_iter().enumerate().filter(|(i, _)| solo.is_none_or(|s| s == *i)) {
        // Una partida empezada, de la que salen los archivos buenos.
        let mut e =
            Escena::new(Ajustes { juego, ..Ajustes::default() }, Rc::new(Letras::default()), carpeta.clone(), 3);
        e.medir(1180.0, 840.0, 1.0);
        for _ in 0..4000 {
            if e.juego() != juego || e.en_inicio || e.guia.is_some() {
                e.orden(Orden::Juego(juego));
                mono.pasa(&mut e, 60);
            }
            let (x, y) = mono.punto(&e);
            e.mueve(x, y);
            e.aprieta();
            e.suelta();
            mono.pasa(&mut e, 2);
            e.orden(Orden::Cerrar);
            if mono.hasta(12) == 0 {
                e.orden(Orden::Pista);
                e.orden(Orden::Hazla);
            }
            e.orden(Orden::Mazo);
            e.guardar();
            if carpeta.leer(juego.archivo()).len() > 90 {
                break;
            }
        }
        e.guardar_ajustes();
        assert!(!carpeta.leer(juego.archivo()).is_empty(), "{juego:?} no llega a empezar");
        let archivos = [juego.archivo(), "ajustes.txt", "marcas.txt"];
        let buenos = archivos.map(|a| carpeta.leer(a));
        println!("{juego:?}: {}", buenos[0].chars().take(200).collect::<String>());
        for n in 0..30 * veces() {
            for (archivo, bueno) in archivos.iter().zip(&buenos) {
                carpeta.escribir(archivo, bueno);
            }
            let cual = if n % 5 < 3 { 0 } else { n as usize % 5 - 2 };
            let mut letras: Vec<char> = buenos[cual].chars().collect();
            for _ in 0..1 + mono.hasta(3) {
                if letras.is_empty() {
                    break;
                }
                let i = mono.hasta(letras.len());
                match mono.hasta(7) {
                    0 => letras.truncate(i),
                    1 => letras[i] = ['0', '9', '-', ' ', 'x', '\n', 'é', '.'][mono.hasta(8)],
                    2 => {
                        letras.remove(i);
                    }
                    3 => letras.splice(i..i, "99999999999999999999".chars()).for_each(drop),
                    4 => letras.splice(i..i, " -1 255 4294967295 ".chars()).for_each(drop),
                    5 => {
                        let j = (i + mono.hasta(30)).min(letras.len());
                        letras.drain(i..j);
                    }
                    _ => {
                        let j = (i + mono.hasta(30)).min(letras.len());
                        let trozo: Vec<char> = letras[i..j].to_vec();
                        letras.splice(i..i, trozo).for_each(drop);
                    }
                }
            }
            let roto: String = letras.into_iter().collect();
            carpeta.escribir(archivos[cual], &roto);
            let antes = Instant::now();
            let pasa = std::panic::catch_unwind(|| {
                let guarda = carpeta.clone();
                let mut mono = Mono(n + 9);
                let mut e = Escena::new(Ajustes::leer(&guarda), Rc::new(Letras::default()), guarda, 1);
                e.medir(1180.0, 840.0, 1.0);
                esta_sana(&e);
                e.orden(Orden::Cerrar);
                for orden in [Orden::Pista, Orden::Hazla, Orden::Deshacer, Orden::Rehacer, Orden::Mazo] {
                    e.orden(orden);
                    mono.pasa(&mut e, 20);
                }
                (0..25).for_each(|_| mono.hace(&mut e));
                esta_sana(&e);
            });
            assert!(pasa.is_ok(), "{juego:?} se cae con {} así:\n{roto}", archivos[cual]);
            assert!(antes.elapsed() < Duration::from_secs(20), "{juego:?} tarda demasiado con:\n{roto}");
        }
        archivos.iter().for_each(|a| carpeta.borrar(a));
    }
    let _ = std::fs::remove_dir_all(&ruta);
}
