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
    /// Ouvrir l'atelier en ligne (créer un personnage) et le dossier où le déposer.
    CreateSkin,
    /// Relire le dossier des personnages (nouveaux dossiers ou .zip déposés).
    RefreshSkins,
    /// Ouvrir la page de dons (Ko-fi).
    Support,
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

impl Pose {
    /// Limite l'étirement pour que le dessin (boîte `x0, y0, x1, y1` en points, avant
    /// déformation) reste entier dans la fenêtre de `w` x `h` points, avec `m` points de
    /// marge : un saut très étiré ne coupe jamais le haut de la tête ni une main.
    /// L'écrasement (sx ou sy < 1) n'est jamais modifié, seul l'étirement est plafonné.
    pub fn fit(self, (x0, y0, x1, y1): (f64, f64, f64, f64), w: f64, h: f64, m: f64) -> Pose {
        let mut p = self;
        let py = p.pivot_y;
        if p.sy > 1.0 {
            if y0 < py - m {
                p.sy = p.sy.min(((py - m) / (py - y0)).max(1.0));
            }
            if y1 > py + 0.5 {
                p.sy = p.sy.min(((h - m - py) / (y1 - py)).max(1.0));
            }
        }
        // demi-largeur la plus grande autour du centre (le miroir échange les côtés)
        let cx = w / 2.0;
        let e = (cx - x0).max(x1 - cx);
        if e > 0.0 {
            let room = cx - m;
            if p.sx > 1.0 && e * p.sx + p.dx.abs() > room {
                p.sx = ((room - p.dx.abs()) / e).max(1.0);
            }
            let left = room - e * p.sx;
            p.dx = p.dx.clamp(-left.max(0.0), left.max(0.0));
        }
        p
    }
}

#[cfg(test)]
mod tests {
    use super::Pose;

    #[test]
    fn etirement_plafonne_dans_la_fenetre() {
        // corps de 16 à 124 pt, pieds à 124 : étiré de 14 %, le haut sortirait (124 - 108 x 1,14 < 0)
        let p = Pose { sx: 0.92, sy: 1.14, dx: 0.0, pivot_y: 124.0 }.fit((30.0, 16.0, 98.0, 124.0), 128.0, 128.0, 1.0);
        assert!(124.0 - (124.0 - 16.0) * p.sy >= 1.0 - 1e-9, "haut coupé : sy = {}", p.sy);
        assert_eq!(p.sx, 0.92, "l'écrasement horizontal reste intact");
        // recul horizontal sur une image large : la main ne sort pas par le côté
        let p = Pose { sx: 1.08, sy: 0.9, dx: 9.0, pivot_y: 124.0 }.fit((4.0, 40.0, 124.0, 124.0), 128.0, 128.0, 1.0);
        assert!(64.0 + 60.0 * p.sx + p.dx.abs() <= 127.0 + 1e-9, "côté coupé : sx {} dx {}", p.sx, p.dx);
        // image qui tient : rien ne change
        let q = Pose { sx: 1.02, sy: 1.05, dx: 1.0, pivot_y: 124.0 };
        assert_eq!(q.fit((40.0, 30.0, 90.0, 124.0), 128.0, 128.0, 1.0), q);
    }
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
