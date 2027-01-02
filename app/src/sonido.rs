//! Los sonidos. No hay grabaciones: cada uno se fabrica al arrancar con ruido, filtros y notas.

use crate::escena::Sonido;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample, Stream, StreamConfig};
use nucleo::baraja::Azar;
use std::f32::consts::TAU;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

struct Voz {
    datos: Arc<[f32]>,
    pos: f32,
    paso: f32,
    izquierda: f32,
    derecha: f32,
}

pub struct Altavoz {
    salida: Stream,
    voces: Sender<Voz>,
    activas: Arc<AtomicUsize>,
    muestras: Muestras,
    azar: Azar,
    parado: bool,
}

struct Muestras {
    carta: Arc<[f32]>,
    roce: Arc<[f32]>,
    reparto: Arc<[f32]>,
    vuelta: Arc<[f32]>,
    fallo: Arc<[f32]>,
    bote: Arc<[f32]>,
    notas: Vec<Arc<[f32]>>,
    victoria: Arc<[f32]>,
    palo: Arc<[f32]>,
    pista: Arc<[f32]>,
    clic: Arc<[f32]>,
    vidrio: Arc<[f32]>,
    bandera: Arc<[f32]>,
    bum: Arc<[f32]>,
    estallido: Arc<[f32]>,
    pieza: Arc<[f32]>,
    dados: Arc<[f32]>,
    canica: Arc<[f32]>,
    choque: Arc<[f32]>,
    tinta: Arc<[f32]>,
}

/// Filtro de paso de banda de segundo orden.
struct Banda {
    a: [f32; 3],
    b: f32,
    x: [f32; 2],
    y: [f32; 2],
}

impl Banda {
    fn new(hz: f32, centro: f32, q: f32) -> Self {
        let w = TAU * centro / hz;
        let alfa = w.sin() / (2.0 * q);
        Banda { a: [1.0 + alfa, -2.0 * w.cos(), 1.0 - alfa], b: alfa, x: [0.0; 2], y: [0.0; 2] }
    }

    fn pasa(&mut self, x: f32) -> f32 {
        let y = (self.b * (x - self.x[1]) - self.a[1] * self.y[0] - self.a[2] * self.y[1]) / self.a[0];
        self.x = [x, self.x[0]];
        self.y = [y, self.y[0]];
        y
    }
}

/// Un trozo de sonido que se va construyendo por capas.
struct Taller {
    hz: f32,
    azar: Azar,
    onda: Vec<f32>,
}

impl Taller {
    fn new(hz: f32, segundos: f32) -> Self {
        Taller { hz, azar: Azar::new(7), onda: vec![0.0; (hz * segundos) as usize] }
    }

    /// Ruido filtrado: el aire y el papel. Sube en `ataque` y se apaga en `caida` segundos.
    fn papel(mut self, desde: f32, centro: f32, q: f32, ataque: f32, caida: f32, fuerza: f32) -> Self {
        let mut banda = Banda::new(self.hz, centro, q);
        for (i, o) in self.onda.iter_mut().enumerate().skip((desde * self.hz) as usize) {
            let t = i as f32 / self.hz - desde;
            let ruido = (self.azar.siguiente() >> 40) as f32 / (1u64 << 23) as f32 - 1.0;
            *o += banda.pasa(ruido) * (t / ataque).min(1.0) * (-t / caida).exp() * fuerza;
        }
        self
    }

    /// Una nota que baja un poco de tono al empezar: el golpe en la mesa.
    fn golpe(mut self, desde: f32, tono: f32, caida: f32, fuerza: f32) -> Self {
        let mut fase = 0.0;
        for (i, o) in self.onda.iter_mut().enumerate().skip((desde * self.hz) as usize) {
            let t = i as f32 / self.hz - desde;
            fase += tono * (1.0 + 0.9 * (-t * 90.0).exp()) / self.hz;
            *o += (fase * TAU).sin() * (t / 0.0015).min(1.0) * (-t / caida).exp() * fuerza;
        }
        self
    }

