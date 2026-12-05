//! Linux (X11, y compris XWayland) : le tampon BGRA prémultiplié est envoyé tel quel
//! (PutImage) dans une fenêtre à visuel 32 bits ; le compositeur du bureau fait la
//! transparence. La forme d'entrée de la fenêtre (extension SHAPE) suit les pixels
//! visibles : les clics passent à travers le vide, et la forme visible aussi, pour ne
//! jamais afficher de carré noir même sans compositeur.

use super::soft::{self, Canvas, Key};
use super::Pose;
use crate::skin::Placed;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use shiibi_core::Rect;
use std::cell::RefCell;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::OnceLock;
use winit::event_loop::{ActiveEventLoop, EventLoopBuilder};
use winit::window::Window;
use x11rb::connection::{Connection, RequestConnection};
use x11rb::wrapper::ConnectionExt as _;
use x11rb::protocol::shape::{self, ConnectionExt as _, SK};
use x11rb::protocol::xproto::{
    AtomEnum, ClipOrdering, ConfigureWindowAux, ConnectionExt as _, CreateGCAux, Gcontext, ImageFormat, PropMode,
    Rectangle, StackMode,
};
use x11rb::rust_connection::RustConnection;

static SCALE_BITS: AtomicU64 = AtomicU64::new(0);

fn scale() -> f64 {
    let s = f64::from_bits(SCALE_BITS.load(Ordering::Relaxed));
    if s > 0.0 {
        s
    } else {
        1.0
    }
}

/// Connexion X11 de l'application (distincte de celle de winit), ouverte au premier besoin.
fn conn() -> Option<&'static (RustConnection, usize)> {
    static C: OnceLock<Option<(RustConnection, usize)>> = OnceLock::new();
    C.get_or_init(|| RustConnection::connect(None).ok()).as_ref()
}

/// Les positions globales et le placement des fenêtres n'existent qu'en X11 :
/// sous Wayland, on passe par XWayland.
pub fn configure_event_loop<T: 'static>(b: &mut EventLoopBuilder<T>) {
    use winit::platform::x11::EventLoopBuilderExtX11;
    b.with_x11();
}

fn xid_of(window: &Window) -> Option<u32> {
    match window.window_handle().ok()?.as_raw() {
        RawWindowHandle::Xlib(h) => Some(h.window as u32),
        RawWindowHandle::Xcb(h) => Some(h.window.get()),
        _ => None,
    }
}

fn atom(c: &RustConnection, name: &str) -> Option<u32> {
    Some(c.intern_atom(false, name.as_bytes()).ok()?.reply().ok()?.atom)
}

struct Surface {
    win: u32,
    gc: Gcontext,
    depth: u8,
    canvas: Canvas,
    shown: Option<Key>,
    scale: f64,
}

impl Surface {
    fn new(window: &Window, taskbar: bool) -> Option<Self> {
        let (c, _) = conn()?;
        let win = xid_of(window)?;
        let geo = c.get_geometry(win).ok()?.reply().ok()?;
        let gc = c.generate_id().ok()?;
        c.create_gc(gc, win, &CreateGCAux::new()).ok()?;
        if !taskbar {
            // ni barre des tâches ni sélecteur de bureaux (avant l'affichage de la fenêtre)
            if let (Some(state), Some(a), Some(b)) =
                (atom(c, "_NET_WM_STATE"), atom(c, "_NET_WM_STATE_SKIP_TASKBAR"), atom(c, "_NET_WM_STATE_SKIP_PAGER"))
            {
                let _ = c.change_property32(PropMode::APPEND, win, state, AtomEnum::ATOM, &[a, b]);
            }
        }
        let _ = c.flush();
        let scale = window.scale_factor();
        Some(Self { win, gc, depth: geo.depth, canvas: Canvas::new(1, 1), shown: None, scale })
    }

    fn present(&mut self, key: Key, draw: impl FnOnce(&mut Canvas, f64)) {
        let Some((c, _)) = conn() else { return };
        let Ok(Ok(geo)) = c.get_geometry(self.win).map(|r| r.reply()) else { return };
        let (w, h) = (geo.width.max(1) as u32, geo.height.max(1) as u32);
        if (w, h) == (self.canvas.w, self.canvas.h) && self.shown.as_ref() == Some(&key) {
            return;
        }
        self.canvas.resize(w, h);
        draw(&mut self.canvas, self.scale);
        self.upload(c);
        self.shown = Some(key);
    }

