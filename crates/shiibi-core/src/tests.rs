use super::*;

const AREA: Rect = Rect::new(0.0, 25.0, 1440.0, 800.0); // bas à 825 (au-dessus du Dock)

fn body() -> Body {
    Body { w: 128.0, h: 128.0, feet_y: 124.0, left: 36.0, right: 92.0, top: 18.0 }
}

/// Simule la boucle de l'application : on n'appelle `step` qu'au réveil demandé.
/// Renvoie le nombre de réveils.
fn run(p: &mut Pet, secs: f64) -> usize {
    let mut t = 0.0;
    let mut wakes = 0;
    while t < secs {
        let dt = p.wake_in.max(1e-3);
        t += dt;
        p.step(dt, &AREA);
        wakes += 1;
    }
    wakes
}

#[test]
fn tombe_et_atterrit_sur_le_sol() {
    let mut p = Pet::new(body(), 500.0, 30.0, 7);
    run(&mut p, 5.0);
    assert!((p.feet() - AREA.bottom()).abs() < 0.5, "pieds à {}", p.feet());
    assert_ne!(p.state, State::Fall);
}

#[test]
fn reste_dans_l_ecran_en_marchant() {
    let mut p = Pet::new(body(), 1300.0, 30.0, 3);
    for _ in 0..50 {
        run(&mut p, 10.0);
        assert!(p.x + p.body.left >= AREA.x - 1e-6);
        assert!(p.x + p.body.right <= AREA.right() + 1e-6);
        p.poke(-10.0); // évite le sommeil pour continuer à marcher
    }
}

#[test]
fn le_lancer_rebondit_sur_le_mur_et_finit_au_sol() {
    let mut p = Pet::new(body(), 600.0, 300.0, 11);
    p.grab(650.0, 350.0, 0.0);
    p.drag_to(700.0, 340.0, 0.02);
    p.drag_to(760.0, 330.0, 0.04);
    p.release(0.05);
    assert_eq!(p.state, State::Fall);
    assert!(p.vx > 1000.0, "élan mesuré {}", p.vx);
    run(&mut p, 6.0);
    assert!(p.x + p.body.right <= AREA.right() + 1e-6);
    assert!((p.feet() - AREA.bottom()).abs() < 0.5);
}

#[test]
fn relache_sans_bouger_ne_lance_pas() {
    let mut p = Pet::new(body(), 600.0, 300.0, 5);
    p.grab(650.0, 350.0, 0.0);
    p.drag_to(700.0, 350.0, 0.02);
    p.release(1.0);
    assert_eq!(p.vx, 0.0);
}

#[test]
fn au_repos_moins_d_un_reveil_par_seconde() {
    let mut p = Pet::new(body(), 500.0, 30.0, 42);
    run(&mut p, 5.0); // atterrissage
    // sommeil : 1 image/s
    p.params.sleep_after = 0.0;
    let wakes = run(&mut p, 120.0);
    assert_eq!(p.state, State::Sleep);
    let per_s = wakes as f64 / 120.0;
    assert!(per_s <= 1.05, "{per_s} réveils/s en sommeil");
}

#[test]
fn idle_assis_peu_de_reveils() {
    // Sans marche (vitesse nulle n'a pas d'effet sur les réveils) : on mesure idle + assis
    let mut p = Pet::new(body(), 500.0, 30.0, 9);
    run(&mut p, 5.0);
    let mut idle_wakes = 0usize;
    let mut idle_time = 0.0;
    for _ in 0..20_000 {
        let st = p.state;
        let dt = p.wake_in.max(1e-3);
        p.step(dt, &AREA);
        if matches!(st, State::Idle | State::Sit) {
            idle_wakes += 1;
            idle_time += dt;
        }
        if p.state == State::Sleep {
            p.poke(-10.0);
        }
    }
    let per_s = idle_wakes as f64 / idle_time;
    assert!(per_s < 1.0, "{per_s} réveils/s en idle/assis");
}

