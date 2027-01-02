use nucleo::backgammon::{dados_de, Backgammon, Paso, Posicion, BARRA, FUERA};
use nucleo::busca_backgammon::{consejo, motivo, pensar, red, Motivo, PESOS};
use std::collections::HashSet;

/// Todas las maneras de acabar el turno yendo paso a paso, que es como mueve quien juega.
fn andando(p: Posicion, quien: usize, dados: &[u8], finales: &mut HashSet<Posicion>) {
    let pasos = p.pasos(quien, dados);
    if pasos.is_empty() {
        finales.insert(p);
    }
    for paso in pasos {
        let mut q = p;
        q.mover(quien, paso);
        if q.ganador().is_some() {
            finales.insert(q);
            continue;
        }
        let mut quedan = dados.to_vec();
        quedan.remove(quedan.iter().position(|d| *d == paso.dado).unwrap());
        andando(q, quien, &quedan, finales);
    }
}

/// Hay dos maneras de contar las jugadas, una para la pantalla y otra para pensar: tienen que dar lo mismo.
#[test]
fn las_dos_cuentas_coinciden() {
    for numero in 0..6 {
        let mut b = Backgammon::new(numero, 1);
        while b.ganador().is_none() {
            let dados = dados_de(b.tirada());
            let de_golpe: HashSet<_> = b.posicion().turnos(b.turno(), &dados).into_iter().map(|t| t.1).collect();
            let mut a_pasos = HashSet::new();
            andando(*b.posicion(), b.turno(), &dados, &mut a_pasos);
            assert_eq!(de_golpe, a_pasos, "partida {numero}, {:?}", b.tirada());
            for paso in pensar(&b) {
                b.mover(paso).unwrap();
            }
            assert!(b.posicion().fichas.iter().all(|f| f.iter().sum::<u8>() == 15));
            b.pasar();
        }
    }
}

fn posicion(mias: &[(u8, u8)], suyas: &[(u8, u8)]) -> Posicion {
    let pon = |v: &[(u8, u8)]| {
        let mut f = [0; 26];
        v.iter().for_each(|(p, n)| f[*p as usize] = *n);
        f[0] = 15 - f.iter().sum::<u8>();
        f
    };
    Posicion { fichas: [pon(mias), pon(suyas)] }
}

#[test]
fn las_reglas_de_los_dados() {
    // Desde la barra no se mueve otra cosa hasta entrar; el 6 está cerrado y solo se entra con el 1.
    let p = posicion(&[(BARRA, 1), (10, 2)], &[(6, 2), (20, 2)]);
    assert_eq!(p.pasos(0, &[6, 1])[0], Paso { de: BARRA, a: 24, dado: 1 });
    assert!(p.pasos(0, &[6, 1]).iter().all(|x| x.de == BARRA));
    // Solo cabe uno de los dos dados, y entonces tiene que ser el mayor.
    let p = posicion(&[(12, 1)], &[(23, 2)]);
    assert_eq!(p.pasos(0, &[6, 4]), [Paso { de: 12, a: 6, dado: 6 }]);
    // Con un 6 y nada en el 6, sale la de más atrás; con el 3 no puede salir ninguna del 2 mientras haya una en el 5.
    let p = posicion(&[(5, 1), (2, 2)], &[(1, 5)]);
    assert_eq!(p.pasos(0, &[6]), [Paso { de: 5, a: FUERA, dado: 6 }]);
    assert_eq!(p.pasos(0, &[3]), [Paso { de: 5, a: 2, dado: 3 }]);
    // Con una fuera de casa no sale nada.
    let p = posicion(&[(7, 1), (2, 2)], &[(1, 5)]);
    assert!(p.pasos(0, &[2]).iter().all(|x| x.a != FUERA));
}

#[test]
fn se_come_y_se_gana_doble() {
    let mut p = posicion(&[(10, 1)], &[(19, 1), (1, 14)]);
    let paso = p.paso(0, 10, 4).unwrap();
    assert!(p.mover(0, paso) && p.fichas[1][BARRA as usize] == 1);
    assert_eq!(motivo(&posicion(&[(10, 1)], &[(19, 1), (1, 14)]), &p, 0), Motivo::Come);
    let vale = |suyas: &[(u8, u8)]| posicion(&[], suyas).valor(0);
    assert_eq!((vale(&[(1, 3)]), vale(&[(7, 15)]), vale(&[(7, 14), (20, 1)])), (1, 2, 3));
}

#[test]
fn se_guarda_y_se_deshace() {
    let mut b = Backgammon::new(12, 2);
    for turno in 0..14 {
        let (al_empezar, pasos) = (*b.posicion(), pensar(&b));
        for paso in &pasos {
            b.mover(*paso).unwrap();
        }
        assert_eq!(Backgammon::leido(&b.escrito()), Some(b.clone()));
        if turno % 3 == 0 {
            while b.deshacer() {}
            assert_eq!(*b.posicion(), al_empezar);
            pasos.iter().for_each(|p| assert!(b.mover(*p).is_some()));
        }
        assert!(b.pasar());
        b.tic();
    }
    for mal in ["", "1 9 0", "1 2 0 24/1:3", "1 2 0 - -", "x"] {
        assert_eq!(Backgammon::leido(mal), None, "{mal}");
    }
}

#[test]
fn la_red_sabe_jugar() {
    assert_eq!(red().pesos.len(), PESOS);
    assert!(red().pesos.iter().any(|w| *w != 0.0), "la red está sin entrenar");
    // Con un 3 y un 1 de salida, todo el mundo cierra el 5.
    let n = (0..).find(|n| Backgammon::new(*n, 3).tirada() == (3, 1)).unwrap();
    let b = Backgammon::new(n, 3);
    let (mut pasos, m) = consejo(&b).unwrap();
    pasos.sort();
    assert_eq!((pasos[0].de, pasos[1].de, m), (6, 8, Motivo::Cierra(5)));
    // El que se despista pierde puntos contra el que no.
    let mut puntos = 0;
    for n in 0..60u64 {
        let bueno = (n % 2) as usize;
        let mut b = Backgammon::new(500 + n / 2, 2);
        while b.ganador().is_none() {
            b.nivel = if b.turno() == bueno { 2 } else { 1 };
            for paso in pensar(&b) {
                b.mover(paso).unwrap();
            }
            b.pasar();
        }
        let g = b.ganador().unwrap();
        puntos += b.posicion().valor(g) as i32 * if g == bueno { 1 } else { -1 };
    }
    println!("El 2 contra el 1: {puntos} puntos en 60 partidas");
    assert!(puntos > 15, "{puntos}");
}
