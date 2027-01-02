use nucleo::baraja::{Azar, Carta};
use nucleo::partida::{Jugada, Mesa, Partida, Puntos, Reglas, Sitio};
use nucleo::salida::{buscar, con_salida, Empeno, Salida};

const UNA: Reglas = Reglas::Solitario { robar: 1, puntos: Puntos::Normal };
const TRES: Reglas = Reglas::Solitario { robar: 3, puntos: Puntos::Normal };

fn todas(mesa: &Mesa) -> Vec<Carta> {
    let mut cartas: Vec<Carta> = mesa.mazo.iter().chain(&mesa.descarte).copied().collect();
    mesa.bases.iter().for_each(|b| cartas.extend(b));
    mesa.columnas.iter().for_each(|c| cartas.extend(c.tapadas.iter().chain(&c.vistas)));
    cartas.sort();
    cartas
}

/// Lo que tiene que cumplirse siempre, pase lo que pase.
fn comprobar(mesa: &Mesa) {
    let cartas = todas(mesa);
    assert_eq!(cartas.len(), 52);
    assert!(cartas.windows(2).all(|p| p[0] != p[1]), "carta repetida");
    for c in &mesa.columnas {
        assert!(!c.vistas.is_empty() || c.tapadas.is_empty(), "columna sin destapar");
        assert!(c.vistas.windows(2).all(|p| p[1].apoya_en(p[0])), "columna mal puesta: {:?}", c.vistas);
    }
    for b in &mesa.bases {
        assert!(b.iter().enumerate().all(|(i, c)| c.valor() as usize == i + 1 && c.palo() == b[0].palo()));
    }
}

fn permitidas(p: &Partida) -> Vec<Jugada> {
    let mut lista = vec![Jugada::Robar];
    for de in p.mesa().sitios() {
        for a in p.mesa().sitios() {
            lista.extend((1..=13).map(|cuantas| Jugada::Mover { de, a, cuantas }));
        }
    }
    lista.retain(|&j| p.vale(j));
    lista
}

#[test]
fn el_reparto_es_el_de_siempre() {
    for numero in 0..200 {
        let p = Partida::new(numero, UNA);
        comprobar(p.mesa());
        assert_eq!(p.mesa().mazo.len(), 24);
        for (i, c) in p.mesa().columnas.iter().enumerate() {
            assert_eq!((c.tapadas.len(), c.vistas.len()), (i, 1));
        }
    }
    assert_eq!(Partida::new(7, UNA).mesa(), Partida::new(7, TRES).mesa());
    assert_ne!(Partida::new(7, UNA).mesa(), Partida::new(8, UNA).mesa());
}

#[test]
fn jugando_al_azar_no_se_rompe_y_se_deshace_entera() {
    for numero in 0..60 {
        for reglas in [UNA, TRES, Reglas::Solitario { robar: 3, puntos: Puntos::Vegas }] {
            let mut p = Partida::new(numero, reglas);
            let mut azar = Azar::new(numero + 1000);
            let mut pasos = vec![(p.mesa().clone(), p.puntos())];
            for _ in 0..150 {
                let lista = permitidas(&p);
                if lista.is_empty() {
                    break;
                }
                assert!(p.jugar(lista[azar.hasta(lista.len())]));
                comprobar(p.mesa());
                pasos.push((p.mesa().clone(), p.puntos()));
            }
            while let Some((mesa, puntos)) = pasos.pop() {
                assert_eq!((p.mesa(), p.puntos()), (&mesa, puntos));
                assert_eq!(p.deshacer(), !pasos.is_empty());
            }
        }
    }
}

#[test]
fn lo_que_no_vale_no_cambia_nada() {
    let mut p = Partida::new(3, UNA);
    let antes = p.mesa().clone();
    let mover = |de, a, cuantas| Jugada::Mover { de, a, cuantas };
    for j in [
        mover(Sitio::Descarte, Sitio::Columna(0), 1),
        mover(Sitio::Columna(6), Sitio::Columna(6), 1),
        mover(Sitio::Columna(6), Sitio::Columna(0), 2),
        mover(Sitio::Columna(0), Sitio::Descarte, 1),
        mover(Sitio::Columna(0), Sitio::Columna(1), 0),
        mover(Sitio::Columna(9), Sitio::Base(9), 1),
        mover(Sitio::Base(0), Sitio::Columna(0), 1),
    ] {
        assert!(!p.jugar(j), "{j:?}");
    }
    assert_eq!(p.mesa(), &antes);
    assert!(!p.se_puede_deshacer());
}

