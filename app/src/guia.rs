//! El modo guía: una partida de verdad en la que se señala cada cosa, se pide cada jugada y se cuenta por qué.
//! Las cartas son siempre las mismas, y se sabe cómo ganarla. Cada jugada enseña una idea nueva mientras las haya.

use crate::aparte::{self, Leccion};
use crate::arte::{icono, Peso};
use crate::cuadro::Caja;
use crate::escena::{Escena, Orden, Sonido};
use crate::interfaz::{con, Pluma, Tecla, BLANCO, MARFIL, ORO};
use crate::juego::Juego;
use crate::minas::{explicar, Tablero};
use crate::pistas::{mayuscula, Pista};
use nucleo::baraja::Carta;
use nucleo::minas::{Campo, Casilla, Deduccion, Nivel, Porque};
use nucleo::partida::{Jugada, Partida, Puntos, Reglas, Sitio};
use nucleo::salida::{con_salida, Salida};

/// Lo que se pide desde los botones de la guía.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Guiado {
    Empieza(Juego),
    Sigue,
    Atras,
    /// Que la jugada la haga el ordenador.
    Hazla,
    /// Seguir hasta el final de la partida, ya con todo explicado.
    Acompana,
    Sale,
}

/// Cada cosa que hay que aprender.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Idea {
    As,
    Subir,
    Sobre,
    Tira,
    Destapar,
    Vaciar,
    Robar,
    DarLaVuelta,
    Descarte,
    Rey,
    MismoPalo,
    OtroPalo,
    Repartir,
    Completar,
    Celda,
    DeCelda,
    AVacia,
    Primera,
    Numeros,
    Mina,
    Segura,
    Alrededor,
    Comparar,
    Contar,
    Pase,
    PrimeraBaza,
    PorDebajo,
    Salir,
    Soltar,
    Apuesta,
    Ganar,
    Fallar,
    Pareja,
    Libres,
    Familias,
    Seguras,
    Centro,
    Sacar,
    Enrocar,
    Comer,
    Cadena,
    Cambiar,
    Defender,
    Amenazar,
    Jaque,
    Mate,
    Coronar,
    Entregar,
    Apoyar,
    Avanzar,
    Cerrar,
    Escapar,
    Entrar,
    Correr,
    /// Algo que no hace falta explicar.
    Otra,
    // El Tintero.
    Raya,
    SuColor,
    Tiempo,
}

/// Qué parte de la mesa se señala.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Senal {
    Nada,
    Mazo,
    Bases,
    Columnas,
    Celdas,
    Tablero,
    /// Una casilla y las que la tocan.
    Corro(usize),
    /// Una parte de la mesa de los juegos que llevan la suya.
    Parte(u8),
}

struct Paso {
    titulo: &'static str,
    texto: &'static str,
    senal: Senal,
}

/// Lo que tiene que hacer el jugador para seguir.
#[derive(Clone, PartialEq, Debug)]
enum Espera {
    /// Leer y pulsar «Siguiente».
    Boton,
    Jugada(Jugada),
    Abrir(Vec<usize>),
    Marcar(Vec<usize>),
    /// Lo que pida el juego que lleva su propia mesa, y mirar lo que hacen los demás.
    Otro,
    Mira,
    /// Ya lo ha visto todo: elegir si sigue.
    Elegir,
    Nada,
}

pub(crate) struct Guia {
    /// Por qué explicación del principio va. Al pasar de la última se empieza a jugar.
    paso: usize,
    vistas: Vec<Idea>,
    acompana: bool,
    titulo: String,
    texto: String,
    senal: Senal,
    espera: Espera,
    /// Segundos que lleva lo que se está contando, y los que hace que se ha equivocado.
    t: f32,
    reparo: Option<(String, f32)>,
    /// Lo llena que está la barra de lo aprendido.
    avance: f32,
}

/// Lo que dura a la vista el porqué de un error.
const REPARO: f32 = 5.0;

/// El reparto de cada guía: el que enseña más en menos jugadas. Salen de la prueba `los_repartos_de_la_guia`.
pub(crate) fn reparto(juego: Juego) -> u64 {
    match juego {
        Juego::Solitario => 200_866,
        Juego::Spider => 338,
        Juego::CartaBlanca => 13_388,
        Juego::Buscaminas => 2258,
        Juego::Corazones => 366,
        Juego::Picas => 5270,
        Juego::Mahjong => 1,
        Juego::Ajedrez => 9,
        Juego::Damas => 16,
        Juego::Backgammon => 179,
        Juego::Tintero => 1,
    }
}

/// Las reglas con las que se enseña cada juego de cartas.
pub(crate) fn reglas(juego: Juego) -> Option<Reglas> {
    match juego {
        Juego::Solitario => Some(Reglas::Solitario { robar: 1, puntos: Puntos::Ninguno }),
        // Con dos palos, para ver qué cambia cuando no coinciden.
        Juego::Spider => Some(Reglas::Spider { palos: 2 }),
        Juego::CartaBlanca => Some(Reglas::CartaBlanca),
        _ => None,
    }
}

/// Lo que hay que haber visto para saber jugar.
pub(crate) fn temario(juego: Juego) -> &'static [Idea] {
    match juego {
        Juego::Solitario => {
            &[Idea::As, Idea::Subir, Idea::Sobre, Idea::Tira, Idea::Destapar, Idea::Robar, Idea::Descarte, Idea::Rey]
        }
        Juego::Spider => &[Idea::MismoPalo, Idea::OtroPalo, Idea::Tira, Idea::Destapar, Idea::AVacia, Idea::Repartir],
        Juego::CartaBlanca => {
            &[Idea::Sobre, Idea::Celda, Idea::As, Idea::Subir, Idea::DeCelda, Idea::Tira, Idea::Vaciar, Idea::AVacia]
        }
        Juego::Buscaminas => &[Idea::Primera, Idea::Numeros, Idea::Mina, Idea::Segura, Idea::Alrededor, Idea::Comparar],
        Juego::Corazones => &[Idea::Pase, Idea::PrimeraBaza, Idea::PorDebajo, Idea::Salir, Idea::Soltar],
        Juego::Mahjong => &[Idea::Libres, Idea::Destapar, Idea::Familias, Idea::Seguras],
        Juego::Picas => &[Idea::Apuesta, Idea::Ganar, Idea::Salir, Idea::Fallar, Idea::Pareja],
        Juego::Ajedrez => &[Idea::Centro, Idea::Sacar, Idea::Comer, Idea::Jaque],
        Juego::Damas => &[Idea::Apoyar, Idea::Comer, Idea::Cadena, Idea::Avanzar],
        Juego::Backgammon => &[Idea::Cerrar, Idea::Comer, Idea::Escapar, Idea::Apoyar],
        Juego::Tintero => &[Idea::Raya, Idea::SuColor, Idea::Tiempo],
    }
}

