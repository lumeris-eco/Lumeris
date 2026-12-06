//! Skill damage formulas: physical and magic damage, element factors, attack result, critical bonus, the damage-down
//! helpers and `checkbuff`. Expected numbers are worked out by hand, not taken from the code.
#![cfg(feature = "testkit")]

use lumeris_db::actor::{Actor, ActorMob, ActorPc};
use lumeris_db::buff::BuffFlag;
use lumeris_db::global::{Element, Race};
use lumeris_db::status::Status;
use lumeris_map_core::combat::additions::{AdditionCore, BaseKind, Buff, Class};
use lumeris_map_core::combat::damage::checkbuff::checkbuff;
use lumeris_map_core::combat::damage::def::{calc_mag_damage, calc_phy_damage, element_damage_down, pt_dmg_down};
use lumeris_map_core::combat::damage::element::{EF_TYPE, efcal, element_factor, get_attack_element, get_def_element};
use lumeris_map_core::combat::damage::hit_cri::{attack_result, crit_bonus, magic_attack_result};
use lumeris_map_core::combat::damage::{AttackResult, DefType};
use lumeris_map_core::testkit::{FIXTURE_MAP, TestWorld};
use lumeris_map_core::world::World;
use lumeris_map_core::world::rng::RngTest;

fn mob(level: u8) -> Actor {
    Actor::Mob(Box::new(ActorMob { level, ..Default::default() }))
}

fn pc() -> Actor {
    Actor::Pc(Box::new(ActorPc::new()))
}

fn add(a: &mut Actor, name: &str, vars: &[(&str, i32)]) {
    let mut core = AdditionCore::new(name, BaseKind::Buff, None, 0, i32::MAX);
    for &(k, v) in vars {
        core.set_var(k, v);
    }
    a.status.additions.insert(name.into(), Box::new(Buff::new(core, Class::DefaultBuff)));
}

/// Runs `f` with a strict scripted RNG; returns the result, the drawn `(a, b)` pairs and the unread script length.
fn scripted<R>(script: &[i32], f: impl FnOnce(&mut World) -> R) -> (R, Vec<(i32, i32)>, usize) {
    let mut tw = TestWorld::new();
    tw.w.rng_test = RngTest::strict(script.iter().copied());
    let r = f(&mut tw.w);
    (r, tw.w.rng_test.args(), tw.w.rng_test.script.len())
}

// ---- calc_phy_damage ----

#[test]
fn phy_pc_target() {
    let mut d = pc();
    if let Actor::Pc(p) = &mut d {
        p.vit = 25;
    }
    d.status.def = 20;
    d.status.def_add = 30;
    d.status.vit_item = 6;
    assert_eq!(calc_phy_damage(&mob(1), &d, DefType::Def, 500, 0.0, AttackResult::Hit), 359);
}

/// The `vit_chip` read: the stored chip counts only for a DEM outside normal-form.
#[test]
fn phy_pc_vit_chip_only_for_dem_machina() {
    use lumeris_db::global::{DemForm, PcRace};
    let mut d = pc();
    d.status.vit_chip = 30;
    let mut at = |race, form| {
        if let Actor::Pc(p) = &mut d {
            (p.race, p.form) = (race, form);
        }
        calc_phy_damage(&mob(1), &d, DefType::IgnoreAll, 500, 0.0, AttackResult::Hit)
    };
    // 500 - 0/3 and 500 - 30/3
    assert_eq!(at(PcRace::Emil, DemForm::Machina), 500);
    assert_eq!(at(PcRace::Dem, DemForm::Normal), 500);
    assert_eq!(at(PcRace::Dem, DemForm::Machina), 490);
}

fn t2_target() -> Actor {
    let mut d = mob(1);
    d.status.def = 20;
    d.status.def_skill = 5;
    d.status.def_add = 30;
    d
}

#[test]
fn phy_mob_target() {
    assert_eq!(calc_phy_damage(&mob(1), &t2_target(), DefType::Def, 500, 0.0, AttackResult::Hit), 352);
}

#[test]
fn phy_critical_zeroes_def2() {
    assert_eq!(calc_phy_damage(&mob(1), &t2_target(), DefType::Def, 500, 0.0, AttackResult::Critical), 375);
}

#[test]
fn phy_def_ratio_atk() {
    let mut s = pc();
    s.status.def_ratio_atk = true;
    assert_eq!(calc_phy_damage(&s, &t2_target(), DefType::Def, 500, 0.0, AttackResult::Hit), 587);
}

