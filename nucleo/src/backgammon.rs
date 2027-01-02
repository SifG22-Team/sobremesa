//! El backgammon: las reglas y una partida que se puede guardar y volver a leer.
//! Todo se cuenta desde quien mueve: sus fichas van del punto 24 al 1 y de ahí salen del tablero.
//! Los dados salen del número de la partida, así que la misma partida tiene siempre las mismas tiradas.

use crate::baraja::Azar;
use std::collections::HashSet;
use std::fmt::Write;

/// Las fichas de cada uno.
pub const FICHAS: u8 = 15;
/// Donde esperan las comidas, y donde acaban las que salen, contado como un punto más.
pub const BARRA: u8 = 25;
pub const FUERA: u8 = 0;

/// Las fichas de los dos. `[0]` son las de quien juega y `[1]` las del ordenador, cada una contada desde su lado:
/// del 1 al 24 son los puntos, el 25 es la barra y el 0 son las que ya han salido.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Posicion {
    pub fichas: [[u8; 26]; 2],
}

/// El mismo punto visto desde el otro lado.
pub fn enfrente(punto: u8) -> u8 {
    25 - punto
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, PartialOrd, Ord)]
pub struct Paso {
    pub de: u8,
    pub a: u8,
    /// El dado que gasta, que al sacar fichas puede ser mayor que el camino.
    pub dado: u8,
}

impl Posicion {
    pub fn inicial() -> Self {
        let mut f = [0; 26];
        (f[24], f[13], f[8], f[6]) = (2, 5, 3, 5);
        Posicion { fichas: [f, f] }
    }

    /// Lo que le falta a uno para sacarlas todas.
    pub fn camino(&self, quien: usize) -> u32 {
        (1..=25).map(|p| p as u32 * self.fichas[quien][p] as u32).sum()
    }

    /// Las que tiene el otro en un punto de los de `quien`.
    pub fn enemigas(&self, quien: usize, punto: u8) -> u8 {
        if (1..=24).contains(&punto) {
            self.fichas[1 - quien][enfrente(punto) as usize]
        } else {
            0
        }
    }

    /// Ya están todas en los seis últimos puntos, así que pueden salir.
    pub fn en_casa(&self, quien: usize) -> bool {
        self.fichas[quien][7..=25].iter().all(|n| *n == 0)
    }

    /// Ya se han cruzado y nadie puede comerse a nadie.
    pub fn sin_contacto(&self) -> bool {
        let atras = |q: usize| (1..=25).rev().find(|p| self.fichas[q][*p] > 0).unwrap_or(0) as u8;
        let (a, b) = (atras(0), atras(1));
        a + b < 25
    }

    pub fn paso(&self, quien: usize, de: u8, dado: u8) -> Option<Paso> {
        let mias = &self.fichas[quien];
        if de == 0 || mias[de as usize] == 0 || mias[BARRA as usize] > 0 && de != BARRA {
            return None;
        }
        if de > dado {
            let a = de - dado;
            return (self.enemigas(quien, a) < 2).then_some(Paso { de, a, dado });
        }
        // Con un dado que se pasa solo sale la que esté más atrás.
        let justo = de == dado || mias[de as usize + 1..=24].iter().all(|n| *n == 0);
        (justo && self.en_casa(quien)).then_some(Paso { de, a: FUERA, dado })
    }

    /// Hace el paso. Devuelve si se ha comido una ficha.
    pub fn mover(&mut self, quien: usize, p: Paso) -> bool {
        self.fichas[quien][p.de as usize] -= 1;
        self.fichas[quien][p.a as usize] += 1;
        let come = self.enemigas(quien, p.a) == 1;
        if come {
            self.fichas[1 - quien][enfrente(p.a) as usize] = 0;
            self.fichas[1 - quien][BARRA as usize] += 1;
        }
        come
    }

    /// Cuántos de esos dados se pueden gastar como mucho.
    fn cuantos(&self, quien: usize, dados: &[u8]) -> usize {
        // Con la última fuera se acaba: los que sobren dan igual.
        if self.fichas[quien][FUERA as usize] == FICHAS {
            return dados.len();
        }
        let mut mas = 0;
        for (i, d) in dados.iter().enumerate() {
            if dados[..i].contains(d) {
                continue;
            }
            let mut quedan = dados.to_vec();
            quedan.remove(i);
            for de in 1..=BARRA {
                let Some(p) = self.paso(quien, de, *d) else { continue };
                let mut q = *self;
                q.mover(quien, p);
                mas = mas.max(1 + q.cuantos(quien, &quedan));
                if mas == dados.len() {
                    return mas;
                }
            }
        }
        mas
    }

    /// Los pasos que valen ahora. Hay que gastar todos los dados que se pueda y, si solo cabe uno, el mayor.
    pub fn pasos(&self, quien: usize, dados: &[u8]) -> Vec<Paso> {
        let total = self.cuantos(quien, dados);
        let mut v = Vec::new();
        for (i, d) in dados.iter().enumerate() {
            if dados[..i].contains(d) {
                continue;
            }
            let mut quedan = dados.to_vec();
            quedan.remove(i);
            for de in (1..=BARRA).rev() {
                let Some(p) = self.paso(quien, de, *d) else { continue };
                let mut q = *self;
                q.mover(quien, p);
                if 1 + q.cuantos(quien, &quedan) == total {
                    v.push(p);
                }
            }
        }
        if total == 1 {
            let mayor = v.iter().map(|p| p.dado).max();
            v.retain(|p| Some(p.dado) == mayor);
        }
        v
    }

