use super::*;
use crate::arte::Peso;
use crate::cuadro::{Caja, Cosa};
use crate::interfaz::{miles, Tecla};
use nucleo::baraja::Palo;

fn nueva(robar: u8, carpeta: Carpeta) -> Escena {
    let ajustes = Ajustes { robar, ..Ajustes::default() };
    let mut e = Escena::new(ajustes, Rc::new(Letras::default()), carpeta, 1);
    e.asentar();
    e
}

fn escena(robar: u8) -> Escena {
    nueva(robar, Carpeta::default())
}

/// Hace de vigía, sin otro hilo.
fn vigilar(e: &mut Escena) {
    while let Some(p) = e.pregunta() {
        e.respuesta(p.turno, p.hondo, buscar(&p.mesa, p.robar, 8_000));
    }
}

fn reposar(e: &mut Escena) {
    // Medio minuto: la fiesta del final dura unos dieciséis segundos.
    for _ in 0..1800 {
        if !e.avanza(1.0 / 60.0) {
            return;
        }
    }
    panic!("la mesa no se queda quieta");
}

fn centro(e: &Escena, c: Carta) -> (f32, f32) {
    let f = &e.fichas[c.indice()];
    (f.a.0 + 2.0 * e.u, f.a.1 + 1.5 * e.u)
}

fn camino(e: &Escena) -> Vec<Jugada> {
    let Some(Salida::Si(jugadas)) = e.salida.clone() else { panic!("la primera siempre tiene salida") };
    jugadas
}

/// Juega lo que ya se sabe hasta que se puede autocompletar.
fn hasta_tenerla(e: &mut Escena) {
    for jugada in camino(e) {
        if e.lista.is_some() {
            return;
        }
        assert!(e.jugar(jugada));
    }
    assert!(e.lista.is_some(), "esta partida no llega a estar toda a la vista");
}

/// Pulsa el sitio que hace eso.
fn pulsar(e: &mut Escena, orden: Orden) {
    let mut c = crate::cuadro::Cuadro::default();
    e.interfaz(&mut c);
    let zona =
        c.zonas.iter().rev().find(|z| z.orden == orden).unwrap_or_else(|| panic!("no hay dónde pulsar {orden:?}"));
    let (x, y) = zona.caja.centro();
    e.mueve(x, y);
    assert_eq!(e.orden_en((x, y)), Some(orden), "algo tapa {orden:?}");
    e.aprieta();
    e.suelta();
}

#[test]
fn el_reparto_acaba_en_su_sitio() {
    let mut e = Escena::new(Ajustes::default(), Rc::new(Letras::default()), Carpeta::default(), 1);
    reposar(&mut e);
    for f in &e.fichas {
        assert_eq!((f.x, f.y), f.a);
        assert_eq!(f.cara, f.boca_arriba as u8 as f32);
    }
}

/// Juega con el ratón, como lo haría una persona, la solución que ya conoce.
#[test]
fn se_gana_arrastrando() {
    for robar in [1, 3] {
        let mut e = escena(robar);
        for jugada in camino(&e) {
            if e.lista.is_some() {
                break;
            }
            let antes = e.turno;
            match jugada {
                Jugada::Robar => {
                    let (x, y) = e.sitio_mazo(0);
                    e.mueve(x + 20.0, y + 20.0);
                    e.aprieta();
                    e.suelta();
                }
                Jugada::Mover { de, a, cuantas } => {
                    let pila = e.pila(de);
                    let desde = centro(&e, pila[pila.len() - cuantas]);
                    let hueco = e.sitio_hueco(a);
                    let en = e.pila(a).last().map_or((hueco.0 + 2.0 * e.u, hueco.1 + 1.5 * e.u), |c| centro(&e, *c));
                    e.mueve(desde.0, desde.1);
                    e.aprieta();
                    e.mueve(en.0 + 3.0, en.1 + 4.0);
                    e.avanza(1.0 / 60.0);
                    e.suelta();
                }
            }
            assert_eq!(e.turno, antes + 1, "no ha hecho {jugada:?}");
            // Sin esperas, para que dos clics seguidos en el mismo sitio no cuenten como uno doble.
            e.clic = None;
        }
        pulsar(&mut e, Orden::Completar);
        reposar(&mut e);
        assert!(e.partida.ganada() && e.fiesta.is_some());
        let m = &e.marcas.de[usize::from(robar == 3)];
        assert_eq!((m.jugadas, m.ganadas, m.racha), (1, 1, 1));
        // Desde el letrero del final se empieza otra.
        pulsar(&mut e, Orden::Nueva);
        assert!(!e.partida.ganada() && e.fiesta.is_none());
    }
}

