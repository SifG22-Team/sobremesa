use nucleo::baraja::{Azar, Carta, Palo};
use nucleo::partida::{Jugada, Mesa, Partida, Reglas, Sitio};
use nucleo::salida::{buscar, con_salida, Empeno, Salida};
use std::time::Instant;

fn nueva(numero: u64) -> Partida {
    Partida::new(numero, Reglas::CartaBlanca)
}

fn cartas(mesa: &Mesa) -> Vec<Carta> {
    let columnas = mesa.columnas.iter().flat_map(|c| &c.vistas);
    mesa.celdas.iter().flatten().chain(mesa.bases.iter().flatten()).chain(columnas).copied().collect()
}

fn comprobar(mesa: &Mesa) {
    let mut indices: Vec<usize> = cartas(mesa).iter().map(|c| c.indice()).collect();
    indices.sort();
    assert!(indices.into_iter().eq(0..52), "faltan cartas o hay alguna repetida");
    assert!(mesa.celdas.len() == 4 && mesa.celdas.iter().all(|c| c.len() < 2));
    assert!(mesa.tapadas() == 0 && mesa.mazo.is_empty() && mesa.descarte.is_empty());
    for b in &mesa.bases {
        assert!(b.iter().enumerate().all(|(i, c)| c.valor() as usize == i + 1 && c.palo() == b[0].palo()));
    }
}

fn permitidas(p: &Partida) -> Vec<Jugada> {
    let sitios = || p.mesa().sitios();
    let mut lista = vec![Jugada::Robar];
    for (de, a) in sitios().flat_map(|de| sitios().map(move |a| (de, a))) {
        lista.extend((1..=13).map(|cuantas| Jugada::Mover { de, a, cuantas }));
    }
    lista.retain(|&j| p.vale(j));
    lista
}

#[test]
fn el_reparto_es_el_de_la_carta_blanca() {
    for numero in 0..200 {
        let p = nueva(numero);
        comprobar(p.mesa());
        let largos: Vec<usize> = p.mesa().columnas.iter().map(|c| c.vistas.len()).collect();
        assert_eq!(largos, [7, 7, 7, 7, 6, 6, 6, 6]);
    }
    assert_ne!(nueva(1).mesa(), nueva(2).mesa());
}

/// Mover varias a la vez solo vale si de una en una también se podría.
#[test]
fn se_mueven_juntas_las_que_caben_de_una_en_una() {
    fn de_una_en_una(mesa: &Mesa, de: usize, a: usize, cuantas: usize, hondo: usize) -> bool {
        // Torres de Hanói: con las casillas libres se pasa una tira, y cada columna vacía dobla lo que cabe.
        let libres = mesa.celdas.iter().filter(|c| c.is_empty()).count();
        if cuantas <= libres + 1 {
            return true;
        }
        let vacia = (0..8).filter(|i| ![de, a].contains(i) && mesa.columnas[*i].vistas.is_empty()).nth(hondo);
        vacia.is_some() && de_una_en_una(mesa, de, a, cuantas.div_ceil(2), hondo + 1)
    }
    let mut vistas = [0, 0];
    for numero in 0..40 {
        let (numero, jugadas) = con_salida(numero * 50, Reglas::CartaBlanca);
        let mut p = nueva(numero);
        for jugada in jugadas {
            for (de, a) in (0..8).flat_map(|de| (0..8).map(move |a| (de, a))).filter(|(de, a)| de != a) {
                for cuantas in 2..=13 {
                    let Some(cogidas) = p.coger(Sitio::Columna(de), cuantas) else { break };
                    let encaja = p.mesa().columnas[a].vistas.last().is_none_or(|c| cogidas[0].apoya_en(*c));
                    if encaja {
                        let mover = Jugada::Mover { de: Sitio::Columna(de), a: Sitio::Columna(a), cuantas };
                        let puede = de_una_en_una(p.mesa(), de, a, cuantas, 0);
                        assert_eq!(p.vale(mover), puede, "{cuantas} de {de} a {a} en {:?}", p.mesa());
                        vistas[usize::from(puede)] += 1;
                    }
                }
            }
            assert!(p.jugar(jugada));
        }
    }
    assert!(vistas[0] > 20 && vistas[1] > 200, "{vistas:?}");
}

