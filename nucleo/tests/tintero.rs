use nucleo::tintero::*;
use std::collections::HashMap;

/// Juega solo: a cada bola que se vaya a perder le pone la raya que aconsejan.
fn jugar_solo(numero: u64, nivel: Nivel) -> Tintero {
    let mut t = Tintero::new(numero, nivel);
    let mut espera = 0.0;
    while t.fin().is_none() {
        t.avanza(0.05);
        espera -= 0.05;
        if espera > 0.0 {
            continue;
        }
        for i in 0..t.bolas().len() {
            let en_camino = t.rayas().len() >= t.bolas().len();
            if en_camino {
                continue;
            }
            if let Some(Consejo::Raya { desde, hasta, .. }) = t.consejo(i, 0.25) {
                t.traza(desde, hasta);
            }
        }
        espera = 0.6;
    }
    t
}

/// El tablero en letras, para entender qué ha pasado.
fn dibujado(t: &Tintero) -> String {
    let mut texto = String::new();
    for y in 0..LADO {
        for x in 0..LADO {
            let dentro = |p: (f32, f32)| (p.0 as usize, p.1 as usize) == (x, y);
            let hoyo =
                t.hoyos().iter().find(|h| (h.en.0..h.en.0 + 2).contains(&x) && (h.en.1..h.en.1 + 2).contains(&y));
            texto.push(match t.celda(x, y) {
                _ if t.bolas().iter().any(|b| dentro(b.p)) => '@',
                _ if hoyo.is_some() => hoyo.map_or('?', |h| ['0', '1', '2', '3', '4'][h.color as usize]),
                Celda::Nada => '.',
                Celda::Muro => '#',
                Celda::Grieta(c) => ['g', 'a', 'b', 'c', 'd'][c as usize],
                Celda::Filtro(c) => ['?', 'p', 'q', 'r', 's'][c as usize],
                _ => '*',
            });
        }
        texto.push('\n');
    }
    texto
}

fn unidad(v: (f32, f32)) -> (f32, f32) {
    let l = v.0.hypot(v.1);
    (v.0 / l, v.1 / l)
}

/// Un tablero con esas bolas ya en la mesa: dónde están, lo que corren y su color.
fn con_bolas(numero: u64, nivel: Nivel, bolas: &[(Punto, Punto, Color)]) -> Tintero {
    let n = |x: f32| (x * 1000.0).round() as i64;
    let mut texto = format!("{numero} {} 99000 99000 {} 0 0 0 1 1 0 r", nivel as u8, nivel.bolas() - bolas.len());
    for (p, v, color) in bolas {
        texto += &format!(" {},{},{},{},{}", n(p.0), n(p.1), n(v.0), n(v.1), *color as u8);
    }
    Tintero::leido(&texto).expect("se entiende")
}

/// Un sitio despejado de ese nivel: alrededor no hay nada hasta esa distancia.
fn despejado(nivel: Nivel, lejos: f32) -> (u64, (f32, f32)) {
    for numero in 0..200 {
        let t = Tintero::new(numero, nivel);
        for i in 0..LADO * LADO {
            let c = ((i % LADO) as f32 + 0.5, (i / LADO) as f32 + 0.5);
            let hoyos = t.hoyos().iter().all(|h| (h.centro().0 - c.0).hypot(h.centro().1 - c.1) > lejos + BOCA);
            let muros = (0..LADO * LADO).all(|j| {
                let d = ((j % LADO) as f32 + 0.5 - c.0).hypot((j / LADO) as f32 + 0.5 - c.1);
                d > lejos + 0.8 || t.celda(j % LADO, j / LADO) == Celda::Nada
            });
            if hoyos && muros {
                return (numero, c);
            }
        }
    }
    panic!("no hay sitio en {nivel:?}");
}

