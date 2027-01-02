//! Quien juega al ajedrez contra ti: mira unas cuantas jugadas por delante y se queda con la mejor.
//! Los niveles bajos miran menos y se despistan. También de aquí salen las pistas y su porqué.

use crate::ajedrez::{columna, fila, Ajedrez, Clase, Jugada, Pieza, Posicion, DIAGONALES, RECTAS, SALTOS, TODAS};
use crate::baraja::Azar;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

const MATE: i32 = 30_000;
const INFINITO: i32 = 32_000;
/// Lo más hondo que se llega a mirar.
const FONDO: usize = 64;
/// En centésimas de peón: al principio y al final de la partida.
const VALE: [(i32, i32); 6] = [(92, 112), (330, 300), (342, 318), (480, 535), (985, 960), (0, 0)];

/// Lo que vale cada pieza según dónde esté, vista desde las blancas.
fn sitios() -> &'static [[(i32, i32); 64]; 6] {
    static SITIOS: OnceLock<[[(i32, i32); 64]; 6]> = OnceLock::new();
    SITIOS.get_or_init(|| {
        let de = |clase: Clase, c: u8| -> (i32, i32) {
            let (x, y) = (columna(c) as i32, fila(c) as i32);
            // De 0 en el borde a 3 en las cuatro del medio.
            let dentro = |n: i32| n.min(7 - n);
            let centro = dentro(x).min(dentro(y));
            match clase {
                Clase::Peon => {
                    let sube = [0, 0, 3, 8, 16, 28, 46, 0][y as usize];
                    let medio = match (x, y) {
                        (3 | 4, 1) => -16,
                        (3 | 4, 3) => 24,
                        (3 | 4, 2 | 4) => 14,
                        (2 | 5, 3) => 8,
                        (0 | 7, _) => -5,
                        _ => 0,
                    };
                    (sube + medio, [0, 0, 5, 14, 30, 58, 98, 0][y as usize])
                }
                Clase::Caballo => (12 * centro - 20 - if y == 0 { 10 } else { 0 }, 9 * centro - 14),
                Clase::Alfil => {
                    let esquina = if matches!((x, y), (1 | 6, 1)) { 10 } else { 0 };
                    (6 * centro - 4 + esquina - if y == 0 { 12 } else { 0 }, 5 * centro - 6)
                }
                Clase::Torre => match (x, y) {
                    (_, 6) => (20, 14),
                    (3 | 4, 0) => (9, 0),
                    (5, 0) => (5, 0),
                    _ => (-2, 0),
                },
                Clase::Dama => (2 * centro - if y == 0 { 0 } else { 3 }, 7 * centro - 8),
                Clase::Rey => {
                    let casa = [20, 30, 18, -6, 0, -12, 34, 22][x as usize];
                    (if y == 0 { casa } else { -20 * y - 10 * centro - 6 }, 12 * centro - 14)
                }
            }
        };
        Clase::TODAS.map(|clase| std::array::from_fn(|c| de(clase, c as u8)))
    })
}

