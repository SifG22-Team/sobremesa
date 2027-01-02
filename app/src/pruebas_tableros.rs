//! Ajedrez, Damas y Backgammon, jugados con el ratón como los jugaría cualquiera.

use super::*;
use crate::mesa_backgammon::MesaDeBackgammon;
use crate::tableros::MesaDeCuadros;
use nucleo::ajedrez::{Clase as Figura, Final};
use nucleo::backgammon::FUERA;
use nucleo::damas::Reglas as DeDamas;

pub(super) fn de_tablero(juego: Juego, nivel: u8, claras: bool, carpeta: Carpeta) -> Escena {
    let mut ajustes = Ajustes { juego, ..Ajustes::default() };
    ajustes.poner_rival(nivel);
    ajustes.poner_claras(claras);
    let mut e = Escena::new(ajustes, Rc::new(Letras::default()), carpeta, 21);
    e.asentar();
    e
}

pub(super) fn cuadros(e: &Escena) -> &MesaDeCuadros {
    e.otro.as_ref().and_then(|o| o.de_cuadros()).expect("se juega al ajedrez o a las damas")
}

pub(super) fn dados(e: &Escena) -> &MesaDeBackgammon {
    e.otro.as_ref().and_then(|o| o.de_backgammon()).expect("se juega al backgammon")
}

/// Deja pasar el tiempo hasta que le toque al jugador. El rival piensa en otro hilo, a su ritmo.
pub(super) fn esperar_turno(e: &mut Escena) {
    let fin = Instant::now() + Duration::from_secs(60);
    while !(e.me_toca() && e.telon.is_none()) && !e.acabada() {
        assert!(Instant::now() < fin, "no le toca nunca al jugador");
        if !e.avanza(1.0 / 60.0) {
            std::thread::sleep(Duration::from_micros(300));
        }
    }
}

/// Lleva algo de un sitio a otro, con dos clics o arrastrándolo.
fn lleva(e: &mut Escena, de: (f32, f32), a: impl Fn(&Escena) -> (f32, f32), arrastra: bool) {
    e.mueve(de.0, de.1);
    e.aprieta();
    if arrastra {
        let a = a(e);
        e.mueve((de.0 + a.0) / 2.0, (de.1 + a.1) / 2.0);
        e.avanza(1.0 / 60.0);
        e.mueve(a.0, a.1);
        e.avanza(1.0 / 60.0);
    } else {
        e.suelta();
        let a = a(e);
        e.mueve(a.0, a.1);
        e.aprieta();
    }
    e.suelta();
}

/// La partida sin el reloj, que corre a su aire.
fn sin_reloj(e: &Escena) -> String {
    let texto = e.otro.as_ref().expect("hay mesa").escrita();
    let partes: Vec<&str> = texto.split_whitespace().collect();
    let reloj = partes.iter().position(|p| ["blancas", "negras"].contains(p)).map_or(usize::MAX, |i| i + 1);
    partes.iter().enumerate().filter(|(i, _)| *i != reloj).map(|(_, p)| *p).collect::<Vec<_>>().join(" ")
}

/// Espera a que todo esté en su sitio, también si alguien piensa en otro hilo.
fn quieta(e: &mut Escena) {
    let fin = Instant::now() + Duration::from_secs(30);
    while e.avanza(1.0 / 60.0) {
        assert!(Instant::now() < fin, "la mesa no se queda quieta");
        std::thread::sleep(Duration::from_micros(200));
    }
}

fn mueve_en_cuadros(e: &mut Escena, (de, a): (u8, u8), arrastra: bool) {
    let desde = cuadros(e).punto(de, &e.ventana());
    let hasta = |e: &Escena| {
        let (m, v) = (cuadros(e), e.ventana());
        if arrastra {
            m.suelo(a, &v)
        } else {
            m.punto(a, &v)
        }
    };
    lleva(e, desde, hasta, arrastra);
}

fn mueve_ficha(e: &mut Escena, (de, a): (u8, u8), arrastra: bool) {
    let desde = dados(e).punto(de, &e.ventana());
    lleva(e, desde, |e| dados(e).punto(a, &e.ventana()), arrastra);
}

/// Hace lo que se pide o se aconseja.
pub(super) fn obedecer_en_tablero(e: &mut Escena) {
    esperar_turno(e);
    if e.juego() == Juego::Backgammon {
        if dados(e).partida().listo() {
            return pulsar(e, Orden::Toca(0));
        }
        let p = dados(e).encendido();
        return mueve_ficha(e, (p.de, p.a), false);
    }
    let jugada = cuadros(e).encendida();
    mueve_en_cuadros(e, jugada, false);
}

