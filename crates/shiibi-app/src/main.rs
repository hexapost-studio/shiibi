//! shiibi : une mascotte chibi qui vit sur le bureau.
//!
//! Une mascotte, rendu CPU en trois calques (corps, visage, émote), physique (gravité,
//! sol = haut du Dock, murs = bords de l'écran), attraper/lancer, clic (joie), double-clic
//! (saut), caresse au survol, regard qui suit le curseur, click-through hors du personnage,
//! icône dans la barre des menus. Le skin est lu dans `template.toml` (format standard).
//!
//! Sobriété : la boucle dort jusqu'au prochain changement utile (`Pet::wake_in`).
//! Rien n'est redessiné tant que l'image ne change pas ; marcher = déplacer la fenêtre.
//!
//! Options : `--skin <dossier>`, `--stats` (réveils et images par seconde toutes les 10 s).

// pas de fenêtre de console sous Windows (version publiée)
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod install;
mod platform;
mod settings;
mod skin;

use platform::MenuAction;
use shiibi_core::world::{World, WorldEvent, DUCK_RADIUS};
use shiibi_core::{pick_area, Fired, Pet, Rect};
use skin::Skin;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalPosition, LogicalSize};
use winit::event::{DeviceEvent, DeviceId, ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, DeviceEvents, EventLoop, EventLoopProxy};
use winit::window::{Window, WindowId, WindowLevel};

/// Fréquence de lecture du curseur pendant qu'il survole une zone transparente.
const PASSTHROUGH_POLL: Duration = Duration::from_millis(66);
/// Rafraîchissement des zones de travail (Dock déplacé, écran branché).
const AREAS_REFRESH: Duration = Duration::from_secs(10);
/// Distance (points) en dessous de laquelle un appui-relâché est un simple clic.
const CLICK_SLOP: f64 = 3.0;
/// Avance tolérée sur l'heure de réveil prévue.
const WAKE_SLACK: Duration = Duration::from_millis(4);

#[derive(Debug)]
enum UserEvent {
    Menu(MenuAction),
}

struct Stats {
    since: Instant,
    wakeups: u32,
    steps: u32,
    draws: u32,
    window_events: u32,
    device_events: u32,
}

impl Stats {
    fn new() -> Self {
        Self { since: Instant::now(), wakeups: 0, steps: 0, draws: 0, window_events: 0, device_events: 0 }
    }
}

struct App {
    skin: &'static Skin,
    /// Personnages installés (menu « Personnage ») et index de celui qui est affiché.
    skins: Vec<settings::SkinEntry>,
    current: usize,
    size: f64,
    proxy: EventLoopProxy<UserEvent>,
    window: Option<Window>,
    presenter: Option<platform::Presenter>,
    tray: Option<platform::Tray>,
    pet: Pet,
    t0: Instant,
    last_step: Instant,
    next_step: Instant,
    areas: Vec<Rect>,
    areas_at: Instant,
    cursor_local: Option<(f64, f64)>,
    press: Option<(f64, f64)>,
    dragging: bool,
    passthrough: bool,
    hidden: bool,
    stats: Option<Stats>,
    /// Cibles, projectiles et effets, affichés dans une fenêtre transparente (créée au besoin).
    world: World,
    scene: Option<(Window, platform::Scene, Rect)>,
    world_last: Instant,
    world_next: Instant,
    training: bool,
    /// `--demo` : cible posée, entraînement, puis une grenade toutes les 12 s.
    demo: Option<Instant>,
}

fn seed() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(1)
}

impl App {
    fn new(skin: &'static Skin, skins: Vec<settings::SkinEntry>, current: usize, proxy: EventLoopProxy<UserEvent>, stats: bool) -> Self {
        let now = Instant::now();
        Self {
            skin,
            skins,
            current,
            size: skin.size,
            proxy,
            window: None,
            presenter: None,
            tray: None,
            pet: new_pet(skin, 0.0, 0.0),
            t0: now,
            last_step: now,
            next_step: now,
            areas: Vec::new(),
            areas_at: now,
            cursor_local: None,
            press: None,
            dragging: false,
            passthrough: false,
            hidden: false,
            stats: stats.then(Stats::new),
            world: World::default(),
            scene: None,
            world_last: now,
            world_next: now + Duration::from_secs(3600),
            training: false,
            demo: None,
        }
    }

