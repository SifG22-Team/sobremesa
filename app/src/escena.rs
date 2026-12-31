//! La partida en pantalla: dónde va cada carta, cómo se mueve y qué hace el ratón. No sabe nada de la tarjeta gráfica.

use crate::ajustes::{Ajustes, Interruptor};
use crate::arte::{Baraja, Letras, Mesa};
use crate::fiesta::Chispa;
use crate::interfaz::{Capa, Panel};
use crate::marcas::{self, Marcas, Mes};
use crate::marco::Boton;
use crate::memoria::{claves, Carpeta};
use crate::pistas::Pista;
use crate::vigia::{Pregunta, LIMITE};
use nucleo::baraja::{Azar, Carta};
use nucleo::salida::{buscar, con_salida, Salida};
use nucleo::solitario::{Jugada, Partida, Puntos, Reglas, Sitio};
use std::collections::VecDeque;
use std::rc::Rc;

// Medidas en centésimas del ancho de la mesa.
pub(crate) const ANCHO: f32 = 11.4;
pub(crate) const ALTO: f32 = 17.1;
const MARGEN: f32 = 5.6;
const PASO: f32 = 12.9;
pub(crate) const FILA_1: f32 = 2.4;
const FILA_2: f32 = 21.7;
const ABANICO: f32 = 3.1;
const ESCALON_VISTA: f32 = 3.55;
const ESCALON_TAPADA: f32 = 1.35;
const PIE: f32 = 7.0;
const ALTO_MESA: f32 = 68.0;
pub(crate) const RADIO: f32 = 0.95;
/// La barra de arriba, en puntos sin escalar. En el Mac es más baja, para que sus tres botones queden a media altura.
pub(crate) const CIMA: f32 = 40.0;
const CIMA_DE_MAC: f32 = 30.0;

const PARTIDA: &str = "partida.txt";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Orden {
    /// Se come el clic sin hacer nada: el fondo de un panel.
    Nada,
    Cerrar,
    Menu(usize),
    Panel(Panel),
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
    pub x: f32,
    pub y: f32,
    vx: f32,
    vy: f32,
    /// Adónde va.
    pub a: (f32, f32),
    pub boca_arriba: bool,
    /// 0 de espaldas, 1 de cara.
    pub cara: f32,
    /// Segundos que faltan para que empiece a moverse.
    pub espera: f32,
    pub vuela: bool,
    /// Lo despegada que está de la mesa.
    pub alza: f32,
    pub giro: f32,
    /// Orden de abajo arriba.
    pub orden: usize,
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

/// Lo que se sabe de una mesa por la que se ha pasado.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Visto {
    Nada,
    Si,
    No,
    Dudosa,
}

impl Visto {
    fn de(salida: &Salida) -> Self {
        match salida {
            Salida::Si(_) => Visto::Si,
            Salida::No => Visto::No,
            Salida::Dudosa => Visto::Dudosa,
        }
    }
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
    pub(crate) fichas: [Ficha; 52],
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