    /// Una lámina de cristal: varios parciales que no son armónicos exactos.
    fn cristal(mut self, desde: f32, tono: f32, caida: f32, fuerza: f32) -> Self {
        for (parcial, peso, vida) in [(1.0, 1.0, 1.0), (2.001, 0.28, 0.7), (2.76, 0.22, 0.42), (5.40, 0.10, 0.18)] {
            for (i, o) in self.onda.iter_mut().enumerate().skip((desde * self.hz) as usize) {
                let t = i as f32 / self.hz - desde;
                *o += (t * tono * parcial * TAU).sin()
                    * (t / 0.003).min(1.0)
                    * (-t / (caida * vida)).exp()
                    * fuerza
                    * peso;
            }
        }
        self
    }

    /// Un poco de sala, para que no suene pegado al oído, y las puntas a cero.
    fn acabar(self, volumen: f32) -> Arc<[f32]> {
        let hz = self.hz;
        let mut onda = self.onda.clone();
        for (retardo, eco) in [(0.0113, 0.20), (0.0191, 0.15), (0.0297, 0.11), (0.0431, 0.08), (0.0613, 0.05)] {
            let n = (retardo * hz) as usize;
            let mut suave = 0.0;
            for (x, antes) in onda.iter_mut().skip(n).zip(&self.onda) {
                suave += (antes - suave) * 0.35;
                *x += suave * eco;
            }
        }
        let pico = onda.iter().fold(0.0f32, |p, x| p.max(x.abs())).max(1e-6);
        let cola = (0.012 * hz) as usize;
        let total = onda.len();
        onda.iter_mut()
            .enumerate()
            .for_each(|(i, x)| *x *= volumen / pico * ((total - 1 - i) as f32 / cola as f32).min(1.0));
        onda.into()
    }
}

