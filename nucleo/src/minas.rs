//! El Buscaminas. El primer clic siempre abre un claro, y desde ahí todo se puede razonar: no hace falta adivinar.

use crate::baraja::Azar;

/// Un bit por casilla. El tablero más grande tiene 720.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
struct Bits([u64; 12]);

impl Bits {
    fn pon(&mut self, i: usize) {
        self.0[i / 64] |= 1 << (i % 64);
    }

    fn tiene(&self, i: usize) -> bool {
        self.0[i / 64] >> (i % 64) & 1 == 1
    }

    fn con(self, otro: Bits, f: impl Fn(u64, u64) -> u64) -> Bits {
        Bits(std::array::from_fn(|k| f(self.0[k], otro.0[k])))
    }

    fn y(self, otro: Bits) -> Bits {
        self.con(otro, |a, b| a & b)
    }

    fn menos(self, otro: Bits) -> Bits {
        self.con(otro, |a, b| a & !b)
    }

    fn cuantos(self) -> usize {
        self.0.iter().map(|x| x.count_ones() as usize).sum()
    }

    fn vacio(self) -> bool {
        self.0 == [0; 12]
    }

    fn lista(self) -> Vec<usize> {
        (0..768).filter(|&i| self.tiene(i)).collect()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Nivel {
    Principiante,
    Intermedio,
    Experto,
    /// Uno a medida.
    Propio {
        ancho: u8,
        alto: u8,
        minas: u16,
    },
}

impl Nivel {
    pub const TODOS: [Nivel; 3] = [Nivel::Principiante, Nivel::Intermedio, Nivel::Experto];

    /// Ancho, alto y minas: los de siempre.
    pub fn medidas(self) -> (usize, usize, usize) {
        match self {
            Nivel::Principiante => (9, 9, 10),
            Nivel::Intermedio => (16, 16, 40),
            Nivel::Experto => (30, 16, 99),
            Nivel::Propio { ancho, alto, minas } => (ancho as usize, alto as usize, minas as usize),
        }
    }

    /// Uno a medida, dentro de lo que se puede.
    pub fn a_medida(ancho: i32, alto: i32, minas: i32) -> Self {
        let (ancho, alto) = (ancho.clamp(9, 30), alto.clamp(9, 24));
        let minas = minas.clamp(10, (ancho - 1) * (alto - 1));
        Nivel::Propio { ancho: ancho as u8, alto: alto as u8, minas: minas as u16 }
    }

    /// Su sitio en `TODOS`, si es de los de siempre.
    pub fn puesto(self) -> Option<usize> {
        Nivel::TODOS.into_iter().position(|n| n == self)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Casilla {
    Cerrada,
    Bandera,
    /// Con un signo de interrogación: cerrada, pero por mirar.
    Duda,
    Abierta,
}

/// Lo que se puede deducir ahora mismo, y de qué números sale.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Deduccion {
    pub casillas: Vec<usize>,
    /// Si son minas o, al revés, se pueden abrir.
    pub minas: bool,
    pub porque: Porque,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Porque {
    /// Basta con mirar un número.
    Uno(usize),
    /// Hay que comparar dos.
    Dos(usize, usize),
    /// Por las minas que quedan en todo el tablero, a veces junto con un número.
    Cuenta(Option<usize>),
}

/// Un tablero en juego. Las casillas van por filas.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Campo {
    pub numero: u64,
    pub nivel: Nivel,
    /// La primera casilla abierta. Hasta entonces no hay minas puestas.
    inicio: Option<usize>,
    /// Si puede que haga falta adivinar. Solo pasa en los hechos a medida, con demasiadas minas.
    a_ciegas: bool,
    minas: Vec<bool>,
    casillas: Vec<Casilla>,
    pisada: Option<usize>,
    segundos: u32,
    clics: u32,
}

/// Las casillas que hay hasta `lejos` pasos de una, sin contarla.
fn cercanas(nivel: Nivel, i: usize, lejos: i32) -> impl Iterator<Item = usize> {
    let (ancho, alto, _) = nivel.medidas();
    let (x, y) = ((i % ancho) as i32, (i / ancho) as i32);
    let todas = (-lejos..=lejos).flat_map(move |dy| (-lejos..=lejos).map(move |dx| (x + dx, y + dy)));
    todas
        .filter(move |&(a, b)| (a, b) != (x, y) && a >= 0 && b >= 0 && a < ancho as i32 && b < alto as i32)
        .map(move |(a, b)| b as usize * ancho + a as usize)
}

fn vecinas(nivel: Nivel, i: usize) -> impl Iterator<Item = usize> {
    cercanas(nivel, i, 1)
}

/// Lo que se sabe de un tablero mirando solo los números abiertos.
struct Saber<'a> {
    nivel: Nivel,
    numero: &'a dyn Fn(usize) -> u8,
    alrededor: &'a [Bits],
    abiertas: Bits,
    minas: Bits,
    /// Ni abiertas ni con mina segura.
    dudosas: Bits,
}

impl Saber<'_> {
    /// Las casillas dudosas alrededor de un número y cuántas minas le faltan.
    fn pista(&self, i: usize) -> Option<(Bits, usize)> {
        let duda = self.alrededor[i].y(self.dudosas);
        if duda.vacio() {
            return None;
        }
        Some((duda, (self.numero)(i) as usize - self.alrededor[i].y(self.minas).cuantos()))
    }

    /// Lo primero que se puede deducir, empezando por lo más fácil de ver.
    fn deducir(&self) -> Option<Deduccion> {
        let hecha = |casillas: Bits, minas, porque| Some(Deduccion { casillas: casillas.lista(), minas, porque });
        let total = self.alrededor.len();
        let pistas: Vec<Option<(Bits, usize)>> =
            (0..total).map(|i| if self.abiertas.tiene(i) { self.pista(i) } else { None }).collect();
        let con_pista = || (0..total).filter_map(|i| pistas[i].map(|(duda, faltan)| (i, duda, faltan)));
        for (i, duda, faltan) in con_pista() {
            if faltan == 0 || faltan == duda.cuantos() {
                return hecha(duda, faltan > 0, Porque::Uno(i));
            }
        }
        let quedan = self.nivel.medidas().2 - self.minas.cuantos();
        if quedan == 0 || quedan == self.dudosas.cuantos() {
            return hecha(self.dudosas, quedan > 0, Porque::Cuenta(None)).filter(|d| !d.casillas.is_empty());
        }
        // Dos números que comparten casillas: lo que puede haber en lo común limita lo que hay fuera.
        let fuera = |(a, x): (Bits, usize), (b, y): (Bits, usize)| {
            let (comun, solo_a, solo_b) = (a.y(b).cuantos(), a.menos(b).cuantos(), b.menos(a));
            let n = solo_b.cuantos();
            let (pocas, muchas) = (x.saturating_sub(solo_a).max(y.saturating_sub(n)), comun.min(x).min(y));
            match (n > 0, y - muchas.min(y), y - pocas.min(y)) {
                (true, _, 0) => Some((solo_b, false)),
                (true, menos, _) if menos == n => Some((solo_b, true)),
                _ => None,
            }
        };
        for (i, duda, faltan) in con_pista() {
            // Solo comparten casillas los que están a dos pasos como mucho.
            for j in cercanas(self.nivel, i, 2) {
                if let Some((casillas, minas)) = pistas[j].and_then(|otra| fuera((duda, faltan), otra)) {
                    return hecha(casillas, minas, Porque::Dos(j, i));
                }
            }
        }
        for (i, duda, faltan) in con_pista() {
            if let Some((casillas, minas)) = fuera((duda, faltan), (self.dudosas, quedan)) {
                return hecha(casillas, minas, Porque::Cuenta(Some(i)));
            }
        }
        None
    }
}

fn alrededores(nivel: Nivel) -> Vec<Bits> {
    let (ancho, alto, _) = nivel.medidas();
    let de = |i| {
        vecinas(nivel, i).fold(Bits::default(), |mut bits, v| {
            bits.pon(v);
            bits
        })
    };
    (0..ancho * alto).map(de).collect()
}

/// Reparte las minas para que, abriendo `inicio`, se pueda razonar hasta el final. Si en uno a medida no hay manera,
/// las deja donde caigan, y lo dice.
fn sembrar(numero: u64, nivel: Nivel, inicio: usize) -> (Vec<bool>, bool) {
    let (ancho, alto, cuantas) = nivel.medidas();
    let total = ancho * alto;
    let alrededor = alrededores(nivel);
    let mut azar = Azar::new(numero ^ (inicio as u64 + 1) << 40);
    let listas = |minas: Bits, a_ciegas| ((0..total).map(|i| minas.tiene(i)).collect(), a_ciegas);
    // Con más de una mina por cada cuatro casillas no merece la pena ni intentarlo.
    let mut intentos = if nivel.puesto().is_some() { usize::MAX } else { 24 };
    if intentos < usize::MAX && cuantas * 4 > total {
        intentos = 0;
    }
    loop {
        // Al azar, menos en el claro del principio.
        let mut sitios: Vec<usize> = (0..total).filter(|&i| i != inicio && !alrededor[inicio].tiene(i)).collect();
        let mut minas = Bits::default();
        for _ in 0..cuantas {
            minas.pon(sitios.swap_remove(azar.hasta(sitios.len())));
        }
        if intentos == 0 {
            return listas(minas, true);
        }
        intentos -= 1;
        // Donde no se pueda seguir razonando se cambian unas minas de sitio, y se vuelve a empezar hasta que salga.
        for _ in 0..60 {
            match resolver(nivel, &alrededor, &mut minas, inicio, &mut azar) {
                Some(0) => return listas(minas, false),
                Some(_) => {}
                None => break,
            }
        }
    }
}

/// Juega el tablero razonando. Si se atasca, cambia minas de sitio. Devuelve cuántas veces, o nada si no hay manera.
fn resolver(nivel: Nivel, alrededor: &[Bits], minas: &mut Bits, inicio: usize, azar: &mut Azar) -> Option<usize> {
    let total = alrededor.len();
    let mut todas = Bits::default();
    (0..total).for_each(|i| todas.pon(i));
    let (mut abiertas, mut sabidas, mut cambios) = (Bits::default(), Bits::default(), 0);
    let mut por_abrir = vec![inicio];
    loop {
        while let Some(i) = por_abrir.pop() {
            if !abiertas.tiene(i) {
                abiertas.pon(i);
                if alrededor[i].y(*minas).vacio() {
                    por_abrir.extend(alrededor[i].menos(abiertas).lista());
                }
            }
        }
        let dudosas = todas.menos(abiertas).menos(sabidas);
        if dudosas.menos(*minas).vacio() {
            return Some(cambios);
        }
        let puestas = *minas;
        let numero = |i: usize| alrededor[i].y(puestas).cuantos() as u8;
        let saber = Saber { nivel, numero: &numero, alrededor, abiertas, minas: sabidas, dudosas };
        if let Some(d) = saber.deducir() {
            if d.minas {
                d.casillas.iter().for_each(|&i| sabidas.pon(i));
            } else {
                por_abrir = d.casillas;
            }
            continue;
        }
        // Atascado: un número del borde se queda sin minas dudosas, o todo lo que le queda son minas.
        cambios += 1;
        if cambios > 120 {
            return None;
        }
        let borde: Vec<Bits> =
            (0..total).filter(|&i| abiertas.tiene(i)).filter_map(|i| Some(saber.pista(i)?.0)).collect();
        let pegadas = borde.iter().fold(Bits::default(), |suma, b| suma.con(*b, |a, b| a | b));
        let grupo = if borde.is_empty() { dudosas } else { borde[azar.hasta(borde.len())] };
        let lejos = dudosas.menos(pegadas).menos(grupo);
        let (dentro, libres) = (grupo.y(*minas), grupo.menos(*minas));
        let (mut huecos, mut lejanas) = (lejos.menos(*minas).lista(), lejos.y(*minas).lista());
        let mut pasar = |de: Vec<usize>, a: &mut Vec<usize>| {
            for i in de {
                let j = a.swap_remove(azar.hasta(a.len()));
                *minas = minas.con(una(i), |x, y| x ^ y).con(una(j), |x, y| x ^ y);
            }
        };
        if huecos.len() >= dentro.cuantos() && !dentro.vacio() {
            pasar(dentro.lista(), &mut huecos);
        } else if lejanas.len() >= libres.cuantos() && !libres.vacio() {
            pasar(libres.lista(), &mut lejanas);
        } else {
            return None;
        }
    }
}

fn una(i: usize) -> Bits {
    let mut bits = Bits::default();
    bits.pon(i);
    bits
}

impl Campo {
    /// Un tablero cerrado. Las minas se ponen con el primer clic.
    pub fn new(numero: u64, nivel: Nivel) -> Self {
        let (ancho, alto, _) = nivel.medidas();
        Campo {
            numero,
            nivel,
            inicio: None,
            a_ciegas: false,
            minas: vec![false; ancho * alto],
            casillas: vec![Casilla::Cerrada; ancho * alto],
            pisada: None,
            segundos: 0,
            clics: 0,
        }
    }

