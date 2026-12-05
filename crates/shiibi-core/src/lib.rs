//! Cœur du moteur : géométrie, physique, machine à états, visage et réactions d'une mascotte.
//!
//! Aucune dépendance système : tout se teste avec des écrans simulés.
//! Unités : points logiques (coordonnées écran, origine en haut à gauche), secondes.
//!
//! Principe de sobriété : `Pet::step` renvoie dans `wake_in` le délai avant le
//! prochain calcul utile. La boucle de l'application dort jusque-là. Le visage
//! (clignement, regard, expressions) se cale sur ces réveils au lieu d'en ajouter.

mod rng;
pub mod world;
pub use rng::Rng;

/// Rectangle en points logiques.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    pub const fn new(x: f64, y: f64, w: f64, h: f64) -> Self {
        Self { x, y, w, h }
    }
    pub fn right(&self) -> f64 {
        self.x + self.w
    }
    pub fn bottom(&self) -> f64 {
        self.y + self.h
    }
    pub fn contains(&self, px: f64, py: f64) -> bool {
        px >= self.x && px < self.right() && py >= self.y && py < self.bottom()
    }
    /// Distance au carré d'un point au rectangle (0 si dedans).
    pub fn dist2(&self, px: f64, py: f64) -> f64 {
        let dx = (self.x - px).max(0.0).max(px - self.right());
        let dy = (self.y - py).max(0.0).max(py - self.bottom());
        dx * dx + dy * dy
    }
}

/// Choisit la zone de travail qui contient le point, sinon la plus proche.
pub fn pick_area(areas: &[Rect], px: f64, py: f64) -> Option<Rect> {
    areas
        .iter()
        .copied()
        .min_by(|a, b| a.dist2(px, py).total_cmp(&b.dist2(px, py)))
}

macro_rules! named_enum {
    ($(#[$m:meta])* $name:ident { $($v:ident = $s:literal),* $(,)? }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum $name { $($v),* }
        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$v),*];
            /// Nom utilisé dans template.toml.
            pub fn name(self) -> &'static str {
                match self { $($name::$v => $s),* }
            }
            pub fn from_name(s: &str) -> Option<Self> {
                match s { $($s => Some($name::$v),)* _ => None }
            }
        }
    };
}

named_enum!(
    /// États du corps. Chaque état a son animation dans le template (`[states.<nom>]`).
    State {
        Idle = "idle",
        Walk = "walk",
        Sit = "sit",
        Sleep = "sleep",
        Grab = "grab",
        Fall = "fall",
        Land = "land",
        Jump = "jump",
        Happy = "happy",
        Petted = "petted",
        Shoot = "shoot",
        Throw = "throw",
        Duck = "duck",
        // ko : assommée après une grosse chute ; soot : noircie par une explosion (gags)
        Ko = "ko",
        Soot = "soot",
        // geste signature du personnage (`[personality]` du template)
        Quirk = "quirk",
    }
);

named_enum!(
    /// Expressions du calque visage (une ligne de face.png chacune).
    Expr {
        Neutral = "neutral",
        Blink = "blink",
        Smile = "smile",
        Surprised = "surprised",
        Puffed = "puffed",
        Sad = "sad",
        Curious = "curious",
        Sleepy = "sleepy",
        Happy = "happy",
        Pout = "pout",
    }
);

named_enum!(
    /// Émotes affichées au-dessus de la tête. `Zzz` a trois images (zzz1 à zzz3).
    Emote {
        Heart = "heart",
        Anger = "anger",
        Sweat = "sweat",
        Alert = "alert",
        Question = "question",
        Zzz = "zzz",
        Sparkle = "sparkle",
        Note = "note",
    }
);

named_enum!(
    /// Événements qui déclenchent une réaction (`[reactions]` du template).
    Event {
        Idle = "idle",
        Walk = "walk",
        Sit = "sit",
        Sleep = "sleep",
        Grab = "grab",
        GrabLong = "grab_long",
        Fall = "fall",
        Land = "land",
        Jump = "jump",
        Happy = "happy",
        Petted = "petted",
        CursorNear = "cursor_near",
        Woken = "woken",
        Shoot = "shoot",
        Throw = "throw",
        Duck = "duck",
        Ko = "ko",
        Soot = "soot",
        Quirk = "quirk",
    }
);

/// Animation d'un état : indices dans la grille du corps, cadence, boucle.
#[derive(Clone, Debug, PartialEq)]
pub struct Anim {
    pub frames: Vec<u16>,
    pub fps: f64,
    pub looping: bool,
}

impl Anim {
    pub fn new(frames: &[u16], fps: f64, looping: bool) -> Self {
        Self { frames: if frames.is_empty() { vec![0] } else { frames.to_vec() }, fps: fps.max(0.05), looping }
    }
}

/// Animations de tous les états.
#[derive(Clone, Debug)]
pub struct Anims([Anim; State::ALL.len()]);

impl Anims {
    pub fn get(&self, s: State) -> &Anim {
        &self.0[s as usize]
    }
    pub fn set(&mut self, s: State, a: Anim) {
        self.0[s as usize] = a;
    }
}

impl Default for Anims {
    /// Table du skin par défaut (identique à skins/default/template.toml).
    fn default() -> Self {
        Self([
            Anim::new(&[0, 1, 2, 1], 4.0, false),                   // idle : une respiration puis pause
            Anim::new(&[8, 9, 10, 11, 12, 13, 14, 15], 10.0, true), // walk
            Anim::new(&[16, 17], 0.5, true),                        // sit
            Anim::new(&[40, 41], 1.0, true),                        // sleep
            Anim::new(&[24, 25, 26, 27], 6.0, true),                // grab
            Anim::new(&[32, 33], 10.0, true),                       // fall
            Anim::new(&[34, 35, 36], 12.0, false),                  // land
            Anim::new(&[37, 38], 10.0, false),                      // jump
            Anim::new(&[18, 19, 19, 20], 10.0, false),              // happy
            Anim::new(&[48, 49], 3.0, true),                        // petted
            // actions (tir, lancer, se protéger) : seulement si le skin les dessine
            // (`Skin::has_actions`) ; sinon la pose d'attente
            Anim::new(&[0], 8.0, false), // shoot
            Anim::new(&[0], 8.0, false), // throw
            Anim::new(&[0], 1.0, true),  // duck
            Anim::new(&[0], 1.0, true),  // ko
            Anim::new(&[0], 1.0, true),  // soot
            Anim::new(&[0], 4.0, false), // quirk : seulement si le skin le dessine
        ])
    }
}

