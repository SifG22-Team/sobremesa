use super::*;
use crate::arte::{es_ficha, Peso};
use crate::bazas::{self, MesaDeBazas};
use crate::cuadro::{Caja, Clase, Cosa, Texto};
use crate::interfaz::{miles, Tecla};
use crate::juego::MODOS;
use crate::mahjong::MesaDeMahjong;
use crate::mesa_tintero::MesaDeTintero;
use nucleo::baraja::Palo;
use nucleo::bazas::{Accion, Fase};
use nucleo::mahjong::Forma;
use nucleo::tintero;
use std::time::{Duration, Instant};

#[path = "pruebas_tableros.rs"]
mod tableros;

#[path = "pruebas_mono.rs"]
mod mono;

#[path = "pruebas_repaso.rs"]
mod repaso;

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

fn blanca() -> Escena {
    let ajustes = Ajustes { juego: Juego::CartaBlanca, ..Ajustes::default() };
    let mut e = Escena::new(ajustes, Rc::new(Letras::default()), Carpeta::default(), 1);
    e.asentar();
    e
}

fn minas_en(nivel: Nivel, carpeta: Carpeta) -> Escena {
    let ajustes = Ajustes { juego: Juego::Buscaminas, nivel, ..Ajustes::default() };
    let mut e = Escena::new(ajustes, Rc::new(Letras::default()), carpeta, 1);
    e.asentar();
    e
}

fn minas(nivel: Nivel) -> Escena {
    minas_en(nivel, Carpeta::default())
}

