//! El final y las chispas: lo que solo está para dar gusto.

use crate::escena::{Escena, Sonido};

/// Un punto de luz que se apaga.
pub(crate) struct Chispa {
    pub x: f32,
    pub y: f32,
    vx: f32,
    vy: f32,
    peso: f32,
    pub lleva: f32,
    pub dura: f32,
    pub tam: f32,
    pub color: [f32; 3],
}

/// Dónde está una carta en la fiesta.
#[derive(Clone, Copy)]
pub(crate) struct Pose {
    pub x: f32,
    pub y: f32,
    pub giro: f32,
    pub escala: f32,
    /// Cuanto más grande, más cerca.
    pub cerca: f32,
    botes: u32,
}

const DURA: f32 = 16.0;

impl Escena {
    fn suerte(&mut self) -> f32 {
        self.azar.hasta(10_001) as f32 / 10_000.0
    }

    /// Polvo de oro que sale de los bordes de una carta recién colocada.
    pub(crate) fn estallar(&mut self, x: f32, y: f32, cuantas: usize, fuerza: f32) {
        let u = self.u;
        let (ancho, alto) = (self.m.ancho * u, self.m.alto * u);
        for _ in 0..cuantas {
            let (a, b, c, d) = (self.suerte(), self.suerte(), self.suerte(), self.suerte());
            let angulo = a * std::f32::consts::TAU;
            // Nace en el borde: la dirección, estirada hasta tocar la carta.
            let lejos = (0.5 / angulo.cos().abs().max(0.001)).min(0.75 / angulo.sin().abs().max(0.001));
            let rapido = (7.0 + b * 26.0) * u * fuerza;
            self.chispas.push(Chispa {
                x: x + (0.5 + angulo.cos() * lejos) * ancho,
                y: y + 0.5 * alto + angulo.sin() * lejos * ancho,
                vx: angulo.cos() * rapido,
                vy: angulo.sin() * rapido - 5.0 * u,
                peso: 22.0,
                lleva: 0.0,
                dura: 0.45 + c * 0.65 * fuerza,
                tam: (0.45 + d * 0.95) * u,
                color: [1.0, 0.72 + c * 0.20, 0.30 + d * 0.35],
            });
        }
    }

    pub(crate) fn mover_chispas(&mut self, dt: f32) -> bool {
        let u = self.u;
        for c in &mut self.chispas {
            let freno = (-2.4 * dt).exp();
            (c.vx, c.vy) = (c.vx * freno, c.vy * freno + c.peso * u * dt);
            (c.x, c.y, c.lleva) = (c.x + c.vx * dt, c.y + c.vy * dt, c.lleva + dt);
        }
        self.chispas.retain(|c| c.lleva < c.dura);
        !self.chispas.is_empty()
    }

    /// Reparte los turnos: salen primero los reyes, una base detrás de otra. Dura lo mismo con una baraja que con dos.
    pub(crate) fn preparar_fiesta(&mut self) {
        let mesa = self.partida.mesa();
        let paso = 52.0 / self.fichas.len() as f32;
        for (b, base) in mesa.bases.iter().enumerate() {
            for (k, c) in base.iter().enumerate() {
                let f = &mut self.fichas[c.indice()];
                f.turno = ((12 - k) * mesa.bases.len() + b) as f32 * paso;
                f.encima = base.get(k + 1).map(|c| c.indice());
            }
        }
    }

    pub(crate) fn sigue_la_fiesta(&mut self, dt: f32) -> bool {
        let Some(t) = self.fiesta else { return false };
        self.fiesta = Some(t + dt);
        for i in 0..self.fichas.len() {
            let (antes, luego) = (self.planea(i, t), self.planea(i, t + dt));
            if luego > 0.0 {
                let p = self.pose(i, luego);
                if p.botes > self.pose(i, antes.max(0.0)).botes && p.x > -self.m.ancho * self.u && p.x < self.tam.0 {
                    self.suena(Sonido::Bote, p.x);
                    let suelo = p.y + (self.m.alto - 0.75 * self.m.ancho) * self.u;
                    self.estallar(p.x, suelo, 3, 0.7);
                }
            }
        }
        // Polvo de oro que cae despacio del foco.
        if t < 9.0 {
            let (a, b, c, d) = (self.suerte(), self.suerte(), self.suerte(), self.suerte());
            let u = self.u;
            self.chispas.push(Chispa {
                x: self.tam.0 * a,
                y: self.cima - u,
                vx: (b - 0.5) * 12.0 * u,
                vy: 9.0 * u,
                peso: 14.0 + 18.0 * c,
                lleva: 0.0,
                dura: 3.0 + 2.5 * d,
                tam: (0.35 + 0.95 * d) * u,
                color: [1.0, 0.76 + 0.16 * b, 0.36 + 0.30 * c],
            });
        }
        t < DURA
    }