fn pasos(juego: Juego) -> &'static [Paso] {
    const fn paso(titulo: &'static str, texto: &'static str, senal: Senal) -> Paso {
        Paso { titulo, texto, senal }
    }
    const SOLITARIO: [Paso; 4] = [
        paso(
            "Así se juega al Solitario",
            "Hay una baraja repartida en la mesa, y ganas cuando las 52 cartas están arriba, ordenadas por palos. Te lo enseño con una partida de verdad.",
            Senal::Nada,
        ),
        paso(
            "Las cuatro bases",
            "Aquí es donde se gana. Cada palo tiene la suya y se llena en orden: primero el as, luego el 2, el 3… y así hasta el rey.",
            Senal::Bases,
        ),
        paso(
            "Las siete columnas",
            "Aquí es donde se juega. Solo ves la última carta de cada una: las demás están boca abajo y hay que ir destapándolas.",
            Senal::Columnas,
        ),
        paso(
            "El mazo",
            "Las cartas que no se han repartido. Cuando no haya nada que hacer en la mesa, se saca una de aquí.",
            Senal::Mazo,
        ),
    ];
    const SPIDER: [Paso; 4] = [
        paso(
            "Así se juega al Spider",
            "Son dos barajas juntas, 104 cartas. Ganas cuando haces ocho escaleras enteras, del rey al as, cada una de un solo palo.",
            Senal::Nada,
        ),
        paso(
            "Las diez columnas",
            "Aquí se hacen las escaleras. Cada carta va sobre una de un punto más: un 7 sobre un 8, una jota sobre una reina.",
            Senal::Columnas,
        ),
        paso(
            "Las escaleras terminadas",
            "Cuando completas una, del rey al as, sube aquí ella sola. Se gana al llenar los ocho huecos.",
            Senal::Bases,
        ),
        paso(
            "Los repartos",
            "Te quedan cinco. Cada uno pone una carta más encima de cada columna, así que mejor apurar antes lo que haya en la mesa.",
            Senal::Mazo,
        ),
    ];
    const BLANCA: [Paso; 4] = [
        paso(
            "Así se juega a la Carta blanca",
            "Todas las cartas están a la vista desde el principio, así que no hay suerte: se gana pensando. Hay que subirlas todas, ordenadas por palos.",
            Senal::Nada,
        ),
        paso(
            "Las cuatro bases",
            "Aquí acaban todas. Cada palo tiene la suya y se llena en orden: el as, el 2, el 3… hasta el rey.",
            Senal::Bases,
        ),
        paso(
            "Las cuatro casillas libres",
            "Es tu sitio para apartar cartas. En cada una cabe una sola, la que quieras. Son el secreto del juego: intenta no llenarlas.",
            Senal::Celdas,
        ),
        paso(
            "Las ocho columnas",
            "De cada una se coge la última carta. Y aquí se ponen unas sobre otras, de mayor a menor y alternando rojo y negro.",
            Senal::Columnas,
        ),
    ];
    const MINAS: [Paso; 1] = [paso(
        "Así se juega al Buscaminas",
        "Debajo de estas casillas hay diez minas escondidas. Ganas cuando abres todas las que no tienen mina. Si abres una que la tiene, se acabó.",
        Senal::Tablero,
    )];
    const MANO: Paso = paso(
        "Tu mano",
        "Trece cartas para cada uno. En cada baza se echa una, y hay que seguir el palo con el que se empieza siempre que se tenga.",
        Senal::Parte(0),
    );
    const CORAZONES: [Paso; 4] = [
        paso(
            "Así se juega a Corazones",
            "Sois cuatro, y gana quien tenga menos puntos. Así que no se trata de ganar bazas, sino de que se las lleven los demás.",
            Senal::Parte(2),
        ),
        MANO,
        paso(
            "Las bazas",
            "Aquí cae una carta de cada uno. Se lleva las cuatro quien haya puesto la más alta del palo con el que se ha empezado.",
            Senal::Parte(1),
        ),
        paso(
            "Los puntos",
            "Cada corazón que te lleves es un punto, y la reina de picas, trece. Lo demás no cuenta. Aquí verás los tuyos: cuantos menos, mejor.",
            Senal::Parte(3),
        ),
    ];
    const MAHJONG: [Paso; 3] = [
        paso(
            "Así se juega al Mahjong",
            "Hay 144 fichas apiladas. Se quitan de dos en dos, siempre iguales, y se trata de dejar la mesa vacía.",
            Senal::Parte(0),
        ),
        paso(
            "Las que están libres",
            "Solo se coge una ficha si no tiene otra encima y le queda libre un lado, el izquierdo o el derecho. Aquí, las que no se pueden coger se ven más oscuras.",
            Senal::Parte(1),
        ),
        paso(
            "La torre",
            "Las de arriba tapan a las de abajo. Cuanto antes la vayas bajando, más fichas tendrás para elegir.",
            Senal::Parte(2),
        ),
    ];
    const PICAS: [Paso; 4] = [
        paso(
            "Así se juega a Picas",
            "Se juega por parejas: Hugo, que está enfrente, va contigo. Primero se dice cuántas bazas se van a ganar, y luego hay que cumplirlo.",
            Senal::Parte(2),
        ),
        MANO,
        paso(
            "Las bazas",
            "Aquí cae una carta de cada uno, y gana la más alta del palo con el que se ha empezado. Pero si alguien echa una pica, gana la pica.",
            Senal::Parte(1),
        ),
        paso(
            "Los puntos",
            "Si entre Hugo y tú hacéis las bazas que pedisteis, son diez puntos por cada una. Si os quedáis cortos, se restan.",
            Senal::Parte(4),
        ),
    ];
    const AJEDREZ: [Paso; 6] = [
        paso(
            "Así se juega al ajedrez",
            "Dos ejércitos iguales, y mueve una pieza cada uno. Gana quien acorrala al rey del otro: eso es el jaque mate. Las claras, que son las tuyas, empiezan.",
            Senal::Parte(0),
        ),
        paso(
            "El rey",
            "Es la pieza que hay que cuidar, la de la cruz. Va de casilla en casilla, hacia donde quiera, pero nunca a una que esté atacada. Una vez por partida puede enrocar: da dos pasos hacia una torre y ella salta a su lado.",
            Senal::Parte(1),
        ),
        paso(
            "La dama",
            "La más fuerte. Va todo lo lejos que quiera, en línea recta o en diagonal. Si la pierdes, lo notarás.",
            Senal::Parte(2),
        ),
        paso(
            "Las torres y los alfiles",
            "La torre, en la esquina, va en línea recta. El alfil, al lado del rey, va en diagonal. Ninguno de los dos puede saltar.",
            Senal::Parte(3),
        ),
        paso(
            "El caballo",
            "Va en L: dos casillas hacia un lado y una hacia el otro. Es el único que salta por encima de las demás.",
            Senal::Parte(4),
        ),
        paso(
            "Los peones",
            "Avanzan de frente, de una en una, aunque la primera vez pueden ir dos. Pero comen en diagonal.",
            Senal::Parte(5),
        ),
    ];
    const DAMAS: [Paso; 3] = [
        paso(
            "Así se juega a las damas",
            "Solo se usan las casillas claras, así que todo va en diagonal. Gana quien deja al otro sin piezas o sin poder mover.",
            Senal::Parte(0),
        ),
        paso(
            "Tus piezas",
            "Son doce. Avanzan en diagonal, de una en una y siempre hacia delante. Para comer saltan por encima de otra.",
            Senal::Parte(1),
        ),
        paso(
            "La última fila",
            "La que llega ahí se convierte en dama. Y una dama corre por toda la diagonal, hacia delante y hacia atrás.",
            Senal::Parte(2),
        ),
    ];
    const BACKGAMMON: [Paso; 6] = [
        paso(
            "Así se juega al backgammon",
            "Es una carrera con dados. Tus quince fichas son las claras, y gana quien antes las saque todas del tablero.",
            Senal::Parte(0),
        ),
        paso(
            "El camino",
            "Las puntas están numeradas. Tus fichas van siempre del 24 hacia el 1: por arriba hacia la izquierda, y por abajo hacia la derecha. Estas dos son las que más lejos están.",
            Senal::Parte(1),
        ),
        paso(
            "Tu casa",
            "Son tus seis últimas puntas. Cuando estén todas aquí, puedes empezar a sacarlas.",
            Senal::Parte(2),
        ),
        paso(
            "Los dados",
            "Ruedan solos cuando te toca. Cada uno es lo que avanza una ficha: dos fichas distintas o la misma dos veces. Si salen iguales, se juega cuatro veces.",
            Senal::Parte(4),
        ),
        paso(
            "La barra",
            "Si una ficha está sola, el otro se la puede comer. Va aquí, y tiene que volver a entrar por el principio.",
            Senal::Parte(3),
        ),
        paso(
            "La salida",
            "Aquí se van guardando las que sacas. Cuando estén las quince, has ganado.",
            Senal::Parte(5),
        ),
    ];
    const TINTERO: [Paso; 4] = [
        paso(
            "Así se juega al Tintero",
            "Salen bolas de colores que no paran de rodar, y hay que llevar cada una a su hoyo dibujando rayas de tinta. Te lo enseño con una partida de verdad.",
            Senal::Nada,
        ),
        paso(
            "La boca",
            "Por aquí salen las bolas, cada una hacia un lado. Ruedan solas y rebotan en los muros.",
            Senal::Parte(0),
        ),
        paso(
            "Los hoyos",
            "Cada color tiene el suyo. Alrededor el suelo se hunde: la bola que pasa rozando se desvía, y la que entra, cae.",
            Senal::Parte(1),
        ),
        paso(
            "Las que esperan y el tiempo",
            "A la izquierda, las bolas que aún tienen que salir, en orden. A la derecha, lo que queda para meterlas todas.",
            Senal::Parte(2),
        ),
    ];
    match juego {
        Juego::Ajedrez => &AJEDREZ,
        Juego::Damas => &DAMAS,
        Juego::Backgammon => &BACKGAMMON,
        Juego::Tintero => &TINTERO,
        Juego::Solitario => &SOLITARIO,
        Juego::Spider => &SPIDER,
        Juego::CartaBlanca => &BLANCA,
        Juego::Buscaminas => &MINAS,
        Juego::Corazones => &CORAZONES,
        Juego::Picas => &PICAS,
        Juego::Mahjong => &MAHJONG,
    }
}

