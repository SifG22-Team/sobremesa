//! Quien juega a las damas contra ti, y de dónde salen las pistas.

use crate::baraja::Azar;
use crate::damas::{Damas, Jugada, Posicion, Reglas};
use std::collections::HashMap;

const GANA: i32 = 20_000;
const INFINITO: i32 = 30_000;

/// Cómo de bien está quien mueve, en centésimas de peón.
fn evaluar(p: &Posicion) -> i32 {
    let dama = if p.reglas == Reglas::Espanolas { 330 } else { 155 };
    let (mut vale, mut piezas) = (0, [0i32; 2]);
    for (c, q) in p.piezas() {
        let (x, y) = ((c % 8) as i32, (c / 8) as i32);
        let sube = if q.blanca { y } else { 7 - y };
        let centro = x.min(7 - x).min(y.min(7 - y));
        let suya = if q.dama {
            dama + 5 * centro
        } else {
            // Las de atrás impiden que el otro corone; las de delante están a punto.
            let atras = if sube == 0 { 14 } else { 0 };
            100 + [0, 1, 3, 7, 14, 26, 46, 0][sube as usize] + 3 * x.min(7 - x) + atras
        };
        vale += if q.blanca { suya } else { -suya };
        piezas[usize::from(!q.blanca)] += if q.dama { 3 } else { 1 };
    }
    // Quien va ganando quiere cambiar piezas.
    let total = piezas[0] + piezas[1];
    vale += (piezas[0] - piezas[1]) * 60 / total.max(1);
    if p.turno_blancas {
        vale + 4
    } else {
        4 - vale
    }
}

struct Busca {
    vistas: HashMap<Posicion, (i32, i32, u8)>,
    camino: Vec<Posicion>,
    nodos: u32,
    tope: u32,
}

impl Busca {
    fn mirar(&mut self, p: &Posicion, hondo: i32, mut alfa: i32, beta: i32, ply: i32) -> i32 {
        self.nodos += 1;
        if self.nodos > self.tope {
            return 0;
        }
        if self.camino.contains(p) {
            return 0;
        }
        let mut v = p.legales();
        if v.is_empty() {
            return ply - GANA;
        }
        // Mientras haya algo que comer no se puede parar a contar.
        let come = !v[0].comidas.is_empty();
        if hondo <= 0 && !come || ply > 60 {
            return evaluar(p);
        }
        if let Some(&(vale, a, que)) = self.vistas.get(p) {
            if a >= hondo
                && vale.abs() < GANA - 100
                && (que == 1 || que == 2 && vale >= beta || que == 3 && vale <= alfa)
            {
                return vale;
            }
        }
        v.sort_by_key(|j| -(j.comidas.len() as i32 * 10 + i32::from(p.corona(j)) * 15));
        // Una sola salida no cuenta como haber mirado más.
        let menos = if v.len() == 1 { 0 } else { 1 };
        let (mut mejor, antes) = (-INFINITO, alfa);
        self.camino.push(*p);
        for j in &v {
            let vale = -self.mirar(&p.tras(j), hondo - menos, -beta, -alfa, ply + 1);
            mejor = mejor.max(vale);
            alfa = alfa.max(vale);
            if alfa >= beta || self.nodos > self.tope {
                break;
            }
        }
        self.camino.pop();
        if self.nodos <= self.tope {
            let que = if mejor >= beta {
                2
            } else if mejor <= antes {
                3
            } else {
                1
            };
            self.vistas.insert(*p, (mejor, hondo, que));
        }
        mejor
    }
}

/// Todas las jugadas con su nota, mirando hasta `fondo` mientras queden fuerzas.
fn notas(d: &Damas, fondo: i32, tope: u32) -> Vec<(Jugada, i32)> {
    let p = d.posicion();
    let todas = d.posiciones();
    let mut b = Busca { vistas: HashMap::new(), camino: todas[..todas.len() - 1].to_vec(), nodos: 0, tope };
    let mut v: Vec<(Jugada, i32)> = p.legales().into_iter().map(|j| (j, 0)).collect();
    for hondo in 1..=fondo {
        let mut esta = Vec::with_capacity(v.len());
        for (j, _) in &v {
            let vale = -b.mirar(&p.tras(j), hondo - 1, -INFINITO, INFINITO, 1);
            if b.nodos > b.tope {
                return v;
            }
            esta.push((j.clone(), vale));
        }
        esta.sort_by_key(|n| -n.1);
        v = esta;
    }
    v
}

/// Lo que juega el ordenador.
pub fn pensar(d: &Damas) -> Option<Jugada> {
    let (fondo, ruido, tope) = match d.nivel {
        1 => (2, 90, 20_000),
        2 => (4, 22, 60_000),
        _ => (12, 2, 130_000),
    };
    let mut azar = Azar::new(d.numero ^ (d.hechas().len() as u64) << 40);
    let v = notas(d, fondo, tope);
    let con_ruido = |(j, vale): (Jugada, i32)| (vale + azar.hasta(2 * ruido + 1) as i32, j);
    v.into_iter().map(con_ruido).max_by_key(|n| n.0).map(|n| n.1)
}

/// Por qué conviene una jugada.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Motivo {
    /// Es la única que vale.
    Unica,
    /// Se come tantas y no le devuelven nada.
    Come(u8),
    /// Se cambian unas por otras, las mismas.
    Cambia,
    Corona,
    /// Deja al otro sin nada que mover o sin piezas.
    Gana,
    /// Da una para comerse más después.
    Entrega,
    /// Evita que el otro se coma algo.
    Salva,
    Apoya,
    Avanza,
    Dama,
}

/// Lo que haría alguien que juega bien, y por qué.
pub fn consejo(d: &Damas) -> Option<(Jugada, Motivo)> {
    let v = notas(d, 9, 50_000);
    let unica = v.len() == 1;
    let (j, _) = v.into_iter().next()?;
    let m = if unica { Motivo::Unica } else { motivo(d.posicion(), &j) };
    Some((j, m))
}

pub fn motivo(p: &Posicion, j: &Jugada) -> Motivo {
    let q = p.tras(j);
    let respuestas = q.legales();
    if respuestas.is_empty() {
        return Motivo::Gana;
    }
    let pierde = respuestas.iter().map(|r| r.comidas.len()).max().unwrap_or(0);
    let gana = j.comidas.len();
    if gana > pierde {
        return Motivo::Come(gana as u8);
    }
    if gana > 0 {
        return Motivo::Cambia;
    }
    if p.corona(j) {
        return Motivo::Corona;
    }
    if pierde > 0 {
        return Motivo::Entrega;
    }
    if p.pasando().hay_que_comer() {
        return Motivo::Salva;
    }
    let pieza = p.en(j.de()).expect("sale de ahí");
    if pieza.dama {
        return Motivo::Dama;
    }
    // Si tiene a otra de las suyas detrás, no se la pueden comer por ahí.
    let (x, y) = ((j.a() % 8) as i8, (j.a() / 8) as i8);
    let atras = if pieza.blanca { -1 } else { 1 };
    let apoyo = |dx: i8| {
        let (i, k) = (x + dx, y + atras);
        (0..8).contains(&i) && (0..8).contains(&k) && q.en((k * 8 + i) as u8).is_some_and(|o| o.blanca == pieza.blanca)
    };
    if apoyo(-1) || apoyo(1) {
        Motivo::Apoya
    } else {
        Motivo::Avanza
    }
}
