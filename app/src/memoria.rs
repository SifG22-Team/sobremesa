//! La carpeta del usuario donde se guardan los ajustes, las marcas y la partida a medias.

use crate::NOMBRE;
use std::path::{Path, PathBuf};

/// Sin carpeta no se lee ni se guarda nada: así las pruebas no tocan lo del usuario.
#[derive(Clone, Default)]
pub struct Carpeta(Option<PathBuf>);

impl Carpeta {
    pub fn del_usuario() -> Self {
        let de = |nombre| std::env::var_os(nombre).filter(|v| !v.is_empty()).map(PathBuf::from);
        Carpeta(if cfg!(windows) {
            de("APPDATA").map(|c| c.join(NOMBRE))
        } else if cfg!(target_os = "macos") {
            de("HOME").map(|c| c.join("Library/Application Support").join(NOMBRE))
        } else {
            let ajustes = de("XDG_CONFIG_HOME").or_else(|| de("HOME").map(|c| c.join(".config")));
            ajustes.map(|c| c.join(NOMBRE.to_lowercase()))
        })
    }

    pub fn ruta(&self) -> Option<&Path> {
        self.0.as_deref()
    }

    pub fn en(carpeta: PathBuf) -> Self {
        Carpeta(Some(carpeta))
    }

    pub fn leer(&self, nombre: &str) -> String {
        // Si alguien lo ha retocado con otro programa, que una letra rara no haga perderlo todo.
        let bytes = self.0.as_ref().and_then(|c| std::fs::read(c.join(nombre)).ok()).unwrap_or_default();
        String::from_utf8_lossy(&bytes).trim_start_matches('\u{feff}').to_owned()
    }

    /// Se escribe aparte y se cambia de golpe, para que un apagón no deje el archivo a medias.
    /// Si no se puede guardar, se juega igual.
    pub fn escribir(&self, nombre: &str, texto: &str) {
        let Some(carpeta) = &self.0 else { return };
        let _ = std::fs::create_dir_all(carpeta);
        let nuevo = carpeta.join(format!("{nombre}.nuevo"));
        if std::fs::write(&nuevo, texto).is_ok() {
            let _ = std::fs::rename(&nuevo, carpeta.join(nombre));
        }
    }

    pub fn borrar(&self, nombre: &str) {
        if let Some(carpeta) = &self.0 {
            let _ = std::fs::remove_file(carpeta.join(nombre));
        }
    }
}

/// Los archivos son líneas «clave = valor».
pub fn claves(texto: &str) -> impl Iterator<Item = (&str, &str)> {
    texto.lines().filter_map(|l| l.split_once('=')).map(|(clave, valor)| (clave.trim(), valor.trim()))
}