/// Lo que conviene no olvidar al jugar sin ayuda.
fn despedida(juego: Juego) -> &'static str {
    match juego {
        Juego::Solitario => {
            "Empieza por las columnas con más cartas tapadas, y no vacíes una si no tienes un rey para ella. Si te atascas, pide una pista."
        }
        Juego::Spider => {
            "Junta los palos siempre que puedas y trata de vaciar una columna cuanto antes. Empieza con un solo palo, que es lo más fácil."
        }
        Juego::CartaBlanca => {
            "Antes de mover, mira dónde están los ases y los doses. Y guarda siempre algún hueco libre: sin huecos no hay jugadas."
        }
        Juego::Buscaminas => {
            "Busca siempre un número que ya tenga todas sus minas, o al que no le quepan en otro sitio. Aquí nunca tendrás que adivinar."
        }
        Juego::Corazones => {
            "Pasa las altas, sobre todo de picas, y suelta lo malo en cuanto te falte un palo. Si alguien va a llevárselo todo, quítale al menos un corazón."
        }
        Juego::Mahjong => {
            "Antes de quitar dos, mira dónde están las otras dos iguales: que no se queden una encima de la otra. Y siempre puedes deshacer."
        }
        Juego::Picas => {
            "Antes de pedir, cuenta los ases, los reyes y las picas que te sobren. Y es mejor pedir una de menos que quedarse corto."
        }
        Juego::Ajedrez => {
            "Antes de mover, pregúntate qué quiere hacer el otro. Y con el botón derecho sobre una pieza, tuya o suya, ves qué amenaza."
        }
        Juego::Damas => {
            "Lleva las piezas juntas y guarda las de la última fila todo lo que puedas: así al otro le costará hacer damas."
        }
        Juego::Tintero => {
            "Dibuja la raya cerca de la bola y corta: cuanto más larga, más fácil que la toque otra. Si te agobias, la barra espaciadora lo para todo."
        }
        Juego::Backgammon => {
            "De dos en dos siempre que puedas: una ficha sola es un blanco. Y si vas por detrás, no tengas prisa: espera a comerte una."
        }
    }
}

fn pila(p: &Partida, sitio: Sitio) -> &[Carta] {
    let mesa = p.mesa();
    match sitio {
        Sitio::Descarte => &mesa.descarte,
        Sitio::Base(i) => &mesa.bases[i],
        Sitio::Columna(i) => &mesa.columnas[i].vistas,
        Sitio::Celda(i) => &mesa.celdas[i],
    }
}

/// Las ideas que se pueden contar con esa jugada, de la que más importa a la que menos.
pub(crate) fn ideas(p: &Partida, jugada: Jugada) -> Vec<Idea> {
    let spider = matches!(p.reglas, Reglas::Spider { .. });
    let Jugada::Mover { de, a, cuantas } = jugada else {
        return vec![match (spider, p.mesa().mazo.is_empty()) {
            (true, _) => Idea::Repartir,
            (_, true) => Idea::DarLaVuelta,
            _ => Idea::Robar,
        }];
    };
    let (origen, destino) = (pila(p, de), pila(p, a));
    let carta = origen[origen.len() - cuantas];
    let mut ideas = Vec::new();
    match a {
        Sitio::Base(_) => ideas.push(if carta.valor() == 1 { Idea::As } else { Idea::Subir }),
        Sitio::Celda(_) => ideas.push(Idea::Celda),
        _ => {
            if matches!(de, Sitio::Celda(_)) {
                ideas.push(Idea::DeCelda);
            }
            match destino.last() {
                None if matches!(p.reglas, Reglas::Solitario { .. }) => ideas.push(Idea::Rey),
                None => ideas.push(Idea::AVacia),
                Some(c) if spider => {
                    ideas.push(if c.palo() == carta.palo() { Idea::MismoPalo } else { Idea::OtroPalo })
                }
                Some(_) => ideas.push(Idea::Sobre),
            }
            if cuantas > 1 {
                ideas.push(Idea::Tira);
            }
        }
    }
    if de == Sitio::Descarte {
        ideas.push(Idea::Descarte);
    }
    if let Sitio::Columna(i) = de {
        if origen.len() == cuantas {
            ideas.push(if p.mesa().columnas[i].tapadas.is_empty() { Idea::Vaciar } else { Idea::Destapar });
        }
    }
    if spider {
        let mut luego = p.clone();
        let hechas = |p: &Partida| p.mesa().bases.iter().filter(|b| !b.is_empty()).count();
        luego.jugar(jugada);
        if hechas(&luego) > hechas(p) {
            ideas.insert(0, Idea::Completar);
        }
    }
    ideas
}