    /// Ya abierto por donde dice su número, para que sea igual para todos. Devuelve también lo que se ha abierto.
    pub fn abierto(numero: u64, nivel: Nivel) -> (Self, Vec<(usize, u32)>) {
        let (ancho, alto, _) = nivel.medidas();
        let mut azar = Azar::new(!numero);
        // Hacia el medio, para que haya por dónde seguir.
        let (x, y) = (ancho / 4 + azar.hasta(ancho / 2), alto / 4 + azar.hasta(alto / 2));
        Campo::abierto_en(numero, nivel, y * ancho + x)
    }

    /// Ya abierto por esa casilla.
    pub fn abierto_en(numero: u64, nivel: Nivel, inicio: usize) -> (Self, Vec<(usize, u32)>) {
        let mut campo = Campo::new(numero, nivel);
        let abiertas = campo.abrir(inicio);
        campo.clics = 0;
        (campo, abiertas)
    }

    pub fn casilla(&self, i: usize) -> Casilla {
        self.casillas[i]
    }

    pub fn len(&self) -> usize {
        self.casillas.len()
    }

    pub fn is_empty(&self) -> bool {
        self.casillas.is_empty()
    }

    pub fn inicio(&self) -> Option<usize> {
        self.inicio
    }

    /// Si puede que haga falta adivinar.
    pub fn a_ciegas(&self) -> bool {
        self.a_ciegas
    }