    fn actions_enabled(&self) -> bool {
        self.skin.has_actions && self.skin.has_props()
    }

    /// Crée la fenêtre de la scène (écran principal), sous la mascotte.
    fn ensure_scene(&mut self, event_loop: &ActiveEventLoop) {
        if self.scene.is_some() {
            return;
        }
        let a = self.areas.first().copied().unwrap_or(Rect::new(0.0, 0.0, 1440.0, 900.0));
        let attrs = Window::default_attributes()
            .with_title("shiibi scène")
            .with_decorations(false)
            .with_transparent(true)
            .with_resizable(false)
            .with_window_level(WindowLevel::AlwaysOnTop)
            .with_inner_size(LogicalSize::new(a.w, a.h))
            .with_position(LogicalPosition::new(a.x, a.y))
            .with_active(false);
        #[cfg(target_os = "macos")]
        let attrs = {
            use winit::platform::macos::WindowAttributesExtMacOS;
            attrs.with_has_shadow(false)
        };
        #[cfg(target_os = "windows")]
        let attrs = {
            use winit::platform::windows::WindowAttributesExtWindows;
            attrs.with_skip_taskbar(true).with_no_redirection_bitmap(true)
        };
        let Ok(w) = event_loop.create_window(attrs) else {
            eprintln!("shiibi : impossible de créer la scène");
            return;
        };
        let _ = w.set_cursor_hittest(false);
        let Some(scene) = platform::Scene::new(&w) else { return };
        if let Some(pw) = &self.window {
            platform::raise(pw); // la mascotte reste devant ses cibles
        }
        self.scene = Some((w, scene, a));
    }

    fn ground(&self) -> f64 {
        self.scene.as_ref().map(|s| s.2.bottom()).unwrap_or_else(|| self.area().bottom())
    }

    fn pet_center_x(&self) -> f64 {
        self.pet.x + (self.pet.body.left + self.pet.body.right) / 2.0
    }

    /// Pose une cible devant la mascotte (ou de l'autre côté s'il n'y a pas la place).
    fn place_target(&mut self, event_loop: &ActiveEventLoop) {
        self.ensure_scene(event_loop);
        let Some((_, _, a)) = self.scene.as_ref().map(|s| (0, 0, s.2)) else { return };
        let cx = self.pet_center_x();
        let n = self.world.targets.len() as f64;
        let dir = if self.pet.facing_right { 1.0 } else { -1.0 };
        let mut x = cx + dir * (260.0 + 70.0 * n);
        if x < a.x + 40.0 || x > a.right() - 40.0 {
            x = cx - dir * (260.0 + 70.0 * n);
        }
        x = x.clamp(a.x + 40.0, a.right() - 40.0);
        self.world.add_target(x, a.bottom());
        self.wake_world();
    }

    fn aim(&self) -> Option<(f64, f64)> {
        self.world.aim_point(self.pet_center_x())
    }

    fn shoot(&mut self) -> bool {
        let Some((tx, ty)) = self.aim() else { return false };
        self.pet.shoot_at(tx, ty)
    }

    fn grenade(&mut self, event_loop: &ActiveEventLoop) {
        self.ensure_scene(event_loop);
        let cx = self.pet_center_x();
        let tx = match self.aim() {
            Some((x, _)) => x,
            None => cx + if self.pet.facing_right { 240.0 } else { -240.0 },
        };
        let g = self.ground();
        if self.pet.throw_at(tx, g) {
            self.next_step = Instant::now();
        }
    }

    fn wake_world(&mut self) {
        self.world_last = Instant::now();
        self.world_next = Instant::now();
    }

