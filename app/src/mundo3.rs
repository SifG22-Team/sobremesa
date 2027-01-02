//! Lo que hay en un tablero en tres dimensiones y desde dónde se mira. Lo pinta `pintor3`.

use crate::cuadro::Caja;
use crate::mallas::{cruz, escalar, resta, suma, unidad, Malla, V3};

/// De qué están hechas las piezas y el tablero.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Material {
    Madera,
    Marmol,
    Metal,
}

impl Material {
    pub const TODOS: [Material; 3] = [Material::Madera, Material::Marmol, Material::Metal];

    pub fn nombre(self) -> &'static str {
        ["Madera", "Mármol", "Metal"][self as usize]
    }

    pub fn siguiente(self) -> Self {
        Self::TODOS[(self as usize + 1) % 3]
    }

    /// De qué color se ven en pequeño las casillas claras y las oscuras, y las piezas de cada lado.
    pub(crate) fn colores(self) -> [[f32; 3]; 4] {
        match self {
            Material::Madera => [[0.78, 0.62, 0.40], [0.37, 0.19, 0.11], [0.93, 0.81, 0.58], [0.25, 0.09, 0.05]],
            Material::Marmol => [[0.80, 0.78, 0.73], [0.16, 0.33, 0.27], [0.97, 0.96, 0.93], [0.11, 0.11, 0.13]],
            Material::Metal => [[0.55, 0.58, 0.62], [0.11, 0.12, 0.15], [0.90, 0.91, 0.93], [0.62, 0.36, 0.21]],
        }
    }

    /// Con qué nombre se guarda.
    pub(crate) fn clave(self) -> &'static str {
        ["madera", "marmol", "metal"][self as usize]
    }
}

/// Qué tablero es: decide los dibujos de la cara de arriba.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Tablero {
    Cuadros,
    Backgammon,
    /// Solo las figuras, puestas encima de la mesa.
    Nada,
}

/// Una figura puesta en su sitio.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Cuerpo {
    pub malla: Malla,
    pub en: V3,
    /// Giro sobre sí misma.
    pub vuelta: f32,
    /// Los ejes de un giro cualquiera, para los dados y las piezas que caen. Se aplica después de `vuelta`.
    pub ejes: [V3; 3],
    pub escala: f32,
    /// 0 las claras, 1 las oscuras.
    pub lado: f32,
    /// Para que no haya dos con las mismas vetas.
    pub semilla: f32,
    pub opaca: f32,
    /// Un color que la enciende, y cuánto.
    pub brillo: [f32; 4],
}

