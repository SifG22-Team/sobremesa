//! Cuántas partidas tienen salida, cuánto se tarda en saberlo y cuánto en repartir una que la tenga:
//! `cargo run --release -p nucleo --example medir -- 100`
use nucleo::partida::{Partida, Puntos, Reglas};
use nucleo::salida::{buscar, con_salida, Empeno, Salida};
use std::time::Instant;

fn tiempos(que: &str, cuantas: usize, mut hacer: impl FnMut(u64)) {
    let mut ms: Vec<f64> = (0..cuantas as u64)
        .map(|n| {
            let antes = Instant::now();
            hacer(n);
            antes.elapsed().as_secs_f64() * 1000.0
        })
        .collect();
    ms.sort_by(f64::total_cmp);
    println!(
        "    {que}: mitad {:.0} ms, 90 % {:.0} ms, peor {:.0} ms",
        ms[ms.len() / 2],
        ms[ms.len() * 9 / 10],
        ms[ms.len() - 1]
    );
}

fn main() {
    let cuantas = std::env::args().nth(1).map_or(100, |a| a.parse().expect("un número"));
    let solitario = |robar| Reglas::Solitario { robar, puntos: Puntos::Ninguno };
    let spider = |palos| Reglas::Spider { palos };
    for reglas in [solitario(1), solitario(3), spider(1), spider(2), spider(4)] {
        let (mut si, mut no, mut largo) = (0, 0, 0);
        println!("{reglas:?}");
        tiempos("saber si tiene salida", cuantas, |n| {
            match buscar(Partida::new(n, reglas).mesa(), reglas, Empeno::Mucho, &|| true) {
                Salida::Si(jugadas) => (si, largo) = (si + 1, largo + jugadas.len()),
                Salida::No => no += 1,
                Salida::Dudosa => {}
            }
        });
        tiempos("repartir una que la tenga", cuantas, |n| drop(con_salida(n * 1_000_003, reglas)));
        println!(
            "    {si} con salida, {no} sin ella y {} dudosas; {} jugadas de media",
            cuantas - si - no,
            largo / si.max(1)
        );
    }
}
