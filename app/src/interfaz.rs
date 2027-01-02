//! Todo lo que no son cartas: la barra de arriba con sus menús, la de abajo, los avisos y los paneles.
//! Se vuelve a componer en cada cuadro; las zonas que se pulsan salen de la misma cuenta que lo que se pinta.

use crate::ajustes::Interruptor as I;
use crate::arte::{icono, Baraja, Dibujo, Fichas, Mesa, Peso, MUESTRA};
use crate::cuadro::{Caja, Clase, Cosa, Cuadro, Pieza, Texto, Zona, BASE};
use crate::escena::{Escena, Orden};
use crate::guia::Guiado;
use crate::juego::{Juego, MODOS};
use crate::mahjong::{pintar_ficha, sombra_de_ficha, torre_de_muestra, Aspecto};
use crate::marcas::{self, Marca};
use crate::marco::{Boton, Zonas};
use crate::minas::{pintar_casilla, Vista};
use crate::mundo3::Material;
use crate::{NOMBRE, VERSION};
use nucleo::damas;
use nucleo::mahjong::{Ficha, Forma};
use nucleo::minas::Nivel;
use nucleo::partida::{Puntos, Reglas};
use nucleo::salida::Salida;
use nucleo::tintero;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Panel {
    Aspecto,
    Marcas,
    Dias,
    Ayuda,
    Acerca,
    Numero,
    /// Las medidas de un Buscaminas hecho por uno.
    Medidas,
    /// Con qué torre se juega al Mahjong.
    Torres,
    /// Contra quién se juega, en los de tablero.
    Rival,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Capa {
    Menu(usize),
    Panel(Panel),
}

/// Una tecla de las que mueven menús y paneles.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tecla {
    Arriba,
    Abajo,
    Izquierda,
    Derecha,
    Entrar,
    Escape,
    Borrar,
    Cifra(char),
}

pub(crate) const MARFIL: [f32; 3] = [0.98, 0.95, 0.87];
pub(crate) const ORO: [f32; 3] = [0.96, 0.79, 0.45];
const NOCHE: [f32; 3] = [0.09, 0.07, 0.04];
pub(crate) const BLANCO: [f32; 3] = [1.0, 1.0, 1.0];

const TITULOS: [(&str, Orden); 4] = [
    ("Juego", Orden::Menu(0)),
    ("Opciones", Orden::Menu(1)),
    ("Aspecto", Orden::Panel(Panel::Aspecto)),
    ("Ayuda", Orden::Menu(2)),
];
/// Las reglas de las damas, como se cuentan en el menú.
const REGLAS: [(damas::Reglas, &str); 2] = [
    (damas::Reglas::Espanolas, "Reglas españolas: la dama corre"),
    (damas::Reglas::Inglesas, "Reglas inglesas: la dama va de una en una"),
];

/// Contra quién se puede jugar en los de tablero: el nivel, cómo sale en el menú, en corto y qué se puede esperar.
fn rivales_de(juego: Juego) -> &'static [(u8, &'static str, &'static str, &'static str)] {
    match juego {
        Juego::Ajedrez => &[
            (1, "Contra un principiante", "Principiante", "Para empezar: se despista a menudo."),
            (2, "Contra uno fácil", "Fácil", "Ve lo evidente, pero se le escapan cosas."),
            (3, "Contra uno normal", "Normal", "Piensa unas cuantas jugadas por delante."),
            (4, "Contra uno difícil", "Difícil", "Juega bien y no perdona un descuido."),
            (5, "Contra un maestro", "Maestro", "Todo lo bien que sabe. Se toma su tiempo."),
            (
                0,
                "Contra otra persona",
                "Otra persona",
                "Os turnáis y el tablero se gira solo. No cuenta en tus marcas.",
            ),
        ],
        Juego::Damas => &[
            (1, "Contra uno fácil", "Fácil", "Se despista a menudo."),
            (2, "Contra uno normal", "Normal", "Ve venir lo que te quieres comer."),
            (3, "Contra uno difícil", "Difícil", "Calcula a fondo y no regala ninguna."),
        ],
        _ => &[
            (1, "Contra uno fácil", "Fácil", "Se equivoca a menudo."),
            (2, "Contra uno normal", "Normal", "Juega con cabeza."),
            (3, "Contra uno difícil", "Difícil", "Mira también todo lo que puedes contestarle."),
        ],
    }
}

const MAC: bool = cfg!(target_os = "macos");
const DESHACER: &str = if MAC { "Cmd+Z" } else { "Ctrl+Z" };
const REHACER: &str = if MAC { "Mayús+Cmd+Z" } else { "Ctrl+Y" };

pub(crate) fn con(color: [f32; 3], a: f32) -> [f32; 4] {
    [color[0], color[1], color[2], a]
}

/// 1234567 → «1.234.567»
pub(crate) fn miles(n: i64) -> String {
    let cifras = n.unsigned_abs().to_string();
    let mut texto = if n < 0 { String::from("−") } else { String::new() };
    for (i, c) in cifras.chars().enumerate() {
        if i > 0 && (cifras.len() - i).is_multiple_of(3) {
            texto.push('.');
        }
        texto.push(c);
    }
    texto
}

pub(crate) fn reloj(s: u32) -> String {
    format!("{}:{:02}", s / 60, s % 60)
}

pub(crate) fn cuantas(n: i64, una: &str, varias: &str) -> String {
    format!("{} {}", miles(n), if n.abs() == 1 { una } else { varias })
}

struct Linea {
    texto: String,
    tecla: &'static str,
    orden: Orden,
    marcada: Option<bool>,
    activa: bool,
}

fn linea(texto: impl Into<String>, tecla: &'static str, orden: Orden) -> Option<Linea> {
    Some(Linea { texto: texto.into(), tecla, orden, marcada: None, activa: true })
}

fn si(linea: Option<Linea>, activa: bool) -> Option<Linea> {
    linea.map(|l| Linea { activa, ..l })
}

fn con_marca(texto: &str, tecla: &'static str, orden: Orden, marcada: bool) -> Option<Linea> {
    linea(texto, tecla, orden).map(|l| Linea { marcada: Some(marcada), ..l })
}

/// Con qué se dibuja: recuerda la transparencia y si se puede pulsar.
pub(crate) struct Pluma<'a> {
    pub e: &'a Escena,
    pub c: &'a mut Cuadro,
    pub opaca: f32,
    viva: bool,
    pub baja: f32,
}

impl Pluma<'_> {
    pub(crate) fn pieza(&mut self, caja: Caja, pieza: Pieza) {
        let (x, y) = caja.centro();
        let medio = (caja.w / 2.0, caja.h / 2.0);
        self.c.pieza(Pieza { centro: (x, y + self.baja), medio, opaca: pieza.opaca * self.opaca, ..pieza });
    }

    pub(crate) fn liso(&mut self, caja: Caja, radio: f32, tinte: [f32; 4]) {
        self.pieza(caja, Pieza { clase: Clase::Liso, radio, tinte, ..BASE });
    }

    pub(crate) fn borde(&mut self, caja: Caja, radio: f32, grosor: f32, tinte: [f32; 4]) {
        self.pieza(caja, Pieza { clase: Clase::Liso, radio, tinte, realce: grosor, ..BASE });
    }

    /// Una lámina de cristal ahumado con su sombra.
    pub(crate) fn cristal(&mut self, caja: Caja, radio: f32, sombra: f32) {
        let baja = Caja { y: caja.y + sombra * 0.45, ..caja };
        self.pieza(baja, Pieza { clase: Clase::Sombra, radio: sombra, tinte: [0.0, 0.0, 0.0, 0.55], ..BASE });
        let (r, g, b) = self.e.fondo().sombra();
        let tinte = [r, g, b].map(|c| c as f32 / 255.0 * 1.25);
        self.pieza(caja, Pieza { clase: Clase::Barra, radio, realce: 1.0, tinte: con(tinte, 0.52), ..BASE });
    }

    pub(crate) fn ancho(&self, texto: &str, cuerpo: f32, peso: Peso) -> f32 {
        self.e.letras.ancho(texto, cuerpo, peso)
    }

    /// `y` es el centro de la línea.
    pub(crate) fn texto(&mut self, texto: &str, x: f32, y: f32, cuerpo: f32, peso: Peso, color: [f32; 4]) {
        let color = [color[0], color[1], color[2], color[3] * self.opaca];
        let en = (x, y + cuerpo * 0.355 + self.baja);
        self.c.cosas.push(Cosa::Texto(Texto { texto: texto.to_owned(), cuerpo, peso, en, color, escala: 1.0 }));
    }

    pub(crate) fn al_centro(&mut self, texto: &str, x: f32, y: f32, cuerpo: f32, peso: Peso, color: [f32; 4]) {
        let ancho = self.ancho(texto, cuerpo, peso);
        self.texto(texto, x - ancho / 2.0, y, cuerpo, peso, color);
    }

    pub(crate) fn a_la_derecha(&mut self, texto: &str, x: f32, y: f32, cuerpo: f32, peso: Peso, color: [f32; 4]) {
        let ancho = self.ancho(texto, cuerpo, peso);
        self.texto(texto, x - ancho, y, cuerpo, peso, color);
    }

    pub(crate) fn icono(&mut self, icono: char, centro: (f32, f32), cuerpo: f32, color: [f32; 4]) {
        self.texto(&icono.to_string(), centro.0 - cuerpo * 0.625, centro.1, cuerpo, Peso::Fuerte, color);
    }

    pub(crate) fn programa(&mut self, x: f32, y: f32, lado: f32) {
        let texto = Texto {
            texto: Dibujo::Icono.nombre().into(),
            cuerpo: lado,
            peso: Peso::Dibujo,
            en: (x, y + self.baja),
            color: [1.0, 1.0, 1.0, self.opaca],
            escala: 1.0,
        };
        self.c.cosas.push(Cosa::Texto(texto));
    }

    pub(crate) fn lineas(&self, texto: &str, ancho: f32, cuerpo: f32, peso: Peso) -> Vec<String> {
        let mut lineas = vec![String::new()];
        for palabra in texto.split(' ') {
            let ultima = lineas.last_mut().expect("siempre hay una");
            let junta = if ultima.is_empty() { palabra.to_owned() } else { format!("{ultima} {palabra}") };
            if ultima.is_empty() || self.ancho(&junta, cuerpo, peso) <= ancho {
                *ultima = junta;
            } else {
                lineas.push(palabra.to_owned());
            }
        }
        lineas
    }

    /// Escribe a lo ancho que haya y devuelve por dónde va.
    pub(crate) fn parrafo(&mut self, texto: &str, x: f32, y: f32, ancho: f32, cuerpo: f32, color: [f32; 4]) -> f32 {
        let lineas = self.lineas(texto, ancho, cuerpo, Peso::Medio);
        for (i, l) in lineas.iter().enumerate() {
            self.texto(l, x, y + i as f32 * cuerpo * 1.45, cuerpo, Peso::Medio, color);
        }
        y + lineas.len() as f32 * cuerpo * 1.45
    }

    fn sobre(&self, caja: Caja) -> bool {
        self.viva && caja.tiene(self.e.raton)
    }

    /// Apunta un sitio que se puede pulsar. Devuelve si el ratón está encima.
    pub(crate) fn zona(&mut self, caja: Caja, orden: Orden) -> bool {
        if self.viva {
            self.c.zonas.push(Zona { caja, orden });
        }
        self.sobre(caja)
    }

    pub(crate) fn boton(&mut self, caja: Caja, texto: &str, cuerpo: f32, orden: Orden, principal: bool) {
        let sobre = self.zona(caja, orden);
        let radio = caja.h / 2.0;
        if principal {
            self.liso(caja, radio, con(ORO, if sobre { 1.0 } else { 0.90 }));
        } else {
            self.liso(caja, radio, con(BLANCO, if sobre { 0.20 } else { 0.10 }));
        }
        let (x, y) = caja.centro();
        self.al_centro(texto, x, y, cuerpo, Peso::Fuerte, if principal { con(NOCHE, 1.0) } else { con(MARFIL, 1.0) });
    }
}

struct Mando {
    orden: Orden,
    icono: char,
    texto: &'static str,
    activo: bool,
    oro: bool,
}

/// Algo que se cuenta en la barra de abajo.
pub(crate) struct Dato {
    pub que: &'static str,
    pub cuanto: String,
    /// Lo más largo que puede ser, para que nada baile al crecer los números.
    pub molde: &'static str,
}

/// Cómo ha quedado repartida la barra de abajo: los botones a la izquierda y las cuentas a la derecha.
struct Mandos {
    botones: Vec<(Mando, Caja, bool)>,
    datos: Vec<(Dato, Caja)>,
    con_nombres: bool,
    caja: Caja,
}

impl Escena {
    /// Qué se haría al pulsar ahí, si hay algo que no sean cartas.
    pub(crate) fn orden_en(&self, p: (f32, f32)) -> Option<Orden> {
        if p.0 < 0.0 {
            return None;
        }
        if self.de_paso() {
            return Some(Orden::Nada);
        }
        let mut c = Cuadro::default();
        self.interfaz(&mut c);
        c.zonas.iter().rev().find(|z| z.caja.tiene(p)).map(|z| z.orden)
    }