/// La explicación de una idea la primera vez que sale.
fn leccion(juego: Juego, idea: Idea, caben: usize) -> String {
    let fijo = match idea {
        Idea::As => "Un as siempre puede subir: con él empieza la base de su palo. Arrástralo hasta arriba, o haz clic en él y va solo.",
        Idea::Subir => "Es la que toca en la base de su palo, así que ya puede subir. Lo que está arriba está ganado.",
        Idea::Sobre => "En las columnas, cada carta va sobre una de un punto más y del otro color: rojo sobre negro, negro sobre rojo.",
        Idea::Tira if juego == Juego::Spider => "Las que van seguidas y son del mismo palo se mueven juntas. Coge la de arriba y las demás van detrás.",
        Idea::Tira if juego == Juego::CartaBlanca => {
            return format!("Una escalera se mueve entera si tienes huecos para ir apartándola. Ahora mismo puedes llevar hasta {caben} de una vez.");
        }
        Idea::Tira => "Una escalera ya hecha se mueve entera: coge la de arriba y las demás van detrás.",
        Idea::Destapar => "Al quitarla queda al aire una carta tapada, y se da la vuelta. Destapar es lo que más ayuda: si puedes elegir, hazlo.",
        Idea::Vaciar if juego == Juego::Solitario => "Con esto la columna se queda vacía. Solo podrá entrar un rey, así que conviene tener uno a mano.",
        Idea::Vaciar => "Con esto la columna se queda vacía, y eso vale mucho: ahí cabe cualquier carta mientras ordenas las demás.",
        Idea::Robar => "En la mesa no queda nada bueno que hacer. Pulsa el mazo, o la barra espaciadora, para sacar otra carta.",
        Idea::DarLaVuelta => "El mazo se ha acabado. Púlsalo otra vez y las cartas que has ido pasando vuelven a empezar.",
        Idea::Descarte => "La última carta que has sacado del mazo se usa como las demás. Y al quitarla queda libre la que había debajo.",
        Idea::Rey => "En una columna vacía solo puede entrar un rey, solo o con toda su escalera. Y encima de él, a empezar otra.",
        Idea::MismoPalo => "Son del mismo palo, así que quedan unidas: desde ahora se mueven juntas. Es lo mejor que puedes hacer.",
        Idea::OtroPalo => "Son de palos distintos. Se puede, pero no quedan unidas: luego habrá que moverlas de una en una.",
        Idea::Repartir => "Ya no hay nada mejor que hacer. Pulsa el mazo y caerá una carta en cada columna. No puede haber ninguna vacía.",
        Idea::Completar => "¡Del rey al as, y todas del mismo palo! La escalera entera se va a su sitio y deja la columna libre.",
        Idea::Celda => "Aparta la carta en una casilla para llegar a lo que tapa. No la dejes ahí mucho tiempo: cada casilla ocupada te quita sitio.",
        Idea::DeCelda => "Ya hay dónde poner la que habías apartado. Así recuperas la casilla.",
        Idea::AVacia => "En una columna vacía cabe cualquier carta. Aprovéchala, porque es el mejor hueco que hay.",
        _ => "",
    };
    fijo.to_owned()
}

/// Cuando ya se ha explicado, basta con recordar por qué se hace.
fn recuerdo(juego: Juego, idea: Idea) -> &'static str {
    match idea {
        Idea::As => "Otro as: arriba, que ahí no estorba.",
        Idea::Subir => "Ya toca en su base: una menos.",
        Idea::Sobre => "Un punto menos y del otro color.",
        Idea::Tira => "La escalera va entera.",
        Idea::Destapar => "Y sale otra carta tapada.",
        Idea::Vaciar if juego == Juego::Solitario => "Queda un hueco para un rey.",
        Idea::Vaciar => "Y queda una columna libre.",
        Idea::Robar => "A ver qué sale.",
        Idea::DarLaVuelta => "El mazo vuelve a empezar.",
        Idea::Descarte => "Sale del montón y deja ver la de debajo.",
        Idea::Rey => "El rey, al hueco.",
        Idea::MismoPalo => "Del mismo palo: quedan unidas.",
        Idea::OtroPalo => "De otro palo, pero ahora viene bien.",
        Idea::Repartir => "No queda nada mejor: otra carta a cada columna.",
        Idea::Completar => "¡Otra escalera entera!",
        Idea::Celda => "Se aparta para llegar a lo que tapa.",
        Idea::DeCelda => "Vuelve a la mesa y deja libre su casilla.",
        Idea::AVacia => "A la columna vacía, que cabe cualquiera.",
        _ => "",
    }
}

