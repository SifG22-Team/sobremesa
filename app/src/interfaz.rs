//! Todo lo que no son cartas: la barra de arriba con sus menús, la de abajo, los avisos y los paneles.
//! Se vuelve a componer en cada cuadro; las zonas que se pulsan salen de la misma cuenta que lo que se pinta.

use crate::ajustes::Interruptor as I;
use crate::arte::{icono, Baraja, Mesa, Peso, MUESTRA};
use crate::cuadro::{Caja, Clase, Cosa, Cuadro, Pieza, Texto, Zona, BASE};
use crate::escena::{Escena, Orden};
use crate::juego::{Juego, MODOS};
use crate::marcas::{self, Marca};
use crate::marco::{Boton, Zonas};
use crate::{NOMBRE, VERSION};
use nucleo::partida::{Puntos, Reglas};
use nucleo::salida::Salida;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Panel {
    Juegos,
    Aspecto,
    Marcas,
    Dias,
    Ayuda,
    Acerca,
    Numero,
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

const MARFIL: [f32; 3] = [0.98, 0.95, 0.87];
const ORO: [f32; 3] = [0.96, 0.79, 0.45];
const NOCHE: [f32; 3] = [0.09, 0.07, 0.04];
const BLANCO: [f32; 3] = [1.0, 1.0, 1.0];

const TITULOS: [(&str, Orden); 4] = [
    ("Juego", Orden::Menu(0)),
    ("Opciones", Orden::Menu(1)),
    ("Aspecto", Orden::Panel(Panel::Aspecto)),
    ("Ayuda", Orden::Menu(2)),
];
const MAC: bool = cfg!(target_os = "macos");
const DESHACER: &str = if MAC { "Cmd+Z" } else { "Ctrl+Z" };
const REHACER: &str = if MAC { "Mayús+Cmd+Z" } else { "Ctrl+Y" };

fn con(color: [f32; 3], a: f32) -> [f32; 4] {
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

fn reloj(s: u32) -> String {
    format!("{}:{:02}", s / 60, s % 60)
}

fn cuantas(n: i64, una: &str, varias: &str) -> String {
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
struct Pluma<'a> {
    e: &'a Escena,
    c: &'a mut Cuadro,
    opaca: f32,
    viva: bool,
    baja: f32,
}

impl Pluma<'_> {
    fn pieza(&mut self, caja: Caja, pieza: Pieza) {
        let (x, y) = caja.centro();
        let medio = (caja.w / 2.0, caja.h / 2.0);
        self.c.pieza(Pieza { centro: (x, y + self.baja), medio, opaca: pieza.opaca * self.opaca, ..pieza });
    }

    fn liso(&mut self, caja: Caja, radio: f32, tinte: [f32; 4]) {
        self.pieza(caja, Pieza { clase: Clase::Liso, radio, tinte, ..BASE });
    }

    fn borde(&mut self, caja: Caja, radio: f32, grosor: f32, tinte: [f32; 4]) {
        self.pieza(caja, Pieza { clase: Clase::Liso, radio, tinte, realce: grosor, ..BASE });
    }

    /// Una lámina de cristal ahumado con su sombra.
    fn cristal(&mut self, caja: Caja, radio: f32, sombra: f32) {
        let baja = Caja { y: caja.y + sombra * 0.45, ..caja };
        self.pieza(baja, Pieza { clase: Clase::Sombra, radio: sombra, tinte: [0.0, 0.0, 0.0, 0.55], ..BASE });
        let (r, g, b) = self.e.ajustes.mesa.sombra();
        let tinte = [r, g, b].map(|c| c as f32 / 255.0 * 1.25);
        self.pieza(caja, Pieza { clase: Clase::Barra, radio, realce: 1.0, tinte: con(tinte, 0.52), ..BASE });
    }

    fn ancho(&self, texto: &str, cuerpo: f32, peso: Peso) -> f32 {
        self.e.letras.ancho(texto, cuerpo, peso)
    }

    /// `y` es el centro de la línea.
    fn texto(&mut self, texto: &str, x: f32, y: f32, cuerpo: f32, peso: Peso, color: [f32; 4]) {
        let color = [color[0], color[1], color[2], color[3] * self.opaca];
        let en = (x, y + cuerpo * 0.355 + self.baja);
        self.c.cosas.push(Cosa::Texto(Texto { texto: texto.to_owned(), cuerpo, peso, en, color }));
    }

    fn al_centro(&mut self, texto: &str, x: f32, y: f32, cuerpo: f32, peso: Peso, color: [f32; 4]) {
        let ancho = self.ancho(texto, cuerpo, peso);
        self.texto(texto, x - ancho / 2.0, y, cuerpo, peso, color);
    }

    fn a_la_derecha(&mut self, texto: &str, x: f32, y: f32, cuerpo: f32, peso: Peso, color: [f32; 4]) {
        let ancho = self.ancho(texto, cuerpo, peso);
        self.texto(texto, x - ancho, y, cuerpo, peso, color);
    }

    fn icono(&mut self, icono: char, centro: (f32, f32), cuerpo: f32, color: [f32; 4]) {
        self.texto(&icono.to_string(), centro.0 - cuerpo * 0.625, centro.1, cuerpo, Peso::Fuerte, color);
    }

    fn programa(&mut self, x: f32, y: f32, lado: f32) {
        let texto = Texto {
            texto: "icono".into(),
            cuerpo: lado,
            peso: Peso::Dibujo,
            en: (x, y + self.baja),
            color: [1.0, 1.0, 1.0, self.opaca],
        };
        self.c.cosas.push(Cosa::Texto(texto));
    }

    fn lineas(&self, texto: &str, ancho: f32, cuerpo: f32, peso: Peso) -> Vec<String> {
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
    fn parrafo(&mut self, texto: &str, x: f32, y: f32, ancho: f32, cuerpo: f32, color: [f32; 4]) -> f32 {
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
    fn zona(&mut self, caja: Caja, orden: Orden) -> bool {
        if self.viva {
            self.c.zonas.push(Zona { caja, orden });
        }
        self.sobre(caja)
    }

    fn boton(&mut self, caja: Caja, texto: &str, cuerpo: f32, orden: Orden, principal: bool) {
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

/// Cómo ha quedado repartida la barra de abajo.
struct Mandos {
    botones: Vec<(Mando, Caja, bool)>,
    marcador: (f32, Vec<(String, f32, f32)>),
    caja: Caja,
}

impl Escena {
    /// Qué se haría al pulsar ahí, si hay algo que no sean cartas.
    pub(crate) fn orden_en(&self, p: (f32, f32)) -> Option<Orden> {
        if p.0 < 0.0 {
            return None;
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
            libre: self.capa_abierta,
        }
    }

    pub(crate) fn interfaz(&self, c: &mut Cuadro) {
        // Un panel tapa lo demás; un menú deja pasar de uno a otro.
        let en_panel = self.capa_abierta && matches!(self.capa, Some(Capa::Panel(_)));
        let mut p = Pluma { e: self, c, opaca: 1.0, viva: !self.capa_abierta, baja: 0.0 };
        p.abajo();
        p.viva = !en_panel;
        p.arriba();
        p.viva = !en_panel;
        if self.fiesta.is_some_and(|t| t > 0.8) {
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
        for (i, (texto, _)) in TITULOS.iter().enumerate() {
            let w = self.letras.ancho(texto, 13.5 * e, Peso::Medio) + 20.0 * e;
            cajas.push((i, Caja::new(x, self.cima * 0.15, w, self.cima * 0.7)));
            x += w;
        }
        cajas
    }

    fn lineas_del_menu(&self, i: usize) -> Vec<Option<Linea>> {
        let a = &self.ajustes;
        let interruptor = |texto, tecla, i| con_marca(texto, tecla, Orden::Interruptor(i), a.esta(i));
        match i {
            0 => vec![
                linea("Cambiar de juego…", "J", Orden::Panel(Panel::Juegos)),
                None,
                linea("Nueva partida", "N", Orden::Nueva),
                linea("Repetir esta partida", "R", Orden::Repetir),
                linea("Partida del día", "D", Orden::Dia(marcas::hoy())),
                linea("Calendario…", "", Orden::Panel(Panel::Dias)),
                linea("Elegir número…", "", Orden::Panel(Panel::Numero)),
                None,
                si(linea("Deshacer", DESHACER, Orden::Deshacer), self.partida.se_puede_deshacer()),
                si(linea("Rehacer", REHACER, Orden::Rehacer), self.partida.rehacer().is_some()),
                None,
                linea("Mis marcas…", "E", Orden::Panel(Panel::Marcas)),
                linea("Salir", "", Orden::Salir),
            ],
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
                        ],
                        Some(subir),
                    ),
                    Juego::Spider => (
                        vec![
                            palos("Un palo: fácil", 1),
                            palos("Dos palos: intermedio", 2),
                            palos("Cuatro palos: difícil", 4),
                        ],
                        None,
                    ),
                };
                let comunes = [
                    interruptor("Autocompletar sin preguntar", "", I::Acabar),
                    interruptor("Un destello si me quedo parado", "", I::Guinos),
                    interruptor("Sonido", "S", I::Sonido),
                    None,
                    linea("Pantalla completa", "F11", Orden::Pantalla),
                ];
                let clic = interruptor("Un clic lleva la carta a su sitio", "", I::Clic);
                propias.into_iter().chain([None, clic]).chain(subir).chain(comunes).collect::<Vec<_>>()
            }
            .into_iter()
            .chain(self.actualizable.then(|| {
                let texto = if self.con_paquete { "Avisar de las versiones nuevas" } else { "Actualizarse sola" };
                interruptor(texto, "", I::Nuevas)
            }))
            .collect(),
            _ => vec![
                linea("Dame una pista", "H", Orden::Pista),
                si(linea("Autocompletar", "A", Orden::Completar), self.lista.is_some()),
                si(linea("Acábala tú desde aquí", "", Orden::Resolver), !self.partida.ganada()),
                None,
                linea("Cómo se juega", "F1", Orden::Panel(Panel::Ayuda)),
                match &self.nueva {
                    Some(version) => linea(format!("Actualizar a la {version}"), "", Orden::Actualizar),
                    None => si(linea("Buscar una versión nueva", "", Orden::BuscarNueva), self.actualizable),
                },
                linea(format!("Acerca de {NOMBRE}"), "", Orden::Panel(Panel::Acerca)),
            ],
        }
    }

    /// Las teclas que se quedan los menús y los paneles. Devuelve si la ha usado.
    pub fn teclea(&mut self, tecla: Tecla) -> bool {
        let Some(capa) = self.capa.filter(|_| self.capa_abierta) else { return false };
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
            (Capa::Panel(_), Tecla::Entrar) => self.cerrar(),
            _ => {}
        }
        true
    }

    /// Lo que pasa al elegir una línea de un menú: las que son de encender y apagar lo dejan abierto.
    fn elegir(&mut self, orden: Orden) {
        if !matches!(
            orden,
            Orden::Interruptor(_) | Orden::Robar(_) | Orden::Puntos(_) | Orden::Palos(_) | Orden::Panel(_)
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
        let puntos = self.partida.puntos() as i64;
        match self.partida.reglas {
            Reglas::Solitario { puntos: Puntos::Ninguno, .. } => None,
            Reglas::Solitario { puntos: Puntos::Vegas, .. } => Some(cuantas(puntos, "ficha", "fichas")),
            _ => Some(cuantas(puntos, "punto", "puntos")),
        }
    }

    fn cuerpo(&self) -> f32 {
        (1.30 * self.u).clamp(12.5 * self.escala, 19.0 * self.escala)
    }

    fn mandos(&self) -> Mandos {
        let sola = self.sola();
        let suena = self.ajustes.esta(I::Sonido);
        let mando = |orden, icono, texto, activo, oro| Mando { orden, icono, texto, activo, oro };
        let hay = !self.partida.ganada();
        let grupos = || {
            let (texto, icono) = if sola { ("Parar", icono::PARAR) } else { ("Autocompletar", icono::SOLA) };
            [
                vec![
                    mando(Orden::Nueva, icono::NUEVA, "Nueva", true, false),
                    mando(Orden::Deshacer, icono::DESHACER, "Deshacer", self.partida.se_puede_deshacer(), false),
                    mando(Orden::Rehacer, icono::REHACER, "", self.partida.rehacer().is_some(), false),
                ],
                vec![
                    mando(Orden::Pista, icono::PISTA, "Pista", hay, false),
                    mando(Orden::Completar, icono, texto, hay, hay && (sola || self.lista.is_some())),
                    mando(
                        Orden::Interruptor(I::Sonido),
                        if suena { icono::SONIDO } else { icono::MUDO },
                        "",
                        true,
                        false,
                    ),
                ],
            ]
        };
        let cuerpo = self.cuerpo();
        let grande = cuerpo * 1.22;
        let puntos = self.puntos_escritos().map(|t| {
            let molde = if t.contains("ficha") { "−000 fichas" } else { "00.000 puntos" };
            (t, molde)
        });
        let jugadas = (cuantas(self.partida.jugadas() as i64, "jugada", "jugadas"), "000 jugadas");
        let ancho = |t: &str, c: f32, p: Peso| self.letras.ancho(t, c, p);
        let separa = cuerpo * 1.15;
        let repartir = |nivel: u8| {
            // El marcador, con sitio de sobra para que nada baile al crecer los números.
            let mut trozos = vec![(reloj(self.partida.segundos()), grande, ancho("00:00", grande, Peso::Medio))];
            let extra = puntos.iter().chain((nivel < 2).then_some(&jugadas));
            trozos.extend(extra.map(|(t, molde)| (t.clone(), cuerpo, ancho(molde, cuerpo, Peso::Medio))));
            let marcador = trozos.iter().map(|t| t.2).sum::<f32>() + separa * (trozos.len() - 1) as f32;
            let (hueco, dentro) =
                if nivel == 0 { (0.35 * cuerpo, 0.75 * cuerpo) } else { (0.1 * cuerpo, 0.5 * cuerpo) };
            let mut x = 0.0;
            let mut centro = 0.0;
            let mut botones = Vec::new();
            for (g, grupo) in grupos().into_iter().enumerate() {
                if g == 1 {
                    centro = x + cuerpo * 1.2 + marcador / 2.0;
                    x += marcador + cuerpo * 2.4;
                }
                for m in grupo {
                    let letrero = nivel == 0 && !m.texto.is_empty();
                    // «Parar» ocupa lo mismo que «Autocompletar», para que la barra no cambie.
                    let molde = if m.orden == Orden::Completar { "Autocompletar" } else { m.texto };
                    let w = cuerpo * 1.25
                        + dentro * 2.0
                        + if letrero { cuerpo * 0.45 + ancho(molde, cuerpo, Peso::Fuerte) } else { 0.0 };
                    botones.push((m, Caja::new(x, 0.0, w, 0.0), letrero));
                    x += w + hueco;
                }
                x -= hueco;
            }
            (botones, centro, trozos, x)
        };
        let cabe = self.tam.0 - 24.0 * self.escala - cuerpo;
        let nivel = (0..2).find(|&n| repartir(n).3 <= cabe).unwrap_or(2);
        let (mut botones, centro, trozos, total) = repartir(nivel);
        let medio = (2.05 * self.u).max(cuerpo * 1.25);
        let y = self.tam.1 - medio - 1.1 * self.u;
        let desde = (self.tam.0 - total) / 2.0;
        for (_, caja, _) in &mut botones {
            let alto = medio * 2.0 - cuerpo * 0.7;
            *caja = Caja { x: caja.x + desde, y: y - alto / 2.0, h: alto, ..*caja };
        }
        let caja = Caja::new(desde - cuerpo * 0.4, y - medio, total + cuerpo * 0.8, medio * 2.0);
        Mandos { botones, marcador: (centro + desde, trozos), caja }
    }

    /// Dónde empieza la barra de abajo.
    pub(crate) fn alto_de_mandos(&self) -> f32 {
        self.mandos().caja.y
    }
}

impl Pluma<'_> {
    fn abajo(&mut self) {
        let e = self.e;
        let m = e.mandos();
        let cuerpo = e.cuerpo();
        let sombra = Caja { y: m.caja.y + 0.5 * e.u, ..m.caja };
        self.pieza(sombra, Pieza { clase: Clase::Sombra, radio: 1.2 * e.u, tinte: [0.0, 0.0, 0.0, 0.5], ..BASE });
        self.pieza(m.caja, Pieza { clase: Clase::Barra, radio: m.caja.h / 2.0, ..BASE });
        self.zona(m.caja, Orden::Nada);
        for (b, caja, letrero) in m.botones {
            let sobre = if b.activo { self.zona(caja, b.orden) } else { false };
            let radio = caja.h / 2.0;
            if b.oro {
                let halo = Pieza { clase: Clase::Sombra, radio: cuerpo * 0.9, tinte: con(ORO, 0.40), ..BASE };
                self.pieza(caja, halo);
                self.liso(caja, radio, con(ORO, if sobre { 1.0 } else { 0.92 }));
            } else if sobre {
                self.liso(caja, radio, con(BLANCO, 0.12));
            }
            let color = match (b.oro, b.activo, sobre) {
                (true, ..) => con(NOCHE, 1.0),
                (_, false, _) => con(MARFIL, 0.30),
                (_, _, true) => con(MARFIL, 1.0),
                _ => con(MARFIL, 0.84),
            };
            let y = caja.centro().1;
            let texto = if letrero { b.texto } else { "" };
            let ancho =
                cuerpo * 1.25 + if letrero { cuerpo * 0.45 + self.ancho(texto, cuerpo, Peso::Fuerte) } else { 0.0 };
            let x = caja.centro().0 - ancho / 2.0;
            self.icono(b.icono, (x + cuerpo * 0.625, y), cuerpo, color);
            self.texto(texto, x + cuerpo * 1.70, y, cuerpo, Peso::Fuerte, color);
        }
        // El marcador, repartido alrededor de su centro.
        let (centro, trozos) = m.marcador;
        let anchos: Vec<f32> = trozos.iter().map(|(t, c, _)| self.ancho(t, *c, Peso::Medio)).collect();
        let separa = cuerpo * 1.15;
        let y = m.caja.centro().1;
        let mut x = centro - (anchos.iter().sum::<f32>() + separa * (trozos.len() - 1) as f32) / 2.0;
        for (i, ((t, c, _), w)) in trozos.iter().zip(anchos).enumerate() {
            if i > 0 {
                let r = cuerpo * 0.09;
                self.liso(Caja::new(x - separa / 2.0 - r, y - r, 2.0 * r, 2.0 * r), r, con(MARFIL, 0.45));
            }
            self.texto(t, x, y, *c, Peso::Medio, con(MARFIL, if i == 0 { 1.0 } else { 0.82 }));
            x += w + separa;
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
            // El icono también sirve para cambiar de juego.
            let caja = Caja::new(5.0 * k, alto * 0.1, 32.0 * k, alto * 0.8);
            if self.zona(caja, Orden::Panel(Panel::Juegos)) {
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
        self.titulo(titulos.last().map_or(0.0, |t| t.1.x + t.1.w) + 14.0 * k, fin);
    }

    /// En medio de la barra: qué partida es y si todavía se puede ganar.
    fn titulo(&mut self, desde: f32, hasta: f32) {
        let e = self.e;
        let k = e.escala;
        let cuerpo = 12.5 * k;
        let nombre = match e.dia {
            Some(dia) => format!("Partida del {}", marcas::dia_escrito(dia)),
            None => format!("Partida {}", miles(e.partida.numero as i64)),
        };
        let nombre = match e.partida.reglas {
            Reglas::Spider { palos: 1 } => nombre + ", un palo",
            Reglas::Spider { palos: 2 } => nombre + ", dos palos",
            Reglas::Spider { .. } => nombre + ", cuatro palos",
            Reglas::Solitario { .. } => nombre,
        };
        let (color, estado) = match e.salida() {
            _ if e.partida.ganada() => (ORO, "Ganada"),
            Some(Salida::Si(_)) => ([0.36, 0.90, 0.56], "Se puede ganar"),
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
        let mut x = (e.tam.0 / 2.0 - total / 2.0).clamp(desde, hasta - total);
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
        let titulo = TITULOS.iter().position(|t| t.1 == Orden::Menu(i)).unwrap_or(0);
        let x = e.titulos()[titulo].1.x.min(e.tam.0 - ancho - 6.0 * k);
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
        let abajo = e.alto_de_mandos() - 10.0 * k;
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
        let jugadas = cuantas(e.partida.jugadas() as i64, "jugada", "jugadas");
        let resumen = format!("{}{puntos}  ·  {jugadas}", reloj(e.partida.segundos()));
        con_letras(self, &resumen, caja.y + 101.0 * k, 16.5 * k, Peso::Medio, MARFIL, 0.88, 1.5);
        let mut y = caja.y + 132.0 * k;
        for (i, l) in r.lineas.iter().enumerate() {
            con_letras(self, l, y, 14.5 * k, Peso::Fuerte, ORO, 1.0, 1.9 + i as f32 * 0.25);
            y += 25.0 * k;
        }
        let y = caja.y + h - 62.0 * k;
        self.boton(Caja::new(x - 172.0 * k, y, 166.0 * k, 38.0 * k), "Repetir esta", 15.0 * k, Orden::Repetir, false);
        self.boton(Caja::new(x + 6.0 * k, y, 166.0 * k, 38.0 * k), "Otra partida", 15.0 * k, Orden::Nueva, true);
    }

    /// Un panel en medio de la ventana. Todo va en puntos sin escalar y `k` los lleva a la pantalla.
    fn panel(&mut self, panel: Panel) {
        let e = self.e;
        let (w, h, titulo) = match panel {
            Panel::Juegos => (572.0, 322.0, "¿A qué jugamos?"),
            Panel::Aspecto => (644.0, 532.0, "Aspecto"),
            Panel::Marcas if e.juego() == Juego::Spider => (846.0, 442.0, "Mis marcas del Spider"),
            Panel::Marcas => (600.0, 442.0, "Mis marcas del Solitario"),
            Panel::Dias => {
                let (primero, cuantos) = e.mes.dias();
                let filas = (marcas::columna(primero) + cuantos).div_ceil(7);
                (430.0, 210.0 + 46.0 * filas as f32, "Partida del día")
            }
            Panel::Ayuda => (680.0, 474.0, "Cómo se juega"),
            Panel::Acerca => (420.0, 356.0, ""),
            Panel::Numero => (380.0, 218.0, "Elegir número"),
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
            Panel::Juegos => self.juegos(caja, k),
            Panel::Aspecto => self.aspecto(caja, k),
            Panel::Marcas => self.marcas(caja, k),
            Panel::Dias => self.dias(caja, k),
            Panel::Ayuda => self.ayuda(caja, k),
            Panel::Acerca => self.acerca_de(caja, k),
            Panel::Numero => self.elegir_numero(caja, k),
        }
    }

    fn juegos(&mut self, caja: Caja, k: f32) {
        let e = self.e;
        let (ancho, alto) = (248.0 * k, 156.0 * k);
        for (i, juego) in Juego::TODOS.into_iter().enumerate() {
            let c = Caja::new(caja.x + 30.0 * k + i as f32 * (ancho + 16.0 * k), caja.y + 74.0 * k, ancho, alto);
            let sobre = self.zona(Caja { h: alto + 74.0 * k, ..c }, Orden::Juego(juego));
            let actual = e.juego() == juego;
            if actual || sobre {
                self.borde(c.crece(4.0 * k), 16.0 * k, 2.0 * k, con(ORO, if actual { 1.0 } else { 0.45 }));
            }
            self.pieza(c, Pieza { clase: Clase::Muestra, dibujo: e.ajustes.mesa as usize, radio: 12.0 * k, ..BASE });
            // Un abanico: los cuatro ases o una escalera de picas.
            let (cartas, queda): (&[usize], _) = match juego {
                Juego::Solitario => (&[0, 13, 26, 39], "Siete columnas y cuatro bases"),
                Juego::Spider => (&[12, 11, 10, 9, 8, 7], "Dos barajas y ocho escaleras"),
            };
            let (cw, ch) = (58.0 * k, 87.0 * k);
            let abre = if sobre { 1.12 } else { 1.0 };
            for (n, &dibujo) in cartas.iter().enumerate() {
                let t = n as f32 / (cartas.len() - 1) as f32 * 2.0 - 1.0;
                let giro = t * 0.42 * abre;
                let (x, y) = (c.centro().0 + t * 58.0 * k * abre, c.y + 84.0 * k + t * t * 13.0 * k);
                let carta = Caja::new(x - cw / 2.0, y - ch / 2.0, cw, ch);
                let sombra = Pieza { clase: Clase::Sombra, radio: 6.0 * k, tinte: [0.0, 0.0, 0.0, 0.6], giro, ..BASE };
                self.pieza(Caja { y: carta.y + 3.0 * k, ..carta }, sombra);
                self.pieza(carta, Pieza { clase: Clase::Cara, dibujo, radio: 4.8 * k, giro, ..BASE });
            }
            let y = c.y + alto;
            self.texto(juego.nombre(), c.x + 2.0 * k, y + 25.0 * k, 22.0 * k, Peso::Carta, con(MARFIL, 1.0));
            let estado = match (actual, e.esperan.contains(&juego)) {
                (true, _) => "Jugando",
                (_, true) => "A medias",
                _ => "",
            };
            self.a_la_derecha(estado, c.x + ancho - 2.0 * k, y + 25.0 * k, 13.0 * k, Peso::Fuerte, con(ORO, 1.0));
            self.texto(queda, c.x + 2.0 * k, y + 51.0 * k, 13.5 * k, Peso::Medio, con(MARFIL, 0.72));
        }
    }

    fn aspecto(&mut self, caja: Caja, k: f32) {
        let e = self.e;
        let (ancho, alto) = (186.0 * k, 104.0 * k);
        for (i, mesa) in Mesa::TODAS.into_iter().enumerate() {
            let x = caja.x + 30.0 * k + (i % 3) as f32 * (ancho + 13.0 * k);
            let y = caja.y + 76.0 * k + (i / 3) as f32 * (alto + 38.0 * k);
            let c = Caja::new(x, y, ancho, alto);
            let sobre = self.zona(Caja { h: alto + 28.0 * k, ..c }, Orden::Mesa(mesa));
            let elegida = e.ajustes.mesa == mesa;
            if elegida || sobre {
                self.borde(c.crece(4.0 * k), 14.0 * k, 2.0 * k, con(ORO, if elegida { 1.0 } else { 0.45 }));
            }
            self.pieza(c, Pieza { clase: Clase::Muestra, dibujo: i, radio: 10.0 * k, ..BASE });
            // El dorso y una carta, para verlas sobre su mesa.
            let (cw, ch) = (42.0 * k, 63.0 * k);
            let puestas =
                [(Clase::Dorso, mesa.dorso(), 24.0), (Clase::Cara, MUESTRA + e.ajustes.baraja as usize, 72.0)];
            for (clase, dibujo, dx) in puestas {
                let c = Caja::new(x + dx * k, y + 21.0 * k, cw, ch);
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
        let y = caja.y + 376.0 * k;
        self.liso(Caja::new(caja.x + 30.0 * k, y - 14.0 * k, caja.w - 60.0 * k, k.max(1.0)), 0.0, con(BLANCO, 0.12));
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

    fn marcas(&mut self, caja: Caja, k: f32) {
        let e = self.e;
        let modos = e.juego().modos();
        let n = modos.len() as f32;
        let ancho = (caja.w - 60.0 * k - 16.0 * k * (n - 1.0)) / n;
        for (i, (modo, m)) in MODOS[modos.clone()].iter().zip(&e.marcas.de[modos]).enumerate() {
            let c = Caja::new(caja.x + 30.0 * k + i as f32 * (ancho + 16.0 * k), caja.y + 72.0 * k, ancho, 296.0 * k);
            self.liso(c, 14.0 * k, con(BLANCO, 0.06));
            self.una_marca(c, k, modo.titulo, m);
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

    fn una_marca(&mut self, c: Caja, k: f32, titulo: &str, m: &Marca) {
        let (x, fin) = (c.x + 20.0 * k, c.x + c.w - 20.0 * k);
        self.texto(titulo, x, c.y + 26.0 * k, 14.0 * k, Peso::Fuerte, con(ORO, 1.0));
        let nada = || "—".to_owned();
        let ciento = format!("{} %", (m.ganadas * 100 + m.jugadas / 2) / m.jugadas.max(1));
        self.texto(&ciento, x, c.y + 68.0 * k, 44.0 * k, Peso::Carta, con(MARFIL, 1.0));
        let ganadas = format!("{} de {}", miles(m.ganadas as i64), miles(m.jugadas as i64));
        self.a_la_derecha(&ganadas, fin, c.y + 60.0 * k, 14.0 * k, Peso::Medio, con(MARFIL, 0.9));
        self.a_la_derecha("ganadas", fin, c.y + 79.0 * k, 12.0 * k, Peso::Medio, con(MARFIL, 0.55));
        let filas = [
            ("Ganadas seguidas", m.racha.to_string()),
            ("La mejor racha", m.mejor_racha.to_string()),
            ("Mejor tiempo", m.tiempo.map_or_else(nada, reloj)),
            ("Más puntos", m.puntos.map_or_else(nada, |p| miles(p as i64))),
            ("Menos jugadas", m.movimientos.map_or_else(nada, |n| n.to_string())),
        ];
        for (i, (que, cuanto)) in filas.iter().enumerate() {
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
        let spider = self.e.juego() == Juego::Spider;
        let textos = if spider {
            [
                "Haz ocho escaleras del rey al as, cada una de un solo palo. Al completarlas se retiran solas.",
                "Cada carta va sobre una de un punto más, sea del palo que sea. Pero solo se mueven juntas las que van seguidas y son del mismo palo.",
                "En una columna vacía cabe cualquiera.",
                "Cuando no veas nada más, pulsa el mazo: cae una carta en cada columna. No puede haber ninguna vacía.",
                "Si te atascas, pide una pista: te dice qué mover y por qué. El punto de arriba está verde si sé cómo ganarla.",
            ]
        } else {
            [
                "Sube las cuatro bases por palos, del as al rey.",
                "En las columnas, cada carta va sobre una de un punto más y del otro color. Las escaleras se mueven enteras.",
                "En una columna vacía solo entra un rey.",
                "Si te atascas, pide una pista: te dice qué mover y por qué. El punto de arriba está verde mientras se pueda ganar.",
                "Con todo a la vista, Autocompletar la termina. También puede acabarla el ordenador desde cualquier momento, pero entonces no cuenta.",
            ]
        };
        for texto in textos {
            y = self.parrafo(texto, x, y, 292.0 * k, 14.0 * k, con(MARFIL, 0.90)) + 12.0 * k;
        }
        let (izq, der) = (caja.x + 362.0 * k, caja.x + caja.w - 30.0 * k);
        let teclas = [
            ("Coger y soltar, o un clic", "Mover"),
            if spider { ("Espacio", "Repartir") } else { ("Botón derecho", "Subir todo lo que pueda") },
            if spider { ("Retroceso", "Deshacer") } else { ("Espacio", "Robar") },
            ("H", "Pista"),
            ("A", "Autocompletar"),
            (if MAC { "Cmd+Z" } else { "Ctrl+Z  ·  Ctrl+Y" }, if MAC { "Deshacer" } else { "Deshacer y rehacer" }),
            ("N  ·  R  ·  D", "Nueva, repetir, del día"),
            ("J", "Cambiar de juego"),
            ("E", "Mis marcas"),
            ("M  ·  B  ·  S", "Mesa, baraja, sonido"),
            ("F10  ·  F11", "Menús, pantalla completa"),
        ];
        for (i, (tecla, que)) in teclas.into_iter().enumerate() {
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
            "Mesas, dorsos, icono y sonidos, hechos para este juego",
        ]
        .into_iter()
        .enumerate()
        {
            let y = caja.y + (268.0 + i as f32 * 21.0) * k;
            self.al_centro(texto, x, y, 12.5 * k, Peso::Medio, con(MARFIL, 0.55));
        }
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