/// Dos bolas que se dan se reparten el impulso: la parada sale disparada y la otra casi se queda.
#[test]
fn las_bolas_se_pasan_el_impulso() {
    let nivel = Nivel::Tranquilo;
    let (numero, c) = despejado(nivel, 1.6);
    let bolas = [((c.0 - 1.2, c.1), (3.0, 0.0), Color::Fucsia), ((c.0, c.1), (0.01, 0.0), Color::Celeste)];
    let mut t = con_bolas(numero, nivel, &bolas);
    let mut golpe = None;
    for _ in 0..80 {
        let antes: Vec<Bola> = t.bolas().to_vec();
        if t.avanza(1.0 / 120.0).iter().any(|s| matches!(s, Suceso::Chocan(..))) {
            golpe = Some((antes, t.bolas().to_vec()));
            break;
        }
    }
    let (antes, luego) = golpe.expect("se dan");
    let suma = |b: &[Bola]| b[0].v.0 + b[1].v.0;
    assert!((suma(&antes) - suma(&luego)).abs() < 0.06, "{antes:?} {luego:?}");
    assert!(luego[1].v.0 > antes[0].v.0 * 0.9 && luego[0].v.0 < luego[1].v.0 * 0.5, "{antes:?} {luego:?}");
    // Y ninguna se queda quieta.
    t.avanza(1.0);
    assert!(t.bolas().iter().all(|b| b.v.0.hypot(b.v.1) > 2.0), "{:?}", t.bolas());
}

/// El embudo dobla a la que pasa por el borde, y a la que entra le da vueltas hasta que cae.
#[test]
fn los_hoyos_tiran_de_las_bolas() {
    for nivel in [Nivel::Tranquilo, Nivel::Agil] {
        // Uno sin muros alrededor, que no la devuelvan.
        let (numero, h, hoyo) = (0..200)
            .find_map(|numero| {
                let t = Tintero::new(numero, nivel);
                let solo = |h: &Hoyo| {
                    (0..LADO * LADO).all(|i| {
                        let d = ((i % LADO) as f32 + 0.5 - h.centro().0, (i / LADO) as f32 + 0.5 - h.centro().1);
                        d.0.hypot(d.1) > 2.4 || t.celda(i % LADO, i / LADO) == Celda::Nada
                    })
                };
                let h = t.hoyos().iter().position(solo)?;
                Some((numero, h, t.hoyos()[h]))
            })
            .expect("hay alguno");
        let (c, rapida) = (hoyo.centro(), if nivel == Nivel::Agil { 4.1 } else { 3.0 });
        for (de_lado, cae) in [(0.0, true), (0.45, true), (0.64, true), (0.85, false), (-0.85, false)] {
            let bola = ((c.0 - 0.9, c.1 + de_lado), (rapida, 0.0), hoyo.color);
            let mut t = con_bolas(numero, nivel, &[bola]);
            let mut dentro = None;
            let (mut giro, mut antes) = (0.0f32, 0.0f32);
            for _ in 0..600 {
                let sucesos = t.avanza(1.0 / 120.0);
                dentro = dentro.or(sucesos.iter().find_map(|s| match s {
                    Suceso::Emboca { hoyo, .. } => Some(*hoyo),
                    _ => None,
                }));
                let Some(b) = t.bolas().first().filter(|b| (b.p.0 - c.0).hypot(b.p.1 - c.1) < 1.3) else { break };
                let ahora = b.v.1.atan2(b.v.0);
                giro += (ahora - antes).abs().min(std::f32::consts::TAU - (ahora - antes).abs());
                antes = ahora;
            }
            println!("{nivel:?} a {de_lado}: {dentro:?}, gira {giro:.2}");
            assert_eq!(dentro, cae.then_some(h), "{nivel:?} a {de_lado}");
            assert!(de_lado == 0.0 || giro > 0.12, "{nivel:?} a {de_lado}: {giro}");
            assert_eq!(t.caidas().len(), usize::from(cae));
        }
    }
}

/// Cuesta abajo se corre más; cuesta arriba se frena y, si es larga, se da la vuelta.
#[test]
fn las_cuestas_empujan() {
    let mut vistas = 0;
    for numero in 0..80 {
        let t = Tintero::new(numero, Nivel::Suelto);
        // Un sitio con cuesta tres casillas seguidas hacia donde empuja, y a los lados.
        let Some((x, y, d)) = (0..LADO * LADO).find_map(|i| {
            let (x, y) = (i % LADO, i / LADO);
            let Celda::Cuesta(dx, dy) = t.celda(x, y) else { return None };
            let en = |k: i8| t.celda((x as i8 + dx * k) as usize, (y as i8 + dy * k) as usize);
            (1..4).all(|k| en(k) == Celda::Cuesta(dx, dy)).then_some((x, y, (dx as f32, dy as f32)))
        }) else {
            continue;
        };
        vistas += 1;
        let p = (x as f32 + 0.5 + d.0 * 1.5, y as f32 + 0.5 + d.1 * 1.5);
        let a_favor = |t: &Tintero| t.bolas()[0].v.0 * d.0 + t.bolas()[0].v.1 * d.1;
        let mut baja = con_bolas(numero, Nivel::Suelto, &[(p, (d.0 * 3.5, d.1 * 3.5), Color::Gris)]);
        baja.avanza(0.3);
        assert!(a_favor(&baja) > 4.3, "{}", a_favor(&baja));
        let mut sube = con_bolas(numero, Nivel::Suelto, &[(p, (-d.0 * 1.5, -d.1 * 1.5), Color::Gris)]);
        sube.avanza(0.8);
        assert!(a_favor(&sube) > 0.5, "{}", a_favor(&sube));
    }
    assert!(vistas > 5, "{vistas}");
}