fn se_juega(juego: Juego, claras: bool) {
    let mut e = de_tablero(juego, 1, claras, Carpeta::default());
    let mut hechas = 0;
    for turno in 0..14 {
        esperar_turno(&mut e);
        if e.acabada() {
            break;
        }
        if turno == 7 {
            e.orden(Orden::Interruptor(Interruptor::Arriba));
            quieta(&mut e);
        }
        let antes = sin_reloj(&e);
        assert!(!e.mano() || e.raton.0 > 0.0);
        if turno % 4 == 1 {
            pulsar(&mut e, Orden::Pista);
            let aviso = e.aviso.as_ref().expect("dice algo").texto.clone();
            assert!(aviso.contains(": ") && aviso.len() > 20, "«{aviso}»");
            pulsar(&mut e, Orden::Hazla);
        } else {
            let jugada = cuadros(&e).encendida();
            mueve_en_cuadros(&mut e, jugada, turno % 2 == 0);
            if cuadros(&e).corona() {
                pulsar(&mut e, Orden::Toca(0));
            }
        }
        assert_ne!(sin_reloj(&e), antes, "{juego:?}: la jugada {turno} no ha entrado");
        hechas += 1;
        if turno == 5 {
            // Deshacer quita también la respuesta, y rehacer la devuelve.
            esperar_turno(&mut e);
            let despues = sin_reloj(&e);
            pulsar(&mut e, Orden::Deshacer);
            assert_eq!(sin_reloj(&e), antes);
            esperar_turno(&mut e);
            e.orden(Orden::Rehacer);
            assert_eq!(sin_reloj(&e), despues);
        }
    }
    assert!(hechas > 8, "{juego:?}: solo {hechas} jugadas");
    assert_eq!(e.marcas, Marcas::default());
}

#[test]
fn al_ajedrez_se_juega_con_las_claras() {
    se_juega(Juego::Ajedrez, true);
}

#[test]
fn al_ajedrez_se_juega_con_las_oscuras() {
    se_juega(Juego::Ajedrez, false);
}

#[test]
fn a_las_damas_se_juega_con_el_raton() {
    se_juega(Juego::Damas, true);
    se_juega(Juego::Damas, false);
}

#[test]
fn al_backgammon_se_juega_con_el_raton() {
    let mut e = de_tablero(Juego::Backgammon, 1, true, Carpeta::default());
    let mut arrastra = false;
    for turno in 0..16 {
        esperar_turno(&mut e);
        if e.acabada() {
            break;
        }
        if turno == 8 {
            e.orden(Orden::Interruptor(Interruptor::Arriba));
            quieta(&mut e);
        }
        while !dados(&e).partida().listo() {
            let p = dados(&e).encendido();
            let hechos = dados(&e).partida().hechos().len();
            arrastra = !arrastra;
            mueve_ficha(&mut e, (p.de, p.a), arrastra);
            assert_eq!(dados(&e).partida().hechos().len(), hechos + 1, "del {} al {}", p.de, p.a);
            esperar_turno(&mut e);
            if turno == 2 && hechos == 0 {
                pulsar(&mut e, Orden::Deshacer);
                assert_eq!(dados(&e).partida().hechos().len(), 0);
                esperar_turno(&mut e);
                e.orden(Orden::Rehacer);
                assert_eq!(dados(&e).partida().hechos().len(), 1);
                esperar_turno(&mut e);
            }
        }
        let jugados = dados(&e).partida().jugados().len();
        if turno % 2 == 0 {
            pulsar(&mut e, Orden::Toca(0));
        } else {
            e.orden(Orden::Mazo);
        }
        assert_eq!(dados(&e).partida().jugados().len(), jugados + 1, "no se han recogido los dados");
    }
}

