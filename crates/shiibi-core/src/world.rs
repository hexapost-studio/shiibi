//! Le monde autour de la mascotte : cibles d'entraînement, balles, grenades et effets
//! (éclairs, étincelles, explosions, poussière). Logique pure, sans dessin : l'application
//! lit `sprites()` et affiche chaque élément avec l'image nommée.
//!
//! Sobriété : sans projectile ni effet en cours, `wake_in` est infini (seules les cibles
//! cassées demandent un réveil, pour se remettre debout).

/// Une image à afficher : nom dans la planche d'accessoires, centre en points (écran),
/// miroir horizontal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sprite {
    pub name: &'static str,
    pub x: f64,
    pub y: f64,
    pub flip: bool,
}

/// Ce qui s'est passé pendant un pas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WorldEvent {
    /// Une cible est touchée (position de l'impact) ; `broken` : ce coup l'a cassée.
    Hit { x: f64, y: f64, broken: bool },
    /// Une grenade explose (centre de l'explosion).
    Explosion { x: f64, y: f64, radius: f64 },
}

#[derive(Clone, Copy, Debug)]
pub struct Target {
    /// Milieu du pied de la cible, posé au sol.
    pub x: f64,
    pub y: f64,
    pub hits: u8,
    /// Secondes avant de se remettre debout une fois cassée.
    pub broken_for: f64,
}

/// Hauteur et demi-largeur de la cible, en points (pour viser et toucher).
pub const TARGET_H: f64 = 62.0;
pub const TARGET_HALF_W: f64 = 24.0;
/// Coups avant de casser.
pub const TARGET_HITS: u8 = 3;
const TARGET_REPAIR: f64 = 4.0;

const BULLET_SPEED: f64 = 1100.0;
const BULLET_RANGE: f64 = 900.0;
const GRAVITY: f64 = 900.0;
const FUSE: f64 = 0.55;
pub const BLAST_RADIUS: f64 = 90.0;
/// Rayon dans lequel la mascotte se protège.
pub const DUCK_RADIUS: f64 = 240.0;
/// Cadence des réveils quand quelque chose bouge (projectiles, effets).
pub const FX_HZ: f64 = 30.0;

#[derive(Clone, Copy, Debug)]
struct Bullet {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    left: f64,
}