#[test]
fn jugando_al_azar_no_se_rompe_y_se_deshace_entera() {
    for numero in 0..80 {
        let mut p = nueva(numero);
        let principio = p.mesa().clone();
        let mut azar = Azar::new(numero);
        for _ in 0..150 {
            let lista = permitidas(&p);
            if lista.is_empty() {
                break;
            }
            let jugada = lista[azar.hasta(lista.len())];
            assert!(!matches!(jugada, Jugada::Robar | Jugada::Mover { de: Sitio::Base(_), .. }));
            assert!(p.jugar(jugada));
            comprobar(p.mesa());
        }
        let leida = Partida::leida(&p.escrita()).expect("se lee lo que se escribe");
        assert_eq!((leida.mesa(), leida.jugadas()), (p.mesa(), p.jugadas()));
        while p.deshacer() {}
        assert_eq!(p.mesa(), &principio);
    }
}

#[test]
fn el_buscador_gana_casi_todas() {
    const HILOS: u64 = 8;
    let hechas: Vec<(f64, usize, bool)> = std::thread::scope(|s| {
        let faenas: Vec<_> = (0..HILOS)
            .map(|hilo| {
                s.spawn(move || {
                    let una = |numero: u64| {
                        let t = Instant::now();
                        let mut p = nueva(numero);
                        let Salida::Si(jugadas) = buscar(p.mesa(), p.reglas, Empeno::Poco, &|| true) else {
                            return (t.elapsed().as_secs_f64(), 0, false);
                        };
                        let tarda = t.elapsed().as_secs_f64();
                        jugadas.iter().for_each(|&j| assert!(p.jugar(j), "jugada mala en {numero}: {j:?}"));
                        assert!(p.ganada());
                        (tarda, jugadas.len(), true)
                    };
                    (hilo..200).step_by(HILOS as usize).map(una).collect::<Vec<_>>()
                })
            })
            .collect();
        faenas.into_iter().flat_map(|f| f.join().expect("acaba")).collect()
    });
    let ganadas = hechas.iter().filter(|h| h.2).count();
    let mut tiempos: Vec<f64> = hechas.iter().map(|h| h.0 * 1000.0).collect();
    tiempos.sort_by(f64::total_cmp);
    let largo = hechas.iter().map(|h| h.1).sum::<usize>() / ganadas.max(1);
    println!("{ganadas} de 200; {:.1} ms la mediana y {:.1} la peor; {largo} jugadas", tiempos[100], tiempos[199]);
    assert!(ganadas >= 190, "solo gana {ganadas}");
}

/// Las del principio se acaban solas en cuanto las cartas pueden ir subiendo una detrás de otra.
#[test]
fn se_acaba_sola_cuando_toca() {
    for numero in 0..30 {
        let (numero, jugadas) = con_salida(numero * 7, Reglas::CartaBlanca);
        let mut p = nueva(numero);
        assert_eq!(p.completar(), None);
        for jugada in jugadas {
            if let Some(resto) = p.completar() {
                resto.iter().for_each(|&j| assert!(p.jugar(j)));
                break;
            }
            p.jugar(jugada);
        }
        assert!(p.ganada() && p.puntos() == 0);
    }
}

/// Subir una carta puede ser un error si aún tiene que sujetar a otra: con las cuatro casillas llenas, esta mesa solo
/// sale bajando el 6 de corazones sobre el 7 de picas.
#[test]
fn no_sube_a_ciegas_lo_que_aun_hace_falta() {
    let carta = |s: &str| {
        let palo = ["P", "C", "T", "D"].iter().position(|p| s.starts_with(p)).expect("es un palo");
        Carta::new(s[1..].parse().expect("es un número"), Palo::TODOS[palo])
    };
    let fila = |s: &str| s.split(' ').map(carta).collect::<Vec<_>>();
    let mut mesa = nueva(1).mesa().clone();
    for (base, (palo, n)) in mesa.bases.iter_mut().zip([(0, 6), (1, 5), (2, 2), (3, 5)]) {
        *base = (1..=n).map(|v| Carta::new(v, Palo::TODOS[palo])).collect();
    }
    mesa.celdas = ["P11", "C8", "T12", "T6"].map(|c| vec![carta(c)]).to_vec();
    let columnas = [
        "C13 D10 C12 T11 P7",
        "P9 D12 T9 T4 T3 T5 C6",
        "C10 D11 T10",
        "D9 D6 P10",
        "D13 D8 T8",
        "C9 D7 P12",
        "C7 P8 P13",
        "T7 C11 T13",
    ];
    for (columna, cartas) in mesa.columnas.iter_mut().zip(columnas) {
        columna.vistas = fila(cartas);
    }
    comprobar(&mesa);
    assert!(matches!(buscar(&mesa, Reglas::CartaBlanca, Empeno::Mucho, &|| true), Salida::Si(_)));
}