fn suave(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

impl Escena {
    /// Si se está con la guía.
    pub fn con_guia(&self) -> bool {
        self.guia.is_some()
    }

    /// La guía está contando algo y la mesa no se toca.
    pub(crate) fn guia_en_pausa(&self) -> bool {
        self.guia.as_ref().is_some_and(|g| matches!(g.espera, Espera::Boton | Espera::Elegir | Espera::Nada))
    }

    /// Lo que pasa al pulsar los botones de la guía.
    pub(crate) fn guiar(&mut self, que: Guiado) {
        if let Guiado::Empieza(juego) = que {
            return self.empezar_guia(juego);
        }
        let Some(g) = &mut self.guia else { return };
        match que {
            Guiado::Empieza(_) => {}
            Guiado::Sigue if g.espera == Espera::Boton => {
                g.paso += 1;
                self.contar();
            }
            Guiado::Atras if g.espera == Espera::Boton && g.paso > 0 => {
                g.paso -= 1;
                self.contar();
            }
            Guiado::Acompana => {
                g.acompana = true;
                self.contar();
            }
            Guiado::Hazla => self.hazla_de_la_guia(),
            Guiado::Sale => self.salir_de_la_guia(),
            _ => {}
        }
    }

    fn empezar_guia(&mut self, juego: Juego) {
        let fondo = self.ajustes.mesa();
        let desde_el_menu = std::mem::take(&mut self.en_inicio);
        self.cerrar();
        self.parar();
        self.guardar();
        self.sin_cargar = false;
        self.ajustes.juego = juego;
        self.guardar_ajustes();
        self.guia = Some(Guia {
            paso: 0,
            vistas: Vec::new(),
            acompana: false,
            titulo: String::new(),
            texto: String::new(),
            senal: Senal::Nada,
            espera: Espera::Boton,
            t: 0.0,
            reparo: None,
            avance: 0.0,
        });
        match reglas(juego) {
            Some(reglas) => {
                let (numero, jugadas) = con_salida(reparto(juego), reglas);
                self.poner_partida(Partida::new(numero, reglas), Some(Salida::Si(jugadas)));
            }
            None if juego == Juego::Buscaminas => {
                self.poner_tablero(Tablero::new(Campo::new(reparto(juego), Nivel::Principiante)));
            }
            None => self.poner_otro(aparte::de_guia(juego, reparto(juego))),
        }
        self.contar();
        self.correr_telon(desde_el_menu, fondo);
    }

    /// Vuelve a lo que hubiera a medias o, si no había nada, reparte una de verdad.
    fn salir_de_la_guia(&mut self) {
        self.guia = None;
        self.cerrar();
        self.sentarse();
    }

    /// Prepara lo siguiente que hay que decir y lo que se espera que haga el jugador.
    fn contar(&mut self) {
        let juego = self.juego();
        let Some(mut g) = self.guia.take() else { return };
        (g.t, g.reparo) = (0.0, None);
        self.pista = None;
        let inicio = pasos(juego);
        if let Some(p) = inicio.get(g.paso) {
            (g.titulo, g.texto, g.senal, g.espera) = (p.titulo.into(), p.texto.into(), p.senal, Espera::Boton);
        } else if self.acabada() {
            (g.senal, g.espera) = (Senal::Nada, Espera::Nada);
            (g.titulo, g.texto) = ("¡Conseguido!".into(), format!("Ya sabes jugar {}.", juego.al()));
        } else if !g.acompana && temario(juego).iter().all(|i| g.vistas.contains(i)) {
            (g.senal, g.espera) = (Senal::Nada, Espera::Elegir);
            (g.titulo, g.texto) = (format!("Ya sabes jugar {}", juego.al()), despedida(juego).into());
        } else if self.minas.is_some() {
            self.contar_el_tablero(&mut g);
        } else if let Some(o) = &mut self.otro {
            g.senal = Senal::Nada;
            (g.titulo, g.texto, g.espera) = match o.leccion(&mut g.vistas) {
                Leccion::Haz(titulo, texto) => (titulo, texto, Espera::Otro),
                Leccion::Mira(titulo, texto) => (titulo, texto, Espera::Mira),
            };
        } else {
            self.contar_la_jugada(&mut g);
        }
        self.guia = Some(g);
    }

    /// Ha cambiado algo en la mesa: si no hay nada que leer antes, se cuenta lo siguiente.
    pub(crate) fn contar_si_mira(&mut self) {
        if self.guia.as_ref().is_some_and(|g| matches!(g.espera, Espera::Otro | Espera::Mira)) {
            self.contar();
        }
    }

    fn contar_la_jugada(&mut self, g: &mut Guia) {
        let Some(Salida::Si(jugadas)) = self.salida().cloned() else { return };
        let Some(&jugada) = jugadas.first() else { return };
        let juego = self.juego();
        let ideas = ideas(&self.partida, jugada);
        g.titulo = match jugada {
            Jugada::Robar if juego == Juego::Solitario => "Saca una carta del mazo".into(),
            _ => self.explicar(&jugadas[..1]),
        };
        g.texto = match ideas.iter().find(|i| !g.vistas.contains(i)) {
            Some(&idea) => {
                g.vistas.push(idea);
                let caben = match jugada {
                    Jugada::Mover { a: Sitio::Columna(a), .. } => self.partida.de_una_vez(a),
                    _ => 1,
                };
                leccion(juego, idea, caben)
            }
            // De las que ya se saben, la que mejor cuenta por qué se hace.
            None => recuerdo(juego, *ideas.last().unwrap_or(&Idea::Sobre)).to_owned(),
        };
        (g.senal, g.espera) = (Senal::Nada, Espera::Jugada(jugada));
        self.pista = Some(Pista { jugada, t: 0.0 });
    }

    fn contar_el_tablero(&mut self, g: &mut Guia) {
        let Some(t) = &mut self.minas else { return };
        let campo = &t.campo;
        let ancho = campo.nivel.medidas().0;
        let Some(d) = campo.deducir() else {
            let medio = campo.len() / 2;
            g.vistas.push(Idea::Primera);
            g.titulo = "Abre la casilla encendida".into();
            g.texto = "Para empezar hay que abrir una cualquiera. Tranquilo, que la primera nunca tiene mina y siempre abre un claro. Haz clic en ella.".into();
            (g.senal, g.espera) = (Senal::Nada, Espera::Abrir(vec![medio]));
            let porque = Porque::Cuenta(None);
            t.ensenar(Deduccion { casillas: vec![medio], minas: false, porque });
            return;
        };
        if !g.vistas.contains(&Idea::Numeros) {
            // Un 1 que no esté en el borde y que toque casillas cerradas, para contar las ocho.
            let abierto = |i: &usize| campo.casilla(*i) == Casilla::Abierta && campo.minas_cerca(*i) > 0;
            let dentro = |i: &usize| campo.vecinas(*i).count() == 8;
            let i = (ancho..campo.len()).filter(abierto).find(dentro);
            let i = i.or_else(|| (0..campo.len()).find(abierto)).expect("un claro tiene números alrededor");
            g.vistas.push(Idea::Numeros);
            let n = campo.minas_cerca(i);
            let minas = if n == 1 { "una de ellas tiene".to_owned() } else { format!("{n} de ellas tienen") };
            g.titulo = "Los números".into();
            g.texto = format!("Este {n} quiere decir que, de las ocho casillas que lo rodean, {minas} mina. Las esquinas también cuentan. Y donde no hay número, no hay ninguna cerca.");
            (g.senal, g.espera) = (Senal::Corro(i), Espera::Boton);
            return t.ensenar(Deduccion { casillas: Vec::new(), minas: false, porque: Porque::Uno(i) });
        }
        let varias = d.casillas.len() > 1;
        let idea = match (d.porque, d.minas) {
            (Porque::Dos(..), _) => Idea::Comparar,
            (Porque::Cuenta(_), _) => Idea::Contar,
            (Porque::Uno(_), true) => Idea::Mina,
            (Porque::Uno(_), false) if g.vistas.contains(&Idea::Segura) => Idea::Alrededor,
            (Porque::Uno(_), false) => Idea::Segura,
        };
        let nueva = !g.vistas.contains(&idea);
        if nueva {
            g.vistas.push(idea);
        }
        let orden = match (d.minas, varias) {
            (true, false) => "Marca la mina: botón derecho en la casilla encendida",
            (true, true) => "Marca las minas: botón derecho en las casillas encendidas",
            (false, false) => "Abre la casilla encendida",
            (false, true) => "Abre las casillas encendidas",
        };
        g.titulo = orden.to_owned();
        let n = |i: usize| campo.minas_cerca(i);
        g.texto = match (idea, d.porque) {
            _ if !nueva => mayuscula(explicar(campo, &d).split(": ").nth(1).unwrap_or_default()) + ".",
            (Idea::Mina, Porque::Uno(i)) if n(i) == 1 => {
                "A este 1 solo le queda esa casilla cerrada, así que su mina tiene que estar ahí. Una bandera te lo recuerda y evita que la abras sin querer.".into()
            }
            (Idea::Mina, Porque::Uno(i)) => format!(
                "Este {0} dice que hay {0} minas, y solo le quedan {0} casillas cerradas: están todas ahí. Las banderas te lo recuerdan y evitan que las abras sin querer.",
                n(i)
            ),
            (Idea::Segura, Porque::Uno(i)) => {
                let suya = if n(i) == 1 { "su mina marcada".to_owned() } else { format!("sus {} minas marcadas", n(i)) };
                format!("Este {} ya tiene {suya}. Lo demás que lo rodea no puede tener ninguna, así que se abre sin miedo.", n(i))
            }
            (Idea::Alrededor, Porque::Uno(i)) => {
                g.titulo = format!("Un truco: haz clic en el propio {}", n(i));
                format!("Como este {} ya tiene todas sus banderas, al pulsarlo se abre de golpe lo que le queda alrededor. Es mucho más rápido.", n(i))
            }
            (Idea::Comparar, Porque::Dos(a, b)) => format!(
                "A veces un número solo no basta. Compara el {} y el {} encendidos: comparten casillas, así que lo que sabes de uno te dice qué pasa con las que solo toca el otro.",
                n(a),
                n(b)
            ),
            _ => "Al final ayuda contar: abajo pone cuántas minas quedan por marcar en todo el tablero.".into(),
        };
        g.senal = Senal::Nada;
        g.espera = if d.minas { Espera::Marcar(d.casillas.clone()) } else { Espera::Abrir(d.casillas.clone()) };
        t.ensenar(d);
    }

    /// Una jugada que intenta el jugador con la guía puesta. Solo vale la que se ha pedido, o una igual de buena.
    pub(crate) fn intentar(&mut self, jugada: Jugada) -> bool {
        let Some(g) = &self.guia else { return self.jugar(jugada) };
        let Espera::Jugada(pedida) = g.espera else {
            self.llamar_la_atencion();
            return false;
        };
        if self.equivale(pedida, jugada) {
            self.jugar(pedida);
            self.contar();
            return true;
        }
        self.reparar("Esa también se puede, pero ahora prueba con la que está encendida.".into());
        false
    }

    /// Un clic en una carta con la guía puesta: si es la que toca, va a donde tiene que ir.
    pub(crate) fn clic_guiado(&mut self, de: Sitio, cartas: &[Carta]) {
        match self.guia.as_ref().map(|g| &g.espera) {
            Some(Espera::Jugada(j @ Jugada::Mover { de: d, .. })) if *d == de => {
                let j = *j;
                // También vale pulsar en cualquier otra de la tira.
                self.intentar(j);
            }
            Some(Espera::Jugada(_)) => {
                self.decir_que_no(cartas);
                self.reparar("No es esa. Fíjate en la que está encendida.".into());
            }
            _ => self.llamar_la_atencion(),
        }
    }

    /// Lo que se ha soltado donde no va: se cuenta por qué.
    pub(crate) fn mal_puesta(&mut self, carta: Carta, sobre: (f32, f32)) {
        if self.guia.is_none() {
            return;
        }
        let medio = (self.m.ancho * self.u / 2.0, self.m.alto * self.u / 2.0);
        let punto = (sobre.0 + medio.0, sobre.1 + medio.1);
        let cerca = |s: &Sitio| {
            let en = self.sitio_libre(*s);
            (punto.0 - en.0 - medio.0).abs() < medio.0 * 1.3 && (punto.1 - en.1 - medio.1).abs() < medio.1 * 1.6
        };
        let solitario = self.juego() == Juego::Solitario;
        let texto = match self.partida.mesa().sitios().find(cerca).map(|s| (s, self.pila(s).last().copied())) {
            Some((Sitio::Base(_), None)) => "Una base vacía solo puede empezar por un as.".to_owned(),
            Some((Sitio::Base(_), Some(c))) if c.valor() < 13 => {
                format!("Ahí ahora toca {}.", Carta::new(c.valor() + 1, c.palo()).nombre())
            }
            Some((Sitio::Columna(_), None)) if solitario => "En una columna vacía solo puede entrar un rey.".to_owned(),
            Some((Sitio::Columna(_), Some(c))) if carta.valor() + 1 != c.valor() => {
                let hace_falta = match c.valor() {
                    1 => "no va ninguna: es la más baja".to_owned(),
                    v => format!("va {}", Carta::new(v - 1, c.palo()).nombre_sin_palo()),
                };
                format!("Sobre {} {hace_falta}, no {}.", c.nombre_sin_palo(), carta.nombre_sin_palo())
            }
            Some((Sitio::Columna(_), Some(c))) if carta.roja() == c.roja() && self.juego() != Juego::Spider => {
                let color = if c.roja() { "rojas" } else { "negras" };
                format!("Los puntos están bien, pero las dos son {color}: hay que alternar.")
            }
            Some((Sitio::Celda(_), Some(_))) => "En cada casilla cabe una sola carta.".to_owned(),
            _ => return,
        };
        self.reparar(texto);
    }

    fn equivale(&self, pedida: Jugada, otra: Jugada) -> bool {
        let (Jugada::Mover { de, a, cuantas }, Jugada::Mover { de: d, a: b, cuantas: n }) = (pedida, otra) else {
            return pedida == otra;
        };
        let vacias = self.pila(a).is_empty() && self.pila(b).is_empty();
        let igual = match (a, b) {
            (Sitio::Base(_), Sitio::Base(_)) => true,
            (Sitio::Celda(_), Sitio::Celda(_)) | (Sitio::Columna(_), Sitio::Columna(_)) => vacias || a == b,
            _ => false,
        };
        (de, cuantas) == (d, n) && igual
    }

    /// Un clic en el tablero con la guía puesta. Devuelve si hay que hacerlo.
    pub(crate) fn casilla_guiada(&mut self, i: usize, marca: bool) -> bool {
        let Some(g) = &self.guia else { return true };
        let Some(t) = &self.minas else { return true };
        let abierta = t.campo.casilla(i) == Casilla::Abierta;
        let texto = match &g.espera {
            Espera::Abrir(v) if abierta => {
                let abre = t.campo.por_abrir(i);
                if !abre.is_empty() && abre.iter().all(|c| v.contains(c)) {
                    return true;
                }
                "Ese número no: prueba con el que está encendido, o con las casillas."
            }
            Espera::Abrir(v) if v.contains(&i) && !marca => return true,
            Espera::Abrir(v) if v.contains(&i) => "Ahí no hay mina: ábrela con el botón izquierdo.",
            Espera::Marcar(v) if v.contains(&i) && marca => return true,
            Espera::Marcar(v) if v.contains(&i) => "¡Cuidado, que ahí está la mina! Márcala con el botón derecho.",
            Espera::Abrir(_) | Espera::Marcar(_) => "Esa no la sabemos todavía. Fíjate en las que están encendidas.",
            _ => {
                self.llamar_la_atencion();
                return false;
            }
        };
        self.reparar(texto.into());
        false
    }

    /// Después de abrir o marcar algo: si queda parte de lo pedido se sigue con ello.
    pub(crate) fn casilla_hecha(&mut self) {
        let Some(t) = &mut self.minas else { return };
        let Some(g) = &mut self.guia else { return };
        let minas = matches!(g.espera, Espera::Marcar(_));
        let (Espera::Abrir(v) | Espera::Marcar(v)) = &mut g.espera else { return };
        v.retain(|&i| t.campo.casilla(i) == Casilla::Cerrada);
        if v.is_empty() {
            self.contar();
        } else {
            g.reparo = None;
            // Las que faltan siguen encendidas.
            t.ensenar(Deduccion { casillas: v.clone(), minas, porque: Porque::Cuenta(None) });
        }
    }

    fn hazla_de_la_guia(&mut self) {
        match self.guia.as_ref().map(|g| g.espera.clone()) {
            Some(Espera::Jugada(j)) => {
                self.intentar(j);
            }
            Some(Espera::Abrir(v)) => {
                if let Some(&i) = v.first() {
                    self.abrir_casilla(i);
                }
            }
            Some(Espera::Marcar(v)) => v.into_iter().for_each(|i| self.marcar(i)),
            Some(Espera::Otro) => {
                self.con_otro(|o, v, efectos| o.hazla(v, efectos));
            }
            Some(Espera::Mira) => self.orden(Orden::Mazo),
            _ => {}
        }
    }

    pub(crate) fn reparar(&mut self, texto: String) {
        if let Some(g) = &mut self.guia {
            g.reparo = Some((texto, 0.0));
            self.suena(Sonido::Fallo, self.raton.0.max(0.0));
        }
    }

    /// Se ha tocado la mesa cuando tocaba leer: la franja se mueve un poco.
    pub(crate) fn llamar_la_atencion(&mut self) {
        if let Some(g) = &mut self.guia {
            g.reparo = Some((String::new(), 0.0));
        }
    }

    pub(crate) fn mover_guia(&mut self, dt: f32) -> bool {
        let juego = self.juego();
        let Some(g) = &mut self.guia else { return false };
        g.t += dt;
        if let Some((texto, t)) = &mut g.reparo {
            *t += dt;
            if *t > if texto.is_empty() { 0.4 } else { REPARO } {
                g.reparo = None;
            }
        }
        let todo = (pasos(juego).len() + temario(juego).len()) as f32;
        let sabidas = temario(juego).iter().filter(|i| g.vistas.contains(i)).count();
        let meta = (g.paso.min(pasos(juego).len()) + sabidas) as f32 / todo;
        g.avance += (meta - g.avance) * (1.0 - (-6.0 * dt).exp());
        g.t < 0.6 || g.reparo.is_some() || (meta - g.avance).abs() > 0.002 || !matches!(g.senal, Senal::Nada)
    }

    /// Las teclas de la guía: Intro, espacio o la flecha para seguir.
    pub(crate) fn teclea_en_guia(&mut self, tecla: Tecla) -> bool {
        let Some(g) = &self.guia else { return false };
        match (tecla, &g.espera) {
            (Tecla::Entrar | Tecla::Derecha, Espera::Boton) => self.guiar(Guiado::Sigue),
            (Tecla::Izquierda, Espera::Boton) => self.guiar(Guiado::Atras),
            _ => return false,
        }
        true
    }

    /// Lo que ocupa la franja de la guía.
    pub(crate) fn franja(&self) -> Caja {
        let k = self.escala;
        let (w, h) = ((820.0 * k).min(self.tam.0 - 20.0 * k), 128.0 * k);
        Caja::new((self.tam.0 - w) / 2.0, self.tam.1 - h - 10.0 * k, w, h)
    }

    /// Lo que se señala, si es algo concreto.
    fn senalado(&self) -> Option<Caja> {
        let g = self.guia.as_ref()?;
        let (w, h) = (self.m.ancho * self.u, self.m.alto * self.u);
        let carta = |(x, y): (f32, f32)| Caja::new(x, y, w, h);
        let une = |a: Caja, b: Caja| {
            let (x, y) = (a.x.min(b.x), a.y.min(b.y));
            Caja::new(x, y, (a.x + a.w).max(b.x + b.w) - x, (a.y + a.h).max(b.y + b.h) - y)
        };
        let mesa = self.partida.mesa();
        let caja = match g.senal {
            Senal::Nada => return None,
            Senal::Parte(n) => return self.otro.as_ref()?.parte(&self.ventana(), n),
            Senal::Mazo => (0..mesa.mazo.len()).map(|i| carta(self.sitio_mazo(i))).reduce(une)?,
            Senal::Bases => (0..mesa.bases.len()).map(|i| carta(self.sitio_hueco(Sitio::Base(i)))).reduce(une)?,
            Senal::Celdas => (0..mesa.celdas.len()).map(|i| carta(self.sitio_hueco(Sitio::Celda(i)))).reduce(une)?,
            Senal::Columnas => {
                let de = mesa.columnas.iter().flat_map(|c| c.tapadas.iter().chain(&c.vistas));
                de.map(|c| carta(self.fichas[c.indice()].a)).reduce(une)?
            }
            Senal::Tablero => {
                let t = self.minas.as_ref()?;
                let r = self.rejilla(t);
                une(r.caja(0), r.caja(t.campo.len() - 1))
            }
            Senal::Corro(i) => {
                let t = self.minas.as_ref()?;
                let r = self.rejilla(t);
                // Justo hasta las casillas, sin morder las de al lado.
                return Some(t.campo.vecinas(i).map(|v| r.caja(v)).fold(r.caja(i), une));
            }
        };
        Some(caja.crece(0.9 * self.u))
    }
}

impl Pluma<'_> {
    pub(crate) fn guia(&mut self) {
        let e = self.e;
        let Some(g) = &e.guia else { return };
        let k = e.escala;
        if let Some(hueco) = e.senalado() {
            // Todo se apaga menos lo que se señala: un marco tan ancho que llega a los bordes.
            let ver = suave(g.t / 0.35);
            let radio = (1.6 * e.u).min(hueco.w * 0.05);
            let marco = e.tam.0 + e.tam.1;
            self.borde(hueco.crece(marco), radio + marco, marco, [0.0, 0.0, 0.02, 0.58 * ver]);
            let late = 0.72 + 0.28 * (g.t * 3.4).cos();
            self.borde(hueco, radio, 2.2 * k, con(ORO, ver * late));
        }
        let mut caja = e.franja();
        let error = g.reparo.as_ref().filter(|r| !r.0.is_empty());
        if let Some((_, t)) = g.reparo.as_ref().filter(|r| r.1 < 0.4) {
            caja.x += (t * 52.0).sin() * (0.4 - t) * 16.0 * k;
        }
        self.cristal(caja, 18.0 * k, 16.0 * k);
        self.zona(caja, Orden::Nada);
        // Lo que se lleva aprendido, en una raya arriba.
        let raya = Caja::new(caja.x + 18.0 * k, caja.y + 9.0 * k, caja.w - 36.0 * k, 3.0 * k);
        self.liso(raya, 1.5 * k, con(BLANCO, 0.12));
        self.liso(Caja { w: (raya.w * g.avance).max(3.0 * k), ..raya }, 1.5 * k, con(ORO, 0.95));
        let foco = (caja.x + 34.0 * k, caja.y + 39.0 * k);
        let disco = Caja::new(foco.0 - 15.0 * k, foco.1 - 15.0 * k, 30.0 * k, 30.0 * k);
        self.liso(disco, 15.0 * k, con(ORO, 0.16));
        self.icono(icono::PISTA, foco, 15.0 * k, con(ORO, 1.0));
        // Los botones, en columna a la derecha: el de seguir, grande.
        let (bw, bh) = (126.0 * k, 34.0 * k);
        let bx = caja.x + caja.w - bw - 16.0 * k;
        let (arriba, abajo) = (caja.y + 26.0 * k, caja.y + caja.h - bh - 16.0 * k);
        let cuerpo = 13.0 * k;
        let (primero, segundo) = match &g.espera {
            Espera::Boton => (Some(("Siguiente", Guiado::Sigue, true)), None),
            Espera::Jugada(_) | Espera::Abrir(_) | Espera::Marcar(_) | Espera::Otro => {
                (Some(("Hazla tú", Guiado::Hazla, false)), None)
            }
            Espera::Mira => (None, None),
            Espera::Elegir => (Some(("Jugar ya", Guiado::Sale, true)), Some(("Sigue conmigo", Guiado::Acompana))),
            Espera::Nada => (Some(("Jugar ya", Guiado::Sale, true)), None),
        };
        if let Some((texto, que, principal)) = primero {
            self.boton(Caja::new(bx, arriba, bw, bh), texto, cuerpo, Orden::Guia(que), principal);
        }
        match segundo {
            Some((texto, que)) => self.boton(Caja::new(bx, abajo, bw, bh), texto, cuerpo, Orden::Guia(que), false),
            None if g.espera == Espera::Boton && g.paso > 0 && g.paso < pasos(e.juego()).len() => {
                let medio = (bw - 8.0 * k) / 2.0;
                self.boton(Caja::new(bx, abajo, medio, bh), "Atrás", cuerpo, Orden::Guia(Guiado::Atras), false);
                let x = bx + medio + 8.0 * k;
                self.boton(Caja::new(x, abajo, medio, bh), "Salir", cuerpo, Orden::Guia(Guiado::Sale), false);
            }
            None if g.espera == Espera::Nada => {}
            None => {
                self.boton(Caja::new(bx, abajo, bw, bh), "Salir de la guía", cuerpo, Orden::Guia(Guiado::Sale), false)
            }
        }
        // Y el texto, entre medias.
        let (x, ancho) = (caja.x + 62.0 * k, bx - caja.x - 62.0 * k - 18.0 * k);
        self.opaca *= suave(g.t / 0.22);
        let titulo = self.encaja(&g.titulo, ancho, 17.0 * k, Peso::Fuerte);
        self.texto(&g.titulo, x, caja.y + 39.0 * k, titulo, Peso::Fuerte, con(MARFIL, 1.0));
        let (texto, color) = match error {
            Some((texto, _)) => (texto, [1.0, 0.72, 0.50, 1.0]),
            None => (&g.texto, con(MARFIL, 0.86)),
        };
        // Si no cabe en tres líneas, la letra baja un poco.
        let cuerpo = [14.5, 13.5, 12.5, 11.5].into_iter().map(|c| c * k);
        let cuerpo = cuerpo.clone().find(|c| self.lineas(texto, ancho, *c, Peso::Medio).len() <= 3).unwrap_or(10.5 * k);
        self.parrafo(texto, x, caja.y + 66.0 * k, ancho, cuerpo, color);
        self.opaca = 1.0;
    }

    /// El cuerpo más grande, hasta ese, con el que el texto cabe en una línea.
    pub(crate) fn encaja(&self, texto: &str, ancho: f32, cuerpo: f32, peso: Peso) -> f32 {
        let ocupa = self.ancho(texto, cuerpo, peso);
        if ocupa > ancho {
            cuerpo * ancho / ocupa
        } else {
            cuerpo
        }
    }
}

