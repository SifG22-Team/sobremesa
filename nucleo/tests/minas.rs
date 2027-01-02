use nucleo::baraja::Azar;
use nucleo::minas::{Campo, Casilla, Nivel, Porque};
use std::time::Instant;

/// Juega solo con lo que se puede razonar. Cuenta de qué clase era cada deducción.
fn razonar(campo: &mut Campo, clases: &mut [usize; 3]) {
    while !campo.acabado() {
        let d = campo.deducir().unwrap_or_else(|| panic!("hay que adivinar en {} {:?}", campo.numero, campo.nivel));
        clases[match d.porque {
            Porque::Uno(_) => 0,
            Porque::Dos(..) => 1,
            Porque::Cuenta(_) => 2,
        }] += 1;
        assert!(!d.casillas.is_empty());
        for i in d.casillas {
            assert_eq!(campo.mina(i), d.minas, "ha deducido mal la {i} en {}", campo.numero);
            if d.minas {
                assert!(campo.marcar(i, false));
            } else if campo.casilla(i) == Casilla::Cerrada {
                campo.abrir(i);
            }
        }
    }
    assert!(campo.ganado());
}

#[test]
fn todos_los_tableros_se_resuelven_sin_adivinar() {
    const HILOS: u64 = 6;
    for (nivel, cuantos) in Nivel::TODOS.into_iter().zip([300, 200, 120]) {
        let (ancho, alto, minas) = nivel.medidas();
        let tanda = move |hilo: u64| {
            let (mut azar, mut peor, mut clases) = (Azar::new(hilo), 0.0f64, [0; 3]);
            for numero in (hilo..cuantos).step_by(HILOS as usize) {
                // Se puede empezar por donde se quiera, esquinas incluidas.
                let inicio = [0, ancho - 1, ancho * alto - 1, azar.hasta(ancho * alto)][azar.hasta(4)];
                let t = Instant::now();
                let (mut campo, abiertas) = Campo::abierto_en(numero, nivel, inicio);
                peor = peor.max(t.elapsed().as_secs_f64() * 1000.0);
                assert!(abiertas.len() >= 4, "el primer clic abre un claro");
                assert_eq!((0..campo.len()).filter(|&i| campo.mina(i)).count(), minas);
                razonar(&mut campo, &mut clases);
            }
            (peor, clases)
        };
        let hechas: Vec<(f64, [usize; 3])> = std::thread::scope(|s| {
            let faenas: Vec<_> = (0..HILOS).map(|hilo| s.spawn(move || tanda(hilo))).collect();
            faenas.into_iter().map(|f| f.join().expect("acaba")).collect()
        });
        let peor = hechas.iter().map(|h| h.0).fold(0.0, f64::max);
        let clases = [0, 1, 2].map(|k| hechas.iter().map(|h| h.1[k]).sum::<usize>());
        println!("{nivel:?}: {peor:.1} ms el peor reparto; con un número, con dos y contando: {clases:?}");
    }
}

/// Aunque se abra al azar entre lo seguro, siempre se puede seguir razonando.
#[test]
fn nunca_se_queda_sin_pistas() {
    let mut azar = Azar::new(5);
    for numero in 0..60 {
        let (mut campo, _) = Campo::abierto(numero, Nivel::TODOS[numero as usize % 3]);
        while !campo.acabado() {
            let d = campo.deducir().expect("siempre hay algo que razonar");
            assert!(d.casillas.iter().all(|&i| campo.mina(i) == d.minas));
            // No hace caso a la pista: abre cualquier otra que no tenga mina, y a veces pone una bandera mal.
            let sanas: Vec<usize> =
                (0..campo.len()).filter(|&i| !campo.mina(i) && campo.casilla(i) == Casilla::Cerrada).collect();
            if sanas.is_empty() {
                break;
            }
            let i = sanas[azar.hasta(sanas.len())];
            if azar.hasta(12) == 0 {
                campo.marcar(i, false);
            } else {
                campo.abrir(i);
            }
        }
    }
}

#[test]
fn el_mismo_numero_da_el_mismo_tablero() {
    for nivel in Nivel::TODOS {
        assert_eq!(Campo::abierto(77, nivel), Campo::abierto(77, nivel));
        assert_ne!(Campo::abierto(77, nivel).0, Campo::abierto(78, nivel).0);
    }
}

#[test]
fn se_pierde_al_pisar_y_ya_no_se_toca_nada() {
    let (mut campo, _) = Campo::abierto(3, Nivel::Intermedio);
    let mina = (0..campo.len()).find(|&i| campo.mina(i)).unwrap();
    assert!(campo.marcar(mina, false));
    assert_eq!((campo.quedan(), campo.abrir(mina).len()), (39, 0), "una bandera protege del clic");
    assert!(campo.marcar(mina, false));
    assert_eq!(campo.abrir(mina), [(mina, 0)]);
    assert!(campo.pisada() == Some(mina) && campo.acabado() && !campo.ganado());
    let despues = campo.clone();
    campo.tic();
    assert!(campo.abrir(0).is_empty() && !campo.marcar(5, false) && campo == despues);
}

