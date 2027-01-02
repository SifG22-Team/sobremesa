//! Las damas, con las reglas españolas o con las inglesas, que son las que traía Windows.
//! Las casillas van de 0 a 63, fila a fila, y se juega en las que suman par. En las españolas el tablero es el
//! espejo de este, con la diagonal grande a la derecha; de eso se encarga quien lo dibuja.

use std::collections::HashMap;
use std::fmt::Write;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Reglas {
    /// La dama corre lo que quiera, y hay que comer lo más que se pueda.
    Espanolas,
    /// La dama va de una en una y, mientras se coma, da igual qué.
    Inglesas,
}

impl Reglas {
    pub const TODAS: [Reglas; 2] = [Reglas::Espanolas, Reglas::Inglesas];

    pub fn nombre(self) -> &'static str {
        ["españolas", "inglesas"][self as usize]
    }

    /// En las españolas abren las blancas; en las inglesas, las oscuras.
    pub fn abren_blancas(self) -> bool {
        self == Reglas::Espanolas
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Pieza {
    pub blanca: bool,
    pub dama: bool,
}

#[derive(Clone, PartialEq, Eq, Debug, Hash)]
pub struct Jugada {
    /// Por dónde pasa, desde donde sale hasta donde llega.
    pub camino: Vec<u8>,
    /// Las que se come, en orden.
    pub comidas: Vec<u8>,
}

impl Jugada {
    pub fn de(&self) -> u8 {
        self.camino[0]
    }

    pub fn a(&self) -> u8 {
        *self.camino.last().expect("siempre sale de algún sitio")
    }
}

/// Medias jugadas de damas sin comer nada hasta que se da por empatada: veinte de cada uno, como en el reglamento.
const QUIETAS: u16 = 40;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Posicion {
    /// Un bit por casilla.
    blancas: u64,
    negras: u64,
    damas: u64,
    pub turno_blancas: bool,
    pub reglas: Reglas,
}

const DIAGONALES: [(i8, i8); 4] = [(-1, 1), (1, 1), (-1, -1), (1, -1)];

fn lleva(c: u8, (dx, dy): (i8, i8)) -> Option<u8> {
    let (x, y) = ((c % 8) as i8 + dx, (c / 8) as i8 + dy);
    ((0..8).contains(&x) && (0..8).contains(&y)).then_some((y * 8 + x) as u8)
}

impl Posicion {
    pub fn inicial(reglas: Reglas) -> Self {
        let filas = |f: std::ops::Range<u8>| {
            (f.start * 8..f.end * 8).filter(|c| (c % 8 + c / 8) % 2 == 0).fold(0u64, |n, c| n | 1 << c)
        };
        let turno_blancas = reglas.abren_blancas();
        Posicion { blancas: filas(0..3), negras: filas(5..8), damas: 0, turno_blancas, reglas }
    }

    /// Una posición cualquiera: «b» y «n» son peones, «B» y «N» damas. La primera línea es la fila de arriba.
    pub fn de_dibujo(dibujo: &str, turno_blancas: bool, reglas: Reglas) -> Option<Self> {
        let mut p = Posicion { blancas: 0, negras: 0, damas: 0, turno_blancas, reglas };
        let filas: Vec<&str> = dibujo.split_whitespace().collect();
        if filas.len() != 8 {
            return None;
        }
        for (i, f) in filas.iter().enumerate() {
            for (x, l) in f.chars().enumerate().take(8) {
                let bit = 1u64 << ((7 - i) * 8 + x);
                match l {
                    'b' | 'B' => p.blancas |= bit,
                    'n' | 'N' => p.negras |= bit,
                    _ => continue,
                }
                if l.is_uppercase() {
                    p.damas |= bit;
                }
            }
        }
        Some(p)
    }

    pub fn en(&self, c: u8) -> Option<Pieza> {
        let bit = 1 << c;
        ((self.blancas | self.negras) & bit != 0)
            .then_some(Pieza { blanca: self.blancas & bit != 0, dama: self.damas & bit != 0 })
    }

    pub fn piezas(&self) -> impl Iterator<Item = (u8, Pieza)> + '_ {
        (0..64).filter_map(|c| self.en(c).map(|p| (c, p)))
    }

    /// Cuántos peones y cuántas damas le quedan a uno.
    pub fn quedan(&self, blancas: bool) -> (u32, u32) {
        let suyas = if blancas { self.blancas } else { self.negras };
        ((suyas & !self.damas).count_ones(), (suyas & self.damas).count_ones())
    }

    fn suyas(&self) -> u64 {
        if self.turno_blancas {
            self.blancas
        } else {
            self.negras
        }
    }

    fn lados(&self, p: Pieza) -> &'static [(i8, i8)] {
        match p {
            Pieza { dama: true, .. } => &DIAGONALES,
            Pieza { blanca: true, .. } => &DIAGONALES[..2],
            _ => &DIAGONALES[2..],
        }
    }

    /// Los saltos que puede dar una desde `c`: qué se come y dónde puede caer.
    fn saltos(&self, c: u8, p: Pieza, libres: u64, comidas: &[u8]) -> Vec<(u8, u8)> {
        let suyas = if p.blanca { self.negras } else { self.blancas };
        let vuela = p.dama && self.reglas == Reglas::Espanolas;
        let mut v = Vec::new();
        for &lado in self.lados(p) {
            let mut en = lleva(c, lado);
            while let Some(i) = en.filter(|i| vuela && libres & 1 << i != 0) {
                en = lleva(i, lado);
            }
            // Las que ya se ha comido siguen ahí hasta que acaba, y no se pueden saltar dos veces.
            let Some(comida) = en.filter(|i| suyas & 1 << i != 0 && !comidas.contains(i)) else { continue };
            let mut cae = lleva(comida, lado);
            while let Some(i) = cae.filter(|i| libres & 1 << i != 0) {
                v.push((comida, i));
                cae = lleva(i, lado).filter(|_| vuela);
            }
        }
        v
    }

    fn seguir_comiendo(&self, j: &mut Jugada, p: Pieza, libres: u64, poner: &mut dyn FnMut(Jugada)) {
        let c = j.a();
        // El peón que llega al final se queda ahí, aunque pudiera seguir.
        let corona = !p.dama && c / 8 == if p.blanca { 7 } else { 0 };
        let saltos = if corona && !j.comidas.is_empty() { vec![] } else { self.saltos(c, p, libres, &j.comidas) };
        if saltos.is_empty() && !j.comidas.is_empty() {
            return poner(j.clone());
        }
        for (comida, cae) in saltos {
            j.camino.push(cae);
            j.comidas.push(comida);
            self.seguir_comiendo(j, p, libres, poner);
            j.camino.pop();
            j.comidas.pop();
        }
    }

    pub fn legales(&self) -> Vec<Jugada> {
        let suyas = self.suyas();
        let ocupadas = self.blancas | self.negras;
        let mut v: Vec<Jugada> = Vec::new();
        for c in (0..64u8).filter(|c| suyas & 1 << c != 0) {
            let p = self.en(c).expect("hay una");
            // Al moverse deja libre su sitio, y puede volver a pasar por él.
            let libres = !ocupadas | 1 << c;
            let mut j = Jugada { camino: vec![c], comidas: vec![] };
            self.seguir_comiendo(&mut j, p, libres, &mut |j| v.push(j));
        }
        if !v.is_empty() {
            if self.reglas == Reglas::Espanolas {
                let damas = |j: &Jugada| j.comidas.iter().filter(|c| self.damas & 1 << **c != 0).count();
                let mas = v.iter().map(|j| (j.comidas.len(), damas(j))).max();
                v.retain(|j| Some((j.comidas.len(), damas(j))) == mas);
            }
            return v;
        }
        for c in (0..64u8).filter(|c| suyas & 1 << c != 0) {
            let p = self.en(c).expect("hay una");
            for &lado in self.lados(p) {
                let mut en = lleva(c, lado);
                while let Some(a) = en.filter(|a| ocupadas & 1 << a == 0) {
                    v.push(Jugada { camino: vec![c, a], comidas: vec![] });
                    en = lleva(a, lado).filter(|_| p.dama && self.reglas == Reglas::Espanolas);
                }
            }
        }
        v
    }

    /// Si hay algo que comer, que entonces es obligatorio.
    pub fn hay_que_comer(&self) -> bool {
        self.legales().first().is_some_and(|j| !j.comidas.is_empty())
    }

    /// Si con esa jugada un peón se hace dama.
    pub fn corona(&self, j: &Jugada) -> bool {
        self.en(j.de()).is_some_and(|p| !p.dama && j.a() / 8 == if p.blanca { 7 } else { 0 })
    }

    pub fn tras(&self, j: &Jugada) -> Posicion {
        let mut p = *self;
        let (de, a) = (1u64 << j.de(), 1u64 << j.a());
        let dama = self.damas & de != 0 || self.corona(j);
        let comidas = j.comidas.iter().fold(0u64, |n, c| n | 1 << c);
        let (mias, suyas) =
            if self.turno_blancas { (&mut p.blancas, &mut p.negras) } else { (&mut p.negras, &mut p.blancas) };
        *mias = *mias & !de | a;
        *suyas &= !comidas;
        p.damas &= !(de | comidas);
        if dama {
            p.damas |= a;
        }
        p.turno_blancas = !self.turno_blancas;
        p
    }

    /// Como si le tocara al otro.
    pub fn pasando(&self) -> Posicion {
        Posicion { turno_blancas: !self.turno_blancas, ..*self }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Final {
    /// El otro se ha quedado sin piezas o sin poder mover.
    Gana { blancas: bool, sin_piezas: bool },
    /// La misma posición por tercera vez.
    Repetida,
    /// Veinte jugadas de cada uno moviendo solo damas y sin comer.
    Quietas,
}

/// De 1, que se despista, a 3.
pub const NIVELES: u8 = 3;

#[derive(Clone, Debug, PartialEq)]
pub struct Damas {
    pub numero: u64,
    pub nivel: u8,
    /// Con qué color juega quien está delante.
    pub con_blancas: bool,
    posiciones: Vec<Posicion>,
    hechas: Vec<Jugada>,
    deshechas: Vec<Jugada>,
    segundos: u32,
}

impl Damas {
    pub fn new(numero: u64, reglas: Reglas, nivel: u8, con_blancas: bool) -> Self {
        Self::desde(numero, Posicion::inicial(reglas), nivel, con_blancas)
    }

    /// Para empezar desde otra posición, como hace la guía.
    pub fn desde(numero: u64, posicion: Posicion, nivel: u8, con_blancas: bool) -> Self {
        Damas {
            numero,
            nivel: nivel.clamp(1, NIVELES),
            con_blancas,
            posiciones: vec![posicion],
            hechas: Vec::new(),
            deshechas: Vec::new(),
            segundos: 0,
        }
    }

    pub fn reglas(&self) -> Reglas {
        self.posicion().reglas
    }

    pub fn posicion(&self) -> &Posicion {
        self.posiciones.last().expect("siempre está la de salida")
    }

    pub fn posiciones(&self) -> &[Posicion] {
        &self.posiciones
    }

    pub fn hechas(&self) -> &[Jugada] {
        &self.hechas
    }

    pub fn segundos(&self) -> u32 {
        self.segundos
    }

    pub fn tic(&mut self) {
        if self.acabada().is_none() {
            self.segundos += 1;
        }
    }

    pub fn me_toca(&self) -> bool {
        self.acabada().is_none() && self.posicion().turno_blancas == self.con_blancas
    }

    pub fn acabada(&self) -> Option<Final> {
        let p = self.posicion();
        if p.legales().is_empty() {
            let sin_piezas = p.quedan(p.turno_blancas) == (0, 0);
            return Some(Final::Gana { blancas: !p.turno_blancas, sin_piezas });
        }
        let mut veces: HashMap<&Posicion, u8> = HashMap::new();
        for q in &self.posiciones {
            *veces.entry(q).or_default() += 1;
        }
        if veces[p] >= 3 {
            return Some(Final::Repetida);
        }
        let quieta = |(j, q): (&Jugada, &Posicion)| j.comidas.is_empty() && q.en(j.de()).is_some_and(|x| x.dama);
        let quietas = self.hechas.iter().zip(&self.posiciones).rev().take_while(|x| quieta(*x)).count();
        (quietas >= QUIETAS as usize).then_some(Final::Quietas)
    }

    pub fn jugar(&mut self, j: &Jugada) -> bool {
        if self.acabada().is_some() || !self.posicion().legales().contains(j) {
            return false;
        }
        if self.deshechas.pop_if(|d| d == j).is_none() {
            self.deshechas.clear();
        }
        self.posiciones.push(self.posicion().tras(j));
        self.hechas.push(j.clone());
        true
    }

    /// Quita las últimas hasta que le vuelva a tocar a quien está delante. Devuelve cuántas.
    pub fn deshacer(&mut self) -> usize {
        let mut n = 0;
        while let Some(j) = self.hechas.pop() {
            self.posiciones.pop();
            self.deshechas.push(j);
            n += 1;
            if self.posicion().turno_blancas == self.con_blancas {
                break;
            }
        }
        n
    }

    pub fn se_puede_deshacer(&self) -> bool {
        // La primera, si la hizo el ordenador, no cuenta.
        self.hechas.len() > usize::from(self.posiciones[0].turno_blancas != self.con_blancas)
    }

    pub fn se_puede_rehacer(&self) -> bool {
        !self.deshechas.is_empty()
    }

    /// Lo que se deshizo, otra vez: la propia y la respuesta que hubo.
    pub fn rehacer(&mut self) -> Vec<Jugada> {
        let mut vueltas = Vec::new();
        while let Some(j) = self.deshechas.last().cloned() {
            if !self.jugar(&j) {
                self.deshechas.clear();
                break;
            }
            vueltas.push(j);
            if self.posicion().turno_blancas == self.con_blancas {
                break;
            }
        }
        vueltas
    }

    /// «número reglas nivel color segundos 9-18 22x15x…»
    pub fn escrito(&self) -> String {
        let color = if self.con_blancas { "blancas" } else { "negras" };
        let mut t = format!("{} {} {} {color} {}", self.numero, self.reglas() as u8, self.nivel, self.segundos);
        for j in &self.hechas {
            let union = if j.comidas.is_empty() { "-" } else { "x" };
            let camino: Vec<String> = j.camino.iter().map(u8::to_string).collect();
            let _ = write!(t, " {}", camino.join(union));
        }
        t
    }

    pub fn leido(texto: &str) -> Option<Self> {
        let mut partes = texto.split_whitespace();
        let numero = partes.next()?.parse().ok()?;
        let reglas = *Reglas::TODAS.get(partes.next()?.parse::<usize>().ok()?)?;
        let nivel = partes.next()?.parse().ok().filter(|n| (1..=NIVELES).contains(n))?;
        let con_blancas = match partes.next()? {
            "blancas" => true,
            "negras" => false,
            _ => return None,
        };
        let mut d = Self::new(numero, reglas, nivel, con_blancas);
        let segundos = partes.next()?.parse().ok()?;
        for t in partes {
            let camino: Vec<u8> = t.split(['-', 'x']).map(|c| c.parse().ok()).collect::<Option<_>>()?;
            // Dos caminos iguales pueden comerse cosas distintas solo si la dama vuela, y entonces vale cualquiera.
            let j = d.posicion().legales().into_iter().find(|j| j.camino == camino)?;
            d.jugar(&j).then_some(())?;
        }
        d.segundos = segundos;
        Some(d)
    }
}
