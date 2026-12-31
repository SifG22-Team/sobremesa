use super::*;
use crate::arte::Peso;
use crate::cuadro::{Caja, Clase, Cosa};
use crate::interfaz::{miles, Tecla};
use crate::juego::MODOS;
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

fn spider(palos: u8) -> Escena {
    let ajustes = Ajustes { juego: Juego::Spider, palos, ..Ajustes::default() };
    let mut e = Escena::new(ajustes, Rc::new(Letras::default()), Carpeta::default(), 1);
    e.asentar();
    e
}

/// Una mesa de cada modo.
fn todas() -> [Escena; 5] {
    [escena(1), escena(3), spider(1), spider(2), spider(4)]
}

/// Hace de vigía, sin otro hilo.
fn vigilar(e: &mut Escena) {
    while let Some(p) = e.pregunta() {
        e.respuesta(p.turno, p.hondo, buscar(&p.mesa, p.reglas, Empeno::Mucho, &|| true));
    }
}

fn reposar(e: &mut Escena) {
    // Tres cuartos de minuto: la fiesta del final dura unos dieciséis segundos.
    for n in 0..2700 {
        if !e.avanza(1.0 / 60.0) {
            println!("quieta en {} s ({:?})", n / 60, e.partida.reglas);
            return;
        }
    }
    panic!("la mesa no se queda quieta: {:?}, fiesta {:?}, piloto {}", e.partida.reglas, e.fiesta, e.sola());
}

fn centro(e: &Escena, c: Carta) -> (f32, f32) {
    let f = &e.fichas[c.indice()];
    (f.a.0 + 2.0 * e.u, f.a.1 + 0.5 * e.u)
}

fn camino(e: &Escena) -> Vec<Jugada> {
    let Some(Salida::Si(jugadas)) = e.salida().cloned() else { panic!("la primera siempre tiene salida") };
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
    for mut e in todas() {
        e.entrada();
        // Nada más empezar no se amontonan sombras: de cada montón del mazo se pinta poco más que la carta de encima.
        let sombras =
            e.cuadro().cosas.iter().filter(|c| matches!(c, Cosa::Pieza(p) if p.clase == Clase::Sombra)).count();
        assert!(sombras < 16, "{sombras} sombras en el mazo");
        reposar(&mut e);
        for f in &e.fichas {
            assert_eq!((f.x, f.y), f.a);
            assert_eq!(f.cara, f.boca_arriba as u8 as f32);
        }
    }
}