/// Réaction à un événement : expression du visage et émote éventuelle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reaction {
    pub face: Expr,
    pub emote: Option<Emote>,
    /// Durée d'affichage de l'émote (s).
    pub emote_secs: f64,
}

impl Reaction {
    pub const fn new(face: Expr, emote: Option<Emote>) -> Self {
        Self { face, emote, emote_secs: 1.6 }
    }
}

/// Réactions de tous les événements, plus les réglages associés.
#[derive(Clone, Debug)]
pub struct Reactions {
    table: [Reaction; Event::ALL.len()],
    /// Secondes de saisie avant de bouder.
    pub grab_long_after: f64,
    /// Distance (points) au visage sous laquelle le curseur intrigue la mascotte.
    pub cursor_near_radius: f64,
}

impl Reactions {
    pub fn get(&self, e: Event) -> Reaction {
        self.table[e as usize]
    }
    pub fn set(&mut self, e: Event, r: Reaction) {
        self.table[e as usize] = r;
    }
}

impl Default for Reactions {
    fn default() -> Self {
        use Emote as M;
        use Expr as E;
        let r = Reaction::new;
        Self {
            table: [
                r(E::Neutral, None),             // idle
                r(E::Neutral, None),             // walk
                r(E::Smile, None),               // sit
                r(E::Blink, Some(M::Zzz)),       // sleep
                r(E::Surprised, Some(M::Sweat)), // grab
                r(E::Puffed, Some(M::Anger)),    // grab_long
                r(E::Surprised, None),           // fall
                r(E::Blink, None),               // land
                r(E::Happy, None),               // jump
                r(E::Happy, Some(M::Note)),      // happy
                r(E::Happy, Some(M::Heart)),     // petted
                r(E::Curious, None),             // cursor_near
                r(E::Surprised, Some(M::Alert)), // woken
                r(E::Neutral, None),             // shoot
                r(E::Neutral, None),             // throw
                r(E::Surprised, Some(M::Sweat)), // duck
                r(E::Sad, None),                 // ko
                r(E::Surprised, None),           // soot
                r(E::Happy, Some(M::Sparkle)),   // quirk
            ],
            grab_long_after: 3.0,
            cursor_near_radius: 140.0,
        }
    }
}

/// Paramètres physiques et comportementaux (valeurs du template par défaut).
#[derive(Clone, Copy, Debug)]
pub struct Params {
    pub gravity: f64,
    pub max_fall_speed: f64,
    pub bounce: f64,
    /// Fraction de vitesse horizontale conservée par seconde en vol.
    pub air_keep_per_s: f64,
    pub walk_speed: f64,
    /// Fréquence de mise à jour de la position en marche (Hz).
    pub walk_hz: f64,
    /// Secondes sans interaction avant de s'endormir.
    pub sleep_after: f64,
    pub max_throw_speed: f64,
    /// Vitesse verticale d'un saut (double-clic), en points/s.
    pub jump_speed: f64,
    /// Délai maximal entre deux clics pour un double-clic (s).
    pub double_click: f64,
    /// Distance de caresse (points de survol sur le personnage) qui déclenche le câlin.
    pub pet_distance: f64,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            gravity: 900.0,
            max_fall_speed: 1400.0,
            bounce: 0.25,
            air_keep_per_s: 0.35,
            walk_speed: 40.0,
            walk_hz: 10.0, // calé sur la cadence d'animation : un seul réveil pour bouger et changer d'image
            sleep_after: 180.0,
            max_throw_speed: 2500.0,
            jump_speed: 430.0,
            double_click: 0.35,
            pet_distance: 180.0,
        }
    }
}

/// Caractère du personnage : ce qu'il choisit de faire quand on le laisse tranquille
/// (`[personality]` du template). Les poids sont relatifs, pas forcément de somme 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Personality {
    /// Poids de chaque choix à la fin d'une pause : marcher, s'asseoir, sautiller de joie,
    /// faire son geste signature, rester encore debout.
    pub walk: f64,
    pub sit: f64,
    pub happy: f64,
    pub quirk: f64,
    pub stay: f64,
    /// Durées (min, max) en secondes : pause debout, balade, temps assis.
    pub idle_secs: (f64, f64),
    pub walk_secs: (f64, f64),
    pub sit_secs: (f64, f64),
    /// Nombre de fois que le geste signature est joué d'affilée.
    pub quirk_loops: u32,
}

impl Default for Personality {
    fn default() -> Self {
        Self {
            walk: 0.55,
            sit: 0.2,
            happy: 0.0,
            quirk: 0.0,
            stay: 0.25,
            idle_secs: (2.0, 6.0),
            walk_secs: (2.0, 7.0),
            sit_secs: (6.0, 20.0),
            quirk_loops: 1,
        }
    }
}

impl Personality {
    /// Choix pondéré pour un tirage `r` dans [0, 1).
    pub fn choose(&self, r: f64) -> State {
        let w = [self.walk, self.sit, self.happy, self.quirk, self.stay].map(|v| v.max(0.0));
        let total: f64 = w.iter().sum();
        if total <= 0.0 {
            return State::Idle;
        }
        let mut x = r * total;
        for (i, s) in [State::Walk, State::Sit, State::Happy, State::Quirk, State::Idle].into_iter().enumerate() {
            if x < w[i] {
                return s;
            }
            x -= w[i];
        }
        State::Idle
    }
}

/// Géométrie du sprite affiché, en points, relative au coin de la fenêtre.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub w: f64,
    pub h: f64,
    /// Ordonnée des pieds (point posé au sol).
    pub feet_y: f64,
    /// Bords gauche/droit du corps (collision avec les murs).
    pub left: f64,
    pub right: f64,
    /// Haut du corps (collision avec le plafond).
    pub top: f64,
}

/// Ce que montre le visage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Look {
    pub expr: Expr,
    /// Direction du regard dans le repère du sprite : -1 arrière, 0 face, 1 avant.
    pub gaze: i8,
}

/// Émote visible et son image (0 pour toutes sauf `Zzz` : 0 à 2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EmoteShown {
    pub emote: Emote,
    pub frame: u8,
}

/// Ce que l'application doit faire après un pas de simulation.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StepOut {
    /// La fenêtre doit être déplacée en (pet.x, pet.y).
    pub moved: bool,
    /// L'image affichée a changé (corps, visage, émote ou orientation).
    pub redraw: bool,
    /// Une action vient d'avoir lieu (coup de feu, objet lâché) : l'application la
    /// transmet au monde (`world::World`).
    pub action: Option<Fired>,
    /// Les pièces de gag (`Pet::overlays`) sont à redessiner.
    pub overlays: bool,
}

