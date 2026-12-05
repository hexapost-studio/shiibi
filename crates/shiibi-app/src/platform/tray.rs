//! Icône dans la barre des menus (macOS) ou la zone de notification (Windows, Linux),
//! avec le même menu partout. Sous Linux, l'icône passe par D-Bus (StatusNotifierItem :
//! KDE, GNOME avec l'extension AppIndicator, Xfce, Cinnamon…), sans GTK.

use super::{MenuAction, MenuSpec};
use std::sync::{Arc, Mutex};
use tray_icon::menu::{CheckMenuItem, IsMenuItem, Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem, Submenu};
use winit::event_loop::EventLoopProxy;

/// Menu construit, avec les éléments qu'on modifie ensuite.
struct Built {
    menu: Menu,
    toggle: MenuItem,
    chars: Vec<CheckMenuItem>,
    ids: Vec<(MenuId, MenuAction)>,
}

fn build(spec: &MenuSpec) -> Option<Built> {
    let actions = spec.actions;
    let toggle = MenuItem::new("Masquer", true, None);
    let reset = MenuItem::new("Replacer en haut de l'écran", true, None);
    let target = MenuItem::new("Poser une cible", actions, None);
    let grenade = MenuItem::new("Lancer une grenade", actions, None);
    let training = CheckMenuItem::new("Entraînement automatique", actions, false, None);
    let clear = MenuItem::new("Ranger les cibles", actions, None);
    let support = MenuItem::new("Soutenir shiibi ☕", true, None);
    let quit = MenuItem::new("Quitter shiibi", true, None);
    let sep = PredefinedMenuItem::separator();
    let sep2 = PredefinedMenuItem::separator();
    // personnages installés (cochée : celui qui est affiché) et réglages
    let chars: Vec<CheckMenuItem> =
        spec.skins.iter().enumerate().map(|(i, n)| CheckMenuItem::new(n, true, i == spec.current, None)).collect();
    let create = MenuItem::new("Créer un personnage…", true, None);
    let open_skins = MenuItem::new("Ouvrir le dossier de mes personnages", true, None);
    let refresh = MenuItem::new("Actualiser la liste", true, None);
    let sep3 = PredefinedMenuItem::separator();
    let mut sub_items: Vec<&dyn IsMenuItem> = chars.iter().map(|c| c as &dyn IsMenuItem).collect();
    sub_items.push(&sep3);
    sub_items.push(&create);
    sub_items.push(&open_skins);
    sub_items.push(&refresh);
    let characters = Submenu::with_items("Personnage", true, &sub_items).ok()?;
    let login_label = if cfg!(target_os = "windows") { "Lancer au démarrage de Windows" } else { "Lancer à l'ouverture de session" };
    let login = CheckMenuItem::new(login_label, true, spec.login, None);
    let sep4 = PredefinedMenuItem::separator();
    let menu = if actions {
        Menu::with_items(&[&toggle, &reset, &sep, &characters, &login, &sep4, &target, &grenade, &training, &clear, &sep2, &support, &quit]).ok()?
    } else {
        Menu::with_items(&[&toggle, &reset, &sep, &characters, &login, &sep2, &support, &quit]).ok()?
    };

    let mut ids = vec![
        (toggle.id().clone(), MenuAction::ToggleHidden),
        (reset.id().clone(), MenuAction::Reset),
        (target.id().clone(), MenuAction::PlaceTarget),
        (grenade.id().clone(), MenuAction::Grenade),
        (training.id().clone(), MenuAction::ToggleTraining),
        (clear.id().clone(), MenuAction::ClearTargets),
        (quit.id().clone(), MenuAction::Quit),
        (support.id().clone(), MenuAction::Support),
        (login.id().clone(), MenuAction::ToggleLogin),
        (open_skins.id().clone(), MenuAction::OpenSkinsFolder),
        (create.id().clone(), MenuAction::CreateSkin),
        (refresh.id().clone(), MenuAction::RefreshSkins),
    ];
    ids.extend(chars.iter().enumerate().map(|(i, c)| (c.id().clone(), MenuAction::ChooseSkin(i))));
    Some(Built { menu, toggle, chars, ids })
}

/// Les clics du menu deviennent des événements de la boucle winit.
fn route<T: 'static + Send>(proxy: EventLoopProxy<T>, wrap: fn(MenuAction) -> T, ids: Vec<(MenuId, MenuAction)>) {
    let proxy = Mutex::new(proxy);
    MenuEvent::set_event_handler(Some(Arc::new(move |e: MenuEvent| {
        let Some(&(_, action)) = ids.iter().find(|(id, _)| *id == e.id) else {
            return;
        };
        if let Ok(p) = proxy.lock() {
            let _ = p.send_event(wrap(action));
        }
    })));
}

fn make_icon(menu: Menu, icon: (Vec<u8>, u32, u32)) -> Option<tray_icon::TrayIcon> {
    let (rgba, w, h) = icon;
    let icon = tray_icon::Icon::from_rgba(rgba, w, h).ok()?;
    tray_icon::TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_icon(icon)
        .with_tooltip("shiibi")
        .build()
        .ok()
}

fn set_checked(chars: &[CheckMenuItem], current: usize) {
    for (i, c) in chars.iter().enumerate() {
        c.set_checked(i == current);
    }
}

fn hidden_label(hidden: bool) -> &'static str {
    if hidden {
        "Afficher"
    } else {
        "Masquer"
    }
}

pub struct Tray {
    _icon: tray_icon::TrayIcon,
    toggle: MenuItem,
    chars: Vec<CheckMenuItem>,
}

impl Tray {
    pub fn new<T: 'static + Send>(
        proxy: EventLoopProxy<T>,
        wrap: fn(MenuAction) -> T,
        icon: (Vec<u8>, u32, u32),
        spec: MenuSpec,
    ) -> Option<Self> {
        let b = build(&spec)?;
        route(proxy, wrap, b.ids);
        let icon = make_icon(b.menu, icon)?;
        Some(Self { _icon: icon, toggle: b.toggle, chars: b.chars })
    }

    pub fn set_hidden(&self, hidden: bool) {
        self.toggle.set_text(hidden_label(hidden));
    }

    /// Coche seulement le personnage `current` (un clic sur la case cochée l'avait décochée).
    pub fn check_skin(&self, current: usize) {
        set_checked(&self.chars, current);
    }
}