    /// Segundos que lleva una carta en la fiesta; negativo si aún no ha salido.
    pub(crate) fn planea(&self, i: usize, t: f32) -> f32 {
        t - self.fichas[i].turno * if self.cual_fiesta == 0 { 0.105 } else { 0.048 }
    }

    pub(crate) fn pose(&self, i: usize, t: f32) -> Pose {
        if self.cual_fiesta == 0 {
            self.bota(i, t)
        } else {
            self.remolino(i, t)
        }
    }

    /// Cae de su base, bota y se va.
    fn bota(&self, i: usize, t: f32) -> Pose {
        const G: f32 = 92.0;
        let azar = |k: f32| ((i as f32 * 12.9898 + k * 78.233).sin() * 43758.547).fract().abs();
        let suelo = (self.tam.1 - self.cima) / self.u - self.m.fila_1 - self.m.alto;
        // Las bases están a la derecha, así que casi todas salen hacia la izquierda.
        let vx = if azar(1.0) < 0.74 { -(13.0 + azar(2.0) * 30.0) } else { 12.0 + azar(2.0) * 14.0 };
        let (mut y, mut vy, mut queda, mut botes) = (0.0, -(6.0 + azar(3.0) * 26.0), t, 0);
        while botes < 12 {
            let cae = (-vy + (vy * vy + 2.0 * G * (suelo - y)).max(0.0).sqrt()) / G;
            if queda < cae {
                break;
            }
            queda -= cae;
            (y, vy, botes) = (suelo, -(vy + G * cae) * 0.76, botes + 1);
        }
        y = (y + vy * queda + 0.5 * G * queda * queda).min(suelo);
        let f = &self.fichas[i];
        Pose {
            x: f.a.0 + vx * t * self.u,
            y: f.a.1 + y * self.u,
            giro: vx * t * 0.0075,
            escala: 1.0,
            cerca: 0.0,
            botes,
        }
    }

    /// Se levantan en espiral, giran alrededor de la mesa y se pierden hacia fuera.
    fn remolino(&self, i: usize, t: f32) -> Pose {
        let turno = self.fichas[i].turno / 52.0;
        let suave = |x: f32| x.clamp(0.0, 1.0).powi(2) * (3.0 - 2.0 * x.clamp(0.0, 1.0));
        let entra = suave(t / 1.7);
        let sale = (t - 8.0 - turno * 1.6).max(0.0);
        let angulo = turno * 17.0 - t * (1.45 - 0.55 * turno);
        let radio = (20.0 + 27.0 * turno) * (1.0 + sale * sale * 0.75);
        let u = self.u;
        let (s, c) = angulo.sin_cos();
        let centro = (self.tam.0 / 2.0 - self.m.ancho * u / 2.0, self.tam.1 * 0.47 - self.m.alto * u / 2.0);
        let orbita = (centro.0 + c * radio * 1.12 * u, centro.1 + (s * radio * 0.46 + (angulo * 0.5).cos() * 5.0) * u);
        let f = &self.fichas[i];
        let mezcla = |a: f32, b: f32| a + (b - a) * entra;
        Pose {
            x: mezcla(f.a.0, orbita.0),
            y: mezcla(f.a.1, orbita.1) - (entra * (1.0 - entra)) * 26.0 * u,
            giro: entra * (c * 0.42 + t * 0.12),
            escala: mezcla(1.0, 0.80 + 0.26 * s),
            cerca: entra * s,
            botes: 0,
        }
    }
}