/// Lo que no vale no se hace, y se dice por qué.
#[test]
fn los_tableros_explican_lo_que_no_vale() {
    let mut e = de_tablero(Juego::Ajedrez, 1, true, Carpeta::default());
    for (jugada, clave) in [((8, 32), "peón"), ((1, 11), ""), ((1, 27), "caballo"), ((0, 0), "")] {
        let antes = sin_reloj(&e);
        e.aviso = None;
        if jugada.0 == jugada.1 {
            // Una torre encerrada.
            let (x, y) = cuadros(&e).punto(jugada.0, &e.ventana());
            e.mueve(x, y);
            e.aprieta();
            e.suelta();
        } else {
            mueve_en_cuadros(&mut e, jugada, true);
        }
        let texto = e.aviso.as_ref().map(|a| a.texto.clone()).unwrap_or_default();
        println!("{jugada:?}: {texto}");
        assert!(texto.len() > 12 && texto.to_lowercase().contains(clave), "{jugada:?}: «{texto}»");
        assert_eq!(sin_reloj(&e), antes);
        quieta(&mut e);
    }
    // Con el botón derecho se ve qué amenaza cada una, también las del otro.
    for c in [1, 62, 12] {
        let (x, y) = cuadros(&e).punto(c, &e.ventana());
        e.mueve(x, y);
        e.orden(Orden::Todo);
        assert!(e.aviso.as_ref().is_some_and(|a| a.texto.contains("puede ir") || a.texto.contains("amenaza")));
    }
}

/// Entre dos personas el tablero se gira y nada se apunta.
#[test]
fn entre_dos_no_cuenta() {
    let mut e = de_tablero(Juego::Ajedrez, 0, true, Carpeta::default());
    for jugada in [(13, 21), (52, 36)] {
        esperar_turno(&mut e);
        quieta(&mut e);
        mueve_en_cuadros(&mut e, jugada, false);
    }
    esperar_turno(&mut e);
    // A medias pregunta, pero no amenaza con apuntar nada.
    e.orden(Orden::Nueva);
    assert!(e.capa_abierta);
    (0..30).for_each(|_| {
        e.avanza(1.0 / 60.0);
    });
    no_se_pisan("el panel del rival", &e, true);
    pulsar(&mut e, Orden::Empezar);
    let texto = e.aviso.as_ref().expect("pregunta").texto.clone();
    assert!(!texto.contains("perdida"), "«{texto}»");
    for jugada in [(14, 30), (59, 31)] {
        esperar_turno(&mut e);
        quieta(&mut e);
        mueve_en_cuadros(&mut e, jugada, true);
    }
    let fin = Instant::now() + Duration::from_secs(20);
    while e.resumen.is_none() && Instant::now() < fin {
        e.avanza(1.0 / 60.0);
    }
    assert_eq!(e.resumen.as_ref().map(|r| (r.titulo, r.perdida)), Some(("Ganan las negras", false)));
    assert_eq!(e.marcas, Marcas::default());
}

/// Un peón que llega al final pregunta en qué se convierte.
#[test]
fn se_elige_en_que_se_convierte_el_peon() {
    let mut e = de_tablero(Juego::Ajedrez, 0, true, Carpeta::default());
    for jugada in [(8, 24), (49, 33), (24, 33), (48, 40), (33, 40), (55, 47), (40, 48), (47, 39), (48, 57)] {
        esperar_turno(&mut e);
        quieta(&mut e);
        mueve_en_cuadros(&mut e, jugada, false);
    }
    (0..20).for_each(|_| {
        e.avanza(1.0 / 60.0);
    });
    no_se_pisan("la corona", &e, false);
    pulsar(&mut e, Orden::Toca(3));
    let a = cuadros(&e).ajedrez().expect("es ajedrez");
    assert!(a.posicion().en(57).is_some_and(|p| p.clase == Figura::Caballo && p.blanca));
}

/// Las tablas cuentan como jugadas, sin ganar ni cortar la racha.
#[test]
fn las_tablas_no_cortan_la_racha() {
    let carpeta = std::env::temp_dir().join(format!("sobremesa-tablas-{}", std::process::id()));
    let guarda = || Carpeta::en(carpeta.clone());
    let vueltas = "partida = 1 1 negras 40 g1f3 g8f6 f3g1 f6g8 g1f3 g8f6 f3g1\npistas = 0";
    guarda().escribir(Juego::Ajedrez.archivo(), vueltas);
    let mut e = de_tablero(Juego::Ajedrez, 1, false, guarda());
    let modo = e.modo();
    (e.marcas.de[modo].racha, e.marcas.de[modo].jugadas, e.marcas.de[modo].ganadas) = (3, 5, 4);
    esperar_turno(&mut e);
    mueve_en_cuadros(&mut e, (45, 62), false);
    assert_eq!(cuadros(&e).ajedrez().and_then(|a| a.acabada()), Some(Final::Repetida));
    let fin = Instant::now() + Duration::from_secs(20);
    while e.resumen.is_none() && Instant::now() < fin {
        e.avanza(1.0 / 60.0);
    }
    assert_eq!(e.resumen.as_ref().map(|r| r.titulo), Some("Tablas"));
    let m = &e.marcas.de[modo];
    assert_eq!((m.racha, m.jugadas, m.ganadas), (3, 6, 4));
    assert!(guarda().leer(Juego::Ajedrez.archivo()).is_empty(), "ya no hay nada a medias");
    std::fs::remove_dir_all(&carpeta).expect("era solo para esta prueba");
}

