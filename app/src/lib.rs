//! Todo lo del juego menos la ventana, para poder dibujarlo también sin abrir ninguna.

pub const NOMBRE: &str = "Sobremesa";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub mod ajustes;
pub mod arte;
pub mod cuadro;
pub mod escena;
mod fiesta;
pub mod interfaz;
pub mod juego;
pub mod marcas;
pub mod marco;
pub mod memoria;
pub mod nueva;
pub mod pintor;
mod pistas;
pub mod sonido;
pub mod unica;
pub mod vigia;