    /// Todas las maneras distintas de acabar el turno, con los pasos que llevan a cada una.
    pub fn turnos(&self, quien: usize, dados: &[u8]) -> Vec<(Vec<Paso>, Posicion)> {
        let mut r = Reparto { quien, finales: Vec::new(), vistas: HashSet::new(), pasos: Vec::new() };
        let iguales = dados.windows(2).all(|d| d[0] == d[1]);
        r.seguir(*self, dados, iguales);
        if !iguales {
            let mut reves = dados.to_vec();
            reves.reverse();
            r.seguir(*self, &reves, false);
        }
        // Solo valen las que gastan más dados y, si es uno, el mayor.
        let gasta = |(h, p): &(Vec<Paso>, Posicion)| {
            if p.fichas[quien][FUERA as usize] == FICHAS {
                dados.len()
            } else {
                h.len()
            }
        };
        let mas = r.finales.iter().map(gasta).max().unwrap_or(0);
        r.finales.retain(|f| gasta(f) == mas);
        if mas == 1 {
            let mayor = r.finales.iter().map(|(h, _)| h[0].dado).max();
            r.finales.retain(|(h, _)| Some(h[0].dado) == mayor);
        }
        r.finales
    }

    pub fn ganador(&self) -> Option<usize> {
        (0..2).find(|q| self.fichas[*q][FUERA as usize] == FICHAS)
    }

    /// Lo que vale ganar así: 1, 2 si el otro no ha sacado ninguna y 3 si además le queda alguna en la barra o en
    /// la casa de quien gana.
    pub fn valor(&self, gana: usize) -> u8 {
        let otro = &self.fichas[1 - gana];
        if otro[FUERA as usize] > 0 {
            1
        } else if otro[19..=25].iter().any(|n| *n > 0) {
            3
        } else {
            2
        }
    }
}

/// Va probando los dados en el orden en que se los dan.
struct Reparto {
    quien: usize,
    finales: Vec<(Vec<Paso>, Posicion)>,
    /// Cada final, con los dados que gasta: a veces se llega a lo mismo con uno menos.
    vistas: HashSet<(Posicion, usize)>,
    pasos: Vec<Paso>,
}

impl Reparto {
    fn seguir(&mut self, p: Posicion, dados: &[u8], iguales: bool) {
        let mut alguno = false;
        if let Some((dado, resto)) = dados.split_first() {
            // Con dados iguales da lo mismo el orden: basta con mover siempre de atrás adelante.
            let desde = self.pasos.last().filter(|_| iguales).map_or(BARRA, |u| u.de);
            for de in (1..=desde).rev() {
                let Some(paso) = p.paso(self.quien, de, *dado) else { continue };
                alguno = true;
                let mut q = p;
                q.mover(self.quien, paso);
                self.pasos.push(paso);
                self.seguir(q, resto, iguales);
                self.pasos.pop();
            }
        }
        if !alguno && self.vistas.insert((p, self.pasos.len())) {
            self.finales.push((self.pasos.clone(), p));
        }
    }
}

/// Los dados de una tirada: dos, o cuatro si son iguales.
pub fn dados_de((a, b): (u8, u8)) -> Vec<u8> {
    if a == b {
        vec![a; 4]
    } else {
        vec![a.max(b), a.min(b)]
    }
}

/// Un turno ya jugado.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Turno {
    pub quien: usize,
    pub tirada: (u8, u8),
    pub pasos: Vec<Paso>,
}

/// De 1, que se despista, a 3.
pub const NIVELES: u8 = 3;

#[derive(Clone, Debug, PartialEq)]
pub struct Backgammon {
    pub numero: u64,
    pub nivel: u8,
    /// Cómo estaba todo al empezar la partida.
    salida: Posicion,
    posicion: Posicion,
    /// A quién le toca: 0 es quien está delante.
    turno: usize,
    tirada: (u8, u8),
    /// Cuántas tiradas han salido ya.
    tiradas: usize,
    hechos: Vec<Paso>,
    jugados: Vec<Turno>,
    segundos: u32,
}

/// La tirada que hace la número `n` de esa partida. En la primera cada uno tira un dado y no pueden empatar.
fn tirada(numero: u64, n: usize) -> (u8, u8) {
    let mut azar = Azar::new(numero ^ (n as u64 + 1).wrapping_mul(0xA24B_AED4_963E_E407));
    loop {
        let t = (azar.hasta(6) as u8 + 1, azar.hasta(6) as u8 + 1);
        if n > 0 || t.0 != t.1 {
            return t;
        }
    }
}