#[test]
fn phy_purger() {
    let mut s = mob(1);
    s.status.purger_lv = 2;
    assert_eq!(calc_phy_damage(&s, &t2_target(), DefType::Def, 500, 0.0, AttackResult::Hit), 452);
}

#[test]
fn phy_atk_below_def2() {
    let mut d = mob(1);
    d.status.def = 20;
    d.status.def_add = 30;
    assert_eq!(calc_phy_damage(&mob(1), &d, DefType::Def, 20, 0.0, AttackResult::Hit), 0);
    d.status.def = 0;
    assert_eq!(calc_phy_damage(&mob(1), &d, DefType::Def, 20, 0.0, AttackResult::Hit), 1);
}

#[test]
fn phy_def_ignore_left_has_no_case() {
    assert_eq!(calc_phy_damage(&mob(1), &t2_target(), DefType::DefIgnoreLeft, 300, 0.0, AttackResult::Hit), 300);
}

#[test]
fn phy_ignore_rows_and_mdef_row() {
    let mut d = t2_target();
    d.status.mdef = 10;
    d.status.mdef_add = 40;
    // IgnoreLeft: def1 0, def2 30 → 470; IgnoreRight: def1 25, def2 0 → 375; MDef: 10/40 → 460 × 0.9 = 414
    assert_eq!(calc_phy_damage(&mob(1), &d, DefType::IgnoreLeft, 500, 0.0, AttackResult::Hit), 470);
    assert_eq!(calc_phy_damage(&mob(1), &d, DefType::IgnoreRight, 500, 0.0, AttackResult::Hit), 375);
    assert_eq!(calc_phy_damage(&mob(1), &d, DefType::MDef, 500, 0.0, AttackResult::Hit), 414);
    assert_eq!(calc_phy_damage(&mob(1), &d, DefType::IgnoreAll, 500, 0.0, AttackResult::Hit), 500);
}

// ---- calc_mag_damage ----

fn t8_target() -> Actor {
    let mut d = pc();
    d.status.mdef = 10;
    d.status.mdef_add = 20;
    d
}

#[test]
fn mag_pc_target() {
    assert_eq!(calc_mag_damage(&mob(1), &t8_target(), DefType::MDef, 400, 0.0), 340);
}

#[test]
fn mag_force_master() {
    let mut s = mob(1);
    s.status.force_master_lv = 1;
    assert_eq!(calc_mag_damage(&s, &t8_target(), DefType::MDef, 400, 0.0), 380);
}

#[test]
fn force_master_above_5_clamps() {
    let mut s = mob(1);
    s.status.force_master_lv = 9;
    let mut d = t8_target();
    d.status.mdef = 60;
    // a level past the table is clamped to level 5 (−50): def1 10 → 400 × 0.9 − 20 = 340
    assert_eq!(calc_mag_damage(&s, &d, DefType::MDef, 400, 0.0), 340);
}

#[test]
fn mag_def_ignore_right_reads_def() {
    let mut d = mob(1);
    d.status.def = 50;
    d.status.mdef = 10;
    d.status.mdef_add = 30;
    // DefIgnoreRight: def1 = def 50, def2 0 → 400 × 0.5 = 200; IgnoreLeft: def1 0, def2 = mdef_add 30 → 370
    assert_eq!(calc_mag_damage(&mob(1), &d, DefType::DefIgnoreRight, 400, 0.0), 200);
    assert_eq!(calc_mag_damage(&mob(1), &d, DefType::IgnoreLeft, 400, 0.0), 370);
}

// ---- element ----

#[test]
fn t10_element_factor() {
    assert!((element_factor(50, 30, 2) - 2.20).abs() < 1e-6);
}

#[test]
fn element_factor_holy_dark() {
    assert_eq!(EF_TYPE[5][6], 1);
    assert!((element_factor(0, 100, 1) - 3.80).abs() < 1e-6);
}

#[test]
fn element_factor_type4() {
    assert!((element_factor(80, 5, 4) - 1.25).abs() < 1e-6);
}

#[test]
fn efcal_type_lookup() {
    assert_eq!(EF_TYPE[Element::Fire as usize][Element::Water as usize], 2);
    // a Fire mob attack into a Water 0 mob: mob attackers are Neutral 100 → type 0 → 1.0; a Fire physical skill
    // element on a PC attacker with no Fire values: EF_TYPE[1][2] = 2 with atk 0, def 0 → DEFAULT_BONUS[2][1] = 1.2
    TestWorld::new();
    let mut d = mob(1);
    d.elements[Element::Water] = 5;
    assert!((efcal(&TestWorld::new().w, &pc(), &d, Element::Fire, 0, false) - 1.2).abs() < 1e-6);
}