#[derive(Clone, Copy, Debug)]
struct Grenade {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    ground: f64,
    fuse: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fx {
    Flash,
    Spark,
    Splinters,
    Explosion,
    Dust,
    /// Image d'impact plein cadre (contraste inversé, rayons), 2 images très courtes.
    Impact,
    /// Lignes de vitesse derrière la balle au départ du coup.
    SpeedLines,
    /// Onomatopée « BOUM ! » au-dessus de l'explosion (si le skin la dessine).
    Boom,
}

impl Fx {
    /// Images de l'effet et cadence.
    fn frames(self) -> (&'static [&'static str], f64) {
        match self {
            Fx::Flash => (&["flash1", "flash2", "flash3"], 24.0),
            Fx::Spark => (&["etincelle", "etincelle2"], 16.0),
            Fx::Splinters => (&["eclats", "eclats"], 8.0),
            Fx::Explosion => (&["etincelle2", "flamme", "boom", "boom", "fumee1", "fumee2", "volute"], 12.0),
            Fx::Dust => (&["poussiere1", "poussiere2", "poussiere3"], 10.0),
            Fx::Impact => (&["impact1", "impact2"], 15.0),
            Fx::SpeedLines => (&["vitesse1", "vitesse2"], 16.0),
            Fx::Boom => (&["sfx_boum", "sfx_boum", "sfx_boum", "sfx_boum", "sfx_boum"], 8.0),
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Effect {
    fx: Fx,
    x: f64,
    y: f64,
    t: f64,
    flip: bool,
}

#[derive(Clone, Debug, Default)]
pub struct World {
    pub targets: Vec<Target>,
    bullets: Vec<Bullet>,
    grenades: Vec<Grenade>,
    effects: Vec<Effect>,
    /// Tremblement d'écran restant (s) et son amplitude (points).
    shake: f64,
    shake_amp: f64,
    shake_t: f64,
}

/// Durée et amplitude du tremblement : explosion, cible cassée.
const SHAKE_BOOM: (f64, f64) = (0.45, 7.0);
const SHAKE_BREAK: (f64, f64) = (0.18, 3.0);
/// Micro-tremblement au départ du coup (caméra qui encaisse le recul).
const SHAKE_SHOT: (f64, f64) = (0.07, 1.5);

impl World {
    pub fn is_empty(&self) -> bool {
        self.targets.is_empty() && self.bullets.is_empty() && self.grenades.is_empty() && self.effects.is_empty()
    }

    /// Quelque chose bouge (il faut des réveils réguliers).
    pub fn busy(&self) -> bool {
        !(self.bullets.is_empty() && self.grenades.is_empty() && self.effects.is_empty()) || self.shake > 0.0
    }

    fn start_shake(&mut self, (secs, amp): (f64, f64)) {
        if amp >= self.shake_amp || self.shake <= 0.0 {
            self.shake_amp = amp;
        }
        self.shake = self.shake.max(secs);
        self.shake_t = 0.0;
    }

    /// Décalage d'écran du tremblement en cours (points), qui s'amortit.
    pub fn shake_offset(&self) -> (f64, f64) {
        if self.shake <= 0.0 {
            return (0.0, 0.0);
        }
        let k = self.shake_amp * (self.shake / SHAKE_BOOM.0).min(1.0);
        let t = self.shake_t * 38.0;
        ((t * 1.7).sin() * k, (t * 2.3 + 1.0).cos() * k * 0.6)
    }

    pub fn add_target(&mut self, x: f64, ground: f64) {
        self.targets.push(Target { x, y: ground, hits: 0, broken_for: 0.0 });
    }

    pub fn clear(&mut self) {
        *self = World::default();
    }

    /// Point visé sur la cible la plus proche de x (centre des anneaux).
    pub fn aim_point(&self, x: f64) -> Option<(f64, f64)> {
        self.targets
            .iter()
            .filter(|t| t.hits < TARGET_HITS)
            .min_by(|a, b| (a.x - x).abs().total_cmp(&(b.x - x).abs()))
            .map(|t| (t.x, t.y - TARGET_H * 0.62))
    }

    /// Un coup de feu part de (x, y) vers (tx, ty).
    pub fn shoot(&mut self, x: f64, y: f64, tx: f64, ty: f64) {
        let (dx, dy) = (tx - x, ty - y);
        let d = dx.hypot(dy).max(1.0);
        self.bullets.push(Bullet { x, y, vx: dx / d * BULLET_SPEED, vy: dy / d * BULLET_SPEED, left: BULLET_RANGE });
        self.effects.push(Effect { fx: Fx::Flash, x: x + dx.signum() * 14.0, y, t: 0.0, flip: dx < 0.0 });
        self.effects.push(Effect { fx: Fx::SpeedLines, x: x + dx.signum() * 70.0, y, t: 0.0, flip: dx < 0.0 });
        self.start_shake(SHAKE_SHOT);
    }

    /// Une grenade lancée de (x, y) qui doit tomber en (tx, ground).
    pub fn throw(&mut self, x: f64, y: f64, tx: f64, ground: f64) {
        let dx = tx - x;
        let t = (dx.abs() / 320.0).clamp(0.55, 1.4);
        let vy = ((ground - 6.0 - y) - 0.5 * GRAVITY * t * t) / t;
        self.grenades.push(Grenade { x, y, vx: dx / t, vy, ground, fuse: None });
    }

    /// Avance de `dt` secondes. Renvoie les événements et si l'image a changé.
    pub fn step(&mut self, dt: f64) -> (Vec<WorldEvent>, bool) {
        let mut events = Vec::new();
        let mut changed = self.busy();
        let dt = dt.clamp(0.0, 0.25);
        if self.shake > 0.0 {
            self.shake = (self.shake - dt).max(0.0);
            self.shake_t += dt;
            changed = true;
        }

        for t in &mut self.targets {
            if t.hits >= TARGET_HITS {
                t.broken_for -= dt;
                if t.broken_for <= 0.0 {
                    t.hits = 0;
                    changed = true;
                }
            }
        }

        // balles : avancent en ligne droite, touchent la première cible traversée
        let mut i = 0;
        while i < self.bullets.len() {
            let b = self.bullets[i];
            let (nx, ny) = (b.x + b.vx * dt, b.y + b.vy * dt);
            let mut hit = None;
            for (k, t) in self.targets.iter().enumerate() {
                if t.hits >= TARGET_HITS {
                    continue;
                }
                let crossed = (b.x - t.x).signum() != (nx - t.x).signum() || (nx - t.x).abs() <= TARGET_HALF_W;
                if crossed && (ny - (t.y - TARGET_H * 0.6)).abs() <= TARGET_H * 0.45 {
                    hit = Some(k);
                    break;
                }
            }
            if let Some(k) = hit {
                let t = &mut self.targets[k];
                t.hits += 1;
                let (hx, hy) = (t.x, ny);
                let broken = t.hits >= TARGET_HITS;
                if broken {
                    t.broken_for = TARGET_REPAIR;
                    let ty = t.y - TARGET_H * 0.5;
                    self.effects.push(Effect { fx: Fx::Impact, x: hx, y: ty, t: 0.0, flip: false });
                    self.effects.push(Effect { fx: Fx::Splinters, x: hx, y: ty, t: 0.0, flip: false });
                    self.start_shake(SHAKE_BREAK);
                }
                self.effects.push(Effect { fx: Fx::Spark, x: hx, y: hy, t: 0.0, flip: false });
                events.push(WorldEvent::Hit { x: hx, y: hy, broken });
                self.bullets.swap_remove(i);
                continue;
            }
            let b = &mut self.bullets[i];
            b.x = nx;
            b.y = ny;
            b.left -= BULLET_SPEED * dt;
            if b.left <= 0.0 {
                self.bullets.swap_remove(i);
            } else {
                i += 1;
            }
        }

        // grenades : vol balistique, rebond mou, mèche, explosion
        let mut i = 0;
        while i < self.grenades.len() {
            let g = &mut self.grenades[i];
            match g.fuse {
                None => {
                    g.vy += GRAVITY * dt;
                    g.x += g.vx * dt;
                    g.y += g.vy * dt;
                    if g.y >= g.ground - 6.0 && g.vy > 0.0 {
                        g.y = g.ground - 6.0;
                        g.vx *= 0.25;
                        g.fuse = Some(FUSE);
                        let (x, y) = (g.x, g.ground - 8.0);
                        self.effects.push(Effect { fx: Fx::Dust, x, y, t: 0.0, flip: false });
                    }
                }
                Some(f) => {
                    g.x += g.vx * dt;
                    g.vx *= 0.2f64.powf(dt);
                    let f = f - dt;
                    if f <= 0.0 {
                        let (x, y) = (g.x, g.ground - 34.0);
                        self.grenades.swap_remove(i);
                        self.explode(x, y, &mut events);
                        continue;
                    }
                    g.fuse = Some(f);
                }
            }
            i += 1;
        }

        // effets : avancent puis disparaissent
        for e in &mut self.effects {
            e.t += dt;
        }
        self.effects.retain(|e| {
            let (f, fps) = e.fx.frames();
            e.t * fps < f.len() as f64
        });
        (events, changed)
    }

    fn explode(&mut self, x: f64, y: f64, events: &mut Vec<WorldEvent>) {
        // l'image d'impact passe devant tout le reste, puis l'explosion
        self.effects.push(Effect { fx: Fx::Explosion, x, y, t: 0.0, flip: false });
        self.effects.push(Effect { fx: Fx::Boom, x, y: y - 95.0, t: 0.0, flip: false });
        self.effects.push(Effect { fx: Fx::Impact, x, y, t: 0.0, flip: false });
        self.start_shake(SHAKE_BOOM);
        for t in &mut self.targets {
            if t.hits < TARGET_HITS && (t.x - x).abs() <= BLAST_RADIUS + TARGET_HALF_W {
                t.hits = TARGET_HITS;
                t.broken_for = TARGET_REPAIR;
                let tx = t.x;
                let ty = t.y - TARGET_H * 0.5;
                self.effects.push(Effect { fx: Fx::Splinters, x: tx, y: ty, t: 0.0, flip: false });
            }
        }
        events.push(WorldEvent::Explosion { x, y, radius: BLAST_RADIUS });
    }

    /// Secondes avant le prochain changement.
    pub fn wake_in(&self) -> f64 {
        if self.busy() {
            return 1.0 / FX_HZ;
        }
        self.targets
            .iter()
            .filter(|t| t.hits >= TARGET_HITS)
            .map(|t| t.broken_for.max(1e-3))
            .fold(f64::INFINITY, f64::min)
    }

    /// Ce qu'il faut afficher, du fond vers l'avant.
    pub fn sprites(&self) -> Vec<Sprite> {
        let mut v = Vec::with_capacity(self.targets.len() + self.bullets.len() + self.grenades.len() + self.effects.len());
        for t in &self.targets {
            let name = match t.hits {
                0 => "cible",
                h if h < TARGET_HITS => "cible_trouee",
                _ => "cible_cassee",
            };
            v.push(Sprite { name, x: t.x, y: t.y - TARGET_H / 2.0, flip: false });
        }
        for g in &self.grenades {
            v.push(Sprite { name: "grenade", x: g.x, y: g.y, flip: g.vx < 0.0 });
        }
        for b in &self.bullets {
            v.push(Sprite { name: "balle", x: b.x, y: b.y, flip: b.vx < 0.0 });
        }
        for e in &self.effects {
            let (f, fps) = e.fx.frames();
            let k = ((e.t * fps) as usize).min(f.len() - 1);
            v.push(Sprite { name: f[k], x: e.x, y: e.y, flip: e.flip });
        }
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(w: &mut World, secs: f64) -> Vec<WorldEvent> {
        let mut all = Vec::new();
        let mut t = 0.0;
        while t < secs {
            all.extend(w.step(1.0 / 60.0).0);
            t += 1.0 / 60.0;
        }
        all
    }

    #[test]
    fn la_balle_touche_puis_casse_la_cible() {
        let mut w = World::default();
        w.add_target(400.0, 800.0);
        let (tx, ty) = w.aim_point(100.0).unwrap();
        for k in 1..=3u8 {
            w.shoot(100.0, ty - 4.0, tx, ty);
            let ev = run(&mut w, 0.6);
            assert!(ev.iter().any(|e| matches!(e, WorldEvent::Hit { .. })), "tir {k}");
            assert_eq!(w.targets[0].hits, k);
        }
        assert!(w.aim_point(100.0).is_none(), "cassée : plus rien à viser");
        assert!(w.sprites().iter().any(|s| s.name == "cible_cassee"));
        run(&mut w, 5.0);
        assert_eq!(w.targets[0].hits, 0, "la cible se remet debout");
        assert!(!w.busy());
        assert!(w.wake_in().is_infinite(), "au repos : aucun réveil");
    }

    #[test]
    fn la_balle_perdue_disparait() {
        let mut w = World::default();
        w.shoot(100.0, 700.0, 50.0, 700.0);
        assert!(w.busy());
        run(&mut w, 1.5);
        assert!(!w.busy());
    }

    #[test]
    fn la_grenade_tombe_explose_et_casse_la_cible() {
        let mut w = World::default();
        w.add_target(500.0, 800.0);
        w.throw(200.0, 740.0, 480.0, 800.0);
        let ev = run(&mut w, 3.0);
        let boom = ev.iter().find_map(|e| match e {
            WorldEvent::Explosion { x, .. } => Some(*x),
            _ => None,
        });
        let bx = boom.expect("explosion");
        assert!((bx - 480.0).abs() < 40.0, "tombe près du point visé : {bx}");
        assert!(w.targets[0].hits >= TARGET_HITS);
        assert!(!w.busy(), "effets terminés");
        assert_eq!(w.shake_offset(), (0.0, 0.0), "le tremblement est fini");
    }

    #[test]
    fn les_effets_s_enchainent() {
        let mut w = World::default();
        w.throw(0.0, 700.0, 200.0, 760.0);
        let mut names = Vec::new();
        for _ in 0..240 {
            w.step(1.0 / 60.0);
            for s in w.sprites() {
                if names.last() != Some(&s.name) {
                    names.push(s.name);
                }
            }
        }
        for n in ["grenade", "poussiere1", "impact1", "boom", "fumee2"] {
            assert!(names.contains(&n), "{n} dans {names:?}");
        }
    }

    #[test]
    fn l_explosion_fait_trembler_l_ecran() {
        let mut w = World::default();
        w.throw(0.0, 700.0, 200.0, 760.0);
        let mut max = 0.0f64;
        for _ in 0..180 {
            w.step(1.0 / 60.0);
            let (x, y) = w.shake_offset();
            max = max.max(x.abs().max(y.abs()));
        }
        assert!(max > 2.0, "tremblement {max}");
        assert!(!w.busy());
    }
}