    pub fn mina(&self, i: usize) -> bool {
        self.minas[i]
    }

    /// Cuántas minas toca.
    pub fn minas_cerca(&self, i: usize) -> u8 {
        vecinas(self.nivel, i).filter(|&v| self.minas[v]).count() as u8
    }

    pub fn vecinas(&self, i: usize) -> impl Iterator<Item = usize> {
        vecinas(self.nivel, i)
    }

    /// La mina que se ha pisado, si se ha perdido.
    pub fn pisada(&self) -> Option<usize> {
        self.pisada
    }

    pub fn ganado(&self) -> bool {
        self.inicio.is_some()
            && self.pisada.is_none()
            && self.casillas.iter().zip(&self.minas).all(|(c, mina)| *mina || *c == Casilla::Abierta)
    }

    pub fn acabado(&self) -> bool {
        self.pisada.is_some() || self.ganado()
    }

    /// Las minas menos las banderas. Negativo si se han puesto de más.
    pub fn quedan(&self) -> i32 {
        let banderas = self.casillas.iter().filter(|c| **c == Casilla::Bandera).count();
        self.nivel.medidas().2 as i32 - banderas as i32
    }

    pub fn segundos(&self) -> u32 {
        self.segundos
    }

    pub fn clics(&self) -> u32 {
        self.clics
    }