/// Cómo de bien está quien mueve, en centésimas de peón.
fn evaluar(p: &Posicion) -> i32 {
    let sitios = sitios();
    let mut casillas: [Option<Pieza>; 64] = [None; 64];
    // Cuántos peones hay en cada columna, y el más atrasado y el más adelantado de cada bando.
    let mut peones = [[0i32; 8]; 2];
    let mut fondo = [[7i8; 8], [0i8; 8]];
    for (c, q) in p.piezas() {
        casillas[c as usize] = Some(q);
        if q.clase == Clase::Peon {
            let (b, x) = (usize::from(!q.blanca), columna(c) as usize);
            peones[b][x] += 1;
            fondo[b][x] = if q.blanca { fondo[b][x].min(fila(c)) } else { fondo[b][x].max(fila(c)) };
        }
    }
    let (mut pronto, mut tarde, mut fuerza) = (0, 0, 0);
    let mut alfiles = [0; 2];
    for (c, q) in p.piezas() {
        let (b, signo) = if q.blanca { (0, 1) } else { (1, -1) };
        let (x, y) = (columna(c), fila(c));
        // Las negras se miran del revés.
        let suyo = if q.blanca { c } else { c ^ 56 };
        let (s, v) = (sitios[q.clase as usize][suyo as usize], VALE[q.clase as usize]);
        let (mut a, mut z) = (s.0 + v.0, s.1 + v.1);
        let sube = if q.blanca { y } else { 7 - y };
        let col = x as usize;
        let lineas = |lineas: &[(i8, i8)]| {
            let mut n = 0;
            for (dx, dy) in lineas {
                let (mut i, mut j) = (x + dx, y + dy);
                while (0..8).contains(&i) && (0..8).contains(&j) {
                    let hay = casillas[(j * 8 + i) as usize];
                    if hay.is_some_and(|h| h.blanca == q.blanca) {
                        break;
                    }
                    n += 1;
                    if hay.is_some() {
                        break;
                    }
                    (i, j) = (i + dx, j + dy);
                }
            }
            n
        };
        match q.clase {
            Clase::Peon => {
                let vecinas = [col.checked_sub(1), (col < 7).then_some(col + 1)];
                if peones[b][col] > 1 {
                    (a, z) = (a - 8, z - 14);
                }
                if vecinas.iter().flatten().all(|v| peones[b][*v] == 0) {
                    (a, z) = (a - 12, z - 12);
                }
                let libre = [Some(col), vecinas[0], vecinas[1]]
                    .iter()
                    .flatten()
                    .all(|v| peones[1 - b][*v] == 0 || if q.blanca { fondo[1][*v] <= y } else { fondo[0][*v] >= y });
                if libre {
                    a += [0, 4, 8, 16, 32, 56, 90, 0][sube as usize];
                    z += [0, 12, 18, 34, 62, 108, 170, 0][sube as usize];
                }
            }
            Clase::Caballo => {
                fuerza += 1;
                let n = SALTOS
                    .iter()
                    .map(|(dx, dy)| (x + dx, y + dy))
                    .filter(|(i, j)| (0..8).contains(i) && (0..8).contains(j))
                    .filter(|(i, j)| casillas[(j * 8 + i) as usize].is_none_or(|h| h.blanca != q.blanca))
                    .count() as i32;
                (a, z) = (a + 4 * n - 14, z + 4 * n - 14);
            }
            Clase::Alfil => {
                (fuerza, alfiles[b]) = (fuerza + 1, alfiles[b] + 1);
                let n = lineas(&DIAGONALES);
                (a, z) = (a + 4 * n - 22, z + 4 * n - 22);
            }
            Clase::Torre => {
                fuerza += 2;
                let n = lineas(&RECTAS);
                (a, z) = (a + 2 * n - 10, z + 4 * n - 24);
                if peones[b][col] == 0 {
                    a += if peones[1 - b][col] == 0 { 20 } else { 10 };
                }
            }
            Clase::Dama => {
                fuerza += 4;
                let n = lineas(&TODAS);
                (a, z) = (a + n - 10, z + 2 * n - 24);
            }
            Clase::Rey => {
                // Los peones que le tapan, si ya está a un lado.
                if sube <= 1 && !(3..=4).contains(&x) {
                    let delante = if q.blanca { 1 } else { -1 };
                    for i in (x - 1).max(0)..=(x + 1).min(7) {
                        let tapa = |n: i8| {
                            let j = y + n * delante;
                            (0..8).contains(&j)
                                && casillas[(j * 8 + i) as usize]
                                    .is_some_and(|h| h.clase == Clase::Peon && h.blanca == q.blanca)
                        };
                        a -= if tapa(1) {
                            0
                        } else if tapa(2) {
                            7
                        } else {
                            19
                        };
                    }
                }
            }
        }
        (pronto, tarde) = (pronto + signo * a, tarde + signo * z);
    }
    for (b, signo) in [(0, 1), (1, -1)] {
        if alfiles[b] >= 2 {
            (pronto, tarde) = (pronto + signo * 28, tarde + signo * 44);
        }
    }
    let fuerza = fuerza.min(24);
    let total = (pronto * fuerza + tarde * (24 - fuerza)) / 24;
    // Y un poco por llevar la iniciativa.
    if p.blancas { total } else { -total }.saturating_add(10)
}