#[test]
fn las_dos_fiestas_se_acaban() {
    for cual in [0, 1] {
        let mut e = escena(1);
        hasta_tenerla(&mut e);
        e.orden(Orden::Completar);
        while e.fiesta.is_none() {
            e.avanza(1.0 / 60.0);
        }
        e.cual_fiesta = cual;
        reposar(&mut e);
        // Al final no queda ninguna carta a la vista.
        for i in 0..52 {
            let p = e.pose(i, e.planea(i, 16.0));
            let fuera = p.x < -ANCHO * e.u || p.x > e.tam.0 || p.y > e.tam.1 || p.y < -ALTO * e.u;
            assert!(fuera, "fiesta {cual}: la carta {i} sigue en {}, {}", p.x, p.y);
        }
    }
}

#[test]
fn autocompletar_se_ofrece_una_vez_y_se_puede_parar() {
    let mut e = escena(1);
    pulsar(&mut e, Orden::Completar);
    assert!(!e.sola() && e.aviso.as_ref().is_some_and(|a| a.boton.is_some_and(|b| b.1 == Orden::Resolver)));
    hasta_tenerla(&mut e);
    assert!(e.aviso.as_ref().is_some_and(|a| a.boton.is_some_and(|b| b.1 == Orden::Completar)));
    pulsar(&mut e, Orden::Completar);
    (0..30).for_each(|_| {
        e.avanza(1.0 / 60.0);
    });
    assert!(e.sola());
    let hechas = e.partida.jugadas();
    e.mueve(e.tam.0 / 2.0, e.tam.1 * 0.7);
    e.aprieta();
    assert!(!e.sola() && !e.partida.acabando);
    (0..60).for_each(|_| {
        e.avanza(1.0 / 60.0);
    });
    assert_eq!(e.partida.jugadas(), hechas);

    // Con el ajuste puesto, ni se pregunta.
    let mut e = escena(1);
    e.orden(Orden::Interruptor(Interruptor::Acabar));
    hasta_tenerla(&mut e);
    assert!(e.sola());
    reposar(&mut e);
    assert!(e.partida.ganada() && !e.ayudada);
}

#[test]
fn si_la_acaba_el_ordenador_no_cuenta() {
    for robar in [1, 3] {
        let mut e = escena(robar);
        e.jugar(Jugada::Robar);
        e.orden(Orden::Resolver);
        // Aún no sabe cómo: espera al vigía.
        assert!(e.sola() || e.piloto_espera);
        vigilar(&mut e);
        assert!(e.sola());
        for _ in 0..6000 {
            if e.fiesta.is_none() {
                e.avanza(1.0 / 60.0);
            }
        }
        assert!(e.partida.ganada() && e.ayudada);
        assert_eq!(e.marcas, Marcas::default());
    }
}

#[test]
fn un_clic_lleva_la_carta_a_su_sitio() {
    let mut e = escena(1);
    let mut movidas = 0;
    for _ in 0..120 {
        let sitios = (0..7).map(Sitio::Columna).chain([Sitio::Descarte]);
        let puede =
            sitios.filter_map(|de| Some((de, *e.pila(de).last()?))).find(|(de, _)| e.mejor_sitio(*de, 1).is_some());
        let antes = e.partida.jugadas();
        let en = match puede {
            Some((_, c)) => centro(&e, c),
            None => e.sitio_mazo(0),
        };
        e.mueve(en.0 + 1.0, en.1 + 1.0);
        e.aprieta();
        e.suelta();
        e.clic = None;
        if e.partida.ganada() || puede.is_none() && !e.partida.vale(Jugada::Robar) {
            break;
        }
        assert_eq!(e.partida.jugadas(), antes + 1);
        movidas += usize::from(puede.is_some());
    }
    assert!(movidas > 8, "solo ha movido {movidas}");
}