    /// Lo que la ventana tiene que saber de la barra de arriba.
    pub fn zonas_de_ventana(&self) -> Zonas {
        let boton = 46.0 * self.escala;
        let hasta = self.tam.0 - if self.ventana_propia { boton * 3.0 } else { 0.0 };
        Zonas {
            alto: self.cima,
            desde: self.titulos().last().map_or(0.0, |t| t.1.x + t.1.w),
            hasta: self.pildora().map_or(hasta, |p| p.x),
            propios: self.ventana_propia,
            boton,
            borde: 5.0 * self.escala,
            // Con un menú abierto, pulsar en la barra lo cierra en lugar de mover la ventana.
            libre: self.capa_abierta && matches!(self.capa, Some(Capa::Menu(_))),
        }
    }

    pub(crate) fn interfaz(&self, c: &mut Cuadro) {
        // Un panel tapa lo demás; un menú deja pasar de uno a otro.
        let en_panel = self.capa_abierta && matches!(self.capa, Some(Capa::Panel(_)));
        let mut p = Pluma { e: self, c, opaca: 1.0, viva: !self.capa_abierta, baja: 0.0 };
        if self.se_ve_el_inicio() {
            p.inicio();
        } else if self.guia.is_some() {
            p.guia();
        } else {
            p.abajo();
        }
        if let Some(o) = self.otro.as_ref().filter(|_| !self.se_ve_el_inicio() && self.fiesta.is_none()) {
            o.letreros(&self.ventana(), &mut p);
        }
        p.telon();
        p.viva = !en_panel;
        p.arriba();
        p.viva = !en_panel;
        if self.fiesta.is_some_and(|t| t > 0.8) && !self.se_ve_el_inicio() {
            p.final_feliz();
        }
        if let Some(capa) = self.capa.filter(|_| self.capa_abierta || self.apertura > 0.0) {
            p.c.cortar();
            p.viva = self.capa_abierta;
            p.opaca = self.apertura;
            p.baja = (1.0 - self.apertura).powi(2) * -10.0 * self.escala;
            if self.capa_abierta {
                // Fuera se cierra. En un menú, la barra de arriba se queda como está.
                let y = if matches!(capa, Capa::Menu(_)) { self.cima } else { 0.0 };
                p.zona(Caja::new(0.0, y, self.tam.0, self.tam.1 - y), Orden::Cerrar);
            }
            match capa {
                Capa::Menu(i) => p.menu(i),
                Capa::Panel(panel) => p.panel(panel),
            }
        }
        p = Pluma { e: self, c: p.c, opaca: 1.0, viva: true, baja: 0.0 };
        p.aviso();
    }

    /// El botón de la barra de arriba cuando hay una versión nueva. Si no cabe, queda la línea del menú Ayuda.
    fn pildora(&self) -> Option<Caja> {
        self.nueva.as_ref()?;
        let e = self.escala;
        let fin = self.tam.0 - if self.ventana_propia { 46.0 * 3.0 * e } else { 0.0 } - 10.0 * e;
        let (w, h) = (self.letras.ancho("Actualizar", 12.5 * e, Peso::Fuerte) + 22.0 * e, self.cima * 0.62);
        let menus = self.titulos().last().map_or(0.0, |t| t.1.x + t.1.w);
        (fin - w > menus + 8.0 * e).then(|| Caja::new(fin - w, (self.cima - h) / 2.0, w, h))
    }

    fn titulos(&self) -> Vec<(usize, Caja)> {
        let e = self.escala;
        let mut x = if self.semaforo { 80.0 } else { 40.0 } * e;
        let mut cajas = Vec::new();
        // En el menú de juegos no hay una mesa a la que cambiarle el aspecto.
        for (i, (texto, _)) in TITULOS.iter().enumerate().filter(|(i, _)| !self.en_inicio || *i != 2) {
            let w = self.letras.ancho(texto, 13.5 * e, Peso::Medio) + 20.0 * e;
            cajas.push((i, Caja::new(x, self.cima * 0.15, w, self.cima * 0.7)));
            x += w;
        }
        cajas
    }

