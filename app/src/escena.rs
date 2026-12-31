//! La partida en pantalla: dónde va cada carta, cómo se mueve y qué hace el ratón. No sabe nada de la tarjeta gráfica.

use crate::ajustes::{Ajustes, Interruptor};
use crate::arte::{Baraja, Letras, Mesa};
use crate::fiesta::Chispa;
use crate::interfaz::{Capa, Panel};
use crate::juego::{modo, Juego, Medidas};
use crate::marcas::{self, Marca, Marcas, Mes};
use crate::marco::Boton;
use crate::memoria::{claves, Carpeta};
use crate::pistas::Pista;
use crate::vigia::Pregunta;
use nucleo::baraja::{Azar, Carta};
use nucleo::partida::{Jugada, Partida, Puntos, Reglas, Sitio};
use nucleo::salida::{buscar, con_salida, Empeno, Salida};
use std::collections::VecDeque;
use std::rc::Rc;

/// Lo que ocupa la barra de abajo y lo más bajo que puede ser la mesa, en centésimas de su ancho.
const PIE: f32 = 7.0;
const ALTO_MESA: f32 = 68.0;
/// La barra de arriba, en puntos sin escalar. En el Mac es más baja, para que sus tres botones queden a media altura.
pub(crate) const CIMA: f32 = 40.0;
const CIMA_DE_MAC: f32 = 30.0;

/// Un bit por carta.
type Bits = u128;

