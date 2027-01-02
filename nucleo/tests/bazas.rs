//! Corazones y Picas: las reglas, y que los rivales jueguen con cabeza.

use nucleo::baraja::{Carta, Palo};
use nucleo::bazas::{rango, Accion, Bazas, Clase, Fase, Motivo};

/// Cuatro que juegan solos hasta el final. `listos` dice cuánto piensa cada uno.
fn jugar(numero: u64, clase: Clase, meta: i32, listos: [usize; 4]) -> Bazas {
    let mut b = Bazas::new(numero, clase, meta);
    while !b.acabada() {
        let accion = match b.turno() {
            Some(j) => b.pensar(listos[j]).expect("tiene el turno"),
            None => Accion::OtraMano,
        };
        assert!(b.hacer(accion), "no vale {accion:?}");
        assert!(b.manos_jugadas() < 60, "no se acaba nunca");
    }
    b
}

fn total(b: &Bazas) -> usize {
    let (mesa, _) = b.en_medio();
    mesa.len() + (0..4).map(|j| b.mano(j).len() + b.ganadas(j).len()).sum::<usize>()
}

#[test]
fn cada_mano_reparte_todo() {
    for clase in [Clase::Corazones, Clase::Picas] {
        for numero in 0..30 {
            let mut b = Bazas::new(numero, clase, 100);
            let mut vistas = 0;
            while b.manos_jugadas() < 3 && !b.acabada() {
                assert_eq!(total(&b), 52);
                let antes = b.clone();
                let accion = b.pensar(0).unwrap_or(Accion::OtraMano);
                if let (Accion::Jugar(c), Some(j)) = (accion, b.turno()) {
                    // Hay que seguir el palo si se puede.
                    let (mesa, _) = b.en_medio();
                    if let Some(p) = mesa.first().map(|c| c.palo()).filter(|p| *p != c.palo()) {
                        assert!(b.mano(j).iter().all(|c| c.palo() != p));
                    }
                    // Las que no valen no hacen nada.
                    for mala in antes.mano(j).iter().filter(|c| !antes.validas().contains(c)) {
                        assert!(!b.hacer(Accion::Jugar(*mala)) && b == antes);
                        vistas += 1;
                    }
                }
                assert!(b.hacer(accion));
            }
            assert!(vistas > 20);
            for (i, suma) in b.historia().iter().enumerate() {
                let suma: i32 = suma.iter().sum();
                if clase == Clase::Corazones {
                    assert!(suma == 26 || suma == 78, "la mano {i} suma {suma}");
                }
            }
        }
    }
}

#[test]
fn las_reglas_de_corazones() {
    let mut b = Bazas::new(5, Clase::Corazones, 100);
    assert_eq!(b.fase(), Fase::Pase(1));
    assert_eq!(b.turno(), Some(0));
    let mia = b.mano(0).to_vec();
    assert!(!b.hacer(Accion::Pasar([mia[0], mia[0], mia[1]])), "no se pasa dos veces la misma");
    assert!(b.hacer(Accion::Pasar([mia[0], mia[5], mia[12]])));
    while matches!(b.fase(), Fase::Pase(_)) {
        let otra = b.pensar(0).unwrap();
        b.hacer(otra);
    }
    for c in [mia[0], mia[5], mia[12]] {
        assert!(b.mano(1).contains(&c), "se pasan a la izquierda");
    }
    assert!(b.recibidas(0).unwrap().iter().all(|c| b.mano(0).contains(c)));
    // Sale el dos de tréboles y en la primera no caen puntos.
    assert_eq!(b.validas(), [Carta::new(2, Palo::Treboles)]);
    while b.ultima().is_none() {
        let otra = b.pensar(0).unwrap();
        b.hacer(otra);
    }
    let puntos = |c: &Carta| c.palo() == Palo::Corazones || *c == Carta::new(12, Palo::Picas);
    assert!(!b.ultima().unwrap().cartas.iter().any(puntos));
    // No se sale de corazones hasta que se rompen, salvo que no quede otra cosa.
    let mut vistas = 0;
    for numero in 0..40 {
        let mut b = Bazas::new(numero, Clase::Corazones, 100);
        while b.manos_jugadas() == 0 {
            if let (Fase::Juego, true, Some(j)) = (b.fase(), b.en_medio().0.is_empty(), b.turno()) {
                let solo_corazones = b.mano(j).iter().all(|c| c.palo() == Palo::Corazones);
                let puede = b.validas().iter().any(|c| c.palo() == Palo::Corazones);
                let tiene = b.mano(j).iter().any(|c| c.palo() == Palo::Corazones);
                assert_eq!(puede, tiene && (b.rotos() || solo_corazones));
                vistas += usize::from(tiene && !puede);
            }
            let otra = b.pensar(0).unwrap();
            b.hacer(otra);
        }
    }
    assert!(vistas > 30);
}

