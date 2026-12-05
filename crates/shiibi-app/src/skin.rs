//! Lecture d'un skin au format standard : `template.toml` + planches PNG.
//! Le format est décrit dans docs/usine/grille-standard.md.
//!
//! Tout est préparé au chargement (découpe, prémultiplication, correspondances
//! nom → case) : à l'affichage, il ne reste que des recherches dans des tableaux.

use serde::Deserialize;
use shiibi_core::{Anim, Anims, Body, Emote, EmoteShown, Event, Expr, Look, Personality, Reaction, Reactions, State};
use shiibi_render::{Frame, Sheet};
use std::collections::HashMap;
use std::path::Path;

#[derive(Deserialize, Default)]
struct Tpl {
    schema: Option<u32>,
    meta: Option<Meta>,
    render: Option<Render>,
    sheets: Option<Sheets>,
    body: Option<BodyT>,
    face: Option<FaceT>,
    emotes: Option<EmotesT>,
    #[serde(default)]
    states: HashMap<String, StateT>,
    #[serde(default)]
    reactions: HashMap<String, ReactT>,
    actions: Option<ActionsT>,
    props: Option<PropsT>,
    personality: Option<PersoT>,
}

/// `[personality]` : caractère du personnage (voir docs/usine/personnalite.md).
#[derive(Deserialize, Default)]
struct PersoT {
    walk_speed: Option<f64>,
    sleep_after: Option<f64>,
    jump_speed: Option<f64>,
    #[serde(default)]
    mood: HashMap<String, f64>,
    idle_secs: Option<[f64; 2]>,
    walk_secs: Option<[f64; 2]>,
    sit_secs: Option<[f64; 2]>,
    quirk_loops: Option<u32>,
}

#[derive(Deserialize)]
struct ActionsT {
    muzzle: Option<[f64; 2]>,
    hand: Option<[f64; 2]>,
    /// Cases du corps des images d'impact (silhouettes) : [tir, lancer].
    impact: Option<[u16; 2]>,
    /// Poses de gag du corps : { victory = 3, startled = 4, sulk = 5 }.
    #[serde(default)]
    poses: HashMap<String, u16>,
}

#[derive(Deserialize)]
struct PropsT {
    #[serde(default)]
    index: HashMap<String, u16>,
}

#[derive(Deserialize)]
struct Meta {
    name: Option<String>,
}

#[derive(Deserialize)]
struct Render {
    density: Option<f64>,
}

#[derive(Deserialize, Default)]
struct Sheets {
    body: Option<SheetT>,
    face: Option<SheetT>,
    emotes: Option<SheetT>,
    props: Option<SheetT>,
}

#[derive(Deserialize)]
struct SheetT {
    file: String,
    cell: [u32; 2],
}

#[derive(Deserialize)]
struct BodyT {
    feet_y: Option<f64>,
    left: Option<f64>,
    right: Option<f64>,
    top: Option<f64>,
    alpha_threshold: Option<u8>,
}

#[derive(Deserialize)]
struct FaceT {
    anchor_default: Option<[f64; 2]>,
    #[serde(default)]
    anchors: HashMap<String, [f64; 2]>,
    #[serde(default)]
    expressions: Vec<String>,
    /// Images du corps où le visage est déjà peint (K.O.…) : pas de calque visage.
    #[serde(default)]
    hidden: Vec<u16>,
}

#[derive(Deserialize)]
struct EmotesT {
    offset: Option<[f64; 2]>,
    #[serde(default)]
    index: HashMap<String, u16>,
}

#[derive(Deserialize)]
struct StateT {
    frames: Vec<u16>,
    fps: f64,
    #[serde(rename = "loop")]
    looping: Option<bool>,
}

#[derive(Deserialize)]
struct ReactT {
    face: Option<String>,
    emote: Option<String>,
    secs: Option<f64>,
    after: Option<f64>,
    radius: Option<f64>,
}

/// Une image prête à poser dans un calque : pixels et rectangle en points.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub struct Placed {
    pub key: u32,
    pub frame: &'static Frame,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// Cellule centrée en (cx, cy) ; seul le rectangle non vide de l'image est placé.
fn placed_centered(key: u32, f: &'static Frame, d: f64, cx: f64, cy: f64) -> Placed {
    Placed {
        key,
        frame: f,
        x: cx + (f.ox as f64 - f.cell_w as f64 / 2.0) / d,
        y: cy + (f.oy as f64 - f.cell_h as f64 / 2.0) / d,
        w: f.w as f64 / d,
        h: f.h as f64 / d,
    }
}

