//! Fallos que ya se encontraron una vez, para que no vuelvan.

use super::tableros::{cuadros, dados, de_tablero, esperar_turno};
use super::*;

fn pasar(e: &mut Escena, cuadros: usize) {
    (0..cuadros).for_each(|_| {
        e.avanza(1.0 / 60.0);
    });
}

fn jugadas(e: &Escena) -> (u32, u32) {
    let m = &e.marcas.de[e.modo()];
    (m.jugadas, m.ganadas)
}

/// En el menú de juegos, detrás sigue la última partida: un clic en un hueco no es para ella.
#[test]
fn los_clics_del_menu_no_llegan_a_la_partida() {
    let mut e = minas(Nivel::Intermedio);
    clic_en(&mut e, 136);
    let antes = campo(&e).escrito();
    al_inicio(&mut e);
    for i in 0..40 {
        for j in 0..30 {
            let en = (e.tam.0 * (i as f32 + 0.5) / 40.0, e.cima + (e.tam.1 - e.cima) * (j as f32 + 0.5) / 30.0);
            if e.orden_en(en).is_none() {
                e.mueve(en.0, en.1);
                assert!(!e.mano());
                e.aprieta();
                e.suelta();
                e.aprieta_derecho();
                e.suelta_derecho();
            }
        }
    }
    assert!(e.en_inicio);
    assert_eq!(campo(&e).escrito(), antes);
}

/// Irse mientras aún se ve cómo acaba no borra ni la derrota ni la victoria.
#[test]
fn irse_durante_el_final_no_lo_borra() {
    // Una mina, y otra partida sin esperar a que dejen de estallar.
    let mut e = minas(Nivel::Intermedio);
    clic_en(&mut e, 136);
    let mina = (0..256).find(|&i| campo(&e).mina(i)).expect("hay minas");
    clic_en(&mut e, mina);
    assert!(e.fiesta.is_none());
    e.orden(Orden::Nueva);
    assert_eq!((jugadas(&e), campo(&e).pisada()), ((1, 0), None));
    // Un Solitario ganado, al menú con la última carta aún volando.
    let mut e = escena(1);
    camino(&e).into_iter().for_each(|j| assert!(e.hacer(j)));
    assert!(e.acabada() && e.fiesta.is_none());
    e.orden(Orden::Inicio);
    assert_eq!(jugadas(&e), (1, 1));
    reposar(&mut e);
    e.orden(Orden::Juego(Juego::Solitario));
    assert!(!e.acabada(), "al volver se reparte otra");
    assert_eq!(jugadas(&e), (1, 1));
    // Y una torre entera, al cerrar el programa.
    let mut e = de_mahjong(Forma::Tortuga, Carpeta::default());
    for _ in 0..72 {
        e.orden(Orden::Pista);
        e.orden(Orden::Hazla);
    }
    assert!(torre(&e).m.ganada() && e.fiesta.is_none());
    (0..2).for_each(|_| e.rematar());
    assert_eq!(jugadas(&e), (1, 1));
}

/// Quitar el reloj a media partida no regala un récord, tampoco si se cierra por el medio.
#[test]
fn sin_reloj_no_hay_mejor_tiempo() {
    let carpeta = std::env::temp_dir().join(format!("sobremesa-reloj-{}", std::process::id()));
    let guarda = || Carpeta::en(carpeta.clone());
    let mut e = nueva(1, guarda());
    let todas = camino(&e);
    for &j in &todas[..20] {
        assert!(e.hacer(j));
        pasar(&mut e, 130);
    }
    assert!(e.segundos() > 30);
    e.orden(Orden::Interruptor(Interruptor::Reloj));
    assert!(e.hacer(todas[20]));
    e.orden(Orden::Interruptor(Interruptor::Reloj));
    e.guardar();
    let mut e = Escena::new(Ajustes::leer(&guarda()), Rc::new(Letras::default()), guarda(), 1);
    e.asentar();
    let antes = e.partida.puntos();
    todas[21..].iter().for_each(|&j| assert!(e.hacer(j)));
    reposar(&mut e);
    let m = &e.marcas.de[0];
    assert!(m.ganadas == 1 && m.tiempo.is_none(), "{:?}", m.tiempo);
    assert!(e.partida.puntos() - antes < 1000, "tampoco hay puntos por el tiempo");
    std::fs::remove_dir_all(&carpeta).expect("era solo para esta prueba");
}

/// Con un panel delante, el botón derecho no juega a lo que hay detrás.
#[test]
fn el_boton_derecho_no_atraviesa_los_paneles() {
    for mut e in todas() {
        e.orden(Orden::Panel(Panel::Ayuda));
        let antes = e.partida.mesa().clone();
        e.mueve(e.tam.0 / 2.0, e.tam.1 / 2.0);
        e.aprieta_derecho();
        e.suelta_derecho();
        assert!(e.partida.mesa() == &antes && e.pistas == 0 && e.capa_abierta);
    }
}