#[test]
fn s_endort_sans_interaction() {
    let mut p = Pet::new(body(), 500.0, 30.0, 1);
    run(&mut p, 400.0);
    assert_eq!(p.state, State::Sleep);
    p.poke(0.0);
    assert_eq!(p.state, State::Idle);
    assert_eq!(p.look().expr, Expr::Surprised);
    assert_eq!(p.emote().map(|e| e.emote), Some(Emote::Alert));
}

#[test]
fn retombe_si_le_sol_disparait() {
    let mut p = Pet::new(body(), 500.0, 30.0, 2);
    run(&mut p, 5.0);
    let lower = Rect::new(0.0, 25.0, 1440.0, 875.0);
    p.step(0.01, &lower);
    assert_eq!(p.state, State::Fall);
}

#[test]
fn choisit_la_zone_la_plus_proche() {
    let a = Rect::new(0.0, 0.0, 100.0, 100.0);
    let b = Rect::new(100.0, 0.0, 100.0, 100.0);
    assert_eq!(pick_area(&[a, b], 150.0, 50.0), Some(b));
    assert_eq!(pick_area(&[a, b], -20.0, 50.0), Some(a));
}

fn posed(seed: u64) -> Pet {
    let mut p = Pet::new(body(), 500.0, 30.0, seed);
    run(&mut p, 5.0);
    p
}

#[test]
fn clic_joyeux_puis_double_clic_saute() {
    let mut p = posed(4);
    p.poke(10.0);
    assert_eq!(p.state, State::Happy);
    assert_eq!(p.emote().map(|e| e.emote), Some(Emote::Note));
    p.poke(10.2);
    assert_eq!(p.state, State::Jump);
    let y0 = p.y;
    p.step(0.1, &AREA);
    assert!(p.y < y0, "monte pendant le saut");
    run(&mut p, 3.0);
    assert!((p.feet() - AREA.bottom()).abs() < 0.5);
    assert!(!matches!(p.state, State::Jump | State::Fall));
}

#[test]
fn caresse_coeur() {
    let mut p = posed(6);
    for _ in 0..10 {
        p.stroke(25.0);
    }
    assert_eq!(p.state, State::Petted);
    assert_eq!(p.emote().map(|e| e.emote), Some(Emote::Heart));
    assert_eq!(p.look().expr, Expr::Happy);
    run(&mut p, 6.0);
    assert_ne!(p.state, State::Petted);
}

#[test]
fn boude_si_tenu_trop_longtemps() {
    let mut p = posed(8);
    p.grab(560.0, 760.0, 0.0);
    p.step(1.0, &AREA);
    assert_eq!(p.look().expr, Expr::Surprised);
    run(&mut p, 2.5);
    assert_eq!(p.look().expr, Expr::Puffed);
    assert_eq!(p.emote().map(|e| e.emote), Some(Emote::Anger));
}

#[test]
fn regarde_le_curseur_et_s_intrigue() {
    let mut p = posed(12);
    p.params.sleep_after = 1e9;
    while p.state != State::Idle {
        let dt = p.wake_in.max(1e-3);
        p.step(dt, &AREA);
    }
    p.blink = 0.0;
    let (fx, fy) = (p.x + 64.0, p.y + 52.0);
    p.see_cursor(Some((fx + 60.0, fy)));
    let l = p.look();
    if p.state == State::Idle {
        assert_eq!(l.expr, Expr::Curious);
    }
    assert_eq!(l.gaze, if p.facing_right { 1 } else { -1 });
    p.see_cursor(Some((fx + 2000.0, fy)));
    assert_eq!(p.look().gaze, 0);
}