pub struct Skin {
    pub name: String,
    pub personality: Personality,
    /// Réglages de `[personality]` qui remplacent les paramètres du moteur.
    pub walk_speed: Option<f64>,
    pub sleep_after: Option<f64>,
    pub jump_speed: Option<f64>,
    pub density: f64,
    pub size: f64,
    pub body_geom: Body,
    pub anims: Anims,
    pub reactions: Reactions,
    /// Le skin dessine tir, lancer et protection (`[states.shoot]`…).
    pub has_actions: bool,
    /// Bouche du canon et main de lancer, en points (personnage tourné vers la droite).
    pub muzzle: (f64, f64),
    pub hand: (f64, f64),
    /// Cases du corps des images d'impact (tir, lancer), si le skin les dessine.
    pub impact: Option<(u16, u16)>,
    /// Poses de gag du corps (victoire, sursaut, colère).
    pub gag_poses: shiibi_core::GagPoses,
    body: &'static Sheet,
    props: Option<&'static Sheet>,
    prop_cell: HashMap<String, u16>,
    face: Option<&'static Sheet>,
    emotes: Option<&'static Sheet>,
    anchors: HashMap<u16, (f64, f64)>,
    anchor_default: (f64, f64),
    face_hidden: Vec<u16>,
    /// Ligne de face.png pour chaque expression (index = Expr as usize).
    expr_row: Vec<Option<u32>>,
    /// Case de emotes.png pour (émote, image).
    emote_cell: HashMap<(Emote, u8), u16>,
    emote_offset: (f64, f64),
}

fn leak(s: Sheet) -> &'static Sheet {
    // Les planches vivent jusqu'à la fin du programme : l'affichage lit leurs pixels en place.
    Box::leak(Box::new(s))
}

impl Skin {
    pub fn load(dir: &Path) -> Result<Self, String> {
        let tpl_path = dir.join("template.toml");
        let tpl: Tpl = match std::fs::read_to_string(&tpl_path) {
            Ok(text) => toml::from_str(&text).map_err(|e| format!("{} : {e}", tpl_path.display()))?,
            Err(_) => Tpl::default(), // ancien skin : body.png seul, grille par défaut
        };
        if let Some(v) = tpl.schema {
            if v != 1 {
                eprintln!("shiibi : schéma de skin {v} inconnu, lecture comme schéma 1");
            }
        }
        let warn = |what: &str, name: &str| eprintln!("shiibi : {what} « {name} » inconnu dans {}", tpl_path.display());

        let density = tpl.render.and_then(|r| r.density).unwrap_or(2.0).max(0.5);
        let sheets = tpl.sheets.unwrap_or_default();
        let bt = tpl.body.as_ref();
        let threshold = bt.and_then(|b| b.alpha_threshold).unwrap_or(32);
        let (bfile, bcell) = sheets
            .body
            .map(|s| (s.file, s.cell))
            .unwrap_or_else(|| ("textures/body.png".into(), [256, 256]));
        let body = leak(Sheet::load(&dir.join(bfile), bcell[0], bcell[1], threshold)?);
        let size = bcell[0] as f64 / density;
        let body_geom = Body {
            w: size,
            h: bcell[1] as f64 / density,
            feet_y: bt.and_then(|b| b.feet_y).unwrap_or(size * 124.0 / 128.0),
            left: bt.and_then(|b| b.left).unwrap_or(size * 36.0 / 128.0),
            right: bt.and_then(|b| b.right).unwrap_or(size * 92.0 / 128.0),
            top: bt.and_then(|b| b.top).unwrap_or(size * 18.0 / 128.0),
        };
        let load_opt = |s: Option<SheetT>| -> Option<&'static Sheet> {
            let s = s?;
            match Sheet::load(&dir.join(&s.file), s.cell[0], s.cell[1], 1) {
                Ok(sh) => Some(leak(sh)),
                Err(e) => {
                    eprintln!("shiibi : {e} (calque ignoré)");
                    None
                }
            }
        };
        let face = load_opt(sheets.face);
        let emotes = load_opt(sheets.emotes);
        let props = load_opt(sheets.props);
        let prop_cell = tpl.props.map(|p| p.index).unwrap_or_default();
        let has_actions = ["shoot", "throw", "duck"].iter().all(|k| tpl.states.contains_key(*k));
        let at = tpl.actions.as_ref();
        let muzzle = at.and_then(|a| a.muzzle).map(|[x, y]| (x, y)).unwrap_or((size * 0.88, size * 0.4));
        let hand = at.and_then(|a| a.hand).map(|[x, y]| (x, y)).unwrap_or((size * 0.66, size * 0.3));
        let impact = at.and_then(|a| a.impact).map(|[a, b]| (a, b));
        let pose = |k: &str| at.and_then(|a| a.poses.get(k).copied());
        let gag_poses = shiibi_core::GagPoses { victory: pose("victory"), startled: pose("startled"), sulk: pose("sulk") };

