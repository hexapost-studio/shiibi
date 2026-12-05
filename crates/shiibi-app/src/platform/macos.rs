//! macOS : chaque image de planche devient une CGImage (alpha prémultiplié) qui lit
//! les pixels en place, posée comme contenu d'un calque Core Animation. Changer d'image =
//! changer de pointeur ; le compositeur de macOS fait le reste : aucun contexte GPU
//! ouvert par l'application, aucun shader, aucune copie de pixels par image.

use super::Pose;
use super::MenuAction;
use crate::skin::Placed;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::MainThreadMarker;
use objc2_app_kit::{NSColor, NSEvent, NSScreen, NSView, NSWindowCollectionBehavior};
use objc2_core_foundation::{CFRetained, CFType, CGAffineTransform, CGPoint, CGRect, CGSize};
use objc2_core_graphics::{
    CGBitmapInfo, CGColorRenderingIntent, CGColorSpace, CGDataProvider, CGImage, CGImageAlphaInfo,
};
use objc2_quartz_core::{kCAGravityResize, CALayer, CATransaction};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use shiibi_core::Rect;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use winit::event_loop::{ActiveEventLoop, EventLoopBuilder, EventLoopProxy};
use winit::platform::macos::{ActivationPolicy, EventLoopBuilderExtMacOS};
use winit::window::Window;

/// Pas d'icône dans le Dock ni dans le sélecteur d'applications : seulement la barre des menus.
pub fn configure_event_loop<T: 'static>(b: &mut EventLoopBuilder<T>) {
    b.with_activation_policy(ActivationPolicy::Accessory);
}

/// Calque affiché : clé de l'image et rectangle (en quarts de point).
type Shown = Option<(u32, [i32; 4])>;

/// Trois calques Core Animation empilés (corps, visage, émote) dans un conteneur.
/// Le miroir gauche/droite est une transformation du conteneur : les trois calques suivent.
pub struct Presenter {
    container: Retained<CALayer>,
    layers: [Retained<CALayer>; 3],
    /// Hauteur du conteneur et sens de l'axe y (AppKit peut retourner la géométrie).
    height: f64,
    flipped: bool,
    color_space: CFRetained<CGColorSpace>,
    /// Une CGImage par image de planche, créée au premier affichage, sans copie des pixels.
    cache: RefCell<HashMap<u32, CFRetained<CGImage>>>,
    shown: RefCell<[Shown; 3]>,
    mirrored: Cell<Option<bool>>,
    /// Déformation appliquée au conteneur : (miroir, sx, sy, dx, pivot y), arrondie.
    pose: Cell<Option<[i32; 5]>>,
}

impl Presenter {
    pub fn new(window: &Window) -> Option<Self> {
        let RawWindowHandle::AppKit(h) = window.window_handle().ok()?.as_raw() else {
            return None;
        };
        // SAFETY : winit garantit un NSView valide tant que la fenêtre existe ;
        // on est sur le fil principal (appelé depuis la boucle d'événements).
        let view: &NSView = unsafe { h.ns_view.cast::<NSView>().as_ref() };
        view.setWantsLayer(true);
        let root = view.layer()?;
        root.setOpaque(false);

        let container = CALayer::new();
        container.setFrame(root.bounds());
        container.setOpaque(false);
        root.addSublayer(&container);
        let layers = [CALayer::new(), CALayer::new(), CALayer::new()];
        for l in &layers {
            l.setOpaque(false);
            // SAFETY : constante Core Animation, toujours présente.
            l.setContentsGravity(unsafe { kCAGravityResize });
            l.setHidden(true);
            container.addSublayer(l);
        }

        if let Some(win) = view.window() {
            win.setOpaque(false);
            win.setBackgroundColor(Some(&NSColor::clearColor()));
            win.setHasShadow(false);
            // visible sur tous les bureaux (Spaces), y compris à côté d'une app plein écran,
            // et ignoré par Cmd+` et Exposé
            win.setCollectionBehavior(
                NSWindowCollectionBehavior::CanJoinAllSpaces
                    | NSWindowCollectionBehavior::Stationary
                    | NSWindowCollectionBehavior::IgnoresCycle
                    | NSWindowCollectionBehavior::FullScreenAuxiliary,
            );
        }
        let color_space = CGColorSpace::new_device_rgb()?;
        let height = root.bounds().size.height;
        let flipped = root.isGeometryFlipped();
        Some(Self {
            container,
            layers,
            height,
            flipped,
            color_space,
            cache: RefCell::default(),
            shown: RefCell::new([None, None, None]),
            mirrored: Cell::new(None),
            pose: Cell::new(None),
        })
    }