impl Muestras {
    fn fabricar(hz: f32) -> Self {
        let nuevo = |segundos| Taller::new(hz, segundos);
        // Escala pentatónica: suene la que suene después de otra, no desafina.
        let nota = |i: i32| {
            261.63 * 2f32.powf((i.div_euclid(5) * 12 + [0, 2, 4, 7, 9][i.rem_euclid(5) as usize]) as f32 / 12.0)
        };
        let subida = |i: i32| {
            nuevo(0.75)
                .papel(0.0, 2600.0, 0.9, 0.001, 0.018, 1.6)
                .golpe(0.0, 150.0, 0.035, 0.5)
                .cristal(0.012, nota(i), 0.30, 0.42)
                .acabar(0.42)
        };
        let mut fanfarria = nuevo(3.4);
        for (k, i) in [0, 2, 3, 5, 7, 8, 10].into_iter().enumerate() {
            fanfarria = fanfarria.cristal(k as f32 * 0.105, nota(i), 0.95, 0.5);
        }
        for i in [0, 2, 3, 5] {
            fanfarria = fanfarria.cristal(0.84, nota(i), 1.10, 0.42);
        }
        Muestras {
            carta: nuevo(0.22)
                .papel(0.0, 1900.0, 0.7, 0.0008, 0.016, 2.2)
                .papel(0.0, 5200.0, 0.8, 0.0008, 0.007, 1.2)
                .golpe(0.0, 128.0, 0.040, 0.9)
                .acabar(0.50),
            roce: nuevo(0.20)
                .papel(0.0, 3400.0, 0.8, 0.020, 0.045, 1.0)
                .papel(0.0, 6800.0, 1.2, 0.030, 0.035, 0.5)
                .acabar(0.14),
            reparto: nuevo(0.16)
                .papel(0.0, 4200.0, 0.8, 0.010, 0.020, 0.9)
                .papel(0.030, 2300.0, 0.8, 0.0008, 0.011, 1.8)
                .golpe(0.030, 165.0, 0.022, 0.35)
                .acabar(0.26),
            vuelta: nuevo(0.24)
                .papel(0.0, 3900.0, 0.9, 0.014, 0.028, 0.9)
                .papel(0.062, 2100.0, 0.7, 0.0008, 0.014, 2.0)
                .golpe(0.062, 140.0, 0.030, 0.6)
                .acabar(0.36),
            fallo: nuevo(0.20).golpe(0.0, 96.0, 0.050, 1.0).papel(0.0, 900.0, 0.8, 0.001, 0.014, 0.9).acabar(0.30),
            bote: nuevo(0.16).papel(0.0, 1500.0, 0.8, 0.0008, 0.012, 1.6).golpe(0.0, 175.0, 0.028, 0.6).acabar(0.20),
            notas: (0..14).map(subida).collect(),
            victoria: fanfarria.acabar(0.50),
            // Un palo entero: el acorde abierto de una copa que se queda sonando.
            palo: nuevo(1.8)
                .papel(0.0, 2600.0, 0.9, 0.001, 0.018, 1.2)
                .cristal(0.010, nota(5), 0.80, 0.40)
                .cristal(0.085, nota(7), 0.80, 0.36)
                .cristal(0.160, nota(8), 0.85, 0.34)
                .cristal(0.235, nota(10), 0.95, 0.34)
                .acabar(0.46),
            pista: nuevo(0.9).cristal(0.0, nota(7), 0.26, 0.4).cristal(0.11, nota(9), 0.36, 0.4).acabar(0.20),
            clic: nuevo(0.08).papel(0.0, 3000.0, 1.1, 0.0006, 0.005, 1.6).golpe(0.0, 420.0, 0.010, 0.5).acabar(0.13),
            // Una uña en una copa fina, muy corta.
            vidrio: nuevo(0.26)
                .papel(0.0, 5200.0, 1.2, 0.0006, 0.006, 1.0)
                .golpe(0.0, 240.0, 0.016, 0.35)
                .cristal(0.001, nota(9), 0.060, 0.40)
                .acabar(0.20),
            // El mástil que se clava y la tela que se asienta.
            bandera: nuevo(0.28)
                .golpe(0.0, 210.0, 0.028, 0.9)
                .papel(0.0, 1700.0, 0.8, 0.0008, 0.012, 1.4)
                .papel(0.030, 3000.0, 0.8, 0.020, 0.040, 0.5)
                .acabar(0.34),
            bum: nuevo(1.5)
                .golpe(0.0, 46.0, 0.34, 1.4)
                .golpe(0.0, 83.0, 0.16, 0.8)
                .papel(0.0, 420.0, 0.5, 0.002, 0.20, 2.6)
                .papel(0.0, 1900.0, 0.6, 0.001, 0.070, 1.6)
                .acabar(0.54),
            // Madera contra madera, con el fieltro de la base.
            pieza: nuevo(0.20)
                .golpe(0.0, 205.0, 0.022, 1.0)
                .golpe(0.0, 515.0, 0.011, 0.45)
                .papel(0.0, 1500.0, 0.8, 0.0006, 0.008, 1.6)
                .acabar(0.34),
            dados: (0..9)
                .fold(nuevo(1.15), |t, i| {
                    // Cada bote llega antes que el anterior y suena menos.
                    let cuando = 0.86 * (1.0 - (1.0 - i as f32 / 9.0).powf(1.7)) + (i * 5 % 3) as f32 * 0.011;
                    let fuerza = 1.0 - i as f32 * 0.085;
                    t.golpe(cuando, 560.0 + (i * 7 % 5) as f32 * 74.0, 0.014, 0.55 * fuerza).papel(
                        cuando,
                        2300.0,
                        0.9,
                        0.0006,
                        0.007,
                        1.5 * fuerza,
                    )
                })
                .acabar(0.30),
            // Vidrio contra porcelana, vidrio contra vidrio, y una gota que bota.
            canica: nuevo(0.18)
                .cristal(0.0, 1980.0, 0.028, 0.55)
                .golpe(0.0, 620.0, 0.012, 0.60)
                .papel(0.0, 4100.0, 0.9, 0.0005, 0.005, 1.0)
                .acabar(0.28),
            choque: nuevo(0.22)
                .cristal(0.0, 2960.0, 0.040, 0.60)
                .cristal(0.0, 3370.0, 0.026, 0.32)
                .papel(0.0, 5200.0, 0.9, 0.0004, 0.004, 0.9)
                .acabar(0.26),
            tinta: nuevo(0.26)
                .golpe(0.0, 236.0, 0.046, 1.0)
                .golpe(0.0, 472.0, 0.020, 0.30)
                .papel(0.0, 1100.0, 0.7, 0.002, 0.016, 0.7)
                .acabar(0.32),
            estallido: nuevo(0.55).golpe(0.0, 70.0, 0.11, 1.0).papel(0.0, 760.0, 0.6, 0.001, 0.070, 1.8).acabar(0.24),
        }
    }
}

