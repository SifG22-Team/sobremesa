//! La barra de arriba la pinta el juego, pero la ventana la sigue llevando el sistema: aquí se dice qué parte sirve
//! para moverla, cuál para cambiarla de tamaño y dónde están sus tres botones. Así se acopla a los lados como todas.
//! Windows lo pregunta él mismo; en macOS y Linux lo mira la ventana cada vez que se pulsa.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Boton {
    Minimizar,
    Maximizar,
    Cerrar,
}

/// Cómo está repartida la barra, en puntos de pantalla.
#[derive(Clone, Copy, Default, Debug)]
pub struct Zonas {
    pub alto: f32,
    /// Dónde acaban los menús.
    pub desde: f32,
    /// Hasta dónde llega lo que mueve la ventana.
    pub hasta: f32,
    /// Los tres botones los pinta el juego.
    pub propios: bool,
    /// Ancho de cada botón.
    pub boton: f32,
    pub borde: f32,
    /// La barra no mueve la ventana ahora mismo.
    pub libre: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Toca {
    Juego,
    Barra,
    Boton(Boton),
    /// Qué lado se estira: -1 izquierda o arriba, 1 derecha o abajo.
    Borde(i8, i8),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Gesto {
    Sobre(Option<Boton>),
    Pulsa(Boton),
}

impl Zonas {
    /// Qué hay en ese punto de la ventana. Solo se estira si está `suelta`: ni maximizada ni a pantalla completa.
    pub fn toca(&self, p: (f32, f32), tam: (f32, f32), suelta: bool) -> Toca {
        if suelta {
            let lado = |v: f32, total: f32, b: f32| {
                if v < b {
                    -1
                } else if v >= total - b {
                    1
                } else {
                    0
                }
            };
            let (x, y) = (lado(p.0, tam.0, self.borde), lado(p.1, tam.1, self.borde));
            // Las esquinas se cogen desde algo más lejos.
            let ancha = self.borde * 3.0;
            match (x, y) {
                (0, 0) => {}
                (0, y) => return Toca::Borde(lado(p.0, tam.0, ancha), y),
                (x, 0) => return Toca::Borde(x, lado(p.1, tam.1, ancha)),
                (x, y) => return Toca::Borde(x, y),
            }
        }
        if p.1 >= self.alto {
            return Toca::Juego;
        }
        match ((tam.0 - p.0) / self.boton) as i32 {
            0 if self.propios => Toca::Boton(Boton::Cerrar),
            1 if self.propios => Toca::Boton(Boton::Maximizar),
            2 if self.propios => Toca::Boton(Boton::Minimizar),
            _ if self.libre || !(self.desde..self.hasta).contains(&p.0) => Toca::Juego,
            _ => Toca::Barra,
        }
    }
}

#[cfg(windows)]
pub use de_windows::Enganche;

#[cfg(windows)]
mod de_windows {
    use super::{Boton, Gesto, Toca, Zonas};
    use std::cell::Cell;
    use std::rc::Rc;
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
    use windows_sys::Win32::Graphics::Gdi::ScreenToClient;
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::Controls::WM_MOUSELEAVE;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{TrackMouseEvent, TME_LEAVE, TME_NONCLIENT, TRACKMOUSEEVENT};
    use windows_sys::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    const NUESTRO: usize = 0x5159;

    struct Marco {
        zonas: Cell<Zonas>,
        entera: Cell<bool>,
        sobre: Cell<Option<Boton>>,
        pulsado: Cell<Option<Boton>>,
        avisar: Box<dyn Fn(Gesto)>,
    }

    /// Pone el icono del archivo en la clase de la ventana. Al de la propia ventana se llega preguntándole, y si el
    /// juego está ocupado pintando, la barra de tareas se cansa de esperar y enseña uno cualquiera.
    unsafe fn icono_de_la_clase(hwnd: HWND) {
        let medidas = [(GCLP_HICON, SM_CXICON, SM_CYICON), (GCLP_HICONSM, SM_CXSMICON, SM_CYSMICON)];
        for (cual, ancho, alto) in medidas {
            let (ancho, alto) = (GetSystemMetrics(ancho), GetSystemMetrics(alto));
            // El 1 es el número que le da `build.rs`.
            let icono = LoadImageW(GetModuleHandleW(std::ptr::null()), 1 as _, IMAGE_ICON, ancho, alto, LR_SHARED);
            if !icono.is_null() {
                SetClassLongPtrW(hwnd, cual, icono as _);
            }
        }
    }

    /// Escucha a la ventana antes que nadie para contestar a lo de la barra.
    pub struct Enganche {
        hwnd: HWND,
        marco: Rc<Marco>,
    }

    impl Enganche {
        /// `hwnd` tiene que ser una ventana viva de este mismo hilo.
        pub fn poner(hwnd: isize, avisar: impl Fn(Gesto) + 'static) -> Option<Self> {
            let hwnd = hwnd as HWND;
            let marco = Rc::new(Marco {
                zonas: Cell::default(),
                entera: Cell::new(false),
                sobre: Cell::new(None),
                pulsado: Cell::new(None),
                avisar: Box::new(avisar),
            });
            let suyo = Rc::into_raw(marco.clone());
            // SAFETY: la ventana es de este hilo y `suyo` vive hasta que ella se destruye (WM_NCDESTROY).
            let puesto = unsafe { SetWindowSubclass(hwnd, Some(atender), NUESTRO, suyo as usize) } != 0;
            if !puesto {
                // SAFETY: nadie se ha quedado con el puntero.
                drop(unsafe { Rc::from_raw(suyo) });
                return None;
            }
            // SAFETY: la ventana es nuestra y los iconos compartidos los guarda Windows.
            unsafe { icono_de_la_clase(hwnd) };
            Some(Enganche { hwnd, marco })
        }

        /// Si la barra de tareas puede leer el icono sin preguntarle al juego.
        pub fn con_icono(&self) -> bool {
            // SAFETY: la ventana sigue viva.
            unsafe { GetClassLongPtrW(self.hwnd, GCLP_HICON) != 0 && GetClassLongPtrW(self.hwnd, GCLP_HICONSM) != 0 }
        }

        pub fn actualizar(&self, zonas: Zonas, entera: bool) {
            self.marco.zonas.set(zonas);
            self.marco.entera.set(entera);
        }

        /// Lo que contesta la ventana de verdad por un punto suyo, para comprobarlo.
        pub fn contesta(&self, x: i32, y: i32) -> u32 {
            let mut p = POINT { x, y };
            // SAFETY: la ventana sigue viva y el punto es nuestro.
            unsafe {
                windows_sys::Win32::Graphics::Gdi::ClientToScreen(self.hwnd, &mut p);
                let junto = (p.x as u16 as u32 | (p.y as u16 as u32) << 16) as i32 as LPARAM;
                SendMessageW(self.hwnd, WM_NCHITTEST, 0, junto) as u32
            }
        }
    }

    fn codigo(toca: Toca) -> u32 {
        match toca {
            Toca::Juego => HTCLIENT,
            Toca::Barra => HTCAPTION,
            Toca::Boton(Boton::Minimizar) => HTMINBUTTON,
            Toca::Boton(Boton::Maximizar) => HTMAXBUTTON,
            Toca::Boton(Boton::Cerrar) => HTCLOSE,
            Toca::Borde(-1, -1) => HTTOPLEFT,
            Toca::Borde(1, -1) => HTTOPRIGHT,
            Toca::Borde(-1, 1) => HTBOTTOMLEFT,
            Toca::Borde(1, 1) => HTBOTTOMRIGHT,
            Toca::Borde(-1, _) => HTLEFT,
            Toca::Borde(1, _) => HTRIGHT,
            Toca::Borde(_, -1) => HTTOP,
            Toca::Borde(..) => HTBOTTOM,
        }
    }

    fn boton(codigo: WPARAM) -> Option<Boton> {
        match codigo as u32 {
            HTMINBUTTON => Some(Boton::Minimizar),
            HTMAXBUTTON => Some(Boton::Maximizar),
            HTCLOSE => Some(Boton::Cerrar),
            _ => None,
        }
    }

    unsafe extern "system" fn atender(
        hwnd: HWND,
        mensaje: u32,
        w: WPARAM,
        l: LPARAM,
        _: usize,
        suyo: usize,
    ) -> LRESULT {
        // SAFETY: es el puntero que dejó `poner`, vivo hasta WM_NCDESTROY.
        let marco = unsafe { &*(suyo as *const Marco) };
        let sobre = |b: Option<Boton>| {
            if marco.sobre.replace(b) != b {
                (marco.avisar)(Gesto::Sobre(b));
            }
        };
        match mensaje {
            WM_NCHITTEST if marco.entera.get() => return HTCLIENT as LRESULT,
            WM_NCHITTEST => {
                let mut p = POINT { x: l as i16 as i32, y: (l >> 16) as i16 as i32 };
                let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
                // SAFETY: la ventana que nos llama está viva y los destinos son nuestros.
                let suelta = unsafe {
                    ScreenToClient(hwnd, &mut p);
                    GetClientRect(hwnd, &mut r);
                    IsZoomed(hwnd) == 0
                };
                let tam = (r.right as f32, r.bottom as f32);
                return codigo(marco.zonas.get().toca((p.x as f32, p.y as f32), tam, suelta)) as LRESULT;
            }
            WM_NCMOUSEMOVE => {
                sobre(boton(w));
                let mut pedido = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE | TME_NONCLIENT,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                // SAFETY: la estructura está completa y la ventana viva.
                unsafe { TrackMouseEvent(&mut pedido) };
            }
            WM_NCMOUSELEAVE | WM_MOUSELEAVE | WM_MOUSEMOVE => sobre(None),
            WM_NCLBUTTONDOWN | WM_NCLBUTTONDBLCLK => {
                marco.pulsado.set(boton(w));
                if boton(w).is_some() {
                    return 0;
                }
            }
            WM_NCLBUTTONUP => {
                let pulsado = marco.pulsado.take();
                if let Some(b) = boton(w) {
                    if pulsado == Some(b) {
                        (marco.avisar)(Gesto::Pulsa(b));
                    }
                    return 0;
                }
            }
            WM_NCDESTROY => {
                // SAFETY: es el último mensaje de la ventana: aquí se suelta lo que `poner` dejó guardado.
                unsafe {
                    RemoveWindowSubclass(hwnd, Some(atender), NUESTRO);
                    let fin = DefSubclassProc(hwnd, mensaje, w, l);
                    drop(Rc::from_raw(suyo as *const Marco));
                    return fin;
                }
            }
            _ => {}
        }
        // SAFETY: se pasa tal cual a quien iba detrás.
        unsafe { DefSubclassProc(hwnd, mensaje, w, l) }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn cada_punto_de_la_barra_hace_lo_suyo() {
        let z = Zonas { alto: 40.0, desde: 300.0, hasta: 800.0, propios: true, boton: 46.0, borde: 5.0, libre: false };
        let en = |x: f32, y: f32| z.toca((x, y), (1000.0, 700.0), true);
        assert_eq!(en(100.0, 20.0), Toca::Juego, "los menús");
        assert_eq!(en(500.0, 20.0), Toca::Barra);
        assert_eq!(en(820.0, 20.0), Toca::Juego, "lo que hay junto a los botones");
        assert_eq!(en(980.0, 20.0), Toca::Boton(Boton::Cerrar));
        assert_eq!(en(930.0, 20.0), Toca::Boton(Boton::Maximizar));
        assert_eq!(en(880.0, 20.0), Toca::Boton(Boton::Minimizar));
        assert_eq!(en(500.0, 300.0), Toca::Juego);
        assert_eq!((en(500.0, 2.0), en(2.0, 300.0)), (Toca::Borde(0, -1), Toca::Borde(-1, 0)));
        assert_eq!((en(998.0, 690.0), en(12.0, 699.0)), (Toca::Borde(1, 1), Toca::Borde(-1, 1)));
        // En el Mac los botones son los del sistema.
        let mac = Zonas { propios: false, hasta: 1000.0, ..z };
        assert_eq!(mac.toca((980.0, 20.0), (1000.0, 700.0), false), Toca::Barra);
        // Maximizada no se estira, y la esquina de arriba cierra.
        assert_eq!(z.toca((999.0, 0.0), (1000.0, 700.0), false), Toca::Boton(Boton::Cerrar));
        assert_eq!(Zonas { libre: true, ..z }.toca((500.0, 20.0), (1000.0, 700.0), true), Toca::Juego);
    }
}