    fn draw_world(&self) {
        let Some((_, scene, a)) = &self.scene else { return };
        let place = |name: &str, x: f64, y: f64, flip: bool| {
            let mut p = self.skin.prop(name, x - a.x, y - a.y)?;
            p.x = p.x.round();
            p.y = p.y.round();
            Some((p, flip))
        };
        // gags : lignes de concentration et paillettes derrière, le reste devant
        let gags = self.pet.overlays();
        let mut items: Vec<_> = gags.iter().filter(|o| o.back).filter_map(|o| place(o.name, o.x, o.y, o.flip)).collect();
        items.extend(self.world.sprites().into_iter().filter_map(|sp| place(sp.name, sp.x, sp.y, sp.flip)));
        items.extend(gags.iter().filter(|o| !o.back).filter_map(|o| place(o.name, o.x, o.y, o.flip)));
        scene.present(&items);
    }

    fn step_world(&mut self, now: Instant) {
        let dt = now.duration_since(self.world_last).as_secs_f64();
        self.world_last = now;
        let (events, changed) = self.world.step(dt);
        for e in events {
            match e {
                WorldEvent::Explosion { x, y, .. } => self.pet.blast(x, y, DUCK_RADIUS),
                WorldEvent::Hit { broken: true, .. } => self.pet.cheer(),
                WorldEvent::Hit { .. } => continue,
            }
            self.next_step = Instant::now();
        }
        if changed {
            self.draw_world();
            // tremblement d'écran : la scène et la mascotte bougent ensemble
            let (sx, sy) = self.world.shake_offset();
            if let Some((w, _, a)) = &self.scene {
                w.set_outer_position(LogicalPosition::new(a.x + sx, a.y + sy));
            }
            self.move_window();
        }
        self.world_next = now + Duration::from_secs_f64(self.world.wake_in().clamp(0.001, 3600.0));
    }

    fn secs(&self) -> f64 {
        self.t0.elapsed().as_secs_f64()
    }

    fn area(&self) -> Rect {
        let cx = self.pet.x + self.size / 2.0;
        let cy = self.pet.feet() - 1.0;
        pick_area(&self.areas, cx, cy).unwrap_or(Rect::new(0.0, 0.0, 1440.0, 900.0))
    }

    /// Place la mascotte en haut de l'écran principal ; elle tombe jusqu'au sol.
    fn drop_from_top(&mut self) {
        let a = self.areas.first().copied().unwrap_or(Rect::new(0.0, 0.0, 1440.0, 900.0));
        let params = self.pet.params;
        self.pet = new_pet(self.skin, a.x + a.w * 0.7, a.y);
        self.pet.params = params;
        self.dragging = false;
        self.move_window();
        self.draw();
        self.last_step = Instant::now();
        self.next_step = Instant::now();
    }

    fn move_window(&self) {
        if let Some(w) = &self.window {
            let (sx, sy) = self.world.shake_offset();
            w.set_outer_position(LogicalPosition::new(self.pet.x + sx, self.pet.y + sy));
        }
    }

    fn draw(&mut self) {
        let items = self.skin.compose(self.pet.frame, self.pet.look(), self.pet.emote());
        if let Some(p) = &self.presenter {
            let q = self.pet.squash();
            let pose = platform::Pose { sx: q.sx, sy: q.sy, dx: q.dx, pivot_y: self.pet.body.feet_y };
            // l'étirement ne fait jamais sortir le dessin de la fenêtre (rien n'est coupé)
            let bb = items.iter().flatten().fold((f64::MAX, f64::MAX, f64::MIN, f64::MIN), |b, it| {
                (b.0.min(it.x), b.1.min(it.y), b.2.max(it.x + it.w), b.3.max(it.y + it.h))
            });
            let pose = if bb.0 < bb.2 { pose.fit(bb, self.size, self.size, 1.0) } else { pose };
            p.present(&items, !self.pet.facing_right, pose);
        }
        if let Some(s) = &mut self.stats {
            s.draws += 1;
        }
    }