/// Action déclenchée par la mascotte, en coordonnées écran (points).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fired {
    /// Tir : départ (bouche du canon) et cible visée.
    Shot { x: f64, y: f64, tx: f64, ty: f64 },
    /// Lancer : départ (main) et point d'arrivée visé au sol.
    Thrown { x: f64, y: f64, tx: f64, ty: f64 },
}

/// Gag visuel de comédie d'anime en cours, dessiné autour de la mascotte (dans la scène).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gag {
    /// « PAN ! » au départ du coup.
    Shot,
    /// « HOP ! » au lancer.
    Toss,
    /// Cible cassée : lignes de concentration, paillettes, « TA-DAM ! ».
    Victory,
    /// Explosion trop proche : suie, âme qui s'échappe, fumée.
    Soot,
    /// Grosse chute : étoiles qui tournent, « PAF ! ».
    Ko,
    /// Sursaut : traits de choc et grosse goutte.
    Startled,
    /// Boude (on a rangé ses cibles) : nuage et rideau de déprime.
    Sulk,
}

/// Cases du corps des poses de gag : la pose remplace l'animation le temps du gag.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GagPoses {
    /// Salut après une cible cassée.
    pub victory: Option<u16>,
    /// Sursaut (réveil en fanfare, grenade qui glisse des mains).
    pub startled: Option<u16>,
    /// Colère quand on range ses cibles (à la place de la déprime).
    pub sulk: Option<u16>,
}

/// Délai avant la pose de victoire : le bond de joie se joue d'abord.
const VICTORY_POSE_AFTER: f64 = 0.3;

/// Pièce de gag à dessiner : nom d'accessoire, centre en coordonnées écran (points).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Overlay {
    pub name: &'static str,
    pub x: f64,
    pub y: f64,
    pub flip: bool,
    /// Derrière tout le reste (lignes de concentration, paillettes).
    pub back: bool,
}

/// Impulsion de squash & stretch : amplitude (> 0 écrase, < 0 étire), fréquence du rebond
/// (Hz, 0 = simple retour), durée (s) et recul horizontal (points, sens du regard).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pop {
    t: f64,
    dur: f64,
    amp: f64,
    hz: f64,
    dx: f64,
}

/// Déformation du corps à afficher : échelles autour des pieds et décalage horizontal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Squash {
    pub sx: f64,
    pub sy: f64,
    pub dx: f64,
}

impl Squash {
    pub const NONE: Squash = Squash { sx: 1.0, sy: 1.0, dx: 0.0 };
}

/// Cadence d'affichage pendant une déformation (60 images/s, comme une chute).
const POP_DT: f64 = 1.0 / 60.0;
/// Étirement maximal en vol (proportion de la hauteur).
const AIR_STRETCH: f64 = 0.14;

/// Durée de l'image d'impact (silhouette) au départ du coup.
const IMPACT_SECS: f64 = 0.09;
/// Vitesse de chute (points/s) au premier contact au-delà de laquelle elle s'assomme.
const KO_SPEED: f64 = 900.0;
/// Rayon (points) où l'explosion la noircit au lieu de la faire se protéger.
const SOOT_RADIUS: f64 = 110.0;
/// Descente de la tête (points) dans les poses assises ou allongées.
const LOW_HEAD: f64 = 28.0;
/// Cadence des gags animés (étoiles, lignes, veine).
const GAG_HZ: f64 = 8.0;

/// Position (dans l'animation) de l'image où part le coup ou l'objet.
const ACTION_FRAME: usize = 2;

const FALL_DT: f64 = 1.0 / 60.0;
const BLINK_SECS: f64 = 0.14;

#[derive(Clone, Debug)]
pub struct Pet {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub facing_right: bool,
    pub state: State,
    pub frame: u16,
    pub body: Body,
    pub params: Params,
    pub personality: Personality,
    pub anims: Anims,
    pub reactions: Reactions,
    /// Secondes avant le prochain pas utile (la boucle peut dormir d'ici là).
    pub wake_in: f64,
    anim_t: f64,
    hold: f64,
    timer: f64,
    since_poke: f64,
    grab_off: (f64, f64),
    drag_last: Option<(f64, f64, f64)>,
    grab_t: f64,
    /// Expression imposée pour quelques secondes (réveil en sursaut…).
    face_for: Option<(Expr, f64)>,
    emote: Option<(Emote, f64)>,
    next_blink: f64,
    blink: f64,
    cursor: Option<(f64, f64)>,
    stroke: f64,
    last_click: f64,
    /// Cible de l'action en cours (tir ou lancer) et action déjà partie ?
    aim: Option<(f64, f64, bool)>,
    /// Bouche du canon et main de lancer, en points dans le sprite tourné vers la droite.
    pub muzzle: (f64, f64),
    pub hand: (f64, f64),
    /// Entraînement : cible sur laquelle la mascotte tire d'elle-même de temps en temps.
    pub training: Option<(f64, f64)>,
    /// Le skin dessine les actions (sinon `shoot_at`/`throw_at` ne font rien).
    pub can_act: bool,
    /// Le skin a les pièces de gag (comédie d'anime).
    pub gags: bool,
    /// Cases du corps des images d'impact (tir, lancer).
    pub impact_cells: Option<(u16, u16)>,
    /// Poses de gag du corps (victoire, sursaut, colère), si le skin les dessine.
    pub gag_poses: GagPoses,
    /// Une pose de gag remplace l'image de l'animation.
    posed: bool,
    /// Probabilité de rater son lancer (la grenade tombe à ses pieds), avec les gags.
    pub fumble_chance: f64,
    gag: Option<(Gag, f64, f64)>,
    pop: Option<Pop>,
    /// Arrêt sur image (hit-stop) restant : l'animation est figée.
    hitstop: f64,
    /// Squash & stretch activé (skins à gags ; désactivable).
    pub squash: bool,
    impact: f64,
    hard_fall: bool,
    cheer: bool,
    rng: Rng,
}

impl Pet {
    pub fn new(body: Body, x: f64, y: f64, seed: u64) -> Self {
        Self::with_skin(body, Anims::default(), Reactions::default(), x, y, seed)
    }