#[test]
fn cligne_des_yeux() {
    let mut p = posed(13);
    p.params.sleep_after = 1e9;
    let mut blinks = 0;
    let mut last = p.look().expr;
    let mut t = 0.0;
    while t < 60.0 {
        let dt = p.wake_in.max(1e-3);
        t += dt;
        p.step(dt, &AREA);
        let e = p.look().expr;
        if e == Expr::Blink && last != Expr::Blink && p.state == State::Idle {
            blinks += 1;
        }
        last = e;
    }
    assert!(blinks >= 2, "{blinks} clignements en 60 s");
}

#[test]
fn zzz_en_dormant() {
    let mut p = posed(14);
    p.params.sleep_after = 0.0;
    run(&mut p, 40.0);
    assert_eq!(p.state, State::Sleep);
    let mut frames = std::collections::HashSet::new();
    for _ in 0..6 {
        let dt = p.wake_in;
        p.step(dt, &AREA);
        let e = p.emote().unwrap();
        assert_eq!(e.emote, Emote::Zzz);
        frames.insert(e.frame);
    }
    assert_eq!(frames.len(), 3);
}

#[test]
fn noms_du_template() {
    for s in State::ALL {
        assert_eq!(State::from_name(s.name()), Some(*s));
    }
    assert_eq!(Expr::ALL.len(), 10);
    assert_eq!(Expr::from_name("puffed"), Some(Expr::Puffed));
}

fn armed() -> Pet {
    let mut p = Pet::new(body(), 500.0, 30.0, 11);
    let mut a = Anims::default();
    a.set(State::Shoot, Anim::new(&[64, 65, 66, 67, 68], 8.0, false));
    a.set(State::Throw, Anim::new(&[72, 73, 74], 8.0, false));
    a.set(State::Duck, Anim::new(&[75], 1.0, true));
    p.anims = a;
    p.can_act = true;
    run(&mut p, 3.0); // au sol
    p.poke(-10.0);
    p
}

/// Avance jusqu'à la première action (ou `secs`).
fn until_action(p: &mut Pet, secs: f64) -> Option<Fired> {
    let mut t = 0.0;
    while t < secs {
        let dt = p.wake_in.max(1e-3);
        t += dt;
        if let Some(a) = p.step(dt, &AREA).action {
            return Some(a);
        }
    }
    None
}

#[test]
fn tire_vers_la_cible_puis_revient_au_repos() {
    let mut p = armed();
    let cx = p.x + 64.0;
    assert!(p.shoot_at(cx - 300.0, 760.0));
    assert_eq!(p.state, State::Shoot);
    assert!(!p.facing_right, "se tourne vers la cible");
    match until_action(&mut p, 2.0) {
        Some(Fired::Shot { x, tx, .. }) => {
            assert!(x < cx, "le coup part du côté de la cible");
            assert_eq!(tx, cx - 300.0);
        }
        other => panic!("pas de tir : {other:?}"),
    }
    assert!(until_action(&mut p, 2.0).is_none(), "un seul coup par tir");
    assert_ne!(p.state, State::Shoot, "l'animation de tir est finie");
}

#[test]
fn lance_puis_se_protege_de_l_explosion() {
    let mut p = armed();
    let cx = p.x + 64.0;
    assert!(p.throw_at(cx + 200.0, AREA.bottom()));
    assert!(matches!(until_action(&mut p, 2.0), Some(Fired::Thrown { .. })));
    run(&mut p, 1.0);
    p.blast(cx + 150.0, AREA.bottom() - 30.0, 240.0);
    assert_eq!(p.state, State::Duck);
    assert_eq!(p.look().expr, Expr::Surprised);
    run(&mut p, 2.0);
    assert_ne!(p.state, State::Duck, "se relève");
}

#[test]
fn sans_actions_dans_le_skin_rien_ne_se_passe() {
    let mut p = Pet::new(body(), 500.0, 30.0, 5);
    run(&mut p, 3.0);
    assert!(!p.shoot_at(0.0, 0.0));
    p.blast(p.x + 64.0, p.feet(), 300.0);
    assert_ne!(p.state, State::Duck);
}