    /// Affiche les calques (corps, visage, émote) ; `None` masque un calque.
    /// Les pixels sont lus en place (pas de copie) : ils vivent aussi longtemps que l'app.
    /// Rien n'est envoyé au compositeur si rien n'a changé.
    pub fn present(&self, items: &[Option<Placed>; 3], mirrored: bool, pose: Pose) {
        let mut shown = self.shown.borrow_mut();
        let want: [Shown; 3] = std::array::from_fn(|i| {
            items[i].as_ref().map(|p| (p.key, [(p.x * 4.0) as i32, (p.y * 4.0) as i32, (p.w * 4.0) as i32, (p.h * 4.0) as i32]))
        });
        let q = |v: f64| (v * 1000.0).round() as i32;
        let pose_key = [mirrored as i32, q(pose.sx), q(pose.sy), q(pose.dx), q(pose.pivot_y)];
        if *shown == want && self.pose.get() == Some(pose_key) {
            return;
        }
        let mut cache = self.cache.borrow_mut();
        CATransaction::begin();
        CATransaction::setDisableActions(true); // pas de fondu implicite entre deux images
        for (i, item) in items.iter().enumerate() {
            if shown[i] == want[i] {
                continue;
            }
            let layer = &self.layers[i];
            let Some(p) = item else {
                layer.setHidden(true);
                continue;
            };
            let image = match cache.entry(p.key) {
                std::collections::hash_map::Entry::Occupied(e) => e.into_mut(),
                std::collections::hash_map::Entry::Vacant(e) => {
                    let Some(image) = self.make_image(&p.frame.rgba, p.frame.w, p.frame.h) else { continue };
                    e.insert(image)
                }
            };
            let cf: &CFType = image;
            let obj: &AnyObject = cf.as_ref();
            // SAFETY : `contents` accepte un CGImage.
            unsafe { layer.setContents(Some(obj)) };
            let y = if self.flipped { p.y } else { self.height - p.y - p.h };
            layer.setFrame(CGRect::new(CGPoint::new(p.x, y), CGSize::new(p.w, p.h)));
            layer.setHidden(false);
        }
        if self.pose.get() != Some(pose_key) {
            // échelle autour des pieds : le transform agit autour du centre du conteneur,
            // on compense pour que la ligne des pieds reste fixe
            let m = if mirrored { -1.0 } else { 1.0 };
            let dy = if self.flipped { pose.pivot_y - self.height / 2.0 } else { self.height / 2.0 - pose.pivot_y };
            let t = CGAffineTransform { a: m * pose.sx, b: 0.0, c: 0.0, d: pose.sy, tx: m * pose.dx, ty: dy * (1.0 - pose.sy) };
            self.container.setAffineTransform(t);
            self.mirrored.set(Some(mirrored));
            self.pose.set(Some(pose_key));
        }
        CATransaction::commit();
        *shown = want;
    }

    fn make_image(&self, rgba: &'static [u8], w: u32, h: u32) -> Option<CFRetained<CGImage>> {
        make_cg_image(&self.color_space, rgba, w, h)
    }
}

/// Scène libre (accessoires, projectiles, effets) : une fenêtre transparente qui laisse
/// passer les clics, un calque par image affichée. Calques réutilisés d'un affichage à
/// l'autre, CGImage créées une seule fois par image de planche.
pub struct Scene {
    root: Retained<CALayer>,
    layers: RefCell<Vec<Retained<CALayer>>>,
    height: f64,
    flipped: bool,
    color_space: CFRetained<CGColorSpace>,
    cache: RefCell<HashMap<u32, CFRetained<CGImage>>>,
    shown: RefCell<Vec<(u32, [i32; 4], bool)>>,
}

impl Scene {
    pub fn new(window: &Window) -> Option<Self> {
        let RawWindowHandle::AppKit(h) = window.window_handle().ok()?.as_raw() else {
            return None;
        };
        // SAFETY : comme pour `Presenter::new`.
        let view: &NSView = unsafe { h.ns_view.cast::<NSView>().as_ref() };
        view.setWantsLayer(true);
        let root = view.layer()?;
        root.setOpaque(false);
        if let Some(win) = view.window() {
            win.setOpaque(false);
            win.setBackgroundColor(Some(&NSColor::clearColor()));
            win.setHasShadow(false);
            win.setIgnoresMouseEvents(true);
            win.setCollectionBehavior(
                NSWindowCollectionBehavior::CanJoinAllSpaces
                    | NSWindowCollectionBehavior::Stationary
                    | NSWindowCollectionBehavior::IgnoresCycle
                    | NSWindowCollectionBehavior::FullScreenAuxiliary,
            );
        }
        Some(Self {
            height: root.bounds().size.height,
            flipped: root.isGeometryFlipped(),
            root,
            layers: RefCell::default(),
            color_space: CGColorSpace::new_device_rgb()?,
            cache: RefCell::default(),
            shown: RefCell::default(),
        })
    }