    pub fn with_skin(body: Body, anims: Anims, reactions: Reactions, x: f64, y: f64, seed: u64) -> Self {
        let mut p = Self {
            x,
            y,
            vx: 0.0,
            vy: 0.0,
            facing_right: true,
            state: State::Fall,
            frame: anims.get(State::Fall).frames[0],
            body,
            params: Params::default(),
            personality: Personality::default(),
            anims,
            reactions,
            wake_in: 0.0,
            anim_t: 0.0,
            hold: 0.0,
            timer: 0.0,
            since_poke: 0.0,
            grab_off: (0.0, 0.0),
            drag_last: None,
            grab_t: 0.0,
            face_for: None,
            emote: None,
            next_blink: 3.0,
            blink: 0.0,
            cursor: None,
            stroke: 0.0,
            last_click: f64::NEG_INFINITY,
            aim: None,
            muzzle: (112.0, 52.0),
            hand: (84.0, 40.0),
            training: None,
            can_act: false,
            gags: false,
            impact_cells: None,
            gag_poses: GagPoses::default(),
            posed: false,
            fumble_chance: 0.25,
            gag: None,
            pop: None,
            hitstop: 0.0,
            squash: false,
            impact: 0.0,
            hard_fall: false,
            cheer: false,
            rng: Rng::new(seed),
        };
        p.enter(State::Fall);
        p
    }

    pub fn feet(&self) -> f64 {
        self.y + self.body.feet_y
    }

    fn on_ground(&self, area: &Rect) -> bool {
        (self.feet() - area.bottom()).abs() < 0.5
    }

    fn anim(&self) -> &Anim {
        self.anims.get(self.state)
    }

    fn enter(&mut self, s: State) {
        self.state = s;
        self.anim_t = 0.0;
        self.hold = 0.0;
        self.frame = self.anims.get(s).frames[0];
        match s {
            State::Idle => {
                let (a, b) = self.personality.idle_secs;
                self.timer = self.rng.range(a, b);
            }
            State::Walk => {
                let (a, b) = self.personality.walk_secs;
                self.timer = self.rng.range(a, b);
                self.facing_right = self.rng.chance(0.5);
            }
            State::Sit => {
                let (a, b) = self.personality.sit_secs;
                self.timer = self.rng.range(a, b);
            }
            State::Quirk => {
                let a = self.anims.get(State::Quirk);
                self.timer = a.frames.len() as f64 / a.fps * self.personality.quirk_loops.max(1) as f64;
            }
            State::Petted => self.timer = 2.0,
            State::Duck => self.timer = 1.4,
            State::Ko => self.timer = 2.0,
            State::Soot => self.timer = 2.6,
            State::Grab => self.grab_t = 0.0,
            _ => {}
        }
        match s {
            State::Petted => self.pop(0.06, 2.0, 0.5, 0.0),
            State::Duck => self.pop(0.16, 0.0, 0.22, 0.0),
            State::Soot => self.pop(0.26, 2.5, 0.4, 0.0),
            State::Grab => self.pop(-0.1, 3.0, 0.35, 0.0),
            _ => {}
        }
        let ev = match s {
            State::Grab => Some(Event::Grab),
            State::Happy => Some(Event::Happy),
            State::Petted => Some(Event::Petted),
            State::Jump => Some(Event::Jump),
            State::Shoot => Some(Event::Shoot),
            State::Throw => Some(Event::Throw),
            State::Duck => Some(Event::Duck),
            State::Ko => Some(Event::Ko),
            State::Soot => Some(Event::Soot),
            State::Quirk => Some(Event::Quirk),
            _ => None,
        };
        if let Some(ev) = ev {
            self.react(ev);
        } else if !matches!(s, State::Fall | State::Land) {
            // la sueur de la saisie ou la note de joie ne survivent pas à un changement d'activité
            self.emote = None;
        }
    }

    /// Affiche l'émote liée à l'événement (l'expression suit l'état, voir `look`).
    fn react(&mut self, ev: Event) {
        let r = self.reactions.get(ev);
        if let Some(m) = r.emote {
            self.emote = Some((m, r.emote_secs));
        }
    }

    // ------------------------------------------------------------------ interactions

    /// Clic sans glisser. Un clic rend la mascotte joyeuse (ou la réveille),
    /// un double-clic la fait sauter. `now` en secondes.
    pub fn poke(&mut self, now: f64) {
        self.since_poke = 0.0;
        let double = now - self.last_click <= self.params.double_click;
        self.last_click = if double { f64::NEG_INFINITY } else { now };
        match self.state {
            State::Sleep => {
                self.enter(State::Idle);
                let r = self.reactions.get(Event::Woken);
                self.face_for = Some((r.face, 1.2));
                self.react(Event::Woken);
                self.start_gag(Gag::Startled, 1.0);
                self.pop(-0.12, 3.0, 0.4, 0.0);
            }
            State::Jump => {}
            _ if double => self.jump(),
            _ => self.enter(State::Happy),
        }
        self.wake_in = 0.0;
    }

    /// Petit saut sur place, dans le sens du regard.
    pub fn jump(&mut self) {
        self.vy = -self.params.jump_speed;
        self.vx = if self.facing_right { 40.0 } else { -40.0 };
        self.enter(State::Jump);
        self.wake_in = 0.0;
    }

    fn ready(&self) -> bool {
        self.can_act && matches!(self.state, State::Idle | State::Walk | State::Sit | State::Happy | State::Petted | State::Quirk)
    }

    /// Tire vers le point (tx, ty), en coordonnées écran. Renvoie faux si elle ne peut pas
    /// (en l'air, tenue, endormie, ou skin sans actions).
    pub fn shoot_at(&mut self, tx: f64, ty: f64) -> bool {
        self.act(State::Shoot, tx, ty)
    }

    /// Lance un objet (grenade) vers le point (tx, ty) au sol.
    pub fn throw_at(&mut self, tx: f64, ty: f64) -> bool {
        self.act(State::Throw, tx, ty)
    }

    fn act(&mut self, s: State, tx: f64, ty: f64) -> bool {
        if !self.ready() {
            return false;
        }
        let cx = self.x + (self.body.left + self.body.right) / 2.0;
        self.facing_right = tx >= cx;
        self.since_poke = 0.0;
        self.aim = Some((tx, ty, false));
        self.enter(s);
        self.wake_in = 0.0;
        true
    }

    /// Une explosion à (ex, ey) : la mascotte se protège si elle est assez près.
    pub fn blast(&mut self, ex: f64, ey: f64, radius: f64) {
        if !self.can_act || !matches!(self.state, State::Idle | State::Walk | State::Sit | State::Happy | State::Petted | State::Duck | State::Quirk) {
            return;
        }
        let cx = self.x + (self.body.left + self.body.right) / 2.0;
        let d2 = (cx - ex).powi(2) + (self.feet() - 30.0 - ey).powi(2);
        if self.gags && d2 <= SOOT_RADIUS * SOOT_RADIUS {
            self.enter(State::Soot);
            self.start_gag(Gag::Soot, 2.6);
            self.wake_in = 0.0;
        } else if d2 <= radius * radius {
            self.enter(State::Duck);
            self.wake_in = 0.0;
        }
    }