fn mezclar<T: SizedSample + FromSample<f32>>(
    datos: &mut [T],
    canales: usize,
    voces: &mut Vec<Voz>,
    llegan: &Receiver<Voz>,
) {
    voces.extend(llegan.try_iter());
    for cuadro in datos.chunks_mut(canales) {
        let (mut izquierda, mut derecha) = (0.0, 0.0);
        for v in voces.iter_mut() {
            let i = v.pos as usize;
            let f = v.pos.fract();
            let en = |i: usize| v.datos.get(i).copied().unwrap_or(0.0);
            let x = en(i) * (1.0 - f) + en(i + 1) * f;
            izquierda += x * v.izquierda;
            derecha += x * v.derecha;
            v.pos += v.paso;
        }
        for (canal, dato) in cuadro.iter_mut().enumerate() {
            let x = match (canales, canal) {
                (1, _) => (izquierda + derecha) * 0.5,
                (_, 0) => izquierda,
                (_, 1) => derecha,
                _ => 0.0,
            };
            // Muchas cartas a la vez se comprimen en lugar de romper.
            *dato = T::from_sample(x.tanh());
        }
    }
    voces.retain(|v| (v.pos as usize) < v.datos.len());
}

impl Altavoz {
    /// Si el ordenador no tiene por dónde sonar, se juega en silencio.
    pub fn abrir() -> Option<Self> {
        let aparato = cpal::default_host().default_output_device()?;
        let elegida = aparato.default_output_config().ok()?;
        let config: StreamConfig = elegida.config();
        let (voces, llegan) = channel::<Voz>();
        let activas = Arc::new(AtomicUsize::new(0));
        let salida = match elegida.sample_format() {
            SampleFormat::F32 => Self::canal::<f32>(&aparato, config, llegan, activas.clone()),
            SampleFormat::I16 => Self::canal::<i16>(&aparato, config, llegan, activas.clone()),
            SampleFormat::I32 => Self::canal::<i32>(&aparato, config, llegan, activas.clone()),
            _ => None,
        }?;
        let muestras = Muestras::fabricar(config.sample_rate as f32);
        let _ = salida.pause();
        Some(Altavoz { salida, voces, activas, muestras, azar: Azar::new(3), parado: true })
    }

    fn canal<T: SizedSample + FromSample<f32>>(
        aparato: &cpal::Device,
        config: StreamConfig,
        llegan: Receiver<Voz>,
        activas: Arc<AtomicUsize>,
    ) -> Option<Stream> {
        let canales = config.channels as usize;
        let mut voces = Vec::with_capacity(64);
        let llenar = move |datos: &mut [T], _: &cpal::OutputCallbackInfo| {
            mezclar(datos, canales, &mut voces, &llegan);
            activas.store(voces.len(), Ordering::Relaxed);
        };
        aparato.build_output_stream(config, llenar, |_| {}, None).ok()
    }