impl Guia {
    /// Si ya no hay que enseñar nada más.
    pub fn sabe(&self) -> bool {
        self.espera == Espera::Elegir
    }

    pub fn espera_el_boton(&self) -> bool {
        self.espera == Espera::Boton
    }

    /// Si están jugando los demás.
    pub fn mira(&self) -> bool {
        self.espera == Espera::Mira
    }
}

#[cfg(test)]
impl Guia {
    pub fn vistas(&self) -> &[Idea] {
        &self.vistas
    }

    pub fn textos(&self) -> (&str, &str) {
        (&self.titulo, &self.texto)
    }

    pub fn jugada(&self) -> Option<Jugada> {
        if let Espera::Jugada(j) = self.espera {
            Some(j)
        } else {
            None
        }
    }

    pub fn casillas(&self) -> Option<(Vec<usize>, bool)> {
        match &self.espera {
            Espera::Abrir(v) => Some((v.clone(), false)),
            Espera::Marcar(v) => Some((v.clone(), true)),
            _ => None,
        }
    }

    pub fn reparo(&self) -> &str {
        self.reparo.as_ref().map_or("", |r| &r.0)
    }
}

/// Cuántas jugadas hacen falta para ver todo el temario con ese reparto, y las que llegan a verse.
#[cfg(test)]
#[allow(clippy::type_complexity)]
fn cuanto_tarda(numero: u64, juego: Juego, tope: usize) -> Option<(usize, Vec<(Jugada, Option<Idea>)>)> {
    use nucleo::salida::{buscar, Empeno};
    let reglas = reglas(juego)?;
    let mut p = Partida::new(numero, reglas);
    let Salida::Si(jugadas) = buscar(p.mesa(), reglas, Empeno::Poco, &|| true) else { return None };
    let (mut vistas, mut hechas) = (Vec::new(), Vec::new());
    for j in jugadas.into_iter().take(tope) {
        let nueva = ideas(&p, j).into_iter().find(|i| !vistas.contains(i));
        vistas.extend(nueva);
        hechas.push((j, nueva));
        p.jugar(j);
        if temario(juego).iter().all(|i| vistas.contains(i)) {
            return Some((hechas.len(), hechas));
        }
    }
    None
}