    /// La cible vient de casser : pose de victoire (à la fin du tir s'il est en cours).
    pub fn cheer(&mut self) {
        if !self.gags {
            return;
        }
        if matches!(self.state, State::Shoot | State::Throw) {
            self.cheer = true;
            // hit-stop : l'image se fige un instant sur le coup qui casse la cible
            self.hitstop = 0.12;
        } else if self.ready() {
            self.victory();
        }
    }

    fn victory(&mut self) {
        self.cheer = false;
        self.enter(State::Happy);
        self.start_gag(Gag::Victory, 1.5);
        self.pop(-0.14, 3.0, 0.7, 0.0); // boing de victoire
        self.wake_in = 0.0;
    }

    /// On range ses cibles : elle boude un instant.
    pub fn sulk(&mut self) {
        if self.gags && matches!(self.state, State::Idle | State::Walk | State::Sit) {
            if self.gag_poses.sulk.is_some() && self.state == State::Walk {
                self.enter(State::Idle); // elle s'arrête pour taper du pied
            }
            self.start_gag(Gag::Sulk, 2.5);
            self.face_for = Some((Expr::Sad, 2.5));
            self.wake_in = 0.0;
        }
    }

    fn start_gag(&mut self, g: Gag, secs: f64) {
        if self.gags {
            self.gag = Some((g, 0.0, secs));
        }
    }

    fn pop(&mut self, amp: f64, hz: f64, dur: f64, dx: f64) {
        if self.squash {
            self.pop = Some(Pop { t: 0.0, dur, amp, hz, dx });
        }
    }

    /// Squash & stretch et recul à appliquer au corps maintenant.
    pub fn squash(&self) -> Squash {
        if !self.squash {
            return Squash::NONE;
        }
        let mut sy = 1.0;
        let mut dx = 0.0;
        if let Some(p) = self.pop {
            let k = (1.0 - p.t / p.dur).max(0.0);
            let e = k * k;
            let osc = (2.0 * std::f64::consts::PI * p.hz * p.t).cos();
            sy -= p.amp * e * osc;
            dx += p.dx * e;
        }
        if matches!(self.state, State::Fall | State::Jump) {
            // étirée dans le sens du mouvement vertical, plus elle va vite
            sy *= 1.0 + (self.vy.abs() / self.params.max_fall_speed * AIR_STRETCH * 1.6).min(AIR_STRETCH);
        }
        let q = |v: f64| (v * 200.0).round() / 200.0;
        let sy = q(sy);
        Squash { sx: q(1.0 + (1.0 - sy) * 0.6), sy, dx: q(dx) }
    }

    /// Gag en cours (pour les tests et l'application).
    pub fn gag(&self) -> Option<Gag> {
        self.gag.map(|(g, ..)| g)
    }

    /// Pièces de gag à dessiner maintenant, autour de la mascotte (coordonnées écran).
    pub fn overlays(&self) -> Vec<Overlay> {
        let mut v = Vec::new();
        if !self.gags {
            return v;
        }
        // tête : plus bas dans les poses assises ou allongées
        let (hx, mut hy) = self.face_center();
        if matches!(self.state, State::Sit | State::Sleep | State::Petted | State::Ko) {
            hy += LOW_HEAD;
        }
        let dir = if self.facing_right { 1.0 } else { -1.0 };
        let fl = !self.facing_right;
        fn put(v: &mut Vec<Overlay>, name: &'static str, x: f64, y: f64, flip: bool, back: bool) {
            v.push(Overlay { name, x, y, flip, back });
        }
        let tick = |t: f64, hz: f64, n: usize| ((t * hz) as usize) % n;
        match self.state {
            State::Sleep => {
                const B: [&str; 4] = ["bulle1", "bulle2", "bulle3", "bulle2"];
                put(&mut v, B[tick(self.anim_t, 1.0, 4)], hx + dir * 24.0, hy - 4.0, false, false);
            }
            State::Grab if self.grab_t >= self.reactions.grab_long_after => {
                let t = self.grab_t - self.reactions.grab_long_after;
                put(&mut v, ["veine1", "veine2"][tick(t, 4.0, 2)], hx - dir * 18.0, hy - 22.0, false, false);
                put(&mut v, ["vapeur1", "vapeur2"][tick(t, 4.0, 2)], hx + dir * 30.0, hy - 26.0, fl, false);
                if t < 0.9 {
                    put(&mut v, "sfx_grr", hx, hy - 60.0, false, false);
                }
            }
            _ => {}
        }
        let Some((g, t, _)) = self.gag else { return v };
        match g {
            Gag::Shot if t < 0.5 => {
                let (mx, my) = self.launch_point(self.muzzle);
                put(&mut v, "sfx_pan", mx + dir * 20.0, my - 34.0, false, false);
            }
            Gag::Toss if t < 0.5 => {
                let (x, y) = self.launch_point(self.hand);
                put(&mut v, "sfx_hop", x, y - 40.0, false, false);
            }
            Gag::Victory => {
                let cy = hy + 24.0;
                put(&mut v, ["concentration", "concentration2"][tick(t, GAG_HZ, 2)], hx, cy, false, true);
                put(&mut v, ["paillettes", "paillettes2"][tick(t, 4.0, 2)], hx, cy - 10.0, false, true);
                put(&mut v, "sfx_tadam", hx, hy - 64.0, false, false);
            }
            Gag::Soot => {
                put(&mut v, "ame", hx + dir * 6.0, hy - 34.0 - t * 22.0, fl, false);
                if t < 1.6 {
                    put(&mut v, "volute", hx - dir * 14.0, hy - 40.0 - t * 8.0, fl, false);
                }
            }
            Gag::Ko => {
                // allongée : la tête est au ras du sol, côté arrière
                put(&mut v, ["tete_tourne1", "tete_tourne2", "tete_tourne3"][tick(t, GAG_HZ, 3)], hx - dir * 10.0, hy + 12.0, fl, false);
                if t < 0.6 {
                    put(&mut v, "sfx_paf", hx + dir * 40.0, hy - 4.0, false, false);
                }
            }
            Gag::Startled => {
                put(&mut v, "choc", hx, hy - 14.0, false, false);
                put(&mut v, "goutte_geante", hx - dir * 30.0, hy - 6.0, fl, false);
            }
            Gag::Sulk if self.gag_poses.sulk.is_some() => {
                // colère : veine et vapeur au lieu du nuage de déprime
                put(&mut v, ["veine1", "veine2"][tick(t, 4.0, 2)], hx - dir * 18.0, hy - 22.0, false, false);
                put(&mut v, ["vapeur1", "vapeur2"][tick(t, 4.0, 2)], hx + dir * 30.0, hy - 26.0, fl, false);
            }
            Gag::Sulk => put(&mut v, "deprime", hx, hy - 50.0, false, false),
            _ => {}
        }
        v
    }

