//! Windows : fenêtre « layered » mise à jour par UpdateLayeredWindow avec un tampon
//! BGRA à alpha prémultiplié. Le gestionnaire de fenêtres compose lui-même la
//! transparence par pixel, et les pixels transparents laissent passer les clics.
//! Aucun contexte GPU : une seule copie du tampon quand l'image change.

use super::soft::{self, Canvas, Key};
use super::Pose;
use crate::skin::Placed;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use shiibi_core::Rect;
use std::cell::RefCell;
use std::sync::atomic::{AtomicU64, Ordering};
use windows_sys::Win32::Foundation::{HWND, POINT, RECT, SIZE};
use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
use windows_sys::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, GetMonitorInfoW, MonitorFromPoint, ReleaseDC,
    SelectObject, AC_SRC_ALPHA, AC_SRC_OVER, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION, DIB_RGB_COLORS,
    MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetClientRect, GetCursorPos, GetWindowLongPtrW, SetWindowLongPtrW, SetWindowPos, UpdateLayeredWindow, GWL_EXSTYLE, HWND_TOPMOST,
    SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, ULW_ALPHA, WS_EX_LAYERED, WS_EX_TOOLWINDOW,
};
use winit::event_loop::{ActiveEventLoop, EventLoopBuilder};
use winit::window::Window;

/// Points -> pixels de la fenêtre de la mascotte (pour convertir le curseur et les écrans).
static SCALE_BITS: AtomicU64 = AtomicU64::new(0);

fn scale() -> f64 {
    let s = f64::from_bits(SCALE_BITS.load(Ordering::Relaxed));
    if s > 0.0 {
        s
    } else {
        1.0
    }
}

pub fn configure_event_loop<T: 'static>(_b: &mut EventLoopBuilder<T>) {}

fn hwnd_of(window: &Window) -> Option<HWND> {
    match window.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(h.hwnd.get() as HWND),
        _ => None,
    }
}

/// Fenêtre layered + tampon de composition.
struct Surface {
    hwnd: HWND,
    canvas: Canvas,
    shown: Option<Key>,
}

impl Surface {
    fn new(window: &Window) -> Option<Self> {
        let hwnd = hwnd_of(window)?;
        let s = Self { hwnd, canvas: Canvas::new(1, 1), shown: None };
        s.ensure_layered();
        Some(s)
    }

    /// winit réécrit parfois le style étendu (visibilité, clics traversants) :
    /// on remet WS_EX_LAYERED si besoin. Renvoie vrai si on a dû le remettre.
    fn ensure_layered(&self) -> bool {
        // SAFETY : fenêtre valide tant que winit la garde ; appel sur le fil de la fenêtre.
        unsafe {
            let ex = GetWindowLongPtrW(self.hwnd, GWL_EXSTYLE);
            let want = ex | WS_EX_LAYERED as isize | WS_EX_TOOLWINDOW as isize;
            if ex != want {
                SetWindowLongPtrW(self.hwnd, GWL_EXSTYLE, want);
                return true;
            }
        }
        false
    }

    /// Taille de la zone client en pixels et pixels par point (96 ppp = 1).
    fn metrics(&self) -> (u32, u32, f64) {
        let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        // SAFETY : fenêtre valide, pointeur vers une structure locale.
        let dpi = unsafe {
            GetClientRect(self.hwnd, &mut r);
            GetDpiForWindow(self.hwnd)
        };
        let sf = if dpi == 0 { 1.0 } else { dpi as f64 / 96.0 };
        (((r.right - r.left).max(1)) as u32, ((r.bottom - r.top).max(1)) as u32, sf)
    }

    fn present(&mut self, key: Key, draw: impl FnOnce(&mut Canvas, f64)) {
        let relayered = self.ensure_layered();
        let (w, h, sf) = self.metrics();
        let resized = (w, h) != (self.canvas.w, self.canvas.h);
        if !relayered && !resized && self.shown.as_ref() == Some(&key) {
            return;
        }
        self.canvas.resize(w, h);
        draw(&mut self.canvas, sf);
        self.upload();
        self.shown = Some(key);
    }