    fn lineas_del_menu(&self, i: usize) -> Vec<Option<Linea>> {
        let a = &self.ajustes;
        let interruptor = |texto, tecla, i| con_marca(texto, tecla, Orden::Interruptor(i), a.esta(i));
        let con_cartas = self.con_columnas();
        let al_abrir = || interruptor("Empezar por el menú de juegos", "", I::Inicio);
        let nuevas = || {
            self.actualizable.then(|| {
                let texto = if self.con_paquete { "Avisar de las versiones nuevas" } else { "Actualizarse sola" };
                interruptor(texto, "", I::Nuevas)
            })
        };
        let version = || match &self.nueva {
            Some(version) => linea(format!("Actualizar a la {version}"), "", Orden::Actualizar),
            None => si(linea("Buscar una versión nueva", "", Orden::BuscarNueva), self.actualizable),
        };
        let acerca_de = || linea(format!("Acerca de {NOMBRE}"), "", Orden::Panel(Panel::Acerca));
        if self.en_inicio {
            return match i {
                0 => {
                    let juegos = Juego::TODOS.into_iter().zip(["1", "2", "3", "4", "5", "6", "7", "8", "9", "0", ""]);
                    let juegos = juegos.map(|(j, tecla)| linea(j.nombre(), tecla, Orden::Juego(j)));
                    juegos.chain([None, linea("Salir", "", Orden::Salir)]).collect()
                }
                1 => {
                    let fijas = [al_abrir(), interruptor("Sonido", "", I::Sonido), None];
                    let fijas = fijas.into_iter().chain([linea("Pantalla completa", "F11", Orden::Pantalla)]);
                    fijas.chain(nuevas()).collect()
                }
                _ => vec![version(), acerca_de()],
            };
        }
        if self.guia.is_some() {
            return match i {
                0 => vec![
                    linea("Menú de juegos", "J", Orden::Inicio),
                    None,
                    linea("Salir de la guía y jugar", "N", Orden::Guia(Guiado::Sale)),
                    linea("Empezar la guía otra vez", "R", Orden::Guia(Guiado::Empieza(self.juego()))),
                    None,
                    linea("Salir", "", Orden::Salir),
                ],
                1 => {
                    let fijas = [interruptor("Sonido", "S", I::Sonido), al_abrir(), None];
                    fijas.into_iter().chain([linea("Pantalla completa", "F11", Orden::Pantalla)]).collect()
                }
                _ => vec![linea("Cómo se juega", "F1", Orden::Panel(Panel::Ayuda)), version(), acerca_de()],
            };
        }
        match i {
            0 => {
                let mut lineas = vec![
                    linea("Menú de juegos", "J", Orden::Inicio),
                    None,
                    linea("Nueva partida", "N", Orden::Nueva),
                    linea("Repetir esta partida", "R", Orden::Repetir),
                    linea("Partida del día", "D", Orden::Dia(marcas::hoy())),
                    linea("Calendario…", "", Orden::Panel(Panel::Dias)),
                ];
                // En el ajedrez y las damas se empieza siempre igual.
                if !matches!(self.juego(), Juego::Ajedrez | Juego::Damas) {
                    lineas.push(linea("Elegir número…", "", Orden::Panel(Panel::Numero)));
                }
                lineas.push(None);
                // En los demás no se deshace nada.
                if let Some((atras, adelante)) = self.vuelve() {
                    lineas.extend([
                        si(linea("Deshacer", DESHACER, Orden::Deshacer), atras),
                        si(linea("Rehacer", REHACER, Orden::Rehacer), adelante),
                        None,
                    ]);
                }
                lineas
                    .extend([linea("Mis marcas…", "E", Orden::Panel(Panel::Marcas)), linea("Salir", "", Orden::Salir)]);
                lineas
            }
            1 => {
                let subir = interruptor("Subir solas las que ya no hacen falta", "", I::Subir);
                let puntos = |texto, p| con_marca(texto, "", Orden::Puntos(p), a.puntos == p);
                let palos = |texto, n| con_marca(texto, "", Orden::Palos(n), a.palos == n);
                let (propias, subir) = match self.juego() {
                    Juego::Solitario => (
                        vec![
                            con_marca("Robar de una en una", "", Orden::Robar(1), a.robar == 1),
                            con_marca("Robar de tres en tres", "", Orden::Robar(3), a.robar == 3),
                            None,
                            puntos("Puntuación normal", Puntos::Normal),
                            puntos("Puntuación de Las Vegas", Puntos::Vegas),
                            puntos("Sin puntos", Puntos::Ninguno),
                            None,
                            interruptor("Jugar con reloj", "", I::Reloj),
                            si(interruptor("Juntar las fichas de Las Vegas", "", I::Hucha), a.puntos == Puntos::Vegas),
                        ],
                        Some(subir),
                    ),
                    Juego::CartaBlanca => (vec![], Some(subir)),
                    Juego::Buscaminas => {
                        let nivel = |texto, n| con_marca(texto, "", Orden::Nivel(n), a.nivel == n);
                        let con_bandera = self.minas.as_ref().is_some_and(|t| t.con_bandera);
                        let propias = vec![
                            nivel("Fácil: 9 × 9, 10 minas", Nivel::Principiante),
                            nivel("Medio: 16 × 16, 40 minas", Nivel::Intermedio),
                            nivel("Difícil: 30 × 16, 99 minas", Nivel::Experto),
                            con_marca("A medida…", "", Orden::Panel(Panel::Medidas), a.nivel.puesto().is_none()),
                            None,
                            interruptor("Poner también interrogaciones", "", I::Dudas),
                            con_marca("El botón izquierdo pone banderas", "B", Orden::Bandera, con_bandera),
                        ];
                        (propias, None)
                    }
                    Juego::Corazones | Juego::Picas => {
                        let rivales = |texto, si| con_marca(texto, "", Orden::Rivales(si), a.listos == si);
                        (vec![rivales("Rivales tranquilos", false), rivales("Rivales listos", true)], None)
                    }
                    Juego::Mahjong => {
                        let apagar = interruptor("Oscurecer las que no se pueden coger", "", I::Apagar);
                        (vec![linea("Elegir la torre…", "", Orden::Panel(Panel::Torres)), apagar], None)
                    }
                    Juego::Tintero => {
                        let nivel = |n: tintero::Nivel| con_marca(n.nombre(), "", Orden::Tinta(n), a.tinta == n);
                        (tintero::Nivel::TODOS.into_iter().map(nivel).collect(), None)
                    }
                    juego if juego.en_tres() => {
                        let rival =
                            |(n, texto): (u8, &'static str)| con_marca(texto, "", Orden::Rival(n), a.rival() == n);
                        let claras = |texto, si| con_marca(texto, "", Orden::Claras(si), a.con_claras() == si);
                        let mut propias = Vec::new();
                        if juego == Juego::Damas {
                            propias
                                .extend(REGLAS.map(|(r, texto)| con_marca(texto, "", Orden::Damas(r), a.damas == r)));
                            propias.push(None);
                        }
                        propias.extend(rivales_de(juego).iter().map(|r| rival((r.0, r.1))));
                        propias.push(None);
                        if juego != Juego::Backgammon {
                            propias
                                .extend([claras("Juego con las claras", true), claras("Juego con las oscuras", false)]);
                            propias.push(None);
                        }
                        propias.extend([
                            interruptor("Encender adónde puede ir cada pieza", "", I::Destinos),
                            interruptor("Mirar desde arriba", "V", I::Arriba),
                        ]);
                        (propias, None)
                    }
                    _ => (
                        vec![
                            palos("Un palo: fácil", 1),
                            palos("Dos palos: medio", 2),
                            palos("Cuatro palos: difícil", 4),
                        ],
                        None,
                    ),
                };
                let comunes = [
                    interruptor("Un destello si me quedo parado", "", I::Guinos),
                    interruptor("Sonido", "S", I::Sonido),
                    al_abrir(),
                    None,
                    linea("Pantalla completa", "F11", Orden::Pantalla),
                ];
                let de_cartas = || {
                    let clic = interruptor("Un clic lleva la carta a su sitio", "", I::Clic);
                    let acabar = interruptor("Autocompletar sin preguntar", "", I::Acabar);
                    [Some(clic), subir, Some(acabar)].into_iter().flatten()
                };
                let raya = (!propias.is_empty()).then_some(None);
                let suyas = propias.into_iter().chain(raya);
                let suyas = suyas.chain(con_cartas.then(de_cartas).into_iter().flatten());
                suyas.chain(comunes).chain(nuevas()).collect()
            }
            _ => {
                let guia = Orden::Guia(Guiado::Empieza(self.juego()));
                let mut lineas = vec![linea("Enséñame a jugar", "G", guia), linea("Dame una pista", "H", Orden::Pista)];
                if con_cartas {
                    lineas.extend([
                        si(linea("Autocompletar", "A", Orden::Completar), self.lista.is_some()),
                        si(linea("Acábala tú desde aquí", "", Orden::Resolver), !self.acabada()),
                    ]);
                }
                lineas.extend([None, linea("Cómo se juega", "F1", Orden::Panel(Panel::Ayuda)), version(), acerca_de()]);
                lineas
            }
        }
    }

    /// Las teclas que se quedan los menús y los paneles. Devuelve si la ha usado.
    pub fn teclea(&mut self, tecla: Tecla) -> bool {
        let Some(capa) = self.capa.filter(|_| self.capa_abierta) else {
            return if self.en_inicio { self.teclea_en_inicio(tecla) } else { self.teclea_en_guia(tecla) };
        };
        match (capa, tecla) {
            (_, Tecla::Escape) => self.cerrar(),
            (Capa::Menu(i), Tecla::Izquierda) => self.orden(Orden::Menu((i + 2) % 3)),
            (Capa::Menu(i), Tecla::Derecha) => self.orden(Orden::Menu((i + 1) % 3)),
            (Capa::Menu(i), Tecla::Arriba | Tecla::Abajo) => {
                let lineas = self.lineas_del_menu(i);
                let n = lineas.len();
                let paso = if tecla == Tecla::Abajo { 1 } else { n - 1 };
                let mut en = self.foco.unwrap_or(if paso == 1 { n - 1 } else { 0 });
                for _ in 0..n {
                    en = (en + paso) % n;
                    if lineas[en].as_ref().is_some_and(|l| l.activa) {
                        self.foco = Some(en);
                        break;
                    }
                }
            }
            (Capa::Menu(i), Tecla::Entrar) => {
                let elegida = self.foco.and_then(|f| self.lineas_del_menu(i).into_iter().nth(f).flatten());
                if let Some(l) = elegida {
                    self.elegir(l.orden);
                }
            }
            (Capa::Panel(Panel::Dias), Tecla::Izquierda) => self.orden(Orden::Mes(-1)),
            (Capa::Panel(Panel::Dias), Tecla::Derecha) => self.orden(Orden::Mes(1)),
            (Capa::Panel(Panel::Numero), Tecla::Cifra(c)) if self.numero.len() < 12 => self.numero.push(c),
            (Capa::Panel(Panel::Numero), Tecla::Borrar) => {
                self.numero.pop();
            }
            (Capa::Panel(Panel::Numero), Tecla::Entrar) => self.orden(Orden::Numero),
            (Capa::Panel(Panel::Medidas), Tecla::Arriba) => self.medida = (self.medida + 2) % 3,
            (Capa::Panel(Panel::Medidas), Tecla::Abajo) => self.medida = (self.medida + 1) % 3,
            (Capa::Panel(Panel::Medidas), Tecla::Izquierda) => self.orden(Orden::Medida(self.medida, -1)),
            (Capa::Panel(Panel::Medidas), Tecla::Derecha) => self.orden(Orden::Medida(self.medida, 1)),
            (Capa::Panel(Panel::Medidas), Tecla::Entrar) => self.orden(Orden::Nivel(self.ajustes.propio)),
            (Capa::Panel(Panel::Torres), Tecla::Cifra(c)) => {
                let cual = c.to_digit(10).and_then(|n| Forma::TODAS.get((n as usize).checked_sub(1)?));
                if let Some(&forma) = cual {
                    self.orden(Orden::Forma(forma));
                }
            }
            (Capa::Panel(Panel::Torres), Tecla::Entrar) => self.orden(Orden::Forma(self.ajustes.forma)),
            (Capa::Panel(Panel::Rival), Tecla::Cifra(c)) => {
                let n = c.to_digit(10).unwrap_or(0) as u8;
                if rivales_de(self.juego()).iter().any(|r| r.0 == n) {
                    self.orden(Orden::Rival(n));
                }
            }
            (Capa::Panel(Panel::Rival), Tecla::Entrar) => self.orden(Orden::Empezar),
            (Capa::Panel(_), Tecla::Entrar) => self.cerrar(),
            _ => {}
        }
        true
    }

    /// Lo que pasa al elegir una línea de un menú: las que son de encender y apagar lo dejan abierto.
    fn elegir(&mut self, orden: Orden) {
        if !matches!(
            orden,
            Orden::Interruptor(_)
                | Orden::Robar(_)
                | Orden::Puntos(_)
                | Orden::Palos(_)
                | Orden::Nivel(_)
                | Orden::Rivales(_)
                | Orden::Rival(_)
                | Orden::Claras(_)
                | Orden::Damas(_)
                | Orden::Panel(_)
        ) {
            self.cerrar();
        }
        self.orden(orden);
    }

    /// Al pulsar una zona: igual que con el teclado si es de un menú.
    pub(crate) fn pulsar(&mut self, orden: Orden) {
        let de_menu = self.capa_abierta && matches!(self.capa, Some(Capa::Menu(_)));
        if de_menu && !matches!(orden, Orden::Menu(_) | Orden::Cerrar | Orden::Nada) {
            self.elegir(orden);
        } else {
            self.orden(orden);
        }
    }

    /// «120 puntos», «−52 fichas» o nada, según las reglas.
    fn puntos_escritos(&self) -> Option<String> {
        if !self.con_columnas() {
            return None;
        }
        let puntos = self.partida.puntos() as i64;
        match self.partida.reglas {
            Reglas::Solitario { puntos: Puntos::Ninguno, .. } | Reglas::CartaBlanca => None,
            Reglas::Solitario { puntos: Puntos::Vegas, .. } => {
                Some(cuantas(self.fichas_de_vegas() as i64, "ficha", "fichas"))
            }
            _ => Some(cuantas(puntos, "punto", "puntos")),
        }
    }

    fn cuerpo(&self) -> f32 {
        (1.24 * self.u).clamp(12.5 * self.escala, 18.0 * self.escala)
    }

    /// Lo que se cuenta de esta partida. Lo primero es lo que se ve siempre, quepa lo que quepa.
    fn datos(&self) -> Vec<Dato> {
        let n = |n: usize| miles(n as i64);
        let mut datos = match (&self.minas, &self.otro) {
            (Some(t), _) => vec![Dato { que: "Minas", cuanto: miles(t.campo.quedan() as i64), molde: "−00" }],
            (_, Some(o)) => o.datos(),
            _ => {
                let jugadas = Dato { que: "Jugadas", cuanto: n(self.partida.jugadas()), molde: "000" };
                let puntos = self.partida.puntos() as i64;
                match self.partida.reglas {
                    Reglas::CartaBlanca => {
                        let suben = 52 - self.puestas();
                        vec![Dato { que: "Quedan", cuanto: n(suben), molde: "00" }, jugadas]
                    }
                    Reglas::Solitario { puntos: Puntos::Ninguno, .. } => vec![jugadas],
                    Reglas::Solitario { puntos: Puntos::Vegas, .. } => {
                        let fichas = miles(self.fichas_de_vegas() as i64);
                        vec![Dato { que: "Fichas", cuanto: fichas, molde: "−0.000" }, jugadas]
                    }
                    _ => vec![Dato { que: "Puntos", cuanto: miles(puntos), molde: "00.000" }, jugadas],
                }
            }
        };
        if self.con_tiempo() {
            datos.push(Dato { que: "Tiempo", cuanto: reloj(self.segundos()), molde: "00:00" });
        }
        datos
    }

    fn botones(&self) -> Vec<Vec<Mando>> {
        let sola = self.sola();
        let suena = self.ajustes.esta(I::Sonido);
        let mando = |orden, icono, texto, activo, oro| Mando { orden, icono, texto, activo, oro };
        let hay = !self.acabada();
        let mut partida = vec![mando(Orden::Nueva, icono::NUEVA, "Nueva", true, false)];
        if let Some((atras, adelante)) = self.vuelve() {
            partida.push(mando(Orden::Deshacer, icono::DESHACER, "Deshacer", atras, false));
            partida.push(mando(Orden::Rehacer, icono::REHACER, "", adelante, false));
        }
        let mut ayuda = vec![mando(Orden::Pista, icono::PISTA, "Pista", hay, false)];
        if let Some(t) = &self.minas {
            ayuda.push(mando(Orden::Bandera, icono::BANDERA, "Banderas", hay, hay && t.con_bandera));
        } else if self.con_columnas() {
            let (texto, icono) = if sola { ("Parar", icono::PARAR) } else { ("Autocompletar", icono::SOLA) };
            ayuda.push(mando(Orden::Completar, icono, texto, hay, hay && (sola || self.lista.is_some())));
        }
        let dibujo = if suena { icono::SONIDO } else { icono::MUDO };
        let sonido = mando(Orden::Interruptor(I::Sonido), dibujo, "", true, false);
        vec![partida, ayuda, vec![sonido]]
    }

    fn mandos(&self) -> Mandos {
        let cuerpo = self.cuerpo();
        let (y, alto) = (self.alto_de_mandos(), self.alto_de_la_barra());
        let ancho = |t: &str, p: Peso| self.letras.ancho(t, cuerpo, p);
        let aire = cuerpo * 0.95;
        let ancho_de = |d: &Dato, con_nombres: bool| {
            let nombre = if con_nombres { ancho(d.que, Peso::Medio) + cuerpo * 0.55 } else { 0.0 };
            nombre + ancho(d.molde, Peso::Fuerte) + aire * 2.0
        };
        // Cada intento ocupa menos: primero se van las cuentas que menos importan, luego los letreros de los botones.
        let repartir = |letreros: bool, con_nombres: bool, todos: bool| {
            let mut datos = self.datos();
            if !todos && datos.len() > 2 {
                datos.drain(1..datos.len() - 1);
            }
            let (hueco, dentro) = (cuerpo * 0.2, cuerpo * if letreros { 0.70 } else { 0.50 });
            let mut x = cuerpo * 0.5;
            let mut botones = Vec::new();
            for grupo in self.botones() {
                for m in grupo {
                    let letrero = letreros && !m.texto.is_empty();
                    // «Parar» ocupa lo mismo que «Autocompletar», para que la barra no cambie.
                    let molde = if m.orden == Orden::Completar { "Autocompletar" } else { m.texto };
                    let w = cuerpo * 1.25
                        + dentro * 2.0
                        + if letrero { cuerpo * 0.45 + ancho(molde, Peso::Fuerte) } else { 0.0 };
                    botones.push((m, Caja::new(x, y + alto * 0.12, w, alto * 0.76), letrero));
                    x += w + hueco;
                }
                x += cuerpo * 0.5;
            }
            let suyo = datos.iter().map(|d| ancho_de(d, con_nombres)).sum::<f32>();
            (botones, datos, x + suyo)
        };
        let intentos = [(true, true, true), (true, true, false), (false, true, false), (false, false, false)];
        let cabe = |&(a, b, c): &(bool, bool, bool)| repartir(a, b, c).2 <= self.tam.0;
        let (letreros, con_nombres, todos) = intentos.into_iter().find(cabe).unwrap_or(intentos[3]);
        let (botones, datos, _) = repartir(letreros, con_nombres, todos);
        let mut x = self.tam.0 - datos.iter().map(|d| ancho_de(d, con_nombres)).sum::<f32>();
        let en_su_sitio = |d: Dato| {
            let caja = Caja::new(x, y, ancho_de(&d, con_nombres), alto);
            x += caja.w;
            (d, caja)
        };
        let datos = datos.into_iter().map(en_su_sitio).collect();
        Mandos { botones, datos, con_nombres, caja: Caja::new(0.0, y, self.tam.0, alto) }
    }

    fn alto_de_la_barra(&self) -> f32 {
        (3.2 * self.u).max(self.cuerpo() * 2.3).round()
    }

    /// Dónde empieza la barra de abajo.
    pub(crate) fn alto_de_mandos(&self) -> f32 {
        if self.en_inicio {
            return self.tam.1 - self.u;
        }
        if self.guia.is_some() {
            return self.franja().y;
        }
        self.tam.1 - self.alto_de_la_barra()
    }
}

impl Pluma<'_> {
    fn abajo(&mut self) {
        let e = self.e;
        let m = e.mandos();
        let (cuerpo, k) = (e.cuerpo(), e.escala.max(1.0).round());
        let sombra = [0.0, 0.0, 0.0, 0.45];
        self.pieza(m.caja, Pieza { clase: Clase::Sombra, radio: 0.9 * e.u, tinte: sombra, ..BASE });
        // Se sale por los lados y por abajo, para que solo se le vea el filo de arriba.
        let cristal = Caja::new(-9.0, m.caja.y, m.caja.w + 18.0, m.caja.h + 9.0);
        self.pieza(cristal, Pieza { clase: Clase::Barra, realce: 0.35, ..BASE });
        self.zona(m.caja, Orden::Nada);
        for (b, caja, letrero) in m.botones {
            let sobre = if b.activo { self.zona(caja, b.orden) } else { false };
            let radio = cuerpo * 0.35;
            if b.oro {
                let halo = Pieza { clase: Clase::Sombra, radio: cuerpo * 0.9, tinte: con(ORO, 0.40), ..BASE };
                self.pieza(caja, halo);
                self.liso(caja, radio, con(ORO, if sobre { 1.0 } else { 0.92 }));
            } else if sobre {
                // Como un botón de cristal: la mitad de arriba, más clara.
                self.liso(caja, radio, con(BLANCO, 0.10));
                self.liso(Caja { h: caja.h / 2.0, ..caja }, radio, con(BLANCO, 0.08));
                self.borde(caja, radio, k, con(BLANCO, 0.22));
            }
            let color = match (b.oro, b.activo, sobre) {
                (true, ..) => con(NOCHE, 1.0),
                (_, false, _) => con(MARFIL, 0.30),
                (_, _, true) => con(MARFIL, 1.0),
                _ => con(MARFIL, 0.88),
            };
            let bombilla = b.orden == Orden::Pista && b.activo;
            let y = caja.centro().1;
            let texto = if letrero { b.texto } else { "" };
            let ancho =
                cuerpo * 1.25 + if letrero { cuerpo * 0.45 + self.ancho(texto, cuerpo, Peso::Fuerte) } else { 0.0 };
            let x = caja.centro().0 - ancho / 2.0;
            self.icono(b.icono, (x + cuerpo * 0.625, y), cuerpo, if bombilla { con(ORO, 1.0) } else { color });
            self.texto(texto, x + cuerpo * 1.70, y, cuerpo, Peso::Fuerte, color);
        }
        for (d, caja) in m.datos {
            let y = caja.centro().1;
            // Una ranura entre cuenta y cuenta: una línea oscura y, pegada, otra clara.
            let ranura = Caja::new(caja.x.round(), caja.y + caja.h * 0.18, k, caja.h * 0.64);
            self.liso(ranura, 0.0, [0.0, 0.0, 0.0, 0.50]);
            self.liso(Caja { x: ranura.x + k, ..ranura }, 0.0, con(BLANCO, 0.13));
            let x = caja.x + cuerpo * 0.95;
            if m.con_nombres {
                self.texto(d.que, x, y, cuerpo, Peso::Medio, con(MARFIL, 0.62));
            }
            self.a_la_derecha(&d.cuanto, caja.x + caja.w - cuerpo * 0.95, y, cuerpo, Peso::Fuerte, con(MARFIL, 1.0));
        }
    }