/// Se ven ir de un sitio a otro sin saltos, aunque los cuadros no cuadren con los pasos.
#[test]
fn el_movimiento_es_continuo() {
    let nivel = Nivel::Vertigo;
    let (numero, c) = despejado(nivel, 1.6);
    let mut t = con_bolas(numero, nivel, &[((c.0 - 1.4, c.1), (5.4, 0.0), Color::Gris)]);
    t.avanza(1.0 / 100.0);
    let mut x = t.donde(0).0;
    for _ in 0..30 {
        t.avanza(1.0 / 75.0);
        let ahora = t.donde(0).0;
        assert!((ahora - x - 5.4 / 75.0).abs() < 0.004, "{}", ahora - x);
        x = ahora;
    }
}

/// La tinta redondea las esquinas que deja un ratón con prisa, y acaba donde se suelta.
#[test]
fn la_pluma_redondea() {
    let mut t = Tintero::new(0, Nivel::Tranquilo);
    t.apoya((4.0, 4.0));
    for p in [(5.0, 4.0), (5.0, 5.0), (6.0, 5.0)] {
        t.sigue(p);
    }
    assert!(t.levanta());
    let puntos = &t.rayas()[0].puntos;
    assert_eq!((puntos[0], *puntos.last().unwrap()), ((4.0, 4.0), (6.0, 5.0)));
    for w in puntos.windows(3) {
        let (a, b) = (unidad((w[1].0 - w[0].0, w[1].1 - w[0].1)), unidad((w[2].0 - w[1].0, w[2].1 - w[1].1)));
        assert!(a.0 * b.0 + a.1 * b.1 > 0.75, "esquina en {:?}", w[1]);
    }
}

#[test]
fn los_tableros_estan_enteros() {
    let mut vistos = HashMap::new();
    for nivel in Nivel::TODOS {
        for numero in 0..60 {
            let t = Tintero::new(numero, nivel);
            assert!(!t.entradas().is_empty());
            assert_eq!(t.cola().len(), nivel.bolas());
            for c in t.cola() {
                assert!(*c == Color::Gris || t.hoyos().iter().any(|h| h.color == *c), "{nivel:?} {numero}: {c:?}");
            }
            for h in t.hoyos() {
                for (x, y) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let (x, y) = (h.en.0 + x, h.en.1 + y);
                    assert_eq!(t.celda(x, y), Celda::Nada, "{nivel:?} {numero}: hoyo en {x} {y}");
                }
            }
            for i in 0..LADO {
                for (x, y) in [(i, 0), (i, LADO - 1), (0, i), (LADO - 1, i)] {
                    assert_eq!(t.celda(x, y), Celda::Muro);
                }
            }
            *vistos.entry(nivel as u8).or_insert(0) += 1;
            // Lo mismo con el mismo número.
            assert!(t == Tintero::new(numero, nivel));
        }
    }
    assert_eq!(vistos.len(), 5);
}

#[test]
fn se_pueden_ganar() {
    std::thread::scope(|s| {
        for nivel in Nivel::TODOS {
            s.spawn(move || {
                let cuantos = 12;
                let (mut ganados, mut puntos, mut perdidos) = (0u64, 0u64, Vec::new());
                for numero in 0..cuantos {
                    let t = jugar_solo(numero, nivel);
                    match t.fin() {
                        Some(None) => {
                            ganados += 1;
                            puntos += u64::from(t.puntos());
                            assert_eq!(t.metidas() as usize, nivel.bolas());
                        }
                        fin => {
                            perdidos.push((numero, fin, t.metidas()));
                            println!("{nivel:?} {numero} {fin:?} {:?}\n{}", t.bolas(), dibujado(&t));
                        }
                    }
                }
                println!(
                    "{nivel:?}: {ganados} de {cuantos}, {} puntos de media; {perdidos:?}",
                    puntos / ganados.max(1)
                );
                assert!(ganados * 10 >= cuantos * 5, "{nivel:?}: {ganados}");
            });
        }
    });
}