    /// `lado` va de -1 (izquierda) a 1 (derecha).
    pub fn toca(&mut self, sonido: Sonido, lado: f32) {
        let m = &self.muestras;
        let (mut tono, mut fuerza) = (1.0, 1.0);
        let (datos, varia) = match sonido {
            Sonido::Carta => (&m.carta, 0.10),
            Sonido::Roce => (&m.roce, 0.14),
            Sonido::Reparto => (&m.reparto, 0.16),
            Sonido::Vuelta => (&m.vuelta, 0.10),
            Sonido::Fallo => (&m.fallo, 0.05),
            Sonido::Bote => (&m.bote, 0.20),
            Sonido::Base(n) => (&m.notas[(n as usize).min(m.notas.len() - 1)], 0.0),
            Sonido::Victoria => (&m.victoria, 0.0),
            Sonido::Palo => (&m.palo, 0.0),
            Sonido::Pista => (&m.pista, 0.0),
            Sonido::Clic => (&m.clic, 0.06),
            Sonido::Vidrio(pasos) => {
                tono = 2f32.powf(pasos as f32 / 12.0);
                (&m.vidrio, 0.03)
            }
            Sonido::Bandera => (&m.bandera, 0.08),
            Sonido::Bum => (&m.bum, 0.0),
            Sonido::Estallido => (&m.estallido, 0.25),
            Sonido::Pieza => (&m.pieza, 0.12),
            Sonido::Dados => (&m.dados, 0.08),
            Sonido::Canica(f) | Sonido::Choque(f) => {
                // Cuanto más fuerte el golpe, más alto y un poco más claro.
                let f = (f as f32 / 10.0).min(1.0);
                (tono, fuerza) = (0.95 + 0.10 * f, 0.18 + 0.82 * f);
                (if matches!(sonido, Sonido::Canica(_)) { &m.canica } else { &m.choque }, 0.05)
            }
            Sonido::Tinta => (&m.tinta, 0.08),
        };
        // Nunca dos veces igual: cada carta suena un poco más aguda o más grave.
        let paso = tono * (1.0 + (self.azar.hasta(2001) as f32 / 1000.0 - 1.0) * varia);
        let lado = lado.clamp(-1.0, 1.0) * 0.55;
        let voz = Voz {
            datos: datos.clone(),
            pos: 0.0,
            paso,
            izquierda: (1.0 - lado).min(1.0) * fuerza,
            derecha: (1.0 + lado).min(1.0) * fuerza,
        };
        if self.voces.send(voz).is_ok() {
            self.activas.fetch_add(1, Ordering::Relaxed);
        }
        if std::mem::take(&mut self.parado) {
            let _ = self.salida.play();
        }
    }

    /// Apaga la salida cuando ya no suena nada, para no gastar batería. Devuelve si aún está sonando.
    pub fn descansa(&mut self) -> bool {
        if self.parado {
            return false;
        }
        if self.activas.load(Ordering::Relaxed) > 0 {
            return true;
        }
        let _ = self.salida.pause();
        self.parado = true;
        false
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn los_sonidos_estan_limpios() {
        for hz in [44_100.0, 48_000.0] {
            let m = Muestras::fabricar(hz);
            let mut todas = vec![
                &m.carta,
                &m.roce,
                &m.reparto,
                &m.vuelta,
                &m.fallo,
                &m.bote,
                &m.victoria,
                &m.palo,
                &m.pista,
                &m.clic,
                &m.vidrio,
                &m.bandera,
                &m.bum,
                &m.estallido,
                &m.pieza,
                &m.dados,
                &m.canica,
                &m.choque,
                &m.tinta,
            ];
            todas.extend(&m.notas);
            for (i, onda) in todas.into_iter().enumerate() {
                let pico = onda.iter().fold(0.0f32, |p, x| p.max(x.abs()));
                assert!(onda.iter().all(|x| x.is_finite()), "el {i} tiene números rotos");
                assert!((0.1..=0.55).contains(&pico), "el {i} suena a {pico}");
                assert!(onda.last().unwrap().abs() < 1e-3 && onda[0].abs() < 0.05, "el {i} chasquea en las puntas");
            }
        }
    }

    #[test]
    fn la_mezcla_acaba_y_no_satura() {
        let m = Muestras::fabricar(48_000.0);
        let (voces, llegan) = channel();
        for _ in 0..40 {
            voces.send(Voz { datos: m.carta.clone(), pos: 0.0, paso: 1.0, izquierda: 1.0, derecha: 0.5 }).unwrap();
        }
        let mut activas = Vec::new();
        let mut datos = vec![0.0f32; 48_000];
        mezclar(&mut datos, 2, &mut activas, &llegan);
        assert!(activas.is_empty());
        assert!(datos.iter().all(|x| x.abs() <= 1.0) && datos.iter().any(|x| x.abs() > 0.3));
        assert_eq!(datos[datos.len() - 1], 0.0);
    }
}
