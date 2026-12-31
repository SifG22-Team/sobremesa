//! El Solitario de siempre (Klondike): siete columnas, mazo, descarte y cuatro bases.

use crate::baraja::{mezclar, Carta, Palo};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Puntos {
    /// Se gana por colocar y destapar; se pierde por tiempo y por repasar el mazo.
    Normal,
    /// Se pagan 52 por empezar y se cobran 5 por carta en las bases. Repasos contados.
    Vegas,
    Ninguno,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Reglas {
    /// Cartas que salen del mazo de cada vez: 1 o 3.
    pub robar: u8,
    pub puntos: Puntos,
}

impl Default for Reglas {
    fn default() -> Self {
        Reglas { robar: 1, puntos: Puntos::Normal }
    }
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
    pub bases: [Vec<Carta>; 4],
    pub columnas: [Columna; 7],
}

impl Mesa {
    fn repartir(partida: u64) -> Self {
        let mut mazo = mezclar(partida);
        let mut mesa = Mesa::default();
        for fila in 0..7 {
            for i in fila..7 {
                let carta = mazo.pop().expect("sobran cartas para repartir");
                let columna = &mut mesa.columnas[i];
                if i == fila { &mut columna.vistas } else { &mut columna.tapadas }.push(carta);
            }
        }
        mesa.mazo = mazo;
        mesa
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

    fn admite(&self, a: Sitio, cartas: &[Carta]) -> bool {
        let primera = cartas[0];
        match a {
            Sitio::Descarte => false,
            Sitio::Base(i) => {
                cartas.len() == 1
                    && self.bases.get(i).is_some_and(|base| match base.last() {
                        Some(arriba) => primera.palo() == arriba.palo() && primera.valor() == arriba.valor() + 1,
                        None => primera.valor() == 1,
                    })
            }
            Sitio::Columna(i) => self.columnas.get(i).is_some_and(|columna| match columna.vistas.last() {
                Some(arriba) => primera.apoya_en(*arriba),
                None => primera.valor() == 13,
            }),
        }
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
        assert!(matches!(reglas.robar, 1 | 3), "solo se roba de 1 en 1 o de 3 en 3");
        let puntos = if reglas.puntos == Puntos::Vegas { -52 } else { 0 };
        Partida {
            numero,
            reglas,
            mesa: Mesa::repartir(numero),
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
            Jugada::Robar if !self.mesa.mazo.is_empty() => true,
            Jugada::Robar => !self.mesa.descarte.is_empty() && self.quedan_repasos(),
            Jugada::Mover { de, a, cuantas } => {
                de != a && self.mesa.coger(de, cuantas).is_some_and(|cartas| self.mesa.admite(a, cartas))
            }
        }
    }

    /// En Vegas el mazo se pasa tantas veces como cartas se roban; en lo demás, sin límite.
    fn quedan_repasos(&self) -> bool {
        self.reglas.puntos != Puntos::Vegas || self.repasos + 1 < self.reglas.robar as u32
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
        if self.ganada() && self.reglas.puntos == Puntos::Normal && self.segundos >= 30 {
            self.puntos += (700_000 / self.segundos) as i32;
        }
        true
    }

    fn robar(&mut self) {
        let Mesa { mazo, descarte, .. } = &mut self.mesa;
        if mazo.is_empty() {
            mazo.extend(descarte.drain(..).rev());
            self.repasos += 1;
            // Robando de una en una cuesta desde el primer repaso; de tres en tres hay tres gratis.
            match self.reglas.robar {
                1 => self.sumar(-100),
                _ if self.repasos > 3 => self.sumar(-20),
                _ => {}
            }
        } else {
            let quedan = mazo.len().saturating_sub(self.reglas.robar as usize);
            descarte.extend(mazo.drain(quedan..).rev());
        }
    }

    fn mover(&mut self, de: Sitio, a: Sitio, cuantas: usize) {
        let origen = self.mesa.pila(de);
        let cartas = origen.split_off(origen.len() - cuantas);
        self.mesa.pila(a).extend(cartas);

        let vegas = self.reglas.puntos == Puntos::Vegas;
        match (de, a) {
            (Sitio::Base(_), Sitio::Base(_)) => {}
            (_, Sitio::Base(_)) if vegas => self.puntos += 5,
            (Sitio::Base(_), _) if vegas => self.puntos -= 5,
            (_, Sitio::Base(_)) => self.sumar(10),
            (Sitio::Base(_), _) => self.sumar(-15),
            (Sitio::Descarte, _) => self.sumar(5),
            _ => {}
        }
        if let Sitio::Columna(i) = de {
            let columna = &mut self.mesa.columnas[i];
            if columna.vistas.is_empty() {
                if let Some(carta) = columna.tapadas.pop() {
                    columna.vistas.push(carta);
                    self.sumar(5);
                }
            }
        }
    }

    /// Solo en la puntuación normal, que nunca baja de cero.
    fn sumar(&mut self, puntos: i32) {
        if self.reglas.puntos == Puntos::Normal && (puntos > 0 || !self.acabando) {
            self.puntos = (self.puntos + puntos).max(0);
        }
    }

    /// Pasa un segundo de juego. Quien dibuja decide cuándo corre el reloj.
    pub fn tic(&mut self) {
        if self.ganada() {
            return;
        }
        self.segundos += 1;
        if self.segundos.is_multiple_of(10) {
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

    /// Para el doble clic: a qué base puede ir la carta de encima.
    pub fn a_base(&self, de: Sitio) -> Option<Jugada> {
        if matches!(de, Sitio::Base(_)) {
            return None;
        }
        (0..4).map(|i| Jugada::Mover { de, a: Sitio::Base(i), cuantas: 1 }).find(|&j| self.vale(j))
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
        if self.ganada() || self.mesa.tapadas() > 0 {
            return None;
        }
        let mut copia =
            Partida { mesa: self.mesa.clone(), repasos: self.repasos, ..Partida::new(self.numero, self.reglas) };
        copia.acabando = true;
        let mut jugadas = Vec::new();
        let mut sin_subir = 0;
        while !copia.ganada() {
            let subir = (0..7).map(Sitio::Columna).chain([Sitio::Descarte]).find_map(|de| copia.a_base(de));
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
        let puntos = match self.reglas.puntos {
            Puntos::Normal => "normal",
            Puntos::Vegas => "vegas",
            Puntos::Ninguno => "ninguno",
        };
        let mut texto = format!("{} {} {puntos} {} {}", self.numero, self.reglas.robar, self.segundos, self.puntos);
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
            ("B", i) => i.parse().ok().filter(|i| *i < 4).map(Sitio::Base),
            ("C", i) => i.parse().ok().filter(|i| *i < 7).map(Sitio::Columna),
            _ => None,
        };
        let mut trozos = texto.split_whitespace();
        let numero = trozos.next()?.parse().ok()?;
        let robar = trozos.next()?.parse().ok().filter(|r| matches!(r, 1 | 3))?;
        let puntos = match trozos.next()? {
            "normal" => Puntos::Normal,
            "vegas" => Puntos::Vegas,
            "ninguno" => Puntos::Ninguno,
            _ => return None,
        };
        let segundos: u32 = trozos.next()?.parse().ok()?;
        let marcador = trozos.next()?.parse().ok()?;
        let mut partida = Partida::new(numero, Reglas { robar, puntos });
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
