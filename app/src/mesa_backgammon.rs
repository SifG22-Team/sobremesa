//! La mesa del backgammon: el tablero con sus bandejas, las fichas, los dados que ruedan y quién contesta.

use crate::aparte::{Aparte, Efecto, Fin, Leccion, Ventana, Vuelta, DURA_EL_GUINO, DURA_LA_PISTA};
use crate::arte::Peso;
use crate::cuadro::{Caja, Clase as Pinta, Cuadro, Pieza as Trozo, BASE};
use crate::escena::{acerca, Orden, Sonido};
use crate::guia::Idea;
use crate::interfaz::{con, Dato, Pluma, MARFIL};
use crate::juego::modo_de_backgammon;
use crate::mallas::{Malla, BANDEJA, BARRA as LISTON, BG, BORDE, FICHA, GRUESO, PARED, V3};
use crate::mundo3::{girado, y_luego, Camara, Cuerpo, Mundo3, Tablero, CUERPO};
use crate::pistas::mayuscula;
use crate::tableros::{entre, fuera_de, lejos, suave, Tramo, Viaje};
use nucleo::backgammon::{dados_de, enfrente, Backgammon, Paso, Posicion, BARRA, FUERA};
use nucleo::busca_backgammon::{consejo, pensar, Motivo};
use std::collections::VecDeque;
use std::f32::consts::{FRAC_PI_2, PI};
use std::sync::mpsc::{channel, Receiver, TryRecvError};

const DORADO: [f32; 3] = [1.00, 0.74, 0.26];
const VERDE: [f32; 3] = [0.30, 0.78, 0.42];
const ROJO: [f32; 3] = [0.95, 0.20, 0.14];
const SENTADO: f32 = 0.98;
const DESDE_ARRIBA: f32 = 1.48;
/// Lo que tarda un dado en pararse, y lo que tarda en salir el siguiente.
const RUEDA: f32 = 1.05;
const DETRAS: f32 = 0.08;
/// Lo que mide un dado.
const DADO: f32 = 0.62;
/// De una ficha a la siguiente de su fila.
const HUECO: f32 = 0.81;
/// Segundos que tarda la pista en enseñar un paso.
const PASO_DE_PISTA: f32 = 1.05;

/// Cómo se ve una ficha.
struct Vista {
    quien: usize,
    /// En qué punto está, contado desde su lado, y cuántas tiene debajo o delante.
    punto: u8,
    piso: usize,
    va: Viaje,
    /// 1 cuando ya ha salido y está de canto en la bandeja.
    canto: f32,
    brillo: f32,
    color: [f32; 3],
    alza: f32,
    tiembla: f32,
    suena: bool,
}

struct Dado {
    valor: u8,
    quien: usize,
    en: V3,
    /// Cómo queda girado al pararse, y alrededor de qué rueda.
    gira: f32,
    eje: V3,
    /// De dónde viene.
    desde: V3,
    gastado: f32,
}

/// Una ficha y los sitios a los que puede llegar, con los pasos que hay que dar.
type Salidas = Vec<(u8, Vec<(u8, Vec<Paso>)>)>;
type Consejo = Option<(Vec<Paso>, Motivo)>;

pub(crate) struct MesaDeBackgammon {
    b: Backgammon,
    vistas: Vec<Vista>,
    dados: Vec<Dado>,
    /// Segundos que llevan rodando.
    rueda: f32,
    parados: bool,
    salidas: Salidas,
    /// Lo que aún tiene que mover quien tiene el turno, ya decidido.
    por_hacer: VecDeque<Paso>,
    /// Los pasos de este turno que se han deshecho.
    rehechos: Vec<Paso>,
    elegida: Option<u8>,
    antes: Option<u8>,
    apretado: Option<u8>,
    en_los_dados: bool,
    arrastra: Option<((f32, f32), bool)>,
    encima: Option<u8>,
    pista: Option<(Vec<Paso>, f32)>,
    guino: Option<(u8, f32)>,
    piensa: Option<Receiver<Vec<Paso>>>,
    consejo: Option<Receiver<Consejo>>,
    consejo_listo: Option<Consejo>,
    /// Los pasos que pide la guía en este turno, y por qué.
    plan: Option<(Vec<Paso>, Motivo)>,
    guiada: bool,
    pausa: f32,
    alto: f32,
    vuelta: Vuelta,
    vista_entera: bool,
}

/// Dónde está el medio de la columna `i`, de 0 a 11 de izquierda a derecha.
fn columna(i: u8) -> f32 {
    i as f32 + if i < 6 { -6.8 } else { -5.5 }
}

/// Dónde va la ficha número `n` de ese punto, contado desde el lado de `quien`.
fn sitio(quien: usize, punto: u8, n: usize) -> V3 {
    let signo = if quien == 0 { 1.0 } else { -1.0 };
    match punto {
        FUERA => [(BANDEJA.0 + BANDEJA.1 + BG.0) / 2.0, FICHA.0, signo * (BG.1 - 0.14 - (n + 1) as f32 * 0.172)],
        // En la barra esperan del lado por el que van a entrar.
        BARRA => [LISTON.0, PARED + (n / 4) as f32 * FICHA.1, -signo * (1.05 + (n % 4) as f32 * HUECO)],
        _ => {
            let p = if quien == 0 { punto } else { enfrente(punto) };
            let (x, z) = if p <= 12 { (columna(12 - p), 1.0) } else { (columna(p - 13), -1.0) };
            // Cinco en la primera fila, cuatro encima de ellas, tres…
            let (mut piso, mut i, mut caben) = (0, n, 5);
            while i >= caben && caben > 1 {
                (i, piso, caben) = (i - caben, piso + 1, caben - 1);
            }
            let fuera = BG.1 - 0.06 - FICHA.0 - (i as f32 + piso as f32 * 0.5) * HUECO;
            [x, piso as f32 * FICHA.1, z * fuera]
        }
    }
}

/// El punto que hay en ese sitio del tablero, contado desde el lado del jugador.
fn punto_de(p: V3) -> Option<u8> {
    let (x, z) = (p[0], p[2]);
    if z.abs() > BG.1 || x.abs() > BG.0 {
        return None;
    }
    if x > BANDEJA.0 - BANDEJA.1 {
        return (z > 0.0).then_some(FUERA);
    }
    if (x - LISTON.0).abs() <= LISTON.1 {
        return Some(BARRA);
    }
    let i = if x < LISTON.0 { x + 7.3 } else { x + 6.0 }.floor().clamp(0.0, 11.0) as u8;
    Some(if z > 0.0 { 12 - i } else { 13 + i })
}