#[test]
fn se_elige_contra_quien_se_juega() {
    let mut e = de_tablero(Juego::Ajedrez, 1, true, Carpeta::default());
    let primera = e.numero_de_partida();
    pulsar(&mut e, Orden::Nueva);
    assert_eq!(e.capa, Some(Capa::Panel(Panel::Rival)));
    (0..30).for_each(|_| {
        e.avanza(1.0 / 60.0);
    });
    // Mientras se elige no cambia nada.
    pulsar(&mut e, Orden::Rival(3));
    pulsar(&mut e, Orden::Claras(false));
    assert!(e.capa_abierta && e.numero_de_partida() == primera);
    assert_eq!(cuadros(&e).eleccion(), (1, true));
    assert!(e.teclea(Tecla::Cifra('2')));
    pulsar(&mut e, Orden::Empezar);
    assert!(!e.capa_abierta);
    assert_eq!((cuadros(&e).eleccion(), e.modo()), ((2, false), aparte::modo_elegido(&e.ajustes)));
    // Desde las opciones, si no se ha empezado, cambia en el acto.
    e.orden(Orden::Claras(true));
    assert_eq!(cuadros(&e).eleccion(), (2, true));
    // Y si ya se ha empezado, se queda para la siguiente.
    esperar_turno(&mut e);
    mueve_en_cuadros(&mut e, (12, 28), false);
    esperar_turno(&mut e);
    e.orden(Orden::Rival(1));
    assert_eq!(cuadros(&e).eleccion(), (2, true));
    assert!(e.aviso.as_ref().is_some_and(|a| a.texto.contains("próxima partida")));
    // En las damas, también las reglas.
    let mut e = de_tablero(Juego::Damas, 1, true, Carpeta::default());
    let de_casa = e.modo();
    pulsar(&mut e, Orden::Nueva);
    (0..30).for_each(|_| {
        e.avanza(1.0 / 60.0);
    });
    pulsar(&mut e, Orden::Damas(DeDamas::Inglesas));
    pulsar(&mut e, Orden::Empezar);
    assert_eq!(e.modo(), de_casa + 3);
}

#[test]
fn los_tableros_se_guardan_y_se_siguen() {
    for juego in [Juego::Ajedrez, Juego::Damas, Juego::Backgammon] {
        let nombre = format!("sobremesa-tablero-{}-{}", juego as usize, std::process::id());
        let carpeta = std::env::temp_dir().join(nombre);
        let guarda = || Carpeta::en(carpeta.clone());
        let mut e = de_tablero(juego, 1, true, guarda());
        (0..6).for_each(|_| obedecer_en_tablero(&mut e));
        esperar_turno(&mut e);
        e.guardar();
        let escrita = e.otro.as_ref().expect("hay mesa").escrita();
        assert!(guarda().leer(juego.archivo()).contains(&escrita));
        let otra = de_tablero(juego, 1, true, guarda());
        assert_eq!(otra.otro.as_ref().expect("hay mesa").escrita(), escrita, "{juego:?}");
        // Dejarla cuenta como perdida.
        let mut otra = otra;
        otra.orden(Orden::Empezar);
        assert!(otra.aviso.is_some(), "pregunta antes");
        otra.orden(Orden::Empezar);
        assert_eq!(otra.marcas.de[otra.modo()].jugadas, 1, "{juego:?}");
        std::fs::remove_dir_all(&carpeta).expect("era solo para esta prueba");
    }
}

