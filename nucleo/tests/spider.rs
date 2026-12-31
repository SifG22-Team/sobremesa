use nucleo::baraja::{Azar, Carta};
use nucleo::partida::{Jugada, Mesa, Partida, Reglas, Sitio};
use nucleo::salida::{buscar, con_salida, Empeno, Salida};

const TODAS: [Reglas; 3] = [Reglas::Spider { palos: 1 }, Reglas::Spider { palos: 2 }, Reglas::Spider { palos: 4 }];

fn cartas(mesa: &Mesa) -> Vec<Carta> {
    let columnas = mesa.columnas.iter().flat_map(|c| c.tapadas.iter().chain(&c.vistas));
    mesa.mazo.iter().chain(mesa.bases.iter().flatten()).chain(columnas).copied().collect()
}

/// Lo que tiene que cumplirse siempre, pase lo que pase.
fn comprobar(p: &Partida, palos: usize) {
    let mesa = p.mesa();
    let mut indices: Vec<usize> = cartas(mesa).iter().map(|c| c.indice()).collect();
    indices.sort();
    assert!(indices.into_iter().eq(0..104), "faltan cartas o hay alguna repetida");
    let mut caras = [0; 52];
    cartas(mesa).iter().for_each(|c| caras[c.cara()] += 1);
    assert!(caras.iter().all(|&n| n == 0 || n == 8 / palos), "hay cartas de más");
    assert!(mesa.descarte.is_empty() && mesa.mazo.len().is_multiple_of(10));
    for c in &mesa.columnas {
        assert!(!c.vistas.is_empty() || c.tapadas.is_empty(), "columna sin destapar");
    }
    for b in &mesa.bases {
        assert!(b.is_empty() || b.len() == 13);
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
fn el_reparto_es_el_del_spider() {
    for (reglas, palos) in TODAS.into_iter().zip([1, 2, 4]) {
        for numero in 0..100 {
            let p = Partida::new(numero, reglas);
            comprobar(&p, palos);
            assert_eq!((p.mesa().mazo.len(), p.puntos()), (50, 500));
            for (i, c) in p.mesa().columnas.iter().enumerate() {
                assert_eq!((c.tapadas.len(), c.vistas.len()), (if i < 4 { 5 } else { 4 }, 1));
            }
        }
        assert_ne!(Partida::new(7, reglas).mesa(), Partida::new(8, reglas).mesa());
    }
}

#[test]
fn jugando_al_azar_no_se_rompe_y_se_deshace_entera() {
    for (reglas, palos) in TODAS.into_iter().zip([1, 2, 4]) {
        for numero in 0..40 {
            let mut p = Partida::new(numero, reglas);
            let mut azar = Azar::new(numero + 1000);
            let mut pasos = vec![(p.mesa().clone(), p.puntos())];
            for _ in 0..200 {
                let lista = permitidas(&p);
                if lista.is_empty() {
                    break;
                }
                assert!(p.jugar(lista[azar.hasta(lista.len())]));
                comprobar(&p, palos);
                pasos.push((p.mesa().clone(), p.puntos()));
                p.tic();
            }
            let q = Partida::leida(&p.escrita()).expect("se lee lo que se escribe");
            assert_eq!((q.mesa(), q.puntos(), q.segundos()), (p.mesa(), p.puntos(), p.segundos()));
            assert_eq!((q.reglas, q.escrita()), (reglas, p.escrita()));
            while let Some((mesa, puntos)) = pasos.pop() {
                assert_eq!((p.mesa(), p.puntos()), (&mesa, puntos));
                assert_eq!(p.deshacer(), !pasos.is_empty());
            }
        }
    }
    for malo in ["5 spider 3 0 500", "5 spider", "5 spider 1 0 500 0/500:C0>C10>1", "5 spider 1 0 500 0/500:B0>C1>1"] {
        assert!(Partida::leida(malo).is_none(), "ha colado «{malo}»");
    }
}

#[test]
fn solo_se_mueven_juntas_las_del_mismo_palo() {
    let mut vistas = [0; 2];
    for numero in 0..60 {
        let mut p = Partida::new(numero, Reglas::Spider { palos: 2 });
        let mut azar = Azar::new(numero);
        for _ in 0..60 {
            for i in 0..10 {
                let columna = &p.mesa().columnas[i].vistas;
                for n in 2..=columna.len() {
                    let tira = &columna[columna.len() - n..];
                    let seguidas = tira.windows(2).all(|c| c[0].valor() == c[1].valor() + 1);
                    let iguales = tira.iter().all(|c| c.palo() == tira[0].palo());
                    assert_eq!(p.coger(Sitio::Columna(i), n).is_some(), seguidas && iguales, "{tira:?}");
                    vistas[usize::from(iguales)] += usize::from(seguidas);
                }
            }
            let lista = permitidas(&p);
            if lista.is_empty() {
                break;
            }
            p.jugar(lista[azar.hasta(lista.len())]);
        }
    }
    assert!(vistas.iter().all(|&n| n > 100), "han salido pocas: {vistas:?}");
}

#[test]
fn con_una_columna_vacia_no_se_reparte() {
    let (numero, jugadas) = con_salida(0, TODAS[0]);
    let mut p = Partida::new(numero, TODAS[0]);
    let mut veces = 0;
    for j in jugadas {
        let vacia = p.mesa().columnas.iter().any(|c| c.vistas.is_empty());
        assert_eq!(p.vale(Jugada::Robar), !vacia && !p.mesa().mazo.is_empty());
        veces += usize::from(vacia && !p.mesa().mazo.is_empty());
        p.jugar(j);
    }
    assert!(veces > 0, "en esta partida no se ha vaciado ninguna columna a tiempo");
}

/// La prueba de fuego: lo que dice el buscador se juega con las reglas de verdad y tiene que ganar.
#[test]
fn las_salidas_ganan_de_verdad() {
    std::thread::scope(|s| {
        for (reglas, palos) in TODAS.into_iter().zip([1, 2, 4]) {
            s.spawn(move || {
                let mut desde = 0;
                for _ in 0..12 {
                    let (numero, jugadas) = con_salida(desde, reglas);
                    let mut p = Partida::new(numero, reglas);
                    for (i, &j) in jugadas.iter().enumerate() {
                        assert!(p.jugar(j), "partida {numero}, jugada {i}: {j:?} no vale");
                        comprobar(&p, palos);
                    }
                    assert!(p.ganada(), "partida {numero} sin ganar");
                    assert_eq!(p.puntos(), 500 + 800 - jugadas.len() as i32);
                    assert!(!p.jugar(Jugada::Robar) && !p.deshacer());
                    desde = numero + 1;
                }
            });
        }
    });
}

#[test]
fn a_mitad_de_partida_tambien_encuentra_la_salida() {
    let (numero, jugadas) = con_salida(100, TODAS[1]);
    let mut p = Partida::new(numero, TODAS[1]);
    for &j in &jugadas[..jugadas.len() / 2] {
        p.jugar(j);
    }
    let Salida::Si(resto) = buscar(p.mesa(), TODAS[1], Empeno::Mucho, &|| true) else {
        panic!("había salida y no la ve")
    };
    resto.iter().for_each(|&j| assert!(p.jugar(j)));
    assert!(p.ganada());
}

/// Sin nada por repartir y sin jugadas útiles, puede asegurar que no hay manera. Y nunca lo asegura si la había.
#[test]
fn cuando_dice_que_no_es_que_no() {
    let mut noes = 0;
    for numero in 0..40 {
        let mut p = Partida::new(numero, TODAS[2]);
        let mut azar = Azar::new(numero);
        while !p.mesa().mazo.is_empty() {
            let lista = permitidas(&p);
            let Some(&j) = lista.get(azar.hasta(lista.len().max(1))) else { break };
            p.jugar(if p.vale(Jugada::Robar) { Jugada::Robar } else { j });
        }
        if buscar(p.mesa(), p.reglas, Empeno::Poco, &|| true) == Salida::No {
            noes += 1;
            // Se mira todo a lo bruto y tampoco sale nada.
            let (mut vistas, mut cola) = (vec![p.mesa().clone()], vec![p.clone()]);
            while let Some(q) = cola.pop() {
                for j in permitidas(&q) {
                    let mut r = q.clone();
                    r.jugar(j);
                    assert!(!r.ganada());
                    if !vistas.contains(r.mesa()) && vistas.len() < 400 {
                        vistas.push(r.mesa().clone());
                        cola.push(r);
                    }
                }
            }
        }
    }
    assert!(noes > 5, "solo {noes}");
}