#[test]
fn el_mazo_da_la_vuelta_en_el_mismo_orden() {
    for (reglas, robos) in [(UNA, 24), (TRES, 8)] {
        let mut p = Partida::new(11, reglas);
        let mazo = p.mesa().mazo.clone();
        for _ in 0..robos {
            assert!(p.jugar(Jugada::Robar));
        }
        assert!(p.mesa().mazo.is_empty());
        assert!(p.jugar(Jugada::Robar));
        assert_eq!(p.mesa().mazo, mazo);
    }
}

#[test]
fn en_vegas_los_repasos_se_acaban() {
    for (robar, vueltas) in [(1, 1), (3, 3)] {
        let mut p = Partida::new(5, Reglas::Solitario { robar, puntos: Puntos::Vegas });
        assert_eq!(p.puntos(), -52);
        let mut robos = 0;
        while p.jugar(Jugada::Robar) {
            robos += 1;
        }
        // Cada vuelta entera, más darle la vuelta al descarte entre una y otra.
        assert_eq!(robos, vueltas * (24 / robar as usize) + vueltas - 1);
    }
}

#[test]
fn el_reloj_quita_puntos_sin_bajar_de_cero() {
    let mut p = Partida::new(1, UNA);
    (0..25).for_each(|_| p.tic());
    assert_eq!((p.segundos(), p.puntos()), (25, 0));
}

/// La prueba de fuego: lo que dice el buscador se juega con las reglas de verdad y tiene que ganar.
#[test]
fn las_salidas_ganan_de_verdad() {
    for reglas in [UNA, TRES] {
        let mut desde = 0;
        for _ in 0..25 {
            let (numero, jugadas) = con_salida(desde, reglas);
            let mut p = Partida::new(numero, reglas);
            for (i, &j) in jugadas.iter().enumerate() {
                assert!(p.jugar(j), "partida {numero}, jugada {i}: {j:?} no vale");
                comprobar(p.mesa());
            }
            assert!(p.ganada(), "partida {numero} sin ganar");
            assert!(!p.jugar(Jugada::Robar) && !p.deshacer());
            desde = numero + 1;
        }
    }
}

#[test]
fn a_mitad_de_partida_tambien_encuentra_la_salida() {
    let (numero, jugadas) = con_salida(100, UNA);
    let mut p = Partida::new(numero, UNA);
    for &j in &jugadas[..jugadas.len() / 2] {
        p.jugar(j);
    }
    let Salida::Si(resto) = buscar(p.mesa(), UNA, Empeno::Mucho, &|| true) else { panic!("había salida y no la ve") };
    resto.iter().for_each(|&j| assert!(p.jugar(j)));
    assert!(p.ganada());
}

#[test]
fn completar_acaba_la_partida() {
    for reglas in [UNA, TRES] {
        let mut acabadas = 0;
        for desde in (0..400).step_by(20) {
            let (numero, jugadas) = con_salida(desde, reglas);
            let mut p = Partida::new(numero, reglas);
            let mut resto = None;
            for &j in &jugadas {
                resto = p.completar();
                if resto.is_some() {
                    break;
                }
                // Robando de una en una, con todo destapado siempre se puede acabar.
                assert!(reglas == TRES || p.mesa().tapadas() > 0);
                p.jugar(j);
            }
            let Some(resto) = resto else { continue };
            p.acabando = true;
            let antes = p.puntos();
            resto.iter().for_each(|&j| assert!(p.jugar(j)));
            assert!(p.ganada() && p.puntos() >= antes, "partida {numero}");
            acabadas += 1;
        }
        assert!(acabadas > 10, "casi ninguna partida ha llegado a poder acabarse sola");
    }
}