    /// Point de départ d'une action, en coordonnées écran (miroir si tournée à gauche).
    fn launch_point(&self, p: (f64, f64)) -> (f64, f64) {
        let x = if self.facing_right { p.0 } else { self.body.w - p.0 };
        (self.x + x, self.y + p.1)
    }

    /// Le curseur survole le personnage sans bouton appuyé : `dist` points parcourus.
    /// Assez de va-et-vient = caresse.
    pub fn stroke(&mut self, dist: f64) {
        if !matches!(self.state, State::Idle | State::Walk | State::Sit | State::Happy | State::Petted | State::Quirk) {
            return;
        }
        self.since_poke = 0.0;
        self.stroke += dist.min(40.0);
        if self.state == State::Petted {
            self.timer = self.timer.max(1.2); // tant qu'on caresse, ça dure
        } else if self.stroke >= self.params.pet_distance {
            self.stroke = 0.0;
            self.enter(State::Petted);
            self.wake_in = 0.0;
        }
    }

    /// Position globale du curseur, lue par l'application à chaque réveil (aucun réveil en plus).
    pub fn see_cursor(&mut self, cursor: Option<(f64, f64)>) {
        self.cursor = cursor;
    }

    /// Début d'une saisie à la souris (coordonnées écran du pointeur).
    pub fn grab(&mut self, gx: f64, gy: f64, now: f64) {
        self.grab_off = (gx - self.x, gy - self.y);
        self.drag_last = Some((gx, gy, now));
        self.vx = 0.0;
        self.vy = 0.0;
        self.since_poke = 0.0;
        self.enter(State::Grab);
    }

    /// Déplacement pendant la saisie. Renvoie vrai si la fenêtre doit bouger.
    pub fn drag_to(&mut self, gx: f64, gy: f64, now: f64) -> bool {
        if self.state != State::Grab {
            return false;
        }
        if let Some((lx, ly, lt)) = self.drag_last {
            let dt = now - lt;
            if dt > 1e-4 {
                // moyenne glissante : vitesse de lancer stable même avec des événements irréguliers
                let k = (dt / 0.05).min(1.0);
                self.vx += ((gx - lx) / dt - self.vx) * k;
                self.vy += ((gy - ly) / dt - self.vy) * k;
            }
        }
        self.drag_last = Some((gx, gy, now));
        let nx = gx - self.grab_off.0;
        let ny = gy - self.grab_off.1;
        let moved = nx != self.x || ny != self.y;
        self.x = nx;
        self.y = ny;
        moved
    }

    /// Fin de saisie : la mascotte est lancée avec la vitesse mesurée.
    pub fn release(&mut self, now: f64) {
        if self.state != State::Grab {
            return;
        }
        // relâché sans bouger depuis un moment : pas d'élan
        if let Some((_, _, lt)) = self.drag_last {
            if now - lt > 0.1 {
                self.vx = 0.0;
                self.vy = 0.0;
            }
        }
        let m = self.params.max_throw_speed;
        self.vx = self.vx.clamp(-m, m);
        self.vy = self.vy.clamp(-m, m);
        self.drag_last = None;
        self.hard_fall = false;
        self.enter(State::Fall);
        self.wake_in = 0.0;
    }

    // ------------------------------------------------------------------ visage

    fn calm(&self) -> bool {
        matches!(self.state, State::Idle | State::Walk | State::Sit)
    }

    /// Expression et regard à afficher maintenant.
    pub fn look(&self) -> Look {
        let ev = match self.state {
            State::Idle => Event::Idle,
            State::Walk => Event::Walk,
            State::Sit => Event::Sit,
            State::Sleep => Event::Sleep,
            State::Grab if self.grab_t >= self.reactions.grab_long_after => Event::GrabLong,
            State::Grab => Event::Grab,
            State::Fall => Event::Fall,
            State::Land => Event::Land,
            State::Jump => Event::Jump,
            State::Happy => Event::Happy,
            State::Petted => Event::Petted,
            State::Shoot => Event::Shoot,
            State::Throw => Event::Throw,
            State::Duck => Event::Duck,
            State::Ko => Event::Ko,
            State::Soot => Event::Soot,
            State::Quirk => Event::Quirk,
        };
        let mut expr = self.reactions.get(ev).face;
        if self.calm() && self.cursor_near() {
            expr = self.reactions.get(Event::CursorNear).face;
        }
        if let Some((e, _)) = self.face_for {
            expr = e;
        }
        let eyes_open = !matches!(expr, Expr::Blink | Expr::Happy | Expr::Smile);
        if self.calm() && self.blink > 0.0 && eyes_open {
            expr = Expr::Blink;
        }
        let gaze = if expr == Expr::Blink || !eyes_open { 0 } else { self.gaze() };
        Look { expr, gaze }
    }

    fn face_center(&self) -> (f64, f64) {
        (self.x + (self.body.left + self.body.right) / 2.0, self.y + self.body.top + 34.0)
    }

    fn cursor_near(&self) -> bool {
        let Some((cx, cy)) = self.cursor else { return false };
        let (fx, fy) = self.face_center();
        let r = self.reactions.cursor_near_radius;
        (cx - fx).powi(2) + (cy - fy).powi(2) <= r * r
    }

    /// Regarde le curseur s'il est à moins de 500 points.
    fn gaze(&self) -> i8 {
        let Some((cx, cy)) = self.cursor else { return 0 };
        let (fx, fy) = self.face_center();
        let dx = cx - fx;
        if dx.abs() < 18.0 || dx * dx + (cy - fy).powi(2) > 500.0 * 500.0 {
            return 0;
        }
        if (dx > 0.0) == self.facing_right {
            1
        } else {
            -1
        }
    }

    /// Émote visible maintenant.
    pub fn emote(&self) -> Option<EmoteShown> {
        if self.state == State::Sleep {
            if let Some(m) = self.reactions.get(Event::Sleep).emote {
                let a = self.anim();
                let n = (self.anim_t * a.fps) as u64;
                return Some(EmoteShown { emote: m, frame: if m == Emote::Zzz { (n % 3) as u8 } else { 0 } });
            }
        }
        if self.state == State::Grab && self.grab_t >= self.reactions.grab_long_after {
            if let Some(m) = self.reactions.get(Event::GrabLong).emote {
                return Some(EmoteShown { emote: m, frame: 0 });
            }
        }
        self.emote.map(|(m, _)| EmoteShown { emote: m, frame: 0 })
    }