/// Una mesa de cada modo de los de cartas.
fn todas() -> [Escena; 6] {
    [escena(1), escena(3), spider(1), spider(2), spider(4), blanca()]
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
            // Las que suben al hacer clic en la casilla de otra también valen, pero aquí se arrastra todo.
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
                    assert!(e.fichas.len() == 52 || e.juego() == Juego::Spider);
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
    for (cual, mut e) in [(0, escena(1)), (1, escena(1)), (0, spider(1)), (1, spider(4)), (0, blanca()), (1, blanca())]
    {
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
        // Una cualquiera, que no tiene por qué ser la buena.
        let primera = if e.juego() == Juego::CartaBlanca { camino(&e)[0] } else { Jugada::Robar };
        assert!(e.jugar(primera));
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
        let juego = e.juego();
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
        let trozos = match juego {
            Juego::Spider => [" sobre ", "destapas una carta", "Reparte", "completas la escalera"],
            Juego::CartaBlanca => [" sobre ", "columna vacía", " a su base", "en una casilla libre"],
            _ => [" sobre ", "destapas una carta", " a su base", "oba "],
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
                if e.juego() == Juego::CartaBlanca {
                    assert!(e.partida.mesa().celdas.iter().all(|c| !c.is_empty()), "quedaba una casilla libre");
                }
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
    for mut e in [escena(1), spider(2), blanca()] {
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
    // Con un menú desplegado, pulsar en la barra lo cierra; con un panel, la ventana se sigue moviendo.
    e.orden(Orden::Menu(0));
    assert_eq!(barra(&e, junto), Toca::Juego);
    e.orden(Orden::Panel(Panel::Ayuda));
    assert_eq!(barra(&e, junto), Toca::Barra);
    e.orden(Orden::Cerrar);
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
    // Lo que llevan pintado las fichas del Mahjong va encima de otras fichas: no es un letrero.
    let de_ficha = |t: &Texto| {
        // Y los adornos de las esquinas son eso, adornos.
        t.color[..3] == e.ajustes.fichas.marca()
            || t.peso == Peso::Dibujo && (es_ficha(&t.texto) || t.texto.starts_with("esquina"))
    };
    let de = |cosa: &Cosa| match cosa {
        Cosa::Texto(t) if de_ficha(t) => None,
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
            // Uno justo debajo de sí mismo es su sombra.
            if ta == tb && (a.x - b.x).abs() < a.h * 0.25 && (a.y - b.y).abs() < a.h * 0.25 {
                continue;
            }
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
        (blanca(), true, false),
        (blanca(), false, true),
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
        las_capas_caben(&mut e);
        // El letrero del final, con todo lo que puede llegar a decir.
        hasta_tenerla(&mut e);
        e.orden(Orden::Completar);
        while e.fiesta.is_none() {
            e.avanza(1.0 / 60.0);
        }
        let lineas = ["Tu mejor tiempo", "12 días seguidos con la partida del día", "128 ganadas seguidas"];
        let lineas = lineas.map(str::to_owned).to_vec();
        e.resumen = Some(Resumen { titulo: "Partida ganada", lineas, perdida: false });
        e.fiesta = Some(8.0);
        no_se_pisan("el final", &e, true);
    }
    for (nivel, nueva, mac) in Nivel::TODOS.into_iter().flat_map(|n| [(n, true, false), (n, false, true)]) {
        let mut e = minas(nivel);
        (e.ventana_propia, e.semaforo, e.actualizable) = (!mac, mac, nueva);
        e.nueva = nueva.then(|| "10.12.34".to_owned());
        e.medir(w, h, escala);
        no_se_pisan("el tablero cerrado", &e, false);
        let (ancho, alto, _) = nivel.medidas();
        e.abrir_casilla(alto / 2 * ancho + ancho / 2);
        e.asentar();
        // El tablero cabe entero entre la barra y los mandos.
        let t = e.minas.as_ref().expect("hay tablero");
        let r = e.rejilla(t);
        let (a, b) = (r.caja(0).crece(r.lado * 0.2), r.caja(t.campo.len() - 1).crece(r.lado * 0.2));
        assert!(a.x >= 0.0 && a.y >= e.cima && b.x + b.w <= w && b.y + b.h <= e.alto_de_mandos(), "{w}×{h} {nivel:?}");
        assert!(r.lado >= 14.0 * escala, "a {w}×{h} las casillas miden {}", r.lado);
        no_se_pisan("el tablero", &e, false);
        e.orden(Orden::Pista);
        (0..20).for_each(|_| {
            e.avanza(1.0 / 60.0);
        });
        no_se_pisan("la pista", &e, true);
        e.aviso = None;
        las_capas_caben(&mut e);
        let lineas = vec!["Te quedaban 381 casillas por abrir".to_owned()];
        e.resumen = Some(Resumen { titulo: "Era una mina", lineas, perdida: true });
        e.fiesta = Some(3.0);
        no_se_pisan("el final del tablero", &e, true);
    }
    // Corazones y Picas: pasando cartas, pidiendo, jugando, con las cuentas y con una pista.
    for (juego, listos) in [(Juego::Corazones, false), (Juego::Picas, true)] {
        let mut e = de_bazas(juego, listos, Carpeta::default());
        (e.ventana_propia, e.semaforo) = (listos, !listos);
        e.medir(w, h, escala);
        let mut cuentas = 0;
        for paso in 0..120 {
            esperar(&mut e);
            if e.fiesta.is_some() {
                break;
            }
            e.asentar();
            let v = e.ventana();
            for c in mesa(&e).cajas(&v) {
                let dentro = c.x >= 0.0 && c.x + c.w <= w && c.y + c.h > e.cima && c.y + c.h <= v.abajo;
                assert!(dentro, "a {w}×{h} se sale una carta: {c:?}");
            }
            if paso < 16 || paso % 9 == 0 || mesa(&e).b.turno().is_none() {
                no_se_pisan("la mesa de bazas", &e, false);
                no_se_pisan("lo que se pide", &e, true);
            }
            let Some(accion) = mesa(&e).b.pensar(1) else {
                cuentas += 1;
                e.orden(Orden::Toca(bazas::OTRA_MANO));
                continue;
            };
            if paso % 11 == 3 {
                e.orden(Orden::Pista);
                (0..20).for_each(|_| {
                    e.avanza(1.0 / 60.0);
                });
                // Solo el letrero: lo que se pide ya se ha mirado.
                let texto = e.aviso.as_ref().expect("hay pista").texto.clone();
                e.aviso =
                    Some(crate::escena::Aviso { texto, boton: Some(("Hazla", Orden::Hazla)), queda: 5.0, lleva: 1.0 });
                if mesa(&e).b.fase() == Fase::Juego {
                    no_se_pisan("la pista de bazas", &e, true);
                }
                e.aviso = None;
            }
            con_el_raton(&mut e, accion);
        }
        assert!(cuentas > 1, "{cuentas}");
        las_capas_caben(&mut e);
        let lineas = ["Tú 35  ·  Nora 67  ·  Hugo 101  ·  Vera 109", "Tu mejor tiempo", "128 ganadas seguidas"];
        let lineas = lineas.map(str::to_owned).to_vec();
        e.resumen = Some(Resumen { titulo: "Partida perdida", lineas, perdida: true });
        e.fiesta = Some(8.0);
        no_se_pisan("el final de las bazas", &e, true);
    }
    // El Mahjong, con sus seis torres, una pista y sin parejas libres.
    for forma in Forma::TODAS {
        let mut e = de_mahjong(forma, Carpeta::default());
        (e.ventana_propia, e.semaforo) = (forma == Forma::Barco, forma == Forma::Dragon);
        e.medir(w, h, escala);
        e.asentar();
        let v = e.ventana();
        for c in torre(&e).cajas(&v) {
            let dentro = c.x >= 0.0 && c.x + c.w <= w && c.y >= v.cima && c.y + c.h <= v.abajo;
            assert!(dentro, "a {w}×{h} se sale una ficha: {c:?}");
        }
        no_se_pisan("el Mahjong", &e, false);
        e.orden(Orden::Pista);
        e.aviso.as_mut().expect("hay pista").lleva = 1.0;
        no_se_pisan("la pista del Mahjong", &e, true);
        e.aviso = None;
        las_capas_caben(&mut e);
        e.orden(Orden::Cerrar);
        atascar(&mut e);
        e.asentar();
        no_se_pisan("sin parejas", &e, true);
    }
    tableros::los_tableros_caben(w, h, escala);
    // La guía, paso a paso.
    for juego in Juego::TODOS {
        use crate::guia::Guiado;
        let mut e = escena(1);
        (e.ventana_propia, e.semaforo) = (true, false);
        e.medir(w, h, escala);
        e.orden(Orden::Guia(Guiado::Empieza(juego)));
        for _ in 0..120 {
            e.asentar();
            e.mover_guia(1.0);
            no_se_pisan(&format!("la guía de {juego:?}"), &e, false);
            caben_todas(&e);
            if !e.sigue_la_guia() {
                break;
            }
            if juego.en_tres() && e.guia.as_ref().is_some_and(|g| !g.espera_el_boton() && !g.sabe()) {
                tableros::esperar_turno(&mut e);
            }
        }
        assert!(e.guia.as_ref().unwrap().sabe());
        las_capas_caben(&mut e);
    }
    // El menú de juegos, recién instalado y con de todo.
    for (nueva, mac) in [(true, false), (false, true)] {
        let mut e = en_el_inicio(Carpeta::default());
        (e.ventana_propia, e.semaforo, e.actualizable) = (!mac, mac, nueva);
        e.nueva = nueva.then(|| "10.12.34".to_owned());
        e.medir(w, h, escala);
        e.asentar();
        no_se_pisan("el menú de juegos", &e, false);
        las_capas_caben(&mut e);
        e.inicio.llenar();
        no_se_pisan("el menú de juegos lleno", &e, false);
    }
}

/// Los menús y los paneles, con las marcas más largas que puede haber.
fn las_capas_caben(e: &mut Escena) {
    e.marcas.de = [(); MODOS.len()].map(|_| marcas::Marca {
        jugadas: 1234,
        ganadas: 1000,
        racha: 128,
        mejor_racha: 500,
        tiempo: Some(3599),
        puntos: Some(23_456),
        movimientos: Some(199),
    });
    e.numero = "123456789012".into();
    let paneles = [Panel::Acerca, Panel::Aspecto, Panel::Marcas, Panel::Dias, Panel::Ayuda, Panel::Numero];
    let propio = match e.juego() {
        Juego::Mahjong => Some(Panel::Torres),
        Juego::Buscaminas => Some(Panel::Medidas),
        juego if juego.en_tres() => Some(Panel::Rival),
        _ => None,
    };
    let paneles: Vec<Panel> = paneles.into_iter().chain(propio).collect();
    // Desde el menú de juegos solo se llega al primero.
    let paneles = if e.en_inicio || e.con_guia() { &paneles[..1] } else { &paneles[..] };
    for capa in (0..3).map(Capa::Menu).chain(paneles.iter().copied().map(Capa::Panel)) {
        (e.capa, e.capa_abierta, e.apertura) = (Some(capa), true, 1.0);
        no_se_pisan(&format!("{capa:?}"), e, true);
    }
    (e.capa, e.capa_abierta, e.apertura) = (None, false, 0.0);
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
    al_inicio(&mut e);
    pulsar(&mut e, Orden::Juego(Juego::Spider));
    assert_eq!((e.juego(), e.fichas.len(), e.partida.jugadas(), e.capa_abierta), (Juego::Spider, 104, 0, false));
    assert_eq!(e.marcas, Marcas::default(), "cambiar de juego no es perder");
    let jugadas = camino(&e);
    jugadas[..5].iter().for_each(|&j| assert!(e.jugar(j)));
    let spider = e.partida.mesa().clone();
    al_inicio(&mut e);
    pulsar(&mut e, Orden::Juego(Juego::Solitario));
    assert_eq!((e.partida.mesa(), e.partida.jugadas(), e.fichas.len()), (&solitario, 12, 52));
    reposar(&mut e);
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

/// Quien viene de cuando solo había dos juegos conserva lo suyo.
#[test]
fn lo_de_antes_se_conserva() {
    let carpeta = std::env::temp_dir().join(format!("sobremesa-antes-{}", std::process::id()));
    let guarda = || Carpeta::en(carpeta.clone());
    guarda().escribir("ajustes.txt", "robar = 3\npuntos = normal\nmesa = Mármol\n");
    guarda().escribir("marcas.txt", "robar 3 = 9 4 1 2 100 50 90\ndías = 2461000\n");
    let e = Escena::new(Ajustes::leer(&guarda()), Rc::new(Letras::default()), guarda(), 1);
    assert_eq!((e.modo(), e.ajustes.mesa()), (1, Mesa::Marmol));
    assert_eq!((e.marcas.de[1].jugadas, e.marcas.dias[0].len(), e.marcas.dias[1].len()), (9, 1, 0));
    assert!(e.ajustes.esta(Interruptor::Inicio), "el menú del principio sale si no se dice otra cosa");
    std::fs::remove_dir_all(&carpeta).expect("era solo para esta prueba");
}

fn en_el_inicio(carpeta: Carpeta) -> Escena {
    let mut e = Escena::en_el_inicio(Ajustes::leer(&carpeta), Rc::new(Letras::default()), carpeta, 1);
    e.asentar();
    e
}

/// Vuelve al menú de juegos y espera a que se vea.
fn al_inicio(e: &mut Escena) {
    // Si acaba de entrar en una mesa, hasta que no se ve entera no se puede salir.
    (0..30).for_each(|_| {
        e.avanza(1.0 / 60.0);
    });
    e.orden(Orden::Inicio);
    assert!(e.en_inicio && e.de_paso());
    reposar(e);
    assert!(e.se_ve_el_inicio() && !e.de_paso());
}

#[test]
fn se_empieza_por_el_menu_de_juegos() {
    let carpeta = std::env::temp_dir().join(format!("sobremesa-inicio-{}", std::process::id()));
    let guarda = || Carpeta::en(carpeta.clone());
    let mut e = nueva(1, guarda());
    camino(&e)[..9].iter().for_each(|&j| assert!(e.jugar(j)));
    (0..75).for_each(|_| e.partida.tic());
    e.guardar();
    let solitario = e.partida.mesa().clone();

    // Abrir en el menú y cerrar sin jugar no toca lo que había a medias.
    let mut e = en_el_inicio(guarda());
    assert!(e.en_inicio && e.sin_cargar);
    for orden in [Orden::Nueva, Orden::Repetir, Orden::Deshacer, Orden::Pista, Orden::Mazo, Orden::Todo] {
        e.orden(orden);
    }
    e.guardar();
    assert_eq!(e.marcas, Marcas::default());
    let escrito = textos(&e, false).into_iter().map(|t| t.1).collect::<Vec<_>>();
    assert!(escrito.iter().any(|t| t == "A medias  ·  1:15"), "{escrito:?}");
    for juego in Juego::TODOS {
        assert!(escrito.iter().any(|t| t == juego.nombre()), "falta {juego:?}");
    }

    // Con el ratón se sienta uno a la mesa y todo sigue donde estaba.
    pulsar(&mut e, Orden::Juego(Juego::Solitario));
    assert!(e.de_paso() && !e.en_inicio);
    e.orden(Orden::Nueva);
    reposar(&mut e);
    assert_eq!(e.partida.mesa(), &solitario, "mientras entra no se toca nada");
    assert!((75..80).contains(&e.partida.segundos()), "el tiempo también sigue");
    // Y con las flechas o los números, a cualquier otra.
    for (i, juego) in Juego::TODOS.into_iter().enumerate() {
        al_inicio(&mut e);
        if i % 2 == 0 && i < 10 {
            assert!(e.teclea(Tecla::Cifra((b'0' + (i as u8 + 1) % 10) as char)));
        } else {
            e.teclea(Tecla::Derecha);
            (0..i).for_each(|_| assert!(e.teclea(Tecla::Derecha)));
            (0..9).for_each(|_| assert!(e.teclea(Tecla::Derecha)));
            (0..Juego::TODOS.len() - 1 - i).for_each(|_| assert!(e.teclea(Tecla::Izquierda)));
            assert!(e.teclea(Tecla::Entrar));
        }
        reposar(&mut e);
        assert_eq!(
            (e.juego(), e.con_tablero(), e.con_columnas(), e.fichas.is_empty()),
            (juego, juego == Juego::Buscaminas, e.ajustes.reglas().is_some(), !e.con_columnas())
        );
        // En el Mahjong, lo primero es elegir la torre, y en los de tablero, el rival.
        assert_eq!(e.capa_abierta, juego == Juego::Mahjong || juego.en_tres());
        e.orden(Orden::Cerrar);
        assert!(!e.teclea(Tecla::Derecha), "jugando, las flechas no son del menú");
    }
    // El reloj no corre en el menú.
    e.orden(Orden::Juego(Juego::Solitario));
    reposar(&mut e);
    e.orden(Orden::Inicio);
    let antes = e.partida.segundos();
    (0..300).for_each(|_| {
        e.avanza(1.0 / 60.0);
    });
    assert_eq!((e.partida.segundos(), e.pregunta().is_none()), (antes, true));
    std::fs::remove_dir_all(&carpeta).expect("era solo para esta prueba");
}

#[test]
fn la_carta_blanca_usa_las_casillas() {
    let mut e = blanca();
    let arriba = |e: &Escena, i: usize| e.partida.mesa().columnas[i].vistas.last().copied();
    // Un clic en una carta que no va a ningún lado la deja en una casilla; otro clic no la cambia de casilla.
    *e.camino.last_mut().unwrap() = Some(Salida::Dudosa);
    let suelta = (0..8).find(|&i| {
        let carta = arriba(&e, i).expect("están llenas");
        carta.valor() > 1 && (0..8).all(|j| j == i || !carta.apoya_en(arriba(&e, j).expect("están llenas")))
    });
    let i = suelta.expect("alguna no va sobre ninguna");
    let carta = arriba(&e, i).expect("están llenas");
    let en = centro(&e, carta);
    e.mueve(en.0, en.1);
    e.aprieta();
    e.suelta();
    assert_eq!(e.partida.mesa().celdas[0], [carta]);
    reposar(&mut e);
    let hechas = e.partida.jugadas();
    let en = centro(&e, carta);
    assert!(en.0 < e.tam.0 / 2.0 && en.1 < e.tam.1 / 3.0, "las casillas están arriba a la izquierda");
    e.clic = None;
    *e.camino.last_mut().unwrap() = Some(Salida::Dudosa);
    e.mueve(en.0, en.1);
    e.aprieta();
    e.suelta();
    assert_eq!(e.partida.jugadas(), hechas);

    // Con las casillas llenas no cabe una escalera entera, y se dice cuántas sí.
    let mut vista = false;
    for semilla in 0..40 {
        let mut e = blanca();
        e.repartir(semilla);
        e.asentar();
        for jugada in camino(&e) {
            e.jugar(jugada);
            e.asentar();
            let mesa = e.partida.mesa().clone();
            let larga = (0..8).find_map(|de| {
                let v = &mesa.columnas[de].vistas;
                let tira =
                    (2..=v.len().min(13)).take_while(|n| e.partida.coger(Sitio::Columna(de), *n).is_some()).last()?;
                let a = (0..8).find(|&a| {
                    let debajo = mesa.columnas[a].vistas.last();
                    a != de && debajo.is_some_and(|c| v[v.len() - tira].apoya_en(*c)) && e.partida.de_una_vez(a) < tira
                })?;
                Some((v[v.len() - tira], a))
            });
            let Some((carta, a)) = larga else { continue };
            let (desde, hasta) = (centro(&e, carta), centro(&e, *mesa.columnas[a].vistas.last().unwrap()));
            (e.aviso, e.clic) = (None, None);
            e.mueve(desde.0, desde.1);
            e.aprieta();
            e.mueve(hasta.0 + 3.0, hasta.1 + 4.0);
            e.avanza(1.0 / 60.0);
            e.suelta();
            let texto = e.aviso.as_ref().map(|a| a.texto.clone()).unwrap_or_default();
            assert!(texto.contains("una carta cada vez") || texto.contains("solo caben"), "«{texto}»");
            vista = true;
            break;
        }
    }
    assert!(vista, "ninguna llega a tener una escalera que no quepa");
}

/// Una mesa de Corazones o de Picas, recién repartida.
fn de_bazas(juego: Juego, listos: bool, carpeta: Carpeta) -> Escena {
    let ajustes = Ajustes { juego, listos, ..Ajustes::default() };
    let mut e = Escena::new(ajustes, Rc::new(Letras::default()), carpeta, 21);
    e.asentar();
    e
}

fn mesa(e: &Escena) -> &MesaDeBazas {
    e.otro.as_ref().and_then(|o| o.de_bazas()).expect("se juega a las bazas")
}

/// Deja que jueguen los demás hasta que haya que hacer algo.
fn esperar(e: &mut Escena) {
    for _ in 0..3000 {
        if mesa(e).espera_al_jugador() || e.fiesta.is_some() {
            return;
        }
        e.avanza(1.0 / 60.0);
    }
    panic!("no le toca nunca al jugador: {:?}", mesa(e).b.fase());
}

fn clic_en_carta(e: &mut Escena, c: Carta) {
    let (x, y) = mesa(e).punto(c, &e.ventana());
    e.mueve(x, y);
    e.aprieta();
    e.suelta();
}

/// Hace esa jugada con el ratón.
fn con_el_raton(e: &mut Escena, accion: Accion) {
    match accion {
        Accion::Pasar(tres) => {
            for c in tres {
                clic_en_carta(e, c);
            }
            pulsar(e, Orden::Toca(bazas::PASAR));
        }
        Accion::Apostar(n) => pulsar(e, Orden::Toca(bazas::APUESTAS + n)),
        Accion::Jugar(c) => clic_en_carta(e, c),
        Accion::OtraMano => pulsar(e, Orden::Toca(bazas::OTRA_MANO)),
    }
}

fn torre(e: &Escena) -> &MesaDeMahjong {
    e.otro.as_ref().and_then(|o| o.de_mahjong()).expect("se juega al Mahjong")
}

fn clic_en_ficha(e: &mut Escena, i: usize) {
    let (x, y) = torre(e).punto(i, &e.ventana());
    e.mueve(x, y);
    e.aprieta();
    e.suelta();
}

/// Hace con el ratón lo que pide la guía.
fn obedecer(e: &mut Escena) {
    if e.juego() == Juego::Mahjong {
        // La pareja encendida o, sin guía, la que se aconseja.
        let m = torre(e);
        let (a, b) = m.encendidas().unwrap_or_else(|| m.m.consejos()[0].0);
        clic_en_ficha(e, a);
        clic_en_ficha(e, b);
        return;
    }
    if e.juego().en_tres() {
        return tableros::obedecer_en_tablero(e);
    }
    if e.juego() == Juego::Tintero {
        return dibujar(e);
    }
    if e.otro.is_some() {
        esperar(e);
        let (accion, _) = mesa(e).b.consejo(bazas::CONSEJO).expect("le toca al jugador");
        con_el_raton(e, accion);
        return;
    }
    let g = e.guia.as_ref().expect("hay guía");
    if let Some((casillas, minas)) = g.casillas() {
        casilla(e, casillas[0]);
        if minas {
            return e.orden(Orden::Todo);
        }
        e.aprieta();
        return e.suelta();
    }
    match g.jugada().expect("pide una jugada") {
        Jugada::Robar => {
            let (x, y) = e.sitio_mazo(e.partida.mesa().mazo.len().saturating_sub(1));
            e.mueve(x + 20.0, y + 20.0);
            e.aprieta();
            e.suelta();
        }
        Jugada::Mover { de, a, cuantas } => {
            let pila = e.pila(de);
            let desde = centro(e, pila[pila.len() - cuantas]);
            let hueco = e.sitio_hueco(a);
            let en = e.pila(a).last().map_or((hueco.0 + 2.0 * e.u, hueco.1 + 0.5 * e.u), |c| centro(e, *c));
            e.mueve(desde.0, desde.1);
            e.aprieta();
            e.mueve(en.0 + 3.0, en.1 + 4.0);
            e.avanza(1.0 / 60.0);
            e.suelta();
        }
    }
    e.clic = None;
}

#[test]
fn la_guia_ensena_cada_juego() {
    // De uno en uno, para no acaparar el ordenador. Con `GUIA_JUEGO` se prueba solo ese.
    let solo = std::env::var("GUIA_JUEGO").ok().and_then(|n| n.parse::<usize>().ok());
    for juego in Juego::TODOS.into_iter().filter(|j| solo.is_none_or(|n| n == *j as usize)) {
        let empieza = Instant::now();
        se_aprende(juego);
        println!("{juego:?}: aprendido en {:.1} s", empieza.elapsed().as_secs_f32());
    }
}

fn se_aprende(juego: Juego) {
    use crate::guia::{temario, Guiado};
    let carpeta = std::env::temp_dir().join(format!("sobremesa-guia-{}-{}", juego as usize, std::process::id()));
    let guarda = || Carpeta::en(carpeta.clone());
    // Una partida a medias, que la guía no debe tocar.
    let ajustes = Ajustes { juego, ..Ajustes::default() };
    let mut e = Escena::new(ajustes, Rc::new(Letras::default()), guarda(), 1);
    e.asentar();
    match juego {
        Juego::Buscaminas => e.abrir_casilla(30),
        _ if e.otro.is_some() => obedecer(&mut e),
        _ => camino(&e)[..3].iter().for_each(|&j| assert!(e.jugar(j))),
    }
    e.guardar();
    let guardado = guarda().leer(juego.archivo());
    assert!(!guardado.is_empty());
    let (numero, hechas) = (e.numero_de_partida(), e.jugadas());

    let mut e = en_el_inicio(guarda());
    pulsar(&mut e, Orden::Guia(Guiado::Empieza(juego)));
    assert!(e.con_guia() && e.de_paso());
    e.asentar();
    let mut textos = Vec::new();
    let mut jugadas = 0;
    let tope_de_tiempo = Instant::now() + Duration::from_secs(60);
    while !e.guia.as_ref().unwrap().sabe() {
        assert!(Instant::now() < tope_de_tiempo, "{juego:?}: la guía se ha quedado parada en {:?}", textos.last());
        let g = e.guia.as_ref().unwrap();
        if g.mira() {
            // Mientras juegan los demás también se cuenta lo que pasa.
            let (titulo, texto) = g.textos();
            if textos.last() != Some(&(titulo.to_owned() + texto)) {
                println!("{juego:?}: … {titulo} / {texto}");
                textos.push(titulo.to_owned() + texto);
            }
            e.avanza(1.0 / 60.0);
            if juego.en_tres() {
                std::thread::sleep(Duration::from_micros(200));
            }
            continue;
        }
        let (titulo, texto) = g.textos();
        assert!(titulo.len() > 5 && texto.len() > 10 && !texto.contains("  "), "{juego:?}: «{titulo}» «{texto}»");
        assert!(texto.ends_with(['.', '!']), "«{texto}»");
        assert!(!texto.contains(" de el ") && !texto.contains(" a el "), "«{texto}»");
        println!("{juego:?}: {titulo} / {texto}");
        textos.push(titulo.to_owned() + texto);
        if g.espera_el_boton() {
            // Mientras explica, la mesa no se toca.
            let antes = e.partida.mesa().clone();
            e.mueve(e.tam.0 / 2.0, e.tam.1 / 2.0);
            e.aprieta();
            e.suelta();
            assert_eq!(e.partida.mesa(), &antes);
            pulsar(&mut e, Orden::Guia(Guiado::Sigue));
        } else {
            obedecer(&mut e);
            jugadas += 1;
        }
        e.asentar();
        // En el backgammon cada turno son varios pasos.
        let tope = if juego == Juego::Backgammon { 40 } else { 15 };
        assert!(jugadas < tope, "{juego:?}: es demasiado larga");
    }
    let g = e.guia.as_ref().unwrap();
    assert!(temario(juego).iter().all(|i| g.vistas().contains(i)));
    textos.dedup();
    assert!(textos.len() > temario(juego).len());

    // Y si se quiere, sigue hasta ganar.
    pulsar(&mut e, Orden::Guia(Guiado::Acompana));
    for _ in 0..400 {
        if e.acabada() {
            break;
        }
        if e.guia.as_ref().unwrap().mira() {
            if juego.en_tres() {
                tableros::esperar_turno(&mut e);
                continue;
            }
            // Sin esperar a que se recoja cada baza.
            e.orden(Orden::Mazo);
            (0..30).for_each(|_| {
                e.avanza(1.0 / 60.0);
            });
            continue;
        }
        pulsar(&mut e, Orden::Guia(Guiado::Hazla));
        e.asentar();
        if juego.en_tres() {
            tableros::esperar_turno(&mut e);
        }
    }
    let como = e.otro.as_ref().map(|o| (o.estado().1, o.escrita(), e.guia.as_ref().unwrap().textos().0.to_owned()));
    assert!(e.acabada(), "{juego:?}: la guía no llega a ganar: {como:?}");
    for cuadro in 0.. {
        assert!(cuadro < 60 * 60, "{juego:?}: no se celebra");
        if e.fiesta.is_some_and(|t| t >= 3.0) {
            break;
        }
        e.avanza(1.0 / 60.0);
    }
    assert_eq!(e.resumen.as_ref().map(|r| r.titulo), Some("¡Conseguido!"));
    assert_eq!(e.marcas, Marcas::default(), "la guía no cuenta");
    assert_eq!(guarda().leer(juego.archivo()), guardado, "la guía no toca lo que había a medias");
    // Al salir se sigue con lo que había.
    pulsar(&mut e, Orden::Nueva);
    assert!(!e.con_guia() && e.fiesta.is_none());
    assert_eq!((e.numero_de_partida(), e.jugadas()), (numero, hechas));

    // Y yéndose al menú a mitad de la guía, también.
    e.orden(Orden::Guia(Guiado::Empieza(juego)));
    pulsar(&mut e, Orden::Guia(Guiado::Sigue));
    e.orden(Orden::Inicio);
    reposar(&mut e);
    assert!(!e.con_guia());
    pulsar(&mut e, Orden::Juego(juego));
    assert_eq!((e.numero_de_partida(), e.jugadas()), (numero, hechas));
    std::fs::remove_dir_all(&carpeta).expect("era solo para esta prueba");
}

#[test]
fn la_guia_explica_los_errores() {
    use crate::guia::Guiado;
    let mut e = escena(1);
    e.orden(Orden::Guia(Guiado::Empieza(Juego::Solitario)));
    while e.guia.as_ref().unwrap().espera_el_boton() {
        e.orden(Orden::Guia(Guiado::Sigue));
    }
    e.asentar();
    let Some(Jugada::Mover { de, .. }) = e.guia.as_ref().unwrap().jugada() else { panic!("empieza moviendo") };
    // Se prueba a soltar cada carta que no toca encima de cada columna: o no pasa nada o se dice por qué.
    let mut dichos = std::collections::BTreeSet::new();
    let antes = e.partida.mesa().clone();
    for (i, j) in (0..7).flat_map(|i| (0..7).map(move |j| (i, j))).filter(|(i, j)| i != j) {
        if Sitio::Columna(i) == de {
            continue;
        }
        let de_arriba = |i: usize| *antes.columnas[i].vistas.last().unwrap();
        let (desde, hasta) = (centro(&e, de_arriba(i)), centro(&e, de_arriba(j)));
        e.mueve(desde.0, desde.1);
        e.aprieta();
        e.mueve(hasta.0 + 2.0, hasta.1 + 2.0);
        e.avanza(1.0 / 60.0);
        e.suelta();
        e.asentar();
        e.clic = None;
        assert_eq!(e.partida.mesa(), &antes);
        let g = e.guia.as_ref().unwrap();
        assert!(!g.reparo().is_empty(), "no dice nada de poner {:?} sobre {:?}", de_arriba(i), de_arriba(j));
        dichos.insert(g.reparo().to_owned());
    }
    assert!(dichos.len() > 6, "{dichos:?}");
    // Con un clic en la que toca, va sola.
    obedecer(&mut e);
    assert!(e.partida.mesa() != &antes && e.guia.as_ref().unwrap().reparo().is_empty());

    // En el Buscaminas no deja pisar una mina.
    let mut e = minas(Nivel::Experto);
    e.orden(Orden::Guia(Guiado::Empieza(Juego::Buscaminas)));
    assert_eq!(campo(&e).nivel, Nivel::Principiante);
    e.orden(Orden::Guia(Guiado::Sigue));
    e.asentar();
    obedecer(&mut e);
    e.orden(Orden::Guia(Guiado::Sigue));
    e.asentar();
    for i in 0..81 {
        clic_en(&mut e, i);
    }
    assert!(campo(&e).pisada().is_none() && e.guia.as_ref().unwrap().reparo().len() > 10);
}

fn casilla(e: &mut Escena, i: usize) {
    let r = e.rejilla(e.minas.as_ref().expect("hay tablero"));
    let (x, y) = r.caja(i).centro();
    e.mueve(x, y);
    assert_eq!(e.casilla_en((x, y)), Some(i));
}

fn clic_en(e: &mut Escena, i: usize) {
    casilla(e, i);
    e.aprieta();
    e.suelta();
}

fn campo(e: &Escena) -> &Campo {
    &e.minas.as_ref().expect("hay tablero").campo
}

/// Con el ratón y razonando, como lo haría una persona.
#[test]
fn el_buscaminas_se_gana_con_el_raton() {
    std::thread::scope(|s| {
        for nivel in Nivel::TODOS {
            s.spawn(move || se_gana_razonando(nivel));
        }
    });
}

fn se_gana_razonando(nivel: Nivel) {
    let mut e = minas(nivel);
    let (ancho, alto, cuantas) = nivel.medidas();
    clic_en(&mut e, alto / 2 * ancho + ancho / 2);
    let mut alrededor = 0;
    while let Some(d) = campo(&e).deducir() {
        for i in d.casillas {
            if campo(&e).casilla(i) != Casilla::Cerrada {
                continue;
            }
            if d.minas {
                casilla(&mut e, i);
                e.orden(Orden::Todo);
                assert_eq!(campo(&e).casilla(i), Casilla::Bandera);
                continue;
            }
            // Si algún número de al lado ya tiene sus banderas, se abre desde él.
            let listo = campo(&e).vecinas(i).find(|&v| campo(&e).por_abrir(v).contains(&i));
            alrededor += listo.is_some() as u32;
            clic_en(&mut e, listo.unwrap_or(i));
            assert_eq!(campo(&e).casilla(i), Casilla::Abierta);
        }
    }
    assert!(campo(&e).ganado() && alrededor > 3, "{nivel:?}: {alrededor}");
    assert!(e.fiesta.is_none(), "primero pasa la ola de luz");
    reposar(&mut e);
    let r = e.resumen.as_ref().expect("hay letrero");
    assert!(!r.perdida && r.titulo == "Campo limpio" && r.lineas.iter().any(|l| l == "Sin una sola pista"));
    assert!((0..campo(&e).len()).filter(|&i| campo(&e).mina(i)).count() == cuantas);
    let m = &e.marcas.de[modo_de_minas(nivel)];
    assert_eq!((m.jugadas, m.ganadas, m.racha, m.puntos), (1, 1, 1, None));
    pulsar(&mut e, Orden::Nueva);
    assert!(e.fiesta.is_none() && campo(&e).inicio().is_none() && e.marcas.de[modo_de_minas(nivel)].jugadas == 1);
}

#[test]
fn pisar_una_mina_acaba_la_partida() {
    let mut e = minas(Nivel::Intermedio);
    // Antes del primer clic también se puede marcar, y el tiempo no corre.
    casilla(&mut e, 40);
    e.orden(Orden::Todo);
    (0..130).for_each(|_| {
        e.avanza(1.0 / 60.0);
    });
    assert!(campo(&e).casilla(40) == Casilla::Bandera && campo(&e).inicio().is_none() && e.segundos() == 0);
    clic_en(&mut e, 136);
    e.sonidos.clear();
    let mina = (0..256).find(|&i| campo(&e).mina(i)).unwrap();
    // Una bandera protege del clic.
    casilla(&mut e, mina);
    e.orden(Orden::Todo);
    clic_en(&mut e, mina);
    assert!(campo(&e).casilla(mina) == Casilla::Bandera && campo(&e).pisada().is_none());
    e.orden(Orden::Todo);
    // Apretar y soltar en otro sitio no abre nada.
    casilla(&mut e, mina);
    e.aprieta();
    casilla(&mut e, 136);
    e.suelta();
    assert!(campo(&e).pisada().is_none());
    clic_en(&mut e, mina);
    assert_eq!(campo(&e).pisada(), Some(mina));
    let (mut bum, mut chispas) = (0, 0);
    for _ in 0..600 {
        e.avanza(1.0 / 60.0);
        bum += e.sonidos.drain(..).filter(|s| s.0 == Sonido::Bum).count();
        chispas = chispas.max(e.chispas.len());
    }
    assert!(bum == 1 && chispas > 20 && e.resumen.as_ref().is_some_and(|r| r.perdida));
    let m = &e.marcas.de[modo_de_minas(Nivel::Intermedio)];
    assert_eq!((m.jugadas, m.ganadas), (1, 0));
    reposar(&mut e);
    // Repetirla es el mismo tablero, ya abierto por el mismo sitio, y no cuenta otra derrota.
    let minas: Vec<_> = (0..256).filter(|&i| campo(&e).mina(i)).collect();
    pulsar(&mut e, Orden::Repetir);
    assert_eq!((0..256).filter(|&i| campo(&e).mina(i)).collect::<Vec<_>>(), minas);
    assert!(campo(&e).inicio() == Some(136) && campo(&e).pisada().is_none());
    assert_eq!(e.marcas.de[modo_de_minas(Nivel::Intermedio)].jugadas, 1);
}

#[test]
fn las_pistas_del_buscaminas_llevan_a_ganar() {
    let mut e = minas(Nivel::Experto);
    e.orden(Orden::Pista);
    assert!(e.aviso.as_ref().is_some_and(|a| a.boton.is_none()), "sin abrir nada no hay nada que deducir");
    clic_en(&mut e, 255);
    let mut dichas = std::collections::BTreeSet::new();
    while !e.acabada() {
        e.orden(Orden::Pista);
        let aviso = e.aviso.as_ref().expect("siempre hay algo que decir");
        assert!(aviso.texto.contains(": "), "«{}»", aviso.texto);
        dichas.insert(aviso.texto.split(':').next().unwrap().to_owned());
        pulsar(&mut e, Orden::Hazla);
    }
    assert!(campo(&e).ganado() && dichas.len() >= 4, "{dichas:?}");
    assert!(e.pistas > 10);
}

#[test]
fn las_banderas_con_el_boton_izquierdo() {
    let mut e = minas(Nivel::Principiante);
    clic_en(&mut e, 40);
    pulsar(&mut e, Orden::Bandera);
    let cerrada = (0..81).find(|&i| campo(&e).casilla(i) == Casilla::Cerrada).unwrap();
    clic_en(&mut e, cerrada);
    assert_eq!(campo(&e).casilla(cerrada), Casilla::Bandera);
    // Después de la bandera viene la interrogación, si se quiere.
    clic_en(&mut e, cerrada);
    assert_eq!(campo(&e).casilla(cerrada), Casilla::Duda);
    clic_en(&mut e, cerrada);
    assert_eq!(campo(&e).casilla(cerrada), Casilla::Cerrada);
    e.orden(Orden::Interruptor(Interruptor::Dudas));
    (0..2).for_each(|_| clic_en(&mut e, cerrada));
    assert_eq!(campo(&e).casilla(cerrada), Casilla::Cerrada);
    // Sigue puesto en la siguiente, donde el primer clic abre igual.
    (e.empezada, e.por_confirmar) = (false, None);
    e.orden(Orden::Nueva);
    assert!(e.minas.as_ref().unwrap().con_bandera);
    clic_en(&mut e, 0);
    assert!(campo(&e).inicio() == Some(0));
}

#[test]
fn el_buscaminas_a_medida() {
    let mut e = minas(Nivel::Principiante);
    e.orden(Orden::Panel(Panel::Medidas));
    // Con el ratón y con las flechas, sin salirse de lo que se puede.
    (0..30).for_each(|_| pulsar(&mut e, Orden::Medida(2, 1)));
    (0..3).for_each(|_| assert!(e.teclea(Tecla::Arriba)));
    (0..2).for_each(|_| assert!(e.teclea(Tecla::Arriba)));
    (0..40).for_each(|_| assert!(e.teclea(Tecla::Derecha)));
    assert_eq!(e.ajustes.propio, Nivel::a_medida(30, 20, 100));
    assert_eq!(campo(&e).nivel, Nivel::Principiante, "hasta que no se dice, no cambia nada");
    let propio = e.ajustes.propio;
    pulsar(&mut e, Orden::Nivel(propio));
    assert!(campo(&e).nivel == propio && !e.capa_abierta && !e.cuenta());
    // Se juega como cualquiera, pero no va a las marcas.
    clic_en(&mut e, 315);
    while !e.acabada() {
        e.orden(Orden::Pista);
        pulsar(&mut e, Orden::Hazla);
    }
    reposar(&mut e);
    assert!(campo(&e).ganado() && e.resumen.as_ref().is_some_and(|r| !r.perdida && r.lineas[0].contains("30 × 20")));
    assert!(e.marcas.de.iter().all(|m| m.jugadas == 0));
    // Con otra a medias, primero pregunta, y al decir que sí empieza la nueva.
    pulsar(&mut e, Orden::Nueva);
    clic_en(&mut e, 315);
    e.orden(Orden::Panel(Panel::Medidas));
    pulsar(&mut e, Orden::Medida(0, -10));
    let otro = e.ajustes.propio;
    pulsar(&mut e, Orden::Nivel(otro));
    assert!(campo(&e).nivel == propio && e.aviso.is_some());
    pulsar(&mut e, Orden::Nivel(otro));
    assert_eq!(campo(&e).nivel, otro);
}

#[test]
fn el_tablero_se_guarda_y_se_sigue() {
    let carpeta = std::env::temp_dir().join(format!("sobremesa-minas-{}", std::process::id()));
    let guarda = || Carpeta::en(carpeta.clone());
    let mut e = minas_en(Nivel::Intermedio, guarda());
    clic_en(&mut e, 100);
    let mina = (0..256).find(|&i| campo(&e).mina(i)).unwrap();
    casilla(&mut e, mina);
    e.orden(Orden::Todo);
    (0..130).for_each(|_| {
        e.avanza(1.0 / 60.0);
    });
    assert_eq!(campo(&e).segundos(), 2);
    let escrito = campo(&e).escrito();
    e.orden(Orden::Inicio);
    drop(e);
    let mut otra = minas_en(Nivel::Experto, guarda());
    assert_eq!(campo(&otra).escrito(), escrito, "sigue el mismo aunque ahora se haya elegido otro nivel");
    // Cambiar de tamaño con una a medias vale para la siguiente; sin empezar, se cambia al momento.
    otra.orden(Orden::Nivel(Nivel::Principiante));
    assert_eq!(campo(&otra).nivel, Nivel::Intermedio);
    otra.orden(Orden::Nueva);
    otra.orden(Orden::Nueva);
    assert_eq!(
        (campo(&otra).nivel, otra.marcas.de[modo_de_minas(Nivel::Intermedio)].jugadas),
        (Nivel::Principiante, 1)
    );
    otra.orden(Orden::Nivel(Nivel::Experto));
    assert_eq!(campo(&otra).nivel, Nivel::Experto);
    // La del día es la misma para todos: ya sale abierta.
    otra.orden(Orden::Dia(marcas::hoy()));
    assert!(campo(&otra).inicio().is_some() && otra.dia == Some(marcas::hoy()));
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

/// Partidas enteras de Corazones y de Picas con el ratón, con los dos tipos de rivales.
#[test]
fn las_bazas_se_juegan_con_el_raton() {
    std::thread::scope(|s| {
        for (juego, listos) in [Juego::Corazones, Juego::Picas].into_iter().flat_map(|j| [(j, false), (j, true)]) {
            s.spawn(move || una_partida_de_bazas(juego, listos));
        }
    });
}

fn una_partida_de_bazas(juego: Juego, listos: bool) {
    let mut e = de_bazas(juego, listos, Carpeta::default());
    let (mut pistas, mut manos) = (0, 0);
    for paso in 0.. {
        assert!(paso < 900, "{juego:?}: no se acaba");
        esperar(&mut e);
        if e.fiesta.is_some() {
            break;
        }
        let antes = mesa(&e).b.hechas().len();
        let Some(accion) = mesa(&e).b.pensar(6) else {
            manos += 1;
            pulsar(&mut e, Orden::Toca(bazas::OTRA_MANO));
            assert_eq!(mesa(&e).b.hechas().len(), antes + 1);
            continue;
        };
        if let Accion::Jugar(c) = accion {
            // Las que no valen no se mueven, y se dice por qué.
            let validas = mesa(&e).b.validas();
            if let Some(mala) = mesa(&e).b.mano(0).iter().copied().find(|c| !validas.contains(c)) {
                clic_en_carta(&mut e, mala);
                assert_eq!(mesa(&e).b.hechas().len(), antes);
                assert!(e.aviso.as_ref().is_some_and(|a| a.texto.len() > 20 && a.boton.is_none()));
            }
            assert!(validas.contains(&c));
            let (x, y) = mesa(&e).punto(c, &e.ventana());
            e.mueve(x, y);
            assert!(e.mano(), "{c:?} se puede pulsar");
        }
        if paso % 5 == 0 {
            // La pista enciende algo y lo hace.
            pulsar(&mut e, Orden::Pista);
            let texto = e.aviso.as_ref().expect("hay pista").texto.clone();
            assert!(texto.contains(": ") && !texto.contains("  "), "{texto}");
            pulsar(&mut e, Orden::Hazla);
            pistas += 1;
        } else {
            con_el_raton(&mut e, accion);
        }
        assert!(mesa(&e).b.hechas().len() > antes, "{juego:?}: no ha hecho {accion:?}");
        assert!(mesa(&e).elegidas().is_empty() && e.aviso.is_none());
    }
    assert!(pistas > 10 && manos > 1);
    let ganada = mesa(&e).b.ganada();
    let m = &e.marcas.de[e.modo()];
    assert_eq!((m.jugadas, m.ganadas, m.movimientos.is_some()), (1, u32::from(ganada), ganada));
    let r = e.resumen.as_ref().expect("cuenta cómo ha acabado");
    assert_eq!((r.perdida, r.lineas.is_empty()), (!ganada, false));
    println!("{juego:?}, listos {listos}: {} {:?} en {} manos", r.titulo, r.lineas, manos + 1);
    reposar(&mut e);
    pulsar(&mut e, Orden::Nueva);
    assert!(e.fiesta.is_none() && !mesa(&e).b.empezada());
}

#[test]
fn las_bazas_se_guardan_y_se_siguen() {
    for juego in [Juego::Corazones, Juego::Picas] {
        let carpeta = std::env::temp_dir().join(format!("sobremesa-bazas-{}-{}", juego as usize, std::process::id()));
        let guarda = || Carpeta::en(carpeta.clone());
        let mut e = de_bazas(juego, true, guarda());
        for _ in 0..4 {
            obedecer(&mut e);
        }
        esperar(&mut e);
        e.guardar();
        let (antes, puntos) = (mesa(&e).b.hechas().to_vec(), e.modo());
        // Aunque se cambien los rivales, la que está a medias sigue con los suyos.
        let mut otra = de_bazas(juego, false, guarda());
        assert!(mesa(&otra).b.hechas() == antes && otra.modo() == puntos && otra.empezada);
        // Al menú y vuelta, sigue igual.
        otra.orden(Orden::Inicio);
        reposar(&mut otra);
        pulsar(&mut otra, Orden::Juego(juego));
        assert!(mesa(&otra).b.hechas() == antes);
        // Empezar otra la da por perdida, pero lo pregunta.
        reposar(&mut otra);
        otra.orden(Orden::Nueva);
        assert!(mesa(&otra).b.hechas() == antes);
        otra.orden(Orden::Nueva);
        assert!(!mesa(&otra).b.empezada());
        assert_eq!(otra.marcas.de[puntos].jugadas, 1);
        // Y las nuevas ya llevan los otros rivales.
        assert_ne!(otra.modo(), puntos);
        otra.orden(Orden::Dia(marcas::hoy()));
        let de_hoy = mesa(&otra).b.clone();
        otra.orden(Orden::Nueva);
        otra.orden(Orden::Dia(marcas::hoy()));
        assert!(mesa(&otra).b == de_hoy && otra.dia.is_some());
        std::fs::remove_dir_all(&carpeta).expect("era solo para esta prueba");
    }
}

/// El candado de los corazones se abre cuando cae el primero, y antes no dejan salir con ellos.
#[test]
fn los_corazones_se_abren() {
    let mut e = de_bazas(Juego::Corazones, false, Carpeta::default());
    let (mut cerrados, mut abiertos) = (0, 0);
    while mesa(&e).b.manos_jugadas() == 0 {
        esperar(&mut e);
        let Some(accion) = mesa(&e).b.pensar(1) else { break };
        if mesa(&e).b.fase() == Fase::Juego {
            let letrero = if mesa(&e).b.rotos() { "Ya se puede salir con" } else { "Aún no se puede salir" };
            assert!(textos(&e, false).iter().any(|(_, t)| t.starts_with(letrero)), "{letrero}");
            (cerrados, abiertos) = if mesa(&e).b.rotos() { (cerrados, abiertos + 1) } else { (cerrados + 1, abiertos) };
        }
        con_el_raton(&mut e, accion);
    }
    assert!(cerrados > 0 && abiertos > 0, "{cerrados} {abiertos}");
}

/// Con un menú abierto, o leyendo la guía, nadie juega.
#[test]
fn las_bazas_esperan() {
    let mut e = de_bazas(Juego::Picas, false, Carpeta::default());
    esperar(&mut e);
    pulsar(&mut e, Orden::Toca(bazas::APUESTAS + 3));
    e.orden(Orden::Menu(1));
    let antes = mesa(&e).b.clone();
    (0..400).for_each(|_| {
        e.avanza(1.0 / 60.0);
    });
    assert!(mesa(&e).b == antes || mesa(&e).b.turno() == Some(0));
    // La barra espaciadora no espera a que se recoja la baza, y pasa de las cuentas.
    e.orden(Orden::Cerrar);
    while mesa(&e).b.manos_jugadas() == 0 {
        esperar(&mut e);
        let Some(accion) = mesa(&e).b.pensar(1) else { break };
        con_el_raton(&mut e, accion);
        e.orden(Orden::Mazo);
    }
    esperar(&mut e);
    assert!(mesa(&e).b.turno().is_none());
    e.orden(Orden::Mazo);
    assert_eq!(mesa(&e).b.manos_jugadas(), 1);
    assert!(mesa(&e).b.turno().is_some());
}

/// Los rivales piensan entre un cuadro y el siguiente: que no se note.
#[test]
fn los_rivales_no_se_lo_piensan_demasiado() {
    for juego in [Juego::Corazones, Juego::Picas] {
        let (mut peor, mut total, mut veces) = (Duration::ZERO, Duration::ZERO, 0);
        for numero in 1..4 {
            let mut b = MesaDeBazas::nueva(juego, numero, true).expect("es de bazas").b;
            while b.manos_jugadas() == 0 && !b.acabada() {
                let antes = Instant::now();
                let accion = b.pensar(bazas::LISTOS).expect("siempre hay algo que hacer");
                let tarda = antes.elapsed();
                (peor, total, veces) = (peor.max(tarda), total + tarda, veces + 1);
                b.hacer(accion);
            }
        }
        println!("{juego:?}: {:?} de media y {peor:?} lo que más", total / veces);
        assert!(total / veces < Duration::from_millis(40), "{:?}", total / veces);
    }
}

fn de_mahjong(forma: Forma, carpeta: Carpeta) -> Escena {
    let ajustes = Ajustes { juego: Juego::Mahjong, forma, ..Ajustes::default() };
    let mut e = Escena::new(ajustes, Rc::new(Letras::default()), carpeta, 21);
    e.asentar();
    e
}

fn derecho_en_ficha(e: &mut Escena, i: usize) {
    let (x, y) = torre(e).punto(i, &e.ventana());
    e.mueve(x, y);
    e.orden(Orden::Todo);
}

/// El botón derecho enciende las iguales, y fuera de las fichas da una pista.
#[test]
fn el_mahjong_busca_parejas() {
    let mut e = de_mahjong(Forma::Tortuga, Carpeta::default());
    let (a, b) = torre(&e).m.parejas()[0];
    derecho_en_ficha(&mut e, a);
    let iguales = torre(&e).iguales().to_vec();
    assert!(iguales.contains(&b) && !iguales.contains(&a));
    assert!(iguales.iter().all(|i| torre(&e).m.casan(a, *i)));
    assert!(e.aviso.as_ref().is_some_and(|v| v.texto.contains("pareja")));
    // La señalada se queda elegida: con pulsar la otra, se van.
    assert_eq!(torre(&e).elegida(), Some(a));
    clic_en_ficha(&mut e, b);
    assert_eq!(torre(&e).m.faltan(), 71);
    assert!(torre(&e).iguales().is_empty());
    // Una atrapada que se vea entera: enciende las suyas, pero no se queda elegida.
    let v = e.ventana();
    let atrapada = (0..144).find(|i| {
        let en_su_sitio = torre(&e).debajo_de(torre(&e).punto(*i, &v), &v) == Some(*i);
        torre(&e).m.esta(*i) && !torre(&e).m.libre(*i) && en_su_sitio
    });
    derecho_en_ficha(&mut e, atrapada.expect("siempre hay alguna"));
    assert_eq!(torre(&e).elegida(), None);
    assert!(!torre(&e).iguales().is_empty());
    e.mueve(4.0, e.cima + 4.0);
    e.orden(Orden::Todo);
    assert!(torre(&e).encendidas().is_some() && torre(&e).iguales().is_empty());
}

/// Quita parejas a ciegas hasta quedarse sin ninguna.
fn atascar(e: &mut Escena) {
    let mut azar = nucleo::baraja::Azar::new(7);
    for _ in 0..60 {
        while let Some((a, b)) = Some(torre(e).m.parejas()).filter(|p| !p.is_empty()).map(|p| p[azar.hasta(p.len())]) {
            clic_en_ficha(e, a);
            clic_en_ficha(e, b);
        }
        if torre(e).m.atascada() {
            return;
        }
        // La primera vez pregunta, que hay una a medias.
        let forma = torre(e).m.forma;
        (0..2).for_each(|_| e.orden(Orden::Forma(forma)));
    }
    panic!("no hay manera de atascarse");
}

#[test]
fn el_mahjong_se_gana_con_el_raton() {
    for forma in Forma::TODAS {
        let mut e = de_mahjong(forma, Carpeta::default());
        let mut pistas = 0;
        while !torre(&e).m.ganada() {
            let quedan = torre(&e).m.faltan();
            // Una tapada o encajonada no se coge, y se dice por qué.
            if let Some(i) = (0..144).find(|i| torre(&e).m.estorbo(*i).is_some()) {
                let (x, y) = torre(&e).punto(i, &e.ventana());
                clic_en_ficha(&mut e, i);
                if torre(&e).elegida().is_none() && torre(&e).m.esta(i) {
                    assert!(torre(&e).con_globo(), "{x} {y}");
                    e.avanza(0.05);
                    assert!(textos(&e, false).iter().any(|(_, t)| t == "Ficha atrapada"), "{x} {y}");
                }
                e.orden(Orden::Mazo);
            }
            if quedan.is_multiple_of(6) {
                pulsar(&mut e, Orden::Pista);
                let (a, b) = torre(&e).encendidas().expect("enciende una pareja");
                assert!(torre(&e).m.vale((a, b)));
                assert!(e.aviso.as_ref().unwrap().texto.starts_with("Quita l"));
                pulsar(&mut e, Orden::Hazla);
                pistas += 1;
            } else {
                let (a, b) = torre(&e).m.consejos()[0].0;
                clic_en_ficha(&mut e, a);
                assert_eq!(torre(&e).elegida(), Some(a));
                assert!(e.mano());
                // Otra vez la misma la suelta.
                clic_en_ficha(&mut e, a);
                assert_eq!(torre(&e).elegida(), None);
                clic_en_ficha(&mut e, a);
                // Una libre que no casa se queda elegida en su lugar.
                if let Some(otra) = (0..144).find(|i| torre(&e).m.libre(*i) && !torre(&e).m.casan(*i, a) && *i != a) {
                    clic_en_ficha(&mut e, otra);
                    assert_eq!(torre(&e).elegida(), Some(otra));
                    clic_en_ficha(&mut e, a);
                }
                clic_en_ficha(&mut e, b);
            }
            assert_eq!(torre(&e).m.faltan(), quedan - 1);
            assert!(e.chispas.len() > 20 && torre(&e).elegida().is_none());
            if quedan == 40 {
                pulsar(&mut e, Orden::Deshacer);
                assert_eq!(torre(&e).m.faltan(), quedan);
                e.orden(Orden::Rehacer);
                assert_eq!(torre(&e).m.faltan(), quedan - 1);
            }
            e.asentar();
        }
        assert!(pistas > 8);
        reposar(&mut e);
        assert!(e.acabada() && e.resumen.as_ref().is_some_and(|r| !r.perdida));
        let m = &e.marcas.de[e.modo()];
        assert_eq!((m.ganadas, m.jugadas, e.modo()), (1, 1, 13 + forma as usize));
        // Ganada no se deshace.
        e.orden(Orden::Deshacer);
        assert!(torre(&e).m.ganada());
        // Para la siguiente se elige antes la torre.
        pulsar(&mut e, Orden::Nueva);
        assert!(e.capa_abierta && e.capa == Some(Capa::Panel(Panel::Torres)));
        (0..30).for_each(|_| {
            e.avanza(1.0 / 60.0);
        });
        pulsar(&mut e, Orden::Forma(forma));
        assert_eq!((torre(&e).m.faltan(), e.capa_abierta), (72, false));
    }
}

#[test]
fn el_mahjong_avisa_de_los_callejones() {
    let mut e = de_mahjong(Forma::Tortuga, Carpeta::default());
    atascar(&mut e);
    let n = torre(&e).m.hasta_la_salida();
    assert!(n > 0 && torre(&e).sin_salida());
    // La pista no engaña: manda volver.
    e.orden(Orden::Pista);
    assert_eq!(e.aviso.as_ref().and_then(|a| a.boton), Some(("Volver ahí", Orden::Volver(n))));
    e.aviso = None;
    pulsar(&mut e, Orden::Volver(n));
    assert!(torre(&e).m.camino().is_some() && !torre(&e).sin_salida());
    // Un paso en falso: el otro hilo acaba diciendo algo, y mientras tanto se puede seguir.
    e.orden(Orden::Rehacer);
    let fin = Instant::now() + Duration::from_secs(20);
    while torre(&e).mirando() && Instant::now() < fin {
        e.avanza(1.0 / 60.0);
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(!torre(&e).mirando());
}

#[test]
fn el_mahjong_se_guarda_y_se_sigue() {
    let carpeta = std::env::temp_dir().join(format!("sobremesa-mahjong-{}", std::process::id()));
    let guarda = || Carpeta::en(carpeta.clone());
    let mut e = de_mahjong(Forma::Dragon, guarda());
    (0..9).for_each(|_| obedecer(&mut e));
    e.guardar();
    let hechas = torre(&e).m.hechas().to_vec();
    assert_eq!(hechas.len(), 9);
    let mut otra = de_mahjong(Forma::Tortuga, guarda());
    assert_eq!((torre(&otra).m.hechas(), torre(&otra).m.forma), (&hechas[..], Forma::Dragon));
    // Con una a medias pregunta antes de empezar otra.
    otra.orden(Orden::Nueva);
    otra.orden(Orden::Forma(Forma::Barco));
    assert_eq!((torre(&otra).m.forma, otra.capa_abierta), (Forma::Dragon, false));
    pulsar(&mut otra, Orden::Forma(Forma::Barco));
    assert_eq!((torre(&otra).m.forma, torre(&otra).m.faltan()), (Forma::Barco, 72));
    // Sin empezar, no hace falta.
    otra.orden(Orden::Forma(Forma::Castillo));
    assert_eq!(torre(&otra).m.forma, Forma::Castillo);
    std::fs::remove_dir_all(&carpeta).expect("era solo para esta prueba");
}

fn tinta(e: &Escena) -> &MesaDeTintero {
    e.otro.as_ref().and_then(|o| o.de_tintero()).expect("se juega al Tintero")
}

/// Repasa con el ratón la raya que se aconseja o, si aún no hay ninguna, empieza.
fn dibujar(e: &mut Escena) {
    let pulsa = |e: &mut Escena, en: (f32, f32)| {
        e.mueve(en.0, en.1);
        e.aprieta();
    };
    if e.guia.is_none() && !e.empezada {
        let centro = tinta(e).en_la_ventana((8.5, 8.5), &e.ventana());
        pulsa(e, centro);
        e.suelta();
        let (a, b) = [(3.0, 2.2), (4.5, 2.4)].map(|p| tinta(e).en_la_ventana(p, &e.ventana())).into();
        pulsa(e, a);
        e.mueve(b.0, b.1);
        return e.suelta();
    }
    if tinta(e).raya_de_puntos(&e.ventana()).is_none() {
        e.orden(Orden::Pista);
    }
    let Some((a, b)) = tinta(e).raya_de_puntos(&e.ventana()) else {
        // Va sola, o aún no hay ninguna.
        e.orden(Orden::Hazla);
        (0..20).for_each(|_| {
            e.avanza(1.0 / 60.0);
        });
        return;
    };
    pulsa(e, a);
    for i in 1..=6 {
        let t = i as f32 / 6.0;
        e.mueve(a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
        e.avanza(1.0 / 60.0);
    }
    e.suelta();
}

/// Con el ratón: empezar, dibujar, borrar, parar, pedir pistas y acabar.
#[test]
fn el_tintero_se_juega_con_el_raton() {
    for nivel in tintero::Nivel::TODOS {
        let ajustes = Ajustes { juego: Juego::Tintero, tinta: nivel, ..Ajustes::default() };
        let mut e = Escena::new(ajustes, Rc::new(Letras::default()), Carpeta::default(), 1);
        e.asentar();
        let pasar = |e: &mut Escena, segundos: f32| {
            (0..(segundos * 60.0) as usize).for_each(|_| {
                e.avanza(1.0 / 60.0);
            })
        };
        // Hasta que no se hace clic no se mueve nada.
        pasar(&mut e, 3.0);
        assert_eq!(tinta(&e).tintero().queda(), nivel.tiempo());
        dibujar(&mut e);
        assert!(e.empezada && tinta(&e).tintero().rayas().len() == 1);
        // El botón derecho la borra.
        e.orden(Orden::Todo);
        assert!(tinta(&e).tintero().rayas().is_empty());
        pasar(&mut e, 1.0);
        let queda = tinta(&e).tintero().queda();
        assert!(queda < nivel.tiempo() - 0.9);
        // En pausa y con un menú abierto, el tiempo no corre.
        e.orden(Orden::Mazo);
        pasar(&mut e, 2.0);
        assert!(textos(&e, false).iter().any(|(_, t)| t == "En pausa"));
        e.orden(Orden::Mazo);
        e.orden(Orden::Menu(1));
        pasar(&mut e, 2.0);
        assert_eq!(tinta(&e).tintero().queda(), queda);
        e.orden(Orden::Cerrar);
        // Con pistas se juega hasta el final, para bien o para mal.
        for _ in 0..900 {
            if e.fiesta.is_some() {
                break;
            }
            dibujar(&mut e);
            pasar(&mut e, 0.4);
        }
        pasar(&mut e, 2.0);
        assert!(e.fiesta.is_some() && e.resumen.is_some(), "{nivel:?}");
        let m = &e.marcas.de[e.modo()];
        println!("{nivel:?}: {} puntos, {:?}", tinta(&e).tintero().puntos(), tinta(&e).tintero().fin());
        assert_eq!(m.jugadas, 1);
    }
}

#[test]
fn el_solitario_sin_reloj() {
    let mut e = escena(1);
    e.orden(Orden::Interruptor(Interruptor::Reloj));
    for jugada in camino(&e) {
        assert!(e.hacer(jugada));
        (0..70).for_each(|_| {
            e.avanza(1.0 / 60.0);
        });
    }
    reposar(&mut e);
    assert_eq!((e.acabada(), e.segundos()), (true, 0));
    let m = &e.marcas.de[0];
    assert!(m.ganadas == 1 && m.tiempo.is_none() && m.puntos.is_some(), "sin reloj no hay mejor tiempo");
    assert!(!textos(&e, false).iter().any(|t| t.1 == "Tiempo"));
}

#[test]
fn las_fichas_de_las_vegas_se_juntan() {
    let mut e = escena(3);
    e.orden(Orden::Puntos(Puntos::Vegas));
    assert_eq!(e.fichas_de_vegas(), -52);
    e.orden(Orden::Interruptor(Interruptor::Hucha));
    // Una que se deja a medias cuesta lo que se lleve perdido; una sin tocar, nada.
    assert!(e.hacer(Jugada::Robar));
    let pierde = e.partida.puntos();
    let nueva = |e: &mut Escena| {
        e.orden(Orden::Nueva);
        e.orden(Orden::Nueva);
        e.asentar();
    };
    nueva(&mut e);
    assert_eq!(e.fichas_de_vegas(), pierde - 52);
    nueva(&mut e);
    assert_eq!(e.fichas_de_vegas(), pierde - 52);
    // Una ganada suma una sola vez. Las hay, pero hay que buscarlas.
    let (numero, _) = nucleo::salida::con_salida(0, e.partida.reglas);
    e.numero = numero.to_string();
    e.orden(Orden::Numero);
    e.asentar();
    camino(&e).into_iter().for_each(|j| assert!(e.hacer(j)));
    reposar(&mut e);
    assert!(e.acabada());
    assert_eq!((e.partida.puntos(), e.fichas_de_vegas()), (208, pierde + 208));
    nueva(&mut e);
    assert_eq!(e.fichas_de_vegas(), pierde + 208 - 52);
    e.orden(Orden::Interruptor(Interruptor::Hucha));
    assert_eq!(e.fichas_de_vegas(), -52);
}
