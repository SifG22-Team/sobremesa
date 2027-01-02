//! Quien juega al backgammon contra ti. Valora cada posición con una red pequeña que aprendió jugando contra sí misma
//! (`cargo run --release -p nucleo --example entrena_backgammon`). De aquí salen también las pistas.

use crate::backgammon::{dados_de, Backgammon, Paso, Posicion, BARRA, FICHAS, FUERA};
use crate::baraja::Azar;
use std::sync::OnceLock;

/// Lo que ve la red: cuatro números por punto y bando, la barra, las que han salido y lo que falta por andar.
pub const ENTRADAS: usize = 24 * 4 * 2 + 6 + 4;
pub const OCULTAS: usize = 48;
/// Ganar, ganar doble y perder doble, siempre para quien acaba de mover.
pub const SALIDAS: usize = 3;
pub const PESOS: usize = OCULTAS * (ENTRADAS + 1) + SALIDAS * (OCULTAS + 1);
/// Lo que se multiplica cada peso para guardarlo en dos bytes.
const ESCALA: f32 = 2000.0;

/// Los pesos, seguidos: primero lo que llega a cada neurona de dentro, entrada a entrada, y luego las salidas.
pub struct Red {
    pub pesos: Vec<f32>,
}

fn aplasta(x: f32) -> f32 {
    1.0 / (1.0 + (-x).exp())
}

/// Cómo ve la red una posición, contada para `quien`, que acaba de mover. Solo lo que no es cero.
pub fn entradas(p: &Posicion, quien: usize) -> Vec<(usize, f32)> {
    let mut v = Vec::with_capacity(48);
    for (lado, q) in [quien, 1 - quien].into_iter().enumerate() {
        let f = &p.fichas[q];
        for (i, &hay) in f[1..=24].iter().enumerate() {
            let base = (lado * 24 + i) * 4;
            match hay {
                0 => {}
                1 => v.push((base, 1.0)),
                n => {
                    v.push((base + 1, 1.0));
                    if n >= 3 {
                        v.push((base + 2, 1.0));
                    }
                    if n > 3 {
                        v.push((base + 3, (n - 3) as f32 / 2.0));
                    }
                }
            }
        }
        let base = 24 * 4 * 2 + lado * 3;
        let barra = f[BARRA as usize] as f32 / 2.0;
        let fuera = f[FUERA as usize] as f32 / FICHAS as f32;
        let sueltas = [barra, fuera, p.camino(q) as f32 / 167.0];
        v.extend(sueltas.into_iter().enumerate().filter(|(_, x)| *x != 0.0).map(|(i, x)| (base + i, x)));
    }
    let ninguna_fuera = p.fichas[1 - quien][FUERA as usize] == 0;
    let marcas = [p.sin_contacto(), p.en_casa(quien), p.en_casa(1 - quien), ninguna_fuera];
    let base = 24 * 4 * 2 + 6;
    v.extend(marcas.into_iter().enumerate().filter(|(_, si)| *si).map(|(i, _)| (base + i, 1.0)));
    v
}

impl Red {
    /// Calcula las tres salidas y deja en `dentro` lo que da cada neurona.
    pub fn mirar(&self, entradas: &[(usize, f32)], dentro: &mut [f32; OCULTAS]) -> [f32; SALIDAS] {
        dentro.copy_from_slice(&self.pesos[ENTRADAS * OCULTAS..(ENTRADAS + 1) * OCULTAS]);
        for (i, x) in entradas {
            for (d, w) in dentro.iter_mut().zip(&self.pesos[i * OCULTAS..(i + 1) * OCULTAS]) {
                *d += x * w;
            }
        }
        dentro.iter_mut().for_each(|d| *d = aplasta(*d));
        let salida = (ENTRADAS + 1) * OCULTAS;
        std::array::from_fn(|s| {
            let suyos = &self.pesos[salida + s * (OCULTAS + 1)..salida + (s + 1) * (OCULTAS + 1)];
            aplasta(suyos[OCULTAS] + dentro.iter().zip(suyos).map(|(d, w)| d * w).sum::<f32>())
        })
    }

    /// Lo que se espera ganar, de -2 a 2, si `quien` acaba de mover y ha dejado esto.
    pub fn valor(&self, p: &Posicion, quien: usize) -> f32 {
        if let Some(g) = p.ganador() {
            let n = p.valor(g).min(2) as f32;
            return if g == quien { n } else { -n };
        }
        let [gana, doble, pierde_doble] = self.mirar(&entradas(p, quien), &mut [0.0; OCULTAS]);
        2.0 * gana - 1.0 + doble.min(gana) - pierde_doble.min(1.0 - gana)
    }

    pub fn escrita(&self) -> Vec<u8> {
        let corto = |w: &f32| (w * ESCALA).round().clamp(-32_767.0, 32_767.0) as i16;
        self.pesos.iter().flat_map(|w| corto(w).to_le_bytes()).collect()
    }

    pub fn leida(bytes: &[u8]) -> Self {
        let pesos = bytes.as_chunks::<2>().0.iter().map(|b| i16::from_le_bytes(*b) as f32 / ESCALA).collect();
        Red { pesos }
    }
}