/// El giro que deja ese número hacia arriba.
pub(crate) fn cara(valor: u8) -> [V3; 3] {
    let (x, z) = ([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
    match valor {
        1 => girado(x, -FRAC_PI_2),
        2 => girado(x, 0.0),
        3 => girado(z, FRAC_PI_2),
        4 => girado(z, -FRAC_PI_2),
        5 => girado(x, PI),
        _ => girado(x, FRAC_PI_2),
    }
}

/// «6 y 1», «doble 4».
fn tirada_dicha((a, b): (u8, u8)) -> String {
    if a == b {
        format!("doble {a}")
    } else {
        format!("{} y {}", a.max(b), a.min(b))
    }
}

fn junta(partes: &[String]) -> String {
    match partes {
        [] => String::new(),
        [una] => una.clone(),
        [antes @ .., fin] => format!("{} y {fin}", antes.join(", ")),
    }
}

/// «Entra en el 20 y mueve dos del 8 al 5».
fn dichos(pasos: &[Paso]) -> String {
    // Si la misma ficha anda varias veces seguidas, se dice de dónde sale y adónde llega.
    let mut enteros: Vec<Paso> = Vec::new();
    for p in pasos {
        match enteros.last_mut() {
            Some(u) if u.a == p.de && u.de != BARRA && p.a != FUERA => u.a = p.a,
            _ => enteros.push(*p),
        }
    }
    let mut grupos: Vec<(u8, u8, usize)> = Vec::new();
    for p in enteros {
        match grupos.iter_mut().find(|g| (g.0, g.1) == (p.de, p.a)) {
            Some(g) => g.2 += 1,
            None => grupos.push((p.de, p.a, 1)),
        }
    }
    let numero = |n: usize| ["", "una", "dos", "tres", "cuatro"][n.min(4)];
    let (mut entran, mut mueven, mut salen) = (vec![], vec![], vec![]);
    for (de, a, n) in grupos {
        match (de, a) {
            (BARRA, a) if n > 1 => entran.push(format!("{} en el {a}", numero(n))),
            (BARRA, a) => entran.push(format!("en el {a}")),
            (de, FUERA) => salen.push(format!("{} del {de}", numero(n))),
            (de, a) if n > 1 => mueven.push(format!("{} del {de} al {a}", numero(n))),
            (de, a) => mueven.push(format!("del {de} al {a}")),
        }
    }
    let frases: Vec<String> = [("entra", entran), ("mueve", mueven), ("saca", salen)]
        .into_iter()
        .filter(|f| !f.1.is_empty())
        .map(|(verbo, f)| format!("{verbo} {}", junta(&f)))
        .collect();
    mayuscula(&frases.join("; "))
}

fn porque(m: Motivo) -> String {
    match m {
        Motivo::Unica => "no se puede hacer otra cosa".into(),
        Motivo::Gana => "y con eso ganas".into(),
        Motivo::Come => "te comes una suelta, que tiene que volver a empezar".into(),
        Motivo::Entra => "hasta que no entra la de la barra no se mueve ninguna".into(),
        Motivo::Saca => "las que salen ya están en casa".into(),
        Motivo::Corre => "ya os habéis cruzado y solo cuenta correr".into(),
        Motivo::Cierra(p) => format!("con dos juntas, el {p} queda cerrado para el otro"),
        Motivo::Escapa => "las de atrás se escapan antes de que las encierren".into(),
        Motivo::Cubre => "así quedan menos fichas sueltas".into(),
        Motivo::Acerca => "se acercan a casa sin mucho peligro".into(),
    }
}

/// Lo que enseña cada motivo.
fn idea(m: Motivo) -> Idea {
    match m {
        Motivo::Come => Idea::Comer,
        Motivo::Cierra(_) => Idea::Cerrar,
        Motivo::Escapa => Idea::Escapar,
        Motivo::Entra => Idea::Entrar,
        Motivo::Saca | Motivo::Gana => Idea::Sacar,
        Motivo::Corre => Idea::Correr,
        Motivo::Cubre => Idea::Apoyar,
        Motivo::Acerca | Motivo::Unica => Idea::Avanzar,
    }
}

impl MesaDeBackgammon {
    fn con(b: Backgammon, guiada: bool) -> Self {
        let p = *b.posicion();
        let vistas = (0..2).flat_map(|quien| {
            (0..=BARRA).flat_map(move |punto| (0..p.fichas[quien][punto as usize]).map(move |n| (quien, punto, n)))
        });
        let vistas = vistas.map(|(quien, punto, n)| Vista {
            quien,
            punto,
            piso: n as usize,
            va: Viaje::en(sitio(quien, punto, n as usize)),
            canto: f32::from(punto == FUERA),
            brillo: 0.0,
            color: DORADO,
            alza: 0.0,
            tiembla: 0.0,
            suena: false,
        });
        let mut m = MesaDeBackgammon {
            vistas: vistas.collect(),
            b,
            dados: Vec::new(),
            rueda: 0.0,
            parados: false,
            salidas: Vec::new(),
            por_hacer: VecDeque::new(),
            rehechos: Vec::new(),
            elegida: None,
            antes: None,
            apretado: None,
            en_los_dados: false,
            arrastra: None,
            encima: None,
            pista: None,
            guino: None,
            piensa: None,
            consejo: None,
            consejo_listo: None,
            plan: None,
            guiada,
            pausa: 0.0,
            alto: SENTADO,
            vuelta: Vuelta::default(),
            vista_entera: false,
        };
        m.coger_los_dados();
        m.cambia();
        m
    }

    pub fn nueva(numero: u64, nivel: u8) -> Self {
        Self::con(Backgammon::new(numero, nivel), false)
    }

    pub fn leida(texto: &str) -> Option<Self> {
        Backgammon::leido(texto).map(|b| {
            let mut m = Self::con(b, false);
            (m.rueda, m.parados) = (RUEDA * 2.0, true);
            m
        })
    }

    pub fn de_guia(numero: u64) -> Self {
        Self::con(Backgammon::new(numero, 1), true)
    }

    /// Prepara los dados de la tirada que toca, antes de echarlos a rodar.
    fn coger_los_dados(&mut self) {
        let (a, b) = self.b.tirada();
        let turno = self.b.turno();
        // Del lado de quien tira. En la primera, cada uno tira el suyo.
        let de_quien: Vec<(u8, usize, f32)> = if self.b.es_la_primera() {
            vec![(a, 0, 3.0), (b, 1, -5.9)]
        } else {
            let v = dados_de((a, b));
            let medio = if turno == 0 { 3.0 } else { -4.3 };
            let n = v.len() as f32;
            v.iter().enumerate().map(|(i, d)| (*d, turno, medio + (i as f32 - (n - 1.0) / 2.0) * 0.98)).collect()
        };
        let suerte = self.b.numero as f32 * 0.618 + self.b.jugados().len() as f32 * 1.7;
        self.dados = de_quien
            .into_iter()
            .enumerate()
            .map(|(i, (valor, quien, x))| {
                let azar = |k: f32| ((suerte + i as f32 * 2.3 + k) * 12.9898).sin();
                let signo = if quien == 0 { 1.0 } else { -1.0 };
                let en = [x, 0.0, azar(0.0) * 0.26];
                let desde = [x + 1.6 + azar(1.0), 0.0, signo * (BG.1 + 2.4)];
                // Rueda hacia donde va.
                let eje = [en[2] - desde[2], 0.0, desde[0] - en[0]];
                Dado { valor, quien, en, gira: azar(2.0) * 0.55, eje, desde, gastado: 0.0 }
            })
            .collect();
        (self.rueda, self.parados) = (0.0, false);
    }

    /// Ha cambiado lo que se puede hacer.
    fn cambia(&mut self) {
        self.salidas.clear();
        if self.b.turno() != 0 || self.b.ganador().is_some() {
            return;
        }
        let primeros = self.b.pasos();
        let mut desde: Vec<u8> = primeros.iter().map(|p| p.de).collect();
        desde.dedup();
        for de in desde {
            self.salidas.push((de, self.llegadas(de)));
        }
    }

    /// Adónde se puede llevar la ficha de ese punto, con uno o con varios dados.
    fn llegadas(&self, de: u8) -> Vec<(u8, Vec<Paso>)> {
        let mut v: Vec<(u8, Vec<Paso>, usize)> = Vec::new();
        let mut cola = VecDeque::from([(*self.b.posicion(), self.b.quedan(), de, Vec::<Paso>::new(), 0)]);
        while let Some((p, dados, en, camino, comidas)) = cola.pop_front() {
            if en == FUERA {
                continue;
            }
            for paso in p.pasos(0, &dados).into_iter().filter(|x| x.de == en) {
                let mut q = p;
                let comidas = comidas + usize::from(q.mover(0, paso));
                let mut quedan = dados.clone();
                if let Some(i) = quedan.iter().position(|d| *d == paso.dado) {
                    quedan.remove(i);
                }
                let mut camino = camino.clone();
                camino.push(paso);
                match v.iter_mut().find(|x| x.0 == paso.a) {
                    // Por dos caminos igual de largos, mejor el que come.
                    Some(x) if x.1.len() == camino.len() && x.2 < comidas => (x.1, x.2) = (camino.clone(), comidas),
                    Some(_) => {}
                    None => v.push((paso.a, camino.clone(), comidas)),
                }
                cola.push_back((q, quedan, paso.a, camino, comidas));
            }
        }
        v.into_iter().map(|x| (x.0, x.1)).collect()
    }

    fn desde(&self, de: u8) -> &[(u8, Vec<Paso>)] {
        self.salidas.iter().find(|s| s.0 == de).map_or(&[], |s| &s.1)
    }

    fn hasta(&self, de: u8, a: u8) -> Option<&Vec<Paso>> {
        self.desde(de).iter().find(|s| s.0 == a).map(|s| &s.1)
    }

    /// La ficha de más arriba o más adentro de ese punto.
    fn la_de(&self, quien: usize, punto: u8) -> Option<usize> {
        let suyas = self.vistas.iter().enumerate().filter(|(_, v)| v.quien == quien && v.punto == punto);
        suyas.max_by_key(|(_, v)| v.piso).map(|(i, _)| i)
    }

    fn hay_en(&self, quien: usize, punto: u8) -> usize {
        self.b.posicion().fichas[quien][punto as usize] as usize
    }

    fn quieta(&self) -> bool {
        self.vistas.iter().all(|v| v.va.quieto())
    }

    fn puedo(&self) -> bool {
        self.b.turno() == 0 && self.parados && self.por_hacer.is_empty() && self.b.ganador().is_none()
    }

    /// Da un paso de quien tiene el turno.
    fn da(&mut self, p: Paso, arrastrada: bool, efectos: &mut Vec<Efecto>) -> bool {
        let quien = self.b.turno();
        let Some(i) = self.la_de(quien, p.de) else { return false };
        let n = self.hay_en(quien, p.a);
        let otra = self.la_de(1 - quien, enfrente(p.a.max(1))).filter(|_| p.a != FUERA);
        let Some(come) = self.b.mover(p) else { return false };
        let a = sitio(quien, p.a, n);
        let largo = lejos(self.vistas[i].va.en, a);
        let (salto, dura) = if arrastrada { (0.0, 0.10) } else { (0.45 + 0.09 * largo, 0.24 + 0.03 * largo) };
        let v = &mut self.vistas[i];
        (v.punto, v.piso, v.suena) = (p.a, n, true);
        v.va.sale([Tramo { a, salto, dura, espera: 0.0 }]);
        if let Some(k) = otra.filter(|_| come) {
            let n = self.hay_en(1 - quien, BARRA) - 1;
            let v = &mut self.vistas[k];
            (v.punto, v.piso, v.suena) = (BARRA, n, true);
            let a = sitio(1 - quien, BARRA, n);
            v.va.sale([Tramo { a, salto: 1.5, dura: 0.55, espera: dura * 0.75 }]);
        }
        (self.consejo, self.consejo_listo, self.guino) = (None, None, None);
        if quien == 0 {
            (self.elegida, self.pista) = (None, None);
            if let Some((pasos, _)) = &mut self.plan {
                if let Some(k) = pasos.iter().position(|x| (x.de, x.a) == (p.de, p.a)) {
                    pasos.remove(k);
                }
            }
            efectos.push(Efecto::Jugado);
        }
        self.cambia();
        true
    }

    /// Recoge los dados y le da el turno al otro.
    fn recoger(&mut self, efectos: &mut Vec<Efecto>) {
        let mio = self.b.turno() == 0;
        if !self.b.pasar() {
            return;
        }
        (self.elegida, self.pista, self.guino, self.plan) = (None, None, None, None);
        (self.piensa, self.consejo, self.consejo_listo) = (None, None, None);
        self.rehechos.clear();
        self.coger_los_dados();
        self.pausa = 0.25;
        self.cambia();
        let hecho = if mio { Efecto::Jugado } else { Efecto::Guarda };
        efectos.extend([Efecto::Suena(Sonido::Roce, 0.0), hecho, Efecto::Turno]);
    }

    /// Lleva cada ficha a donde dicen las reglas, sin pararse en cómo ha llegado.
    fn sincronizar(&mut self, andando: bool) {
        let p: Posicion = *self.b.posicion();
        for quien in 0..2 {
            let mut faltan: Vec<(u8, usize)> = (0..=BARRA)
                .flat_map(|punto| (0..p.fichas[quien][punto as usize] as usize).map(move |n| (punto, n)))
                .collect();
            let mut libres = Vec::new();
            for (i, v) in self.vistas.iter().enumerate().filter(|(_, v)| v.quien == quien) {
                match faltan.iter().position(|f| *f == (v.punto, v.piso)) {
                    Some(k) => drop(faltan.remove(k)),
                    None => libres.push(i),
                }
            }
            for (i, (punto, piso)) in libres.into_iter().zip(faltan) {
                (self.vistas[i].punto, self.vistas[i].piso) = (punto, piso);
            }
        }
        for v in &mut self.vistas {
            let a = sitio(v.quien, v.punto, v.piso);
            if andando && lejos(v.va.en, a) + (v.va.en[1] - a[1]).abs() > 0.01 {
                v.va.sale([Tramo { a, salto: 0.5, dura: 0.30, espera: 0.0 }]);
            } else {
                v.va.se_queda(a);
            }
        }
        self.cambia();
    }

    fn camara(&self, v: &Ventana) -> Camara {
        let e = v.escala;
        let (arriba, abajo) = (v.cima + 12.0 * e, v.abajo - 14.0 * e);
        let zona = Caja::new(16.0 * e, arriba, v.tam.0 - 32.0 * e, abajo - arriba);
        let (x, z) = (BG.0 + BORDE, BG.1 + BORDE);
        let puntos: Vec<V3> = [-1.0, 1.0]
            .into_iter()
            .flat_map(|a| [-1.0, 1.0].map(|b| (a * x, b * z)))
            .flat_map(|(x, z)| [[x, PARED, z], [x, -GRUESO, z]])
            .collect();
        Camara::encajar([0.0; 3], 24.0, self.alto + self.vuelta.alto, self.vuelta.lado, zona, &puntos)
    }

    /// El punto que hay debajo del ratón, contado desde el lado del jugador.
    fn punto_en(&self, r: (f32, f32), v: &Ventana) -> Option<u8> {
        let camara = self.camara(v);
        let mut cerca: Option<(f32, u8)> = None;
        for f in self.vistas.iter().filter(|f| f.va.quieto() && f.punto != FUERA) {
            if let Some(t) = camara.toca(r, f.va.en, FICHA).filter(|t| cerca.is_none_or(|c| *t < c.0)) {
                let suyo = if f.quien == 0 || f.punto == BARRA { f.punto } else { enfrente(f.punto) };
                cerca = Some((t, suyo));
            }
        }
        cerca.map(|c| c.1).or_else(|| camara.en_el_plano(r, 0.0).and_then(punto_de))
    }

    /// Si el ratón está encima de los dados y ya se pueden recoger.
    fn dados_en(&self, r: (f32, f32), v: &Ventana) -> bool {
        let camara = self.camara(v);
        self.puedo()
            && self.b.listo()
            && self.dados.iter().any(|d| camara.toca(r, d.en, (DADO * 0.72, DADO * 1.1)).is_some())
    }

    fn niega(&mut self, de: u8, porque: String, efectos: &mut Vec<Efecto>) {
        if let Some(i) = self.la_de(0, de) {
            self.vistas[i].tiembla = 0.34;
        }
        efectos.extend([Efecto::Suena(Sonido::Fallo, 0.0), Efecto::Avisa(porque)]);
    }

    fn lo_que_queda(&self) -> String {
        match &self.b.quedan()[..] {
            [a, b] if a != b => format!("un {a} y un {b}"),
            [a, ..] => format!("un {a}"),
            [] => "los dados".into(),
        }
    }

    fn por_que_ninguna(&self, de: u8) -> String {
        let p = self.b.posicion();
        if self.b.listo() {
            return "Ya no puedes mover más: recoge los dados".into();
        }
        if p.fichas[0][BARRA as usize] > 0 && de != BARRA {
            return "Primero tiene que entrar la ficha que está en la barra".into();
        }
        if self.b.quedan().iter().any(|d| p.paso(0, de, *d).is_some()) {
            return "Hay que poder usar los dos dados: empieza por otra".into();
        }
        format!("Con {} esa no puede ir a ningún sitio", self.lo_que_queda())
    }

    fn por_que_no(&self, de: u8, a: u8) -> String {
        let p = self.b.posicion();
        if self.desde(de).is_empty() {
            return self.por_que_ninguna(de);
        }
        match a {
            BARRA => "A la barra solo van las que se comen".into(),
            FUERA if !p.en_casa(0) => "Para sacar fichas tienen que estar todas en los seis últimos puntos".into(),
            _ if a >= de => "Las fichas van siempre hacia tu casa, abajo a la derecha".into(),
            _ if p.enemigas(0, a) >= 2 => "Ahí hay dos o más del otro: está cerrado".into(),
            _ => format!("Con {} no se llega ahí", self.lo_que_queda()),
        }
    }

    fn intenta(&mut self, de: u8, a: u8, arrastrada: bool, efectos: &mut Vec<Efecto>) -> bool {
        let Some(pasos) = self.hasta(de, a).cloned() else {
            let porque = self.por_que_no(de, a);
            self.niega(de, porque, efectos);
            return false;
        };
        if let Some((plan, _)) = self.plan.as_ref().filter(|_| self.guiada) {
            let mut quedan = plan.clone();
            let suyos = pasos.iter().all(|p| {
                let k = quedan.iter().position(|x| (x.de, x.a) == (p.de, p.a));
                k.map(|k| quedan.remove(k)).is_some()
            });
            if !suyos {
                self.niega(de, "Esa también vale, pero para aprender haz la que está encendida".into(), efectos);
                return false;
            }
        }
        self.rehechos.clear();
        let hecho = self.da(pasos[0], arrastrada && pasos.len() == 1, efectos);
        self.por_hacer.extend(&pasos[1..]);
        if self.por_hacer.is_empty() {
            efectos.push(Efecto::Turno);
        }
        hecho
    }

    /// Empieza a pensar la pista, para que esté lista cuando se pida.
    fn prepara_el_consejo(&mut self) {
        if self.consejo.is_none() && self.consejo_listo.is_none() {
            let (manda, llega) = channel();
            let b = self.b.clone();
            std::thread::spawn(move || manda.send(consejo(&b)));
            self.consejo = Some(llega);
        }
    }

    fn el_consejo(&mut self) -> Consejo {
        if !self.puedo() || self.b.listo() {
            return None;
        }
        self.prepara_el_consejo();
        if let Some(c) = self.consejo.take() {
            self.consejo_listo = c.recv().ok();
        }
        self.consejo_listo.clone().flatten()
    }

    fn ya_se_han_parado(&self) -> bool {
        self.rueda >= RUEDA + DETRAS * self.dados.len() as f32
    }

    /// Lo que pasa cuando todo está quieto: el otro juega, o se ve cómo acaba.
    fn llevar_el_turno(&mut self, dt: f32, v: &Ventana, efectos: &mut Vec<Efecto>) -> bool {
        if self.pausa > 0.0 {
            self.pausa -= dt;
            return true;
        }
        if let Some(p) = self.por_hacer.pop_front() {
            self.da(p, false, efectos);
            if self.por_hacer.is_empty() && self.b.turno() == 0 {
                efectos.push(Efecto::Turno);
            }
            if self.b.turno() == 1 {
                self.pausa = 0.10;
            }
            return true;
        }
        if self.b.ganador().is_some() {
            return !std::mem::replace(&mut self.vista_entera, true);
        }
        if !self.parados {
            return true;
        }
        if self.b.turno() == 0 {
            if !self.b.listo() {
                self.prepara_el_consejo();
                if let Some(c) = self.consejo.as_ref().and_then(|c| c.try_recv().ok()) {
                    (self.consejo, self.consejo_listo) = (None, Some(c));
                }
            }
            return self.consejo.is_some();
        }
        match &self.piensa {
            None if self.b.listo() => {
                let nada = self.b.hechos().is_empty().then(|| tirada_dicha(self.b.tirada()));
                self.recoger(efectos);
                self.pausa = if nada.is_some() { 1.1 } else { 0.55 };
                efectos.extend(nada.map(|t| Efecto::Avisa(format!("Con {t} el otro no puede mover"))));
            }
            None => {
                let (manda, llega) = channel();
                let b = self.b.clone();
                std::thread::spawn(move || manda.send(pensar(&b)));
                self.piensa = Some(llega);
                self.pausa = 0.40;
            }
            Some(llega) => match llega.try_recv() {
                Ok(pasos) => (self.por_hacer, self.piensa) = (pasos.into(), None),
                Err(TryRecvError::Disconnected) => self.piensa = None,
                Err(TryRecvError::Empty) => {}
            },
        }
        let _ = v;
        true
    }

    /// Dónde está un dado a los `t` segundos de salir, y cómo está girado.
    fn dado(&self, d: &Dado, i: usize) -> (V3, [V3; 3]) {
        let k = ((self.rueda - DETRAS * i as f32) / RUEDA).clamp(0.0, 1.0);
        let falta = (1.0 - k) * (1.0 - k);
        let mut en = entre(d.en, d.desde, falta);
        en[1] = DADO / 2.0 + 2.3 * falta * (k * PI * 2.5).cos().abs();
        let parado = y_luego(cara(d.valor), girado([0.0, 1.0, 0.0], d.gira));
        (en, y_luego(parado, girado(d.eje, -falta * 11.0)))
    }

    /// Dónde va el botón de recoger los dados: en el medio de la mitad izquierda, entre las dos filas.
    fn boton(&self, v: &Ventana) -> Caja {
        let camara = self.camara(v);
        let (x, y) = camara.en_pantalla([-4.1, 0.0, 0.0]);
        let k = camara.medida([-4.1, 0.0, 0.0]);
        let (w, h) = ((3.7 * k).max(178.0 * v.escala), (0.78 * k).max(38.0 * v.escala));
        Caja::new(x - w / 2.0, y - h / 2.0, w, h)
    }

    fn cuerpo(&self, f: &Vista, n: f32) -> Cuerpo {
        let mut en = f.va.en;
        en[1] += f.alza;
        if f.tiembla > 0.0 {
            en[0] += (f.tiembla * 46.0).sin() * f.tiembla * 0.28;
        }
        let ejes = if f.canto > 0.0 { girado([1.0, 0.0, 0.0], f.canto * FRAC_PI_2) } else { CUERPO.ejes };
        let brillo = [f.color[0], f.color[1], f.color[2], f.brillo];
        Cuerpo { malla: Malla::Ficha, en, ejes, lado: f.quien as f32, semilla: n, brillo, ..CUERPO }
    }

    /// La pista: unas fichas transparentes dan los pasos uno detrás de otro.
    fn fantasmas(&self, pasos: &[Paso], t: f32, v: &mut Vec<Cuerpo>) {
        let total = pasos.len() as f32 * PASO_DE_PISTA + 0.5;
        let t = t % total;
        let mut p = *self.b.posicion();
        for (i, paso) in pasos.iter().enumerate() {
            let k = (t - i as f32 * PASO_DE_PISTA) / PASO_DE_PISTA;
            let n = p.fichas[0][paso.de as usize].max(1) as usize - 1;
            let (de, a) = (sitio(0, paso.de, n), sitio(0, paso.a, p.fichas[0][paso.a as usize] as usize));
            p.mover(0, *paso);
            if k <= 0.0 {
                continue;
            }
            let va = suave(k / 0.8);
            let mut en = entre(de, a, va);
            en[1] += 0.10 + (va * PI).sin() * 0.7;
            // La que ya ha llegado se queda ahí hasta que acaban todas.
            let opaca = suave(k / 0.15) * suave((total - t) / 0.35) * 0.55;
            let brillo = [DORADO[0], DORADO[1], DORADO[2], 0.5];
            let canto = if paso.a == FUERA { va * FRAC_PI_2 } else { 0.0 };
            let ejes = girado([1.0, 0.0, 0.0], canto);
            v.push(Cuerpo { malla: Malla::Ficha, en, ejes, opaca, brillo, semilla: 40.0, ..CUERPO });
        }
    }

    fn mover_fichas(&mut self, v: &Ventana, dt: f32, efectos: &mut Vec<Efecto>) -> bool {
        let mut movido = false;
        let encima = v.raton.filter(|_| self.puedo()).and_then(|r| self.punto_en(r, v));
        if self.encima != encima {
            (self.encima, movido) = (encima, true);
        }
        if let (Some((desde, va)), Some(r), Some(p)) = (&mut self.arrastra, v.raton, self.elegida) {
            *va |= (r.0 - desde.0).hypot(r.1 - desde.1) > 6.0 * v.escala;
            if *va {
                let donde = self.camara(v).en_el_plano(r, PARED);
                if let (Some(a), Some(i)) = (donde, self.la_de(0, p)) {
                    let en = [a[0].clamp(-BG.0, BG.0), PARED + 0.25, a[2].clamp(-BG.1, BG.1)];
                    let va = &mut self.vistas[i].va;
                    va.en = std::array::from_fn(|k| acerca(va.en[k], en[k], 26.0, dt));
                    movido = true;
                }
            }
        }
        // Si al arrastrar una ficha ha pasado otra cosa, que no se quede en el aire.
        for f in self.vistas.iter_mut().filter(|f| f.va.quieto() && self.arrastra.is_none()) {
            let a = sitio(f.quien, f.punto, f.piso);
            if fuera_de(f.va.en, a) {
                f.va.sale([Tramo { a, salto: 0.0, dura: 0.16, espera: 0.0 }]);
            }
        }
        let arrastrada = self.arrastra.is_some_and(|a| a.1);
        let cima: Vec<Option<usize>> = (0..=BARRA).map(|p| self.la_de(0, p)).collect();
        let es = |i: usize, p: Option<u8>| p.is_some_and(|p| cima[p as usize] == Some(i));
        let puede = |p: Option<u8>| p.filter(|p| self.elegida.is_none() && self.salidas.iter().any(|s| s.0 == *p));
        let (sobre, elegida, guino) = (puede(encima), self.elegida, self.guino.map(|g| g.0));
        let de_la_pista: Vec<u8> = self.pista.iter().flat_map(|p| p.0.iter().map(|x| x.de)).collect();
        for (i, f) in self.vistas.iter_mut().enumerate() {
            movido |= !f.va.quieto();
            if f.va.avanza(dt) && std::mem::take(&mut f.suena) {
                efectos.push(Efecto::Suena(Sonido::Pieza, v.tam.0 * (0.5 + f.va.en[0] / 20.0)));
            }
            if f.tiembla > 0.0 {
                f.tiembla -= dt;
                movido = true;
            }
            let (brillo, color, alza) = if es(i, elegida) {
                (0.85, DORADO, if arrastrada { 0.0 } else { 0.18 })
            } else if es(i, guino) || de_la_pista.iter().any(|p| es(i, Some(*p))) {
                (0.9, DORADO, 0.0)
            } else if es(i, sobre) {
                (0.45, [1.0, 0.92, 0.75], 0.06)
            } else {
                (0.0, f.color, 0.0)
            };
            f.color = color;
            let canto = f32::from(f.punto == FUERA);
            for (valor, meta, ritmo) in
                [(&mut f.brillo, brillo, 12.0), (&mut f.alza, alza, 16.0), (&mut f.canto, canto, 9.0)]
            {
                if (*valor - meta).abs() > 0.004 {
                    *valor = acerca(*valor, meta, ritmo, dt);
                    movido = true;
                } else {
                    *valor = meta;
                }
            }
        }
        movido
    }

    /// Los dados ruedan, se paran y se apagan según se gastan.
    fn mover_dados(&mut self, dt: f32, v: &Ventana, efectos: &mut Vec<Efecto>) -> bool {
        let mut movido = false;
        if !self.parados && self.pausa <= 0.0 && (!v.quieta || self.rueda > 0.0) {
            if self.rueda == 0.0 {
                efectos.push(Efecto::Suena(Sonido::Dados, v.tam.0 / 2.0));
            }
            self.rueda += dt;
            movido = true;
            if self.ya_se_han_parado() {
                self.parados = true;
                let t = tirada_dicha(self.b.tirada());
                if self.b.es_la_primera() && !self.guiada {
                    let quien = if self.b.turno() == 0 { "Empiezas tú" } else { "Empieza el otro" };
                    efectos.push(Efecto::Avisa(format!("{quien}, con {t}")));
                } else if self.b.turno() == 0 && self.b.listo() {
                    efectos.push(Efecto::Avisa(format!("Con {t} no puedes mover ninguna")));
                }
                efectos.push(Efecto::Turno);
            }
        }
        let mut quedan = self.b.quedan();
        for d in &mut self.dados {
            let vivo = match quedan.iter().position(|q| *q == d.valor) {
                Some(k) => {
                    quedan.remove(k);
                    true
                }
                None => false,
            };
            let meta = f32::from(!vivo);
            if (d.gastado - meta).abs() > 0.004 {
                d.gastado = acerca(d.gastado, meta, 9.0, dt);
                movido = true;
            } else {
                d.gastado = meta;
            }
        }
        movido
    }

    fn vuelve_a_su_sitio(&mut self, punto: u8) {
        if let Some(i) = self.la_de(0, punto) {
            let f = &mut self.vistas[i];
            let a = sitio(0, f.punto, f.piso);
            f.va.sale([Tramo { a, salto: 0.0, dura: 0.16, espera: 0.0 }]);
        }
    }
}

impl Aparte for MesaDeBackgammon {
    #[cfg(test)]
    fn de_backgammon(&self) -> Option<&MesaDeBackgammon> {
        Some(self)
    }

    fn modo(&self) -> usize {
        modo_de_backgammon(self.b.nivel)
    }

    fn eleccion(&self) -> (u8, bool) {
        (self.b.nivel, true)
    }

    fn numero(&self) -> u64 {
        self.b.numero
    }

    fn segundos(&self) -> u32 {
        self.b.segundos()
    }

    fn tic(&mut self) {
        self.b.tic();
    }

    fn me_toca(&self) -> bool {
        self.puedo() && self.quieta()
    }

    fn jugadas(&self) -> usize {
        let mios = self.b.jugados().iter().filter(|t| t.quien == 0).count();
        mios + usize::from(self.b.turno() == 0 && !self.b.hechos().is_empty())
    }

    fn visto(&self) -> bool {
        self.vista_entera
    }

    fn desenlace(&self) -> Option<Fin> {
        let gana = self.b.ganador()?;
        let (valor, ganada) = (self.b.posicion().valor(gana), gana == 0);
        let linea = match (valor, ganada) {
            (1, true) => {
                let n = (1..=25).map(|p| self.hay_en(1, p)).sum::<usize>();
                format!("Al otro {}", if n == 1 { "le ha faltado una".into() } else { format!("le han faltado {n}") })
            }
            (1, false) => {
                let n = (1..=25).map(|p| self.hay_en(0, p)).sum::<usize>();
                format!("Te {}", if n == 1 { "ha faltado una".into() } else { format!("han faltado {n}") })
            }
            (2, true) => "Con gammon: no ha sacado ninguna, y vale doble".into(),
            (2, false) => "Con gammon: no has sacado ninguna, y vale doble".into(),
            (_, true) => "Con backgammon: aún tenía fichas en tu casa, y vale triple".into(),
            (_, false) => "Con backgammon: aún tenías fichas en su casa, y vale triple".into(),
        };
        let titulo = if ganada { "Has ganado" } else { "Has perdido" };
        Some(Fin { ganada, empate: false, titulo, puntos: None, lineas: vec![linea] })
    }

    fn escrita(&self) -> String {
        self.b.escrito()
    }

    fn avance(&self) -> f32 {
        self.hay_en(0, FUERA) as f32 / 15.0
    }

    fn estado(&self) -> ([f32; 3], String) {
        let verde = [0.36, 0.90, 0.56];
        let gris = [0.72, 0.74, 0.76];
        let dados = tirada_dicha(self.b.tirada());
        match (self.b.ganador(), self.parados, self.b.turno()) {
            (Some(_), ..) => (gris, "Se acabó".into()),
            (_, false, _) => (gris, "Ruedan los dados".into()),
            (_, _, 0) if self.b.listo() => (verde, "Recoge los dados".into()),
            (_, _, 0) => (verde, format!("Te toca: {dados}")),
            _ => (gris, format!("Le toca: {dados}")),
        }
    }

    fn datos(&self) -> Vec<Dato> {
        let p = self.b.posicion();
        let cuanto = format!("{} – {}", p.camino(0), p.camino(1));
        vec![
            Dato { que: "Por andar", cuanto, molde: "000 – 000" },
            Dato { que: "Turnos", cuanto: self.jugadas().to_string(), molde: "00" },
        ]
    }

    fn vuelve(&self) -> Option<(bool, bool)> {
        let sigue = self.puedo() && !self.guiada;
        Some((sigue && !self.b.hechos().is_empty(), sigue && !self.rehechos.is_empty()))
    }

    fn deshacer(&mut self, cuantas: usize, _: &Ventana, efectos: &mut Vec<Efecto>) {
        if cuantas == 0 || !self.vuelve().is_some_and(|v| v.0) {
            return;
        }
        for _ in 0..cuantas {
            if !self.vuelve().is_some_and(|v| v.0) {
                break;
            }
            let ultimo = *self.b.hechos().last().expect("hay alguno");
            self.b.deshacer();
            self.rehechos.push(ultimo);
        }
        (self.elegida, self.pista, self.guino) = (None, None, None);
        (self.consejo, self.consejo_listo) = (None, None);
        self.sincronizar(true);
        efectos.extend([Efecto::Suena(Sonido::Roce, 0.0), Efecto::Jugado]);
    }

    fn rehacer(&mut self, _: &Ventana, efectos: &mut Vec<Efecto>) {
        if self.vuelve().is_some_and(|v| v.1) {
            if let Some(p) = self.rehechos.pop() {
                self.da(p, false, efectos);
            }
        }
    }

    fn entrada(&mut self, _: &Ventana) {
        self.sincronizar(false);
        self.coger_los_dados();
        for (i, f) in self.vistas.iter_mut().enumerate() {
            let a = f.va.en;
            f.va.se_queda([a[0], 3.2, a[2]]);
            f.suena = i % 3 == 0;
            let espera = 0.08 + f.piso as f32 * 0.07 + (f.punto % 7) as f32 * 0.02;
            f.va.sale([Tramo { a, salto: 0.0, dura: 0.32, espera }]);
        }
        self.pausa = 0.85;
    }

    fn gira(&mut self, cuanto: Option<(f32, f32)>) {
        self.vuelta.gira(cuanto, self.alto);
    }

    fn asentar(&mut self, v: &Ventana) {
        for f in &mut self.vistas {
            f.va.acaba();
            f.canto = f32::from(f.punto == FUERA);
            (f.alza, f.tiembla, f.brillo, f.suena) = (0.0, 0.0, 0.0, false);
        }
        // Los dados acaban de caer en el siguiente cuadro, que es cuando se cuenta lo que ha salido.
        (self.rueda, self.pausa) = (RUEDA * 2.0, 0.0);
        self.alto = if v.arriba { DESDE_ARRIBA } else { SENTADO };
    }

    fn mover(&mut self, v: &Ventana, dt: f32, efectos: &mut Vec<Efecto>) -> bool {
        let mut movido = false;
        let alto = if v.arriba { DESDE_ARRIBA } else { SENTADO };
        movido |= self.vuelta.mover(dt);
        if (self.alto - alto).abs() > 0.0015 {
            self.alto = acerca(self.alto, alto, 7.0, dt);
            movido = true;
        } else {
            self.alto = alto;
        }
        if let Some(p) = &mut self.pista {
            p.1 += dt;
            movido = true;
            if p.1 > DURA_LA_PISTA && !self.guiada {
                self.pista = None;
            }
        }
        if let Some(g) = &mut self.guino {
            g.1 -= dt;
            movido = true;
        }
        self.guino = self.guino.filter(|g| g.1 > 0.0);
        movido |= self.mover_fichas(v, dt, efectos);
        movido |= self.mover_dados(dt, v, efectos);
        if self.quieta() && !v.quieta {
            movido |= self.llevar_el_turno(dt, v, efectos);
        }
        movido
    }

    fn pintar(&self, v: &Ventana, c: &mut Cuadro) {
        let mut casillas = [[0.0f32; 4]; 64];
        let mut pon = |p: u8, color: [f32; 3], a: f32| casillas[p as usize] = [color[0], color[1], color[2], a];
        if let Some(de) = self.elegida {
            if v.destinos {
                for (a, pasos) in self.desde(de) {
                    let come = *a != FUERA && self.b.posicion().enemigas(0, *a) == 1;
                    pon(*a, if come { ROJO } else { VERDE }, if pasos.len() == 1 { 0.85 } else { 0.55 });
                }
            }
            if let Some(a) = self.encima.filter(|a| self.hasta(de, *a).is_some()) {
                pon(a, DORADO, 0.95);
            }
        }
        let mut cuerpos = Vec::with_capacity(40);
        if let Some((pasos, t)) = &self.pista {
            for p in pasos {
                pon(p.a, DORADO, 0.62 + 0.20 * (t * 5.0).cos());
            }
            self.fantasmas(pasos, *t, &mut cuerpos);
        }
        cuerpos.extend(self.vistas.iter().enumerate().map(|(i, f)| self.cuerpo(f, i as f32)));
        // Hasta que no salen de la mano no se ven.
        if self.rueda > 0.0 {
            for (i, d) in self.dados.iter().enumerate() {
                let (mut en, ejes) = self.dado(d, i);
                let escala = DADO * (1.0 - 0.14 * d.gastado);
                en[1] -= (DADO - escala) / 2.0;
                let opaca = 1.0 - 0.68 * d.gastado;
                let lado = d.quien as f32;
                cuerpos.push(Cuerpo { malla: Malla::Dado, en, ejes, escala, lado, opaca, ..CUERPO });
            }
        }
        // Con la guía no hay barra abajo que tape dónde se corta la sombra.
        let fin = if v.con_guia { v.tam.1 } else { v.abajo };
        let zona = Caja::new(0.0, v.cima, v.tam.0, fin - v.cima);
        let (camara, material, tablero) = (self.camara(v), v.material, Tablero::Backgammon);
        c.mundos.push(Mundo3 { camara, zona, tablero, material, cuerpos, casillas });
        let medio = (zona.w / 2.0, zona.h / 2.0);
        c.pieza(Trozo { clase: Pinta::Tablero, centro: zona.centro(), medio, ..BASE });
    }

    fn letreros(&self, v: &Ventana, p: &mut Pluma) {
        let camara = self.camara(v);
        for i in 0..12 {
            for (punto, z) in [(12 - i, BG.1 + BORDE * 0.5), (13 + i, -BG.1 - BORDE * 0.5)] {
                let en = [columna(i), PARED, z];
                let (x, y) = camara.en_pantalla(en);
                let cuerpo = camara.medida(en) * 0.30;
                p.al_centro(&punto.to_string(), x, y, cuerpo, Peso::Fuerte, con(MARFIL, 0.60));
            }
        }
        if self.puedo() && self.b.listo() && self.quieta() {
            let caja = self.boton(v);
            p.boton(caja, "Recoger los dados", caja.h * 0.40, Orden::Toca(0), true);
        }
    }

    fn viva(&self, v: &Ventana) -> bool {
        let Some(r) = v.raton.filter(|_| self.puedo()) else { return false };
        if self.dados_en(r, v) {
            return true;
        }
        let Some(p) = self.punto_en(r, v) else { return false };
        self.salidas.iter().any(|s| s.0 == p) || self.elegida.is_some_and(|de| self.hasta(de, p).is_some())
    }

    fn aprieta(&mut self, v: &Ventana) {
        let Some(r) = v.raton.filter(|_| self.puedo()) else { return };
        self.en_los_dados = self.dados_en(r, v);
        self.antes = self.elegida;
        self.apretado = self.punto_en(r, v).filter(|_| !self.en_los_dados);
        let Some(p) = self.apretado else { return };
        if self.elegida.is_some_and(|de| self.hasta(de, p).is_some()) {
            return;
        }
        if self.salidas.iter().any(|s| s.0 == p) {
            (self.elegida, self.arrastra, self.guino) = (Some(p), Some((r, false)), None);
        }
    }

    fn suelta(&mut self, v: &Ventana, efectos: &mut Vec<Efecto>) {
        let (apretado, arrastra) = (self.apretado.take(), self.arrastra.take());
        let dados = std::mem::take(&mut self.en_los_dados);
        let Some(r) = v.raton.filter(|_| self.puedo()) else { return };
        if dados && self.dados_en(r, v) {
            return self.recoger(efectos);
        }
        if let (Some((_, true)), Some(de)) = (arrastra, self.elegida) {
            let a = self.camara(v).en_el_plano(r, 0.0).and_then(punto_de);
            self.elegida = None;
            if a.is_none_or(|a| a == de || !self.intenta(de, a, true, efectos)) {
                self.vuelve_a_su_sitio(de);
            }
            return;
        }
        let Some(p) = apretado.filter(|p| self.punto_en(r, v) == Some(*p)) else { return };
        match self.elegida {
            Some(de) if de == p && self.antes == Some(p) => self.elegida = None,
            Some(de) if de == p => efectos.push(Efecto::Suena(Sonido::Clic, 0.0)),
            Some(de) => {
                if !self.intenta(de, p, false, efectos) {
                    self.elegida = None;
                }
            }
            None if p != FUERA && self.hay_en(0, p) > 0 => {
                let porque = self.por_que_ninguna(p);
                self.niega(p, porque, efectos);
            }
            None => {}
        }
    }

    fn cancela(&mut self) {
        if let Some(de) = self.elegida.take().filter(|_| matches!(self.arrastra, Some((_, true)))) {
            self.vuelve_a_su_sitio(de);
        }
        (self.apretado, self.arrastra, self.en_los_dados) = (None, None, false);
    }

    fn toca(&mut self, _: u8, _: &Ventana, efectos: &mut Vec<Efecto>) {
        if self.puedo() {
            self.recoger(efectos);
        }
    }

    fn sigue(&mut self, _: &Ventana, efectos: &mut Vec<Efecto>) {
        self.elegida = None;
        if self.puedo() && self.b.listo() {
            self.recoger(efectos);
        } else if !self.parados && self.rueda > 0.0 {
            self.rueda = self.rueda.max(RUEDA * 0.9);
        }
        self.pausa = self.pausa.min(0.05);
    }

    fn pista(&mut self) -> Option<(String, &'static str, Orden)> {
        if self.puedo() && self.b.listo() {
            return Some(("Ya has usado los dados: le toca al otro".into(), "Recógelos", Orden::Toca(0)));
        }
        let (pasos, motivo) = self.el_consejo()?;
        let texto = format!("{}: {}", dichos(&pasos), porque(motivo));
        (self.pista, self.elegida, self.guino) = (Some((pasos, 0.0)), None, None);
        Some((texto, "Hazla", Orden::Hazla))
    }

    fn hazla(&mut self, _: &Ventana, efectos: &mut Vec<Efecto>) {
        if self.puedo() && self.b.listo() {
            return self.recoger(efectos);
        }
        if let Some((pasos, _)) = self.pista.take().filter(|_| self.puedo()) {
            self.rehechos.clear();
            self.da(pasos[0], false, efectos);
            self.por_hacer.extend(&pasos[1..]);
            if self.por_hacer.is_empty() {
                efectos.push(Efecto::Turno);
            }
        }
    }

    fn guina(&mut self) {
        if let (None, Some(Some(c))) = (self.elegida, &self.consejo_listo) {
            self.guino = Some((c.0[0].de, DURA_EL_GUINO));
        }
    }

    /// Entre las dos filas de fichas, para no tapar ninguna.
    fn donde_avisar(&self, v: &Ventana) -> Option<f32> {
        Some(v.cima + 34.0 * v.escala)
    }

    fn leccion(&mut self, vistas: &mut Vec<Idea>) -> Leccion {
        if !self.puedo() {
            let texto = "Cada uno tira los dados y mueve. Cuando te toque, te digo qué haría yo y por qué.";
            return Leccion::Mira(if self.parados { "Juega el otro" } else { "Ruedan los dados" }.into(), texto.into());
        }
        if self.b.listo() {
            let texto = if self.b.hechos().is_empty() {
                "Con esos dados no puedes mover ninguna, así que pierdes el turno. Pasa a veces."
            } else {
                "Ya has usado los dos. Pulsa el botón, los propios dados o la barra espaciadora."
            };
            return Leccion::Haz("Recoge los dados".into(), texto.into());
        }
        if self.plan.as_ref().is_none_or(|p| p.0.is_empty()) {
            self.plan = self.el_consejo();
        }
        let Some((pasos, motivo)) = self.plan.clone() else {
            return Leccion::Mira("Un momento".into(), "Estoy mirando los dados.".into());
        };
        self.pista = Some((pasos.clone(), 0.0));
        self.elegida = None;
        let idea = idea(motivo);
        // A mitad de turno la idea es la misma: se vuelve a contar entera.
        let empezado = !self.b.hechos().is_empty();
        let conocida = vistas.contains(&idea) && !empezado;
        if !vistas.contains(&idea) {
            vistas.push(idea);
        }
        let corta = mayuscula(&porque(motivo)) + ".";
        let mas = match idea {
            _ if conocida => "",
            Idea::Comer => {
                "Una ficha sola se puede comer. Va a la barra y no puede mover nada hasta que entra por el principio."
            }
            Idea::Cerrar => "Donde hay dos o más no puede caer el otro. Con varios puntos seguidos le haces un muro.",
            Idea::Escapar => "Las dos de atrás son las que más lejos están de casa: cuanto antes salgan, mejor.",
            Idea::Entrar => "Entra por el punto que diga el dado, si no está cerrado.",
            Idea::Sacar => "Con todas en los seis últimos puntos se pueden ir sacando. Gana quien las saque antes.",
            Idea::Correr => "Ya nadie puede comerse a nadie: no gastes dados en balde.",
            Idea::Apoyar => "Una ficha sola es un blanco fácil. De dos en dos van seguras.",
            _ => "Cada dado es un paso. Puedes dárselos los dos a la misma ficha o uno a cada una.",
        };
        Leccion::Haz(dichos(&pasos), if mas.is_empty() { corta } else { format!("{corta} {mas}") })
    }

    fn parte(&self, v: &Ventana, cual: u8) -> Option<Caja> {
        let camara = self.camara(v);
        let caja = |(x0, x1): (f32, f32), (z0, z1): (f32, f32)| {
            let puntos = [[x0, 0.0, z0], [x1, 0.0, z0], [x0, 0.0, z1], [x1, 0.0, z1]].map(|p| camara.en_pantalla(p));
            let (mut a, mut b) = (puntos[0], puntos[0]);
            for p in puntos {
                (a, b) = ((a.0.min(p.0), a.1.min(p.1)), (b.0.max(p.0), b.1.max(p.1)));
            }
            Caja::new(a.0, a.1, b.0 - a.0, b.1 - a.1)
        };
        Some(match cual {
            // Todo, las dos de atrás, la casa, la barra, los dados y la bandeja.
            0 => caja((-BG.0, BG.0), (-BG.1, BG.1)),
            1 => caja((5.0, 6.0), (-BG.1, -BG.1 + 2.0 * HUECO + 0.1)),
            2 => caja((0.0, 6.0), (1.0, BG.1)),
            3 => caja((LISTON.0 - LISTON.1, LISTON.0 + LISTON.1), (-BG.1, BG.1)),
            4 => caja((-7.3, 6.0), (-0.75, 0.75)),
            _ => caja((BANDEJA.0, BG.0), (0.2, BG.1)),
        })
    }
}

#[cfg(test)]
impl MesaDeBackgammon {
    pub fn partida(&self) -> &Backgammon {
        &self.b
    }

    /// El paso que se pide o, si no se pide ninguno, el que se aconseja.
    pub fn encendido(&self) -> Paso {
        let pedido = self.plan.as_ref().and_then(|p| p.0.first()).copied();
        pedido.unwrap_or_else(|| consejo(&self.b).expect("le toca").0[0])
    }

    /// Las esquinas del tablero.
    pub fn bordes(&self, v: &Ventana) -> Vec<(f32, f32)> {
        let camara = self.camara(v);
        let esquinas = [(-BG.0, -BG.1), (BG.0, -BG.1), (-BG.0, BG.1), (BG.0, BG.1)];
        esquinas.map(|(x, z)| camara.en_pantalla([x, 0.0, z])).to_vec()
    }

    /// Lo que se iría contando en la guía de esa partida, turno a turno.
    pub fn ensayo_de_guia(numero: u64, tope: usize) -> Vec<Idea> {
        let mut b = Backgammon::new(numero, 1);
        let mut ideas = Vec::new();
        while b.ganador().is_none() && ideas.len() < tope {
            let pasos = if b.turno() == 0 {
                consejo(&b).map_or(vec![], |(pasos, m)| {
                    ideas.push(idea(m));
                    pasos
                })
            } else {
                pensar(&b)
            };
            for p in pasos {
                b.mover(p);
            }
            b.pasar();
        }
        ideas
    }

    /// Lo que no se ve, para saber por qué se ha parado.
    pub fn por_dentro(&self) -> String {
        let fuera = |v: &&Vista| fuera_de(v.va.en, sitio(v.quien, v.punto, v.piso));
        format!(
            "parados {} rueda {} pausa {} piensa {} por hacer {} quieta {} arrastra {:?} sueltas {:?}",
            self.parados,
            self.rueda,
            self.pausa,
            self.piensa.is_some(),
            self.por_hacer.len(),
            self.quieta(),
            self.arrastra,
            self.vistas.iter().filter(fuera).map(|v| (v.quien, v.punto, v.piso, v.va.en)).collect::<Vec<_>>(),
        )
    }

    pub fn uno_que_mueve(&self) -> u8 {
        self.salidas[0].0
    }

    pub fn donde_estan(&self) -> Vec<V3> {
        self.vistas.iter().map(|v| v.va.en).collect()
    }

    /// Dónde se ve la ficha de arriba de ese punto, o el punto si está vacío.
    pub fn punto(&self, p: u8, v: &Ventana) -> (f32, f32) {
        let n = self.hay_en(0, p);
        let [x, y, z] = sitio(0, p, n.max(1) - 1);
        self.camara(v).en_pantalla([x, y + if n > 0 { FICHA.1 } else { 0.0 }, z])
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::mallas::escalar;

    #[test]
    fn cada_dado_ensena_su_numero() {
        // La normal de cada cara, como están pintadas en la gráfica.
        let caras = [[0., 0., 1.], [0., 1., 0.], [1., 0., 0.], [-1., 0., 0.], [0., -1., 0.], [0., 0., -1.]];
        for valor in 1..=6u8 {
            let e = cara(valor);
            let n = caras[valor as usize - 1];
            let arriba: V3 = std::array::from_fn(|i| e[0][i] * n[0] + e[1][i] * n[1] + e[2][i] * n[2]);
            assert!(escalar(arriba, [0.0, 1.0, 0.0]) > 0.999, "el {valor} mira a {arriba:?}");
        }
    }

    #[test]
    fn cada_ficha_cae_en_su_punto() {
        for p in 1..=24u8 {
            for n in 0..15 {
                let s = sitio(0, p, n);
                assert_eq!(punto_de(s), Some(p), "la {n} del {p} está en {s:?}");
                assert_eq!(punto_de(sitio(1, p, n)), Some(enfrente(p)));
                assert!(s[2].abs() > 1.0, "la {n} del {p} tapa los dados");
            }
        }
        assert_eq!(punto_de(sitio(0, FUERA, 14)), Some(FUERA));
        assert_eq!(punto_de(sitio(0, BARRA, 3)), Some(BARRA));
    }

    #[test]
    fn se_dice_lo_que_hay_que_mover() {
        let p = |de, a| Paso { de, a, dado: 1 };
        assert_eq!(dichos(&[p(24, 18), p(13, 8)]), "Mueve del 24 al 18 y del 13 al 8");
        assert_eq!(dichos(&[p(8, 5), p(8, 5), p(6, 3)]), "Mueve dos del 8 al 5 y del 6 al 3");
        assert_eq!(dichos(&[p(25, 20), p(13, 8)]), "Entra en el 20; mueve del 13 al 8");
        assert_eq!(dichos(&[p(6, 0), p(5, 0)]), "Saca una del 6 y una del 5");
        assert_eq!(dichos(&[p(24, 22), p(22, 20), p(20, 18), p(13, 11)]), "Mueve del 24 al 18 y del 13 al 11");
    }
}