/// Lo que se recuerda de una posición ya mirada.
#[derive(Clone, Copy, Default)]
struct Recuerdo {
    clave: u64,
    jugada: Option<Jugada>,
    vale: i16,
    hondo: i8,
    /// 1 exacto, 2 al menos, 3 como mucho.
    que: u8,
}

const TABLA: usize = 1 << 18;

struct Busca {
    tabla: Vec<Recuerdo>,
    buenas: [[Option<Jugada>; 2]; FONDO],
    historia: Box<[[i32; 64]; 64]>,
    /// Las posiciones por las que se ha pasado, para ver si se repiten.
    camino: Vec<u64>,
    nodos: u64,
    tope: u64,
    hasta: Option<Instant>,
    parada: bool,
}

impl Busca {
    fn new(camino: Vec<u64>, tope: u64, tiempo: Option<Duration>) -> Self {
        Busca {
            tabla: vec![Recuerdo::default(); TABLA],
            buenas: [[None; 2]; FONDO],
            historia: Box::new([[0; 64]; 64]),
            camino,
            nodos: 0,
            tope,
            hasta: tiempo.map(|t| Instant::now() + t),
            parada: false,
        }
    }

    fn cansada(&mut self) -> bool {
        self.nodos += 1;
        if self.nodos >= self.tope || self.nodos & 2047 == 0 && self.hasta.is_some_and(|h| Instant::now() > h) {
            self.parada = true;
        }
        self.parada
    }

    /// Las que más prometen, primero: la que ya fue buena, lo que se come con menos y las que han cortado antes.
    fn ordenar(&self, p: &Posicion, v: &mut [Jugada], primera: Option<Jugada>, ply: usize) {
        v.sort_by_cached_key(|j| {
            if Some(*j) == primera {
                return -1_000_000;
            }
            if let Some((_, comida)) = p.comida(*j) {
                let con = p.en(j.de).map_or(0, |q| q.clase as i32);
                return -100_000 - comida.valor() * 100 + con;
            }
            if j.corona == Some(Clase::Dama) {
                return -95_000;
            }
            if self.buenas[ply.min(FONDO - 1)].contains(&Some(*j)) {
                return -90_000;
            }
            -self.historia[j.de as usize][j.a as usize].min(80_000)
        });
    }

    /// Hasta que no quede nada que comer: así no se para a mitad de un cambio.
    fn calma(&mut self, p: &Posicion, mut alfa: i32, beta: i32, ply: usize) -> i32 {
        if self.cansada() {
            return 0;
        }
        let jaque = p.en_jaque();
        let base = evaluar(p);
        if ply >= FONDO - 1 {
            return base;
        }
        if !jaque {
            if base >= beta {
                return base;
            }
            alfa = alfa.max(base);
        }
        let mut v = Vec::with_capacity(32);
        p.generar(!jaque, &mut |j| v.push(j));
        self.ordenar(p, &mut v, None, ply);
        let mut mejor = if jaque { -MATE + ply as i32 } else { base };
        for j in v {
            if !jaque {
                // Ni comiéndosela se llega: no merece la pena mirarla.
                let gana =
                    p.comida(j).map_or(0, |(_, c)| VALE[c as usize].1) + if j.corona.is_some() { 800 } else { 0 };
                if base + gana + 180 < alfa {
                    continue;
                }
            }
            if !p.es_legal(j) {
                continue;
            }
            let vale = -self.calma(&p.tras(j), -beta, -alfa, ply + 1);
            if self.parada {
                return 0;
            }
            mejor = mejor.max(vale);
            alfa = alfa.max(vale);
            if alfa >= beta {
                break;
            }
        }
        mejor
    }

