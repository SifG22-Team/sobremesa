//! El final y las chispas: lo que solo está para dar gusto.

use crate::cuadro::Caja;
use crate::escena::Escena;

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

    /// Lo que salta al reventar una mina: ascuas en todas direcciones desde el centro de la casilla.
    pub(crate) fn ascuas(&mut self, x: f32, y: f32, lado: f32, cuantas: usize) {
        for _ in 0..cuantas {
            let (a, b, c, d) = (self.suerte(), self.suerte(), self.suerte(), self.suerte());
            let (s, k) = (a * std::f32::consts::TAU).sin_cos();
            let rapido = (3.0 + b * 15.0) * lado;
            self.chispas.push(Chispa {
                x: x + k * lado * 0.2,
                y: y + s * lado * 0.2,
                vx: k * rapido,
                vy: s * rapido - 2.0 * lado,
                peso: 18.0,
                lleva: 0.0,
                dura: 0.35 + c * 0.55,
                tam: (0.14 + d * 0.26) * lado,
                color: [1.0, 0.30 + c * 0.42, 0.10 + d * 0.16],
            });
        }
    }

    /// El brillo que deja una pareja de fichas al irse.
    pub(crate) fn destellos(&mut self, caja: Caja) {
        let (x, y) = caja.centro();
        for _ in 0..16 {
            let (a, b, c, d) = (self.suerte(), self.suerte(), self.suerte(), self.suerte());
            let (s, k) = (a * std::f32::consts::TAU).sin_cos();
            let rapido = (1.2 + b * 4.2) * caja.w;
            self.chispas.push(Chispa {
                x: x + k * caja.w * 0.45,
                y: y + s * caja.h * 0.45,
                vx: k * rapido,
                vy: s * rapido - caja.w,
                peso: 9.0,
                lleva: 0.0,
                dura: 0.35 + c * 0.50,
                tam: (0.07 + d * 0.12) * caja.w,
                color: [1.0, 0.80 + c * 0.16, 0.44 + d * 0.36],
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
        let paso = 52.0 / self.fichas.len().max(1) as f32;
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
        if self.resumen.as_ref().is_some_and(|r| r.perdida) {
            return t < 4.0;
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
        t - self.fichas[i].turno * 0.048
    }

    pub(crate) fn pose(&self, i: usize, t: f32) -> Pose {
        if self.cual_fiesta == 0 {
            self.cinta(i, t)
        } else {
            self.remolino(i, t)
        }
    }

    /// Salen en fila, una detrás de otra, y dibujan un ocho tumbado y se sueltan de él hacia fuera.
    fn cinta(&self, i: usize, t: f32) -> Pose {
        let turno = self.fichas[i].turno / 52.0;
        let suave = |x: f32| x.clamp(0.0, 1.0).powi(2) * (3.0 - 2.0 * x.clamp(0.0, 1.0));
        let entra = suave(t / 1.5);
        // Cuándo se suelta. Desde ahí sigue recta hacia donde iba, cada vez más deprisa.
        let suelta = 8.5 + turno * 1.4;
        let libre = (t - suelta).max(0.0);
        let a = t.min(suelta) * 1.15 - turno * 3.2;
        let u = self.u;
        let (vx, vy) = (43.0 * 1.15 * a.cos(), 30.0 * 1.15 * (2.0 * a).cos());
        let lejos = libre + 32.0 * libre * libre / vx.hypot(vy);
        let centro = (self.tam.0 / 2.0 - self.m.ancho * u / 2.0, self.tam.1 * 0.47 - self.m.alto * u / 2.0);
        let en = (centro.0 + (a.sin() * 43.0 + vx * lejos) * u, centro.1 + ((2.0 * a).sin() * 15.0 + vy * lejos) * u);
        let f = &self.fichas[i];
        let mezcla = |a: f32, b: f32| a + (b - a) * entra;
        Pose {
            x: mezcla(f.a.0, en.0),
            y: mezcla(f.a.1, en.1) + (entra * (1.0 - entra)) * 22.0 * u,
            giro: entra * 0.46 * (2.0 * a).cos() + libre * 0.5,
            escala: mezcla(1.0, 0.90 + 0.16 * a.cos()),
            cerca: entra * a.cos(),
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
        }
    }
}
