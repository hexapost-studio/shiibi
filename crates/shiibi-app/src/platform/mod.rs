//! Couche système : présentation des pixels avec transparence par pixel,
//! zones de travail des écrans, position globale du curseur, icône de menu.
//!
//! Jalon 1 : macOS. Les autres systèmes ont un repli minimal (compile, sans
//! transparence garantie ni icône de menu) en attendant leurs implémentations.

use shiibi_core::Rect;

/// Action choisie dans le menu de l'icône.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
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
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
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
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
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

#[cfg(not(target_os = "macos"))]
mod fallback;
#[cfg(not(target_os = "macos"))]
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