    fn mirar(&mut self, p: &Posicion, hondo: i32, mut alfa: i32, beta: i32, ply: usize, puede_pasar: bool) -> i32 {
        if ply > 0
            && (p.quietas >= 100 || self.camino.iter().rev().take(p.quietas as usize + 1).any(|c| *c == p.clave()))
        {
            return 0;
        }
        let jaque = p.en_jaque();
        // Un jaque obliga, así que se mira una más.
        let hondo = if jaque { hondo + 1 } else { hondo };
        if hondo <= 0 || ply >= FONDO - 1 {
            return self.calma(p, alfa, beta, ply);
        }
        if self.cansada() {
            return 0;
        }
        let sitio = (p.clave() as usize) & (TABLA - 1);
        let r = self.tabla[sitio];
        let conocida = r.que != 0 && r.clave == p.clave();
        let primera = r.jugada.filter(|_| conocida);
        let ventana = beta - alfa > 1;
        if conocida && r.hondo as i32 >= hondo && ply > 0 && !ventana {
            // Los mates se guardan contando desde la posición, no desde el principio.
            let vale = match r.vale as i32 {
                v if v > MATE - 500 => v - ply as i32,
                v if v < -MATE + 500 => v + ply as i32,
                v => v,
            };
            if r.que == 1 || r.que == 2 && vale >= beta || r.que == 3 && vale <= alfa {
                return vale;
            }
        }
        self.camino.push(p.clave());
        let vale = self.entre_todas(p, hondo, &mut alfa, beta, (ply, jaque, ventana, puede_pasar), primera);
        self.camino.pop();
        vale
    }

    fn entre_todas(
        &mut self,
        p: &Posicion,
        hondo: i32,
        alfa: &mut i32,
        beta: i32,
        (ply, jaque, ventana, puede_pasar): (usize, bool, bool, bool),
        primera: Option<Jugada>,
    ) -> i32 {
        // Si ni pasando me alcanzan, no hace falta mirar más. En los finales engaña: ahí a veces lo malo es mover.
        let con_piezas =
            || p.piezas().any(|(_, q)| q.blanca == p.blancas && !matches!(q.clase, Clase::Peon | Clase::Rey));
        if puede_pasar && !jaque && !ventana && hondo >= 3 && con_piezas() && evaluar(p) >= beta {
            let vale = -self.mirar(&p.pasando(), hondo - 3, -beta, -beta + 1, ply + 1, false);
            if !self.parada && vale >= beta {
                return beta;
            }
        }
        let mut v = Vec::with_capacity(48);
        p.generar(false, &mut |j| v.push(j));
        self.ordenar(p, &mut v, primera, ply);
        let (mut mejor, mut cual, mut miradas, antes) = (-INFINITO, None, 0, *alfa);
        for j in v {
            if !p.es_legal(j) {
                continue;
            }
            let q = p.tras(j);
            let tranquila = p.comida(j).is_none() && j.corona.is_none();
            miradas += 1;
            let vale = if miradas == 1 {
                -self.mirar(&q, hondo - 1, -beta, -*alfa, ply + 1, true)
            } else {
                // Las últimas casi nunca son buenas: primero se miran por encima.
                let menos =
                    if tranquila && !jaque && hondo >= 3 && miradas > 4 { 1 + i32::from(miradas > 14) } else { 0 };
                let mut vale = -self.mirar(&q, hondo - 1 - menos, -*alfa - 1, -*alfa, ply + 1, true);
                if vale > *alfa && menos > 0 {
                    vale = -self.mirar(&q, hondo - 1, -*alfa - 1, -*alfa, ply + 1, true);
                }
                if vale > *alfa && vale < beta {
                    vale = -self.mirar(&q, hondo - 1, -beta, -*alfa, ply + 1, true);
                }
                vale
            };
            if self.parada {
                return 0;
            }
            if vale > mejor {
                (mejor, cual) = (vale, Some(j));
            }
            *alfa = (*alfa).max(vale);
            if *alfa >= beta {
                if tranquila {
                    let b = &mut self.buenas[ply];
                    if b[0] != Some(j) {
                        *b = [Some(j), b[0]];
                    }
                    self.historia[j.de as usize][j.a as usize] += hondo * hondo;
                }
                break;
            }
        }
        if miradas == 0 {
            return if jaque { -MATE + ply as i32 } else { 0 };
        }
        let guardado = match mejor {
            v if v > MATE - 500 => v + ply as i32,
            v if v < -MATE + 500 => v - ply as i32,
            v => v,
        };
        let que = if mejor >= beta {
            2
        } else if mejor <= antes {
            3
        } else {
            1
        };
        let recuerdo = Recuerdo { clave: p.clave(), jugada: cual, vale: guardado as i16, hondo: hondo as i8, que };
        self.tabla[(p.clave() as usize) & (TABLA - 1)] = recuerdo;
        mejor
    }
}