#[test]
fn un_numero_con_sus_banderas_abre_lo_demas() {
    let (mut campo, _) = Campo::abierto(12, Nivel::Experto);
    let total = campo.len();
    let (mut bien, mut mal) = (0, 0);
    for i in 0..total {
        if campo.casilla(i) != Casilla::Abierta || campo.minas_cerca(i) == 0 {
            continue;
        }
        let vecinas: Vec<usize> = campo.vecinas(i).collect();
        let cerradas: Vec<usize> = vecinas.into_iter().filter(|&v| campo.casilla(v) != Casilla::Abierta).collect();
        let (con, sin): (Vec<usize>, Vec<usize>) = cerradas.into_iter().partition(|&v| campo.mina(v));
        if sin.is_empty() {
            continue;
        }
        // Con una bandera en la que no es, se pisa la mina de verdad.
        let mut torpe = campo.clone();
        for &v in con.iter().skip(1).chain(&sin[..1]) {
            if torpe.casilla(v) == Casilla::Cerrada {
                torpe.marcar(v, false);
            }
        }
        if torpe.casilla(con[0]) == Casilla::Cerrada {
            torpe.abrir_alrededor(i);
            assert_eq!(torpe.pisada(), Some(con[0]));
            mal += 1;
        }
        for &v in &con {
            if campo.casilla(v) == Casilla::Cerrada {
                campo.marcar(v, false);
            }
        }
        assert_eq!(campo.por_abrir(i), sin);
        assert!(campo.abrir_alrededor(i).len() >= sin.len() && !campo.acabado());
        bien += 1;
    }
    assert!(bien > 3 && mal > 2, "{bien} {mal}");
}

#[test]
fn se_guarda_y_se_lee_igual() {
    for numero in 0..30 {
        let (mut campo, _) = Campo::abierto(numero, Nivel::TODOS[numero as usize % 3]);
        for _ in 0..6 {
            let Some(d) = campo.deducir() else { break };
            d.casillas.iter().for_each(|&i| {
                if d.minas {
                    campo.marcar(i, false);
                } else {
                    campo.abrir(i);
                }
            });
            campo.tic();
        }
        if campo.acabado() {
            continue;
        }
        assert_eq!(Campo::leido(&campo.escrito()), Some(campo));
    }
    for malo in ["", "1 2 3", "1 9 4 0 0 ....", "x 1 4 0 0 a", "1 1 4 0 0 aaaa"] {
        assert_eq!(Campo::leido(malo), None, "«{malo}»");
    }
}

/// Los hechos a medida: se reparten sin esperar y, si no dicen lo contrario, salen sin adivinar.
#[test]
fn los_hechos_a_medida() {
    assert_eq!(Nivel::a_medida(2, 99, 9000), Nivel::Propio { ancho: 9, alto: 24, minas: 184 });
    let (mut razonados, mut peor) = (0, 0.0f64);
    for (ancho, alto, minas) in [(9, 9, 10), (9, 9, 64), (30, 24, 99), (30, 24, 150), (30, 24, 667), (12, 20, 48)] {
        let nivel = Nivel::a_medida(ancho, alto, minas);
        assert_eq!(nivel.medidas(), (ancho as usize, alto as usize, minas as usize));
        for numero in 0..6 {
            let t = Instant::now();
            let (mut campo, abiertas) = Campo::abierto(numero, nivel);
            peor = peor.max(t.elapsed().as_secs_f64() * 1000.0);
            assert!(campo.acabado() || Campo::leido(&campo.escrito()) == Some(campo.clone()));
            assert!(!abiertas.is_empty() && campo.pisada().is_none());
            assert_eq!((0..campo.len()).filter(|&i| campo.mina(i)).count(), minas as usize);
            if !campo.a_ciegas() {
                razonar(&mut campo, &mut [0; 3]);
                razonados += 1;
            }
        }
    }
    println!("{razonados} de 36 salen sin adivinar; {peor:.1} ms el peor reparto");
    assert!(razonados >= 18);
}

#[test]
fn las_banderas_y_las_dudas() {
    let mut campo = Campo::new(7, Nivel::Principiante);
    // Antes del primer clic también se puede marcar, y el tiempo no corre.
    assert!(campo.marcar(0, true));
    campo.tic();
    assert_eq!((campo.casilla(0), campo.quedan(), campo.segundos()), (Casilla::Bandera, 9, 0));
    assert_eq!(Campo::leido(&campo.escrito()), Some(campo.clone()));
    assert!(campo.abrir(0).is_empty(), "una bandera no se abre");
    assert!(campo.marcar(0, true) && campo.casilla(0) == Casilla::Duda && campo.quedan() == 10);
    assert!(campo.marcar(0, true) && campo.casilla(0) == Casilla::Cerrada);
    assert!(campo.marcar(80, true) && campo.marcar(80, true));
    assert!(!campo.abrir(40).is_empty());
    assert_eq!(Campo::leido(&campo.escrito()), Some(campo.clone()));
    // Un signo de interrogación no protege: se abre como las demás.
    let i = (0..81).find(|&i| !campo.mina(i) && campo.casilla(i) == Casilla::Cerrada).expect("queda alguna");
    assert!(campo.marcar(i, true) && campo.marcar(i, true) && campo.casilla(i) == Casilla::Duda);
    assert!(!campo.abrir(i).is_empty());
}