    fn arriba(&mut self) {
        let e = self.e;
        let k = e.escala;
        let (ancho, alto) = (e.tam.0, e.cima);
        self.pieza(
            Caja::new(-9.0, -9.0, ancho + 18.0, alto + 9.0),
            Pieza { clase: Clase::Barra, realce: 0.35, ..BASE },
        );
        self.zona(Caja::new(0.0, 0.0, ancho, alto), if e.capa_abierta { Orden::Cerrar } else { Orden::Nada });
        if !e.semaforo {
            // El icono también lleva al menú de juegos.
            let caja = Caja::new(5.0 * k, alto * 0.1, 32.0 * k, alto * 0.8);
            if !e.en_inicio && self.zona(caja, Orden::Inicio) {
                self.liso(caja, 6.0 * k, con(BLANCO, 0.10));
            }
            self.programa((11.0 * k).round(), ((alto - 20.0 * k) / 2.0).round(), (20.0 * k).round());
        }
        let titulos = e.titulos();
        for &(i, caja) in &titulos {
            let (texto, orden) = TITULOS[i];
            let abierto = e.capa_abierta && matches!((e.capa, orden), (Some(Capa::Menu(a)), Orden::Menu(b)) if a == b);
            let sobre = self.zona(caja, orden);
            if abierto || sobre {
                self.liso(caja, 6.0 * k, con(BLANCO, if abierto { 0.18 } else { 0.10 }));
            }
            let (x, y) = caja.centro();
            self.al_centro(texto, x, y, 13.5 * k, Peso::Medio, con(MARFIL, if abierto || sobre { 1.0 } else { 0.86 }));
        }
        let mut fin = ancho - 14.0 * k;
        if e.ventana_propia {
            let boton = 46.0 * k;
            let tamano = if e.maximizada { icono::RESTAURAR } else { icono::MAXIMIZAR };
            let tres =
                [(Boton::Minimizar, icono::MINIMIZAR), (Boton::Maximizar, tamano), (Boton::Cerrar, icono::CERRAR)];
            for (i, (cual, dibujo)) in tres.into_iter().enumerate() {
                let caja = Caja::new(ancho - boton * (3 - i) as f32, 0.0, boton, alto - 1.0);
                if e.sobre_boton == Some(cual) {
                    let color = if cual == Boton::Cerrar { [0.80, 0.13, 0.16, 1.0] } else { con(BLANCO, 0.13) };
                    self.liso(caja, 0.0, color);
                }
                self.icono(dibujo, caja.centro(), 11.0 * k, con(MARFIL, 0.92));
            }
            fin = ancho - boton * 3.0 - 14.0 * k;
        }
        if let Some(caja) = e.pildora() {
            self.boton(caja, "Actualizar", 12.5 * k, Orden::Actualizar, true);
            fin = caja.x - 14.0 * k;
        }
        if e.en_inicio {
            return;
        }
        self.titulo(titulos.last().map_or(0.0, |t| t.1.x + t.1.w) + 14.0 * k, fin);
    }

    /// En medio de la barra: qué partida es y si todavía se puede ganar.
    fn titulo(&mut self, desde: f32, hasta: f32) {
        let e = self.e;
        let k = e.escala;
        let cuerpo = 12.5 * k;
        let nombre = match e.dia {
            _ if e.guia.is_some() => format!("Guía {}", e.juego().del()),
            Some(dia) => format!("Partida del {}", marcas::dia_escrito(dia)),
            // Estas dos empiezan siempre igual: el número no dice nada.
            None if e.juego() == Juego::Ajedrez => "Ajedrez".into(),
            None if e.juego() == Juego::Damas => "Damas".into(),
            None => format!("Partida {}", miles(e.numero_de_partida() as i64)),
        };
        let nombre = match e.partida.reglas {
            _ if e.guia.is_some() => nombre,
            _ if e.minas.is_none() && !e.cuenta() => nombre + ", entre dos",
            _ if e.juego().en_tres() => nombre + ", " + &MODOS[e.modo()].titulo.to_lowercase(),
            _ if e.otro.is_some() => nombre,
            _ if e.minas.is_some() => {
                let niveles = [", fácil", ", medio", ", difícil"];
                nombre + e.minas.as_ref().and_then(|t| t.campo.nivel.puesto()).map_or(", a medida", |n| niveles[n])
            }
            Reglas::Spider { palos: 1 } => nombre + ", un palo",
            Reglas::Spider { palos: 2 } => nombre + ", dos palos",
            Reglas::Spider { .. } => nombre + ", cuatro palos",
            Reglas::Solitario { .. } | Reglas::CartaBlanca => nombre,
        };
        let verde = [0.36, 0.90, 0.56];
        let propio = e.otro.as_ref().map(|o| o.estado());
        let (color, estado) = match e.salida() {
            _ if e.guia.is_some() => (ORO, "No cuenta en tus marcas"),
            _ if e.minas.as_ref().is_some_and(|t| t.campo.pisada().is_some()) => ([1.0, 0.36, 0.33], "Perdida"),
            _ if e.acabada() && e.otro.as_ref().is_none_or(|o| o.visto()) => {
                match e.otro.as_ref().and_then(|o| o.fin()) {
                    _ if e.minas.is_none() && !e.cuenta() => (ORO, "Se acabó"),
                    Some(fin) if fin.empate => (ORO, "Tablas"),
                    Some(fin) if !fin.ganada => ([1.0, 0.36, 0.33], "Perdida"),
                    _ => (ORO, "Ganada"),
                }
            }
            _ if e.minas.as_ref().is_some_and(|t| t.campo.a_ciegas()) => (ORO, "Puede que toque adivinar"),
            _ if e.minas.as_ref().is_some_and(|t| t.campo.nivel.puesto().is_none() && t.campo.inicio().is_none()) => {
                (verde, "Empieza por donde quieras")
            }
            _ if e.minas.is_some() => (verde, "Sale sin adivinar"),
            _ if propio.is_some() => propio.as_ref().map(|(color, t)| (*color, t.as_str())).unwrap_or_default(),
            Some(Salida::Si(_)) => (verde, "Se puede ganar"),
            Some(Salida::No) if e.de_vegas() => ([1.0, 0.76, 0.30], "No sale entera"),
            Some(Salida::No) => ([1.0, 0.36, 0.33], "Sin salida: deshaz"),
            Some(Salida::Dudosa) => ([1.0, 0.76, 0.30], "No sé si se puede ganar"),
            _ => ([0.72, 0.74, 0.76], "Mirando si se puede ganar"),
        };
        let (a, b) = (self.ancho(&nombre, cuerpo, Peso::Medio), self.ancho(estado, cuerpo, Peso::Medio));
        let punto = 7.0 * k;
        let aire = 8.0 * k;
        let ancho = |con_nombre: bool| if con_nombre { a + aire * 2.0 } else { 0.0 } + punto + aire + b;
        let Some(con_nombre) = [true, false].into_iter().find(|n| ancho(*n) <= hasta - desde) else { return };
        let total = ancho(con_nombre);
        let mut x = (e.tam.0 / 2.0 - total / 2.0).min(hasta - total).max(desde);
        let y = e.cima / 2.0;
        if con_nombre {
            self.texto(&nombre, x, y, cuerpo, Peso::Medio, con(MARFIL, 0.62));
            x += a + aire * 2.0;
        }
        let caja = Caja::new(x, y - punto / 2.0, punto, punto);
        let halo = Pieza { clase: Clase::Chispa, tinte: con(color, 0.55), ..BASE };
        self.pieza(caja.crece(8.0 * k), halo);
        self.liso(caja, punto / 2.0, con(color, 1.0));
        self.texto(estado, x + punto + aire, y, cuerpo, Peso::Medio, con(MARFIL, 0.86));
    }

    fn menu(&mut self, i: usize) {
        let e = self.e;
        let k = e.escala;
        let lineas = e.lineas_del_menu(i);
        let cuerpo = 13.5 * k;
        let (fila, raya) = (30.0 * k, 11.0 * k);
        let alto: f32 = lineas.iter().map(|l| if l.is_some() { fila } else { raya }).sum::<f32>() + 12.0 * k;
        // En ventanas muy bajas se aprietan las filas.
        let cabe = ((e.tam.1 - e.cima - 10.0 * k) / alto).min(1.0);
        let (fila, raya, alto) = (fila * cabe, raya * cabe, alto * cabe);
        let ancho_de = |l: &Linea| {
            let tecla =
                if l.tecla.is_empty() { 0.0 } else { self.ancho(l.tecla, cuerpo * 0.9, Peso::Medio) + 28.0 * k };
            self.ancho(&l.texto, cuerpo, Peso::Medio) + tecla
        };
        let ancho = lineas.iter().flatten().map(ancho_de).fold(150.0 * k, f32::max) + 58.0 * k;
        let titulo = e.titulos().into_iter().find(|t| TITULOS[t.0].1 == Orden::Menu(i));
        let x = titulo.map_or(0.0, |t| t.1.x).min(e.tam.0 - ancho - 6.0 * k);
        let caja = Caja::new(x, e.cima + 4.0 * k, ancho, alto);
        self.cristal(caja, 11.0 * k, 16.0 * k);
        self.zona(caja, Orden::Nada);
        let mut y = caja.y + 6.0 * k * cabe;
        for (n, l) in lineas.iter().enumerate() {
            let Some(l) = l else {
                self.liso(
                    Caja::new(x + 14.0 * k, y + raya / 2.0, ancho - 28.0 * k, k.max(1.0)),
                    0.0,
                    con(BLANCO, 0.12),
                );
                y += raya;
                continue;
            };
            let renglon = Caja::new(x + 6.0 * k, y, ancho - 12.0 * k, fila);
            let sobre = if l.activa { self.zona(renglon, l.orden) } else { false };
            if sobre || e.foco == Some(n) {
                self.liso(renglon, 7.0 * k, con(BLANCO, 0.15));
            }
            let fuerza = if l.activa { 0.95 } else { 0.32 };
            let medio = renglon.centro().1;
            if l.marcada == Some(true) {
                self.icono(icono::MARCA, (x + 21.0 * k, medio), 12.0 * k, con(ORO, 1.0));
            }
            self.texto(&l.texto, x + 36.0 * k, medio, cuerpo, Peso::Medio, con(MARFIL, fuerza));
            self.a_la_derecha(
                l.tecla,
                x + ancho - 18.0 * k,
                medio,
                cuerpo * 0.9,
                Peso::Medio,
                con(MARFIL, fuerza * 0.55),
            );
            y += fila;
        }
    }