#[test]
fn rehacer_devuelve_lo_deshecho() {
    let (numero, jugadas) = con_salida(3, TRES);
    let mut p = Partida::new(numero, TRES);
    let mitad = jugadas.len() / 2;
    jugadas[..mitad].iter().for_each(|&j| assert!(p.jugar(j)));
    let (mesa, puntos) = (p.mesa().clone(), p.puntos());
    assert_eq!((p.jugadas(), p.rehacer()), (mitad, None));
    (0..6).for_each(|_| assert!(p.deshacer()));
    assert_eq!(
        p.hace(1),
        Some(&{
            let mut q = p.clone();
            q.deshacer();
            q.mesa().clone()
        })
    );
    while let Some(j) = p.rehacer() {
        assert!(p.jugar(j));
    }
    assert_eq!((p.mesa(), p.puntos()), (&mesa, puntos));
    // Si se hace otra cosa, lo deshecho ya no vuelve.
    p.deshacer();
    p.deshacer();
    let otra = permitidas(&p).into_iter().find(|j| Some(*j) != p.rehacer()).expect("hay otra jugada");
    assert!(p.jugar(otra) && p.rehacer().is_none());
}

#[test]
fn la_partida_guardada_es_la_misma() {
    let otras = [(3, Puntos::Vegas), (1, Puntos::Ninguno)].map(|(robar, puntos)| Reglas::Solitario { robar, puntos });
    for reglas in [UNA, TRES].into_iter().chain(otras) {
        let mut azar = Azar::new(5);
        for numero in 0..30 {
            let mut p = Partida::new(numero, reglas);
            for _ in 0..60 {
                let lista = permitidas(&p);
                if lista.is_empty() {
                    break;
                }
                p.jugar(lista[azar.hasta(lista.len())]);
                (0..azar.hasta(9)).for_each(|_| p.tic());
            }
            let mut q = Partida::leida(&p.escrita()).expect("se lee lo que se escribe");
            assert_eq!(
                (q.mesa(), q.puntos(), q.segundos(), q.jugadas()),
                (p.mesa(), p.puntos(), p.segundos(), p.jugadas())
            );
            assert_eq!(q.escrita(), p.escrita());
            // Y se puede seguir deshaciendo hasta el principio.
            while p.deshacer() {
                assert!(q.deshacer());
                assert_eq!((q.mesa(), q.puntos()), (p.mesa(), p.puntos()));
            }
        }
    }
    for malo in [
        "",
        "hola",
        "5 2 normal 0 0",
        "5 1 normal 0 0 0/0:C9>C1>1",
        "5 1 normal 0 0 0/0:C0>C1",
        "5 1 normal 3 0 9/0:R",
        "5 1 normal 0 0 0/0:B0>C0>1",
        "5 1 normal 0 0 0/0:B7>C70>1",
    ] {
        assert!(Partida::leida(malo).is_none(), "ha colado «{malo}»");
    }
}

#[test]
fn solo_es_segura_la_carta_que_ya_no_hace_falta() {
    let p = Partida::new(1, UNA);
    for c in todas(p.mesa()) {
        assert_eq!(p.segura(c), c.valor() <= 2, "{c:?} con las bases vacías");
    }
}

/// En Las Vegas se repasa el mazo pocas veces, y lo que se da por bueno tiene que poder jugarse así.
#[test]
fn en_vegas_el_camino_cuenta_con_los_repasos() {
    for robar in [1, 3] {
        let reglas = Reglas::Solitario { robar, puntos: Puntos::Vegas };
        let (mut peor, mut saltadas) = (0.0f64, 0);
        for desde in (0..10).map(|n| n * 1000) {
            let t = std::time::Instant::now();
            let (numero, jugadas) = con_salida(desde, reglas);
            peor = peor.max(t.elapsed().as_secs_f64() * 1000.0);
            saltadas += numero - desde;
            let mut p = Partida::new(numero, reglas);
            for (i, j) in jugadas.iter().enumerate() {
                // Y desde cualquier punto del camino se sigue viendo cómo acabarla.
                if i == jugadas.len() / 2 {
                    assert_ne!(buscar(p.mesa(), reglas, Empeno::Mucho, &|| true), Salida::No);
                }
                assert!(p.jugar(*j), "la {numero} robando {robar} no se deja jugar");
            }
            assert!(p.ganada() && p.mesa().repasos < robar as u32);
        }
        println!("robando {robar}: {saltadas} saltadas en 10 repartos y {peor:.0} ms el peor");
    }
}