/// Un tablero entero cabe entre la barra y los mandos, y ningún texto pisa a otro.
pub(super) fn los_tableros_caben(w: f32, h: f32, escala: f32) {
    for (juego, nivel, claras) in
        [(Juego::Ajedrez, 5, true), (Juego::Ajedrez, 0, false), (Juego::Damas, 3, true), (Juego::Backgammon, 3, true)]
    {
        let mut e = de_tablero(juego, nivel, claras, Carpeta::default());
        (e.ventana_propia, e.semaforo) = (claras, !claras);
        for arriba in [true, false] {
            if e.ajustes.esta(Interruptor::Arriba) != arriba {
                e.ajustes.cambiar(Interruptor::Arriba);
            }
            e.medir(w, h, escala);
            e.asentar();
            let v = e.ventana();
            let bordes = if juego == Juego::Backgammon { dados(&e).bordes(&v) } else { cuadros(&e).bordes(&v) };
            for (x, y) in bordes {
                let dentro = (0.0..=w).contains(&x) && (e.cima..=v.abajo).contains(&y);
                assert!(dentro, "{juego:?} a {w}×{h}, desde arriba {arriba}: se sale por {x}, {y}");
            }
            no_se_pisan(&format!("{juego:?}"), &e, false);
        }
        if claras && nivel != 0 && e.me_toca() {
            e.orden(Orden::Pista);
            if let Some(a) = &mut e.aviso {
                a.lleva = 1.0;
            }
            no_se_pisan("la pista del tablero", &e, true);
            e.aviso = None;
        }
        las_capas_caben(&mut e);
        let lineas = ["Con backgammon: aún tenías fichas en su casa, y vale triple", "128 ganadas seguidas"];
        let lineas = lineas.map(str::to_owned).to_vec();
        e.resumen = Some(Resumen { titulo: "Ganan las negras", lineas, perdida: false });
        e.fiesta = Some(8.0);
        no_se_pisan("el final del tablero", &e, true);
    }
}

/// En todas las casillas se puede pulsar, por mucho que una pieza tape a otra.
#[test]
fn a_cada_pieza_se_le_puede_dar() {
    for (w, h, escala) in [(1180.0, 840.0, 1.0), (640.0, 470.0, 1.0), (700.0, 1200.0, 1.5)] {
        for (juego, claras) in [(Juego::Ajedrez, true), (Juego::Ajedrez, false), (Juego::Damas, true)] {
            let mut e = de_tablero(juego, 1, claras, Carpeta::default());
            e.medir(w, h, escala);
            (0..64).for_each(|c| {
                cuadros(&e).punto(c, &e.ventana());
            });
        }
        let mut e = de_tablero(Juego::Backgammon, 1, true, Carpeta::default());
        e.medir(w, h, escala);
        (1..=24).for_each(|p| {
            dados(&e).punto(p, &e.ventana());
        });
        assert!(dados(&e).punto(FUERA, &e.ventana()).0 < w);
    }
}

/// Con el botón derecho se gira el tablero, y las piezas se siguen cogiendo donde se ven.
#[test]
fn el_tablero_se_gira_con_el_derecho() {
    for juego in [Juego::Ajedrez, Juego::Damas, Juego::Backgammon] {
        let mut e = de_tablero(juego, 1, true, Carpeta::default());
        let sitio = |e: &Escena| match juego {
            Juego::Backgammon => dados(e).punto(13, &e.ventana()),
            _ => cuadros(e).suelo(9, &e.ventana()),
        };
        let de_frente = sitio(&e);
        let gira = |e: &mut Escena, (x, y): (f32, f32)| {
            e.mueve(500.0, 400.0);
            e.aprieta_derecho();
            e.mueve(500.0 + x / 2.0, 400.0 + y / 2.0);
            e.mueve(500.0 + x, 400.0 + y);
            e.suelta_derecho();
            e.avanza(1.0 / 60.0);
        };
        for (x, y) in [(150.0, 30.0), (-330.0, -60.0), (900.0, 400.0), (0.0, -900.0)] {
            gira(&mut e, (x, y));
            assert_eq!(e.pistas, 0, "girar no pide nada");
            let (x, y) = sitio(&e);
            assert!((x - de_frente.0).abs() + (y - de_frente.1).abs() > 20.0, "{juego:?} no se ha movido");
            assert!(x > 0.0 && y > 0.0 && x < e.tam.0 && y < e.tam.1, "{juego:?} se sale de la ventana");
        }
        if juego == Juego::Ajedrez {
            // e2-e4, con todo girado.
            mueve_en_cuadros(&mut e, (12, 28), false);
            assert_eq!(e.jugadas(), 1);
        }
        // Mirar desde arriba lo pone otra vez derecho.
        (0..2).for_each(|_| {
            e.orden(Orden::Interruptor(Interruptor::Arriba));
            (0..200).for_each(|_| {
                e.avanza(1.0 / 60.0);
            });
        });
        let (x, y) = sitio(&e);
        assert!((x - de_frente.0).abs() + (y - de_frente.1).abs() < 1.0, "{juego:?} no vuelve a su sitio");
        // Sin arrastrar, el derecho hace lo de siempre.
        gira(&mut e, (0.0, 0.0));
        let (x, y) = sitio(&e);
        assert!((x - de_frente.0).abs() + (y - de_frente.1).abs() < 1.0);
    }
}
