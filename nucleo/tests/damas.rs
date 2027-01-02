use nucleo::busca_damas::{consejo, motivo, pensar, Motivo};
use nucleo::damas::{Damas, Final, Posicion, Reglas};

fn cuantas(p: &Posicion, hondo: u32) -> u64 {
    let v = p.legales();
    if hondo == 1 {
        return v.len() as u64;
    }
    v.iter().map(|j| cuantas(&p.tras(j), hondo - 1)).sum()
}

/// Los números conocidos de las damas inglesas desde el principio.
#[test]
fn salen_todas_las_inglesas() {
    let p = Posicion::inicial(Reglas::Inglesas);
    for (hondo, total) in [(1, 7), (2, 49), (3, 302), (4, 1469), (5, 7361), (6, 36_768), (7, 179_740), (8, 845_931)] {
        assert_eq!(cuantas(&p, hondo), total, "a {hondo}");
    }
}

fn dibujo(d: &str, reglas: Reglas) -> Posicion {
    Posicion::de_dibujo(d, true, reglas).unwrap()
}

#[test]
fn en_las_espanolas_se_come_lo_mas_que_se_pueda() {
    // A la derecha hay dos seguidas y a la izquierda una sola.
    let d = "........ ........ .....n.. ........ .n.n.... b.b..... ........ ........";
    let p = dibujo(d, Reglas::Espanolas);
    let v = p.legales();
    assert!(v.iter().all(|j| j.comidas.len() == 2), "{v:?}");
    let v = dibujo(d, Reglas::Inglesas).legales();
    assert!(v.iter().any(|j| j.comidas.len() == 1) && v.iter().any(|j| j.comidas.len() == 2));
    // Con las mismas, hay que comerse la dama.
    let p = dibujo("........ ........ ........ ........ .n.N.... ..b..... ........ ........", Reglas::Espanolas);
    let v = p.legales();
    assert_eq!(v.len(), 1);
    assert_eq!(v[0].comidas, [27]);
    // El peón no come hacia atrás.
    let p = dibujo("........ ........ ........ ........ ..b..... .n...... ........ ........", Reglas::Espanolas);
    assert!(!p.hay_que_comer());
}

#[test]
fn la_dama_vuela_solo_en_las_espanolas() {
    let d = "........ ........ ........ ....n... ........ ........ ........ B.......";
    let v = dibujo(d, Reglas::Espanolas).legales();
    // Desde a1 salta la de e5 y cae en f6, g7 o h8.
    assert_eq!(v.iter().map(|j| j.a()).collect::<Vec<_>>(), [45, 54, 63]);
    let v = dibujo(d, Reglas::Inglesas).legales();
    assert_eq!(v.iter().map(|j| (j.a(), j.comidas.len())).collect::<Vec<_>>(), [(9, 0)]);
}

#[test]
fn el_peon_que_corona_comiendo_se_para() {
    let p = dibujo("........ ..n.n... .b...... ........ ........ ........ ........ ........", Reglas::Espanolas);
    let v = p.legales();
    assert_eq!((v.len(), v[0].a(), v[0].comidas.len()), (1, 59, 1));
    let q = p.tras(&v[0]);
    assert!(q.en(59).unwrap().dama && q.quedan(false) == (1, 0));
}

#[test]
fn se_acaba_sin_piezas_o_sin_salida() {
    let p = dibujo("........ ........ ........ ........ ........ ..n..... .b...... ........", Reglas::Espanolas);
    let mut d = Damas::desde(1, p, 3, true);
    let j = pensar(&d).unwrap();
    assert!(d.jugar(&j));
    assert_eq!(d.acabada(), Some(Final::Gana { blancas: true, sin_piezas: true }));
    // Las negras no pueden mover: la única que tienen está tapada.
    let p = Posicion::de_dibujo(
        "........ ........ ........ ........ .......n ......b. .....b.. ........",
        false,
        Reglas::Inglesas,
    );
    let d = Damas::desde(1, p.unwrap(), 3, true);
    assert_eq!(d.acabada(), Some(Final::Gana { blancas: true, sin_piezas: false }));
}

#[test]
fn se_deshace_se_rehace_y_se_guarda() {
    for (i, reglas) in Reglas::TODAS.into_iter().enumerate() {
        let mut d = Damas::new(40 + i as u64, reglas, 1, i == 0);
        while d.acabada().is_none() && d.hechas().len() < 60 {
            let j = pensar(&d).unwrap();
            assert!(d.jugar(&j));
            d.tic();
        }
        assert_eq!(Damas::leido(&d.escrito()).map(|l| l.escrito()), Some(d.escrito()));
        let (antes, n) = (*d.posicion(), d.deshacer());
        assert!(n > 0 && n <= 2);
        assert_eq!(d.rehacer().len(), n);
        assert_eq!(d.posicion(), &antes);
    }
}

/// Cada nivel contra el de abajo. Lo que no acaba pronto se decide por las piezas.
fn se_nota(reglas: Reglas, bajo: u8) {
    let enfrenta = |n: u64| {
        let alto_blancas = n.is_multiple_of(2);
        let mut d = Damas::new(70 + n, reglas, bajo, true);
        while d.acabada().is_none() && d.hechas().len() < 90 {
            d.nivel = bajo + u8::from(d.posicion().turno_blancas == alto_blancas);
            let j = pensar(&d).unwrap();
            d.jugar(&j);
        }
        let fuerza = |blancas| {
            let (peones, damas) = d.posicion().quedan(blancas);
            (peones + 3 * damas) as i32
        };
        match d.acabada() {
            Some(Final::Gana { blancas, .. }) => i32::from(blancas == alto_blancas) * 2 - 1,
            Some(_) => 0,
            None => (fuerza(alto_blancas) - fuerza(!alto_blancas)).signum(),
        }
    };
    let puntos: i32 = (0..4).map(enfrenta).sum();
    println!("{reglas:?}, {} contra {bajo}: {puntos} de 4", bajo + 1);
    assert!(puntos > 0, "{reglas:?}: el {} no le gana al {bajo}", bajo + 1);
}

#[test]
fn en_las_espanolas_se_notan_los_niveles() {
    se_nota(Reglas::Espanolas, 1);
    se_nota(Reglas::Espanolas, 2);
}

#[test]
fn en_las_inglesas_se_notan_los_niveles() {
    se_nota(Reglas::Inglesas, 1);
    se_nota(Reglas::Inglesas, 2);
}

#[test]
fn las_pistas_dicen_por_que() {
    let p = dibujo("........ ........ ........ ........ ...n.... ..b..... ........ b.......", Reglas::Espanolas);
    let j = p.legales().remove(0);
    assert_eq!(motivo(&p, &j), Motivo::Gana);
    let d = Damas::new(1, Reglas::Espanolas, 1, true);
    let (j, m) = consejo(&d).unwrap();
    assert!(j.comidas.is_empty() && matches!(m, Motivo::Apoya | Motivo::Avanza | Motivo::Entrega), "{m:?}");
}