    pub fn tic(&mut self) {
        self.segundos += u32::from(self.inicio.is_some() && !self.acabado());
    }

    /// Abre una casilla y, si no toca ninguna mina, todo su claro. Devuelve las que se abren y a cuántos pasos están.
    pub fn abrir(&mut self, i: usize) -> Vec<(usize, u32)> {
        if self.acabado() || !matches!(self.casillas[i], Casilla::Cerrada | Casilla::Duda) {
            return Vec::new();
        }
        if self.inicio.is_none() {
            (self.minas, self.a_ciegas) = sembrar(self.numero, self.nivel, i);
            self.inicio = Some(i);
        }
        self.clics += 1;
        self.descubrir(vec![i])
    }

    fn descubrir(&mut self, desde: Vec<usize>) -> Vec<(usize, u32)> {
        let mut abiertas: Vec<(usize, u32)> = Vec::new();
        for i in desde {
            self.casillas[i] = Casilla::Abierta;
            abiertas.push((i, 0));
            if self.minas[i] {
                self.pisada = self.pisada.or(Some(i));
            }
        }
        if self.pisada.is_some() {
            return abiertas;
        }
        let mut k = 0;
        while k < abiertas.len() {
            let (i, pasos) = abiertas[k];
            k += 1;
            if self.minas_cerca(i) > 0 {
                continue;
            }
            for v in vecinas(self.nivel, i) {
                // Lo que está en un claro no es mina: si había una bandera, sobraba.
                if self.casillas[v] != Casilla::Abierta {
                    self.casillas[v] = Casilla::Abierta;
                    abiertas.push((v, pasos + 1));
                }
            }
        }
        abiertas
    }