    fn aviso(&mut self) {
        let e = self.e;
        let Some(a) = &e.aviso else { return };
        self.c.cortar();
        let k = e.escala;
        self.opaca = (a.lleva / 0.16).min(1.0) * (a.queda / 0.25).clamp(0.0, 1.0);
        self.baja = (1.0 - (a.lleva / 0.22).min(1.0)).powi(3) * 16.0 * k;
        let cuerpo = e.cuerpo().min(16.5 * k);
        let boton = a.boton.map_or(0.0, |(t, _)| self.ancho(t, cuerpo, Peso::Fuerte) + cuerpo * 2.0);
        let hueco = if a.boton.is_some() { cuerpo } else { 0.0 };
        let cabe = e.tam.0 - 24.0 * k - cuerpo * 2.6 - boton - hueco;
        let entera = self.ancho(&a.texto, cuerpo, Peso::Medio);
        // Si no cabe en una línea, en varias parejas.
        let partes = (entera / cabe).ceil().max(1.0);
        let lineas = if partes > 1.0 {
            self.lineas(&a.texto, (entera / partes * 1.12).min(cabe), cuerpo, Peso::Medio)
        } else {
            vec![a.texto.clone()]
        };
        let texto = lineas.iter().map(|l| self.ancho(l, cuerpo, Peso::Medio)).fold(0.0, f32::max);
        let salto = cuerpo * 1.4;
        let alto = cuerpo * 1.6 + salto * lineas.len() as f32;
        let ancho = texto + boton + hueco + cuerpo * 2.6 - if a.boton.is_some() { cuerpo * 0.65 } else { 0.0 };
        let propio = e.otro.as_ref().filter(|_| !e.capa_abierta && e.fiesta.is_none() && !e.en_inicio);
        let propio = propio.and_then(|o| o.donde_avisar(&e.ventana()));
        let abajo = propio.unwrap_or(e.alto_de_mandos() - 10.0 * k);
        let caja = Caja::new((e.tam.0 - ancho) / 2.0, abajo - alto, ancho, alto);
        self.cristal(caja, (alto / 2.0).min(cuerpo * 1.6), 14.0 * k);
        self.zona(caja, Orden::Nada);
        let y = caja.centro().1 - salto * (lineas.len() - 1) as f32 / 2.0;
        for (i, l) in lineas.iter().enumerate() {
            self.texto(l, caja.x + cuerpo * 1.3, y + salto * i as f32, cuerpo, Peso::Medio, con(MARFIL, 1.0));
        }
        if let Some((t, orden)) = a.boton {
            let h = cuerpo * 2.1;
            let b = Caja::new(caja.x + ancho - boton - cuerpo * 0.65, caja.centro().1 - h / 2.0, boton, h);
            self.boton(b, t, cuerpo, orden, true);
        }
    }

    fn final_feliz(&mut self) {
        let e = self.e;
        let (Some(t), Some(r)) = (e.fiesta, &e.resumen) else { return };
        self.c.cortar();
        let sale = ((t - 0.9) / 0.45).clamp(0.0, 1.0);
        let k = e.escala.max(e.u / 13.0).min((e.tam.0 - 20.0) / 480.0).min((e.tam.1 - e.cima - 90.0) / 300.0);
        let (w, h) = (460.0 * k, (212.0 + 25.0 * r.lineas.len() as f32) * k);
        self.opaca = sale;
        self.baja = (1.0 - sale).powi(3) * 30.0 * k;
        let caja = Caja::new((e.tam.0 - w) / 2.0, e.cima + (e.alto_de_mandos() - e.cima - h) / 2.0, w, h);
        self.cristal(caja, 24.0 * k, 30.0 * k);
        self.zona(caja, Orden::Nada);
        let x = caja.centro().0;
        let con_letras =
            |p: &mut Self, texto: &str, y: f32, cuerpo: f32, peso, color: [f32; 3], fuerza: f32, desde: f32| {
                // Las letras van apareciendo de izquierda a derecha, cada una con su propio fundido.
                let mut x = x - p.ancho(texto, cuerpo, peso) / 2.0;
                for (i, letra) in texto.chars().enumerate() {
                    let a = ((t - desde - i as f32 * 0.028) / 0.35).clamp(0.0, 1.0);
                    let letra = letra.to_string();
                    let ancho = p.ancho(&letra, cuerpo, peso);
                    if a > 0.0 && letra != " " {
                        p.texto(&letra, x, y + (1.0 - a).powi(2) * cuerpo * 0.35, cuerpo, peso, con(color, a * fuerza));
                    }
                    x += ancho;
                }
            };
        con_letras(self, r.titulo, caja.y + 54.0 * k, 46.0 * k, Peso::Carta, MARFIL, 1.0, 1.1);
        let puntos = e.puntos_escritos().map_or(String::new(), |t| format!("  ·  {t}"));
        let (una, varias) = e.juego().unidades();
        let jugadas = cuantas(e.jugadas() as i64, una, varias);
        let resumen = format!("{}{puntos}  ·  {jugadas}", reloj(e.segundos()));
        let sin_reloj = format!("{puntos}  ·  {jugadas}").trim_start_matches("  ·  ").to_owned();
        let resumen = if e.con_tiempo() && !e.sin_tiempo() { resumen } else { sin_reloj };
        con_letras(self, &resumen, caja.y + 101.0 * k, 16.5 * k, Peso::Medio, MARFIL, 0.88, 1.5);
        let mut y = caja.y + 132.0 * k;
        for (i, l) in r.lineas.iter().enumerate() {
            let color = if r.perdida { MARFIL } else { ORO };
            con_letras(self, l, y, 14.5 * k, Peso::Fuerte, color, 1.0, 1.9 + i as f32 * 0.25);
            y += 25.0 * k;
        }
        let y = caja.y + h - 62.0 * k;
        let (otra_vez, nueva) =
            if e.guia.is_some() { ("Otra vez", "Jugar de verdad") } else { ("Repetir esta", "Otra partida") };
        self.boton(Caja::new(x - 172.0 * k, y, 166.0 * k, 38.0 * k), otra_vez, 15.0 * k, Orden::Repetir, false);
        self.boton(Caja::new(x + 6.0 * k, y, 166.0 * k, 38.0 * k), nueva, 15.0 * k, Orden::Nueva, true);
    }

    /// Un panel en medio de la ventana. Todo va en puntos sin escalar y `k` los lleva a la pantalla.
    fn panel(&mut self, panel: Panel) {
        let e = self.e;
        let titulo_de_marcas = format!("Mis marcas {}", e.juego().del());
        let (w, h, titulo) = match panel {
            // Sin cartas no hay baraja que elegir.
            Panel::Aspecto if matches!(e.juego(), Juego::Buscaminas | Juego::Tintero) => (704.0, 346.0, "Aspecto"),
            Panel::Aspecto => (704.0, 490.0, "Aspecto"),
            Panel::Marcas => {
                let (ancho, alto) = match e.juego().modos().len() {
                    1 => (460.0, 442.0),
                    2 => (600.0, 442.0),
                    3 => (846.0, 442.0),
                    _ => (846.0, 654.0),
                };
                (ancho, alto, titulo_de_marcas.as_str())
            }
            Panel::Dias => {
                let (primero, cuantos) = e.mes.dias();
                let filas = (marcas::columna(primero) + cuantos).div_ceil(7);
                (430.0, 210.0 + 46.0 * filas as f32, "Partida del día")
            }
            Panel::Ayuda => (680.0, 474.0, "Cómo se juega"),
            Panel::Acerca => (420.0, 398.0, ""),
            Panel::Numero => (380.0, 218.0, "Elegir número"),
            Panel::Medidas => (440.0, 346.0, "Tablero a medida"),
            Panel::Torres => return self.torres(),
            Panel::Rival => match e.juego() {
                Juego::Ajedrez => (640.0, 376.0, "Partida de ajedrez"),
                Juego::Damas => (640.0, 388.0, "Partida de damas"),
                _ => (640.0, 260.0, "Partida de backgammon"),
            },
        };
        let k = e.escala.min((e.tam.0 - 16.0) / w).min((e.tam.1 - e.cima - 16.0) / h);
        // Se apaga un poco lo de detrás.
        let fondo = Caja::new(0.0, 0.0, e.tam.0, e.tam.1);
        self.liso(Caja { y: fondo.y - self.baja, ..fondo }, 0.0, [0.0, 0.0, 0.0, 0.38]);
        let caja = Caja::new((e.tam.0 - w * k) / 2.0, e.cima + (e.tam.1 - e.cima - h * k) / 2.0, w * k, h * k);
        self.cristal(caja, 20.0 * k, 30.0 * k);
        self.zona(caja, Orden::Nada);
        self.texto(titulo, caja.x + 30.0 * k, caja.y + 40.0 * k, 27.0 * k, Peso::Carta, con(MARFIL, 1.0));
        let x = Caja::new(caja.x + caja.w - 52.0 * k, caja.y + 20.0 * k, 34.0 * k, 34.0 * k);
        if self.zona(x, Orden::Cerrar) {
            self.liso(x, x.h / 2.0, con(BLANCO, 0.14));
        }
        self.icono(icono::CERRAR, x.centro(), 14.0 * k, con(MARFIL, 0.9));
        match panel {
            Panel::Aspecto => self.aspecto(caja, k),
            Panel::Marcas => self.marcas(caja, k),
            Panel::Dias => self.dias(caja, k),
            Panel::Ayuda => self.ayuda(caja, k),
            Panel::Acerca => self.acerca_de(caja, k),
            Panel::Numero => self.elegir_numero(caja, k),
            Panel::Medidas => self.medidas(caja, k),
            Panel::Torres => {}
            Panel::Rival => self.rival(caja, k),
        }
    }

