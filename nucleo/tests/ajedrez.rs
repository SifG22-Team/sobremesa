use nucleo::ajedrez::{Ajedrez, Clase, Final, Jugada, Posicion, NIVELES};
use nucleo::busca_ajedrez::{cambio, consejo, en_peligro, motivo, pensar, Motivo};

fn cuantas(p: &Posicion, hondo: u32) -> u64 {
    let v = p.legales();
    if hondo == 1 {
        return v.len() as u64;
    }
    v.into_iter().map(|j| cuantas(&p.tras(j), hondo - 1)).sum()
}

/// Los números que da por buenos todo el mundo. Si uno falla, hay alguna regla mal.
#[test]
fn salen_todas_las_jugadas_y_ninguna_mas() {
    let casos = [
        ("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1", 4, 197_281),
        ("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1", 3, 97_862),
        ("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1", 5, 674_624),
        ("r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1", 4, 422_333),
        ("rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8", 3, 62_379),
        ("r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10", 3, 89_890),
    ];
    std::thread::scope(|s| {
        for (fen, hondo, total) in casos {
            s.spawn(move || assert_eq!(cuantas(&Posicion::de_fen(fen).unwrap(), hondo), total, "{fen}"));
        }
    });
}

fn jugada(t: &str) -> Jugada {
    Jugada::leida(t).unwrap()
}

/// La clave que se va calculando tiene que ser la misma que la de la posición hecha de golpe.
#[test]
fn las_claves_cuadran() {
    let mut a = Ajedrez::new(1, 0, true);
    for t in "e2e4 d7d5 e4d5 e7e5 d5e6 f8b4 e6f7 e8f8 g1f3 g7g5 f1c4 g5g4 e1g1 g4f3 f7g8d".split(' ') {
        assert!(a.jugar(jugada(t)), "{t}");
    }
    let p = a.posicion();
    let igual = Posicion::de_fen("rnbq1kQr/ppp4p/8/8/1bB5/5p2/PPPP1PPP/RNBQ1RK1 b - - 0 8").unwrap();
    assert_eq!(p.clave(), igual.clave());
    assert_eq!(p, &igual);
}

#[test]
fn se_acaba_cuando_toca() {
    let partida = |jugadas: &str| {
        let mut a = Ajedrez::new(1, 0, true);
        for t in jugadas.split_whitespace() {
            assert!(a.jugar(jugada(t)), "{t}");
        }
        a
    };
    let a = partida("e2e4 e7e5 f1c4 b8c6 d1h5 g8f6 h5f7");
    assert_eq!(a.acabada(), Some(Final::Mate { blancas: true }));
    assert!(!a.clone().jugar(jugada("e8f7")));
    let a = partida("g1f3 g8f6 f3g1 f6g8 g1f3 g8f6 f3g1");
    assert_eq!(a.acabada(), None);
    let a = partida("g1f3 g8f6 f3g1 f6g8 g1f3 g8f6 f3g1 f6g8");
    assert_eq!(a.acabada(), Some(Final::Repetida));
    for (fen, sale) in [("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1", true), ("7k/8/6K1/8/8/8/8/8 b - - 0 1", false)] {
        assert_eq!(Posicion::de_fen(fen).unwrap().legales().is_empty(), sale);
    }
}

#[test]
fn se_deshace_se_rehace_y_se_guarda() {
    // Con negras, la primera del ordenador no se puede quitar.
    for con_blancas in [true, false] {
        let mut a = Ajedrez::new(7, 1, con_blancas);
        while a.hechas().len() < 21 && a.acabada().is_none() {
            let j = pensar(&a).unwrap();
            a.jugar(j);
            a.tic();
        }
        assert_eq!(Ajedrez::leido(&a.escrito()), Some(a.clone()));
        let antes = a.clone();
        assert!(a.se_puede_deshacer());
        let n = a.deshacer();
        assert!((1..=2).contains(&n) && a.me_toca());
        assert_eq!(a.rehacer().len(), n);
        assert_eq!(a.posicion(), antes.posicion());
        while a.se_puede_deshacer() {
            a.deshacer();
            assert!(a.me_toca());
        }
        assert_eq!(a.hechas().len(), usize::from(!con_blancas));
    }
    for mal in ["", "1 9 blancas 0", "1 2 rojas 0", "1 2 blancas 0 e2e5", "1 2 blancas 0 zz"] {
        assert_eq!(Ajedrez::leido(mal), None, "{mal}");
    }
}