    /// Pone o quita una bandera. Con `dudas`, antes de quitarse pasa por el signo de interrogación.
    /// Devuelve si ha cambiado algo.
    pub fn marcar(&mut self, i: usize, dudas: bool) -> bool {
        if self.acabado() {
            return false;
        }
        self.casillas[i] = match self.casillas[i] {
            Casilla::Abierta => return false,
            Casilla::Cerrada => Casilla::Bandera,
            Casilla::Bandera if dudas => Casilla::Duda,
            Casilla::Bandera | Casilla::Duda => Casilla::Cerrada,
        };
        self.clics += 1;
        true
    }

    /// Si un número ya tiene sus banderas puestas, las casillas cerradas que le quedan alrededor.
    pub fn por_abrir(&self, i: usize) -> Vec<usize> {
        if self.acabado() || self.casillas[i] != Casilla::Abierta {
            return Vec::new();
        }
        let de = |que: Casilla| vecinas(self.nivel, i).filter(move |&v| self.casillas[v] == que);
        if de(Casilla::Bandera).count() != self.minas_cerca(i) as usize {
            return Vec::new();
        }
        de(Casilla::Cerrada).chain(de(Casilla::Duda)).collect()
    }

    /// Abre de golpe lo que queda alrededor de un número. Si una bandera estaba mal, se pisa la mina.
    pub fn abrir_alrededor(&mut self, i: usize) -> Vec<(usize, u32)> {
        let cuales = self.por_abrir(i);
        if cuales.is_empty() {
            return Vec::new();
        }
        self.clics += 1;
        self.descubrir(cuales)
    }

    /// Lo siguiente que se puede razonar y que el jugador aún no ha hecho. No mira sus banderas: pueden estar mal.
    pub fn deducir(&self) -> Option<Deduccion> {
        if self.acabado() || self.inicio.is_none() {
            return None;
        }
        let alrededor = alrededores(self.nivel);
        let (mut abiertas, mut sabidas, mut seguras) = (Bits::default(), Bits::default(), Bits::default());
        let (mut dudosas, mut banderas) = (Bits::default(), Bits::default());
        for (i, c) in self.casillas.iter().enumerate() {
            if *c == Casilla::Abierta { &mut abiertas } else { &mut dudosas }.pon(i);
            if *c == Casilla::Bandera {
                banderas.pon(i);
            }
        }
        let numeros: Vec<u8> = (0..self.len()).map(|i| self.minas_cerca(i)).collect();
        let numero = |i: usize| numeros[i];
        let saber = |minas, dudosas| Saber {
            nivel: self.nivel,
            numero: &numero,
            alrededor: &alrededor,
            abiertas,
            minas,
            dudosas,
        };
        // Primero, de golpe, todo lo que ya está marcado y se ve a simple vista.
        loop {
            let antes = sabidas;
            for i in (0..self.len()).filter(|&i| abiertas.tiene(i)) {
                let Some((duda, faltan)) = saber(sabidas, dudosas).pista(i) else { continue };
                if faltan == duda.cuantos() && duda.menos(banderas).vacio() {
                    sabidas = sabidas.con(duda, |a, b| a | b);
                    dudosas = dudosas.menos(duda);
                }
            }
            if sabidas == antes {
                break;
            }
        }
        loop {
            let saber = saber(sabidas, dudosas);
            let mut d = saber.deducir()?;
            let hechas = d.casillas.clone();
            d.casillas.retain(|&i| !d.minas || self.casillas[i] != Casilla::Bandera);
            if !d.casillas.is_empty() {
                return Some(d);
            }
            hechas.iter().for_each(|&i| if d.minas { &mut sabidas } else { &mut seguras }.pon(i));
            dudosas = dudosas.menos(sabidas).menos(seguras);
        }
    }