/// Lo mismo con el Buscaminas: cuántas deducciones hacen falta para tener que comparar dos números.
#[cfg(test)]
fn cuanto_tarda_el_tablero(numero: u64) -> Option<Vec<(Porque, bool, usize)>> {
    let mut campo = Campo::abierto_en(numero, Nivel::Principiante, 40).0;
    let mut hechas = Vec::new();
    while let Some(d) = campo.deducir() {
        hechas.push((d.porque, d.minas, d.casillas.len()));
        for i in d.casillas {
            if d.minas {
                campo.marcar(i, false);
            } else {
                campo.abrir(i);
            }
        }
        if matches!(d.porque, Porque::Dos(..)) {
            let seguras = hechas.iter().filter(|h| matches!(h.0, Porque::Uno(_)) && !h.1).count();
            return (seguras >= 2 && !campo.ganado()).then_some(hechas);
        }
    }
    None
}

/// Los de tablero: qué números enseñan antes todo el temario.
#[test]
#[ignore = "solo sirve para elegir las partidas"]
fn el_ajedrez_de_la_guia() {
    ensayar(Juego::Ajedrez, 200, 14);
}

#[test]
#[ignore = "solo sirve para elegir las partidas"]
fn las_damas_de_la_guia() {
    ensayar(Juego::Damas, 400, 18);
}

