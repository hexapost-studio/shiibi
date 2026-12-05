//! Couche système : présentation des pixels avec transparence par pixel,
//! zones de travail des écrans, position globale du curseur, icône de menu.
//!
//! macOS : calques Core Animation. Windows et Linux (X11) : composition logicielle
//! (`soft`) puis fenêtre layered (Windows) ou visuel 32 bits (X11). L'icône de menu
//! (`tray`) est commune. Les autres systèmes ont un repli sans affichage.

use shiibi_core::Rect;

/// Action choisie dans le menu de l'icône.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(any(target_os = "macos", target_os = "windows", target_os = "linux")), allow(dead_code))]
pub enum MenuAction {
    ToggleHidden,
    Reset,
    PlaceTarget,
    Grenade,
    ToggleTraining,
    ClearTargets,
    /// Choisir le personnage n de la liste (le programme se relance).
    ChooseSkin(usize),
    ToggleLogin,
    OpenSkinsFolder,
    Quit,
}

/// Ce que le menu de l'icône doit proposer.
#[cfg_attr(not(any(target_os = "macos", target_os = "windows", target_os = "linux")), allow(dead_code))]
pub struct MenuSpec {
    /// Le personnage sait tirer et lancer (Nora) : cibles, grenade, entraînement.
    pub actions: bool,
    /// Noms des personnages installés et index de celui qui est affiché.
    pub skins: Vec<String>,
    pub current: usize,
    /// Lancement à l'ouverture de session déjà activé.
    pub login: bool,
}

/// Déformation du corps (squash & stretch, recul), appliquée à tout le conteneur.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(not(any(target_os = "macos", target_os = "windows", target_os = "linux")), allow(dead_code))]
pub struct Pose {
    pub sx: f64,
    pub sy: f64,
    /// Décalage horizontal (points, dans le sens du regard).
    pub dx: f64,
    /// Ordonnée du pivot (points depuis le haut de la fenêtre) : les pieds.
    pub pivot_y: f64,
}

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::*;

#[cfg(any(target_os = "windows", target_os = "linux", test))]
#[cfg_attr(test, allow(dead_code))]
mod soft;

#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "windows")]
pub use windows::*;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::*;

#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
mod tray;
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
pub use tray::Tray;

#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
mod fallback;
#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
pub use fallback::*;

/// Zones de travail à partir des écrans connus de winit (sans barre des tâches).
pub fn monitor_areas(event_loop: &winit::event_loop::ActiveEventLoop) -> Vec<Rect> {
    event_loop
        .available_monitors()
        .map(|m| {
            let sf = m.scale_factor();
            let p = m.position().to_logical::<f64>(sf);
            let s = m.size().to_logical::<f64>(sf);
            Rect::new(p.x, p.y, s.width, s.height)
        })
        .collect()
}
