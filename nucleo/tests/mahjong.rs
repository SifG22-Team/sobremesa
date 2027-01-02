use nucleo::baraja::Azar;
use nucleo::mahjong::{Estorbo, Ficha, Forma, Mahjong, Motivo, Salida, CARAS, TOTAL};
use std::time::{Duration, Instant};

#[test]
fn cada_forma_tiene_sus_144_fichas_bien_apoyadas() {
    for forma in Forma::TODAS {
        let m = Mahjong::new(1, forma);
        let huecos = m.huecos();
        assert_eq!(huecos.len(), TOTAL, "{forma:?}");
        for (i, h) in huecos.iter().enumerate() {
            for o in &huecos[i + 1..] {
                let choca = h.z == o.z && (h.x - o.x).abs() < 2 && (h.y - o.y).abs() < 2;
                assert!(!choca, "{forma:?}: {h:?} y {o:?} están en el mismo sitio");
            }
            // Debajo de cada esquina hay otra ficha.
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let (x, y) = (h.x + dx, h.y + dy);
                let pisa = |o: &&nucleo::mahjong::Hueco| {
                    o.z == h.z - 1 && (o.x..o.x + 2).contains(&x) && (o.y..o.y + 2).contains(&y)
                };
                assert!(h.z == 0 || huecos.iter().any(|o| pisa(&o)), "{forma:?}: {h:?} está en el aire");
            }
        }
        // Cuatro de cada, y una de cada flor y de cada estación.
        for cara in 0..CARAS {
            let hay = (0..TOTAL).filter(|i| m.ficha(*i) == Ficha::new(cara)).count();
            assert_eq!(hay, if cara < 34 { 4 } else { 1 });
        }
    }
}

#[test]
fn todas_las_partidas_tienen_salida() {
    for forma in Forma::TODAS {
        for numero in 0..100 {
            let mut m = Mahjong::new(numero, forma);
            assert_eq!(m.hasta_la_salida(), 0);
            let camino = m.camino().expect("se sabe cómo acabar").to_vec();
            for p in camino {
                assert!(m.quitar(p), "{forma:?} {numero}");
                assert!(m.camino().is_some());
            }
            assert!(m.ganada() && m.faltan() == 0 && !m.atascada());
        }
        // Y el mismo número da siempre la misma.
        let caras = |m: Mahjong| (0..TOTAL).map(|i| m.ficha(i).cara()).collect::<Vec<_>>();
        assert_eq!(caras(Mahjong::new(7, forma)), caras(Mahjong::new(7, forma)));
        assert_ne!(caras(Mahjong::new(7, forma)), caras(Mahjong::new(8, forma)));
    }
}

#[test]
fn solo_se_cogen_las_libres() {
    let m = Mahjong::new(3, Forma::Tortuga);
    let en = |x, y, z| m.huecos().iter().position(|h| (h.x, h.y, h.z) == (x, y, z)).unwrap();
    // La de arriba del todo, las de las puntas y los extremos de cada fila.
    for i in [en(13, 7, 4), en(0, 7, 0), en(28, 7, 0), en(2, 0, 0), en(24, 14, 0)] {
        assert!(m.libre(i) && m.estorbo(i).is_none());
    }
    assert_eq!(m.estorbo(en(12, 6, 3)), Some(Estorbo::Encima));
    assert_eq!(m.estorbo(en(26, 7, 0)), Some(Estorbo::LosLados));
    assert_eq!(m.estorbo(en(4, 0, 0)), Some(Estorbo::LosLados));
    // La de la punta izquierda toca dos filas: las dos le tienen que dejar sitio.
    assert_eq!(m.estorbo(en(2, 6, 0)), Some(Estorbo::LosLados));
}

#[test]
fn las_flores_y_las_estaciones_casan_entre_si() {
    let f = Ficha::new;
    assert!(f(34).casa(f(37)) && f(38).casa(f(41)) && !f(37).casa(f(38)));
    assert!(f(0).casa(f(0)) && !f(0).casa(f(9)) && !f(27).casa(f(28)));
    assert_eq!(f(20).las_dos(), "los dos 3 de bambú");
    assert_eq!((f(9).marca(), f(29).marca(), f(31).marca()), (Some("1"), Some("O"), None));
    assert!(f(36).de_familia() && !f(33).de_familia());
}

#[test]
fn cuanto_mas_enterrada_mas_vale() {
    let m = Mahjong::new(4, Forma::Pulpo);
    assert_eq!((m.puntos(), m.racha(), m.ultimos_puntos()), (0, 0, 0));
    for numero in 0..40 {
        let mut m = Mahjong::new(numero, Forma::TODAS[numero as usize % 6]);
        let (mut suma, mut dobles) = (0, 0);
        for p in m.camino().unwrap().to_vec() {
            let (antes, ultima) = (m.puntos(), m.hechas().last().copied());
            let de_salida = m.hechas().is_empty();
            assert!(m.quitar(p));
            let vale = m.ultimos_puntos();
            assert_eq!(m.puntos(), antes + vale);
            assert!(vale >= 2);
            // Las que ya estaban a mano al empezar valen uno cada una.
            assert!(!de_salida || vale == 2);
            if ultima.is_some_and(|u| m.ficha(u.0).casa(m.ficha(p.0))) {
                assert!(vale > 4, "las cuatro iguales seguidas valen el doble");
                dobles += 1;
            }
            suma += vale;
            // Al volver atrás se pierde justo lo que se ganó.
            m.deshacer();
            assert_eq!(m.puntos(), antes);
            m.rehacer();
        }
        assert_eq!(m.puntos(), suma);
        assert!((250..4000).contains(&suma), "{numero}: {suma} puntos, {dobles} dobles");
    }
}