/// La mejor que encuentra y lo que vale, yendo cada vez más hondo hasta que se le acaba la cuerda.
fn mejor(p: &Posicion, camino: &[u64], fondo: i32, nodos: u64, tiempo: Option<Duration>) -> Option<(Jugada, i32)> {
    let mut v = p.legales();
    let mut b = Busca::new(camino.to_vec(), nodos, tiempo);
    b.ordenar(p, &mut v, None, 0);
    let mut elegida = (*v.first()?, 0);
    for hondo in 1..=fondo {
        let (mut alfa, mut esta) = (-INFINITO, None);
        for (i, j) in v.iter().enumerate() {
            let q = p.tras(*j);
            let mut vale = if i == 0 { alfa + 1 } else { -b.mirar(&q, hondo - 1, -alfa - 1, -alfa, 1, true) };
            if !b.parada && vale > alfa {
                vale = -b.mirar(&q, hondo - 1, -INFINITO, -alfa, 1, true);
            }
            if b.parada {
                break;
            }
            if vale > alfa {
                (alfa, esta) = (vale, Some(i));
            }
        }
        if let Some(i) = esta {
            elegida = (v[i], alfa);
            // La mejor de esta vuelta, la primera en la siguiente.
            v[..=i].rotate_right(1);
        }
        if b.parada || v.len() == 1 || alfa.abs() > MATE - 500 {
            break;
        }
    }
    Some(elegida)
}

fn camino(a: &Ajedrez) -> Vec<u64> {
    let p = a.posiciones();
    p[..p.len() - 1].iter().map(Posicion::clave).collect()
}

/// Lo que juega el ordenador.
pub fn pensar(a: &Ajedrez) -> Option<Jugada> {
    let p = a.posicion();
    let legales = p.legales();
    if legales.len() < 2 {
        return legales.first().copied();
    }
    let mut azar = Azar::new(a.numero ^ (a.hechas().len() as u64) << 40);
    let pronto = a.hechas().len() < 8;
    // Hasta dónde mira y cuánto se despista.
    let (fondo, ruido) = match a.nivel {
        0 | 1 => (1, 130),
        2 => (2, 55),
        3 => (3, 16),
        // Al principio todos varían un poco, para que no salga siempre la misma partida.
        _ if pronto => (4, 14),
        4 => return mejor(p, &camino(a), 7, 350_000, Some(Duration::from_millis(1500))).map(|m| m.0),
        _ => return mejor(p, &camino(a), 24, 6_000_000, Some(Duration::from_millis(4000))).map(|m| m.0),
    };
    let mut b = Busca::new(camino(a), 3_000_000, Some(Duration::from_secs(5)));
    let mut notas: Vec<(i32, Jugada)> = Vec::new();
    for j in legales {
        let vale = -b.mirar(&p.tras(j), fondo - 1, -INFINITO, INFINITO, 1, true);
        // Un mate se ve siempre, salvo en el nivel más bajo.
        let ruido = if vale > MATE - 500 && a.nivel > 1 { 0 } else { ruido };
        let sale = azar.hasta(2 * ruido + 1) as i32 - ruido as i32;
        notas.push((vale + sale, j));
    }
    notas.into_iter().max_by_key(|n| n.0).map(|n| n.1)
}

/// Por qué conviene una jugada.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Motivo {
    Mate,
    /// No hay otra que pare el jaque, o esta es la mejor manera.
    SaleDelJaque,
    Corona,
    /// Se come algo que no está defendido, o que vale más que lo que se arriesga.
    Gana(Clase),
    /// Se cambian dos piezas que valen lo mismo.
    Cambia(Clase, Clase),
    /// Estaba en peligro.
    Salva(Clase),
    /// Ataca a dos a la vez.
    Doble(Clase, Clase),
    Jaque,
    Amenaza(Clase),
    Defiende(Clase),
    Enroque,
    Centro,
    Saca(Clase),
    Avanza,
    Mejora(Clase),
}