fn bit(c: &Carta) -> Bits {
    1 << c.indice()
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Orden {
    /// Se come el clic sin hacer nada: el fondo de un panel.
    Nada,
    Cerrar,
    Menu(usize),
    Panel(Panel),
    /// Pasar a otro juego. El que se deja espera como está.
    Juego(Juego),
    Nueva,
    Repetir,
    Dia(i32),
    Mes(i32),
    /// Jugar el número que se ha escrito.
    Numero,
    Deshacer,
    Rehacer,
    /// Deshacer unas cuantas de golpe.
    Volver(usize),
    Pista,
    /// Hacer la jugada de la pista.
    Hazla,
    Completar,
    Resolver,
    Parar,
    Robar(u8),
    Puntos(Puntos),
    Palos(u8),
    Baraja(Baraja),
    Mesa(Mesa),
    Interruptor(Interruptor),
    Mazo,
    Todo,
    BorrarMarcas,
    Pantalla,
    /// Poner la versión nueva y volver a abrirse.
    Actualizar,
    BuscarNueva,
    Salir,
}

/// Lo que la escena le pide a la ventana.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pedido {
    Pantalla,
    Actualizar,
    BuscarNueva,
    Salir,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sonido {
    Carta,
    Roce,
    Reparto,
    Vuelta,
    Fallo,
    Bote,
    /// Una carta llega a su base. La nota sube con su valor.
    Base(u8),
    /// Un palo entero.
    Palo,
    Victoria,
    Pista,
    Clic,
}

/// Cómo se ve una carta ahora mismo, que no siempre es donde dicen las reglas.
#[derive(Clone, Copy, Default)]
pub(crate) struct Ficha {
    /// Qué dibujo lleva.
    pub dibujo: usize,
    pub x: f32,
    pub y: f32,
    vx: f32,
    vy: f32,
    /// Adónde va, y adónde iba antes de la última jugada.
    pub a: (f32, f32),
    pub antes: (f32, f32),
    pub boca_arriba: bool,
    /// 0 de espaldas, 1 de cara.
    pub cara: f32,
    /// Segundos que faltan para que empiece a moverse.
    pub espera: f32,
    /// Un sitio por el que pasa antes de ir a `a`, y los segundos que sigue ahí.
    pub parada: Option<((f32, f32), f32)>,
    pub vuela: bool,
    /// Lo despegada que está de la mesa.
    pub alza: f32,
    pub giro: f32,
    /// Orden de abajo arriba, y el que tenía donde está mientras espera para salir.
    pub orden: usize,
    pub orden_antes: usize,
    /// En la fiesta del final: cuándo sale y qué carta tiene encima.
    pub turno: f32,
    pub encima: Option<usize>,
    pub realce: f32,
    /// Segundos que le quedan de decir que no.
    pub tiembla: f32,
    /// Lo que suena cuando llegue.
    suena: Option<Sonido>,
}

pub(crate) struct Arrastre {
    de: Sitio,
    pub cartas: Vec<Carta>,
    agarre: (f32, f32),
    desde: (f32, f32),
    pub movido: bool,
}

/// Un letrero que aparece un momento encima de la barra, a veces con un botón.
pub(crate) struct Aviso {
    pub texto: String,
    pub boton: Option<(&'static str, Orden)>,
    pub queda: f32,
    pub lleva: f32,
}

/// Las jugadas que se van haciendo solas.
struct Piloto {
    jugadas: VecDeque<Jugada>,
    /// Si solo está subiendo lo que ya estaba hecho, o si está jugando por el jugador.
    remata: bool,
    van: u32,
}

/// Lo que se cuenta al ganar.
pub(crate) struct Resumen {
    pub titulo: &'static str,
    pub lineas: Vec<String>,
}

pub struct Escena {
    pub partida: Partida,
    pub ajustes: Ajustes,
    pub(crate) marcas: Marcas,
    carpeta: Carpeta,
    pub(crate) letras: Rc<Letras>,
    /// Una por carta, según su índice.
    pub(crate) fichas: Vec<Ficha>,
    pub(crate) m: Medidas,
    pub(crate) tam: (f32, f32),
    /// Puntos de pantalla por centésima de mesa.
    pub(crate) u: f32,
    pub(crate) escala: f32,
    origen: f32,
    /// Alto de la barra de arriba, ya en puntos de pantalla.
    pub(crate) cima: f32,
    pub(crate) raton: (f32, f32),
    pub luz: (f32, f32),
    pub avance: f32,
    /// Lo que tiene que sonar ahora, con su lado: -1 izquierda, 1 derecha.
    pub sonidos: Vec<(Sonido, f32)>,
    pub pedidos: Vec<Pedido>,
    pub(crate) arrastre: Option<Arrastre>,
    clic: Option<(f64, (f32, f32), Sitio)>,
    ahora: f64,
    reloj: f32,
    empezada: bool,
    pub atendida: bool,
    /// Segundos desde la última jugada sin guardar.
    sin_guardar: Option<f32>,

    /// Lo que se sabe de cada mesa desde el reparto hasta ahora: si se puede ganar, y cómo.
    pub(crate) camino: Vec<Option<Salida>>,
    turno: u64,
    pendiente: bool,
    /// La mesa anterior que falta por mirar para saber hasta dónde hay que volver.
    atras: Option<usize>,

    pub(crate) aviso: Option<Aviso>,
    por_confirmar: Option<Orden>,
    pub(crate) pista: Option<Pista>,
    /// Segundos sin tocar nada, y lo que queda del destello que anima a seguir.
    quieto: f32,
    pub(crate) guino: f32,
    pub(crate) pistas: u32,
    /// Las jugadas que la acaban sola, cuando ya está todo a la vista.
    pub(crate) lista: Option<Vec<Jugada>>,
    ofrecida: bool,
    /// Ya se ha contado por qué no se puede coger una carta.
    explicado: bool,
    /// Los juegos que tienen una partida esperando.
    pub(crate) esperan: Vec<Juego>,
    piloto: Option<Piloto>,
    /// Se ha pedido que la acabe sola y aún se está mirando cómo.
    piloto_espera: bool,
    /// La ha acabado el ordenador: no cuenta.
    pub(crate) ayudada: bool,
    pub(crate) dia: Option<i32>,
    remate: f32,
    /// Tras deshacer no se vuelve a subir nada solo hasta que se juegue otra vez.
    sube_quieto: bool,

    pub(crate) fiesta: Option<f32>,
    pub(crate) cual_fiesta: u8,
    pub(crate) resumen: Option<Resumen>,
    pub(crate) chispas: Vec<Chispa>,
    pub(crate) azar: Azar,

    pub(crate) capa: Option<Capa>,
    pub(crate) capa_abierta: bool,
    pub(crate) apertura: f32,
    /// La línea del menú elegida con el teclado.
    pub(crate) foco: Option<usize>,
    pub(crate) mes: Mes,
    pub(crate) numero: String,

    /// Si los botones de minimizar, maximizar y cerrar los pinta el juego.
    pub ventana_propia: bool,
    pub sobre_boton: Option<Boton>,
    pub maximizada: bool,
    /// En el Mac, los tres botones del sistema van encima de la barra, a la izquierda.
    pub semaforo: bool,

    /// La versión nueva que ya está descargada y lista para ponerse.
    pub nueva: Option<String>,
    /// Si esta copia puede cambiarse por otra.
    pub actualizable: bool,
    /// La puso el sistema con un paquete, así que hace falta la contraseña para cambiarla.
    pub con_paquete: bool,
}

fn acerca(actual: f32, meta: f32, ritmo: f32, dt: f32) -> f32 {
    meta + (actual - meta) * (-ritmo * dt).exp()
}

impl Escena {
    /// Sigue la partida que se dejó a medias o, si no la hay, reparte la primera con salida desde `semilla`.
    pub fn new(ajustes: Ajustes, letras: Rc<Letras>, carpeta: Carpeta, semilla: u64) -> Self {
        let mut escena = Escena {
            partida: Partida::new(0, ajustes.reglas()),
            m: ajustes.juego.medidas(),
            ajustes,
            marcas: Marcas::leer(&carpeta),
            letras,
            fichas: Vec::new(),
            tam: (1180.0, 840.0),
            u: 11.8,
            escala: 1.0,
            origen: 0.0,
            cima: CIMA,
            raton: (-1.0, -1.0),
            luz: (0.0, 0.0),
            avance: 0.0,
            sonidos: Vec::new(),
            pedidos: Vec::new(),
            arrastre: None,
            clic: None,
            ahora: 0.0,
            reloj: 0.0,
            empezada: false,
            atendida: true,
            sin_guardar: None,
            camino: vec![None],
            turno: 0,
            pendiente: false,
            atras: None,
            aviso: None,
            por_confirmar: None,
            pista: None,
            quieto: 0.0,
            guino: 0.0,
            pistas: 0,
            lista: None,
            ofrecida: false,
            explicado: false,
            esperan: Vec::new(),
            piloto: None,
            piloto_espera: false,
            ayudada: false,
            dia: None,
            remate: 0.0,
            sube_quieto: false,
            fiesta: None,
            cual_fiesta: 0,
            resumen: None,
            chispas: Vec::new(),
            azar: Azar::new(semilla ^ 0x5159),
            capa: None,
            capa_abierta: false,
            apertura: 0.0,
            foco: None,
            mes: Mes::de(marcas::hoy()),
            numero: String::new(),
            ventana_propia: false,
            sobre_boton: None,
            maximizada: false,
            semaforo: false,
            nueva: None,
            actualizable: false,
            con_paquete: false,
            carpeta,
        };
        escena.hacer_fichas();
        escena.medir(1180.0, 840.0, 1.0);
        escena.luz = (escena.tam.0 * 0.30, escena.tam.1 * 0.08);
        if !escena.seguir() {
            escena.repartir(semilla);
        }
        if std::mem::take(&mut escena.ajustes.estrena) {
            escena.guardar_ajustes();
            let probar = Orden::Juego(Juego::Spider);
            escena.avisar_con("Nuevo: ahora también puedes jugar al Spider".into(), "Probarlo", probar, 14.0);
        }
        escena
    }

    pub(crate) fn juego(&self) -> Juego {
        Juego::de(self.partida.reglas)
    }

    /// Lo que se sabe de la mesa de ahora.
    pub(crate) fn salida(&self) -> Option<&Salida> {
        self.camino.last()?.as_ref()
    }

    /// Una ficha por carta, todavía sin sitio.
    fn hacer_fichas(&mut self) {
        let mesa = self.partida.mesa();
        let columnas = mesa.columnas.iter().flat_map(|c| c.tapadas.iter().chain(&c.vistas));
        let cartas: Vec<Carta> = mesa
            .mazo
            .iter()
            .chain(&mesa.descarte)
            .chain(mesa.bases.iter().flatten())
            .chain(columnas)
            .copied()
            .collect();
        self.fichas = vec![Ficha::default(); cartas.len()];
        for c in cartas {
            self.fichas[c.indice()].dibujo = c.cara();
        }
    }

    /// Pasa a otro juego: sigue su partida a medias o reparte una.
    fn cambiar(&mut self, juego: Juego) {
        self.guardar();
        self.ajustes.juego = juego;
        self.guardar_ajustes();
        if !self.seguir() {
            self.empezada = false;
            let desde = self.otro_numero();
            self.repartir(desde);
        }
    }

    fn otro_numero(&mut self) -> u64 {
        self.azar.siguiente() % 1_000_000_000
    }

    /// Reparte la primera partida con salida desde ese número.
    pub fn repartir(&mut self, desde: u64) {
        let reglas = self.ajustes.reglas();
        let (numero, jugadas) = con_salida(desde, reglas);
        self.empezar(numero, reglas, Some(Salida::Si(jugadas)), None);
    }

    fn empezar(&mut self, numero: u64, reglas: Reglas, salida: Option<Salida>, dia: Option<i32>) {
        if self.a_medias() {
            self.marcas.pierde(modo(self.partida.reglas));
            self.marcas.guardar(&self.carpeta);
        }
        self.partida = Partida::new(numero, reglas);
        self.carpeta.borrar(self.juego().archivo());
        self.pendiente = salida.is_none();
        self.camino = vec![salida];
        (self.dia, self.sin_guardar) = (dia, None);
        (self.empezada, self.ayudada, self.pistas) = (false, false, 0);
        self.de_cero();
    }

    /// Lo que se olvida al cambiar de partida, sea nueva o la de ayer.
    fn de_cero(&mut self) {
        self.turno += 1;
        (self.arrastre, self.clic, self.pista, self.aviso, self.por_confirmar) = (None, None, None, None, None);
        (self.fiesta, self.resumen, self.piloto, self.lista, self.atras) = (None, None, None, None, None);
        (self.piloto_espera, self.ofrecida, self.sube_quieto) = (false, false, false);
        (self.reloj, self.quieto, self.guino, self.remate) = (0.0, 0.0, 0.0, 0.0);
        self.chispas.clear();
        self.hacer_fichas();
        self.m = self.juego().medidas();
        self.entrada();
    }

    /// Las cartas salen del mazo una detrás de otra hasta su sitio.
    pub fn entrada(&mut self) {
        let mazo = self.sitio_mazo(self.partida.mesa().mazo.len().saturating_sub(1));
        for f in &mut self.fichas {
            *f = Ficha { dibujo: f.dibujo, x: mazo.0, y: mazo.1, a: mazo, ..Ficha::default() };
        }
        self.recolocar();
        let mesa = self.partida.mesa();
        // Las que se quedan en el mazo ya están en su sitio.
        for c in &mesa.mazo {
            let f = &mut self.fichas[c.indice()];
            ((f.x, f.y), f.vuela) = (f.a, false);
        }
        let puestas = mesa.bases.iter().flatten().chain(&mesa.descarte);
        let turnos: Vec<usize> = if self.partida.jugadas() == 0 {
            // Fila a fila, como se reparte.
            let de = |fila: usize, i: usize| mesa.columnas[i].tapadas.iter().chain(&mesa.columnas[i].vistas).nth(fila);
            let columnas = mesa.columnas.len();
            (0..7).flat_map(|fila| (0..columnas).filter_map(move |i| de(fila, i))).map(|c| c.indice()).collect()
        } else {
            puestas
                .chain(mesa.columnas.iter().flat_map(|c| c.tapadas.iter().chain(&c.vistas)))
                .map(|c| c.indice())
                .collect()
        };
        let paso = 1.26 / turnos.len().max(28) as f32;
        for (turno, i) in turnos.into_iter().enumerate() {
            let f = &mut self.fichas[i];
            f.vuela = true;
            f.espera = 0.12 + turno as f32 * paso;
            f.suena = (paso > 0.04 || turno % 2 == 0).then_some(Sonido::Reparto);
        }
        self.fichas.iter_mut().for_each(|f| f.orden_antes = f.orden);
    }

    /// Recupera la partida guardada del juego elegido. Devuelve si la había.
    fn seguir(&mut self) -> bool {
        let texto = self.carpeta.leer(self.ajustes.juego.archivo());
        let de = |clave: &str| claves(&texto).find(|(c, _)| *c == clave).map(|(_, v)| v);
        let Some(partida) = de("partida").and_then(Partida::leida) else { return false };
        if partida.jugadas() == 0 || partida.ganada() || Juego::de(partida.reglas) != self.ajustes.juego {
            return false;
        }
        self.partida = partida;
        self.camino = vec![None; self.partida.jugadas() + 1];
        (self.pendiente, self.empezada) = (true, true);
        self.dia = de("día").and_then(|d| d.parse().ok());
        self.pistas = de("pistas").and_then(|n| n.parse().ok()).unwrap_or(0);
        self.ayudada = de("ayudada") == Some("sí");
        self.de_cero();
        self.lista = self.como_acabarla();
        self.avisar("Seguimos donde lo dejaste");
        true
    }

    /// Apunta la partida para poder seguirla otro día.
    pub fn guardar(&mut self) {
        self.sin_guardar = None;
        if !self.empezada || self.partida.ganada() {
            return self.carpeta.borrar(self.juego().archivo());
        }
        let mut texto = format!("partida = {}\npistas = {}\n", self.partida.escrita(), self.pistas);
        if let Some(dia) = self.dia {
            texto += &format!("día = {dia}\n");
        }
        if self.ayudada {
            texto += "ayudada = sí\n";
        }
        self.carpeta.escribir(self.juego().archivo(), &texto);
    }

    pub fn guardar_ajustes(&self) {
        self.ajustes.guardar(&self.carpeta);
    }

    /// Una partida que se perdería al empezar otra.
    fn a_medias(&self) -> bool {
        self.empezada && !self.partida.ganada() && !self.ayudada
    }

    /// Lo coloca todo de golpe, sin animación.
    pub fn asentar(&mut self) {
        for f in &mut self.fichas {
            (f.x, f.y) = f.a;
            (f.vx, f.vy, f.espera, f.alza, f.giro, f.vuela) = (0.0, 0.0, 0.0, 0.0, 0.0, false);
            f.cara = f.boca_arriba as u8 as f32;
            (f.suena, f.parada) = (None, None);
        }
        self.avance = self.meta_avance();
    }

    pub fn medir(&mut self, w: f32, h: f32, escala: f32) {
        (self.tam, self.escala) = ((w, h), escala);
        self.cima = (if self.semaforo { CIMA_DE_MAC } else { CIMA } * escala).round();
        self.u = (w / 100.0).min((h - self.cima) / ALTO_MESA);
        self.origen = (w - 100.0 * self.u) / 2.0;
        self.recolocar();
        self.asentar();
    }

    pub fn ancho_carta(&self) -> f32 {
        (self.m.ancho * self.u).round()
    }

    pub(crate) fn columna_x(&self, i: usize) -> f32 {
        self.origen + (self.m.margen() + self.m.paso * i as f32) * self.u
    }

    /// El sitio de la carta `i` del mazo. En el Spider está separado por repartos.
    pub(crate) fn sitio_mazo(&self, i: usize) -> (f32, f32) {
        let (x, y) = (self.columna_x(0), self.cima + self.m.fila_1 * self.u);
        let (monton, i) = if self.juego() == Juego::Spider { (i.min(49) / 10, i % 10) } else { (0, i) };
        let grosor = (i / 8) as f32 * 0.25 * self.u;
        (x + grosor + monton as f32 * self.m.abanico * self.u, y - grosor)
    }

    /// Si ahí se pulsa el mazo, tenga cartas o no.
    fn en_mazo(&self, p: (f32, f32)) -> bool {
        match self.juego() {
            Juego::Solitario => self.dentro(p, self.sitio_mazo(0)),
            Juego::Spider => {
                (0..self.partida.mesa().mazo.len()).step_by(10).any(|i| self.dentro(p, self.sitio_mazo(i)))
            }
        }
    }

    pub(crate) fn sitio_hueco(&self, sitio: Sitio) -> (f32, f32) {
        let arriba = self.cima + self.m.fila_1 * self.u;
        match sitio {
            Sitio::Descarte => (self.columna_x(1), arriba),
            Sitio::Base(i) => (self.columna_x(self.m.bases + i), arriba),
            Sitio::Columna(i) => (self.columna_x(i), self.cima + self.m.fila_2 * self.u),
        }
    }

    /// Dónde caería una carta que se dejase ahora en ese sitio.
    pub(crate) fn sitio_libre(&self, sitio: Sitio) -> (f32, f32) {
        let hueco = self.sitio_hueco(sitio);
        match sitio {
            Sitio::Columna(i) => match self.partida.mesa().columnas[i].vistas.last() {
                Some(c) => (hueco.0, self.fichas[c.indice()].a.1 + self.m.vista * self.u),
                None => hueco,
            },
            _ => hueco,
        }
    }

    /// Manda cada carta a donde dicen las reglas.
    fn recolocar(&mut self) {
        let mut destinos: Vec<(Carta, (f32, f32), bool)> = Vec::with_capacity(self.fichas.len());
        let (mesa, m) = (self.partida.mesa(), self.m);
        for (i, &c) in mesa.mazo.iter().enumerate() {
            destinos.push((c, self.sitio_mazo(i), false));
        }
        let n = mesa.descarte.len();
        for (i, &c) in mesa.descarte.iter().enumerate() {
            let (x, y) = self.sitio_hueco(Sitio::Descarte);
            let abierta = (i + 3).saturating_sub(n.max(3)) as f32;
            destinos.push((c, (x + abierta * m.abanico * self.u, y), true));
        }
        for (b, base) in mesa.bases.iter().enumerate() {
            for &c in base {
                destinos.push((c, self.sitio_hueco(Sitio::Base(b)), true));
            }
        }
        for (i, columna) in mesa.columnas.iter().enumerate() {
            // Si la columna no cabe, se aprietan primero las tapadas y luego las vistas.
            let (x, y) = self.sitio_hueco(Sitio::Columna(i));
            let cabe = ((self.tam.1 - self.cima) / self.u - m.fila_2 - m.alto - PIE).max(1.0);
            let (t, v) = (columna.tapadas.len() as f32, columna.vistas.len().saturating_sub(1) as f32);
            let tapada = if t * m.tapada + v * m.vista > cabe { m.tapada * 0.45 } else { m.tapada };
            let vista = if v > 0.0 { m.vista.min((cabe - t * tapada) / v) } else { m.vista };
            for (k, &c) in columna.tapadas.iter().enumerate() {
                destinos.push((c, (x, y + k as f32 * tapada * self.u), false));
            }
            for (k, &c) in columna.vistas.iter().enumerate() {
                destinos.push((c, (x, y + (t * tapada + k as f32 * vista) * self.u), true));
            }
        }
        for (orden, (c, a, boca_arriba)) in destinos.into_iter().enumerate() {
            let f = &mut self.fichas[c.indice()];
            if (f.a.0 - a.0).abs() + (f.a.1 - a.1).abs() > 1.0 || f.boca_arriba != boca_arriba {
                f.vuela = true;
            }
            (f.antes, f.a, f.boca_arriba, f.orden_antes, f.orden) = (f.a, a, boca_arriba, f.orden, orden);
        }
    }

    fn meta_avance(&self) -> f32 {
        self.partida.mesa().bases.iter().map(Vec::len).sum::<usize>() as f32 / self.fichas.len() as f32
    }

    /// Pasa el tiempo. Devuelve si algo se sigue moviendo.
    pub fn avanza(&mut self, dt: f32) -> bool {
        self.ahora += dt as f64;
        if self.corre_el_reloj() && dt < 5.0 {
            self.reloj += dt;
            while self.reloj >= 1.0 {
                self.reloj -= 1.0;
                self.partida.tic();
            }
            self.quieto += dt;
            if self.quieto > 25.0 && self.ajustes.esta(Interruptor::Guinos) && self.arrastre.is_none() {
                (self.quieto, self.guino) = (0.0, 1.5);
            }
        }
        if let Some(t) = &mut self.sin_guardar {
            *t += dt;
            if *t > 3.0 {
                self.guardar();
            }
        }
        for resto in [&mut self.remate, &mut self.guino] {
            *resto = (*resto - dt).max(0.0);
        }
        if let Some(a) = &mut self.aviso {
            (a.queda, a.lleva) = (a.queda - dt, a.lleva + dt);
            if a.queda <= 0.0 {
                (self.aviso, self.por_confirmar) = (None, None);
            }
        }
        if let Some(p) = &mut self.pista {
            p.t += dt;
            if p.t > Pista::DURA {
                self.pista = None;
            }
        }

        let dt = dt.min(1.0 / 30.0);
        let mut movido = false;
        if self.raton.0 >= 0.0 {
            let antes = self.luz;
            self.luz = (acerca(self.luz.0, self.raton.0, 9.0, dt), acerca(self.luz.1, self.raton.1, 9.0, dt));
            movido |= (self.luz.0 - antes.0).abs() + (self.luz.1 - antes.1).abs() > 0.05;
        }
        let meta = self.meta_avance();
        if (self.avance - meta).abs() > 0.001 {
            self.avance = acerca(self.avance, meta, 2.0, dt);
            movido = true;
        }
        let meta = f32::from(self.capa_abierta);
        if self.apertura != meta {
            self.apertura += (meta - self.apertura).clamp(-dt / 0.10, dt / 0.15);
            if self.apertura <= 0.0 && !self.capa_abierta {
                self.capa = None;
            }
            movido = true;
        }
        let cartas = self.mover_fichas(dt);
        movido |= self.mover_chispas(dt) | cartas;
        if self.fiesta.is_some() {
            movido |= self.sigue_la_fiesta(dt);
        } else if self.partida.ganada() && !cartas {
            self.ganar();
            movido = true;
        }
        self.jugar_sola();
        movido
            || self.remate > 0.0
            || self.piloto.is_some()
            || self.guino > 0.0
            || self.pista.is_some()
            || self.aviso.is_some()
    }

    /// Lo que se mueve sin que nadie lo toque: el autocompletado y las cartas que ya no hacen falta.
    fn jugar_sola(&mut self) {
        if self.remate > 0.0 || self.arrastre.is_some() || self.capa_abierta || self.partida.ganada() {
            return;
        }
        if let Some(p) = &mut self.piloto {
            let Some(jugada) = p.jugadas.pop_front() else {
                self.piloto = None;
                return;
            };
            p.van += 1;
            let spider = Juego::de(self.partida.reglas) == Juego::Spider;
            // Cada vez más deprisa.
            self.remate = match (jugada, p.remata) {
                (Jugada::Robar, true) => 0.035,
                (Jugada::Robar, false) if spider => 0.9,
                (Jugada::Robar, false) => 0.12,
                (_, true) => (0.16 - p.van as f32 * 0.004).max(0.055),
                (_, false) => 0.30,
            };
            let puestas = self.puestas();
            if !self.jugar(jugada) {
                self.piloto = None;
            } else if self.puestas() > puestas + 1 {
                // Que se vea subir la escalera entera.
                self.remate = 0.9;
            }
        } else if self.empezada && self.ajustes.esta(Interruptor::Subir) && !self.sube_quieto {
            let segura = |de: &Sitio| self.pila(*de).last().is_some_and(|c| self.partida.segura(*c));
            let jugada = self.partida.mesa().sitios().filter(segura).find_map(|de| self.partida.a_base(de));
            if let Some(jugada) = jugada {
                self.jugar(jugada);
                self.remate = 0.16;
            }
        }
    }

    /// Cuántas cartas hay ya en las bases.
    fn puestas(&self) -> usize {
        self.partida.mesa().bases.iter().map(Vec::len).sum()
    }

    pub(crate) fn suena(&mut self, sonido: Sonido, x: f32) {
        self.sonidos.push((sonido, x / self.tam.0 * 2.0 - 1.0));
    }

    /// Las cartas que se cogerían ahora mismo: se despegan un poco y se encienden.
    fn bajo_el_raton(&self) -> Bits {
        if self.arrastre.is_some() || self.fiesta.is_some() || self.orden_en(self.raton).is_some() {
            return 0;
        }
        if self.en_mazo(self.raton) {
            return self.se_robarian();
        }
        self.cogible(self.raton).map_or(0, |(_, cartas)| cartas.iter().fold(0, |bits, c| bits | bit(c)))
    }

    /// Las cartas del mazo que se moverían al pulsarlo.
    fn se_robarian(&self) -> Bits {
        let mazo = &self.partida.mesa().mazo;
        let cuantas = if self.juego() == Juego::Spider { 10 } else { 1 };
        mazo.iter().rev().take(cuantas).fold(0, |bits, c| bits | bit(c))
    }

    fn mover_fichas(&mut self, dt: f32) -> bool {
        let mut movido = false;
        let realzadas = self.realzadas();
        let tocadas = self.bajo_el_raton();
        let guino = if self.guino > 0.0 { self.de_la_pista(self.proxima()) } else { 0 };
        let mut llegan = Vec::new();
        for i in 0..self.fichas.len() {
            let cogida = self.arrastre.as_ref().and_then(|a| {
                let k = a.cartas.iter().position(|c| c.indice() == i)?;
                a.movido.then_some((k, a.agarre))
            });
            let (u, vista) = (self.u, self.m.vista);
            let raton = self.raton;
            let f = &mut self.fichas[i];
            let en = |bits: Bits| bits & 1 << i != 0;
            let tocada = en(tocadas);
            let meta = if en(realzadas) {
                1.0
            } else if en(guino) {
                0.75
            } else if tocada {
                0.42
            } else {
                0.0
            };
            if (f.realce - meta).abs() > 0.004 {
                f.realce = acerca(f.realce, meta, 12.0, dt);
                movido = true;
            }
            if f.tiembla > 0.0 {
                f.tiembla -= dt;
                movido = true;
            }
            if f.espera > 0.0 {
                f.espera -= dt;
                movido = true;
                continue;
            }
            if let Some((_, queda)) = &mut f.parada {
                *queda -= dt;
                movido = true;
                if *queda <= 0.0 {
                    (f.parada, f.vuela) = (None, true);
                }
            }
            let (a, k, meta_alza) = match cogida {
                // Las de abajo van un poco por detrás, como una tira que cuelga.
                Some((n, g)) => {
                    let a = (raton.0 - g.0, raton.1 - g.1 + n as f32 * vista * u);
                    (a, 1700.0 / (1.0 + n as f32 * 0.50), 1.0)
                }
                None => (
                    f.parada.map_or(f.a, |(en, _)| en),
                    380.0,
                    if f.vuela {
                        0.75
                    } else if tocada {
                        0.22
                    } else {
                        0.0
                    },
                ),
            };
            let freno = 2.0 * k.sqrt() * 0.88;
            for _ in 0..3 {
                let h = dt / 3.0;
                f.vx += ((a.0 - f.x) * k - f.vx * freno) * h;
                f.vy += ((a.1 - f.y) * k - f.vy * freno) * h;
                f.x += f.vx * h;
                f.y += f.vy * h;
            }
            let boca = f.boca_arriba as u8 as f32;
            f.cara += (boca - f.cara).clamp(-dt / 0.24, dt / 0.24);
            f.alza = acerca(f.alza, meta_alza, 16.0, dt);
            let inclina = (f.vx / (u * 90.0)).clamp(-1.0, 1.0) * if cogida.is_some() { 0.16 } else { 0.05 };
            f.giro = acerca(f.giro, inclina, 14.0, dt);
            if cogida.is_none() && f.parada.is_none() && (a.0 - f.x).abs() + (a.1 - f.y).abs() < 0.7 * u {
                llegan.extend(f.suena.take().map(|s| (s, f.a)));
            }
            let quieta = (a.0 - f.x).abs() + (a.1 - f.y).abs() < 0.4 && f.vx.abs() + f.vy.abs() < 6.0;
            if quieta && f.cara == boca && cogida.is_none() {
                (f.x, f.y, f.vx, f.vy, f.vuela) = (a.0, a.1, 0.0, 0.0, false);
                movido |= (f.alza - meta_alza).abs() > 0.01 || f.giro.abs() > 0.001;
            } else {
                movido = true;
            }
        }
        for (sonido, (x, y)) in llegan {
            self.suena(sonido, x);
            if let Sonido::Base(valor) = sonido {
                let rey = valor == 13;
                if rey {
                    self.suena(Sonido::Palo, x);
                }
                self.estallar(x, y, if rey { 90 } else { 16 }, if rey { 1.9 } else { 1.0 });
            }
        }
        movido
    }

    /// Las cartas que toca esa jugada: las que se mueven y donde caen.
    fn de_la_pista(&self, jugada: Option<Jugada>) -> Bits {
        match jugada {
            Some(Jugada::Robar) => self.se_robarian(),
            Some(Jugada::Mover { de, a, cuantas }) => {
                let v = self.pila(de);
                let cogidas = &v[v.len().saturating_sub(cuantas)..];
                cogidas.iter().chain(self.pila(a).last()).fold(0, |bits, c| bits | bit(c))
            }
            None => 0,
        }
    }

    pub(crate) fn pila(&self, sitio: Sitio) -> &[Carta] {
        let mesa = self.partida.mesa();
        match sitio {
            Sitio::Descarte => &mesa.descarte,
            Sitio::Base(i) => &mesa.bases[i],
            Sitio::Columna(i) => &mesa.columnas[i].vistas,
        }
    }

    /// Las cartas que hay que encender: las de la pista o donde caería lo que se lleva en la mano.
    fn realzadas(&self) -> Bits {
        let bits = self.de_la_pista(self.pista.as_ref().map(|p| p.jugada));
        match self.caida() {
            Some(Jugada::Mover { a, .. }) => bits | self.pila(a).last().map_or(0, bit),
            _ => bits,
        }
    }

    fn corre_el_reloj(&self) -> bool {
        self.empezada && self.atendida && !self.partida.ganada() && !self.capa_abierta && self.piloto.is_none()
    }

    /// Si hace falta despertarse de vez en cuando aunque no se mueva nada.
    pub fn con_reloj(&self) -> bool {
        self.corre_el_reloj() || self.sin_guardar.is_some()
    }

    pub(crate) fn jugar(&mut self, jugada: Jugada) -> bool {
        let en_mano = match jugada {
            Jugada::Mover { de, cuantas, .. } => {
                let v = self.pila(de);
                v.len().checked_sub(cuantas).and_then(|i| v.get(i)).copied()
            }
            Jugada::Robar => None,
        };
        if !self.partida.vale(jugada) {
            return false;
        }
        let caen = self.caerian(jugada);
        let hechas = self.puestas();
        self.partida.jugar(jugada);
        self.empezada = true;
        self.turno += 1;
        (self.pista, self.guino, self.quieto) = (None, 0.0, 0.0);
        (self.sin_guardar, self.sube_quieto) = (Some(0.0), false);
        if self.piloto.is_none() {
            (self.aviso, self.por_confirmar) = (None, None);
        }
        // Si va por el camino que ya se conocía, sigue habiendo salida.
        let sabida = match self.salida() {
            Some(Salida::Si(jugadas)) if jugadas.first() == Some(&jugada) => Some(Salida::Si(jugadas[1..].to_vec())),
            _ => self.partida.ganada().then(|| Salida::Si(Vec::new())),
        };
        self.pendiente = sabida.is_none();
        self.camino.truncate(self.partida.jugadas());
        self.camino.push(sabida);
        self.recolocar();
        match (jugada, en_mano) {
            (Jugada::Mover { a: Sitio::Base(_), .. }, Some(c)) => {
                self.fichas[c.indice()].suena = Some(Sonido::Base(c.valor()));
            }
            (_, Some(c)) => self.fichas[c.indice()].suena = Some(Sonido::Carta),
            _ if self.juego() == Juego::Spider => {
                let mesa = self.partida.mesa();
                let nuevas: Vec<usize> =
                    mesa.columnas.iter().filter_map(|c| c.vistas.last()).map(|c| c.indice()).collect();
                for (turno, i) in nuevas.into_iter().enumerate() {
                    self.fichas[i].espera = turno as f32 * 0.045;
                    self.fichas[i].suena = Some(Sonido::Reparto);
                }
                for (turno, (c, _)) in caen.iter().enumerate() {
                    self.fichas[c.indice()].espera = turno as f32 * 0.045;
                }
            }
            _ => self.suena(Sonido::Vuelta, self.columna_x(0)),
        }
        if self.juego() == Juego::Spider && self.puestas() > hechas {
            self.subir_escaleras(hechas, &caen, if jugada == Jugada::Robar { 0.8 } else { 0.34 });
        }
        self.mirar_si_se_acaba();
        true
    }

    /// Las cartas que mueve esa jugada y dónde caen en su columna.
    fn caerian(&self, jugada: Jugada) -> Vec<(Carta, (f32, f32))> {
        match jugada {
            Jugada::Mover { de, a, cuantas } => {
                let (pila, (x, y)) = (self.pila(de), self.sitio_libre(a));
                let baja = self.m.vista * self.u;
                let cogidas = pila[pila.len() - cuantas..].iter().enumerate();
                cogidas.map(|(k, c)| (*c, (x, y + k as f32 * baja))).collect()
            }
            Jugada::Robar if self.juego() == Juego::Spider => {
                let mazo = self.partida.mesa().mazo.iter().rev();
                mazo.zip(0..self.m.columnas).map(|(c, i)| (*c, self.sitio_libre(Sitio::Columna(i)))).collect()
            }
            Jugada::Robar => Vec::new(),
        }
    }

    /// En el Spider, las escaleras recién completadas se quedan un momento en su columna y suben carta a carta, del as
    /// al rey. `hechas` son las cartas que ya había en las bases y `caen`, las que acaban de llegar a la columna.
    fn subir_escaleras(&mut self, hechas: usize, caen: &[(Carta, (f32, f32))], pausa: f32) {
        let nuevas: Vec<Carta> = self.partida.mesa().bases.iter().flatten().skip(hechas).copied().collect();
        let fin = pausa + nuevas.len() as f32 * 0.05;
        for (turno, c) in nuevas.iter().enumerate() {
            let llega = caen.iter().find(|(otra, _)| otra == c).map(|(_, en)| *en);
            let f = &mut self.fichas[c.indice()];
            let en = llega.unwrap_or(f.parada.map_or(f.antes, |(en, _)| en));
            f.parada = Some((en, pausa + turno as f32 * 0.05 - f.espera));
            f.vuela = llega.is_some();
            f.suena = Some(Sonido::Base(c.valor()));
            // Mientras esperan, las de menos puntos van encima.
            f.orden_antes = 1000 + turno / 13 * 13 + 13 - turno % 13;
        }
        // La que queda al descubierto no se da la vuelta hasta que se han ido.
        for c in self.partida.mesa().columnas.iter().filter_map(|c| c.vistas.last()) {
            let f = &mut self.fichas[c.indice()];
            if f.cara == 0.0 && f.espera == 0.0 {
                f.espera = fin;
            }
        }
    }

    /// Cuando ya está todo a la vista, ofrece acabarla sola o la acaba, según se haya elegido.
    fn mirar_si_se_acaba(&mut self) {
        self.lista = self.como_acabarla();
        if self.lista.is_none() || self.piloto.is_some() {
            return;
        }
        if self.ajustes.esta(Interruptor::Acabar) {
            self.completar();
        } else if !std::mem::replace(&mut self.ofrecida, true) {
            self.avisar_con("Ya está todo a la vista. ¿La acabo?".into(), "Autocompletar", Orden::Completar, 9.0);
        }
    }

    fn como_acabarla(&self) -> Option<Vec<Jugada>> {
        let mesa = self.partida.mesa();
        let a_la_vista = mesa.tapadas() == 0 && (self.juego() == Juego::Solitario || mesa.mazo.is_empty());
        let sabida = || match self.salida() {
            Some(Salida::Si(j)) if a_la_vista && !j.is_empty() => Some(j.clone()),
            _ => None,
        };
        self.partida.completar().or_else(sabida)
    }

    fn completar(&mut self) {
        let Some(jugadas) = self.lista.clone() else { return };
        (self.aviso, self.pista) = (None, None);
        self.partida.acabando = true;
        self.piloto = Some(Piloto { jugadas: jugadas.into(), remata: true, van: 0 });
    }

    fn resolver(&mut self) {
        match self.salida() {
            Some(Salida::Si(jugadas)) => {
                let jugadas = jugadas.clone().into();
                self.piloto = Some(Piloto { jugadas, remata: false, van: 0 });
                (self.ayudada, self.piloto_espera, self.pista) = (true, false, None);
                self.avisar_con("La estoy acabando yo".into(), "Parar", Orden::Parar, 4.0);
            }
            None => {
                self.piloto_espera = true;
                self.avisar("Un momento, estoy mirando cómo…");
            }
            Some(Salida::No) => self.contar_que_no(),
            Some(Salida::Dudosa) => match self.hasta_donde_volver() {
                Some((n, hace)) => {
                    let texto = format!("No encuentro cómo acabarla desde aquí; {hace} sí.");
                    self.avisar_con(texto, "Volver ahí", Orden::Volver(n), 9.0);
                }
                None => self.avisar("No encuentro cómo acabarla desde aquí"),
            },
        }
    }

    pub(crate) fn sola(&self) -> bool {
        self.piloto.is_some()
    }

    fn parar(&mut self) {
        if self.piloto.take().is_some() {
            self.partida.acabando = false;
            (self.aviso, self.remate) = (None, 0.0);
        }
        self.piloto_espera = false;
    }

    /// Lo que hay que preguntarle al vigía: la mesa de ahora o una de antes.
    pub fn pregunta(&mut self) -> Option<Pregunta> {
        if self.piloto.is_some() || self.partida.ganada() {
            return None;
        }
        let ahora = self.partida.jugadas();
        let (hondo, mesa) = if std::mem::take(&mut self.pendiente) {
            (ahora, self.partida.mesa().clone())
        } else {
            let hondo = self.atras.take()?;
            (hondo, self.partida.hace(ahora - hondo)?.clone())
        };
        Some(Pregunta { turno: self.turno, hondo, mesa, reglas: self.partida.reglas })
    }

    pub fn respuesta(&mut self, turno: u64, hondo: usize, salida: Salida) {
        if turno != self.turno {
            return;
        }
        if let Some(v) = self.camino.get_mut(hondo) {
            *v = Some(salida);
        }
        if hondo == self.partida.jugadas() {
            if self.lista.is_none() {
                self.lista = self.como_acabarla();
            }
            if std::mem::take(&mut self.piloto_espera) {
                return self.resolver();
            }
        }
        if self.salida() == Some(&Salida::No) {
            self.contar_que_no();
        }
    }

    /// Cuántas jugadas hay que deshacer para volver a una mesa que se sabe ganar, y cómo decirlo.
    fn hasta_donde_volver(&self) -> Option<(usize, String)> {
        let n = self.camino.iter().rev().position(|s| matches!(s, Some(Salida::Si(_))))?;
        Some((n, if n == 1 { "con la jugada anterior".into() } else { format!("hace {n} jugadas") }))
    }

    /// Dice que ya no se puede ganar y cuánto hay que deshacer. Si aún no se sabe, lo pregunta.
    pub(crate) fn contar_que_no(&mut self) {
        // Las mesas por las que se ha pasado y de las que aún no se sabe nada, de la última a la primera.
        let ahora = self.partida.jugadas();
        let sabida = self.camino[..ahora].iter().rposition(|s| matches!(s, Some(Salida::Si(_))));
        let por_mirar = self.camino[..ahora].iter().rposition(Option::is_none);
        if por_mirar > sabida {
            self.atras = por_mirar;
        } else if let Some((n, hace)) = self.hasta_donde_volver() {
            let texto = format!("Desde aquí ya no se puede ganar; {hace} sí.");
            self.avisar_con(texto, "Volver ahí", Orden::Volver(n), 12.0);
        } else {
            self.avisar_con("Esta partida ya no tiene salida".into(), "Otra", Orden::Nueva, 8.0);
        }
    }

    /// Si se puede empezar otra partida. Con una a medias, hay que decirlo dos veces.
    fn seguro(&mut self, orden: Orden) -> bool {
        if !self.a_medias() || self.por_confirmar.take() == Some(orden) {
            return true;
        }
        self.avisar_con("La partida a medias contará como perdida".into(), "Empezar otra", orden, 6.0);
        self.por_confirmar = Some(orden);
        false
    }

    pub fn orden(&mut self, orden: Orden) {
        if self.arrastre.as_ref().is_some_and(|a| a.movido) {
            return;
        }
        use Orden as O;
        if matches!(
            orden,
            O::Nueva
                | O::Repetir
                | O::Juego(_)
                | O::Dia(_)
                | O::Numero
                | O::Deshacer
                | O::Rehacer
                | O::Volver(_)
                | O::Pista
                | O::Mazo
                | O::Todo
        ) {
            self.parar();
        }
        self.quieto = 0.0;
        match orden {
            O::Nada => {}
            O::Cerrar => self.cerrar(),
            O::Menu(i) => {
                if self.capa_abierta && self.capa == Some(Capa::Menu(i)) {
                    self.cerrar();
                } else {
                    self.abrir(Capa::Menu(i));
                }
            }
            O::Panel(panel) => {
                if panel == Panel::Dias {
                    self.mes = Mes::de(marcas::hoy());
                }
                if panel == Panel::Juegos {
                    let espera = |j: &Juego| !self.carpeta.leer(j.archivo()).is_empty();
                    self.esperan = Juego::TODOS.into_iter().filter(espera).collect();
                }
                self.numero.clear();
                self.abrir(Capa::Panel(panel));
            }
            O::Mes(cuanto) => {
                let otro = self.mes.mas(cuanto);
                if otro.dias().0 <= marcas::hoy() {
                    self.mes = otro;
                }
            }
            O::Juego(juego) => {
                self.cerrar();
                if juego != self.juego() {
                    self.cambiar(juego);
                }
            }
            O::Nueva => {
                if self.seguro(orden) {
                    self.cerrar();
                    let desde = self.otro_numero();
                    self.repartir(desde);
                }
            }
            O::Repetir => {
                if self.seguro(orden) {
                    self.cerrar();
                    let (numero, dia) = (self.partida.numero, self.dia);
                    // En el Spider, con otros palos ya no serían las mismas cartas.
                    let reglas = match self.partida.reglas {
                        Reglas::Solitario { .. } => self.ajustes.reglas(),
                        spider => spider,
                    };
                    let salida = self.camino[0].take().filter(|_| reglas == self.partida.reglas);
                    self.empezar(numero, reglas, salida, dia);
                }
            }
            O::Dia(dia) => {
                if dia <= marcas::hoy() && self.seguro(orden) {
                    self.cerrar();
                    let reglas = self.ajustes.reglas();
                    let (numero, jugadas) = con_salida(marcas::numero_del_dia(dia), reglas);
                    self.empezar(numero, reglas, Some(Salida::Si(jugadas)), Some(dia));
                }
            }
            O::Numero => {
                let Ok(numero) = self.numero.parse() else { return };
                if self.seguro(orden) {
                    self.cerrar();
                    let reglas = self.ajustes.reglas();
                    let salida = buscar(Partida::new(numero, reglas).mesa(), reglas, Empeno::Poco, &|| true);
                    // Si no sale a la primera, que siga mirando el vigía.
                    self.empezar(numero, reglas, Some(salida).filter(|s| *s != Salida::Dudosa), None);
                }
            }
            O::Deshacer => self.volver(1),
            O::Volver(n) => self.volver(n),
            O::Rehacer => {
                if let Some(jugada) = self.partida.rehacer() {
                    self.jugar(jugada);
                    self.sube_quieto = true;
                }
            }
            O::Pista => self.dar_pista(),
            O::Hazla => {
                if let Some(p) = self.pista.take() {
                    self.jugar(p.jugada);
                }
            }
            O::Completar => {
                if self.piloto.is_some() {
                    self.parar();
                } else if self.lista.is_some() {
                    self.completar();
                } else if self.salida() == Some(&Salida::No) {
                    self.contar_que_no();
                } else if !self.partida.ganada() {
                    let quedan = match self.partida.mesa().tapadas() {
                        0 if self.partida.mesa().mazo.is_empty() => "Aún no sale sola".into(),
                        0 => "Aún quedan cartas en el mazo".into(),
                        1 => "Queda 1 carta tapada".into(),
                        n => format!("Quedan {n} cartas tapadas"),
                    };
                    let texto = format!("{quedan}. Puedo acabarla yo, pero no contará.");
                    self.avisar_con(texto, "Acábala tú", O::Resolver, 7.0);
                }
            }
            O::Resolver => {
                self.cerrar();
                if !self.partida.ganada() {
                    self.resolver();
                }
            }
            O::Parar => self.parar(),
            O::Robar(robar) => {
                self.ajustes.robar = robar;
                self.reglas_nuevas();
            }
            O::Puntos(puntos) => {
                self.ajustes.puntos = puntos;
                self.reglas_nuevas();
            }
            O::Palos(palos) => {
                self.ajustes.palos = palos;
                self.reglas_nuevas();
            }
            O::Baraja(baraja) => {
                self.ajustes.baraja = baraja;
                self.guardar_ajustes();
            }
            O::Mesa(mesa) => {
                self.ajustes.mesa = mesa;
                self.guardar_ajustes();
            }
            O::Interruptor(i) => {
                self.ajustes.cambiar(i);
                self.guardar_ajustes();
            }
            O::Mazo => {
                if !self.jugar(Jugada::Robar) && self.juego() == Juego::Spider && !self.partida.ganada() {
                    self.avisar(if self.partida.mesa().mazo.is_empty() {
                        "Ya no quedan cartas por repartir"
                    } else {
                        "Antes de repartir, pon una carta en cada columna vacía"
                    });
                }
            }
            O::Todo => {
                while let Some(jugada) = self.subir_una() {
                    self.jugar(jugada);
                }
            }
            O::BorrarMarcas => {
                if self.por_confirmar.take() == Some(orden) {
                    let modos = self.juego().modos();
                    self.marcas.de[modos].fill(Marca::default());
                    self.marcas.guardar(&self.carpeta);
                    self.avisar("Marcas a cero");
                } else {
                    let texto = format!("Se borrarán todas tus marcas del {}", self.juego().nombre());
                    self.avisar_con(texto, "Borrar", orden, 6.0);
                    self.por_confirmar = Some(orden);
                }
            }
            O::Pantalla => {
                self.cerrar();
                self.pedidos.push(Pedido::Pantalla);
            }
            O::Actualizar => {
                self.cerrar();
                self.aviso = None;
                self.pedidos.push(Pedido::Actualizar);
            }
            O::BuscarNueva => {
                self.cerrar();
                self.avisar("Mirando si hay una versión nueva…");
                self.pedidos.push(Pedido::BuscarNueva);
            }
            O::Salir => self.pedidos.push(Pedido::Salir),
        }
    }

    /// Las reglas nuevas valen para la próxima partida; si esta no se ha tocado, se reparte otra vez.
    fn reglas_nuevas(&mut self) {
        self.guardar_ajustes();
        if self.empezada && !self.partida.ganada() {
            self.avisar("Valdrá a partir de la próxima partida");
        } else if self.fiesta.is_none() && self.partida.reglas != self.ajustes.reglas() {
            match self.dia {
                Some(dia) => self.orden(Orden::Dia(dia)),
                None => self.repartir(self.partida.numero),
            }
        }
    }

    fn abrir(&mut self, capa: Capa) {
        // Pasar de un menú a otro no repite la entrada.
        let entre_menus = self.capa_abierta && matches!((self.capa, capa), (Some(Capa::Menu(_)), Capa::Menu(_)));
        if !entre_menus {
            self.apertura = 0.0;
        }
        (self.capa, self.capa_abierta, self.foco) = (Some(capa), true, None);
    }

    pub(crate) fn cerrar(&mut self) {
        (self.capa_abierta, self.foco) = (false, None);
    }

    fn volver(&mut self, n: usize) {
        let mut hechas = 0;
        while hechas < n && self.partida.deshacer() {
            hechas += 1;
        }
        if hechas == 0 {
            return;
        }
        self.turno += 1;
        (self.pista, self.aviso, self.por_confirmar, self.atras) = (None, None, None, None);
        self.camino.truncate(self.partida.jugadas() + 1);
        (self.pendiente, self.sube_quieto, self.sin_guardar) = (self.salida().is_none(), true, Some(0.0));
        self.lista = self.como_acabarla();
        self.ofrecida = self.lista.is_some();
        self.fichas.iter_mut().for_each(|f| (f.parada, f.espera, f.suena) = (None, 0.0, None));
        self.recolocar();
        self.suena(Sonido::Roce, self.tam.0 / 2.0);
    }

    /// Cuenta que ya hay otra versión lista. Si no es buen momento, basta con el botón de la barra.
    pub fn hay_nueva(&mut self, version: String, a_mano: bool) {
        let texto = if self.ajustes.esta(Interruptor::Nuevas) && !self.con_paquete {
            format!("Ya tienes aquí la versión {version}. Se pondrá al cerrar.")
        } else {
            format!("Hay una versión nueva, la {version}.")
        };
        self.nueva = Some(version);
        if a_mano || self.aviso.is_none() && self.fiesta.is_none() && !self.capa_abierta {
            let boton = if self.con_paquete { "Actualizar" } else { "Ponerla ya" };
            self.avisar_con(texto, boton, Orden::Actualizar, 10.0);
        }
    }

    /// Acaba de ponerse esta versión. Si ya está contando lo que trae, no hace falta decir más.
    pub fn actualizada(&mut self, version: &str) {
        if self.aviso.as_ref().is_none_or(|a| a.boton.is_none()) {
            self.avisar(&format!("Actualizada: ya tienes la versión {version}"));
        }
    }

    pub fn avisar(&mut self, texto: &str) {
        self.por_confirmar = None;
        self.aviso = Some(Aviso { texto: texto.to_owned(), boton: None, queda: 3.2, lleva: 0.0 });
    }

    pub(crate) fn avisar_con(&mut self, texto: String, boton: &'static str, orden: Orden, dura: f32) {
        self.por_confirmar = None;
        self.aviso = Some(Aviso { texto, boton: Some((boton, orden)), queda: dura, lleva: 0.0 });
    }

    fn subir_una(&self) -> Option<Jugada> {
        self.partida.mesa().sitios().find_map(|de| self.partida.a_base(de))
    }

    fn ganar(&mut self) {
        self.fiesta = Some(0.0);
        self.cual_fiesta = self.azar.hasta(2) as u8;
        self.piloto = None;
        self.preparar_fiesta();
        self.carpeta.borrar(self.juego().archivo());
        self.sin_guardar = None;
        self.suena(Sonido::Victoria, self.tam.0 / 2.0);
        if self.ayudada {
            let lineas = vec!["La he acabado yo: no cuenta en tus marcas".to_owned()];
            self.resumen = Some(Resumen { titulo: "Resuelta", lineas });
            return;
        }
        let (juego, modo) = (self.juego(), modo(self.partida.reglas));
        let sin_puntos =
            matches!(self.partida.reglas, Reglas::Solitario { puntos: Puntos::Vegas | Puntos::Ninguno, .. });
        let puntos = (!sin_puntos).then_some(self.partida.puntos().max(0) as u32);
        let mejoras = self.marcas.gana(modo, self.partida.segundos(), puntos, self.partida.jugadas() as u32);
        let mut lineas: Vec<String> = mejoras.into_iter().map(str::to_owned).collect();
        if let Some(dia) = self.dia {
            self.marcas.dias[juego as usize].insert(dia);
            let seguidos = self.marcas.dias_seguidos(juego, marcas::hoy());
            lineas.push(match seguidos {
                0 | 1 => format!("Partida del {} ganada", marcas::dia_escrito(dia)),
                n => format!("{n} días seguidos con la partida del día"),
            });
        }
        let racha = self.marcas.de[modo].racha;
        if racha > 1 {
            lineas.push(format!("{racha} ganadas seguidas"));
        }
        if self.pistas == 0 && lineas.len() < 3 {
            lineas.push("Sin una sola pista".to_owned());
        }
        lineas.truncate(3);
        self.marcas.guardar(&self.carpeta);
        self.resumen = Some(Resumen { titulo: "Partida ganada", lineas });
    }

    fn dentro(&self, p: (f32, f32), en: (f32, f32)) -> bool {
        p.0 >= en.0 && p.0 < en.0 + self.m.ancho * self.u && p.1 >= en.1 && p.1 < en.1 + self.m.alto * self.u
    }

    /// La carta a la vista que hay ahí: su sitio y las que tiene encima, ella incluida.
    fn senalada(&self, p: (f32, f32)) -> Option<(Sitio, Vec<Carta>)> {
        self.partida.mesa().sitios().find_map(|sitio| {
            let pila = self.pila(sitio);
            // Fuera de las columnas solo cuenta la de encima.
            let desde = if matches!(sitio, Sitio::Columna(_)) { 0 } else { pila.len().saturating_sub(1) };
            let k = pila[desde..].iter().rposition(|c| self.dentro(p, self.fichas[c.indice()].a))?;
            Some((sitio, pila[desde + k..].to_vec()))
        })
    }

    /// Qué se cogería al pulsar ahí: el sitio y las cartas.
    fn cogible(&self, p: (f32, f32)) -> Option<(Sitio, Vec<Carta>)> {
        self.senalada(p).filter(|(de, cartas)| self.partida.coger(*de, cartas.len()).is_some())
    }

    /// Dónde caería lo que se lleva en la mano: el sitio permitido que más tapa.
    pub(crate) fn caida(&self) -> Option<Jugada> {
        let a = self.arrastre.as_ref().filter(|a| a.movido)?;
        let (x, y) = (self.raton.0 - a.agarre.0, self.raton.1 - a.agarre.1);
        let tapado = |sitio: Sitio| {
            let arriba = self.pila(sitio).last();
            let en = arriba.map_or_else(|| self.sitio_hueco(sitio), |c| self.fichas[c.indice()].a);
            let ancho = (self.m.ancho * self.u - (x - en.0).abs()).max(0.0);
            ancho * (self.m.alto * self.u - (y - en.1).abs()).max(0.0)
        };
        let sitios = self.partida.mesa().sitios();
        sitios
            .map(|sitio| (Jugada::Mover { de: a.de, a: sitio, cuantas: a.cartas.len() }, tapado(sitio)))
            .filter(|(jugada, area)| *area > 0.0 && self.partida.vale(*jugada))
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(jugada, _)| jugada)
    }

    /// El mejor sitio para unas cartas al hacerles clic.
    fn mejor_sitio(&self, de: Sitio, cuantas: usize) -> Option<Jugada> {
        if matches!(de, Sitio::Base(_)) {
            return None;
        }
        let sabida = self.proxima();
        let sabida =
            sabida.filter(|j| matches!(j, Jugada::Mover { de: d, cuantas: n, .. } if (*d, *n) == (de, cuantas)));
        let base = (cuantas == 1).then(|| self.partida.a_base(de)).flatten();
        let mesa = self.partida.mesa();
        // Llevar un rey de una columna vacía a otra no sirve de nada.
        let sirve_hueco = match de {
            Sitio::Columna(i) => !mesa.columnas[i].tapadas.is_empty() || mesa.columnas[i].vistas.len() > cuantas,
            _ => true,
        };
        let columna = |con_cartas: bool| {
            let mut sitios: Vec<usize> = (0..mesa.columnas.len())
                .filter(|&i| mesa.columnas[i].vistas.is_empty() != con_cartas && (con_cartas || sirve_hueco))
                .filter(|&i| self.partida.vale(Jugada::Mover { de, a: Sitio::Columna(i), cuantas }))
                .collect();
            // En el Spider, mejor donde siga la escalera de su palo.
            sitios.sort_by_key(|&i| std::cmp::Reverse(self.seguiria(de, cuantas, i)));
            sitios.first().map(|&i| Jugada::Mover { de, a: Sitio::Columna(i), cuantas })
        };
        base.or(sabida).or_else(|| columna(true)).or_else(|| columna(false))
    }

    /// Cuántas cartas seguidas del mismo palo habría en la columna `a` al dejar ahí esas. Solo cuenta en el Spider.
    pub(crate) fn seguiria(&self, de: Sitio, cuantas: usize, a: usize) -> usize {
        let (pila, destino) = (self.pila(de), self.pila(Sitio::Columna(a)));
        let palo = pila.last().map(|c| c.palo());
        if self.juego() != Juego::Spider || destino.last().map(|c| c.palo()) != palo {
            return 0;
        }
        let tira = (1..=destino.len()).take_while(|n| self.partida.coger(Sitio::Columna(a), *n).is_some()).count();
        cuantas + tira
    }

    pub fn mueve(&mut self, x: f32, y: f32) {
        self.raton = (x, y);
        self.foco = None;
        if let (Some(Capa::Menu(abierto)), true) = (self.capa, self.capa_abierta) {
            // Con un menú abierto basta con pasar por encima de otro.
            if let Some(Orden::Menu(i)) = self.orden_en(self.raton).filter(|o| *o != Orden::Menu(abierto)) {
                self.abrir(Capa::Menu(i));
            }
        }
        let Some(a) = &mut self.arrastre else { return };
        if !a.movido && (x - a.desde.0).abs() + (y - a.desde.1).abs() > 5.0 * self.escala {
            a.movido = true;
            self.suena(Sonido::Roce, x);
        }
    }

    /// El ratón se ha ido de la ventana.
    pub fn se_va(&mut self) {
        if self.arrastre.is_none() {
            self.raton = (-1.0, -1.0);
        }
    }

    pub fn aprieta(&mut self) {
        let p = self.raton;
        self.quieto = 0.0;
        if let Some(orden) = self.orden_en(p) {
            if !matches!(orden, Orden::Nada | Orden::Cerrar) {
                self.suena(Sonido::Clic, p.0);
            }
            return self.pulsar(orden);
        }
        if self.piloto.is_some() {
            return self.parar();
        }
        if self.fiesta.is_some() {
            return;
        }
        if self.en_mazo(p) {
            return self.orden(Orden::Mazo);
        }
        let Some((de, cartas)) = self.cogible(p) else {
            if let Some((Sitio::Columna(_), cartas)) = self.senalada(p) {
                self.decir_que_no(&cartas);
                if !std::mem::replace(&mut self.explicado, true) {
                    self.avisar("Solo se mueven juntas las cartas seguidas y del mismo palo");
                }
            }
            return;
        };
        let reciente = self.clic.take().filter(|(t, _, _)| self.ahora - t < 0.42);
        if self.ajustes.esta(Interruptor::Clic) {
            // El segundo clic de quien hace doble clic por costumbre no debe mover la carta de debajo.
            let cerca = |q: (f32, f32)| (p.0 - q.0).abs() + (p.1 - q.1).abs() < 6.0 * self.escala;
            if reciente.is_some_and(|(t, q, _)| self.ahora - t < 0.28 && cerca(q)) {
                return;
            }
        } else if reciente.is_some_and(|(_, _, sitio)| sitio == de) && cartas.len() == 1 {
            if let Some(jugada) = self.partida.a_base(de) {
                self.jugar(jugada);
                return;
            }
        }
        self.clic = Some((self.ahora, p, de));
        let f = &self.fichas[cartas[0].indice()];
        self.arrastre = Some(Arrastre { de, agarre: (p.0 - f.a.0, p.1 - f.a.1), cartas, desde: p, movido: false });
    }

    pub fn suelta(&mut self) {
        let caida = self.caida();
        let Some(a) = self.arrastre.take() else { return };
        // Lo que vuelve a su sitio va por encima de lo demás hasta llegar.
        for c in &a.cartas {
            self.fichas[c.indice()].vuela |= a.movido;
        }
        if let Some(jugada) = caida {
            self.jugar(jugada);
        } else if a.movido {
            self.fichas[a.cartas[0].indice()].suena = Some(Sonido::Fallo);
        } else if self.ajustes.esta(Interruptor::Clic) {
            match self.mejor_sitio(a.de, a.cartas.len()) {
                Some(jugada) => {
                    self.jugar(jugada);
                }
                None => self.decir_que_no(&a.cartas),
            }
        }
    }

    fn decir_que_no(&mut self, cartas: &[Carta]) {
        cartas.iter().for_each(|c| self.fichas[c.indice()].tiembla = 0.32);
        self.suena(Sonido::Fallo, self.raton.0);
    }

    pub fn cancela(&mut self) {
        self.arrastre = None;
    }

    /// Si el ratón está sobre algo que se puede pulsar.
    pub fn mano(&self) -> bool {
        match self.orden_en(self.raton) {
            Some(orden) => !matches!(orden, Orden::Nada | Orden::Cerrar),
            None => {
                self.fiesta.is_none()
                    && (self.en_mazo(self.raton) && self.partida.vale(Jugada::Robar)
                        || self.cogible(self.raton).is_some())
            }
        }
    }

    /// Una jugada sin ratón, para las fotos.
    pub fn hacer(&mut self, jugada: Jugada) -> bool {
        self.jugar(jugada)
    }

    pub fn se_acaba_sola(&self) -> bool {
        self.lista.is_some()
    }

    pub fn en_fiesta(&self) -> bool {
        self.fiesta.is_some()
    }

    /// Para las fotos: 0, las cartas botan; 1, giran en remolino.
    pub fn elegir_fiesta(&mut self, cual: u8) {
        self.cual_fiesta = cual;
    }
}

#[cfg(test)]
#[path = "pruebas.rs"]
mod pruebas;