#[test]
fn las_cuentas_de_picas() {
    let mut vistas = [0; 4];
    for numero in 0..60 {
        let mut b = Bazas::new(numero, Clase::Picas, 300);
        let mut sobras = [0; 2];
        let mut antes = [0; 2];
        while !b.acabada() {
            let otra = b.pensar(0).unwrap_or(Accion::OtraMano);
            let manos = b.manos_jugadas();
            b.hacer(otra);
            if b.manos_jugadas() == manos {
                continue;
            }
            assert_eq!((0..4).map(|j| b.bazas(j)).sum::<u8>(), 13);
            for a in 0..2 {
                let apuesta = |j: usize| b.apuesta(j).unwrap() as i32;
                let (pide, hace) = (apuesta(a) + apuesta(a + 2), (b.bazas(a) + b.bazas(a + 2)) as i32);
                let mut suma = if hace >= pide { 10 * pide + hace - pide } else { -10 * pide };
                for j in [a, a + 2].into_iter().filter(|&j| apuesta(j) == 0) {
                    suma += if b.bazas(j) == 0 { 100 } else { -100 };
                    vistas[0] += 1;
                }
                sobras[a] += (hace - pide).max(0);
                if sobras[a] >= 10 {
                    (sobras[a], suma) = (sobras[a] - 10, suma - 100);
                    vistas[1] += 1;
                }
                vistas[2 + usize::from(hace >= pide)] += 1;
                assert_eq!(b.puntos()[a], antes[a] + suma);
                antes[a] += suma;
            }
            assert_eq!(b.sobras(), sobras);
        }
        assert_eq!((b.puntos()[0], b.puntos()[1]), (b.puntos()[2], b.puntos()[3]));
    }
    // Apuestas a cero, castigos, y parejas que cumplen y que no.
    assert!(vistas.iter().all(|v| *v > 5), "{vistas:?}");
}

/// Quien se lo piensa gana mucho más que quien juega a ojo, sentado en cualquier sitio.
#[test]
fn pensar_sirve() {
    let gana = |clase: Clase, meta: i32| {
        let partidas = 48;
        let hilos = 6;
        std::thread::scope(|s| {
            let tandas: Vec<_> = (0..hilos)
                .map(|h| {
                    s.spawn(move || {
                        let mut ganadas = 0;
                        for numero in (h..partidas).step_by(hilos as usize) {
                            let listos = [40, 1, if clase == Clase::Picas { 40 } else { 1 }, 1];
                            ganadas += u32::from(jugar(900 + numero, clase, meta, listos).ganada());
                        }
                        ganadas
                    })
                })
                .collect();
            tandas.into_iter().map(|t| t.join().unwrap()).sum::<u32>()
        }) as f32
            / partidas as f32
    };
    let (corazones, picas) = (gana(Clase::Corazones, 50), gana(Clase::Picas, 250));
    println!("pensando gana el {:.0} % en Corazones y el {:.0} % en Picas", corazones * 100.0, picas * 100.0);
    // Por suerte serían una de cada cuatro y una de cada dos.
    assert!(corazones > 0.42, "{corazones}");
    assert!(picas > 0.62, "{picas}");
}

#[test]
fn las_apuestas_se_suelen_cumplir() {
    let (mut cumplen, mut total, mut lejos) = (0, 0, 0);
    for numero in 0..40 {
        let b = jugar(numero, Clase::Picas, 200, [8; 4]);
        for suma in b.historia() {
            total += 2;
            cumplen += suma[..2].iter().filter(|puntos| **puntos > 0).count();
        }
        lejos += (0..4).map(|j| (b.apuesta(j).unwrap() as i32 - b.bazas(j) as i32).abs()).sum::<i32>();
    }
    println!("cumplen {cumplen} de {total}; de media se van {:.2} bazas", lejos as f32 / 160.0);
    assert!(cumplen * 100 / total >= 60);
}

#[test]
fn se_guarda_y_se_sigue() {
    for clase in [Clase::Corazones, Clase::Picas] {
        let mut b = Bazas::new(77, clase, 50);
        for paso in 0..170 {
            let accion = b.pensar(0).unwrap_or(Accion::OtraMano);
            if !b.hacer(accion) {
                break;
            }
            b.tic();
            if paso % 13 == 0 {
                assert_eq!(Bazas::leido(&b.escrito()).as_ref(), Some(&b));
            }
        }
    }
    for mal in [
        "",
        "1 corazones",
        "1 corazones 5 100 0 99",
        "1 corazones 5 100 0 p1.1.1",
        "2 picas 5 100 0",
        "1 picas 5 100 0 a14",
    ] {
        assert_eq!(Bazas::leido(mal), None, "{mal}");
    }
}

/// Los consejos dicen la verdad sobre lo que pasa en la mesa.
#[test]
fn los_motivos_son_ciertos() {
    let mut vistos = std::collections::BTreeMap::new();
    for clase in [Clase::Corazones, Clase::Picas] {
        for numero in 0..40 {
            let mut b = Bazas::new(numero, clase, 50);
            while b.manos_jugadas() < 2 && !b.acabada() {
                let Some((accion, motivo)) = b.consejo(4) else {
                    b.hacer(Accion::OtraMano);
                    continue;
                };
                *vistos.entry(format!("{motivo:?}").split('(').next().unwrap().to_owned()).or_insert(0) += 1;
                if let Accion::Jugar(c) = accion {
                    let (mesa, sale) = b.en_medio();
                    match motivo {
                        Motivo::PorDebajo(otra) => assert!(c.palo() == otra.palo() && rango(c) < rango(otra)),
                        Motivo::DeLaPareja(otra) => {
                            let i = mesa.iter().position(|m| *m == otra).unwrap();
                            assert_eq!((sale + i) % 4, (b.turno().unwrap() + 2) % 4);
                        }
                        Motivo::SoltarReina => assert_eq!(c, Carta::new(12, Palo::Picas)),
                        Motivo::Fallar => assert!(c.palo() == Palo::Picas && mesa[0].palo() != Palo::Picas),
                        Motivo::Unica => assert_eq!(b.validas(), [c]),
                        Motivo::SalirBaja => assert!(rango(c) < 10 && mesa.is_empty()),
                        _ => {}
                    }
                }
                assert!(b.hacer(accion));
            }
        }
    }
    println!("{vistos:?}");
    assert!(vistos.len() >= 20, "{vistos:?}");
}