    /// Le point (en points, relatif à la fenêtre) est-il sur un pixel du personnage ?
    fn opaque_at(&self, lx: f64, ly: f64) -> bool {
        let Some(frame) = self.skin.body_frame(self.pet.frame) else {
            return false;
        };
        let d = self.skin.density;
        frame.hit((lx * d) as i64, (ly * d) as i64, !self.pet.facing_right)
    }

    fn global_cursor(&self) -> Option<(f64, f64)> {
        platform::cursor_position().or_else(|| {
            let (lx, ly) = self.cursor_local?;
            Some((self.pet.x + lx, self.pet.y + ly))
        })
    }

    fn set_passthrough(&mut self, on: bool) {
        if self.passthrough == on {
            return;
        }
        if let Some(w) = &self.window {
            if w.set_cursor_hittest(!on).is_ok() {
                self.passthrough = on;
            }
        }
    }

    fn step(&mut self, now: Instant, event_loop: &ActiveEventLoop) {
        if now.duration_since(self.areas_at) >= AREAS_REFRESH || self.areas.is_empty() {
            self.areas = platform::work_areas(event_loop);
            self.areas_at = now;
        }
        let dt = now.duration_since(self.last_step).as_secs_f64();
        self.last_step = now;
        let area = self.area();
        if self.training {
            self.pet.training = self.aim();
        }
        // le curseur est lu à chaque réveil déjà prévu (regard, curiosité) : aucun réveil en plus
        self.pet.see_cursor(platform::cursor_position());
        let out = self.pet.step(dt, &area);
        match out.action {
            Some(Fired::Shot { x, y, tx, ty }) => {
                self.world.shoot(x, y, tx, ty);
                self.wake_world();
            }
            Some(Fired::Thrown { x, y, tx, .. }) => {
                let g = self.ground();
                self.world.throw(x, y, tx, g);
                self.wake_world();
            }
            None => {}
        }
        if out.moved {
            self.move_window();
        }
        if out.overlays {
            self.ensure_scene(event_loop);
            self.draw_world();
        }
        if out.redraw {
            self.draw();
        }
        self.next_step = now + Duration::from_secs_f64(self.pet.wake_in.clamp(0.001, 3600.0));
        if let Some(s) = &mut self.stats {
            s.steps += 1;
        }
    }

    fn report_stats(&mut self) {
        let state = self.pet.state;
        let Some(s) = &mut self.stats else { return };
        let el = s.since.elapsed().as_secs_f64();
        if el >= 10.0 {
            eprintln!(
                "shiibi : {:.2} réveils/s · {:.2} pas/s · {:.2} images/s · {:.1} évts fenêtre/s · {:.1} évts périph./s · état {:?}",
                s.wakeups as f64 / el,
                s.steps as f64 / el,
                s.draws as f64 / el,
                s.window_events as f64 / el,
                s.device_events as f64 / el,
                state
            );
            *s = Stats::new();
        }
    }
}