    fn upload(&self) {
        let (w, h) = (self.canvas.w as i32, self.canvas.h as i32);
        // SAFETY : objets GDI créés et libérés ici ; le DIB a exactement w*h*4 octets.
        unsafe {
            let screen = GetDC(std::ptr::null_mut());
            let mem = CreateCompatibleDC(screen);
            let mut info: BITMAPINFO = std::mem::zeroed();
            info.bmiHeader = BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h, // lignes de haut en bas
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..std::mem::zeroed()
            };
            let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
            let bmp = CreateDIBSection(mem, &info, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
            if !bmp.is_null() && !bits.is_null() {
                std::ptr::copy_nonoverlapping(self.canvas.bgra.as_ptr(), bits.cast::<u8>(), self.canvas.bgra.len());
                let old = SelectObject(mem, bmp);
                let size = SIZE { cx: w, cy: h };
                let src = POINT { x: 0, y: 0 };
                let blend = BLENDFUNCTION {
                    BlendOp: AC_SRC_OVER as u8,
                    BlendFlags: 0,
                    SourceConstantAlpha: 255,
                    AlphaFormat: AC_SRC_ALPHA as u8,
                };
                UpdateLayeredWindow(self.hwnd, screen, std::ptr::null(), &size, mem, &src, 0, &blend, ULW_ALPHA);
                SelectObject(mem, old);
                DeleteObject(bmp);
            }
            DeleteDC(mem);
            ReleaseDC(std::ptr::null_mut(), screen);
        }
    }
}

/// Corps, visage et émote composés dans la fenêtre de la mascotte.
pub struct Presenter {
    window_size: f64,
    surface: RefCell<Surface>,
}

impl Presenter {
    pub fn new(window: &Window) -> Option<Self> {
        SCALE_BITS.store(window.scale_factor().to_bits(), Ordering::Relaxed);
        let size = window.inner_size().to_logical::<f64>(window.scale_factor());
        Some(Self { window_size: size.width, surface: RefCell::new(Surface::new(window)?) })
    }

    pub fn present(&self, items: &[Option<Placed>; 3], mirrored: bool, pose: Pose) {
        let key = soft::body_key(items, mirrored, pose);
        let width = self.window_size;
        let mut surface = self.surface.borrow_mut();
        SCALE_BITS.store(surface.metrics().2.to_bits(), Ordering::Relaxed);
        surface.present(key, |c, sf| soft::compose_body(c, items, mirrored, pose, width, sf));
    }
}

/// Scène (cibles, projectiles, effets) : grande fenêtre layered qui laisse passer les clics.
pub struct Scene {
    surface: RefCell<Surface>,
}

impl Scene {
    pub fn new(window: &Window) -> Option<Self> {
        Some(Self { surface: RefCell::new(Surface::new(window)?) })
    }

    pub fn present(&self, items: &[(Placed, bool)]) {
        let key = soft::scene_key(items);
        self.surface.borrow_mut().present(key, |c, sf| soft::compose_scene(c, items, sf));
    }
}

/// Remet la fenêtre au premier plan sans lui donner le focus clavier.
pub fn raise(window: &Window) {
    let Some(hwnd) = hwnd_of(window) else { return };
    // SAFETY : fenêtre valide.
    unsafe {
        SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
    }
}

/// Zones utiles (sans la barre des tâches) de chaque écran, en points.
pub fn work_areas(event_loop: &ActiveEventLoop) -> Vec<Rect> {
    let s = scale();
    let areas: Vec<Rect> = event_loop
        .available_monitors()
        .filter_map(|m| {
            let p = m.position();
            let z = m.size();
            let center = POINT { x: p.x + z.width as i32 / 2, y: p.y + z.height as i32 / 2 };
            // SAFETY : structure initialisée avec sa taille, comme l'exige l'API.
            unsafe {
                let mon = MonitorFromPoint(center, MONITOR_DEFAULTTONEAREST);
                let mut info: MONITORINFO = std::mem::zeroed();
                info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
                if GetMonitorInfoW(mon, &mut info) == 0 {
                    return None;
                }
                let r = info.rcWork;
                Some(Rect::new(r.left as f64 / s, r.top as f64 / s, (r.right - r.left) as f64 / s, (r.bottom - r.top) as f64 / s))
            }
        })
        .collect();
    if areas.is_empty() {
        super::monitor_areas(event_loop)
    } else {
        areas
    }
}

/// Position globale du curseur, en points.
pub fn cursor_position() -> Option<(f64, f64)> {
    let mut p = POINT { x: 0, y: 0 };
    // SAFETY : pointeur valide vers une structure locale.
    if unsafe { GetCursorPos(&mut p) } == 0 {
        return None;
    }
    let s = scale();
    Some((p.x as f64 / s, p.y as f64 / s))
}