#[test]
fn s_entraine_seule_sur_la_cible() {
    let mut p = armed();
    p.training = Some((p.x + 400.0, 760.0));
    let mut shots = 0;
    let mut t = 0.0;
    while t < 120.0 {
        let dt = p.wake_in.max(1e-3);
        t += dt;
        if let Some(Fired::Shot { .. }) = p.step(dt, &AREA).action {
            shots += 1;
        }
        if p.state == State::Walk {
            p.training = Some((p.x + 400.0, 760.0));
        }
    }
    assert!(shots >= 3, "{shots} tirs en 2 min");
}

// ---------------------------------------------------------------- gags (comédie d'anime)

fn comic() -> Pet {
    let mut p = armed();
    p.gags = true;
    p.squash = true;
    p.impact_cells = Some((78, 79));
    p.anims.set(State::Ko, Anim::new(&[76], 1.0, true));
    p.anims.set(State::Soot, Anim::new(&[77], 1.0, true));
    p
}

#[test]
fn le_coup_part_avec_une_image_d_impact_et_un_pan() {
    let mut p = comic();
    let cx = p.x + 64.0;
    p.shoot_at(cx + 300.0, p.feet() - 30.0);
    assert!(matches!(until_action(&mut p, 2.0), Some(Fired::Shot { .. })));
    assert_eq!(p.frame, 78, "silhouette d'impact au départ du coup");
    assert_eq!(p.gag(), Some(Gag::Shot));
    assert!(p.overlays().iter().any(|o| o.name == "sfx_pan"));
    run(&mut p, 0.2);
    assert_ne!(p.frame, 78, "l'impact ne dure qu'un instant");
}

#[test]
fn une_grosse_chute_l_assomme_puis_elle_se_releve() {
    let mut p = comic();
    p.y = -2000.0; // lâchée de très haut
    p.vy = 0.0;
    p.enter(State::Fall);
    let mut seen = false;
    let mut t = 0.0;
    while t < 8.0 {
        let dt = p.wake_in.max(1e-3);
        t += dt;
        p.step(dt, &AREA);
        if p.state == State::Ko {
            seen = true;
            assert!(p.overlays().iter().any(|o| o.name.starts_with("tete_tourne")));
        }
    }
    assert!(seen, "assommée par la chute");
    assert!(!matches!(p.state, State::Ko | State::Fall), "s'est relevée");
}

#[test]
fn une_petite_chute_ne_l_assomme_pas() {
    let mut p = comic();
    p.jump();
    run(&mut p, 2.0);
    assert_ne!(p.state, State::Ko);
}

#[test]
fn l_explosion_trop_proche_la_noircit() {
    let mut p = comic();
    let cx = p.x + 64.0;
    p.blast(cx + 20.0, p.feet() - 20.0, 240.0);
    assert_eq!(p.state, State::Soot);
    assert!(p.overlays().iter().any(|o| o.name == "ame"));
    run(&mut p, 3.0);
    assert_ne!(p.state, State::Soot);
    // plus loin : elle se protège seulement
    p.enter(State::Idle);
    let cx = p.x + 64.0;
    p.blast(cx + 200.0, p.feet() - 20.0, 240.0);
    assert_eq!(p.state, State::Duck);
}

#[test]
fn cible_cassee_pose_de_victoire_apres_le_tir() {
    let mut p = comic();
    let cx = p.x + 64.0;
    p.shoot_at(cx + 300.0, p.feet() - 30.0);
    until_action(&mut p, 2.0);
    p.cheer();
    assert_eq!(p.state, State::Shoot, "attend la fin du tir");
    run(&mut p, 0.8);
    assert_eq!(p.gag(), Some(Gag::Victory));
    let o = p.overlays();
    assert!(o.iter().any(|o| o.back && o.name.starts_with("concentration")));
    assert!(o.iter().any(|o| o.name == "sfx_tadam"));
}