/// Un rey solo en su columna no se pasa a otra vacía, y lo que no cabe en ningún sitio tiembla.
#[test]
fn un_clic_no_hace_jugadas_tontas() {
    let mut e = escena(1);
    let quietas: Vec<_> = (0..7).map(Sitio::Columna).filter(|de| e.mejor_sitio(*de, 1).is_none()).collect();
    let c = *e.pila(quietas[0]).last().unwrap();
    let en = centro(&e, c);
    e.mueve(en.0, en.1);
    e.aprieta();
    e.suelta();
    assert!(e.partida.jugadas() == 0 && e.fichas[c.indice()].tiembla > 0.0);
}

#[test]
fn se_sigue_donde_se_dejo() {
    let carpeta = std::env::temp_dir().join(format!("solitario-prueba-{}", std::process::id()));
    let guarda = || Carpeta::en(carpeta.clone());
    let mut e = nueva(3, guarda());
    let numero = e.partida.numero;
    let jugadas = camino(&e);
    jugadas[..20].iter().for_each(|&j| assert!(e.jugar(j)));
    e.partida.tic();
    e.pistas = 2;
    // Se guarda sola a los pocos segundos.
    (0..240).for_each(|_| {
        e.avanza(1.0 / 60.0);
    });
    assert!(e.sin_guardar.is_none());
    let mut otra = nueva(1, guarda());
    assert_eq!((otra.partida.numero, otra.partida.mesa(), otra.pistas), (numero, e.partida.mesa(), 2));
    assert_eq!((otra.partida.jugadas(), otra.partida.reglas.robar), (20, 3));
    assert!(otra.partida.deshacer());
    // Dejarla cuenta como perdida, y solo una vez aunque se cierre en medio.
    otra.orden(Orden::Nueva);
    assert_eq!(otra.partida.numero, numero, "hay que confirmarlo");
    otra.orden(Orden::Nueva);
    assert_ne!(otra.partida.numero, numero);
    let tercera = nueva(1, guarda());
    assert_eq!((tercera.marcas.de[1].jugadas, tercera.marcas.de[1].ganadas), (1, 0));
    assert!(!tercera.empezada, "la abandonada ya no está");
    std::fs::remove_dir_all(&carpeta).expect("era solo para esta prueba");
}

#[test]
fn si_se_estropea_dice_hasta_donde_volver() {
    // Subir y mover sin mirar acaba dejando alguna partida sin salida.
    let mut vistas = 0;
    'partidas: for semilla in 0..40 {
        let mut e = escena(3);
        e.repartir(semilla * 1000);
        let mut azar = Azar::new(semilla);
        for _ in 0..60 {
            let sitios = || (0..7).map(Sitio::Columna).chain((0..4).map(Sitio::Base)).chain([Sitio::Descarte]);
            let mut lista = vec![Jugada::Robar];
            for (de, a) in sitios().flat_map(|de| sitios().map(move |a| (de, a))) {
                lista.extend((1..=e.pila(de).len()).map(|cuantas| Jugada::Mover { de, a, cuantas }));
            }
            lista.retain(|j| e.partida.vale(*j));
            if lista.is_empty() {
                continue 'partidas;
            }
            e.jugar(lista[azar.hasta(lista.len())]);
            vigilar(&mut e);
            if e.salida == Some(Salida::No) {
                let Some((_, Orden::Volver(n))) = e.aviso.as_ref().and_then(|a| a.boton) else {
                    panic!("no dice adónde volver")
                };
                let antes = e.partida.jugadas();
                e.orden(Orden::Volver(n));
                assert_eq!(e.partida.jugadas(), antes - n);
                assert_eq!(e.camino.last(), Some(&Visto::Si), "ha vuelto a un sitio que tampoco vale");
                vistas += 1;
                if vistas == 3 {
                    return;
                }
                continue 'partidas;
            }
        }
    }
    panic!("solo {vistas} partidas se han quedado sin salida");
}