/// Juega con el ratón, como lo haría una persona, la solución que ya conoce.
#[test]
fn se_gana_arrastrando() {
    for mut e in todas() {
        for jugada in camino(&e) {
            if e.lista.is_some() {
                break;
            }
            let antes = e.turno;
            match jugada {
                Jugada::Robar => {
                    let (x, y) = e.sitio_mazo(e.partida.mesa().mazo.len().saturating_sub(1));
                    e.mueve(x + 20.0, y + 20.0);
                    e.aprieta();
                    e.suelta();
                }
                Jugada::Mover { de, a, cuantas } => {
                    let pila = e.pila(de);
                    let desde = centro(&e, pila[pila.len() - cuantas]);
                    let hueco = e.sitio_hueco(a);
                    let en = e.pila(a).last().map_or((hueco.0 + 2.0 * e.u, hueco.1 + 0.5 * e.u), |c| centro(&e, *c));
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
        let ganadas = MODOS.iter().zip(&e.marcas.de).filter(|(_, m)| (m.jugadas, m.ganadas, m.racha) == (1, 1, 1));
        let ganadas: Vec<_> = ganadas.map(|(modo, _)| modo.clave).collect();
        assert_eq!(ganadas, [MODOS[modo(e.partida.reglas)].clave]);
        // Desde el letrero del final se empieza otra.
        pulsar(&mut e, Orden::Nueva);
        assert!(!e.partida.ganada() && e.fiesta.is_none());
    }
}

#[test]
fn las_dos_fiestas_se_acaban() {
    for (cual, mut e) in [(0, escena(1)), (1, escena(1)), (0, spider(1)), (1, spider(4))] {
        hasta_tenerla(&mut e);
        e.orden(Orden::Completar);
        while e.fiesta.is_none() {
            e.avanza(1.0 / 60.0);
        }
        e.cual_fiesta = cual;
        reposar(&mut e);
        // Al final no queda ninguna carta a la vista.
        for i in 0..e.fichas.len() {
            let p = e.pose(i, e.planea(i, 16.0));
            let fuera = p.x < -e.m.ancho * e.u || p.x > e.tam.0 || p.y > e.tam.1 || p.y < -e.m.alto * e.u;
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
    for mut e in todas() {
        e.jugar(Jugada::Robar);
        e.orden(Orden::Resolver);
        // Aún no sabe cómo: espera al vigía.
        assert!(e.sola() || e.piloto_espera);
        vigilar(&mut e);
        if let Some(Salida::Dudosa) = e.salida() {
            // Con cuatro palos puede no verlo claro: ofrece volver a donde sí.
            assert_eq!(e.partida.reglas, Reglas::Spider { palos: 4 });
            pulsar(&mut e, Orden::Volver(1));
            e.orden(Orden::Resolver);
        }
        assert!(e.sola());
        for _ in 0..12_000 {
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
        let sitios = e.partida.mesa().sitios();
        let puede =
            { sitios }.filter_map(|de| Some((de, *e.pila(de).last()?))).find(|(de, _)| e.mejor_sitio(*de, 1).is_some());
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
    assert_eq!((otra.partida.jugadas(), modo(otra.partida.reglas)), (20, 1));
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
            let sitios = || e.partida.mesa().sitios();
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
            if e.salida() == Some(&Salida::No) {
                let Some((_, Orden::Volver(n))) = e.aviso.as_ref().and_then(|a| a.boton) else {
                    panic!("no dice adónde volver")
                };
                let antes = e.partida.jugadas();
                e.orden(Orden::Volver(n));
                assert_eq!(e.partida.jugadas(), antes - n);
                assert!(matches!(e.salida(), Some(Salida::Si(_))), "ha vuelto a un sitio que tampoco vale");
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
    for mut e in todas() {
        let spider = e.juego() == Juego::Spider;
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
        let trozos = if spider {
            [" sobre ", "destapas una carta", "Reparte", "completas la escalera"]
        } else {
            [" sobre ", "destapas una carta", " a su base", "oba "]
        };
        for trozo in trozos {
            assert!(vistas.iter().any(|t| t.contains(trozo)), "ninguna pista dice «{trozo}»");
        }
        let con_palo = vistas.iter().any(|t| [" de picas", " de corazones"].iter().any(|p| t.contains(p)));
        assert_eq!(con_palo, e.partida.reglas != Reglas::Spider { palos: 1 });
    }
    // Sin saber si hay salida también se propone algo que se pueda hacer.
    for mut e in todas() {
        for _ in 0..30 {
            *e.camino.last_mut().unwrap() = Some(Salida::Dudosa);
            e.orden(Orden::Pista);
            let Some(pista) = &e.pista else {
                assert!(!e.partida.vale(Jugada::Robar), "algo se podía hacer");
                break;
            };
            let jugada = pista.jugada;
            assert!(e.partida.vale(jugada));
            e.jugar(jugada);
        }
        assert!(e.partida.jugadas() > 8, "se ha parado muy pronto");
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
    assert_eq!((e.capa_abierta, modo(e.partida.reglas)), (true, 1), "sin empezar, se reparte otra vez");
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
    for mut e in [escena(1), spider(2)] {
        let hoy = marcas::hoy();
        e.orden(Orden::Panel(Panel::Dias));
        pulsar(&mut e, Orden::Dia(hoy));
        assert_eq!((e.dia, e.capa_abierta), (Some(hoy), false));
        e.orden(Orden::Dia(hoy + 1));
        assert_eq!(e.dia, Some(hoy), "la de mañana aún no se puede");
        hasta_tenerla(&mut e);
        e.orden(Orden::Completar);
        reposar(&mut e);
        let de_quien = Juego::TODOS.map(|j| e.marcas.dias[j as usize].contains(&hoy));
        assert_eq!(de_quien, Juego::TODOS.map(|j| j == e.juego()));
    }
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

fn caben_todas(e: &Escena) {
    let abajo = e.alto_de_mandos();
    for f in &e.fichas {
        let (derecha, fondo) = (f.a.0 + e.m.ancho * e.u, f.a.1 + e.m.alto * e.u);
        assert!(
            f.a.0 >= 0.0 && f.a.1 >= e.cima && derecha <= e.tam.0 && fondo <= abajo,
            "se sale una carta: {:?}",
            f.a
        );
    }
}

#[test]
fn nada_se_sale_ni_se_pisa() {
    let tamanos = [
        (1180.0, 840.0, 1.0),
        (1770.0, 1260.0, 1.5),
        (640.0, 470.0, 1.0),
        (960.0, 705.0, 1.5),
        (2560.0, 1080.0, 1.0),
        (700.0, 1200.0, 1.5),
    ];
    // Cada tamaño por su lado, que son muchas mesas.
    std::thread::scope(|s| {
        for (w, h, escala) in tamanos {
            s.spawn(move || nada_se_sale_en(w, h, escala));
        }
    });
}

fn nada_se_sale_en(w: f32, h: f32, escala: f32) {
    let avisos = [
        "Desde aquí ya no se puede ganar; hace 23 jugadas sí.",
        "Ya tienes aquí la versión 10.12.34. Se pondrá al cerrar.",
        "No lo tengo claro, pero prueba esto: lleva la reina de corazones y lo que tiene encima sobre el rey de tréboles: destapas una carta",
    ];
    // Como en Windows, con una versión nueva esperando, y lo mismo en un Mac.
    for (mut e, nueva, mac) in [
        (escena(1), false, false),
        (escena(3), true, false),
        (escena(3), true, true),
        (spider(4), false, false),
        (spider(1), true, false),
        (spider(4), true, true),
    ] {
        (e.ventana_propia, e.semaforo, e.actualizable) = (!mac, mac, nueva);
        e.nueva = nueva.then(|| "10.12.34".to_owned());
        e.medir(w, h, escala);
        caben_todas(&e);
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
        e.marcas.de = [(); MODOS.len()].map(|_| marcas::Marca {
            jugadas: 1234,
            ganadas: 1000,
            racha: 128,
            mejor_racha: 500,
            tiempo: Some(3599),
            puntos: Some(23_456),
            movimientos: Some(199),
        });
        e.esperan = Juego::TODOS.to_vec();
        e.numero = "123456789012".into();
        let paneles =
            [Panel::Juegos, Panel::Aspecto, Panel::Marcas, Panel::Dias, Panel::Ayuda, Panel::Acerca, Panel::Numero];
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

#[test]
fn los_miles_llevan_punto() {
    assert_eq!([0, 999, 1000, -52, 1234567].map(miles), ["0", "999", "1.000", "−52", "1.234.567"]);
}

/// Con columnas larguísimas las cartas se aprietan, pero siguen dentro y se puede coger cualquiera.
#[test]
fn las_columnas_largas_caben() {
    let mut mas_larga = 0;
    for semilla in 0..12 {
        let mut e = spider(1);
        e.repartir(semilla * 100);
        let mut azar = Azar::new(semilla);
        for _ in 0..150 {
            // Todo a la misma columna, y a repartir en cuanto se pueda.
            let en_la_primera = |de: usize| (1..=13).map(move |cuantas| (de, cuantas)).rev();
            let jugada = (1..10).flat_map(en_la_primera).map(|(de, cuantas)| Jugada::Mover {
                de: Sitio::Columna(de),
                a: Sitio::Columna(0),
                cuantas,
            });
            let jugada = jugada.chain([Jugada::Robar]).find(|j| e.partida.vale(*j));
            let Some(jugada) = jugada else { break };
            e.jugar(jugada);
            let columna = &e.partida.mesa().columnas[0];
            mas_larga = mas_larga.max(columna.tapadas.len() + columna.vistas.len());
            for (w, h) in [(1180.0, 840.0), (640.0, 470.0), (700.0, 1200.0)] {
                e.medir(w, h, 1.0);
                caben_todas(&e);
                for c in &e.partida.mesa().columnas[azar.hasta(10)].vistas {
                    let (_, cogidas) = e.senalada(centro(&e, *c)).expect("ahí hay una carta");
                    assert_eq!(cogidas[0], *c, "no se puede señalar con {} cartas", e.partida.jugadas());
                }
            }
        }
    }
    assert!(mas_larga > 20, "la más larga, de {mas_larga}");
}

#[test]
fn la_escalera_completa_sube_del_as_al_rey() {
    for palos in [1, 4] {
        let mut e = spider(palos);
        let mut vistas = 0;
        for jugada in camino(&e) {
            let (antes, caen) = (e.puestas(), e.caerian(jugada));
            let bases = e.partida.mesa().bases.iter().filter(|b| !b.is_empty()).count();
            e.sonidos.clear();
            e.jugar(jugada);
            if e.puestas() == antes {
                e.asentar();
                continue;
            }
            vistas += 1;
            // Lo que se acaba de mover pasa primero por su columna.
            let subidas = e.partida.mesa().bases[bases].clone();
            for (c, en) in caen.iter().filter(|(c, _)| subidas.contains(c)) {
                assert_eq!(e.fichas[c.indice()].parada.map(|p| p.0), Some(*en));
            }
            let mut llegadas = Vec::new();
            for _ in 0..240 {
                e.avanza(1.0 / 60.0);
                llegadas.extend(e.sonidos.drain(..).filter_map(|(s, _)| match s {
                    Sonido::Base(valor) => Some(valor),
                    _ => None,
                }));
                if e.fiesta.is_some() {
                    break;
                }
            }
            assert!(llegadas.iter().copied().eq(1..=13), "han llegado así: {llegadas:?}");
            assert!(e.fichas.iter().all(|f| f.parada.is_none() && f.espera <= 0.0));
            assert!(e.fichas.iter().all(|f| f.cara == f.boca_arriba as u8 as f32), "alguna no se ha dado la vuelta");
        }
        assert_eq!(vistas, 8);
        // Y deshacer en plena subida no deja nada a medias.
        let mut e = spider(palos);
        let jugadas = camino(&e);
        for &jugada in &jugadas {
            let antes = e.puestas();
            e.jugar(jugada);
            if e.puestas() > antes {
                break;
            }
        }
        (0..30).for_each(|_| {
            e.avanza(1.0 / 60.0);
        });
        e.orden(Orden::Deshacer);
        reposar(&mut e);
        assert!(e.puestas() == 0 && e.fichas.iter().all(|f| (f.x, f.y) == f.a));
    }
}

#[test]
fn cada_juego_guarda_su_partida() {
    let carpeta = std::env::temp_dir().join(format!("sobremesa-juegos-{}", std::process::id()));
    let guarda = || Carpeta::en(carpeta.clone());
    let mut e = nueva(1, guarda());
    let jugadas = camino(&e);
    jugadas[..12].iter().for_each(|&j| assert!(e.jugar(j)));
    let solitario = e.partida.mesa().clone();
    pulsar(&mut e, Orden::Panel(Panel::Juegos));
    assert_eq!(e.esperan, [], "el que se está jugando aún no se ha guardado");
    pulsar(&mut e, Orden::Juego(Juego::Spider));
    assert_eq!((e.juego(), e.fichas.len(), e.partida.jugadas(), e.capa_abierta), (Juego::Spider, 104, 0, false));
    assert_eq!(e.marcas, Marcas::default(), "cambiar de juego no es perder");
    let jugadas = camino(&e);
    jugadas[..5].iter().for_each(|&j| assert!(e.jugar(j)));
    let spider = e.partida.mesa().clone();
    e.orden(Orden::Panel(Panel::Juegos));
    assert_eq!(e.esperan, [Juego::Solitario]);
    pulsar(&mut e, Orden::Juego(Juego::Solitario));
    assert_eq!((e.partida.mesa(), e.partida.jugadas(), e.fichas.len()), (&solitario, 12, 52));
    e.orden(Orden::Juego(Juego::Spider));
    assert_eq!((e.partida.mesa(), e.partida.jugadas()), (&spider, 5));
    e.guardar();
    // Al volver a abrir sigue en el último, y el otro espera.
    let mut otra = Escena::new(Ajustes::leer(&guarda()), Rc::new(Letras::default()), guarda(), 1);
    assert_eq!((otra.juego(), otra.partida.mesa()), (Juego::Spider, &spider));
    // Dejar la del Spider no toca la del Solitario.
    otra.orden(Orden::Nueva);
    otra.orden(Orden::Nueva);
    assert_eq!((otra.marcas.de[0].jugadas, otra.marcas.de[2].jugadas), (0, 1));
    otra.orden(Orden::Juego(Juego::Solitario));
    assert_eq!(otra.partida.mesa(), &solitario);
    std::fs::remove_dir_all(&carpeta).expect("era solo para esta prueba");
}

/// Quien viene de cuando solo había un juego se entera una vez, y conserva lo suyo.
#[test]
fn el_juego_nuevo_se_anuncia_una_vez() {
    let carpeta = std::env::temp_dir().join(format!("sobremesa-anuncio-{}", std::process::id()));
    let guarda = || Carpeta::en(carpeta.clone());
    let abrir = || Escena::new(Ajustes::leer(&guarda()), Rc::new(Letras::default()), guarda(), 1);
    let anuncio = |e: &Escena| e.aviso.as_ref().and_then(|a| a.boton).map(|b| b.1);
    assert_eq!(anuncio(&abrir()), None, "recién instalado no hay nada que anunciar");
    guarda().escribir("ajustes.txt", "robar = 3\npuntos = normal\nmesa = Mármol\n");
    guarda().escribir("marcas.txt", "robar 3 = 9 4 1 2 100 50 90\ndías = 2461000\n");
    let mut e = abrir();
    assert_eq!((anuncio(&e), modo(e.partida.reglas)), (Some(Orden::Juego(Juego::Spider)), 1));
    assert_eq!((e.marcas.de[1].jugadas, e.marcas.dias[0].len(), e.marcas.dias[1].len()), (9, 1, 0));
    e.actualizada("0.4.0");
    assert!(anuncio(&e).is_some(), "lo de la versión no tapa el anuncio");
    pulsar(&mut e, Orden::Juego(Juego::Spider));
    assert_eq!(e.juego(), Juego::Spider);
    assert_eq!(anuncio(&abrir()), None);
    std::fs::remove_dir_all(&carpeta).expect("era solo para esta prueba");
}

#[test]
fn el_spider_dice_por_que_no_se_puede() {
    let mut e = spider(1);
    let dice = |e: &Escena, trozo: &str| e.aviso.as_ref().is_some_and(|a| a.texto.contains(trozo));
    let mut vacia = false;
    for jugada in camino(&e) {
        // Las que no van seguidas tiemblan, y la primera vez se explica.
        let suelta = (0..10).find_map(|i| {
            let v = &e.partida.mesa().columnas[i].vistas;
            (v.len() > 1 && e.partida.coger(Sitio::Columna(i), v.len()).is_none()).then(|| v[0])
        });
        if let (Some(c), false) = (suelta, e.explicado) {
            let en = centro(&e, c);
            e.mueve(en.0, en.1);
            assert!(!e.mano());
            e.aprieta();
            e.suelta();
            assert!(e.arrastre.is_none() && e.fichas[c.indice()].tiembla > 0.0 && dice(&e, "seguidas"));
        }
        let mesa = e.partida.mesa();
        if !vacia && !mesa.mazo.is_empty() && mesa.columnas.iter().any(|c| c.vistas.is_empty()) {
            vacia = true;
            let (hechas, en) = (e.partida.jugadas(), e.sitio_mazo(mesa.mazo.len() - 1));
            e.mueve(en.0 + 9.0, en.1 + 9.0);
            e.aprieta();
            assert!(e.partida.jugadas() == hechas && dice(&e, "columna vacía"));
        }
        e.jugar(jugada);
    }
    assert!(e.explicado && vacia && e.partida.ganada());
}

#[test]
fn los_palos_se_eligen_en_el_menu() {
    let mut e = spider(1);
    pulsar(&mut e, Orden::Menu(1));
    pulsar(&mut e, Orden::Palos(4));
    assert_eq!(
        (e.capa_abierta, e.partida.reglas),
        (true, Reglas::Spider { palos: 4 }),
        "sin empezar, se reparte otra vez"
    );
    let jugada = camino(&e)[0];
    e.jugar(jugada);
    e.orden(Orden::Palos(2));
    assert_eq!(e.partida.reglas, Reglas::Spider { palos: 4 }, "la empezada sigue como estaba");
    // Repetirla son las mismas cartas, aunque se hayan elegido otros palos.
    let numero = e.partida.numero;
    e.orden(Orden::Repetir);
    e.orden(Orden::Repetir);
    assert_eq!((e.partida.numero, e.partida.reglas, e.partida.jugadas()), (numero, Reglas::Spider { palos: 4 }, 0));
    assert!(matches!(e.salida(), Some(Salida::Si(_))), "ya se sabía cómo ganarla");
    e.orden(Orden::Nueva);
    assert_eq!(e.partida.reglas, Reglas::Spider { palos: 2 });
}