        let mut anims = Anims::default();
        for (name, st) in &tpl.states {
            match State::from_name(name) {
                Some(s) => anims.set(s, Anim::new(&st.frames, st.fps, st.looping.unwrap_or(true))),
                // poses bureau de la grille étendue : dessinées d'avance, jouées par une version à venir
                None if ["climb", "hang", "peek", "ledge"].contains(&name.as_str()) => {}
                None => warn("état", name),
            }
        }

        let mut personality = Personality::default();
        let pt = tpl.personality.unwrap_or_default();
        for (k, v) in &pt.mood {
            match k.as_str() {
                "walk" => personality.walk = *v,
                "sit" => personality.sit = *v,
                "happy" => personality.happy = *v,
                "quirk" => personality.quirk = *v,
                "stay" => personality.stay = *v,
                _ => warn("envie", k),
            }
        }
        let span = |v: Option<[f64; 2]>, d: (f64, f64)| v.map(|[a, b]| (a.max(0.1), b.max(a.max(0.1)))).unwrap_or(d);
        personality.idle_secs = span(pt.idle_secs, personality.idle_secs);
        personality.walk_secs = span(pt.walk_secs, personality.walk_secs);
        personality.sit_secs = span(pt.sit_secs, personality.sit_secs);
        if let Some(n) = pt.quirk_loops {
            personality.quirk_loops = n.max(1);
        }
        if !tpl.states.contains_key("quirk") {
            personality.quirk = 0.0; // pas de geste dessiné : jamais choisi
        }

        let mut reactions = Reactions::default();
        for (name, r) in &tpl.reactions {
            let Some(ev) = Event::from_name(name) else {
                warn("événement", name);
                continue;
            };
            let mut cur = reactions.get(ev);
            if let Some(f) = &r.face {
                match Expr::from_name(f) {
                    Some(e) => cur.face = e,
                    None => warn("expression", f),
                }
            }
            if let Some(m) = &r.emote {
                cur.emote = if m.is_empty() { None } else { Emote::from_name(m).or_else(|| { warn("émote", m); None }) };
            }
            if let Some(s) = r.secs {
                cur.emote_secs = s;
            }
            reactions.set(ev, Reaction { ..cur });
            if ev == Event::GrabLong {
                if let Some(a) = r.after {
                    reactions.grab_long_after = a;
                }
            }
            if ev == Event::CursorNear {
                if let Some(rad) = r.radius {
                    reactions.cursor_near_radius = rad;
                }
            }
        }

        let ft = tpl.face;
        let mut anchors = HashMap::new();
        let mut anchor_default = (size * 0.55, size * 0.43);
        let mut face_hidden = Vec::new();
        let mut expr_row = vec![None; Expr::ALL.len()];
        if let Some(ft) = ft {
            if let Some([x, y]) = ft.anchor_default {
                anchor_default = (x, y);
            }
            face_hidden = ft.hidden;
            for (k, [x, y]) in ft.anchors {
                if let Ok(i) = k.parse::<u16>() {
                    anchors.insert(i, (x, y));
                }
            }
            for (row, name) in ft.expressions.iter().enumerate() {
                match Expr::from_name(name) {
                    Some(e) => expr_row[e as usize] = Some(row as u32),
                    None => warn("expression", name),
                }
            }
        } else {
            for (row, e) in Expr::ALL.iter().enumerate() {
                expr_row[*e as usize] = Some(row as u32);
            }
        }

        let mut emote_cell = HashMap::new();
        let mut emote_offset = (22.0, -40.0);
        if let Some(et) = tpl.emotes {
            if let Some([x, y]) = et.offset {
                emote_offset = (x, y);
            }
            for (name, idx) in et.index {
                // « zzz1 », « zzz2 »… : images successives d'une même émote
                let (base, n) = match name.trim_end_matches(|c: char| c.is_ascii_digit()) {
                    b if b.len() < name.len() => (b, name[b.len()..].parse::<u8>().unwrap_or(1).saturating_sub(1)),
                    b => (b, 0),
                };
                match Emote::from_name(base) {
                    Some(m) => {
                        emote_cell.insert((m, n), idx);
                    }
                    None => warn("émote", &name),
                }
            }
        }