    pub(crate) salida: Option<Salida>,
    /// Lo que se sabe de cada mesa desde el reparto hasta ahora.
    pub(crate) camino: Vec<Visto>,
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
            partida: Partida::new(0, Reglas::default()),
            ajustes,
            marcas: Marcas::leer(&carpeta),
            letras,
            fichas: [Ficha::default(); 52],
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
            salida: None,
            camino: vec![Visto::Nada],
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
        escena.medir(1180.0, 840.0, 1.0);
        escena.luz = (escena.tam.0 * 0.30, escena.tam.1 * 0.08);
        if !escena.seguir() {
            escena.repartir(semilla);
        }
        escena
    }

    /// Reparte la primera partida con salida desde ese número.
    pub fn repartir(&mut self, desde: u64) {
        let (numero, jugadas) = con_salida(desde, self.ajustes.robar);
        self.empezar(numero, Some(Salida::Si(jugadas)), None);
    }

    fn empezar(&mut self, numero: u64, salida: Option<Salida>, dia: Option<i32>) {
        if self.a_medias() {
            self.marcas.pierde(self.partida.reglas.robar);
            self.marcas.guardar(&self.carpeta);
        }
        self.carpeta.borrar(PARTIDA);
        self.partida = Partida::new(numero, self.ajustes.reglas());
        self.camino = vec![salida.as_ref().map_or(Visto::Nada, Visto::de)];
        self.pendiente = salida.is_none();
        (self.salida, self.dia, self.sin_guardar) = (salida, dia, None);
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
        self.entrada();
    }

    /// Las cartas salen del mazo una detrás de otra hasta su sitio.
    pub fn entrada(&mut self) {
        let mazo = self.sitio_mazo(23);
        for f in &mut self.fichas {
            *f = Ficha { x: mazo.0, y: mazo.1, a: mazo, ..Ficha::default() };
        }
        self.recolocar();
        let mesa = self.partida.mesa();
        let mut turnos: Vec<usize> = if self.partida.jugadas() == 0 {
            let de = |fila: usize, i: usize| mesa.columnas[i].tapadas.iter().chain(&mesa.columnas[i].vistas).nth(fila);
            (0..7).flat_map(|fila| (fila..7).filter_map(move |i| de(fila, i))).map(|c| c.indice()).collect()
        } else {
            let puestas = mesa.bases.iter().flatten().chain(&mesa.descarte);
            puestas
                .chain(mesa.columnas.iter().flat_map(|c| c.tapadas.iter().chain(&c.vistas)))
                .map(|c| c.indice())
                .collect()
        };
        let paso = 1.26 / turnos.len().max(28) as f32;
        for (turno, i) in turnos.drain(..).enumerate() {
            let f = &mut self.fichas[i];
            f.vuela = true;
            f.espera = 0.12 + turno as f32 * paso;
            f.suena = (paso > 0.04 || turno % 2 == 0).then_some(Sonido::Reparto);
        }
    }

    /// Recupera la partida guardada. Devuelve si la había.
    fn seguir(&mut self) -> bool {
        let texto = self.carpeta.leer(PARTIDA);
        let de = |clave: &str| claves(&texto).find(|(c, _)| *c == clave).map(|(_, v)| v);
        let Some(partida) = de("partida").and_then(Partida::leida) else { return false };
        if partida.jugadas() == 0 || partida.ganada() {
            return false;
        }
        self.partida = partida;
        self.camino = vec![Visto::Nada; self.partida.jugadas() + 1];
        (self.salida, self.pendiente, self.empezada) = (None, true, true);
        self.dia = de("día").and_then(|d| d.parse().ok());
        self.pistas = de("pistas").and_then(|n| n.parse().ok()).unwrap_or(0);
        self.ayudada = de("ayudada") == Some("sí");
        self.de_cero();
        self.lista = self.partida.completar();
        self.avisar("Seguimos donde lo dejaste");
        true
    }

    /// Apunta la partida para poder seguirla otro día.
    pub fn guardar(&mut self) {
        self.sin_guardar = None;
        if !self.empezada || self.partida.ganada() {
            return self.carpeta.borrar(PARTIDA);
        }
        let mut texto = format!("partida = {}\npistas = {}\n", self.partida.escrita(), self.pistas);
        if let Some(dia) = self.dia {
            texto += &format!("día = {dia}\n");
        }
        if self.ayudada {
            texto += "ayudada = sí\n";
        }
        self.carpeta.escribir(PARTIDA, &texto);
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
            f.suena = None;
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
        (ANCHO * self.u).round()
    }

    pub(crate) fn columna_x(&self, i: usize) -> f32 {
        self.origen + (MARGEN + PASO * i as f32) * self.u
    }

    pub(crate) fn sitio_mazo(&self, i: usize) -> (f32, f32) {
        let grosor = (i / 8) as f32 * 0.25 * self.u;
        (self.columna_x(0) + grosor, self.cima + FILA_1 * self.u - grosor)
    }

    pub(crate) fn sitio_hueco(&self, sitio: Sitio) -> (f32, f32) {
        let arriba = self.cima + FILA_1 * self.u;
        match sitio {
            Sitio::Descarte => (self.columna_x(1), arriba),
            Sitio::Base(i) => (self.columna_x(3 + i), arriba),
            Sitio::Columna(i) => (self.columna_x(i), self.cima + FILA_2 * self.u),
        }
    }

    /// Dónde caería una carta que se dejase ahora en ese sitio.
    pub(crate) fn sitio_libre(&self, sitio: Sitio) -> (f32, f32) {
        let hueco = self.sitio_hueco(sitio);
        match sitio {
            Sitio::Columna(i) => match self.partida.mesa().columnas[i].vistas.last() {
                Some(c) => (hueco.0, self.fichas[c.indice()].a.1 + ESCALON_VISTA * self.u),
                None => hueco,
            },
            _ => hueco,
        }
    }

    /// Manda cada carta a donde dicen las reglas.
    fn recolocar(&mut self) {
        let mut destinos: Vec<(Carta, (f32, f32), bool)> = Vec::with_capacity(52);
        let mesa = self.partida.mesa();
        for (i, &c) in mesa.mazo.iter().enumerate() {
            destinos.push((c, self.sitio_mazo(i), false));
        }
        let n = mesa.descarte.len();
        for (i, &c) in mesa.descarte.iter().enumerate() {
            let (x, y) = self.sitio_hueco(Sitio::Descarte);
            let abierta = (i + 3).saturating_sub(n.max(3)) as f32;
            destinos.push((c, (x + abierta * ABANICO * self.u, y), true));
        }
        for (b, base) in mesa.bases.iter().enumerate() {
            for &c in base {
                destinos.push((c, self.sitio_hueco(Sitio::Base(b)), true));
            }
        }
        for (i, columna) in mesa.columnas.iter().enumerate() {
            // Si la columna no cabe, se aprietan primero las tapadas y luego las vistas.
            let (x, y) = self.sitio_hueco(Sitio::Columna(i));
            let cabe = ((self.tam.1 - self.cima) / self.u - FILA_2 - ALTO - PIE).max(1.0);
            let (t, v) = (columna.tapadas.len() as f32, columna.vistas.len().saturating_sub(1) as f32);
            let tapada = if t * ESCALON_TAPADA + v * ESCALON_VISTA > cabe { 0.6 } else { ESCALON_TAPADA };
            let vista = if v > 0.0 { ESCALON_VISTA.min((cabe - t * tapada) / v) } else { ESCALON_VISTA };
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
            (f.a, f.boca_arriba, f.orden) = (a, boca_arriba, orden);
        }
    }

    fn meta_avance(&self) -> f32 {
        self.partida.mesa().bases.iter().map(Vec::len).sum::<usize>() as f32 / 52.0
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
            // Cada vez más deprisa.
            self.remate = match (jugada, p.remata) {
                (Jugada::Robar, true) => 0.035,
                (Jugada::Robar, false) => 0.12,
                (_, true) => (0.16 - p.van as f32 * 0.004).max(0.055),
                (_, false) => 0.30,
            };
            if !self.jugar(jugada) {
                self.piloto = None;
            }
        } else if self.empezada && self.ajustes.esta(Interruptor::Subir) && !self.sube_quieto {
            let mesa = self.partida.mesa();
            let arriba = |de: Sitio| match de {
                Sitio::Columna(i) => mesa.columnas[i].vistas.last(),
                _ => mesa.descarte.last(),
            };
            let segura = |de: &Sitio| arriba(*de).is_some_and(|c| self.partida.segura(*c));
            let sitios = (0..7).map(Sitio::Columna).chain([Sitio::Descarte]);
            if let Some(jugada) = sitios.filter(segura).find_map(|de| self.partida.a_base(de)) {
                self.jugar(jugada);
                self.remate = 0.16;
            }
        }
    }

    pub(crate) fn suena(&mut self, sonido: Sonido, x: f32) {
        self.sonidos.push((sonido, x / self.tam.0 * 2.0 - 1.0));
    }

    /// Las cartas que se cogerían ahora mismo: se despegan un poco y se encienden.
    fn bajo_el_raton(&self) -> u64 {
        if self.arrastre.is_some() || self.fiesta.is_some() || self.orden_en(self.raton).is_some() {
            return 0;
        }
        if self.dentro(self.raton, self.sitio_mazo(0)) {
            return self.partida.mesa().mazo.last().map_or(0, |c| 1 << c.indice());
        }
        self.cogible(self.raton).map_or(0, |(_, cartas)| cartas.iter().fold(0, |bits, c| bits | 1 << c.indice()))
    }

    fn mover_fichas(&mut self, dt: f32) -> bool {
        let mut movido = false;
        let realzadas = self.realzadas();
        let tocadas = self.bajo_el_raton();
        let guino = if self.guino > 0.0 { self.de_la_pista(self.proxima()) } else { 0 };
        let mut llegan = Vec::new();
        for i in 0..52 {
            let cogida = self.arrastre.as_ref().and_then(|a| {
                let k = a.cartas.iter().position(|c| c.indice() == i)?;
                a.movido.then_some((k, a.agarre))
            });
            let u = self.u;
            let raton = self.raton;
            let f = &mut self.fichas[i];
            let en = |bits: u64| bits & 1 << i != 0;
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
            let (a, k, meta_alza) = match cogida {
                // Las de abajo van un poco por detrás, como una tira que cuelga.
                Some((n, g)) => {
                    let a = (raton.0 - g.0, raton.1 - g.1 + n as f32 * ESCALON_VISTA * u);
                    (a, 1700.0 / (1.0 + n as f32 * 0.50), 1.0)
                }
                None => (
                    f.a,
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
            if cogida.is_none() && (a.0 - f.x).abs() + (a.1 - f.y).abs() < 0.7 * u {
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
    fn de_la_pista(&self, jugada: Option<Jugada>) -> u64 {
        let mesa = self.partida.mesa();
        let una = |c: Option<&Carta>| c.map_or(0, |c| 1 << c.indice());
        match jugada {
            Some(Jugada::Robar) => una(mesa.mazo.last()),
            Some(Jugada::Mover { de, a, cuantas }) => {
                let v = self.pila(de);
                v[v.len().saturating_sub(cuantas)..]
                    .iter()
                    .fold(una(self.pila(a).last()), |bits, c| bits | 1 << c.indice())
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
    fn realzadas(&self) -> u64 {
        let bits = self.de_la_pista(self.pista.as_ref().map(|p| p.jugada));
        match self.caida() {
            Some(Jugada::Mover { a, .. }) => bits | self.pila(a).last().map_or(0, |c| 1 << c.indice()),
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
        if !self.partida.jugar(jugada) {
            return false;
        }
        self.empezada = true;
        self.turno += 1;
        (self.pista, self.guino, self.quieto) = (None, 0.0, 0.0);
        (self.sin_guardar, self.sube_quieto) = (Some(0.0), false);
        if self.piloto.is_none() {
            (self.aviso, self.por_confirmar) = (None, None);
        }
        // Si va por el camino que ya se conocía, sigue habiendo salida.
        let sabido = match &mut self.salida {
            Some(Salida::Si(jugadas)) if jugadas.first() == Some(&jugada) => {
                jugadas.remove(0);
                true
            }
            _ => self.partida.ganada(),
        };
        if !sabido {
            (self.salida, self.pendiente) = (None, true);
        }
        self.camino.truncate(self.partida.jugadas());
        self.camino.push(if sabido { Visto::Si } else { Visto::Nada });
        self.recolocar();
        match (jugada, en_mano) {
            (Jugada::Mover { a: Sitio::Base(_), .. }, Some(c)) => {
                self.fichas[c.indice()].suena = Some(Sonido::Base(c.valor()));
            }
            (_, Some(c)) => self.fichas[c.indice()].suena = Some(Sonido::Carta),
            _ => self.suena(Sonido::Vuelta, self.columna_x(0)),
        }
        self.mirar_si_se_acaba();
        true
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
        let sabida = || match &self.salida {
            Some(Salida::Si(j)) if self.partida.mesa().tapadas() == 0 && !j.is_empty() => Some(j.clone()),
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
        match &self.salida {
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
            Some(Salida::Dudosa) => self.avisar("No encuentro cómo acabarla desde aquí"),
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
        Some(Pregunta { turno: self.turno, hondo, mesa, robar: self.partida.reglas.robar })
    }

    pub fn respuesta(&mut self, turno: u64, hondo: usize, salida: Salida) {
        if turno != self.turno {
            return;
        }
        if let Some(v) = self.camino.get_mut(hondo) {
            *v = Visto::de(&salida);
        }
        let ahora = hondo == self.partida.jugadas();
        if ahora {
            self.salida = Some(salida);
            if self.lista.is_none() {
                self.lista = self.como_acabarla();
            }
            if std::mem::take(&mut self.piloto_espera) {
                return self.resolver();
            }
        }
        if self.salida == Some(Salida::No) {
            self.contar_que_no();
        }
    }

    /// Dice que ya no se puede ganar y cuánto hay que deshacer. Si aún no se sabe, lo pregunta.
    pub(crate) fn contar_que_no(&mut self) {
        let ahora = self.partida.jugadas();
        for hondo in (0..ahora).rev() {
            match self.camino[hondo] {
                Visto::Si => {
                    let n = ahora - hondo;
                    let hace = if n == 1 { "con la jugada anterior".into() } else { format!("hace {n} jugadas") };
                    let texto = format!("Desde aquí ya no se puede ganar; {hace} sí.");
                    return self.avisar_con(texto, "Volver ahí", Orden::Volver(n), 12.0);
                }
                Visto::Nada => {
                    self.atras = Some(hondo);
                    return;
                }
                Visto::No | Visto::Dudosa => {}
            }
        }
        self.avisar_con("Esta partida ya no tiene salida".into(), "Otra", Orden::Nueva, 8.0);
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
                self.numero.clear();
                self.abrir(Capa::Panel(panel));
            }
            O::Mes(cuanto) => {
                let otro = self.mes.mas(cuanto);
                if otro.dias().0 <= marcas::hoy() {
                    self.mes = otro;
                }
            }
            O::Nueva => {
                if self.seguro(orden) {
                    self.cerrar();
                    let desde = self.azar.siguiente() % 1_000_000_000;
                    self.repartir(desde);
                }
            }
            O::Repetir => {
                if self.seguro(orden) {
                    self.cerrar();
                    let (numero, dia) = (self.partida.numero, self.dia);
                    self.empezar(numero, None, dia);
                }
            }
            O::Dia(dia) => {
                if dia <= marcas::hoy() && self.seguro(orden) {
                    self.cerrar();
                    let (numero, jugadas) = con_salida(marcas::numero_del_dia(dia), self.ajustes.robar);
                    self.empezar(numero, Some(Salida::Si(jugadas)), Some(dia));
                }
            }
            O::Numero => {
                let Ok(numero) = self.numero.parse() else { return };
                if self.seguro(orden) {
                    self.cerrar();
                    let mesa = Partida::new(numero, self.ajustes.reglas());
                    let salida = buscar(mesa.mesa(), self.ajustes.robar, LIMITE);
                    let mala = !matches!(salida, Salida::Si(_));
                    self.empezar(numero, Some(salida), None);
                    if mala {
                        self.avisar("Aviso: no he encontrado cómo ganar esta");
                    }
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
                } else if self.salida == Some(Salida::No) {
                    self.contar_que_no();
                } else if !self.partida.ganada() {
                    let n = self.partida.mesa().tapadas();
                    let quedan =
                        if n == 1 { "Queda 1 carta tapada".into() } else { format!("Quedan {n} cartas tapadas") };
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
                self.jugar(Jugada::Robar);
            }
            O::Todo => {
                while let Some(jugada) = self.subir_una() {
                    self.jugar(jugada);
                }
            }
            O::BorrarMarcas => {
                if self.por_confirmar.take() == Some(orden) {
                    self.marcas = Marcas { dias: self.marcas.dias.clone(), ..Marcas::default() };
                    self.marcas.guardar(&self.carpeta);
                    self.avisar("Marcas a cero");
                } else {
                    self.avisar_con("Se borrarán todas las marcas".into(), "Borrar", orden, 6.0);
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
        (self.salida, self.pendiente, self.sube_quieto, self.sin_guardar) = (None, true, true, Some(0.0));
        self.camino.truncate(self.partida.jugadas() + 1);
        self.lista = self.partida.completar();
        self.ofrecida = self.lista.is_some();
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

    pub fn avisar(&mut self, texto: &str) {
        self.por_confirmar = None;
        self.aviso = Some(Aviso { texto: texto.to_owned(), boton: None, queda: 3.2, lleva: 0.0 });
    }

    pub(crate) fn avisar_con(&mut self, texto: String, boton: &'static str, orden: Orden, dura: f32) {
        self.por_confirmar = None;
        self.aviso = Some(Aviso { texto, boton: Some((boton, orden)), queda: dura, lleva: 0.0 });
    }

    fn subir_una(&self) -> Option<Jugada> {
        (0..7).map(Sitio::Columna).chain([Sitio::Descarte]).find_map(|de| self.partida.a_base(de))
    }

    fn ganar(&mut self) {
        self.fiesta = Some(0.0);
        self.cual_fiesta = self.azar.hasta(2) as u8;
        self.piloto = None;
        self.carpeta.borrar(PARTIDA);
        self.sin_guardar = None;
        self.suena(Sonido::Victoria, self.tam.0 / 2.0);
        if self.ayudada {
            let lineas = vec!["La he acabado yo: no cuenta en tus marcas".to_owned()];
            self.resumen = Some(Resumen { titulo: "Resuelta", lineas });
            return;
        }
        let robar = self.partida.reglas.robar;
        let puntos = (self.partida.reglas.puntos == Puntos::Normal).then_some(self.partida.puntos().max(0) as u32);
        let mejoras = self.marcas.gana(robar, self.partida.segundos(), puntos, self.partida.jugadas() as u32);
        let mut lineas: Vec<String> = mejoras.into_iter().map(str::to_owned).collect();
        if let Some(dia) = self.dia {
            self.marcas.dias.insert(dia);
            let seguidos = self.marcas.dias_seguidos(marcas::hoy());
            lineas.push(match seguidos {
                0 | 1 => format!("Partida del {} ganada", marcas::dia_escrito(dia)),
                n => format!("{n} días seguidos con la partida del día"),
            });
        }
        let racha = self.marcas.de[usize::from(robar == 3)].racha;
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
        p.0 >= en.0 && p.0 < en.0 + ANCHO * self.u && p.1 >= en.1 && p.1 < en.1 + ALTO * self.u
    }

    /// Qué se cogería al pulsar ahí: el sitio y las cartas.
    fn cogible(&self, p: (f32, f32)) -> Option<(Sitio, Vec<Carta>)> {
        let mesa = self.partida.mesa();
        let toca = |c: &Carta| self.dentro(p, self.fichas[c.indice()].a);
        for (i, columna) in mesa.columnas.iter().enumerate() {
            if let Some(k) = columna.vistas.iter().rposition(toca) {
                return Some((Sitio::Columna(i), columna.vistas[k..].to_vec()));
            }
        }
        if let Some(c) = mesa.descarte.last().filter(|c| toca(c)) {
            return Some((Sitio::Descarte, vec![*c]));
        }
        let base = |i: usize| mesa.bases[i].last().filter(|c| toca(c)).map(|c| (Sitio::Base(i), vec![*c]));
        (0..4).find_map(base)
    }

    /// Dónde caería lo que se lleva en la mano: el sitio permitido que más tapa.
    pub(crate) fn caida(&self) -> Option<Jugada> {
        let a = self.arrastre.as_ref().filter(|a| a.movido)?;
        let (x, y) = (self.raton.0 - a.agarre.0, self.raton.1 - a.agarre.1);
        let sitios = (0..7).map(Sitio::Columna).chain((0..4).map(Sitio::Base));
        let tapado = |sitio: Sitio| {
            let arriba = self.pila(sitio).last();
            let en = arriba.map_or_else(|| self.sitio_hueco(sitio), |c| self.fichas[c.indice()].a);
            let ancho = (ANCHO * self.u - (x - en.0).abs()).max(0.0);
            ancho * (ALTO * self.u - (y - en.1).abs()).max(0.0)
        };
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
        let sabida = match &self.salida {
            Some(Salida::Si(jugadas)) => jugadas.first().copied(),
            _ => None,
        };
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
            (0..7)
                .filter(|&i| mesa.columnas[i].vistas.is_empty() != con_cartas && (con_cartas || sirve_hueco))
                .map(|i| Jugada::Mover { de, a: Sitio::Columna(i), cuantas })
                .find(|j| self.partida.vale(*j))
        };
        base.or(sabida).or_else(|| columna(true)).or_else(|| columna(false))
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
        if self.dentro(p, self.sitio_mazo(0)) {
            return self.orden(Orden::Mazo);
        }
        let Some((de, cartas)) = self.cogible(p) else { return };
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
                None => {
                    a.cartas.iter().for_each(|c| self.fichas[c.indice()].tiembla = 0.32);
                    self.suena(Sonido::Fallo, self.raton.0);
                }
            }
        }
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
                    && (self.dentro(self.raton, self.sitio_mazo(0)) && self.partida.vale(Jugada::Robar)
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