/// Lo que se gana al comer ahí, contando con que los dos sigan comiendo mientras les convenga.
pub fn cambio(p: &Posicion, j: Jugada) -> i32 {
    let gana = p.comida(j).map_or(0, |(_, c)| c.valor()) + j.corona.map_or(0, |c| c.valor() - 1);
    let q = p.tras(j);
    // Responde con lo que menos vale.
    let responde = q
        .atacantes(j.a, q.blancas)
        .into_iter()
        .min_by_key(|c| q.en(*c).map_or(0, |x| if x.clase == Clase::Rey { 99 } else { x.clase.valor() }));
    match responde {
        Some(de) => {
            let peon = q.en(de).is_some_and(|x| x.clase == Clase::Peon) && matches!(j.a / 8, 0 | 7);
            let r = Jugada { de, a: j.a, corona: peon.then_some(Clase::Dama) };
            gana - cambio(&q, r).max(0)
        }
        None => gana,
    }
}

/// Las piezas de ese color que el otro se puede comer saliendo ganando.
pub fn en_peligro(p: &Posicion, blancas: bool) -> Vec<u8> {
    let turno = if p.blancas == blancas { p.pasando() } else { *p };
    let suyas = p.piezas().filter(|(_, q)| q.blanca == blancas && q.clase != Clase::Rey);
    suyas
        .map(|(c, _)| c)
        .filter(|c| turno.atacantes(*c, !blancas).into_iter().any(|de| cambio(&turno, Jugada::new(de, *c)) > 0))
        .collect()
}

/// Lo que haría alguien que juega bien, y por qué.
pub fn consejo(a: &Ajedrez) -> Option<(Jugada, Motivo)> {
    let p = a.posicion();
    let (j, _) = mejor(p, &camino(a), 6, 90_000, None)?;
    Some((j, motivo(p, j)))
}

pub fn motivo(p: &Posicion, j: Jugada) -> Motivo {
    let Some(pieza) = p.en(j.de) else { return Motivo::Avanza };
    let (clase, q) = (pieza.clase, p.tras(j));
    if q.en_jaque() && q.legales().is_empty() {
        return Motivo::Mate;
    }
    if p.en_jaque() {
        return Motivo::SaleDelJaque;
    }
    if j.corona.is_some() {
        return Motivo::Corona;
    }
    if let Some((_, comida)) = p.comida(j) {
        return if cambio(p, j) > 0 { Motivo::Gana(comida) } else { Motivo::Cambia(clase, comida) };
    }
    if j.torre_del_enroque().is_some() && clase == Clase::Rey {
        return Motivo::Enroque;
    }
    let (antes, luego) = (en_peligro(p, p.blancas), en_peligro(&q, p.blancas));
    if antes.contains(&j.de) && !luego.contains(&j.a) {
        return Motivo::Salva(clase);
    }
    if let Some(c) = antes.iter().find(|c| !luego.contains(c)).and_then(|c| p.en(*c)) {
        return Motivo::Defiende(c.clase);
    }
    // Lo que amenaza ahora la pieza que se ha movido, de más a menos.
    let ya = en_peligro(p, !p.blancas);
    let turno = q.pasando();
    let mut nuevas: Vec<Clase> = en_peligro(&q, !p.blancas)
        .into_iter()
        .filter(|c| !ya.contains(c) && turno.atacantes(*c, p.blancas).contains(&j.a))
        .filter_map(|c| q.en(c).map(|x| x.clase))
        .collect();
    nuevas.sort_by_key(|c| -c.valor());
    if let [x, y, ..] = nuevas[..] {
        return Motivo::Doble(x, y);
    }
    if q.en_jaque() {
        return Motivo::Jaque;
    }
    let sale = if p.blancas { 0 } else { 7 };
    match clase {
        Clase::Peon if matches!(columna(j.a), 3 | 4) && matches!(fila(j.a), 3 | 4) => Motivo::Centro,
        Clase::Caballo | Clase::Alfil if fila(j.de) == sale => Motivo::Saca(clase),
        _ => match nuevas.first() {
            Some(x) => Motivo::Amenaza(*x),
            None if clase == Clase::Peon => Motivo::Avanza,
            None => Motivo::Mejora(clase),
        },
    }
}