#[test]
fn las_pistas_se_entienden_y_llevan_a_ganar() {
    for robar in [1, 3] {
        let mut e = escena(robar);
        let mut vistas = Vec::new();
        for _ in 0..400 {
            if e.partida.ganada() {
                break;
            }
            e.orden(Orden::Pista);
            let texto = e.aviso.as_ref().expect("siempre hay algo que decir").texto.clone();
            assert!(!texto.contains("  ") && texto.len() > 10, "«{texto}»");
            vistas.push(texto);
            pulsar(&mut e, Orden::Hazla);
        }
        assert!(e.partida.ganada(), "siguiendo las pistas no se gana");
        assert_eq!(e.pistas as usize, vistas.len());
        for trozo in [" a su base", " sobre ", "destapas una carta", "oba "] {
            assert!(vistas.iter().any(|t| t.contains(trozo)), "ninguna pista dice «{trozo}»");
        }
    }
    // Sin saber si hay salida también se propone algo que se pueda hacer.
    let mut e = escena(1);
    e.salida = Some(Salida::Dudosa);
    for _ in 0..30 {
        e.orden(Orden::Pista);
        let jugada = e.pista.as_ref().expect("algo se puede hacer").jugada;
        assert!(e.partida.vale(jugada));
        e.jugar(jugada);
        e.salida = Some(Salida::Dudosa);
    }
}

#[test]
fn las_cartas_se_llaman_por_su_nombre() {
    let nombre = |v, p| Carta::new(v, p).nombre();
    assert_eq!(nombre(1, Palo::Picas), "el as de picas");
    assert_eq!(nombre(12, Palo::Corazones), "la reina de corazones");
    assert_eq!(nombre(10, Palo::Treboles), "el 10 de tréboles");
}

#[test]
fn subir_solas_no_estorba_al_deshacer() {
    let mut e = escena(1);
    e.orden(Orden::Interruptor(Interruptor::Subir));
    let mut azar = Azar::new(4);
    for _ in 0..80 {
        let base: usize = e.partida.mesa().bases.iter().map(Vec::len).sum();
        if base > 0 {
            break;
        }
        e.jugar(Jugada::Robar);
        (0..20 + azar.hasta(5)).for_each(|_| {
            e.avanza(1.0 / 60.0);
        });
    }
    let hechas = e.partida.jugadas();
    e.orden(Orden::Deshacer);
    (0..60).for_each(|_| {
        e.avanza(1.0 / 60.0);
    });
    assert_eq!(e.partida.jugadas(), hechas - 1, "la ha vuelto a subir sola");
}

#[test]
fn los_menus_van_con_teclado_y_con_raton() {
    let mut e = escena(1);
    e.orden(Orden::Menu(0));
    assert!(e.teclea(Tecla::Abajo) && e.foco == Some(0));
    e.teclea(Tecla::Arriba);
    e.teclea(Tecla::Arriba);
    assert!(e.teclea(Tecla::Entrar));
    assert_eq!(e.capa, Some(Capa::Panel(Panel::Marcas)), "la penúltima del menú Juego");
    assert!(e.teclea(Tecla::Escape) && !e.capa_abierta);
    assert!(!e.teclea(Tecla::Escape), "cerrado ya no se queda las teclas");
    // Encender y apagar deja el menú abierto; lo demás lo cierra.
    pulsar(&mut e, Orden::Menu(1));
    pulsar(&mut e, Orden::Interruptor(Interruptor::Guinos));
    assert!(e.capa_abierta && !e.ajustes.esta(Interruptor::Guinos));
    pulsar(&mut e, Orden::Robar(3));
    assert_eq!((e.capa_abierta, e.partida.reglas.robar), (true, 3), "sin empezar, se reparte otra vez");
    // De un menú a otro con solo pasar por encima.
    e.cerrar();
    e.orden(Orden::Menu(1));
    let titulo = crate::cuadro::Caja::new(45.0, 10.0, 20.0, 20.0).centro();
    e.mueve(titulo.0, titulo.1);
    assert_eq!(e.capa, Some(Capa::Menu(0)));
    e.mueve(600.0, 600.0);
    e.aprieta();
    assert!(!e.capa_abierta && e.partida.jugadas() == 0);
    // Una partida con número elegido.
    e.orden(Orden::Panel(Panel::Numero));
    "1234".chars().for_each(|c| assert!(e.teclea(Tecla::Cifra(c))));
    e.teclea(Tecla::Borrar);
    e.teclea(Tecla::Entrar);
    assert_eq!((e.partida.numero, e.capa_abierta), (123, false));
}