#[test]
fn se_guarda_y_se_sigue() {
    for nivel in Nivel::TODOS {
        let mut t = Tintero::new(7, nivel);
        assert_eq!(Tintero::leido(&t.escrito()).as_ref().map(|t| t.escrito()), Some(t.escrito()));
        for _ in 0..40 {
            t.avanza(0.5);
            if t.fin().is_some() {
                break;
            }
            let otra = Tintero::leido(&t.escrito()).expect("se entiende");
            assert_eq!(otra.escrito(), t.escrito());
            assert_eq!(otra.bolas().len(), t.bolas().len());
        }
    }
    // Las de antes guardaban un dato más por bola.
    let vieja = Tintero::leido("7 0 99000 9000 2 0 0 0 1 1 0 r 8500,8500,1000,0,1,1000").expect("se entiende");
    assert_eq!(vieja.bolas().len(), 1);
    for malo in ["", "7", "7 9 1 1 1 1 1 1 1 1 1 r", "7 0 1 1 99 0 0 0 1 1 1 r", "7 0 1000 1000 3 0 0 0 1 1 0 r0"] {
        assert!(Tintero::leido(malo).is_none(), "{malo}");
    }
}

/// Una bola nunca atraviesa un muro ni se sale, por mucho que ruede.
#[test]
fn nadie_atraviesa_los_muros() {
    for nivel in Nivel::TODOS {
        for numero in 0..12 {
            let mut t = Tintero::new(numero, nivel);
            while t.fin().is_none() {
                t.avanza(0.02);
                for b in t.bolas() {
                    let celda = t.celda(b.p.0 as usize, b.p.1 as usize);
                    assert!(!matches!(celda, Celda::Muro | Celda::Grieta(_) | Celda::Pintura(_)), "{nivel:?} {numero}");
                    assert!(b.v.0.hypot(b.v.1) < 13.1, "{b:?}");
                }
            }
        }
    }
}

/// Una raya devuelve la bola como un espejo, y se borra.
#[test]
fn las_rayas_rebotan_y_se_borran() {
    let mut t = Tintero::new(0, Nivel::Tranquilo);
    while t.bolas().is_empty() {
        t.avanza(0.05);
    }
    let b = t.bolas()[0];
    let u = unidad(b.v);
    let medio = (b.p.0 + u.0 * 0.9, b.p.1 + u.1 * 0.9);
    t.traza((medio.0 - u.1, medio.1 + u.0), (medio.0 + u.1, medio.1 - u.0));
    assert_eq!(t.rayas().len(), 1);
    let sucesos = t.avanza(0.5);
    assert!(sucesos.iter().any(|s| matches!(s, Suceso::Rebota(_))), "{sucesos:?}");
    assert!(t.rayas().is_empty());
    let borradas = t.borradas();
    assert!(borradas.len() == 1 && borradas[0].golpe.is_some());
    let d = unidad(t.bolas()[0].v);
    assert!(d.0 * u.0 + d.1 * u.1 < -0.95, "{d:?} {u:?}");
    // Un garabato de nada no es una raya.
    t.apoya((5.0, 5.0));
    assert!(!t.levanta() && t.rayas().is_empty());
}

/// Borrar la que se está dibujando levanta la pluma, y un punto suelto no se lleva por delante la más vieja.
#[test]
fn la_pluma_no_toca_las_otras_rayas() {
    let mut t = Tintero::new(0, Nivel::Tranquilo);
    t.traza((3.0, 3.0), (6.0, 3.0));
    let entera = t.rayas()[0].puntos.clone();
    t.apoya((3.0, 9.0));
    t.sigue((6.0, 9.0));
    assert!(t.borra((4.5, 9.0)) && !t.dibujando());
    t.sigue((12.0, 12.0));
    assert_eq!((t.rayas().len(), &t.rayas()[0].puntos), (1, &entera));
    for i in 0..30 {
        t.traza((3.0, 4.0 + i as f32 * 0.3), (6.0, 4.0 + i as f32 * 0.3));
    }
    let n = t.rayas().len();
    t.apoya((10.0, 10.0));
    assert!(!t.levanta());
    assert_eq!((n, t.rayas().len()), (20, 20));
}