impl ApplicationHandler<UserEvent> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        self.areas = platform::work_areas(event_loop);
        let attrs = Window::default_attributes()
            .with_title("shiibi")
            .with_decorations(false)
            .with_transparent(true)
            .with_resizable(false)
            .with_window_level(WindowLevel::AlwaysOnTop)
            .with_inner_size(LogicalSize::new(self.size, self.size))
            .with_active(false) // ne vole pas le focus à l'application en cours
            .with_visible(false);
        #[cfg(target_os = "macos")]
        let attrs = {
            use winit::platform::macos::WindowAttributesExtMacOS;
            attrs.with_has_shadow(false)
        };
        #[cfg(target_os = "windows")]
        let attrs = {
            use winit::platform::windows::WindowAttributesExtWindows;
            attrs.with_skip_taskbar(true).with_no_redirection_bitmap(true)
        };
        let window = match event_loop.create_window(attrs) {
            Ok(w) => w,
            Err(e) => {
                eprintln!("shiibi : impossible de créer la fenêtre : {e}");
                event_loop.exit();
                return;
            }
        };
        self.presenter = platform::Presenter::new(&window);
        self.window = Some(window);
        let spec = platform::MenuSpec {
            actions: self.actions_enabled(),
            skins: self.skins.iter().map(|s| s.name.clone()).collect(),
            current: self.current,
            login: settings::launch_at_login(),
        };
        self.tray = platform::Tray::new(self.proxy.clone(), UserEvent::Menu, self.skin.tray_icon(), spec);
        if self.tray.is_none() {
            eprintln!("shiibi : icône de menu indisponible (Ctrl+C pour quitter)");
        }
        self.drop_from_top();
        if let Some(w) = &self.window {
            w.set_visible(true);
        }
        if self.demo.is_some() && self.actions_enabled() {
            self.place_target(event_loop);
            self.training = true;
            self.demo = Some(Instant::now() + Duration::from_secs(8));
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        if let Some(s) = &mut self.stats {
            s.window_events += 1;
        }
        // la scène (cibles, effets) laisse passer les clics : ses événements ne concernent pas la mascotte
        if self.window.as_ref().map(|w| w.id()) != Some(id) {
            if let WindowEvent::RedrawRequested = event {
                self.draw_world();
            }
            return;
        }
        let sf = self.window.as_ref().map(|w| w.scale_factor()).unwrap_or(1.0);
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => self.draw(),
            WindowEvent::CursorMoved { position, .. } => {
                let p = position.to_logical::<f64>(sf);
                let prev = self.cursor_local.replace((p.x, p.y));
                if self.dragging {
                    if let Some((gx, gy)) = self.global_cursor() {
                        let t = self.secs();
                        if self.pet.drag_to(gx, gy, t) {
                            self.move_window();
                        }
                    }
                } else if !self.opaque_at(p.x, p.y) {
                    if platform::cursor_position().is_some() {
                        // zone transparente : laisser passer les clics vers ce qui est dessous
                        self.set_passthrough(true);
                    }
                } else if let Some((ox, oy)) = prev {
                    // survol du personnage : le va-et-vient compte comme une caresse
                    let before = self.pet.state;
                    self.pet.stroke((p.x - ox).hypot(p.y - oy));
                    if self.pet.state != before {
                        self.next_step = Instant::now();
                    }
                }
            }
            WindowEvent::CursorLeft { .. } => self.cursor_local = None,
            WindowEvent::MouseInput { state, button: MouseButton::Left, .. } => match state {
                ElementState::Pressed => {
                    let Some((lx, ly)) = self.cursor_local else { return };
                    if !self.opaque_at(lx, ly) {
                        return;
                    }
                    if let Some((gx, gy)) = self.global_cursor() {
                        self.press = Some((gx, gy));
                        self.dragging = true;
                        let t = self.secs();
                        self.pet.grab(gx, gy, t);
                        self.draw();
                        self.next_step = Instant::now();
                    }
                }
                ElementState::Released => {
                    if !self.dragging {
                        return;
                    }
                    self.dragging = false;
                    let t = self.secs();
                    let click = match (self.press.take(), self.global_cursor()) {
                        (Some((ax, ay)), Some((bx, by))) => (ax - bx).hypot(ay - by) < CLICK_SLOP,
                        _ => true,
                    };
                    self.pet.release(t);
                    // un clic : elle tire sur la cible s'il y en a une, sinon elle est contente
                    if click && !self.shoot() {
                        self.pet.poke(t);
                    }
                    self.last_step = Instant::now();
                    self.next_step = Instant::now();
                }
            },
            _ => {}
        }
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: UserEvent) {
        match event {
            UserEvent::Menu(MenuAction::Quit) => event_loop.exit(),
            UserEvent::Menu(MenuAction::ChooseSkin(i)) => {
                if i == self.current || i >= self.skins.len() {
                    if let Some(t) = &self.tray {
                        t.check_skin(self.current);
                    }
                    return;
                }
                let mut s = settings::Settings::load();
                s.skin = Some(self.skins[i].id.clone());
                s.save();
                settings::relaunch(); // le nouveau personnage se charge proprement dans un nouveau processus
            }
            UserEvent::Menu(MenuAction::ToggleLogin) => settings::set_launch_at_login(!settings::launch_at_login()),
            UserEvent::Menu(MenuAction::OpenSkinsFolder) => {
                if let Some(d) = settings::user_skins_dir() {
                    settings::open_folder(&d);
                }
            }
            UserEvent::Menu(MenuAction::CreateSkin) => {
                // l'atelier en ligne : modèle, prompts, import des planches, téléchargement en .zip
                settings::open_url(settings::ATELIER_URL);
                if let Some(d) = settings::user_skins_dir() {
                    settings::open_folder(&d);
                }
            }
            UserEvent::Menu(MenuAction::RefreshSkins) => settings::relaunch(),
            UserEvent::Menu(MenuAction::Support) => settings::open_url(settings::SUPPORT_URL),
            UserEvent::Menu(MenuAction::Reset) => {
                self.areas = platform::work_areas(event_loop);
                self.drop_from_top();
            }
            UserEvent::Menu(MenuAction::PlaceTarget) => self.place_target(event_loop),
            UserEvent::Menu(MenuAction::Grenade) => self.grenade(event_loop),
            UserEvent::Menu(MenuAction::ToggleTraining) => {
                self.training = !self.training;
                if !self.training {
                    self.pet.training = None;
                } else if self.world.targets.is_empty() {
                    self.place_target(event_loop);
                }
                self.next_step = Instant::now();
            }
            UserEvent::Menu(MenuAction::ClearTargets) => {
                self.world.clear();
                self.pet.training = None;
                self.pet.sulk();
                self.next_step = Instant::now();
                self.draw_world();
            }
            UserEvent::Menu(MenuAction::ToggleHidden) => {
                self.hidden = !self.hidden;
                if let Some(w) = &self.window {
                    w.set_visible(!self.hidden);
                }
                if let Some((w, _, _)) = &self.scene {
                    w.set_visible(!self.hidden);
                }
                if let Some(t) = &self.tray {
                    t.set_hidden(self.hidden);
                }
                self.last_step = Instant::now();
                self.next_step = Instant::now();
            }
        }
    }

    fn device_event(&mut self, _el: &ActiveEventLoop, _id: DeviceId, _event: DeviceEvent) {
        if let Some(s) = &mut self.stats {
            s.device_events += 1;
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if let Some(s) = &mut self.stats {
            s.wakeups += 1;
        }
        if self.hidden {
            // masquée : plus aucun réveil jusqu'au prochain clic dans le menu
            event_loop.set_control_flow(ControlFlow::Wait);
            return;
        }
        let now = Instant::now();
        // Le minuteur système peut réveiller quelques microsecondes trop tôt : sans
        // tolérance, la boucle se rendormirait pour presque rien, plusieurs fois de suite.
        if now + WAKE_SLACK >= self.next_step {
            self.step(now, event_loop);
        }
        if now + WAKE_SLACK >= self.world_next {
            self.step_world(now);
        }
        if let Some(at) = self.demo.filter(|at| now >= *at) {
            let _ = at;
            self.grenade(event_loop);
            self.demo = Some(now + Duration::from_secs(12));
        }
        let mut wake = self.next_step.min(self.world_next);
        if let Some(at) = self.demo {
            wake = wake.min(at);
        }

        // Survol d'une zone transparente : on suit le curseur à faible cadence, seulement
        // tant qu'il reste dans le cadre de la fenêtre, pour réactiver les clics sur le personnage.
        if self.passthrough {
            match platform::cursor_position() {
                Some((gx, gy)) => {
                    let (lx, ly) = (gx - self.pet.x, gy - self.pet.y);
                    let inside = (0.0..self.size).contains(&lx) && (0.0..self.size).contains(&ly);
                    if !inside || self.opaque_at(lx, ly) {
                        self.set_passthrough(false);
                    } else {
                        wake = wake.min(now + PASSTHROUGH_POLL);
                    }
                }
                None => self.set_passthrough(false),
            }
        }
        self.report_stats();
        if self.stats.is_some() {
            wake = wake.min(now + Duration::from_secs(10));
        }
        event_loop.set_control_flow(ControlFlow::WaitUntil(wake));
    }
}