        Ok(Self {
            name: tpl.meta.and_then(|m| m.name).unwrap_or_else(|| "?".into()),
            personality,
            walk_speed: pt.walk_speed,
            sleep_after: pt.sleep_after,
            jump_speed: pt.jump_speed,
            density,
            size,
            body_geom,
            anims,
            reactions,
            has_actions,
            muzzle,
            hand,
            impact,
            gag_poses,
            body,
            props,
            prop_cell,
            face,
            emotes,
            anchors,
            anchor_default,
            face_hidden,
            expr_row,
            emote_cell,
            emote_offset,
        })
    }

    pub fn bytes(&self) -> usize {
        self.body.bytes()
            + self.face.map_or(0, |s| s.bytes())
            + self.emotes.map_or(0, |s| s.bytes())
            + self.props.map_or(0, |s| s.bytes())
    }

    /// Le skin a une planche d'accessoires (cibles, projectiles, effets).
    pub fn has_props(&self) -> bool {
        self.props.is_some() && !self.prop_cell.is_empty()
    }

    /// Le skin a les pièces de gag (lignes de concentration, étoiles, bulle…).
    pub fn has_gags(&self) -> bool {
        self.has_props() && ["concentration", "tete_tourne1", "bulle1", "veine1"].iter().all(|k| self.prop_cell.contains_key(*k))
    }

    /// Image d'accessoire nommée, centrée en (cx, cy) (points écran, relatifs à `origin`).
    pub fn prop(&self, name: &str, cx: f64, cy: f64) -> Option<Placed> {
        let sh = self.props?;
        let &i = self.prop_cell.get(name)?;
        let f = sh.frame(i)?;
        let d = self.density;
        Some(placed_centered(0x3_0000 | i as u32, f, d, cx, cy))
    }

    pub fn body_frame(&self, i: u16) -> Option<&'static Frame> {
        self.body.frame(i).or_else(|| self.body.frame(0))
    }

    fn anchor(&self, body_frame: u16) -> (f64, f64) {
        self.anchors.get(&body_frame).copied().unwrap_or(self.anchor_default)
    }

    /// Les trois calques à afficher : corps, visage, émote (en points, repère de la fenêtre,
    /// personnage tourné vers la droite : le miroir est appliqué par la plateforme).
    pub fn compose(&self, body_frame: u16, look: Look, emote: Option<EmoteShown>) -> [Option<Placed>; 3] {
        let d = self.density;
        let body = self.body_frame(body_frame).map(|f| Placed {
            key: body_frame as u32,
            frame: f,
            x: f.ox as f64 / d,
            y: f.oy as f64 / d,
            w: f.w as f64 / d,
            h: f.h as f64 / d,
        });
        let (ax, ay) = self.anchor(body_frame);
        let face = self.face.filter(|_| !self.face_hidden.contains(&body_frame)).and_then(|sh| {
            let row = self.expr_row[look.expr as usize].or(self.expr_row[Expr::Neutral as usize])?;
            let col = if sh.cols >= 3 { (look.gaze + 1) as u32 } else { 0 };
            let idx = (row * sh.cols + col) as u16;
            let f = sh.frame(idx)?;
            Some(placed_centered(0x1_0000 | idx as u32, f, d, ax, ay))
        });
        let emote = match (self.emotes, emote) {
            (Some(sh), Some(e)) => {
                let idx = self.emote_cell.get(&(e.emote, e.frame)).or_else(|| self.emote_cell.get(&(e.emote, 0)));
                idx.and_then(|&i| sh.frame(i).map(|f| (i, f))).map(|(i, f)| {
                    let ch = f.cell_h as f64 / d;
                    // la bulle reste entière dans la fenêtre (personnage collé au bord droit : escalade)
                    let cw = f.cell_w as f64 / d;
                    let cx = (ax + self.emote_offset.0).clamp(cw / 2.0, (self.size - cw / 2.0).max(cw / 2.0));
                    let cy = (ay + self.emote_offset.1).max(ch / 2.0);
                    placed_centered(0x2_0000 | i as u32, f, d, cx, cy)
                })
            }
            _ => None,
        };
        [body, face, emote]
    }

    /// Icône de menu : la tête de l'image d'attente avec son visage neutre, 44 x 44 px,
    /// alpha non prémultiplié.
    pub fn tray_icon(&self) -> (Vec<u8>, u32, u32) {
        const N: u32 = 44;
        let Some(f0) = self.body_frame(0) else {
            return (vec![0; (N * N * 4) as usize], N, N);
        };
        let mut f = f0.full();
        if let [_, Some(face), _] = self.compose(0, Look { expr: Expr::Neutral, gaze: 0 }, None) {
            // over() attend le coin de la cellule du visage, pas celui de son rectangle rogné
            let (cx, cy) = (face.x * self.density - face.frame.ox as f64, face.y * self.density - face.frame.oy as f64);
            f.over(face.frame, cx.round() as i64, cy.round() as i64);
        }
        // cadre carré autour de la tête
        let (x0, y0, side) = (f.w as f64 * 0.17, f.h as f64 * 0.06, f.w as f64 * 0.68);
        let step = side / N as f64;
        let k = step.ceil() as u32;
        let mut out = Vec::with_capacity((N * N * 4) as usize);
        for oy in 0..N {
            for ox in 0..N {
                let mut acc = [0u32; 4];
                let mut n = 0u32;
                let sx0 = (x0 + ox as f64 * step) as u32;
                let sy0 = (y0 + oy as f64 * step) as u32;
                for y in sy0..(sy0 + k).min(f.h) {
                    for x in sx0..(sx0 + k).min(f.w) {
                        let i = ((y * f.w + x) * 4) as usize;
                        for (c, v) in acc.iter_mut().enumerate() {
                            *v += f.rgba[i + c] as u32;
                        }
                        n += 1;
                    }
                }
                let n = n.max(1);
                let a = acc[3] / n;
                let un = |c: u32| ((c / n) * 255).checked_div(a).map_or(0, |v| v.min(255) as u8);
                out.extend_from_slice(&[un(acc[0]), un(acc[1]), un(acc[2]), a as u8]);
            }
        }
        (out, N, N)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn default_skin() -> Skin {
        Skin::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skins/default")).unwrap()
    }

    #[test]
    fn charge_le_skin_par_defaut() {
        let s = default_skin();
        assert_eq!(s.name, "Mochi");
        assert_eq!(s.size, 128.0);
        assert_eq!(s.anims.get(State::Walk).frames.len(), 8);
        assert_eq!(s.reactions.get(Event::Petted).emote, Some(Emote::Heart));
        // chaque image de chaque état existe
        for st in State::ALL {
            for &i in &s.anims.get(*st).frames {
                assert!(s.body.frame(i).is_some(), "{} : image {i} absente", st.name());
            }
        }
    }

    /// Vérifie un skin externe (ex. sortie de tools/importer.py) :
    /// `SHIIBI_SKIN=<dossier> cargo test -p shiibi skin_externe`
    #[test]
    fn skin_externe() {
        let Ok(dir) = std::env::var("SHIIBI_SKIN") else { return };
        let s = Skin::load(Path::new(&dir)).unwrap();
        for st in State::ALL {
            for &i in &s.anims.get(*st).frames {
                assert!(s.body.frame(i).is_some(), "{} : image {i} absente", st.name());
            }
        }
        let [b, f, m] = s.compose(0, Look { expr: Expr::Neutral, gaze: 0 }, Some(EmoteShown { emote: Emote::Heart, frame: 0 }));
        assert!(b.is_some() && m.is_some());
        assert_eq!(f.is_some(), s.face.is_some());
    }

    #[test]
    fn compose_les_trois_calques() {
        let s = default_skin();
        for e in Expr::ALL {
            for gaze in -1..=1 {
                let [b, f, _] = s.compose(0, Look { expr: *e, gaze }, None);
                assert!(b.is_some());
                let f = f.unwrap_or_else(|| panic!("visage {} absent", e.name()));
                assert!(f.x >= 0.0 && f.x + f.w <= 128.0 && f.y >= 0.0);
            }
        }
        for n in 0..3 {
            let [_, _, m] = s.compose(40, Look { expr: Expr::Blink, gaze: 0 }, Some(EmoteShown { emote: Emote::Zzz, frame: n }));
            let m = m.expect("zzz");
            assert!(m.y >= 0.0 && m.x + m.w <= 128.0, "émote hors cadre : {} {}", m.x, m.y);
        }
        let (_, w, h) = s.tray_icon();
        assert_eq!((w, h), (44, 44));
    }
}