    // ------------------------------------------------------------------ simulation

    /// Avance la simulation de `dt` secondes dans la zone de travail `area`.
    pub fn step(&mut self, dt: f64, area: &Rect) -> StepOut {
        let mut out = StepOut::default();
        let dt = dt.max(0.0);
        self.since_poke += dt;
        let before = (self.x, self.y, self.frame, self.facing_right, self.look(), self.emote(), self.squash());
        let had_overlays = self.gags && !self.overlays().is_empty();

        match self.state {
            State::Grab => self.grab_t += dt,
            State::Fall | State::Jump => {
                let mut left = dt.min(0.25);
                while left > 1e-9 {
                    let h = left.min(FALL_DT);
                    self.fall_step(h, area);
                    left -= h;
                    if !matches!(self.state, State::Fall | State::Jump) {
                        break;
                    }
                }
            }
            _ => {
                if !self.on_ground(area) {
                    if self.feet() > area.bottom() || self.feet() < area.bottom() - 2.0 {
                        // le sol a changé (Dock déplacé, autre écran) : on retombe
                        self.enter(State::Fall);
                    } else {
                        self.y = area.bottom() - self.body.feet_y;
                    }
                }
            }
        }

        if self.state == State::Walk {
            let dir = if self.facing_right { 1.0 } else { -1.0 };
            self.x += dir * self.params.walk_speed * dt;
            if self.x + self.body.left < area.x {
                self.x = area.x - self.body.left;
                self.facing_right = true;
            } else if self.x + self.body.right > area.right() {
                self.x = area.right() - self.body.right;
                self.facing_right = false;
            }
        }

        self.tick_face(dt);
        self.impact = (self.impact - dt).max(0.0);
        self.animate(dt);
        out.action = self.fire();
        if self.impact > 0.0 && matches!(self.state, State::Shoot | State::Throw) {
            if let Some((s, t)) = self.impact_cells {
                self.frame = if self.state == State::Shoot { s } else { t };
            }
        } else if let Some(c) = self.gag_pose() {
            self.frame = c;
            self.posed = true;
        } else if self.posed {
            // fin du gag : l'animation reprend au début (l'attente figée ne garde pas la pose)
            self.posed = false;
            self.hold = 0.0;
            self.anim_t = 0.0;
            self.frame = self.anim().frames[0];
        }
        self.decide(dt);

        let after = (self.x, self.y, self.frame, self.facing_right, self.look(), self.emote(), self.squash());
        out.moved = after.0 != before.0 || after.1 != before.1;
        out.redraw = after.2 != before.2 || after.3 != before.3 || after.4 != before.4 || after.5 != before.5 || after.6 != before.6;
        out.overlays = self.gags && (had_overlays || !self.overlays().is_empty());
        self.wake_in = self.compute_wake();
        out
    }

    /// Pose de gag à montrer à la place de l'animation, s'il y en a une.
    fn gag_pose(&self) -> Option<u16> {
        let (g, t, _) = self.gag?;
        let still = matches!(self.state, State::Idle | State::Sit | State::Happy);
        match g {
            Gag::Victory if still && t >= VICTORY_POSE_AFTER => self.gag_poses.victory,
            Gag::Startled if still || self.state == State::Throw => self.gag_poses.startled,
            Gag::Sulk if still => self.gag_poses.sulk,
            _ => None,
        }
    }

    /// Le coup part (ou l'objet est lâché) quand l'animation atteint l'image d'action.
    fn fire(&mut self) -> Option<Fired> {
        let (tx, ty, done) = self.aim?;
        if done || !matches!(self.state, State::Shoot | State::Throw) {
            return None;
        }
        let a = self.anim();
        let k = ACTION_FRAME.min(a.frames.len() - 1);
        if (self.anim_t * a.fps) < k as f64 {
            return None;
        }
        self.aim = Some((tx, ty, true));
        if self.impact_cells.is_some() && self.gags {
            self.impact = IMPACT_SECS;
        }
        Some(if self.state == State::Shoot {
            self.start_gag(Gag::Shot, 0.5);
            self.pop(0.05, 0.0, 0.14, -4.0); // recul
            let (x, y) = self.launch_point(self.muzzle);
            Fired::Shot { x, y, tx, ty }
        } else {
            let (x, y) = self.launch_point(self.hand);
            if self.gags && self.rng.chance(self.fumble_chance) {
                // gag : la grenade lui glisse des mains et tombe à ses pieds
                self.start_gag(Gag::Startled, 0.9);
                let dir = if self.facing_right { 1.0 } else { -1.0 };
                return Some(Fired::Thrown { x, y, tx: x + dir * 14.0, ty: self.feet() });
            }
            self.start_gag(Gag::Toss, 0.5);
            self.pop(-0.08, 0.0, 0.2, 3.0); // élan vers l'avant
            Fired::Thrown { x, y, tx, ty }
        })
    }

    fn tick_face(&mut self, dt: f64) {
        self.stroke = (self.stroke - 90.0 * dt).max(0.0);
        if let Some((e, t)) = self.face_for {
            self.face_for = (t - dt > 1e-6).then_some((e, t - dt));
        }
        if let Some((m, t)) = self.emote {
            self.emote = (t - dt > 1e-6).then_some((m, t - dt));
        }
        if let Some(mut p) = self.pop {
            p.t += dt;
            self.pop = (p.t < p.dur).then_some(p);
        }
        if let Some((g, t, d)) = self.gag {
            self.gag = (t + dt < d - 1e-6).then_some((g, t + dt, d));
        }
        if self.blink > 0.0 {
            self.blink = (self.blink - dt).max(0.0);
            if self.blink < 1e-6 {
                self.blink = 0.0;
            }
        } else {
            self.next_blink -= dt;
            // on ne cligne que pendant une animation rapide (respiration, marche) : les yeux
            // se rouvrent au réveil suivant, déjà prévu pour l'image suivante
            let fast = match self.state {
                State::Idle => self.hold <= 0.0,
                State::Walk => true,
                _ => false,
            };
            if self.next_blink <= 1e-6 && fast {
                self.blink = BLINK_SECS;
                self.next_blink = self.rng.range(2.5, 6.0);
            }
        }
    }