    /// Una letra por casilla: `.` cerrada, `b` bandera, `d` duda y `a` abierta; en mayúscula o con `*` si hay mina.
    pub fn escrito(&self) -> String {
        let nivel = match self.nivel.puesto() {
            Some(n) => (n + 1).to_string(),
            None => {
                let (ancho, alto, minas) = self.nivel.medidas();
                format!("{ancho}x{alto}x{minas}{}", if self.a_ciegas { "?" } else { "" })
            }
        };
        let inicio = self.inicio.map_or("-".to_owned(), |i| i.to_string());
        let letra = |(c, mina): (&Casilla, &bool)| match (c, mina) {
            (Casilla::Cerrada, false) => '.',
            (Casilla::Cerrada, true) => '*',
            (Casilla::Bandera, false) => 'b',
            (Casilla::Bandera, true) => 'B',
            (Casilla::Duda, false) => 'd',
            (Casilla::Duda, true) => 'D',
            (Casilla::Abierta, false) => 'a',
            (Casilla::Abierta, true) => 'A',
        };
        let casillas: String = self.casillas.iter().zip(&self.minas).map(letra).collect();
        format!("{} {nivel} {inicio} {} {} {casillas}", self.numero, self.segundos, self.clics)
    }

    /// `None` si el texto no es de un tablero que se pueda seguir.
    pub fn leido(texto: &str) -> Option<Self> {
        let trozos: Vec<&str> = texto.split_whitespace().collect();
        let [numero, nivel, inicio, segundos, clics, casillas] = trozos[..] else { return None };
        let a_ciegas = nivel.ends_with('?');
        let nivel = match nivel.parse::<usize>() {
            Ok(n) => *Nivel::TODOS.get(n.checked_sub(1)?)?,
            Err(_) => {
                let medidas: Option<Vec<i32>> =
                    nivel.trim_end_matches('?').split('x').map(|n| n.parse().ok()).collect();
                let [ancho, alto, minas] = medidas?[..] else { return None };
                Nivel::a_medida(ancho, alto, minas)
            }
        };
        let mut campo = Campo::new(numero.parse().ok()?, nivel);
        campo.a_ciegas = a_ciegas;
        (campo.segundos, campo.clics) = (segundos.parse().ok()?, clics.parse().ok()?);
        if inicio != "-" {
            campo.inicio = Some(inicio.parse().ok().filter(|i| *i < campo.len())?);
        }
        if casillas.len() != campo.len() {
            return None;
        }
        for (i, c) in casillas.chars().enumerate() {
            (campo.casillas[i], campo.minas[i]) = match c {
                '.' => (Casilla::Cerrada, false),
                '*' => (Casilla::Cerrada, true),
                'b' => (Casilla::Bandera, false),
                'B' => (Casilla::Bandera, true),
                'd' => (Casilla::Duda, false),
                'D' => (Casilla::Duda, true),
                'a' => (Casilla::Abierta, false),
                _ => return None,
            };
        }
        let minas = campo.minas.iter().filter(|m| **m).count();
        // Con alguna bandera puesta antes del primer clic aún no hay minas ni nada abierto.
        let puestas = if campo.inicio.is_some() { nivel.medidas().2 } else { 0 };
        let abiertas = campo.casillas.contains(&Casilla::Abierta);
        (minas == puestas && abiertas == campo.inicio.is_some() && !campo.acabado()).then_some(campo)
    }
}