#[test]
fn heal_efcal_neutral() {
    TestWorld::new();
    assert!((efcal(&TestWorld::new().w, &pc(), &mob(1), Element::Holy, 1, true) - 1.0).abs() < 1e-6);
}

#[test]
fn heal_efcal_dark_150() {
    TestWorld::new();
    let mut d = mob(1);
    d.elements[Element::Dark] = 150;
    assert!((efcal(&TestWorld::new().w, &pc(), &d, Element::Holy, 1, true) - -std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-5);
}

#[test]
fn efcal_pc_weapon_element_and_magic_skill() {
    TestWorld::new();
    let mut s = pc();
    s.status.attack_elements_item[Element::Fire] = 30;
    let mut d = mob(1);
    d.map_id = FIXTURE_MAP;
    // the PC attacks with its weapon element Fire 30 into Neutral 0 (type 0) → 1.0; a Fire magic skill → atk 130
    assert_eq!(get_attack_element(&s), (Element::Fire, 30));
    assert!((efcal(&TestWorld::new().w, &s, &d, Element::Neutral, 0, false) - 1.0).abs() < 1e-6);
    assert!((efcal(&TestWorld::new().w, &s, &d, Element::Fire, 1, false) - 1.0).abs() < 1e-6);
}

#[test]
fn def_element_strict_max_and_frozen_override() {
    let mut d = mob(1);
    d.elements[Element::Fire] = 20;
    d.elements[Element::Water] = 20;
    assert_eq!(get_def_element(&d), (Element::Fire, 20));
    add(&mut d, "StoneFrozenElement", &[]);
    assert_eq!(get_def_element(&d), (Element::Earth, 100));
}

#[test]
fn efcal_add_and_sub_element() {
    TestWorld::new();
    let mut s = mob(1);
    s.status.add_element.insert(Element::Neutral as u8, 50);
    let mut d = mob(1);
    d.status.sub_element.insert(Element::Neutral as u8, 20);
    // type 0 factor 1.0 × 1.5 × 0.8 = 1.2
    assert!((efcal(&TestWorld::new().w, &s, &d, Element::Neutral, 0, false) - 1.2).abs() < 1e-6);
}

#[test]
fn efcal_contract_caps_attack_and_defence() {
    TestWorld::new();
    let mut s = pc();
    if let Actor::Pc(p) = &mut s {
        p.dual_job_skills.push(test_skill(936, 2));
    }
    s.status.attack_elements_item[Element::Fire] = 400;
    // weapon Fire 400 capped to 200 + 10 = 210 vs Neutral 0 (type 0) still 1.0; a Fire skill on a Fire target
    let mut d = mob(1);
    d.elements[Element::Fire] = 150;
    // def capped to 110 by the attacker's contract → level 20, type 5 (Fire→Fire): DEFAULT_BONUS[5][20] = 0
    assert!(efcal(&TestWorld::new().w, &s, &d, Element::Fire, 0, false).abs() < 1e-6);
}

fn test_skill(id: u32, level: u8) -> lumeris_db::skill::Skill {
    let data = lumeris_db::skill::SkillData { id, ..Default::default() };
    lumeris_db::skill::Skill { data: std::sync::Arc::new(data), level, job_lv: 0, no_save: false }
}

// ---- attack_result ----

/// The attack-result pair: s mob Lv 30, hit_melee 50, cri 10; d mob Lv 40, avoid_melee 100, criavd 5, guard_skill 0.
fn t16_pair() -> (Actor, Actor) {
    let mut s = mob(30);
    s.status.hit_melee = 50;
    s.status.hit_critical = 10;
    let mut d = mob(40);
    d.status.avoid_melee = 100;
    d.status.avoid_critical = 5;
    (s, d)
}

#[test]
fn attack_result_critical() {
    let (s, d) = t16_pair();
    let (r, args, left) = scripted(&[3, 50, 40, 17], |w| attack_result(w, &s, &d, false, 0, 0));
    assert_eq!(r, AttackResult::Critical);
    assert_eq!(args, vec![(1, 100); 4]);
    assert_eq!(left, 0);
}

#[test]
fn attack_result_miss() {
    let (s, d) = t16_pair();
    let (r, args, left) = scripted(&[6, 70, 40, 17], |w| attack_result(w, &s, &d, false, 0, 0));
    assert_eq!(r, AttackResult::Miss);
    assert_eq!(args, vec![(1, 100); 2]);
    assert_eq!(left, 2);
}

#[test]
fn attack_result_avoid() {
    let (s, d) = t16_pair();
    let (r, args, left) = scripted(&[6, 10, 3], |w| attack_result(w, &s, &d, false, 0, 0));
    assert_eq!(r, AttackResult::Avoid);
    assert_eq!(args, vec![(1, 100); 3]);
    assert_eq!(left, 0);
}

/// A failed Insight roll falls through to Parry; it does not return Hit after 5 draws.
#[test]
fn insight_fail_falls_through_to_parry() {
    let (s, mut d) = t16_pair();
    add(&mut d, "Insight", &[]);
    add(&mut d, "Parry", &[]);
    let (r, args, left) = scripted(&[6, 10, 40, 17, 50, 20], |w| attack_result(w, &s, &d, false, 0, 0));
    assert_eq!(r, AttackResult::Parry);
    assert_eq!(args, vec![(1, 100), (1, 100), (1, 100), (1, 100), (0, 100), (1, 100)]);
    assert_eq!(left, 0);
}

#[test]
fn attack_result_nan_hit_is_never_a_miss() {
    // 0 / 0 = NaN: the clamp keeps NaN, every comparison fails → not a Miss even with hit_res 100
    let s = mob(1);
    let d = mob(1);
    let (r, args, left) = scripted(&[100, 100, 100, 100], |w| attack_result(w, &s, &d, false, 0, 0));
    assert_eq!(r, AttackResult::Hit);
    assert_eq!(args.len(), 4);
    assert_eq!(left, 0);
}

#[test]
fn attack_result_dark_light_and_race_iris() {
    // s PC and d mob at the same level, hit 50/100 → 71.43; DarkLight 50 → 35.71; human_hit_up_iris 200 vs a HUMAN target → 71.43
    let mut s = pc();
    s.status.hit_melee = 50;
    s.status.human_hit_up_iris = 200;
    add(&mut s, "DarkLight", &[("DarkLight", 50)]);
    let mut d = mob(s.level());
    d.status.avoid_melee = 100;
    d.race = Race::HUMAN;
    // crit 100 > cribonus 1; hit_res 71 ≤ 71.43 → no Miss; 6 > 5; mob guard 50 > 0 → Hit
    let (r, _, left) = scripted(&[100, 71, 6, 50], |w| attack_result(w, &s, &d, false, 0, 0));
    assert_eq!((r, left), (AttackResult::Hit, 0));
    let (r, _, _) = scripted(&[100, 72, 6, 50], |w| attack_result(w, &s, &d, false, 0, 0));
    assert_eq!(r, AttackResult::Miss);
}

#[test]
fn attack_result_after_critical_and_miss_revenge_force_critical() {
    let (mut s, d) = t16_pair();
    s.status.miss_revenge_hit = true;
    let (r, _, _) = scripted(&[6, 10, 40, 17], |w| attack_result(w, &s, &d, false, 0, 0));
    assert_eq!(r, AttackResult::Critical);
}

#[test]
fn attackers_luck_skill_avoids_its_own_attack() {
    let (_, d) = t16_pair();
    let mut s = pc();
    if let Actor::Pc(p) = &mut s {
        p.skills2_2.insert(973, test_skill(973, 5));
    }
    // lv 5 → 20 %; R1 19 < 20 → Avoid after one draw
    let (r, args, _) = scripted(&[19], |w| attack_result(w, &s, &d, false, 0, 0));
    assert_eq!((r, args), (AttackResult::Avoid, vec![(0, 99)]));
}

#[test]
fn magic_attack_result_insight_draw_only_with_insight() {
    let (s, mut d) = t16_pair();
    let (r, args, _) = scripted(&[], |w| magic_attack_result(w, &s, &d));
    assert_eq!((r, args.len()), (AttackResult::Hit, 0));
    add(&mut d, "Insight", &[]);
    d.status.syaringan_rate = 30;
    let (r, args, _) = scripted(&[29], |w| magic_attack_result(w, &s, &d));
    assert_eq!((r, args), (AttackResult::Avoid, vec![(0, 100)]));
}

// ---- crit_bonus ----

fn t20_pair() -> (Actor, Actor) {
    let mut s = pc();
    s.status.hit_critical = 20;
    s.status.cri_skill = 5;
    let mut d = mob(1);
    d.status.avoid_critical = 10;
    (s, d)
}

#[test]
fn t20_crit_bonus() {
    let (s, d) = t20_pair();
    assert!((crit_bonus(&s, &d, 0) - 1.15).abs() < 1e-6);
}

#[test]
fn crit_bonus_cri_up() {
    let (s, mut d) = t20_pair();
    add(&mut d, "CriUp", &[]);
    d.status.cri_up_lv = 1;
    assert!((crit_bonus(&s, &d, 0) - 1.25).abs() < 1e-6);
}

/// Type gating (mob attacker ignores cri_item, PC adds race iris, other actors add nothing).
#[test]
fn crit_bonus_type_gating() {
    let mut s = mob(1);
    s.status.hit_critical = 20;
    s.status.cri_item = 30;
    let mut d = mob(1);
    d.status.criavd_item = 40;
    // mob: 20 vs 0 (criavd_item is PC-only) → 1.2
    assert!((crit_bonus(&s, &d, 0) - 1.2).abs() < 1e-6);
    let (mut s, mut d) = t20_pair();
    s.status.undead_cri_up_iris = 10;
    d.race = Race::UNDEAD;
    // 25 + 10 − 10 → 1.25
    assert!((crit_bonus(&s, &d, 0) - 1.25).abs() < 1e-6);
    let other = Actor::Pet(Box::default());
    assert!((crit_bonus(&other, &d, 0) - 1.0).abs() < 1e-6);
}

// ---- damage-down helpers ----

#[test]
fn pt_dmg_down_uses_up_iris() {
    let st = Status { pt_dmg_down_iris: 90, pt_dmg_up_iris: 120, ..Default::default() };
    assert_eq!(pt_dmg_down(true, &st, 100), 120);
    assert_eq!(pt_dmg_down(false, &st, 100), 100);
}

#[test]
fn element_down_gated_on_neutral_rate() {
    let mut st = Status { element_damage_down_rate: 50, ..Default::default() };
    assert_eq!(element_damage_down(&st, Element::Fire, 100), 100);
    st.neutral_damage_down_rate = 10;
    assert_eq!(element_damage_down(&st, Element::Fire, 100), 50);
    assert_eq!(element_damage_down(&st, Element::Neutral, 100), 90);
}

// ---- checkbuff ----

#[test]
fn checkbuff_damage_rate_and_soul_hand() {
    let mut tw = TestWorld::new();
    let (_, s) = tw.add_pc(FIXTURE_MAP, 0, 0);
    let (_, d) = tw.add_pc(FIXTURE_MAP, 100, 0);
    tw.w.actor_mut(s).unwrap().status.damage_rate = 1.5;
    assert_eq!(checkbuff(&mut tw.w, s, d, None, 3, 101), 151);
    tw.w.actor_mut(d).unwrap().buff.set(BuffFlag::SoulHand, true);
    // from the input, discarding the rate: 101 × 3
    assert_eq!(checkbuff(&mut tw.w, s, d, None, 3, 101), 303);
    assert_eq!(checkbuff(&mut tw.w, s, d, None, 3, -10), -2);
}

/// The Substitute swap zeroes the damage, resets `SubstituteRecordX` twice (intentional: `SubstituteRecordY` stays)
/// and teleports d.
#[test]
fn se18_se42_substitute() {
    let mut tw = TestWorld::new();
    let (_, s) = tw.add_pc(FIXTURE_MAP, 0, 0);
    let (_, d) = tw.add_pc(FIXTURE_MAP, 100, 0);
    {
        let a = tw.w.actor_mut(d).unwrap();
        a.hp = 100;
        add(a, "Substitute", &[]);
        a.t_int["SubstituteRecordX"] = 10;
        a.t_int["SubstituteRecordY"] = 20;
    }
    assert_eq!(checkbuff(&mut tw.w, s, d, None, 3, 500), 0);
    let a = tw.w.actor(d).unwrap();
    assert!(!a.status.additions.contains_key("Substitute"));
    assert_eq!((a.t_int["SubstituteRecordX"], a.t_int["SubstituteRecordY"]), (0, 20));
    // tile (10, 20) on the 256 × 256 fixture map
    assert_eq!((a.x, a.y), (-11750, 10750));
}