    fn fall_step(&mut self, h: f64, area: &Rect) {
        let p = self.params;
        self.vy = (self.vy + p.gravity * h).min(p.max_fall_speed);
        self.vx *= p.air_keep_per_s.powf(h);
        self.x += self.vx * h;
        self.y += self.vy * h;
        if self.state == State::Fall && self.vx.abs() > 5.0 {
            self.facing_right = self.vx > 0.0;
        }
        // murs
        if self.x + self.body.left < area.x {
            self.x = area.x - self.body.left;
            self.vx = self.vx.abs() * p.bounce;
        } else if self.x + self.body.right > area.right() {
            self.x = area.right() - self.body.right;
            self.vx = -self.vx.abs() * p.bounce;
        }
        // plafond
        if self.y + self.body.top < area.y {
            self.y = area.y - self.body.top;
            self.vy = self.vy.abs() * p.bounce;
        }
        // sol (en montée de saut, on ne touche pas le sol)
        if self.feet() >= area.bottom() && self.vy >= 0.0 {
            self.y = area.bottom() - self.body.feet_y;
            if self.vy > 350.0 && self.state == State::Fall {
                if self.gags && self.vy >= KO_SPEED {
                    self.hard_fall = true;
                }
                self.vy = -self.vy * p.bounce;
            } else {
                let hit = self.vy;
                self.vx = 0.0;
                self.vy = 0.0;
                if std::mem::take(&mut self.hard_fall) {
                    self.enter(State::Ko);
                    self.start_gag(Gag::Ko, 2.3);
                    self.pop(0.32, 2.0, 0.45, 0.0);
                } else {
                    self.enter(State::Land);
                    // écrasée à la réception, d'autant plus que la chute était rapide
                    self.pop((hit / 1400.0 * 0.3).clamp(0.08, 0.26), 2.5, 0.3, 0.0);
                }
            }
        }
    }

    fn animate(&mut self, dt: f64) {
        if self.hitstop > 0.0 {
            self.hitstop = (self.hitstop - dt).max(0.0);
            return;
        }
        if self.hold > 0.0 {
            self.hold -= dt;
            if self.hold > 0.0 {
                return;
            }
            self.hold = 0.0;
            self.anim_t = 0.0;
        }
        self.anim_t += dt;
        let a = self.anim();
        let n = a.frames.len();
        let i = (self.anim_t * a.fps) as usize;
        if a.looping {
            self.frame = a.frames[i % n];
        } else if i < n {
            self.frame = a.frames[i];
        } else {
            let (first, last) = (a.frames[0], a.frames[n - 1]);
            match self.state {
                State::Land | State::Happy | State::Shoot | State::Throw => {
                    self.aim = None;
                    if self.cheer {
                        self.victory()
                    } else {
                        self.enter(State::Idle)
                    }
                }
                // le saut garde sa dernière image jusqu'au sol
                State::Jump => self.frame = last,
                // respiration d'idle : une boucle, puis image fixe quelques secondes
                State::Idle => {
                    self.frame = first;
                    self.hold = self.rng.range(3.0, 7.0);
                }
                _ => self.frame = first,
            }
        }
    }

    fn decide(&mut self, dt: f64) {
        match self.state {
            State::Idle => {
                if self.since_poke >= self.params.sleep_after {
                    self.enter(State::Sleep);
                    return;
                }
                self.timer -= dt;
                if self.timer <= 0.0 {
                    let r = self.rng.next_f64();
                    if let Some((tx, ty)) = self.training.filter(|_| self.can_act && r < 0.5) {
                        self.shoot_at(tx, ty);
                    } else {
                        match self.personality.choose(r) {
                            State::Idle => {
                                // rester debout un peu plus longtemps (3 à 8 s par défaut)
                                let (a, b) = self.personality.idle_secs;
                                self.timer = self.rng.range(a * 1.5, b * 4.0 / 3.0);
                            }
                            s => self.enter(s),
                        }
                    }
                }
            }
            State::Walk | State::Sit | State::Petted | State::Duck | State::Soot | State::Quirk => {
                self.timer -= dt;
                if self.timer <= 0.0 {
                    self.enter(State::Idle);
                }
            }
            State::Ko => {
                self.timer -= dt;
                if self.timer <= 0.0 {
                    self.enter(State::Land); // se relève, d'un coup
                    self.pop(-0.1, 2.5, 0.3, 0.0);
                }
            }
            _ => {}
        }
    }

    fn compute_wake(&self) -> f64 {
        let a = self.anim();
        let frame_dt = 1.0 / a.fps;
        // temps avant le prochain changement d'image
        let next_frame = if self.hold > 0.0 {
            self.hold
        } else {
            let t = self.anim_t * a.fps;
            ((t.floor() + 1.0 - t) / a.fps).max(1e-3)
        };
        let base = match self.state {
            State::Fall | State::Jump => FALL_DT,
            State::Walk => next_frame.min(1.0 / self.params.walk_hz),
            State::Idle => next_frame
                .min(self.timer.max(0.0) + 1e-3)
                .min((self.params.sleep_after - self.since_poke).max(1e-3)),
            State::Sit | State::Petted | State::Duck | State::Ko | State::Soot | State::Quirk => next_frame.min(self.timer.max(0.0) + 1e-3),
            State::Shoot | State::Throw => next_frame,
            State::Grab => {
                let left = self.reactions.grab_long_after - self.grab_t;
                if left > 0.0 {
                    next_frame.min(left + 1e-3)
                } else {
                    next_frame
                }
            }
            State::Sleep | State::Land | State::Happy => next_frame.max(frame_dt * 0.01),
        };
        // échéances du visage : clignement (seulement dans les états calmes, où il se voit),
        // fin d'émote ou d'expression imposée
        let mut w = base;
        // (le clignement démarre et finit sur des réveils déjà prévus : voir `tick_face`)
        if let Some((_, t)) = self.emote {
            w = w.min(t.max(1e-3));
        }
        if let Some((_, t)) = self.face_for {
            w = w.min(t.max(1e-3));
        }
        if self.impact > 0.0 {
            w = w.min(self.impact.max(1e-3));
        }
        if self.hitstop > 0.0 {
            w = w.min(self.hitstop.max(1e-3));
        }
        if self.pop.is_some() {
            w = w.min(POP_DT);
        }
        if let Some((_, t, d)) = self.gag {
            // les gags s'animent à GAG_HZ (étoiles, lignes, âme qui monte), puis disparaissent
            w = w.min(1.0 / GAG_HZ).min((d - t).max(1e-3));
        }
        if self.gags && self.state == State::Grab && self.grab_t >= self.reactions.grab_long_after {
            w = w.min(0.25);
        }
        w
    }
}

#[cfg(test)]
mod tests;