#[test]
fn la_grenade_lui_glisse_parfois_des_mains() {
    let mut p = comic();
    p.fumble_chance = 1.0;
    let cx = p.x + 64.0;
    p.throw_at(cx + 300.0, p.feet());
    match until_action(&mut p, 2.0) {
        Some(Fired::Thrown { x, tx, .. }) => assert!((tx - x).abs() < 30.0, "tombe à ses pieds"),
        a => panic!("pas de lancer : {a:?}"),
    }
}

#[test]
fn bulle_de_nez_en_dormant() {
    let mut p = comic();
    p.enter(State::Sleep);
    let names: Vec<_> = p.overlays().iter().map(|o| o.name).collect();
    assert!(names[0].starts_with("bulle"));
}

#[test]
fn sans_pieces_de_gag_rien_ne_change() {
    let mut p = armed();
    p.y = -2000.0;
    p.enter(State::Fall);
    run(&mut p, 6.0);
    assert!(p.overlays().is_empty());
    let cx = p.x + 64.0;
    p.poke(-10.0);
    p.blast(cx, p.feet() - 20.0, 240.0);
    assert_ne!(p.state, State::Soot);
}

#[test]
fn au_repos_les_gags_ne_coutent_aucun_reveil() {
    let mut p = comic();
    p.since_poke = 0.0;
    run(&mut p, 1.0);
    p.enter(State::Sit);
    p.timer = 100.0;
    let n = run(&mut p, 10.0);
    assert!(n <= 12, "{n} réveils en 10 s assise");
}

#[test]
fn grenade_ratee_puis_suie_avec_le_monde() {
    use crate::world::{World, WorldEvent, DUCK_RADIUS};
    let mut p = comic();
    p.fumble_chance = 1.0;
    let mut w = World::default();
    let cx = p.x + 64.0;
    p.throw_at(cx + 300.0, p.feet());
    let mut sooted = false;
    let mut t = 0.0;
    while t < 4.0 {
        let dt = 1.0 / 60.0;
        t += dt;
        if let Some(Fired::Thrown { x, y, tx, .. }) = p.step(dt, &AREA).action {
            w.throw(x, y, tx, p.feet());
        }
        for e in w.step(dt).0 {
            if let WorldEvent::Explosion { x, y, .. } = e {
                p.blast(x, y, DUCK_RADIUS);
            }
        }
        if p.state == State::Soot {
            assert_eq!(p.frame, 77);
            sooted = true;
        }
    }
    assert!(sooted, "état final {:?}", p.state);
}

// ---------------------------------------------------------------- squash & stretch, hit-stop

#[test]
fn etiree_en_vol_ecrasee_a_la_reception() {
    let mut p = comic();
    p.y = 400.0; // chute moyenne : pas assez pour l'assommer
    p.enter(State::Fall);
    let (mut stretched, mut squashed) = (false, false);
    let mut t = 0.0;
    while t < 4.0 {
        let dt = p.wake_in.max(1e-3);
        t += dt;
        p.step(dt, &AREA);
        let q = p.squash();
        if p.state == State::Fall && q.sy > 1.05 {
            stretched = true;
            assert!(q.sx < 1.0, "plus fine quand elle s'étire");
        }
        if p.state == State::Land && q.sy < 0.95 {
            squashed = true;
            assert!(q.sx > 1.0, "plus large quand elle s'écrase");
        }
    }
    assert!(stretched && squashed, "étirée {stretched}, écrasée {squashed}");
    assert_eq!(p.squash(), Squash::NONE, "revient à la normale");
}

#[test]
fn recul_au_coup_de_feu() {
    let mut p = comic();
    let cx = p.x + 64.0;
    p.shoot_at(cx + 300.0, p.feet() - 30.0);
    until_action(&mut p, 2.0);
    assert!(p.squash().dx < -1.0, "recule");
}