    /// Affiche les images (coordonnées relatives à la fenêtre, en points) ; `bool` = miroir.
    pub fn present(&self, items: &[(Placed, bool)]) {
        let want: Vec<(u32, [i32; 4], bool)> = items
            .iter()
            .map(|(p, m)| (p.key, [(p.x * 4.0) as i32, (p.y * 4.0) as i32, (p.w * 4.0) as i32, (p.h * 4.0) as i32], *m))
            .collect();
        let mut shown = self.shown.borrow_mut();
        if *shown == want {
            return;
        }
        let mut layers = self.layers.borrow_mut();
        let mut cache = self.cache.borrow_mut();
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        while layers.len() < items.len() {
            let l = CALayer::new();
            l.setOpaque(false);
            // SAFETY : constante Core Animation, toujours présente.
            l.setContentsGravity(unsafe { kCAGravityResize });
            self.root.addSublayer(&l);
            layers.push(l);
        }
        for (i, layer) in layers.iter().enumerate() {
            let Some((p, mirrored)) = items.get(i) else {
                layer.setHidden(true);
                continue;
            };
            if shown.get(i) == Some(&want[i]) {
                continue;
            }
            let image = match cache.entry(p.key) {
                std::collections::hash_map::Entry::Occupied(e) => e.into_mut(),
                std::collections::hash_map::Entry::Vacant(e) => {
                    let Some(image) = make_cg_image(&self.color_space, &p.frame.rgba, p.frame.w, p.frame.h) else {
                        layer.setHidden(true);
                        continue;
                    };
                    e.insert(image)
                }
            };
            let cf: &CFType = image;
            let obj: &AnyObject = cf.as_ref();
            // SAFETY : `contents` accepte un CGImage.
            unsafe { layer.setContents(Some(obj)) };
            let y = if self.flipped { p.y } else { self.height - p.y - p.h };
            layer.setAffineTransform(CGAffineTransform { a: 1.0, b: 0.0, c: 0.0, d: 1.0, tx: 0.0, ty: 0.0 });
            layer.setFrame(CGRect::new(CGPoint::new(p.x, y), CGSize::new(p.w, p.h)));
            let sx = if *mirrored { -1.0 } else { 1.0 };
            layer.setAffineTransform(CGAffineTransform { a: sx, b: 0.0, c: 0.0, d: 1.0, tx: 0.0, ty: 0.0 });
            layer.setHidden(false);
        }
        CATransaction::commit();
        *shown = want;
    }
}

/// Remet la fenêtre au premier plan sans lui donner le focus clavier.
pub fn raise(window: &Window) {
    let Ok(h) = window.window_handle() else { return };
    let RawWindowHandle::AppKit(h) = h.as_raw() else { return };
    // SAFETY : NSView valide tant que la fenêtre existe ; fil principal.
    let view: &NSView = unsafe { h.ns_view.cast::<NSView>().as_ref() };
    if let Some(win) = view.window() {
        win.orderFrontRegardless();
    }
}

fn make_cg_image(cs: &CGColorSpace, rgba: &'static [u8], w: u32, h: u32) -> Option<CFRetained<CGImage>> {
    if rgba.len() != (w * h * 4) as usize {
        return None;
    }
    // SAFETY : `rgba` est 'static ; pas de rappel de libération (rien à libérer).
    let provider = unsafe { CGDataProvider::with_data(std::ptr::null_mut(), rgba.as_ptr().cast(), rgba.len(), None) }?;
    // SAFETY : tampon de w*h*4 octets décrit exactement ; `decode` nul est autorisé.
    unsafe {
        CGImage::new(
            w as usize,
            h as usize,
            8,
            32,
            w as usize * 4,
            Some(cs),
            CGBitmapInfo(CGImageAlphaInfo::PremultipliedLast.0),
            Some(&provider),
            std::ptr::null(),
            true,
            CGColorRenderingIntent::RenderingIntentDefault,
        )
    }
}

/// Zones utiles de chaque écran (sans barre des menus ni Dock), en points,
/// origine en haut à gauche de l'écran principal (convention winit).
pub fn work_areas(event_loop: &ActiveEventLoop) -> Vec<Rect> {
    let Some(mtm) = MainThreadMarker::new() else {
        return super::monitor_areas(event_loop);
    };
    let screens = NSScreen::screens(mtm);
    let Some(main) = screens.firstObject() else {
        return super::monitor_areas(event_loop);
    };
    let h0 = main.frame().size.height;
    screens
        .iter()
        .map(|s| {
            let f = s.visibleFrame();
            Rect::new(f.origin.x, h0 - (f.origin.y + f.size.height), f.size.width, f.size.height)
        })
        .collect()
}