/// Ve los mates, no regala piezas y cada nivel le gana al anterior.
#[test]
fn los_niveles_se_notan() {
    let p = Posicion::de_fen("r1bqkb1r/pppp1ppp/2n2n2/4p2Q/2B1P3/8/PPPP1PPP/RNB1K1NR w KQkq - 4 4").unwrap();
    assert_eq!(motivo(&p, jugada("h5f7")), Motivo::Mate);
    // Puntos del nivel alto contra el bajo, con los dos colores. Lo que no acaba en cien jugadas, por ventaja.
    let enfrenta = |bajo: u8, alto: u8, n: u64| {
        let mut puntos = 0;
        for alto_blancas in [true, false] {
            let mut a = Ajedrez::new(n, 0, true);
            while a.acabada().is_none() && a.hechas().len() < 120 {
                let mut b = a.clone();
                b.nivel = if a.posicion().blancas == alto_blancas { alto } else { bajo };
                a.jugar(pensar(&b).unwrap());
            }
            let gana = match a.acabada() {
                Some(Final::Mate { blancas }) => i32::from(blancas) * 2 - 1,
                Some(_) => 0,
                None => (a.posicion().ventaja() / 3).clamp(-1, 1),
            };
            puntos += if alto_blancas { gana } else { -gana };
        }
        puntos
    };
    std::thread::scope(|s| {
        let hilos = [(1, 2), (2, 3), (3, 4)].map(|(bajo, alto)| {
            let partidas: Vec<_> = (0..2).map(|n| s.spawn(move || enfrenta(bajo, alto, 100 + n))).collect();
            (bajo, alto, partidas)
        });
        for (bajo, alto, partidas) in hilos {
            let puntos: i32 = partidas.into_iter().map(|h| h.join().unwrap()).sum();
            println!("{alto} contra {bajo}: {puntos} de 4");
            assert!(puntos > 0, "el {alto} no le gana al {bajo}: {puntos}");
        }
    });
    assert_eq!(NIVELES, 5);
}

#[test]
fn las_pistas_dicen_por_que() {
    let de = |fen: &str| Posicion::de_fen(fen).unwrap();
    // Una dama colgando, un cambio de torres y un peón bien defendido.
    let p = de("4k3/8/8/3q4/8/2N5/8/4K3 w - - 0 1");
    assert_eq!((motivo(&p, jugada("c3d5")), cambio(&p, jugada("c3d5"))), (Motivo::Gana(Clase::Dama), 9));
    let p = de("3rk3/8/8/8/8/8/8/3RK3 w - - 0 1");
    assert_eq!(
        (motivo(&p, jugada("d1d8")), cambio(&p, jugada("d1d8"))),
        (Motivo::Cambia(Clase::Torre, Clase::Torre), 0)
    );
    let p = de("4k3/2p5/3p4/8/8/8/3R4/3K4 w - - 0 1");
    assert_eq!(cambio(&p, jugada("d2d6")), -4);
    assert!(en_peligro(&p, false).is_empty());
    // El caballo ataca a la dama y a la torre a la vez.
    let p = de("q3k3/8/8/1N6/8/8/8/4K3 w - - 0 1");
    assert!(matches!(motivo(&p, jugada("b5c7")), Motivo::Doble(..) | Motivo::Jaque));
    let p = Posicion::inicial();
    assert_eq!(motivo(&p, jugada("e2e4")), Motivo::Centro);
    assert_eq!(motivo(&p, jugada("g1f3")), Motivo::Saca(Clase::Caballo));
    let mut a = Ajedrez::new(1, 1, true);
    for t in "e2e4 e7e5 f1c4 b8c6 d1h5 g8f6".split(' ') {
        a.jugar(jugada(t));
    }
    assert_eq!(consejo(&a), Some((jugada("h5f7"), Motivo::Mate)));
}
