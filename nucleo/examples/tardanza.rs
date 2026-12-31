//! Cuánto se tarda en encontrar una partida ganable: `cargo run --release -p nucleo --example tardanza`
use nucleo::salida::con_salida;
use std::time::Instant;

fn main() {
    for robar in [1, 3] {
        let mut ms: Vec<f64> = (0..60u64)
            .map(|i| {
                let t = Instant::now();
                con_salida(i * 1_000_003, robar);
                t.elapsed().as_secs_f64() * 1000.0
            })
            .collect();
        ms.sort_by(f64::total_cmp);
        println!("robar {robar}: mitad {:.0} ms, 90 % {:.0} ms, peor {:.0} ms", ms[30], ms[54], ms[59]);
    }
}
