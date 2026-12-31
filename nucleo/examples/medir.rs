//! Cuántas partidas tienen salida y cuánto se tarda en saberlo: `cargo run --release --example medir -- 300 30000`
use nucleo::salida::{buscar, Salida};
use nucleo::solitario::{Partida, Puntos, Reglas};
use std::time::Instant;

fn main() {
    let mut args = std::env::args().skip(1).map(|a| a.parse::<usize>().expect("un número"));
    let (cuantas, limite) = (args.next().unwrap_or(300), args.next().unwrap_or(30_000));
    for robar in [1, 3] {
        let (mut si, mut no, mut dudosas, mut largo, mut tiempos) = (0, 0, 0, 0, Vec::new());
        for numero in 0..cuantas as u64 {
            let partida = Partida::new(numero, Reglas { robar, puntos: Puntos::Ninguno });
            let antes = Instant::now();
            match buscar(partida.mesa(), robar, limite) {
                Salida::Si(jugadas) => (si, largo) = (si + 1, largo + jugadas.len()),
                Salida::No => no += 1,
                Salida::Dudosa => dudosas += 1,
            }
            tiempos.push(antes.elapsed().as_secs_f64() * 1000.0);
        }
        tiempos.sort_by(f64::total_cmp);
        println!(
            "robar {robar}: {si} con salida, {no} sin salida, {dudosas} dudosas de {cuantas}; {} jugadas de media; mediana {:.1} ms, peor {:.1} ms",
            largo / si.max(1),
            tiempos[tiempos.len() / 2],
            tiempos[tiempos.len() - 1]
        );
    }
}
