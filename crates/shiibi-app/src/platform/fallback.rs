//! Repli pour les systèmes pas encore pris en charge (Windows : jalon 2, Linux : jalon 3).
//! Compile et fait tourner la logique, sans afficher les pixels.

use super::MenuAction;
use shiibi_core::Rect;
use winit::event_loop::{ActiveEventLoop, EventLoopProxy};
use winit::window::Window;

pub struct Presenter;

impl Presenter {
    pub fn new(_window: &Window) -> Option<Self> {
        eprintln!("shiibi : affichage non encore implémenté sur ce système (macOS uniquement au jalon 1)");
        Some(Self)
    }
    pub fn present(&self, _items: &[Option<crate::skin::Placed>; 3], _mirrored: bool, _pose: super::Pose) {}
}

pub struct Scene;

impl Scene {
    pub fn new(_window: &Window) -> Option<Self> {
        Some(Self)
    }
    pub fn present(&self, _items: &[(crate::skin::Placed, bool)]) {}
}

pub fn raise(_window: &Window) {}

pub struct Tray;

impl Tray {
    pub fn new<T: 'static + Send>(
        _proxy: EventLoopProxy<T>,
        _wrap: fn(MenuAction) -> T,
        _icon: (Vec<u8>, u32, u32),
        _spec: super::MenuSpec,
    ) -> Option<Self> {
        None
    }
    pub fn set_hidden(&self, _hidden: bool) {}
    pub fn check_skin(&self, _current: usize) {}
}

pub fn work_areas(event_loop: &ActiveEventLoop) -> Vec<Rect> {
    super::monitor_areas(event_loop)
}

pub fn cursor_position() -> Option<(f64, f64)> {
    None
}

pub fn configure_event_loop<T: 'static>(_b: &mut winit::event_loop::EventLoopBuilder<T>) {}