    fn aspecto(&mut self, caja: Caja, k: f32) {
        let e = self.e;
        let (ancho, alto) = (151.0 * k, 86.0 * k);
        for (i, mesa) in Mesa::TODAS.into_iter().enumerate() {
            let x = caja.x + 30.0 * k + (i % 4) as f32 * (ancho + 13.0 * k);
            let y = caja.y + 76.0 * k + (i / 4) as f32 * (alto + 38.0 * k);
            let c = Caja::new(x, y, ancho, alto);
            let sobre = self.zona(Caja { h: alto + 28.0 * k, ..c }, Orden::Mesa(mesa));
            let elegida = e.ajustes.mesa() == mesa;
            if elegida || sobre {
                self.borde(c.crece(4.0 * k), 14.0 * k, 2.0 * k, con(ORO, if elegida { 1.0 } else { 0.45 }));
            }
            self.pieza(c, Pieza { clase: Clase::Muestra, dibujo: i, radio: 10.0 * k, ..BASE });
            // El dorso y una carta, para verlas sobre su mesa.
            let (cw, ch) = (36.0 * k, 54.0 * k);
            let puestas =
                [(Clase::Dorso, mesa.dorso(), 34.0), (Clase::Cara, MUESTRA + e.ajustes.baraja as usize, 80.0)];
            let puestas = if e.juego().con_cartas() { &puestas[..] } else { &[][..] };
            if e.minas.is_some() {
                self.baldosas_de_muestra(c, mesa, k);
            }
            if e.juego().en_tres() {
                let lado = (19.0 * k).round();
                let dentro = Caja::new(0.0, 0.0, lado * 4.0, lado * 2.0);
                let (cx, cy) = c.centro();
                self.tablero_de_colores(
                    Caja { x: cx - dentro.w / 2.0, y: cy - dentro.h / 2.0, ..dentro },
                    e.ajustes.material,
                );
            }
            if e.juego() == Juego::Tintero {
                let dentro = Caja { y: c.y + self.baja, ..c }.crece(-4.0 * k);
                crate::mesa_tintero::tablero_de_muestra(self.c, dentro, 0.0, self.opaca);
            }
            if e.juego() == Juego::Mahjong {
                let (w, h) = ((38.0 * k / 2.0).round() * 2.0, (51.0 * k / 2.0).round() * 2.0);
                let (x, y) = ((c.centro().0 - w).round(), (c.centro().1 - h / 2.0 + self.baja).round());
                for (i, cara) in [9, 38].into_iter().enumerate() {
                    let c = Caja::new(x + i as f32 * w, y, w, h);
                    sombra_de_ficha(self.c, c, 0.0, self.opaca);
                    pintar_ficha(self.c, c, Ficha::new(cara), self.como_son(e.ajustes.fichas));
                }
            }
            for &(clase, dibujo, dx) in puestas {
                let c = Caja::new(x + dx * k, y + 16.0 * k, cw, ch);
                let sombra = [0.0, 0.0, 0.0, 0.7];
                self.pieza(
                    Caja { y: c.y + 3.0 * k, ..c },
                    Pieza { clase: Clase::Sombra, radio: 5.0 * k, tinte: sombra, ..BASE },
                );
                self.pieza(c, Pieza { clase, dibujo, radio: 3.6 * k, ..BASE });
            }
            let color = if elegida { con(ORO, 1.0) } else { con(MARFIL, 0.85) };
            self.al_centro(mesa.nombre(), x + ancho / 2.0, y + alto + 17.0 * k, 13.5 * k, Peso::Fuerte, color);
        }
        let en_tres = e.juego().en_tres();
        if matches!(e.juego(), Juego::Buscaminas | Juego::Tintero) {
            return;
        }
        let ancho = (caja.w - 86.0 * k) / 3.0;
        let y = caja.y + 334.0 * k;
        self.liso(Caja::new(caja.x + 30.0 * k, y - 14.0 * k, caja.w - 60.0 * k, k.max(1.0)), 0.0, con(BLANCO, 0.12));
        if en_tres {
            for (i, material) in Material::TODOS.into_iter().enumerate() {
                let c = Caja::new(caja.x + 30.0 * k + i as f32 * (ancho + 13.0 * k), y, ancho, 128.0 * k);
                let sobre = self.zona(c, Orden::Material(material));
                let elegido = e.ajustes.material == material;
                self.liso(c, 12.0 * k, con(BLANCO, if sobre { 0.11 } else { 0.05 }));
                if elegido {
                    self.borde(c, 12.0 * k, 2.0 * k, con(ORO, 1.0));
                }
                let lado = (30.0 * k).round();
                let x = c.centro().0 - lado * 2.0;
                self.tablero_de_colores(Caja::new(x, c.y + 20.0 * k, lado * 4.0, lado * 2.0), material);
                let color = if elegido { con(ORO, 1.0) } else { con(MARFIL, 0.85) };
                let (x, y) = (c.centro().0, c.y + c.h - 23.0 * k);
                self.al_centro(material.nombre(), x, y, 14.5 * k, Peso::Fuerte, color);
            }
            return;
        }
        if e.juego() == Juego::Mahjong {
            let ancho = (caja.w - 99.0 * k) / 4.0;
            for (i, fichas) in Fichas::TODAS.into_iter().enumerate() {
                let c = Caja::new(caja.x + 30.0 * k + i as f32 * (ancho + 13.0 * k), y, ancho, 128.0 * k);
                let sobre = self.zona(c, Orden::Fichas(fichas));
                let elegidas = e.ajustes.fichas == fichas;
                self.liso(c, 12.0 * k, con(BLANCO, if sobre { 0.11 } else { 0.05 }));
                if elegidas {
                    self.borde(c, 12.0 * k, 2.0 * k, con(ORO, 1.0));
                }
                let (w, h) = ((40.0 * k / 2.0).round() * 2.0, (53.6 * k / 2.0).round() * 2.0);
                let (x, y) = ((c.centro().0 - w * 1.56).round(), (c.y + 22.0 * k + self.baja).round());
                let sitios = [0, 13, 25].into_iter().enumerate();
                let sitios = sitios.map(|(i, cara)| (Caja::new(x + i as f32 * w, y, w, h), Ficha::new(cara)));
                sitios.clone().for_each(|(c, _)| sombra_de_ficha(self.c, c, 0.0, self.opaca));
                sitios.for_each(|(c, ficha)| pintar_ficha(self.c, c, ficha, self.como_son(fichas)));
                let color = if elegidas { con(ORO, 1.0) } else { con(MARFIL, 0.85) };
                self.al_centro(fichas.nombre(), c.centro().0, c.y + c.h - 22.0 * k, 14.5 * k, Peso::Fuerte, color);
            }
            return;
        }
        for (i, baraja) in Baraja::TODAS.into_iter().enumerate() {
            let c = Caja::new(caja.x + 30.0 * k + i as f32 * (ancho + 13.0 * k), y, ancho, 128.0 * k);
            let sobre = self.zona(c, Orden::Baraja(baraja));
            let elegida = e.ajustes.baraja == baraja;
            self.liso(c, 12.0 * k, con(BLANCO, if sobre { 0.11 } else { 0.05 }));
            if elegida {
                self.borde(c, 12.0 * k, 2.0 * k, con(ORO, 1.0));
            }
            let carta = Caja::new(c.x + 16.0 * k, y + 11.0 * k, 70.0 * k, 105.0 * k);
            self.pieza(carta, Pieza { clase: Clase::Cara, dibujo: MUESTRA + i, radio: 5.5 * k, ..BASE });
            let color = if elegida { con(ORO, 1.0) } else { con(MARFIL, 0.85) };
            self.texto(baraja.nombre(), c.x + 102.0 * k, c.centro().1, 14.5 * k, Peso::Fuerte, color);
        }
    }

    /// Una ficha del Mahjong quieta, sin nada de particular.
    pub(crate) fn como_son(&self, fichas: Fichas) -> Aspecto {
        Aspecto { fichas, realce: 0.0, apagada: 0.0, opaca: self.opaca, escala: 1.0 }
    }

    /// Ocho casillas con tres piezas de cada lado, para ver los colores de un material.
    fn tablero_de_colores(&mut self, c: Caja, material: Material) {
        let [clara, oscura, suyas, otras] = material.colores();
        let lado = c.w / 4.0;
        let negra = Pieza { clase: Clase::Sombra, radio: lado * 0.35, tinte: [0.0, 0.0, 0.0, 0.6], ..BASE };
        self.pieza(Caja { y: c.y + lado * 0.1, ..c }, negra);
        self.liso(c.crece(lado * 0.10), lado * 0.14, con(oscura.map(|v| v * 0.55), 1.0));
        for i in 0..8 {
            let (x, y) = ((i % 4) as f32, (i / 4) as f32);
            let es_clara = (i % 4 + i / 4) % 2 == 0;
            let casilla = Caja::new(c.x + x * lado, c.y + y * lado, lado, lado);
            self.liso(casilla, 0.0, con(if es_clara { clara } else { oscura }, 1.0));
            if !es_clara {
                let d = casilla.crece(-lado * 0.15);
                self.pieza(Caja { y: d.y + lado * 0.07, ..d }, Pieza { radio: lado * 0.1, ..negra });
                let color = if i < 4 { otras } else { suyas };
                self.liso(d, d.h / 2.0, con(color.map(|v| v * 0.72), 1.0));
                self.liso(d.crece(-lado * 0.07), d.h / 2.0, con(color, 1.0));
            }
        }
    }