#[test]
fn la_partida_del_dia_queda_apuntada() {
    let mut e = escena(1);
    let hoy = marcas::hoy();
    e.orden(Orden::Panel(Panel::Dias));
    pulsar(&mut e, Orden::Dia(hoy));
    assert_eq!((e.dia, e.capa_abierta), (Some(hoy), false));
    e.orden(Orden::Dia(hoy + 1));
    assert_eq!(e.dia, Some(hoy), "la de mañana aún no se puede");
    hasta_tenerla(&mut e);
    e.orden(Orden::Completar);
    reposar(&mut e);
    assert!(e.marcas.dias.contains(&hoy));
}

#[test]
fn una_version_nueva_se_ofrece_y_se_puede_poner() {
    use crate::marco::Toca;
    let mut e = escena(1);
    (e.ventana_propia, e.actualizable) = (true, true);
    let barra = |e: &Escena, x: f32| e.zonas_de_ventana().toca((x, 20.0), e.tam, true);
    let junto = e.tam.0 - 46.0 * 3.0 - 40.0;
    assert_eq!(barra(&e, junto), Toca::Barra);
    e.jugar(Jugada::Robar);
    pulsar(&mut e, Orden::Menu(2));
    pulsar(&mut e, Orden::BuscarNueva);
    e.hay_nueva("0.9.0".into(), true);
    assert!(e.aviso.as_ref().is_some_and(|a| a.texto.contains("0.9.0") && a.texto.contains("al cerrar")));
    // El aviso se va; el botón de la barra se queda, y ahí ya no se mueve la ventana.
    reposar(&mut e);
    assert!(e.aviso.is_none());
    assert_eq!(barra(&e, junto), Toca::Juego);
    pulsar(&mut e, Orden::Actualizar);
    assert_eq!(e.pedidos, [Pedido::BuscarNueva, Pedido::Actualizar]);
    // Sin permiso para hacerlo sola, no promete nada para luego. Y en plena fiesta no molesta.
    e.orden(Orden::Interruptor(Interruptor::Nuevas));
    e.hay_nueva("0.9.0".into(), true);
    assert!(e.aviso.as_ref().is_some_and(|a| !a.texto.contains("al cerrar")));
    (e.aviso, e.fiesta) = (None, Some(1.0));
    e.hay_nueva("0.9.0".into(), false);
    assert!(e.aviso.is_none());
}

/// Los textos que hay a la vista, cada uno con lo que ocupa.
fn textos(e: &Escena, encima: bool) -> Vec<(Caja, String)> {
    let c = e.cuadro();
    let corte = c.corte.unwrap_or(c.cosas.len());
    let cosas = if encima { &c.cosas[corte..] } else { &c.cosas[..corte] };
    let de = |cosa: &Cosa| match cosa {
        Cosa::Texto(t) if !t.texto.trim().is_empty() && t.color[3] > 0.0 => {
            let ancho = e.letras.ancho(&t.texto, t.cuerpo, t.peso);
            let sube = if t.peso == Peso::Dibujo { 0.0 } else { t.cuerpo * 0.70 };
            Some((Caja::new(t.en.0, t.en.1 - sube, ancho, t.cuerpo * 0.72), t.texto.clone()))
        }
        _ => None,
    };
    cosas.iter().filter_map(de).collect()
}

