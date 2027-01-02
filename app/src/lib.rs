//! Todo lo del juego menos la ventana, para poder dibujarlo también sin abrir ninguna.

pub const NOMBRE: &str = "Sobremesa";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub mod ajustes;
mod aparte;
pub mod arte;
mod bazas;
pub mod cuadro;
pub mod escena;
mod fiesta;
pub mod guia;
mod inicio;
pub mod interfaz;
pub mod juego;
mod mahjong;
mod mallas;
pub mod marcas;
pub mod marco;
pub mod memoria;
mod mesa_backgammon;
mod mesa_tintero;
mod minas;
pub mod mundo3;
pub mod nueva;
pub mod pintor;
mod pintor3;
mod pistas;
pub mod sonido;
mod tableros;
pub mod unica;
pub mod vigia;