    /// Contra quién se juega y con qué piezas. Nada cambia hasta que se pulsa «Jugar».
    fn rival(&mut self, caja: Caja, k: f32) {
        let e = self.e;
        let (a, juego) = (&e.ajustes, e.juego());
        let niveles = rivales_de(juego);
        // Cada fila: cómo se llama y qué se puede elegir en ella.
        type Opcion = (&'static str, Orden, bool);
        let mut grupos: Vec<(&str, Vec<Opcion>)> = Vec::new();
        if juego == Juego::Damas {
            let reglas = [("Españolas", damas::Reglas::Espanolas), ("Inglesas", damas::Reglas::Inglesas)];
            grupos.push(("Reglas", reglas.map(|(t, r)| (t, Orden::Damas(r), a.damas == r)).to_vec()));
        }
        grupos.push(("Contra", niveles.iter().map(|r| (r.2, Orden::Rival(r.0), a.rival() == r.0)).collect()));
        if juego != Juego::Backgammon {
            let piezas = [("Las claras", true), ("Las oscuras", false)];
            grupos.push(("Tus piezas", piezas.map(|(t, si)| (t, Orden::Claras(si), a.con_claras() == si)).to_vec()));
        }
        let (x, ancho, alto) = (caja.x + 136.0 * k, caja.w - 166.0 * k, 38.0 * k);
        let mut y = caja.y + 76.0 * k;
        for (titulo, opciones) in grupos {
            self.texto(titulo, caja.x + 30.0 * k, y + alto / 2.0, 14.5 * k, Peso::Medio, con(MARFIL, 0.72));
            let n = opciones.len().min(3);
            let w = (ancho - 9.0 * k * (n - 1) as f32) / n as f32;
            let filas = opciones.len().div_ceil(n);
            for (i, (texto, orden, elegida)) in opciones.into_iter().enumerate() {
                let (fila, columna) = ((i / n) as f32, (i % n) as f32);
                let c = Caja::new(x + columna * (w + 9.0 * k), y + fila * (alto + 9.0 * k), w, alto);
                let sobre = self.zona(c, orden);
                self.liso(c, 10.0 * k, con(BLANCO, if sobre { 0.14 } else { 0.06 }));
                if elegida {
                    self.liso(c, 10.0 * k, con(ORO, 0.13));
                    self.borde(c, 10.0 * k, 2.0 * k, con(ORO, 1.0));
                }
                let color = if elegida { con(ORO, 1.0) } else { con(MARFIL, 0.90) };
                self.al_centro(texto, c.centro().0, c.centro().1, 14.5 * k, Peso::Fuerte, color);
            }
            y += filas as f32 * (alto + 9.0 * k) + 11.0 * k;
        }
        let como = niveles.iter().find(|r| r.0 == a.rival()).map_or("", |r| r.3);
        let mut lineas = vec![como];
        if juego == Juego::Damas {
            lineas.push(match a.damas {
                damas::Reglas::Espanolas => "La dama corre todo lo que quiera, y hay que comer lo más que se pueda.",
                damas::Reglas::Inglesas => "La dama va de una en una, y puedes elegir qué comer.",
            });
        }
        for (i, l) in lineas.into_iter().enumerate() {
            let y = y + (9.0 + i as f32 * 20.0) * k;
            self.texto(l, x, y, 13.5 * k, Peso::Medio, con(MARFIL, 0.75));
        }
        let y = caja.y + caja.h - 58.0 * k;
        let guia = Caja::new(caja.x + 30.0 * k, y, 150.0 * k, 38.0 * k);
        self.boton(guia, "Enséñame", 14.5 * k, Orden::Guia(Guiado::Empieza(juego)), false);
        let jugar = Caja::new(caja.x + caja.w - 180.0 * k, y, 150.0 * k, 38.0 * k);
        self.boton(jugar, "Jugar", 15.0 * k, Orden::Empezar, true);
    }

    /// La pantalla donde se elige la torre del Mahjong: seis cristales sobre la mesa en penumbra.
    fn torres(&mut self) {
        let e = self.e;
        let pared = Caja::new(0.0, e.cima, e.tam.0, e.tam.1 - e.cima);
        let fija = Caja { y: pared.y - self.baja, ..pared };
        let (r, g, b) = e.fondo().sombra();
        let penumbra = con([r, g, b].map(|c| c as f32 / 255.0 * 0.55), 0.90);
        self.pieza(fija, Pieza { clase: Clase::Liso, tinte: penumbra, ..BASE });
        self.zona(pared, Orden::Nada);
        let k = (pared.w / 1120.0).min(pared.h / 760.0);
        let (x, y) = (pared.centro().0, pared.centro().1 - 380.0 * k);
        self.al_centro("Elige la torre", x, y + 72.0 * k, 44.0 * k, Peso::Carta, con(MARFIL, 1.0));
        let cerrar = Caja::new(pared.w - 50.0 * k, pared.y + 16.0 * k, 34.0 * k, 34.0 * k);
        let sobre = self.zona(cerrar, Orden::Cerrar);
        self.liso(cerrar, cerrar.h / 2.0, con(BLANCO, if sobre { 0.24 } else { 0.10 }));
        self.icono(icono::CERRAR, cerrar.centro(), 14.0 * k, con(MARFIL, 1.0));
        let (ancho, alto) = (306.0 * k, 222.0 * k);
        for (i, forma) in Forma::TODAS.into_iter().enumerate() {
            let (columna, fila) = ((i % 3) as f32 - 1.0, (i / 3) as f32);
            let c =
                Caja::new(x - ancho / 2.0 + columna * (ancho + 26.0 * k), y + (128.0 + fila * 296.0) * k, ancho, alto);
            let sobre = self.zona(Caja { h: alto + 48.0 * k, ..c }, Orden::Forma(forma));
            let elegida = e.ajustes.forma == forma;
            self.cristal(c, 22.0 * k, 16.0 * k);
            self.liso(c, 22.0 * k, con(BLANCO, if sobre { 0.13 } else { 0.05 }));
            if sobre || elegida {
                self.borde(c, 22.0 * k, 2.0 * k, con(ORO, if elegida { 0.95 } else { 0.55 }));
            }
            let dentro = Caja { y: c.y + self.baja, ..c }.crece(-15.0 * k);
            torre_de_muestra(self.c, dentro, forma, e.ajustes.fichas, self.opaca);
            let (medio, y) = (c.centro().0, c.y + alto + 21.0 * k);
            self.al_centro(forma.nombre(), medio, y, 21.0 * k, Peso::Carta, con(MARFIL, 1.0));
            let m = &e.marcas.de[Juego::Mahjong.modos()][i];
            let datos = match (m.jugadas, m.puntos) {
                (0, _) => format!("Tecla {}", i + 1),
                (_, Some(puntos)) => {
                    format!("{}  ·  {} puntos", cuantas(m.ganadas as i64, "ganada", "ganadas"), miles(puntos as i64))
                }
                _ => cuantas(m.ganadas as i64, "ganada", "ganadas"),
            };
            self.al_centro(&datos, medio, y + 21.0 * k, 12.5 * k, Peso::Medio, con(MARFIL, 0.72));
        }
    }

    /// Unas cuantas casillas, para ver de qué color es el vidrio en cada mesa.
    fn baldosas_de_muestra(&mut self, c: Caja, mesa: Mesa, k: f32) {
        let lado = (22.0 * k).floor();
        let (x, y) = (c.centro().0 - lado * 2.5, c.centro().1 - lado * 1.5 + self.baja);
        for (i, que) in "###2b##1##b21##".chars().enumerate() {
            let caja = Caja::new((x + (i % 5) as f32 * lado).round(), (y + (i / 5) as f32 * lado).round(), lado, lado);
            let v = Vista {
                vidrio: if que.is_ascii_digit() { 0.0 } else { 1.0 },
                suelo: if que.is_ascii_digit() { 1.0 } else { 0.0 },
                numero: que.to_digit(10).unwrap_or(0) as u8,
                bandera: if que == 'b' { 1.0 } else { 0.0 },
                ..Vista::default()
            };
            pintar_casilla(self.c, caja, mesa.vidrio(), v, self.opaca);
        }
    }

    fn marcas(&mut self, caja: Caja, k: f32) {
        let e = self.e;
        let modos = e.juego().modos();
        // Hasta tres, en fila; las seis torres, en dos.
        let (n, alto) = if modos.len() > 3 { (3, 248.0 * k) } else { (modos.len(), 296.0 * k) };
        let ancho = (caja.w - 60.0 * k - 16.0 * k * (n as f32 - 1.0)) / n as f32;
        for (i, (modo, m)) in MODOS[modos.clone()].iter().zip(&e.marcas.de[modos]).enumerate() {
            let (x, y) = ((i % n) as f32 * (ancho + 16.0 * k), (i / n) as f32 * (alto + 12.0 * k));
            let c = Caja::new(caja.x + 30.0 * k + x, caja.y + 72.0 * k + y, ancho, alto);
            self.liso(c, 14.0 * k, con(BLANCO, 0.06));
            let sin_puntos = !e.juego().con_puntos();
            self.una_marca(c, k, modo.titulo, m, sin_puntos);
        }
        let y = caja.y + caja.h - 60.0 * k;
        self.boton(
            Caja::new(caja.x + 30.0 * k, y, 128.0 * k, 34.0 * k),
            "Poner a cero",
            13.5 * k,
            Orden::BorrarMarcas,
            false,
        );
        let b = Caja::new(caja.x + caja.w - 30.0 * k - 150.0 * k, y, 150.0 * k, 34.0 * k);
        self.boton(b, "Ver calendario", 13.5 * k, Orden::Panel(Panel::Dias), false);
    }

    fn una_marca(&mut self, c: Caja, k: f32, titulo: &str, m: &Marca, sin_puntos: bool) {
        let (x, fin) = (c.x + 20.0 * k, c.x + c.w - 20.0 * k);
        self.texto(titulo, x, c.y + 26.0 * k, 14.0 * k, Peso::Fuerte, con(ORO, 1.0));
        let nada = || "—".to_owned();
        let ciento = format!("{} %", (m.ganadas * 100 + m.jugadas / 2) / m.jugadas.max(1));
        self.texto(&ciento, x, c.y + 68.0 * k, 44.0 * k, Peso::Carta, con(MARFIL, 1.0));
        let ganadas = format!("{} de {}", miles(m.ganadas as i64), miles(m.jugadas as i64));
        self.a_la_derecha(&ganadas, fin, c.y + 60.0 * k, 14.0 * k, Peso::Medio, con(MARFIL, 0.9));
        self.a_la_derecha("ganadas", fin, c.y + 79.0 * k, 12.0 * k, Peso::Medio, con(MARFIL, 0.55));
        let menos = format!("Menos {}", self.e.juego().unidades().1);
        // En el Mahjong siempre son las mismas.
        let sin_jugadas = self.e.juego() == Juego::Mahjong;
        let filas = [
            ("Ganadas seguidas", m.racha.to_string()),
            ("La mejor racha", m.mejor_racha.to_string()),
            ("Mejor tiempo", m.tiempo.map_or_else(nada, reloj)),
            ("Más puntos", m.puntos.map_or_else(nada, |p| miles(p as i64))),
            (menos.as_str(), m.movimientos.map_or_else(nada, |n| n.to_string())),
        ];
        for (i, (que, cuanto)) in
            filas.iter().filter(|f| !(sin_puntos && f.0 == "Más puntos" || sin_jugadas && f.0 == menos)).enumerate()
        {
            let y = c.y + (122.0 + i as f32 * 33.0) * k;
            self.liso(Caja::new(x, y - 16.5 * k, fin - x, k.max(1.0)), 0.0, con(BLANCO, 0.10));
            self.texto(que, x, y, 13.5 * k, Peso::Medio, con(MARFIL, 0.72));
            self.a_la_derecha(cuanto, fin, y, 15.0 * k, Peso::Fuerte, con(MARFIL, 1.0));
        }
    }

    fn dias(&mut self, caja: Caja, k: f32) {
        let e = self.e;
        let hoy = marcas::hoy();
        let (primero, cuantos) = e.mes.dias();
        let y = caja.y + 88.0 * k;
        self.al_centro(&e.mes.escrito(), caja.centro().0, y, 16.0 * k, Peso::Fuerte, con(MARFIL, 1.0));
        for (dibujo, x, paso) in [(icono::ANTES, 46.0, -1), (icono::DESPUES, caja.w / k - 46.0, 1)] {
            let c = Caja::new(caja.x + (x - 16.0) * k, y - 16.0 * k, 32.0 * k, 32.0 * k);
            let hay = e.mes.mas(paso).dias().0 <= hoy;
            if hay && self.zona(c, Orden::Mes(paso)) {
                self.liso(c, c.h / 2.0, con(BLANCO, 0.14));
            }
            self.icono(dibujo, c.centro(), 14.0 * k, con(MARFIL, if hay { 0.9 } else { 0.25 }));
        }
        let (paso_x, paso_y) = (52.0 * k, 46.0 * k);
        let x = caja.centro().0 - paso_x * 3.5;
        for (i, letra) in ["L", "M", "X", "J", "V", "S", "D"].into_iter().enumerate() {
            self.al_centro(
                letra,
                x + (i as f32 + 0.5) * paso_x,
                y + 34.0 * k,
                12.0 * k,
                Peso::Fuerte,
                con(MARFIL, 0.5),
            );
        }
        let sangria = marcas::columna(primero) as i32;
        let mut ganados = 0;
        for d in 0..cuantos as i32 {
            let dia = primero + d;
            let (fila, columna) = ((d + sangria) / 7, (d + sangria) % 7);
            let centro = (x + (columna as f32 + 0.5) * paso_x, y + 68.0 * k + fila as f32 * paso_y);
            let r = 19.0 * k;
            let c = Caja::new(centro.0 - r, centro.1 - r, 2.0 * r, 2.0 * r);
            let (ganado, futuro) = (e.marcas.dias[e.juego() as usize].contains(&dia), dia > hoy);
            ganados += u32::from(ganado);
            let sobre = !futuro && self.zona(c, Orden::Dia(dia));
            if ganado {
                self.liso(c, r, con(ORO, if sobre { 1.0 } else { 0.90 }));
            } else if sobre {
                self.liso(c, r, con(BLANCO, 0.16));
            }
            if dia == hoy && !ganado {
                self.borde(c, r, 2.0 * k, con(ORO, 1.0));
            }
            let color = if ganado { con(NOCHE, 1.0) } else { con(MARFIL, if futuro { 0.22 } else { 0.92 }) };
            self.al_centro(&(d + 1).to_string(), centro.0, centro.1, 14.0 * k, Peso::Fuerte, color);
        }
        let seguidos = e.marcas.dias_seguidos(e.juego(), hoy) as i64;
        let pie = match (ganados, seguidos) {
            (0, 0) => "Gana la de hoy y empieza una racha".to_owned(),
            (n, s) => format!(
                "{} este mes  ·  {}",
                cuantas(n as i64, "ganada", "ganadas"),
                cuantas(s, "día seguido", "días seguidos")
            ),
        };
        self.al_centro(&pie, caja.centro().0, caja.y + caja.h - 32.0 * k, 13.5 * k, Peso::Medio, con(MARFIL, 0.75));
    }

    fn ayuda(&mut self, caja: Caja, k: f32) {
        let x = caja.x + 30.0 * k;
        let mut y = caja.y + 86.0 * k;
        let textos = match self.e.juego() {
            Juego::Spider => [
                "Haz ocho escaleras del rey al as, cada una de un solo palo. Al completarlas se retiran solas.",
                "Cada carta va sobre una de un punto más, sea del palo que sea. Pero solo se mueven juntas las que van seguidas y son del mismo palo.",
                "En una columna vacía cabe cualquiera.",
                "Cuando no veas nada más, pulsa el mazo: cae una carta en cada columna. No puede haber ninguna vacía.",
                "Si te atascas, pide una pista: te dice qué mover y por qué. El punto de arriba está verde si sé cómo ganarla.",
            ],
            Juego::Solitario => [
                "Sube las cuatro bases por palos, del as al rey.",
                "En las columnas, cada carta va sobre una de un punto más y del otro color. Las escaleras se mueven enteras.",
                "En una columna vacía solo entra un rey.",
                "Si te atascas, pide una pista: te dice qué mover y por qué. El punto de arriba está verde mientras se pueda ganar.",
                "Con todo a la vista, Autocompletar la termina. También puede acabarla el ordenador desde cualquier momento, pero entonces no cuenta.",
            ],
            Juego::CartaBlanca => [
                "Sube las cuatro bases por palos, del as al rey. Las cartas están todas a la vista: aquí no hay suerte.",
                "En las columnas, cada carta va sobre una de un punto más y del otro color. En una columna vacía cabe cualquiera.",
                "Arriba a la izquierda hay cuatro casillas libres. En cada una puedes dejar una carta mientras despejas.",
                "Cuantos más huecos libres tengas, más cartas puedes mover de una vez: sin ninguno, solo una.",
                "Si te atascas, pide una pista: te dice qué mover y por qué. El punto de arriba está verde mientras se pueda ganar.",
            ],
            Juego::Buscaminas => [
                "Abre todas las casillas que no tengan mina. Si pisas una, se acabó.",
                "Cada número dice cuántas minas tocan esa casilla, contando las esquinas.",
                "Marca con una bandera donde sepas que hay una. Un número con todas sus banderas abre de un clic lo que le queda alrededor.",
                "El primer clic siempre abre un claro, y desde ahí todo se puede razonar. Solo en un tablero a medida con muchas minas puede que toque adivinar.",
                "Si te atascas, pide una pista: enciende la casilla y los números que la delatan.",
            ],
            Juego::Corazones => [
                "Gana quien tenga menos puntos cuando alguien llegue a cien. Cada corazón es un punto y la reina de picas, trece.",
                "Antes de cada mano se pasan tres cartas: a la izquierda, a la derecha, enfrente, y en la cuarta a nadie.",
                "Hay que seguir el palo con el que se sale. Se la lleva la más alta de ese palo, y sale en la siguiente.",
                "Si no tienes del palo, puedes soltar lo que quieras. Los corazones empiezan cerrados: nadie puede salir con ellos hasta que alguien suelte uno.",
                "Quien se lleva los veintiséis puntos no se apunta ninguno: se los apuntan los demás.",
            ],
            Juego::Picas => [
                "Hugo y tú contra Vera y Nora. Gana la pareja que llegue antes a trescientos puntos.",
                "Antes de jugar, cada uno dice cuántas bazas va a ganar. Las tuyas y las de Hugo se suman.",
                "Hay que seguir el palo con el que se sale, y gana la más alta. Si no tienes, puedes echar una pica, que gana a todo.",
                "Si cumplís, son diez puntos por baza pedida; si no, se restan. Cada diez bazas de más cuestan cien puntos.",
                "Quien pide cero gana cien si no hace ninguna, y los pierde si hace alguna.",
            ],
            Juego::Mahjong => [
                "Hay 144 fichas apiladas y se quitan de dos en dos, siempre iguales. Ganas al dejar la mesa vacía.",
                "Solo se cogen las libres: sin otra encima y con el lado izquierdo o el derecho despejado. Si una no sale, al pulsarla te digo por qué.",
                "De cada ficha hay cuatro. Las cuatro flores casan entre sí aunque sean distintas, y las cuatro estaciones también.",
                "Cuanto más enterrada estaba una ficha, más puntos da. Las cuatro iguales seguidas valen el doble, y los vientos, o las flores y las estaciones, hasta dieciséis veces.",
                "Todas las partidas se pueden acabar. Si te quedas sin parejas, la pista te dice cuántas tienes que deshacer.",
            ],
            Juego::Tintero => [
                "Por la boca redonda van saliendo bolas que no paran de rodar. Cada una tiene que caer en el hoyo de su color.",
                "Dibuja rayas de tinta con el ratón: la bola rebota en ellas como en un espejo, y la raya se borra. Con el botón derecho las borras tú.",
                "Si una bola cae en un hoyo de otro color, o se acaba el tiempo, se acaba la partida. Las grises valen en cualquiera, pero no dan puntos.",
                "Las bolas rompen los muros agrietados de su color, atraviesan los de vidrio y abren los de cerrojo al caer. La pintura las tiñe y las cuestas las empujan.",
                "La fucsia da 100 puntos, la celeste 250, la verde 500 y la naranja 1.000. Cada muro roto son 25, y cada segundo que sobre, 5.",
            ],
            Juego::Ajedrez => [
                "Gana quien da jaque mate: atacar al rey del otro sin que pueda escapar. Empiezan siempre las claras.",
                "Coge una pieza y se encienden las casillas a las que puede ir; en rojo, las que tienen algo que comer.",
                "Si tu rey está en jaque hay que moverlo, taparlo o comerse a quien lo ataca. El rey nunca puede ir a una casilla atacada.",
                "El enroque pone al rey a salvo: muévelo dos casillas hacia una torre. Solo si ninguno de los dos se ha movido aún.",
                "Un peón que llega al final se convierte en la pieza que quieras. Hay tablas si no queda jugada posible o si todo se repite tres veces.",
            ],
            Juego::Damas if self.e.ajustes.damas == damas::Reglas::Espanolas => [
                "Gana quien deja al otro sin piezas o sin poder mover. Las piezas van en diagonal, de una en una y hacia delante.",
                "Se come saltando por encima de una pieza, si detrás hay un hueco. Si al caer se puede volver a saltar, se sigue.",
                "Comer es obligatorio, y hay que elegir siempre el camino en el que se comen más.",
                "La que llega al final se convierte en dama, que corre en diagonal todo lo que quiera, hacia delante y hacia atrás.",
                "Son tablas si la misma posición sale tres veces o si solo se mueven damas durante veinte jugadas.",
            ],
            Juego::Damas => [
                "Gana quien deja al otro sin piezas o sin poder mover. Las piezas van en diagonal, de una en una y hacia delante.",
                "Se come saltando por encima de una pieza, si detrás hay un hueco. Si al caer se puede volver a saltar, se sigue.",
                "Comer es obligatorio, pero si hay varias maneras eliges la que quieras.",
                "La que llega al final se convierte en dama: va también de una en una, pero hacia cualquier lado.",
                "Empiezan las oscuras. Son tablas si la misma posición sale tres veces.",
            ],
            Juego::Backgammon => [
                "Gana quien saca antes sus quince fichas. Las tuyas son las claras: van por arriba, dan la vuelta y salen por abajo a la derecha.",
                "Cada dado es lo que mueve una ficha. Puedes mover la misma con los dos. Si salen iguales, se mueve cuatro veces.",
                "No se puede caer donde el otro tiene dos o más. Si tiene una sola, te la comes y va a la barra.",
                "Quien tiene una ficha en la barra no puede mover otra hasta que entra por el principio.",
                "Con todas en tus seis últimos puntos puedes sacarlas. Si el otro no ha sacado ninguna vale doble, y triple si aún tiene alguna en tu casa.",
            ],
        };
        for texto in textos {
            y = self.parrafo(texto, x, y, 292.0 * k, 14.0 * k, con(MARFIL, 0.90)) + 12.0 * k;
        }
        let (izq, der) = (caja.x + 362.0 * k, caja.x + caja.w - 30.0 * k);
        let deshacer =
            (if MAC { "Cmd+Z" } else { "Ctrl+Z  ·  Ctrl+Y" }, if MAC { "Deshacer" } else { "Deshacer y rehacer" });
        let coger = ("Coger y soltar, o un clic", "Mover");
        let suyas = match self.e.juego() {
            Juego::Solitario => {
                vec![coger, ("Botón derecho", "Subir todo lo que pueda"), ("Espacio", "Robar"), deshacer]
            }
            Juego::Spider => vec![coger, ("Espacio", "Repartir"), ("Retroceso", "Deshacer"), deshacer],
            Juego::CartaBlanca => {
                vec![coger, ("Botón derecho", "Subir todo lo que pueda"), ("Retroceso", "Deshacer"), deshacer]
            }
            Juego::Buscaminas => vec![
                ("Clic", "Abrir"),
                ("Botón derecho", "Bandera, interrogación"),
                ("Clic en un número", "Abrir alrededor"),
                ("B  ·  Espacio", "Banderas con el izquierdo"),
            ],
            Juego::Mahjong => vec![
                ("Clic en dos iguales", "Quitarlas"),
                ("Botón derecho", "Buscar su pareja"),
                ("Retroceso", "Deshacer"),
                deshacer,
            ],
            Juego::Tintero => vec![
                ("Arrastrar el ratón", "Dibujar una raya"),
                ("Botón derecho", "Borrar una raya"),
                ("Espacio", "Parar y seguir"),
            ],
            Juego::Ajedrez | Juego::Damas => vec![
                ("Coger y soltar, o dos clics", "Mover"),
                ("Botón derecho", "Ver qué amenaza"),
                ("Arrastrar con el derecho", "Girar el tablero"),
                ("V", "Desde arriba y de frente"),
                deshacer,
            ],
            Juego::Backgammon => vec![
                ("Coger y soltar, o dos clics", "Mover"),
                ("Espacio", "Recoger los dados"),
                ("Arrastrar con el derecho", "Girar el tablero"),
                ("V", "Desde arriba y de frente"),
                deshacer,
            ],
            Juego::Corazones | Juego::Picas => {
                vec![
                    ("Clic en una carta", "Jugarla"),
                    ("Botón derecho", "Una pista"),
                    ("Clic en la mesa  ·  Espacio", "No esperar"),
                ]
            }
        };
        let (cartas, columnas) = (self.e.juego().con_cartas(), self.e.con_columnas());
        let comunes = [
            Some(("H", "Pista")),
            columnas.then_some(("A", "Autocompletar")),
            Some(("N  ·  R  ·  D", "Nueva, repetir, del día")),
            Some(("J", "Menú de juegos")),
            Some(("E", "Mis marcas")),
            Some(match (cartas, self.e.juego().en_tres()) {
                (true, _) => ("M  ·  B  ·  S", "Mesa, baraja, sonido"),
                (_, true) => ("M  ·  B  ·  S", "Mesa, tablero, sonido"),
                _ => ("M  ·  S", "Mesa, sonido"),
            }),
            Some(("F10  ·  F11", "Menús, pantalla completa")),
        ];
        let teclas = suyas.into_iter().chain(comunes.into_iter().flatten());
        for (i, (tecla, que)) in teclas.enumerate() {
            let y = caja.y + (86.0 + i as f32 * 33.0) * k;
            if i > 0 {
                self.liso(Caja::new(izq, y - 16.5 * k, der - izq, k.max(1.0)), 0.0, con(BLANCO, 0.10));
            }
            self.texto(tecla, izq, y, 12.5 * k, Peso::Fuerte, con(ORO, 1.0));
            self.a_la_derecha(que, der, y, 12.5 * k, Peso::Medio, con(MARFIL, 0.85));
        }
    }

    fn acerca_de(&mut self, caja: Caja, k: f32) {
        let x = caja.centro().0;
        let lado = (104.0 * k).round();
        self.programa((x - lado / 2.0).round(), (caja.y + 34.0 * k).round(), lado);
        self.al_centro(NOMBRE, x, caja.y + 168.0 * k, 32.0 * k, Peso::Carta, con(MARFIL, 1.0));
        let version = format!("Versión {VERSION}  ·  SifG22");
        self.al_centro(&version, x, caja.y + 200.0 * k, 14.0 * k, Peso::Medio, con(MARFIL, 0.75));
        self.al_centro("support@sifg.net", x, caja.y + 222.0 * k, 14.0 * k, Peso::Medio, con(MARFIL, 0.75));
        for (i, texto) in [
            "Figuras de la baraja: Dmitry Fomin (dominio público)",
            "Letras: Figtree y DM Serif Display (OFL)",
            "Fichas del Mahjong: FluffyStuff (dominio público)",
            "Mesas, dorsos, tableros, icono y sonidos, hechos para este juego",
            "Un juego independiente, sin relación con Microsoft",
        ]
        .into_iter()
        .enumerate()
        {
            let y = caja.y + (268.0 + i as f32 * 21.0) * k;
            self.al_centro(texto, x, y, 12.5 * k, Peso::Medio, con(MARFIL, 0.55));
        }
    }

    /// Ancho, alto y minas, cada uno con sus botones de menos y de más.
    fn medidas(&mut self, caja: Caja, k: f32) {
        let e = self.e;
        let (ancho, alto, minas) = e.ajustes.propio.medidas();
        let hasta = (ancho - 1) * (alto - 1);
        let filas = [("Ancho", ancho, 30, 9), ("Alto", alto, 24, 9), ("Minas", minas, hasta, 10)];
        for (i, (nombre, cuanto, hasta, desde)) in filas.into_iter().enumerate() {
            let c = Caja::new(caja.x + 22.0 * k, caja.y + (72.0 + 56.0 * i as f32) * k, caja.w - 44.0 * k, 50.0 * k);
            if e.medida == i {
                self.liso(c, 12.0 * k, con(BLANCO, 0.06));
            }
            let y = c.centro().1;
            self.texto(nombre, c.x + 14.0 * k, y - 8.0 * k, 15.5 * k, Peso::Fuerte, con(MARFIL, 1.0));
            let limites = format!("De {desde} a {hasta}");
            self.texto(&limites, c.x + 14.0 * k, y + 11.0 * k, 12.0 * k, Peso::Medio, con(MARFIL, 0.6));
            let boton = |n: f32| Caja::new(c.x + c.w - (14.0 + 44.0 * n) * k, y - 18.0 * k, 38.0 * k, 36.0 * k);
            let pasos: [(f32, &str, i32); 4] = [(5.6, "−10", -10), (4.6, "−", -1), (1.9, "+", 1), (0.9, "+10", 10)];
            for (sitio, texto, paso) in pasos {
                let c = boton(sitio);
                let activo = if paso < 0 { cuanto > desde } else { cuanto < hasta };
                let sobre = activo && self.zona(c, Orden::Medida(i, paso));
                self.liso(c, 9.0 * k, con(BLANCO, if sobre { 0.20 } else { 0.09 }));
                let letra = if paso.abs() == 1 { 20.0 } else { 13.0 };
                let (x, y) = c.centro();
                self.al_centro(texto, x, y, letra * k, Peso::Fuerte, con(MARFIL, if activo { 1.0 } else { 0.25 }));
            }
            let medio = (boton(4.6).x + boton(4.6).w + boton(1.9).x) / 2.0;
            self.al_centro(&cuanto.to_string(), medio, y, 21.0 * k, Peso::Fuerte, con(ORO, 1.0));
        }
        let b = Caja::new(caja.x + caja.w - 150.0 * k, caja.y + caja.h - 62.0 * k, 120.0 * k, 36.0 * k);
        let (x, y) = (caja.x + 36.0 * k, b.centro().1);
        // Más o menos hasta ahí se consigue repartirlas para que se pueda razonar.
        let lineas = if minas * 5 <= ancho * alto {
            ["Con estas minas se suele", "poder razonar entero"]
        } else {
            ["Con tantas minas puede", "que toque adivinar"]
        };
        for (i, linea) in lineas.into_iter().enumerate() {
            self.texto(linea, x, y + (i as f32 * 18.0 - 9.0) * k, 12.5 * k, Peso::Medio, con(MARFIL, 0.6));
        }
        self.boton(b, "Jugar", 15.0 * k, Orden::Nivel(e.ajustes.propio), true);
    }

    fn elegir_numero(&mut self, caja: Caja, k: f32) {
        let e = self.e;
        let c = Caja::new(caja.x + 30.0 * k, caja.y + 72.0 * k, caja.w - 60.0 * k, 48.0 * k);
        self.liso(c, 12.0 * k, [0.0, 0.0, 0.0, 0.32]);
        self.borde(c, 12.0 * k, 1.5 * k, con(ORO, 0.8));
        let y = c.centro().1;
        if e.numero.is_empty() {
            self.texto("Escribe un número", c.x + 18.0 * k, y, 16.0 * k, Peso::Medio, con(MARFIL, 0.40));
        } else {
            let numero = miles(e.numero.parse().unwrap_or(0));
            self.texto(&numero, c.x + 18.0 * k, y, 22.0 * k, Peso::Medio, con(MARFIL, 1.0));
            let x = c.x + 21.0 * k + self.ancho(&numero, 22.0 * k, Peso::Medio);
            self.liso(Caja::new(x, y - 12.0 * k, 2.0 * k, 24.0 * k), 0.0, con(ORO, 1.0));
        }
        let y = caja.y + caja.h - 62.0 * k;
        self.texto("El mismo número da", caja.x + 30.0 * k, y + 9.0 * k, 12.5 * k, Peso::Medio, con(MARFIL, 0.6));
        self.texto(
            "siempre la misma partida",
            caja.x + 30.0 * k,
            y + 27.0 * k,
            12.5 * k,
            Peso::Medio,
            con(MARFIL, 0.6),
        );
        let b = Caja::new(caja.x + caja.w - 150.0 * k, y, 120.0 * k, 36.0 * k);
        if !e.numero.is_empty() {
            self.boton(b, "Jugar", 15.0 * k, Orden::Numero, true);
        }
    }
}