fn no_se_pisan(que: &str, e: &Escena, encima: bool) {
    let lista = textos(e, encima);
    for (i, (a, ta)) in lista.iter().enumerate() {
        let dentro = a.x >= 0.0 && a.x + a.w <= e.tam.0 && a.y >= 0.0 && a.y + a.h <= e.tam.1;
        assert!(dentro, "{que} a {:?}: se sale «{ta}» {a:?}", e.tam);
        for (b, tb) in &lista[i + 1..] {
            let separados = a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y;
            assert!(separados, "{que} a {:?}: se pisan «{ta}» y «{tb}»", e.tam);
        }
    }
}

#[test]
fn nada_se_sale_ni_se_pisa() {
    let avisos = [
        "Desde aquí ya no se puede ganar; hace 23 jugadas sí.",
        "Ya tienes aquí la versión 10.12.34. Se pondrá al cerrar.",
        "No lo tengo claro, pero prueba esto: lleva la reina de corazones y lo que tiene encima sobre el rey de tréboles: destapas una carta",
    ];
    for (w, h, escala) in [
        (1180.0, 840.0, 1.0),
        (1770.0, 1260.0, 1.5),
        (640.0, 470.0, 1.0),
        (960.0, 705.0, 1.5),
        (2560.0, 1080.0, 1.0),
        (700.0, 1200.0, 1.5),
    ] {
        // Como en Windows, con una versión nueva esperando, y lo mismo en un Mac.
        for (robar, nueva, mac) in [(1, false, false), (3, true, false), (3, true, true)] {
            let mut e = escena(robar);
            (e.ventana_propia, e.semaforo, e.actualizable) = (!mac, mac, nueva);
            e.nueva = nueva.then(|| "10.12.34".to_owned());
            e.medir(w, h, escala);
            let abajo = e.alto_de_mandos();
            for f in &e.fichas {
                assert!(f.a.0 >= 0.0 && f.a.1 >= e.cima && f.a.0 + ANCHO * e.u <= w && f.a.1 + ALTO * e.u <= abajo);
            }
            for puntos in [Puntos::Normal, Puntos::Vegas, Puntos::Ninguno] {
                e.ajustes.puntos = puntos;
                e.repartir(5);
                e.asentar();
                no_se_pisan("la mesa", &e, false);
            }
            for texto in avisos {
                e.avisar_con(texto.to_owned(), "Volver ahí", Orden::Volver(3), 9.0);
                (0..20).for_each(|_| {
                    e.avanza(1.0 / 60.0);
                });
                no_se_pisan("un aviso", &e, true);
            }
            e.aviso = None;
            e.marcas.de[0] = marcas::Marca {
                jugadas: 1234,
                ganadas: 1000,
                racha: 128,
                mejor_racha: 500,
                tiempo: Some(3599),
                puntos: Some(23_456),
                movimientos: Some(199),
            };
            e.numero = "123456789012".into();
            let paneles = [Panel::Aspecto, Panel::Marcas, Panel::Dias, Panel::Ayuda, Panel::Acerca, Panel::Numero];
            for capa in (0..3).map(Capa::Menu).chain(paneles.map(Capa::Panel)) {
                (e.capa, e.capa_abierta, e.apertura) = (Some(capa), true, 1.0);
                no_se_pisan(&format!("{capa:?}"), &e, true);
            }
            (e.capa, e.capa_abierta, e.apertura) = (None, false, 0.0);
            // El letrero del final, con todo lo que puede llegar a decir.
            hasta_tenerla(&mut e);
            e.orden(Orden::Completar);
            while e.fiesta.is_none() {
                e.avanza(1.0 / 60.0);
            }
            let lineas = ["Tu mejor tiempo", "12 días seguidos con la partida del día", "128 ganadas seguidas"];
            e.resumen = Some(Resumen { titulo: "Partida ganada", lineas: lineas.map(str::to_owned).to_vec() });
            e.fiesta = Some(8.0);
            no_se_pisan("el final", &e, true);
        }
    }
}

#[test]
fn los_miles_llevan_punto() {
    assert_eq!([0, 999, 1000, -52, 1234567].map(miles), ["0", "999", "1.000", "−52", "1.234.567"]);
}