#[test]
#[ignore = "solo sirve para elegir las partidas"]
fn el_backgammon_de_la_guia() {
    ensayar(Juego::Backgammon, 1500, 7);
}

#[cfg(test)]
fn ensayar(juego: Juego, cuantos: u64, tope: usize) {
    use crate::mesa_backgammon::MesaDeBackgammon;
    use crate::tableros::MesaDeCuadros;
    {
        let fin = std::time::Instant::now() + std::time::Duration::from_secs(40);
        let mut mejores = Vec::new();
        for n in (1..=cuantos).take_while(|_| std::time::Instant::now() < fin) {
            let ideas = match juego {
                Juego::Ajedrez => MesaDeCuadros::guia_de_ajedrez(n).ensayo_de_guia(tope),
                Juego::Damas => MesaDeCuadros::guia_de_damas(n).ensayo_de_guia(tope),
                _ => MesaDeBackgammon::ensayo_de_guia(n, tope),
            };
            let todas: Vec<usize> = temario(juego).iter().filter_map(|i| ideas.iter().position(|v| v == i)).collect();
            mejores.push((temario(juego).len() - todas.len(), todas.into_iter().max().unwrap_or(0) + 1, n, ideas));
        }
        mejores.sort_by_key(|m| (m.0, m.1, m.2));
        for (faltan, en, n, ideas) in mejores.iter().take(5) {
            println!("{juego:?} {n} (de {}): faltan {faltan}, en {en}: {ideas:?}", mejores.len());
        }
    }
}

/// Los de bazas: en cuántas jugadas se ve todo el temario, si además se acaba ganando.
#[test]
#[ignore = "solo sirve para elegir los repartos"]
fn las_manos_de_la_guia() {
    use crate::bazas::MesaDeBazas;
    std::thread::scope(|s| {
        for (juego, hilo) in [Juego::Corazones, Juego::Picas].into_iter().flat_map(|j| (0..4).map(move |h| (j, h))) {
            s.spawn(move || {
                let fin = std::time::Instant::now() + std::time::Duration::from_secs(25);
                let mut mejores = Vec::new();
                let mut n = 1 + hilo;
                while std::time::Instant::now() < fin {
                    let (hechas, gana) = MesaDeBazas::ensayo_de_guia(juego, n);
                    let ideas: Vec<_> = hechas.iter().map(|h| MesaDeBazas::idea_de(h.1)).collect();
                    let todas =
                        temario(juego).iter().map(|i| ideas.iter().position(|v| v == i)).collect::<Option<Vec<_>>>();
                    if let (Some(todas), true) = (todas, gana) {
                        mejores.push((todas.into_iter().max().unwrap_or(0) + 1, n, hechas));
                    }
                    n += 4;
                }
                mejores.sort_by_key(|m| (m.0, m.1));
                for (cuantas, n, hechas) in mejores.iter().take(3) {
                    println!("{juego:?} {n} (de {}), en {cuantas}: {:?}", mejores.len(), &hechas[..*cuantas]);
                }
            });
        }
    });
}

/// Para elegirlos: `cargo test -p sobremesa --lib los_repartos_de_la_guia -- --ignored --nocapture`.
#[test]
#[ignore = "solo sirve para elegir los repartos"]
fn los_repartos_de_la_guia() {
    use std::time::{Duration, Instant};
    let mut tableros: Vec<_> = (1..3000).filter_map(|n| Some((cuanto_tarda_el_tablero(n)?, n))).collect();
    tableros.sort_by_key(|(hechas, _)| hechas.len());
    for (hechas, n) in tableros.iter().take(12) {
        println!("Buscaminas {n}: {hechas:?}");
    }
    std::thread::scope(|s| {
        for (juego, tope) in [(Juego::Solitario, 30), (Juego::Spider, 30), (Juego::CartaBlanca, 30)] {
            for hilo in 0..2 {
                s.spawn(move || {
                    let fin = Instant::now() + Duration::from_secs(20);
                    let mut mejores: Vec<(usize, u64)> = Vec::new();
                    let mut n = 1 + hilo;
                    while Instant::now() < fin {
                        if let Some((cuantas, _)) = cuanto_tarda(n, juego, tope) {
                            mejores.push((cuantas, n));
                        }
                        n += 2;
                    }
                    mejores.sort_unstable();
                    println!("{juego:?}: miradas hasta {}, mejores {:?}", n / 2, &mejores[..mejores.len().min(12)]);
                    for (_, n) in mejores.iter().take(2) {
                        let (_, hechas) = cuanto_tarda(*n, juego, tope).unwrap();
                        let ideas: Vec<_> = hechas.iter().map(|h| h.1).collect();
                        println!("   {juego:?} {n}: {ideas:?}");
                    }
                });
            }
        }
    });
}