#[test]
fn hit_stop_quand_la_cible_casse() {
    let mut p = comic();
    let cx = p.x + 64.0;
    p.shoot_at(cx + 300.0, p.feet() - 30.0);
    until_action(&mut p, 2.0);
    p.cheer();
    let f = p.frame;
    p.step(0.05, &AREA);
    assert_eq!(p.frame, f, "image figée");
    assert!(p.wake_in <= 0.12);
}

#[test]
fn sans_squash_le_corps_ne_se_deforme_pas() {
    let mut p = armed();
    p.y = -300.0;
    p.enter(State::Fall);
    for _ in 0..200 {
        p.step(1.0 / 60.0, &AREA);
        assert_eq!(p.squash(), Squash::NONE);
    }
}

#[test]
fn personnalite_choix_ponderes() {
    let d = Personality::default();
    // mêmes seuils que l'ancien comportement : marche < 0,55 ≤ assis < 0,75 ≤ reste
    assert_eq!(d.choose(0.10), State::Walk);
    assert_eq!(d.choose(0.60), State::Sit);
    assert_eq!(d.choose(0.90), State::Idle);
    let joueuse = Personality { walk: 1.0, sit: 0.0, happy: 1.0, quirk: 2.0, stay: 0.0, ..d };
    assert_eq!(joueuse.choose(0.1), State::Walk);
    assert_eq!(joueuse.choose(0.3), State::Happy);
    assert_eq!(joueuse.choose(0.8), State::Quirk);
    let rien = Personality { walk: 0.0, sit: 0.0, happy: 0.0, quirk: 0.0, stay: 0.0, ..d };
    assert_eq!(rien.choose(0.5), State::Idle);
}

#[test]
fn geste_signature_joue_puis_repos() {
    let mut p = posed(21);
    p.params.sleep_after = 1e9;
    p.anims.set(State::Quirk, Anim::new(&[80, 81, 82, 83], 8.0, true));
    p.personality = Personality { walk: 0.0, sit: 0.0, happy: 0.0, quirk: 1.0, stay: 0.0, quirk_loops: 2, ..Personality::default() };
    let mut vu = false;
    let mut t = 0.0;
    while t < 30.0 {
        let dt = p.wake_in.max(1e-3);
        t += dt;
        p.step(dt, &AREA);
        if p.state == State::Quirk {
            vu = true;
            assert!((80..=83).contains(&p.frame), "image {}", p.frame);
        }
    }
    assert!(vu, "le geste signature n'a jamais été joué");
    assert!(p.state == State::Idle || p.state == State::Quirk);
}

// ---------------------------------------------------------------- poses de gag (pack 3)

fn comic_posed() -> Pet {
    let mut p = comic();
    p.gag_poses = GagPoses { victory: Some(3), startled: Some(4), sulk: Some(5) };
    p
}

#[test]
fn pose_de_colere_puis_l_animation_reprend() {
    let mut p = comic_posed();
    run(&mut p, 3.0);
    p.enter(State::Idle);
    p.sulk();
    run(&mut p, 0.5);
    assert_eq!(p.frame, 5, "tape du pied");
    assert!(p.overlays().iter().any(|o| o.name.starts_with("veine")), "veine de colère, pas de déprime");
    run(&mut p, 3.0);
    assert_eq!(p.gag(), None);
    assert_ne!(p.frame, 5, "la pose ne reste pas collée après le gag");
}

#[test]
fn sursaut_au_reveil_avec_sa_pose() {
    let mut p = comic_posed();
    run(&mut p, 3.0);
    p.enter(State::Sleep);
    p.poke(100.0);
    p.step(0.01, &AREA);
    assert_eq!(p.frame, 4);
    run(&mut p, 2.0);
    assert_ne!(p.frame, 4);
}

#[test]
fn sans_poses_de_gag_rien_ne_change() {
    let mut p = comic();
    run(&mut p, 3.0);
    p.enter(State::Idle);
    p.sulk();
    run(&mut p, 0.5);
    assert!(![3, 4, 5].contains(&p.frame));
    assert!(p.overlays().iter().any(|o| o.name == "deprime"));
}