impl Backgammon {
    pub fn new(numero: u64, nivel: u8) -> Self {
        let primera = tirada(numero, 0);
        Backgammon {
            numero,
            nivel: nivel.clamp(1, NIVELES),
            salida: Posicion::inicial(),
            posicion: Posicion::inicial(),
            turno: usize::from(primera.1 > primera.0),
            tirada: primera,
            tiradas: 1,
            hechos: Vec::new(),
            jugados: Vec::new(),
            segundos: 0,
        }
    }

    pub fn posicion(&self) -> &Posicion {
        &self.posicion
    }

    pub fn turno(&self) -> usize {
        self.turno
    }

    /// En la primera, el dado de cada uno; en las demás, los dos de quien mueve.
    pub fn tirada(&self) -> (u8, u8) {
        self.tirada
    }

    pub fn es_la_primera(&self) -> bool {
        self.tiradas == 1
    }

    /// Los pasos que lleva hechos en este turno.
    pub fn hechos(&self) -> &[Paso] {
        &self.hechos
    }

    pub fn jugados(&self) -> &[Turno] {
        &self.jugados
    }

    pub fn segundos(&self) -> u32 {
        self.segundos
    }

    pub fn tic(&mut self) {
        if self.ganador().is_none() {
            self.segundos += 1;
        }
    }

    /// Los dados que faltan por gastar.
    pub fn quedan(&self) -> Vec<u8> {
        let mut v = dados_de(self.tirada);
        for p in &self.hechos {
            if let Some(i) = v.iter().position(|d| *d == p.dado) {
                v.remove(i);
            }
        }
        v
    }

    pub fn pasos(&self) -> Vec<Paso> {
        if self.ganador().is_some() {
            return Vec::new();
        }
        self.posicion.pasos(self.turno, &self.quedan())
    }

    pub fn ganador(&self) -> Option<usize> {
        self.posicion.ganador()
    }

    /// Hace un paso de quien tiene el turno. Devuelve si se ha comido una ficha, o nada si no valía.
    pub fn mover(&mut self, p: Paso) -> Option<bool> {
        if !self.pasos().contains(&p) {
            return None;
        }
        self.hechos.push(p);
        Some(self.posicion.mover(self.turno, p))
    }

    /// Deshace el último paso de este turno.
    pub fn deshacer(&mut self) -> bool {
        if self.hechos.pop().is_none() {
            return false;
        }
        let hechos = std::mem::take(&mut self.hechos);
        self.posicion = self.al_empezar_el_turno();
        for p in hechos {
            self.posicion.mover(self.turno, p);
            self.hechos.push(p);
        }
        true
    }

    fn al_empezar_el_turno(&self) -> Posicion {
        let mut p = self.salida;
        for t in &self.jugados {
            for paso in &t.pasos {
                p.mover(t.quien, *paso);
            }
        }
        p
    }

    /// Ya no se puede mover nada más en este turno.
    pub fn listo(&self) -> bool {
        self.ganador().is_none() && self.pasos().is_empty()
    }

    /// Recoge los dados y tira el otro.
    pub fn pasar(&mut self) -> bool {
        if !self.listo() {
            return false;
        }
        let pasos = std::mem::take(&mut self.hechos);
        self.jugados.push(Turno { quien: self.turno, tirada: self.tirada, pasos });
        self.turno = 1 - self.turno;
        self.tirada = tirada(self.numero, self.tiradas);
        self.tiradas += 1;
        true
    }

    /// «número nivel segundos turno turno…», con los pasos de cada turno como «24/18:6,13/8:5». El último es el de ahora.
    pub fn escrito(&self) -> String {
        let mut t = format!("{} {} {}", self.numero, self.nivel, self.segundos);
        for pasos in self.jugados.iter().map(|j| &j.pasos).chain([&self.hechos]) {
            let pasos: Vec<String> = pasos.iter().map(|p| format!("{}/{}:{}", p.de, p.a, p.dado)).collect();
            let _ = write!(t, " {}", if pasos.is_empty() { "-".to_owned() } else { pasos.join(",") });
        }
        t
    }

    pub fn leido(texto: &str) -> Option<Self> {
        let mut trozos = texto.split_whitespace();
        let (numero, nivel) = (trozos.next()?.parse().ok()?, trozos.next()?.parse().ok()?);
        if !(1..=NIVELES).contains(&nivel) {
            return None;
        }
        let mut b = Self::new(numero, nivel);
        let segundos = trozos.next()?.parse().ok()?;
        for (i, t) in trozos.enumerate() {
            if i > 0 && !b.pasar() {
                return None;
            }
            for p in t.split(',').filter(|p| *p != "-") {
                let (de, resto) = p.split_once('/')?;
                let (a, dado) = resto.split_once(':')?;
                b.mover(Paso { de: de.parse().ok()?, a: a.parse().ok()?, dado: dado.parse().ok()? })?;
            }
        }
        b.segundos = segundos;
        Some(b)
    }

    /// Para empezar desde otra posición, como hace la guía.
    pub fn desde(numero: u64, nivel: u8, posicion: Posicion) -> Self {
        Backgammon { salida: posicion, posicion, ..Self::new(numero, nivel) }
    }
}
