//! Enseña a jugar al backgammon a la red de `busca_backgammon`: juega contra sí misma y, tras cada jugada, acerca lo
//! que esperaba de una posición a lo que espera de la siguiente. No usa partidas ni programas de nadie.
//!
//! `cargo run --release -p nucleo --example entrena_backgammon -- <segundos> [seguir]`. Usa un solo núcleo.

use nucleo::backgammon::{dados_de, Posicion};
use nucleo::baraja::Azar;
use nucleo::busca_backgammon::{entradas, Red, ENTRADAS, OCULTAS, PESOS, SALIDAS};
use std::time::Instant;

const DONDE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/backgammon.red");

fn tirada(azar: &mut Azar) -> (u8, u8) {
    (azar.hasta(6) as u8 + 1, azar.hasta(6) as u8 + 1)
}

fn mejor(red: &Red, p: &Posicion, quien: usize, t: (u8, u8)) -> Posicion {
    let finales = p.turnos(quien, &dados_de(t));
    let notas = finales.into_iter().map(|(_, q)| (red.valor(&q, quien), q));
    notas.max_by(|a, b| a.0.total_cmp(&b.0)).expect("al menos, quedarse igual").1
}

/// Acerca la red un poco a lo que tendría que haber dicho.
fn corregir(red: &mut Red, x: &[(usize, f32)], meta: [f32; SALIDAS], ritmo: f32) {
    let mut dentro = [0.0; OCULTAS];
    let y = red.mirar(x, &mut dentro);
    let salida = (ENTRADAS + 1) * OCULTAS;
    let mut culpa = [0.0f32; OCULTAS];
    for s in 0..SALIDAS {
        // Con esta medida del error, la pendiente es justo la diferencia.
        let error = meta[s] - y[s];
        let suyos = &mut red.pesos[salida + s * (OCULTAS + 1)..salida + (s + 1) * (OCULTAS + 1)];
        for h in 0..OCULTAS {
            culpa[h] += error * suyos[h];
            suyos[h] += ritmo * error * dentro[h];
        }
        suyos[OCULTAS] += ritmo * error;
    }
    for h in 0..OCULTAS {
        culpa[h] *= ritmo * dentro[h] * (1.0 - dentro[h]);
    }
    for (i, v) in x.iter().copied().chain([(ENTRADAS, 1.0)]) {
        for (w, c) in red.pesos[i * OCULTAS..(i + 1) * OCULTAS].iter_mut().zip(&culpa) {
            *w += v * c;
        }
    }
}

fn una_partida(red: &mut Red, azar: &mut Azar, ritmo: f32) {
    let (mut p, mut quien) = (Posicion::inicial(), azar.hasta(2));
    let mut antes: Option<Vec<(usize, f32)>> = None;
    for _ in 0..400 {
        let q = mejor(red, &p, quien, tirada(azar));
        let x = entradas(&q, quien);
        // Lo que dice de esta posición, contado para el que movió antes, que es el otro.
        let (esta, ganada) = match q.ganador() {
            Some(g) => ([1.0, if q.valor(g) >= 2 { 1.0 } else { 0.0 }, 0.0], true),
            None => (red.mirar(&x, &mut [0.0; OCULTAS]), false),
        };
        if let Some(a) = antes.take() {
            corregir(red, &a, [1.0 - esta[0], esta[2], esta[1]], ritmo);
        }
        if ganada {
            return corregir(red, &x, esta, ritmo);
        }
        (p, antes, quien) = (q, Some(x), 1 - quien);
    }
}

/// Puntos por partida de `a` contra `b`, con las mismas tiradas para los dos lados.
fn enfrentar(a: &Red, b: &Red, parejas: u64) -> f32 {
    let mut total = 0.0;
    for n in 0..parejas {
        for lado in 0..2 {
            let (mut azar, mut p, mut quien) = (Azar::new(900_000 + n), Posicion::inicial(), 0);
            while p.ganador().is_none() {
                p = mejor(if quien == lado { a } else { b }, &p, quien, tirada(&mut azar));
                quien = 1 - quien;
            }
            let g = p.ganador().expect("se acaba");
            total += p.valor(g) as f32 * if g == lado { 1.0 } else { -1.0 };
        }
    }
    total / (parejas * 2) as f32
}

fn main() {
    let mut args = std::env::args().skip(1);
    let segundos: f32 = args.next().and_then(|s| s.parse().ok()).unwrap_or(60.0);
    let seguir = args.next().is_some();
    let mut azar = Azar::new(20_270_102);
    let mut red = if seguir {
        Red::leida(&std::fs::read(DONDE).expect("no hay ninguna que seguir"))
    } else {
        Red { pesos: (0..PESOS).map(|_| azar.hasta(2001) as f32 / 10_000.0 - 0.1).collect() }
    };
    let copia = |r: &Red| Red { pesos: r.pesos.clone() };
    let (inicio, mut partidas, mut vieja, mut tramo) = (Instant::now(), 0u32, copia(&red), 1);
    loop {
        let va = inicio.elapsed().as_secs_f32() / segundos;
        if va >= tramo as f32 / 6.0 {
            println!(
                "{partidas} partidas: {:+.3} puntos por partida contra la del tramo anterior",
                enfrentar(&red, &vieja, 400)
            );
            (vieja, tramo) = (copia(&red), tramo + 1);
            if va >= 1.0 {
                break;
            }
        }
        // De pasos largos a cortos.
        let ritmo = if seguir { 0.02 } else { 0.1 } * 0.05f32.powf(va.min(1.0));
        una_partida(&mut red, &mut azar, ritmo);
        partidas += 1;
    }
    std::fs::write(DONDE, red.escrita()).expect("no se ha podido guardar");
    println!("Guardada en {DONDE}");
}