/// Position globale du curseur en points, origine en haut à gauche. Aucune autorisation requise.
pub fn cursor_position() -> Option<(f64, f64)> {
    let mtm = MainThreadMarker::new()?;
    let h0 = NSScreen::screens(mtm).firstObject()?.frame().size.height;
    let p = NSEvent::mouseLocation();
    Some((p.x, h0 - p.y))
}

/// Icône dans la barre des menus.
pub struct Tray {
    _icon: tray_icon::TrayIcon,
    toggle: tray_icon::menu::MenuItem,
    chars: Vec<tray_icon::menu::CheckMenuItem>,
}

impl Tray {
    pub fn new<T: 'static + Send>(
        proxy: EventLoopProxy<T>,
        wrap: fn(MenuAction) -> T,
        icon: (Vec<u8>, u32, u32),
        spec: super::MenuSpec,
    ) -> Option<Self> {
        use tray_icon::menu::{CheckMenuItem, IsMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
        let actions = spec.actions;
        let toggle = MenuItem::new("Masquer", true, None);
        let reset = MenuItem::new("Replacer en haut de l'écran", true, None);
        let target = MenuItem::new("Poser une cible", actions, None);
        let grenade = MenuItem::new("Lancer une grenade", actions, None);
        let training = CheckMenuItem::new("Entraînement automatique", actions, false, None);
        let clear = MenuItem::new("Ranger les cibles", actions, None);
        let quit = MenuItem::new("Quitter shiibi", true, None);
        let sep = PredefinedMenuItem::separator();
        let sep2 = PredefinedMenuItem::separator();
        // personnages installés (cochée : celui qui est affiché) et réglages
        let chars: Vec<CheckMenuItem> =
            spec.skins.iter().enumerate().map(|(i, n)| CheckMenuItem::new(n, true, i == spec.current, None)).collect();
        let open_skins = MenuItem::new("Ajouter mes personnages…", true, None);
        let sep3 = PredefinedMenuItem::separator();
        let mut sub_items: Vec<&dyn IsMenuItem> = chars.iter().map(|c| c as &dyn IsMenuItem).collect();
        sub_items.push(&sep3);
        sub_items.push(&open_skins);
        let characters = Submenu::with_items("Personnage", true, &sub_items).ok()?;
        let login = CheckMenuItem::new("Lancer à l'ouverture de session", true, spec.login, None);
        let sep4 = PredefinedMenuItem::separator();
        let menu = if actions {
            Menu::with_items(&[&toggle, &reset, &sep, &characters, &login, &sep4, &target, &grenade, &training, &clear, &sep2, &quit]).ok()?
        } else {
            Menu::with_items(&[&toggle, &reset, &sep, &characters, &login, &sep2, &quit]).ok()?
        };

        let mut ids = vec![
            (toggle.id().clone(), MenuAction::ToggleHidden),
            (reset.id().clone(), MenuAction::Reset),
            (target.id().clone(), MenuAction::PlaceTarget),
            (grenade.id().clone(), MenuAction::Grenade),
            (training.id().clone(), MenuAction::ToggleTraining),
            (clear.id().clone(), MenuAction::ClearTargets),
            (quit.id().clone(), MenuAction::Quit),
            (login.id().clone(), MenuAction::ToggleLogin),
            (open_skins.id().clone(), MenuAction::OpenSkinsFolder),
        ];
        ids.extend(chars.iter().enumerate().map(|(i, c)| (c.id().clone(), MenuAction::ChooseSkin(i))));

        let proxy = Mutex::new(proxy);
        MenuEvent::set_event_handler(Some(Arc::new(move |e: MenuEvent| {
            let Some(&(_, action)) = ids.iter().find(|(id, _)| *id == e.id) else {
                return;
            };
            if let Ok(p) = proxy.lock() {
                let _ = p.send_event(wrap(action));
            }
        })));

        let (rgba, w, h) = icon;
        let icon = tray_icon::Icon::from_rgba(rgba, w, h).ok()?;
        let tray = tray_icon::TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_icon(icon)
            .with_tooltip("shiibi")
            .build()
            .ok()?;
        Some(Self { _icon: tray, toggle, chars })
    }

    pub fn set_hidden(&self, hidden: bool) {
        self.toggle.set_text(if hidden { "Afficher" } else { "Masquer" });
    }

    /// Coche seulement le personnage `current` (un clic sur la case cochée l'avait décochée).
    pub fn check_skin(&self, current: usize) {
        for (i, c) in self.chars.iter().enumerate() {
            c.set_checked(i == current);
        }
    }
}