/// Los vientos seguidos valen 1, 4, 8 y 16 veces, aunque no sean el mismo.
#[test]
fn los_vientos_seguidos_se_multiplican() {
    let mut vistas = 0;
    for numero in 0..400 {
        let mut m = Mahjong::new(numero, Forma::Dragon);
        let vientos = |m: &Mahjong| m.parejas().into_iter().find(|p| m.ficha(p.0).familia() == 3);
        for veces in [1, 4, 8, 16] {
            let Some(p) = vientos(&m) else { break };
            let seguidos = m.racha();
            assert!(m.quitar(p));
            let sueltos = m.ultimos_puntos() - seguidos.min(5);
            assert!(sueltos >= 2 * veces && sueltos.is_multiple_of(veces), "{sueltos} por {veces}");
            vistas = vistas.max(veces);
        }
    }
    assert!(vistas >= 8);
}

#[test]
fn deshacer_y_rehacer_lo_dejan_igual() {
    let mut azar = Azar::new(5);
    let mut m = Mahjong::new(11, Forma::Dragon);
    let inicial = m.escrito();
    for _ in 0..20 {
        let p = m.parejas();
        assert!(m.quitar(p[azar.hasta(p.len())]));
    }
    let (lejos, camino) = (m.escrito(), m.camino().map(<[_]>::to_vec));
    while m.deshacer().is_some() {}
    assert_eq!(m.escrito(), inicial);
    assert!(m.camino().is_some());
    while m.rehacer().is_some() {}
    assert_eq!((m.escrito(), m.camino().map(<[_]>::to_vec)), (lejos.clone(), camino));
    m.tic();
    let otra = Mahjong::leido(&m.escrito()).unwrap();
    assert_eq!((otra.escrito(), otra.camino(), otra.segundos()), (m.escrito(), m.camino(), 1));
    for mal in ["", "3", "3 9 0", "3 0 x", "3 0 0 1-1", "3 0 0 500-2", "3 0 0 0-1 1"] {
        assert!(Mahjong::leido(mal).is_none(), "{mal}");
    }
}

/// Jugando a ciegas, lo que dice el buscador es verdad: si hay salida, lleva al final; y cada consejo la conserva.
#[test]
fn el_buscador_no_se_equivoca() {
    let tandas: Vec<_> =
        (0..6).map(|t| std::thread::spawn(move || (0..8).map(|n| a_ciegas(t * 8 + n)).collect())).collect();
    let partidas: Vec<Vec<[u32; 5]>> = tandas.into_iter().map(|t| t.join().unwrap()).collect();
    let suma = |k: usize| partidas.iter().flatten().map(|p| p[k]).sum::<u32>();
    let peor = partidas.iter().flatten().map(|p| p[4]).max().unwrap();
    println!(
        "con salida {}, sin ella {}, dudosas {}; lo que más, {peor} ms; a ciegas ganan {} de 48",
        suma(0),
        suma(1),
        suma(2),
        suma(3)
    );
    assert!(suma(2) * 4 < suma(0) + suma(1));
}

/// Veces con salida, sin ella y dudosas; si se gana, y lo que más ha tardado.
fn a_ciegas(numero: u64) -> [u32; 5] {
    let (mut si, mut no, mut dudosas, mut peor) = (0, 0, 0, Duration::ZERO);
    let mut azar = Azar::new(numero);
    let mut m = Mahjong::new(numero, Forma::TODAS[numero as usize % 6]);
    while !m.ganada() && !m.atascada() {
        let p = m.parejas();
        assert!(m.quitar(p[azar.hasta(p.len())]));
        let antes = Instant::now();
        let salida = m.buscar(3_000);
        peor = peor.max(antes.elapsed());
        match salida {
            Salida::Si(camino) => {
                assert_eq!(no, 0, "no se puede volver de un callejón");
                si += 1;
                m.apuntar(camino);
                assert!(m.camino().is_some(), "el camino no lleva al final");
            }
            Salida::No => {
                no += 1;
                assert!(m.camino().is_none() && m.hasta_la_salida() > 0);
            }
            Salida::Dudosa => dudosas += 1,
        }
    }
    let gana = m.ganada();
    if !gana {
        assert_eq!(m.buscar(10), Salida::No);
    }
    // Volviendo a donde había salida y siguiendo los consejos, se acaba.
    for _ in 0..m.hasta_la_salida() {
        m.deshacer();
    }
    while !m.ganada() {
        let (pareja, motivo) = m.consejos()[0];
        if motivo == Motivo::Todas {
            assert!((0..TOTAL).filter(|i| m.esta(*i) && m.ficha(*i).casa(m.ficha(pareja.0))).all(|i| m.libre(i)));
        }
        assert!(m.quitar(pareja) && m.camino().is_some());
    }
    [si, no, dudosas, u32::from(gana), peor.as_millis() as u32]
}