    fn upload(&self, c: &RustConnection) {
        let (w, h) = (self.canvas.w as u16, self.canvas.h as u16);
        // la forme suit les pixels visibles : entrée toujours, affichage sans compositeur
        let runs: Vec<Rectangle> = self
            .canvas
            .opaque_runs(0)
            .into_iter()
            .map(|(x, y, width, height)| Rectangle { x, y, width, height })
            .collect();
        // forme visible aussi : sans compositeur (ou visuel 24 bits), pas de carré noir ;
        // avec compositeur, les bords semi-transparents restent fondus dans la forme
        let _ = c.shape_rectangles(shape::SO::SET, SK::INPUT, ClipOrdering::UNSORTED, self.win, 0, 0, &runs);
        let _ = c.shape_rectangles(shape::SO::SET, SK::BOUNDING, ClipOrdering::UNSORTED, self.win, 0, 0, &runs);
        // par bandes pour rester sous la taille maximale d'une requête
        let max = (c.maximum_request_bytes().saturating_sub(64)).max(4 * w as usize);
        let rows = (max / (4 * w as usize)).max(1) as u16;
        let mut y = 0u16;
        while y < h {
            let n = rows.min(h - y);
            let a = y as usize * w as usize * 4;
            let b = a + n as usize * w as usize * 4;
            let _ = c.put_image(ImageFormat::Z_PIXMAP, self.win, self.gc, w, n, 0, y as i16, 0, self.depth, &self.canvas.bgra[a..b]);
            y += n;
        }
        let _ = c.flush();
    }
}

pub struct Presenter {
    window_size: f64,
    surface: RefCell<Surface>,
}

impl Presenter {
    pub fn new(window: &Window) -> Option<Self> {
        SCALE_BITS.store(window.scale_factor().to_bits(), Ordering::Relaxed);
        let size = window.inner_size().to_logical::<f64>(window.scale_factor());
        let surface = Surface::new(window, false);
        if surface.is_none() {
            eprintln!("shiibi : affichage X11 indisponible (session Wayland sans XWayland ?)");
        }
        Some(Self { window_size: size.width, surface: RefCell::new(surface?) })
    }

    pub fn present(&self, items: &[Option<Placed>; 3], mirrored: bool, pose: Pose) {
        let key = soft::body_key(items, mirrored, pose);
        let width = self.window_size;
        self.surface
            .borrow_mut()
            .present(key, |c, sf| soft::compose_body(c, items, mirrored, pose, width, sf));
    }
}

pub struct Scene {
    surface: RefCell<Surface>,
}

impl Scene {
    pub fn new(window: &Window) -> Option<Self> {
        Some(Self { surface: RefCell::new(Surface::new(window, false)?) })
    }

    pub fn present(&self, items: &[(Placed, bool)]) {
        let key = soft::scene_key(items);
        self.surface.borrow_mut().present(key, |c, sf| soft::compose_scene(c, items, sf));
    }
}

pub fn raise(window: &Window) {
    let (Some((c, _)), Some(win)) = (conn(), xid_of(window)) else { return };
    let _ = c.configure_window(win, &ConfigureWindowAux::new().stack_mode(StackMode::ABOVE));
    let _ = c.flush();
}

/// Écrans connus de winit, réduits à la zone de travail du bureau (_NET_WORKAREA) si
/// le gestionnaire de fenêtres la publie.
pub fn work_areas(event_loop: &ActiveEventLoop) -> Vec<Rect> {
    let screens = super::monitor_areas(event_loop);
    let Some(work) = net_workarea() else { return screens };
    screens
        .into_iter()
        .map(|m| {
            let x0 = m.x.max(work.x);
            let y0 = m.y.max(work.y);
            let x1 = (m.x + m.w).min(work.x + work.w);
            let y1 = (m.y + m.h).min(work.y + work.h);
            if x1 - x0 > 100.0 && y1 - y0 > 100.0 {
                Rect::new(x0, y0, x1 - x0, y1 - y0)
            } else {
                m
            }
        })
        .collect()
}

fn net_workarea() -> Option<Rect> {
    let (c, screen) = conn()?;
    let root = c.setup().roots.get(*screen)?.root;
    let a = atom(c, "_NET_WORKAREA")?;
    let r = c.get_property(false, root, a, AtomEnum::CARDINAL, 0, 4).ok()?.reply().ok()?;
    let v: Vec<u32> = r.value32()?.collect();
    let s = scale();
    (v.len() >= 4).then(|| Rect::new(v[0] as f64 / s, v[1] as f64 / s, v[2] as f64 / s, v[3] as f64 / s))
}

pub fn cursor_position() -> Option<(f64, f64)> {
    let (c, screen) = conn()?;
    let root = c.setup().roots.get(*screen)?.root;
    let p = c.query_pointer(root).ok()?.reply().ok()?;
    let s = scale();
    Some((p.root_x as f64 / s, p.root_y as f64 / s))
}