/// La que viene con el juego.
pub fn red() -> &'static Red {
    static RED: OnceLock<Red> = OnceLock::new();
    RED.get_or_init(|| Red::leida(include_bytes!("backgammon.red")))
}

/// Las 21 tiradas distintas, con cuántas de cada 36 veces sale cada una.
fn tiradas() -> impl Iterator<Item = ((u8, u8), f32)> {
    (1..=6u8).flat_map(|a| (1..=a).map(move |b| ((a, b), if a == b { 1.0 } else { 2.0 })))
}

/// Lo que vale dejar eso, contando con lo mejor que puede contestar el otro con cada tirada.
fn mirando_la_respuesta(red: &Red, p: &Posicion, quien: usize) -> f32 {
    if p.ganador().is_some() {
        return red.valor(p, quien);
    }
    let otro = 1 - quien;
    let mejor = |tirada| {
        let finales = p.turnos(otro, &dados_de(tirada));
        finales.iter().map(|(_, q)| red.valor(q, otro)).fold(f32::MIN, f32::max)
    };
    -tiradas().map(|(t, veces)| mejor(t) * veces).sum::<f32>() / 36.0
}

/// Los turnos que se pueden jugar, del mejor al peor. Con `hondo` se miran también las respuestas.
fn ordenados(b: &Backgammon, hondo: bool) -> Vec<(Vec<Paso>, Posicion, f32)> {
    let (red, quien) = (red(), b.turno());
    let turnos = b.posicion().turnos(quien, &b.quedan());
    let mut v: Vec<_> = turnos.into_iter().map(|(h, p)| (h, p, red.valor(&p, quien))).collect();
    v.sort_by(|a, b| b.2.total_cmp(&a.2));
    if hondo && v.len() > 1 {
        v.truncate(6);
        v.iter_mut().for_each(|t| t.2 = mirando_la_respuesta(red, &t.1, quien));
        v.sort_by(|a, b| b.2.total_cmp(&a.2));
    }
    v
}

/// Lo que juega el ordenador con los dados que tiene.
pub fn pensar(b: &Backgammon) -> Vec<Paso> {
    let mut v = ordenados(b, b.nivel >= 3);
    // El que empieza se despista: a cada opción le suma o le quita algo.
    if b.nivel == 1 {
        let mut azar = Azar::new(b.numero ^ (b.jugados().len() as u64) << 32);
        v.iter_mut().for_each(|t| t.2 += (azar.hasta(1000) as f32 / 1000.0 - 0.5) * 0.9);
        v.sort_by(|a, b| b.2.total_cmp(&a.2));
    }
    v.into_iter().next().map(|t| t.0).unwrap_or_default()
}

/// Por qué conviene jugar así los dados.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Motivo {
    /// No se puede hacer otra cosa.
    Unica,
    Gana,
    /// Se come una ficha suelta del otro.
    Come,
    /// Vuelve a entrar desde la barra.
    Entra,
    /// Saca fichas.
    Saca,
    /// Ya no hay contacto: solo importa correr.
    Corre,
    /// Junta dos en un punto que no era suyo. Se dice cuál.
    Cierra(u8),
    /// Se lleva lejos del peligro las de atrás.
    Escapa,
    /// Deja menos fichas sueltas.
    Cubre,
    Acerca,
}

/// Lo que haría alguien que juega bien con lo que queda de tirada, y por qué.
pub fn consejo(b: &Backgammon) -> Option<(Vec<Paso>, Motivo)> {
    let v = ordenados(b, true);
    let unica = v.len() == 1;
    let (pasos, luego, _) = v.into_iter().next()?;
    let m = if unica { Motivo::Unica } else { motivo(b.posicion(), &luego, b.turno()) };
    (!pasos.is_empty()).then_some((pasos, m))
}

pub fn motivo(antes: &Posicion, luego: &Posicion, quien: usize) -> Motivo {
    let otro = 1 - quien;
    let de = |p: &Posicion, punto: u8| p.fichas[quien][punto as usize];
    if luego.ganador() == Some(quien) {
        return Motivo::Gana;
    }
    if luego.fichas[otro][BARRA as usize] > antes.fichas[otro][BARRA as usize] {
        return Motivo::Come;
    }
    if de(antes, BARRA) > 0 {
        return Motivo::Entra;
    }
    if de(luego, FUERA) > de(antes, FUERA) {
        return Motivo::Saca;
    }
    if antes.sin_contacto() {
        return Motivo::Corre;
    }
    // El 5 es el que más estorba.
    let cierra = (1..=24).filter(|p| de(antes, *p) < 2 && de(luego, *p) >= 2);
    if let Some(p) = cierra.min_by_key(|p| p.abs_diff(5)) {
        return Motivo::Cierra(p);
    }
    let atras = |p: &Posicion| (19..=24).map(|i| de(p, i)).sum::<u8>();
    if atras(luego) < atras(antes) {
        return Motivo::Escapa;
    }
    let sueltas = |p: &Posicion| (1..=24).filter(|i| de(p, *i) == 1).count();
    if sueltas(luego) < sueltas(antes) {
        Motivo::Cubre
    } else {
        Motivo::Acerca
    }
}