/// Si empieza el otro y no se ha movido nada, empezar otra partida no es perder.
#[test]
fn no_se_pierde_lo_que_no_se_ha_tocado() {
    for juego in [Juego::Ajedrez, Juego::Damas] {
        let mut e = de_tablero(juego, 1, false, Carpeta::default());
        esperar_turno(&mut e);
        assert!(!e.empezada, "{juego:?}");
        // Deshacer sin nada que deshacer tampoco es jugar.
        e.orden(Orden::Deshacer);
        e.orden(Orden::Nueva);
        e.orden(Orden::Empezar);
        assert_eq!(jugadas(&e), (0, 0), "{juego:?}");
    }
    let mut e = de_tablero(Juego::Backgammon, 1, true, Carpeta::default());
    for _ in 0..12 {
        esperar_turno(&mut e);
        e.orden(Orden::Deshacer);
        assert!(!e.empezada);
        e.orden(Orden::Nueva);
        e.orden(Orden::Empezar);
    }
    assert_eq!(jugadas(&e), (0, 0));
}

/// Soltar una pieza fuera del tablero, o pedir una pista con ella en la mano, no la deja en el aire.
#[test]
fn las_piezas_vuelven_a_su_sitio() {
    for (juego, de, que) in
        [(Juego::Ajedrez, 12, 0), (Juego::Ajedrez, 12, 1), (Juego::Damas, 20, 0), (Juego::Damas, 20, 1)]
    {
        let mut e = de_tablero(juego, 1, true, Carpeta::default());
        esperar_turno(&mut e);
        pasar(&mut e, 60);
        let de = if juego == Juego::Damas { cuadros(&e).una_que_mueve() } else { de };
        let en = cuadros(&e).punto(de, &e.ventana());
        let antes = cuadros(&e).donde_esta(de);
        e.mueve(en.0, en.1);
        e.aprieta();
        for i in 1..8 {
            e.mueve(en.0 - 30.0 * i as f32, en.1 - 20.0 * i as f32);
            pasar(&mut e, 2);
        }
        assert!(cuadros(&e).donde_esta(de) != antes, "{juego:?}: no se ha cogido");
        if que == 0 {
            e.mueve(-40.0, en.1);
        } else {
            e.orden(Orden::Mazo);
        }
        e.suelta();
        pasar(&mut e, 40);
        assert_eq!(cuadros(&e).donde_esta(de), antes, "{juego:?}, {que}");
    }
    let mut e = de_tablero(Juego::Backgammon, 1, true, Carpeta::default());
    esperar_turno(&mut e);
    pasar(&mut e, 60);
    let de = dados(&e).uno_que_mueve();
    let (en, antes) = (dados(&e).punto(de, &e.ventana()), dados(&e).donde_estan());
    e.mueve(en.0, en.1);
    e.aprieta();
    for i in 1..8 {
        e.mueve(en.0 - 30.0 * i as f32, en.1);
        pasar(&mut e, 2);
    }
    assert!(dados(&e).donde_estan() != antes);
    e.mueve(-40.0, en.1);
    e.suelta();
    pasar(&mut e, 40);
    assert_eq!(dados(&e).donde_estan(), antes);
}

/// Echar a andar el Tintero ya es empezar, aunque no se haya dibujado nada.
#[test]
fn el_tintero_empieza_al_quitar_la_pausa() {
    let ajustes = Ajustes { juego: Juego::Tintero, ..Ajustes::default() };
    let mut e = Escena::new(ajustes, Rc::new(Letras::default()), Carpeta::default(), 1);
    e.asentar();
    pasar(&mut e, 60);
    assert!(!e.empezada);
    e.orden(Orden::Mazo);
    pasar(&mut e, 180);
    assert!(e.empezada && e.segundos() >= 2);
}

/// La partida del día es la misma para todos: ni a medida ni entre dos.
#[test]
fn la_del_dia_siempre_cuenta() {
    let mut e = minas(Nivel::a_medida(12, 12, 20));
    e.orden(Orden::Dia(marcas::hoy()));
    assert!(e.cuenta() && e.dia.is_some());
    let mut e = de_tablero(Juego::Ajedrez, 0, true, Carpeta::default());
    e.orden(Orden::Dia(marcas::hoy()));
    assert!(e.dia.is_none());
}

/// Desde el menú de juegos, la versión nueva se pone solo con el teclado.
#[test]
fn se_actualiza_con_el_teclado_desde_el_inicio() {
    let mut e = escena(1);
    al_inicio(&mut e);
    e.actualizable = true;
    e.nueva = Some("99.0.0".into());
    e.orden(Orden::Menu(0));
    for tecla in [Tecla::Derecha, Tecla::Derecha, Tecla::Arriba, Tecla::Arriba] {
        assert!(e.teclea(tecla));
    }
    e.teclea(Tecla::Entrar);
    assert!(e.pedidos.contains(&Pedido::Actualizar));
}
