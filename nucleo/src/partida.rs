//! Una partida de cualquiera de los juegos: la mesa, las jugadas, deshacerlas, los puntos, el reloj y guardarla.

use crate::baraja::{Carta, Palo};
use crate::{solitario, spider};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Puntos {
    /// Se gana por colocar y destapar; se pierde por tiempo y por repasar el mazo.
    Normal,
    /// Se pagan 52 por empezar y se cobran 5 por carta en las bases. Repasos contados.
    Vegas,
    Ninguno,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reglas {
    /// `robar` son las cartas que salen del mazo de cada vez: 1 o 3.
    Solitario { robar: u8, puntos: Puntos },
    /// Con 1, 2 o 4 palos. Cuantos más, más difícil.
    Spider { palos: u8 },
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Sitio {
    Descarte,
    Base(usize),
    Columna(usize),
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Jugada {
    /// Sacar del mazo o, si está vacío, darle la vuelta al descarte.
    Robar,
    Mover {
        de: Sitio,
        a: Sitio,
        cuantas: usize,
    },
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Columna {
    pub tapadas: Vec<Carta>,
    /// De la más enterrada a la que está encima.
    pub vistas: Vec<Carta>,
}

/// Dónde está cada carta. En todas las listas, la última es la de encima.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Mesa {
    pub mazo: Vec<Carta>,
    pub descarte: Vec<Carta>,
    pub bases: Vec<Vec<Carta>>,
    pub columnas: Vec<Columna>,
}

impl Mesa {
    pub(crate) fn vacia(bases: usize, columnas: usize) -> Self {
        Mesa { bases: vec![Vec::new(); bases], columnas: vec![Columna::default(); columnas], ..Mesa::default() }
    }

    /// Las `cuantas` de encima de un sitio, si se pueden coger juntas.
    fn coger(&self, de: Sitio, cuantas: usize) -> Option<&[Carta]> {
        let pila = match de {
            Sitio::Descarte if cuantas == 1 => &self.descarte,
            Sitio::Base(i) if cuantas == 1 => self.bases.get(i)?,
            Sitio::Columna(i) if cuantas >= 1 => &self.columnas.get(i)?.vistas,
            _ => return None,
        };
        pila.get(pila.len().checked_sub(cuantas)?..)
    }

    fn pila(&mut self, sitio: Sitio) -> &mut Vec<Carta> {
        match sitio {
            Sitio::Descarte => &mut self.descarte,
            Sitio::Base(i) => &mut self.bases[i],
            Sitio::Columna(i) => &mut self.columnas[i].vistas,
        }
    }

    pub fn ganada(&self) -> bool {
        self.bases.iter().all(|base| base.len() == 13)
    }

    pub fn tapadas(&self) -> usize {
        self.columnas.iter().map(|c| c.tapadas.len()).sum()
    }

    /// Todos los sitios de la mesa, de las columnas al descarte.
    pub fn sitios(&self) -> impl Iterator<Item = Sitio> {
        let columnas = (0..self.columnas.len()).map(Sitio::Columna);
        columnas.chain((0..self.bases.len()).map(Sitio::Base)).chain([Sitio::Descarte])
    }

    /// Le da la vuelta a la carta tapada que se haya quedado encima de cada columna. Devuelve cuántas.
    fn destapar(&mut self) -> usize {
        let mut vueltas = 0;
        for columna in self.columnas.iter_mut().filter(|c| c.vistas.is_empty()) {
            columna.vistas.extend(columna.tapadas.pop());
            vueltas += columna.vistas.len();
        }
        vueltas
    }
}

#[derive(Clone)]
struct Antes {
    jugada: Jugada,
    /// El segundo en el que se hizo.
    cuando: u32,
    mesa: Mesa,
    puntos: i32,
    repasos: u32,
}

/// Una partida en marcha.
#[derive(Clone)]
pub struct Partida {
    pub numero: u64,
    pub reglas: Reglas,
    mesa: Mesa,
    puntos: i32,
    /// Veces que se le ha dado la vuelta al descarte.
    repasos: u32,
    segundos: u32,
    antes: Vec<Antes>,
    /// Lo deshecho, para poder rehacerlo. La última es la próxima que se rehace.
    despues: Vec<Jugada>,
    /// Mientras se acaba sola no se quitan puntos: repasar el mazo ya no es culpa de nadie.
    pub acabando: bool,
}

impl Partida {
    pub fn new(numero: u64, reglas: Reglas) -> Self {
        let (mesa, puntos) = match reglas {
            Reglas::Solitario { robar, puntos } => {
                assert!(matches!(robar, 1 | 3), "solo se roba de 1 en 1 o de 3 en 3");
                (solitario::repartir(numero), if puntos == Puntos::Vegas { -52 } else { 0 })
            }
            Reglas::Spider { palos } => {
                assert!(matches!(palos, 1 | 2 | 4), "solo se juega con 1, 2 o 4 palos");
                (spider::repartir(numero, palos), 500)
            }
        };
        Partida {
            numero,
            reglas,
            mesa,
            puntos,
            repasos: 0,
            segundos: 0,
            antes: Vec::new(),
            despues: Vec::new(),
            acabando: false,
        }
    }

    pub fn mesa(&self) -> &Mesa {
        &self.mesa
    }

    pub fn puntos(&self) -> i32 {
        self.puntos
    }

    pub fn segundos(&self) -> u32 {
        self.segundos
    }

    pub fn ganada(&self) -> bool {
        self.mesa.ganada()
    }

    /// Cuántas jugadas se llevan hechas.
    pub fn jugadas(&self) -> usize {
        self.antes.len()
    }

    /// La mesa de hace unas cuantas jugadas.
    pub fn hace(&self, jugadas: usize) -> Option<&Mesa> {
        self.antes.len().checked_sub(jugadas).and_then(|i| self.antes.get(i)).map(|a| &a.mesa)
    }

    pub fn vale(&self, jugada: Jugada) -> bool {
        match jugada {
            Jugada::Robar => match self.reglas {
                Reglas::Spider { .. } => spider::se_puede_repartir(&self.mesa),
                Reglas::Solitario { .. } if !self.mesa.mazo.is_empty() => true,
                // En Vegas el mazo se pasa tantas veces como cartas se roban; en lo demás, sin límite.
                Reglas::Solitario { robar, puntos } => {
                    !self.mesa.descarte.is_empty() && (puntos != Puntos::Vegas || self.repasos + 1 < robar as u32)
                }
            },
            Jugada::Mover { de, a, cuantas } => {
                let admite = match self.reglas {
                    Reglas::Solitario { .. } => solitario::admite,
                    Reglas::Spider { .. } => spider::admite,
                };
                de != a && self.coger(de, cuantas).is_some_and(|cartas| admite(&self.mesa, a, cartas))
            }
        }
    }

    /// Las `cuantas` de encima de un sitio, si se pueden coger juntas.
    pub fn coger(&self, de: Sitio, cuantas: usize) -> Option<&[Carta]> {
        let cartas = self.mesa.coger(de, cuantas)?;
        match self.reglas {
            Reglas::Solitario { .. } => Some(cartas),
            // Lo que ya está en su base no vuelve a la mesa.
            Reglas::Spider { .. } => Some(cartas).filter(|c| matches!(de, Sitio::Columna(_)) && spider::seguidas(c)),
        }
    }

    /// Hace la jugada. Devuelve `false`, sin tocar nada, si no está permitida.
    pub fn jugar(&mut self, jugada: Jugada) -> bool {
        if self.ganada() || !self.vale(jugada) {
            return false;
        }
        // Si se rehace lo que se acababa de deshacer, lo demás sigue pudiéndose rehacer.
        if self.despues.pop() != Some(jugada) {
            self.despues.clear();
        }
        self.antes.push(Antes {
            jugada,
            cuando: self.segundos,
            mesa: self.mesa.clone(),
            puntos: self.puntos,
            repasos: self.repasos,
        });
        match jugada {
            Jugada::Robar => self.robar(),
            Jugada::Mover { de, a, cuantas } => self.mover(de, a, cuantas),
        }
        if self.ganada()
            && self.segundos >= 30
            && matches!(self.reglas, Reglas::Solitario { puntos: Puntos::Normal, .. })
        {
            self.puntos += (700_000 / self.segundos) as i32;
        }
        true
    }

    fn robar(&mut self) {
        match self.reglas {
            Reglas::Solitario { robar, .. } => {
                if solitario::robar(&mut self.mesa, robar) {
                    self.repasos += 1;
                    // Robando de una en una cuesta desde el primer repaso; de tres en tres hay tres gratis.
                    match robar {
                        1 => self.sumar(-100),
                        _ if self.repasos > 3 => self.sumar(-20),
                        _ => {}
                    }
                }
            }
            Reglas::Spider { .. } => {
                spider::robar(&mut self.mesa);
                self.tras_mover_en_spider();
            }
        }
    }

    fn mover(&mut self, de: Sitio, a: Sitio, cuantas: usize) {
        let origen = self.mesa.pila(de);
        let cartas = origen.split_off(origen.len() - cuantas);
        self.mesa.pila(a).extend(cartas);
        let Reglas::Solitario { puntos, .. } = self.reglas else { return self.tras_mover_en_spider() };

        let vegas = puntos == Puntos::Vegas;
        match (de, a) {
            (Sitio::Base(_), Sitio::Base(_)) => {}
            (_, Sitio::Base(_)) if vegas => self.puntos += 5,
            (Sitio::Base(_), _) if vegas => self.puntos -= 5,
            (_, Sitio::Base(_)) => self.sumar(10),
            (Sitio::Base(_), _) => self.sumar(-15),
            (Sitio::Descarte, _) => self.sumar(5),
            _ => {}
        }
        if self.mesa.destapar() > 0 {
            self.sumar(5);
        }
    }

    /// Cada jugada cuesta un punto y cada escalera completa da cien.
    fn tras_mover_en_spider(&mut self) {
        let hechas = spider::recoger(&mut self.mesa);
        self.mesa.destapar();
        self.sumar(hechas as i32 * 100 - 1);
    }

    /// En el Solitario, solo con la puntuación normal. Nunca se baja de cero.
    fn sumar(&mut self, puntos: i32) {
        let cuenta = !matches!(self.reglas, Reglas::Solitario { puntos: Puntos::Vegas | Puntos::Ninguno, .. });
        if cuenta && (puntos > 0 || !self.acabando) {
            self.puntos = (self.puntos + puntos).max(0);
        }
    }

    /// Pasa un segundo de juego. Quien dibuja decide cuándo corre el reloj.
    pub fn tic(&mut self) {
        if self.ganada() {
            return;
        }
        self.segundos += 1;
        if self.segundos.is_multiple_of(10) && matches!(self.reglas, Reglas::Solitario { .. }) {
            self.sumar(-2);
        }
    }

    pub fn se_puede_deshacer(&self) -> bool {
        !self.antes.is_empty() && !self.ganada()
    }

    /// Vuelve a la jugada anterior, puntos incluidos. El reloj no vuelve atrás.
    pub fn deshacer(&mut self) -> bool {
        if !self.se_puede_deshacer() {
            return false;
        }
        let Antes { jugada, mesa, puntos, repasos, .. } = self.antes.pop().expect("ya se ha mirado que hay");
        (self.mesa, self.puntos, self.repasos) = (mesa, puntos, repasos);
        self.despues.push(jugada);
        true
    }

    /// La jugada que se haría al rehacer.
    pub fn rehacer(&self) -> Option<Jugada> {
        self.despues.last().copied()
    }

    /// Para el doble clic: a qué base puede ir la carta de encima. En el Spider las escaleras se recogen solas.
    pub fn a_base(&self, de: Sitio) -> Option<Jugada> {
        if matches!(de, Sitio::Base(_)) {
            return None;
        }
        let bases = 0..self.mesa.bases.len();
        bases.map(|i| Jugada::Mover { de, a: Sitio::Base(i), cuantas: 1 }).find(|&j| self.vale(j))
    }

    /// Si al subir esa carta nunca se la va a echar de menos: no queda ninguna que pudiera apoyarse en ella.
    pub fn segura(&self, carta: Carta) -> bool {
        let sube = |rojo: bool| {
            let de = |palo: Palo| {
                self.mesa.bases.iter().find(|b| b.first().is_some_and(|c| c.palo() == palo)).map_or(0, Vec::len)
            };
            Palo::TODOS.into_iter().filter(|p| p.rojo() == rojo).map(de).min().unwrap_or(0) as u8
        };
        carta.valor() <= 2 || sube(!carta.roja()) + 1 >= carta.valor()
    }

    /// Con todo destapado solo queda subir cartas: las jugadas que la acaban, si subiendo y robando basta.
    pub fn completar(&self) -> Option<Vec<Jugada>> {
        if self.ganada() || self.mesa.tapadas() > 0 || matches!(self.reglas, Reglas::Spider { .. }) {
            return None;
        }
        let mut copia =
            Partida { mesa: self.mesa.clone(), repasos: self.repasos, ..Partida::new(self.numero, self.reglas) };
        copia.acabando = true;
        let mut jugadas = Vec::new();
        let mut sin_subir = 0;
        while !copia.ganada() {
            let subir = copia.mesa.sitios().find_map(|de| copia.a_base(de));
            // Dos vueltas enteras al mazo sin subir nada: así no se acaba.
            sin_subir = if subir.is_some() { 0 } else { sin_subir + 1 };
            let jugada = subir.unwrap_or(Jugada::Robar);
            if sin_subir > 54 || !copia.jugar(jugada) {
                return None;
            }
            jugadas.push(jugada);
        }
        Some(jugadas)
    }

    /// Lo justo para seguir otro día: las jugadas, cada una con el segundo y los puntos que había.
    pub fn escrita(&self) -> String {
        let sitio = |s: Sitio| match s {
            Sitio::Descarte => "D".to_owned(),
            Sitio::Base(i) => format!("B{i}"),
            Sitio::Columna(i) => format!("C{i}"),
        };
        let reglas = match self.reglas {
            Reglas::Solitario { robar, puntos: Puntos::Normal } => format!("{robar} normal"),
            Reglas::Solitario { robar, puntos: Puntos::Vegas } => format!("{robar} vegas"),
            Reglas::Solitario { robar, puntos: Puntos::Ninguno } => format!("{robar} ninguno"),
            Reglas::Spider { palos } => format!("spider {palos}"),
        };
        let mut texto = format!("{} {reglas} {} {}", self.numero, self.segundos, self.puntos);
        for Antes { jugada, cuando, puntos, .. } in &self.antes {
            texto += &match *jugada {
                Jugada::Robar => format!(" {cuando}/{puntos}:R"),
                Jugada::Mover { de, a, cuantas } => format!(" {cuando}/{puntos}:{}>{}>{cuantas}", sitio(de), sitio(a)),
            };
        }
        texto
    }

    /// Rehace la partida jugada a jugada. `None` si el texto no es de una partida que se pueda jugar.
    pub fn leida(texto: &str) -> Option<Self> {
        let sitio = |s: &str| match s.split_at_checked(1)? {
            ("D", "") => Some(Sitio::Descarte),
            ("B", i) => i.parse().ok().map(Sitio::Base),
            ("C", i) => i.parse().ok().map(Sitio::Columna),
            _ => None,
        };
        let mut trozos = texto.split_whitespace();
        let numero = trozos.next()?.parse().ok()?;
        let reglas = match (trozos.next()?, trozos.next()?) {
            ("spider", palos) => Reglas::Spider { palos: palos.parse().ok().filter(|p| matches!(p, 1 | 2 | 4))? },
            (robar, puntos) => {
                let puntos = match puntos {
                    "normal" => Puntos::Normal,
                    "vegas" => Puntos::Vegas,
                    "ninguno" => Puntos::Ninguno,
                    _ => return None,
                };
                Reglas::Solitario { robar: robar.parse().ok().filter(|r| matches!(r, 1 | 3))?, puntos }
            }
        };
        let segundos: u32 = trozos.next()?.parse().ok()?;
        let marcador = trozos.next()?.parse().ok()?;
        let mut partida = Partida::new(numero, reglas);
        for trozo in trozos {
            let (cuando, jugada) = trozo.split_once(':')?;
            let (cuando, puntos) = cuando.split_once('/')?;
            let jugada = match jugada.split('>').collect::<Vec<_>>()[..] {
                ["R"] => Jugada::Robar,
                [de, a, cuantas] => Jugada::Mover { de: sitio(de)?, a: sitio(a)?, cuantas: cuantas.parse().ok()? },
                _ => return None,
            };
            (partida.segundos, partida.puntos) = (cuando.parse().ok()?, puntos.parse().ok()?);
            if partida.segundos > segundos || !partida.jugar(jugada) {
                return None;
            }
        }
        (partida.segundos, partida.puntos) = (segundos, marcador);
        Some(partida)
    }
}