fn new_pet(skin: &Skin, x: f64, y: f64) -> Pet {
    let mut p = Pet::with_skin(skin.body_geom, skin.anims.clone(), skin.reactions.clone(), x, y, seed());
    p.can_act = skin.has_actions && skin.has_props();
    p.muzzle = skin.muzzle;
    p.hand = skin.hand;
    p.gags = p.can_act && skin.has_gags();
    p.squash = p.gags;
    p.impact_cells = skin.impact;
    p.gag_poses = skin.gag_poses;
    p.personality = skin.personality;
    if let Some(v) = skin.walk_speed {
        p.params.walk_speed = v;
    }
    if let Some(v) = skin.sleep_after {
        p.params.sleep_after = v;
    }
    if let Some(v) = skin.jump_speed {
        p.params.jump_speed = v;
    }
    p
}

fn find_skin(arg: Option<PathBuf>) -> Option<PathBuf> {
    if let Some(p) = arg {
        return Some(p);
    }
    let mut candidates = vec![PathBuf::from("skins/default")];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("skins/default"));
            candidates.push(dir.join("../Resources/skins/default")); // paquet .app
            candidates.push(dir.join("../../skins/default")); // target/release dans le dépôt
        }
    }
    candidates.into_iter().find(|p| p.join("template.toml").is_file() || p.join("textures/body.png").is_file())
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mut skin_arg = None;
    let mut stats = false;
    let mut demo = false;
    while let Some(a) = args.next() {
        match a.as_str() {
            "--skin" => skin_arg = args.next().map(PathBuf::from),
            "--stats" => stats = true,
            "--demo" => demo = true,
            "-h" | "--help" => {
                println!("shiibi [--skin <dossier>] [--stats] [--demo]");
                return;
            }
            _ => {}
        }
    }
    // personnage : --skin, sinon celui choisi dans le menu (réglages), sinon Mochi
    let skins = settings::list_skins();
    let chosen = settings::Settings::load().skin;
    let mut current = usize::MAX;
    let skin_arg = skin_arg.or_else(|| {
        let i = chosen.and_then(|id| skins.iter().position(|s| s.id == id)).or_else(|| skins.iter().position(|s| s.id == "default"))?;
        current = i;
        Some(skins[i].dir.clone())
    });
    if current == usize::MAX {
        if let Some(a) = skin_arg.as_ref().and_then(|p| p.canonicalize().ok()) {
            current = skins.iter().position(|s| s.dir.canonicalize().ok().as_ref() == Some(&a)).unwrap_or(usize::MAX);
        }
    }
    let Some(skin) = find_skin(skin_arg) else {
        eprintln!("shiibi : skin introuvable (attendu : skins/default/textures/body.png). Utiliser --skin <dossier>.");
        std::process::exit(1);
    };
    let dir = skin;
    let skin: &'static Skin = match Skin::load(&dir) {
        Ok(s) => Box::leak(Box::new(s)),
        Err(e) => {
            eprintln!("shiibi : {e}");
            std::process::exit(1);
        }
    };
    if stats {
        eprintln!("shiibi : skin « {} » ({}) chargé, {} Ko de pixels", skin.name, dir.display(), skin.bytes() / 1024);
    }

    let mut builder = EventLoop::<UserEvent>::with_user_event();
    platform::configure_event_loop(&mut builder);
    let event_loop = match builder.build() {
        Ok(el) => el,
        Err(e) => {
            eprintln!("shiibi : {e}");
            std::process::exit(1);
        }
    };
    event_loop.set_control_flow(ControlFlow::Wait);
    // Les mouvements bruts de la souris et du clavier ne servent à rien ici et
    // réveilleraient la boucle à chaque geste de l'utilisateur.
    event_loop.listen_device_events(DeviceEvents::Never);
    let mut app = App::new(skin, skins, current, event_loop.create_proxy(), stats);
    if demo {
        app.demo = Some(Instant::now());
    }
    if let Err(e) = event_loop.run_app(&mut app) {
        eprintln!("shiibi : {e}");
    }
}