pub(crate) const DERECHA: [V3; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

pub(crate) const CUERPO: Cuerpo = Cuerpo {
    malla: Malla::Peon,
    en: [0.0; 3],
    vuelta: 0.0,
    ejes: DERECHA,
    escala: 1.0,
    lado: 0.0,
    semilla: 0.0,
    opaca: 1.0,
    brillo: [0.0; 4],
};

/// Los ejes que salen de girar `g` alrededor de `eje`.
pub(crate) fn girado(eje: V3, g: f32) -> [V3; 3] {
    let e = unidad(eje);
    let (s, c) = g.sin_cos();
    DERECHA.map(|v| {
        let a = cruz(e, v);
        let k = escalar(e, v) * (1.0 - c);
        std::array::from_fn(|i| v[i] * c + a[i] * s + e[i] * k)
    })
}

/// Primero `b` y después `a`.
pub(crate) fn y_luego(b: [V3; 3], a: [V3; 3]) -> [V3; 3] {
    b.map(|v| std::array::from_fn(|i| a[0][i] * v[0] + a[1][i] * v[1] + a[2][i] * v[2]))
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Camara {
    pub ojo: V3,
    /// Hacia la derecha, hacia arriba y hacia dentro de la pantalla.
    pub ejes: [V3; 3],
    /// Puntos de pantalla por unidad a un paso del ojo, y dónde cae el centro.
    pub foco: f32,
    pub centro: (f32, f32),
}

impl Camara {
    /// Mira a `a` desde `lejos`, con esa inclinación (0 a ras del suelo, 90° desde arriba), y ajusta el zoom para que
    /// todos los puntos quepan justos en `zona`.
    pub fn encajar(a: V3, lejos: f32, alto: f32, lado: f32, zona: Caja, puntos: &[V3]) -> Self {
        let (sa, ca) = alto.sin_cos();
        let (sl, cl) = lado.sin_cos();
        let atras = [sl * ca, sa, cl * ca];
        let ojo = suma(a, atras, lejos);
        let dentro = [-atras[0], -atras[1], -atras[2]];
        let derecha = [cl, 0.0, -sl];
        let arriba = cruz(derecha, dentro);
        let mut c = Camara { ojo, ejes: [derecha, arriba, dentro], foco: 1.0, centro: (0.0, 0.0) };
        let (mut x0, mut x1, mut y0, mut y1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
        for p in puntos {
            let (x, y) = c.en_pantalla(*p);
            (x0, x1, y0, y1) = (x0.min(x), x1.max(x), y0.min(y), y1.max(y));
        }
        c.foco = (zona.w / (x1 - x0)).min(zona.h / (y1 - y0));
        let medio = zona.centro();
        c.centro = (medio.0 - c.foco * (x0 + x1) / 2.0, medio.1 - c.foco * (y0 + y1) / 2.0);
        c
    }

    pub fn en_pantalla(&self, p: V3) -> (f32, f32) {
        let v = resta(p, self.ojo);
        let k = self.foco / escalar(v, self.ejes[2]).max(0.01);
        (self.centro.0 + escalar(v, self.ejes[0]) * k, self.centro.1 - escalar(v, self.ejes[1]) * k)
    }

    /// Los puntos de pantalla que mide una unidad en ese sitio.
    pub fn medida(&self, p: V3) -> f32 {
        self.foco / escalar(resta(p, self.ojo), self.ejes[2]).max(0.01)
    }

    /// La dirección en que se mira desde ese punto de la pantalla.
    fn rayo(&self, (x, y): (f32, f32)) -> V3 {
        let (a, b) = ((x - self.centro.0) / self.foco, (self.centro.1 - y) / self.foco);
        unidad(suma(suma(self.ejes[2], self.ejes[0], a), self.ejes[1], b))
    }

    /// Dónde toca a la altura `y` lo que hay debajo de ese punto de la pantalla.
    pub fn en_el_plano(&self, punto: (f32, f32), y: f32) -> Option<V3> {
        let d = self.rayo(punto);
        let t = (y - self.ojo[1]) / d[1];
        (d[1] < -1e-4 && t > 0.0).then(|| suma(self.ojo, d, t))
    }

    /// Si el punto de la pantalla da en un cilindro puesto de pie, y a qué distancia del ojo.
    pub fn toca(&self, punto: (f32, f32), pie: V3, (radio, alto): (f32, f32)) -> Option<f32> {
        let (d, o) = (self.rayo(punto), resta(self.ojo, pie));
        let (a, b) = (d[0] * d[0] + d[2] * d[2], o[0] * d[0] + o[2] * d[2]);
        let c = o[0] * o[0] + o[2] * o[2] - radio * radio;
        let raiz = b * b - a * c;
        if raiz < 0.0 || a < 1e-9 {
            // Casi en vertical: solo puede darle por arriba.
            let p = suma(o, d, (alto - o[1]) / d[1]);
            return (p[0] * p[0] + p[2] * p[2] <= radio * radio).then_some((alto - o[1]) / d[1]);
        }
        let (t0, t1) = ((-b - raiz.sqrt()) / a, (-b + raiz.sqrt()) / a);
        let y = |t: f32| o[1] + d[1] * t;
        if (0.0..=alto).contains(&y(t0)) {
            return Some(t0);
        }
        // O por la cara de arriba.
        let t = (alto - o[1]) / d[1];
        (t >= t0 && t <= t1).then_some(t)
    }

    /// La matriz que lleva del mundo a la pantalla, por columnas.
    pub fn matriz(&self, tam: (f32, f32)) -> [[f32; 4]; 4] {
        let [d, a, n] = self.ejes;
        let (fx, fy) = (2.0 * self.foco / tam.0, 2.0 * self.foco / tam.1);
        let (cx, cy) = (2.0 * self.centro.0 / tam.0 - 1.0, 1.0 - 2.0 * self.centro.1 / tam.1);
        let (cerca, lejos) = (2.0f32, 90.0f32);
        let k = lejos / (lejos - cerca);
        let filas = [
            std::array::from_fn::<f32, 3, _>(|i| d[i] * fx + n[i] * cx),
            std::array::from_fn(|i| a[i] * fy + n[i] * cy),
            std::array::from_fn(|i| n[i] * k),
            n,
        ];
        let sueltos = [0.0, 0.0, -cerca * k, 0.0];
        let fin: [f32; 4] = std::array::from_fn(|f| sueltos[f] - escalar(filas[f], self.ojo));
        std::array::from_fn(|c| std::array::from_fn(|f| if c < 3 { filas[f][c] } else { fin[f] }))
    }
}

/// Un tablero entero, listo para pintarse.
#[derive(Clone, PartialEq, Debug)]
pub struct Mundo3 {
    pub(crate) camara: Camara,
    /// De qué parte de la ventana no se sale.
    pub(crate) zona: Caja,
    pub(crate) tablero: Tablero,
    pub(crate) material: Material,
    pub(crate) cuerpos: Vec<Cuerpo>,
    /// Las casillas encendidas: un color y cuánto. En el backgammon, un sitio por punto.
    pub(crate) casillas: [[f32; 4]; 64],
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn lo_que_se_ve_es_lo_que_se_toca() {
        let zona = Caja::new(100.0, 40.0, 900.0, 600.0);
        let puntos: Vec<V3> = [-4.0, 4.0].iter().flat_map(|x| [-4.0, 4.0].map(|z| [*x, 0.0, z])).collect();
        for (alto, lado) in [(0.9, 0.0), (1.2, 0.4), (1.55, -2.0)] {
            let c = Camara::encajar([0.0; 3], 16.0, alto, lado, zona, &puntos);
            for p in &puntos {
                let (x, y) = c.en_pantalla(*p);
                assert!(zona.crece(0.5).tiene((x, y)), "({x}, {y})");
                let q = c.en_el_plano((x, y), 0.0).unwrap();
                assert!(resta(q, *p).iter().all(|d| d.abs() < 0.01), "{q:?} en vez de {p:?}");
                // Y la gráfica lo pone en el mismo sitio.
                let m = c.matriz((1200.0, 700.0));
                let s: [f32; 4] = std::array::from_fn(|f| (0..3).map(|k| m[k][f] * p[k]).sum::<f32>() + m[3][f]);
                let en = ((s[0] / s[3] + 1.0) * 600.0, (1.0 - s[1] / s[3]) * 350.0);
                assert!((en.0 - x).abs() < 0.1 && (en.1 - y).abs() < 0.1, "{en:?} en vez de ({x}, {y})");
                assert!((0.0..1.0).contains(&(s[2] / s[3])));
            }
            let pie = [1.5, 0.0, -0.5];
            assert!(c.toca(c.en_pantalla([1.5, 0.5, -0.5]), pie, (0.3, 1.0)).is_some());
            assert!(c.toca(c.en_pantalla([2.5, 0.0, 0.5]), pie, (0.3, 1.0)).is_none());
        }
    }

    #[test]
    fn los_giros_se_suman() {
        let medio = girado([0.3, 1.0, 0.2], 0.7);
        let (dos, entero) = (y_luego(medio, medio), girado([0.3, 1.0, 0.2], 1.4));
        for (a, b) in dos.iter().zip(&entero) {
            assert!(resta(*a, *b).iter().all(|d| d.abs() < 1e-5));
        }
    }
}
