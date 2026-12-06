//! `magic_attack`, `apply_damage`, `calc_damage` and weapon wear: the intentional quirks, the safety caps and the
//! position of the death penalty in the kill block. Strict scripted RNG needs lumeris-map-core's `testkit` feature (on
//! under `cargo test --workspace` through lumeris-skill's dev-dependency).
#![cfg(feature = "testkit")]

use std::sync::{Arc, Once};

use lumeris_db::actor::{Actor, ActorMob};
use lumeris_db::global::{Element, Race};
use lumeris_db::ids::{ActorId, ActorKey};
use lumeris_db::item::{ContainerType, EquipSlot, ItemDb};
use lumeris_db::map::MapFlags;
use lumeris_db::mob::{MobData, MobType};
use lumeris_db::skill::{Skill, SkillData};
use lumeris_map_core::combat::additions::{self, AdditionCore, BaseKind, Buff, Class};
use lumeris_map_core::combat::damage::calc_damage::calc_damage;
use lumeris_map_core::combat::damage::{self, AttackResult, CalcOpts, DefType, wear};
use lumeris_map_core::events::SkillArg;
use lumeris_map_core::testkit::{FIXTURE_MAP, TestWorld, fixture};
use lumeris_map_core::world::HandlerKind;
use lumeris_map_core::world::actors::{insert_actor, register_actor_with_id};
use lumeris_map_core::world::rng::RngTest;

const SWORD: u32 = 50_000_001;
const POTION: u32 = 50_000_002;
const SHIELD: u32 = 50_000_003;

fn tw() -> TestWorld {
    static INIT: Once = Once::new();
    INIT.call_once(|| {
        let mut gd = fixture();
        if let Some(m) = gd.maps.maps.get_mut(&FIXTURE_MAP) {
            m.flags = MapFlags::WRP;
        }
        // levels 1-2 of the game's EXP.csv, so `death_penalty` has an exp step to take.
        gd.exp = lumeris_db::exp::ExpTable::parse("1,0,0,0,0,0,0\n2,55,165,55,318,951,125000000\n", "EXP.csv").0;
        let row = |id: u32, ty: &str, set: &[(usize, &str)]| {
            let mut f = vec!["0".to_string(); 171];
            f[0] = id.to_string();
            f[3] = format!("i{id}");
            f[5] = ty.into();
            for (i, v) in set {
                f[*i] = (*v).into();
            }
            f.join(",")
        };
        let csv = [row(SWORD, "SWORD", &[(21, "10")]), row(POTION, "POTION", &[]), row(SHIELD, "SHIELD", &[])].join("\n");
        gd.items.items.add_csv("t.csv", &csv, &Default::default());
        lumeris_db::data::install(gd);
    });
    TestWorld::new()
}

fn items() -> &'static ItemDb {
    &lumeris_db::data::gd().items.items
}

fn mob(tw: &mut TestWorld, hp: u32) -> ActorKey {
    mob_typed(tw, hp, MobType::default())
}

fn mob_typed(tw: &mut TestWorld, hp: u32, mob_type: MobType) -> ActorKey {
    if !tw.w.maps.contains_key(&FIXTURE_MAP) {
        lumeris_map_core::world::instance::load_maps(&mut tw.w, &[FIXTURE_MAP]);
    }
    let mut m = ActorMob { base_data: Some(Arc::new(MobData { id: 1, name: "m".into(), mob_type, ..MobData::default() })), ..ActorMob::default() };
    m.base.map_id = FIXTURE_MAP;
    m.base.actor_id = ActorId(0x1000 + tw.w.next_gen);
    (m.base.hp, m.base.max_hp) = (hp, hp);
    let k = insert_actor(&mut tw.w, Actor::Mob(Box::new(m)), HandlerKind::Mob);
    assert!(register_actor_with_id(&mut tw.w, k, FIXTURE_MAP));
    k
}

fn pc(tw: &mut TestWorld) -> ActorKey {
    let (_, k) = tw.add_pc(FIXTURE_MAP, 10, 10);
    let a = tw.w.actor_mut(k).unwrap();
    (a.hp, a.max_hp) = (1000, 1000);
    k
}

fn skill(id: u32, level: u8) -> Skill {
    Skill { data: Arc::new(SkillData { id, ..SkillData::default() }), level, ..Skill::default() }
}

fn buff(tw: &mut TestWorld, a: ActorKey, name: &str) {
    let b = Buff::new(AdditionCore::new(name, BaseKind::Buff, None, 10_000, 10_000), Class::DefaultBuff);
    additions::apply(&mut tw.w, a, b);
}

fn matk(tw: &mut TestWorld, a: ActorKey, v: u16) {
    let st = &mut tw.w.actor_mut(a).unwrap().status;
    (st.min_matk, st.max_matk) = (v, v);
}

/// intentional: `magic_attack_14` ignores `no_reflect`, so a call with `no_reflect = true` still reflects.
#[test]
fn overload_14_drops_no_reflect() {
    let mut tw = tw();
    let s = pc(&mut tw);
    let t = mob(&mut tw, 500);
    buff(&mut tw, t, "MagicReflect");
    tw.w.rng_test = RngTest::default();
    let mut arg = SkillArg::default();
    damage::magic_attack_14(&mut tw.w, s, &[t], &mut arg, DefType::MDef, Element::Neutral, 50, -1.0, 0, false, true);
    assert!(!additions::has(&tw.w, t, "MagicReflect"));
    assert_eq!(arg.affected_actors, vec![s]);
    assert_eq!(arg.flag.len(), 1);
}

/// intentional: the skill 986 bonus is added to `matk_bonus` once per target and persists.
#[test]
fn skill_986_bonus_accumulates_per_target() {
    let mut tw = tw();
    let s = pc(&mut tw);
    tw.w.pc_mut(s).unwrap().skills3.insert(986, skill(986, 5));
    tw.w.actor_mut(s).unwrap().status.attack_elements_item[Element::Neutral] = 50;
    matk(&mut tw, s, 100);
    let (a, b) = (mob(&mut tw, 500), mob(&mut tw, 500));
    tw.w.rng_test = RngTest::strict([100, 6000, 100, 6000]);
    let mut arg = SkillArg::default();
    damage::magic_attack_10(&mut tw.w, s, &[a, b], &mut arg, Element::Neutral, 50, -4.0, 0);
    // rates 0.03 * 50 = 1.5: -4 + 1.5 = -2.5, then -1.0
    assert_eq!(arg.hp, vec![-250, -100]);
    assert_eq!(tw.w.rng_test.args(), vec![(100, 100), (0, 6000), (100, 100), (0, 6000)]);
}

/// intentional: `magic_reduce_rate` is subtracted from the damage once more after the division, then truncated.
#[test]
fn magic_reduce_rate_subtracted_again() {
    let mut tw = tw();
    let s = pc(&mut tw);
    let t = mob(&mut tw, 500);
    tw.w.actor_mut(t).unwrap().status.magic_reduce_rate = 2.0;
    tw.w.rng_test = RngTest::strict([6000]);
    let mut arg = SkillArg::default();
    damage::magic_attack_14(&mut tw.w, s, &[t], &mut arg, DefType::MDef, Element::Neutral, 50, -100.0, 0, true, false);
    assert_eq!(arg.hp, vec![-52]);
}

/// intentional: a BIRD target reads the attacker's human iris.
#[test]
fn bird_reads_human_iris() {
    let mut tw = tw();
    let s = pc(&mut tw);
    tw.w.actor_mut(s).unwrap().status.human_dmg_up_iris = 150;
    matk(&mut tw, s, 100);
    let t = mob(&mut tw, 500);
    tw.w.actor_mut(t).unwrap().race = Race::BIRD;
    tw.w.rng_test = RngTest::strict([100, 6000]);
    let mut arg = SkillArg::default();
    damage::magic_attack_10(&mut tw.w, s, &[t], &mut arg, Element::Neutral, 50, -1.0, 0);
    assert_eq!(arg.hp, vec![-150]);
}

/// Pressure on a non-PC target is skipped: no draw and no error.
#[test]
fn pressure_on_mob_is_skipped() {
    let mut tw = tw();
    let (s, d) = (mob(&mut tw, 500), mob(&mut tw, 500));
    tw.w.actor_mut(d).unwrap().status.pressure_lv = 3;
    tw.w.rng_test = RngTest::strict([]);
    damage::apply_damage_2(&mut tw.w, s, d, 10, false, None);
    assert!(tw.w.rng_test.args().is_empty());
}

/// intentional: no break after a Pressure hit — every later qualifying threshold rolls again.
#[test]
fn pressure_rolls_every_threshold() {
    let mut tw = tw();
    let s = mob(&mut tw, 500);
    let d = pc(&mut tw);
    tw.w.pc_mut(d).unwrap().skills3.insert(1113, skill(1113, 4));
    let a = tw.w.actor_mut(d).unwrap();
    a.hp = 100;
    a.status.pressure_lv = 4;
    tw.w.rng_test = RngTest::strict([0, 0, 0]);
    damage::apply_damage_2(&mut tw.w, s, d, 1, false, None);
    assert_eq!(tw.w.rng_test.args(), vec![(0, 100); 3]);
}

/// intentional: `do_damage_1` ignores `ignore`, so any value gives the same result for the same draws.
#[test]
fn do_damage_drops_ignore() {
    let run = |ignore: f32| {
        let mut tw = tw();
        let (s, d) = (mob(&mut tw, 500), mob(&mut tw, 5000));
        matk(&mut tw, s, 300);
        tw.w.rng = rand::SeedableRng::seed_from_u64(7);
        tw.w.rng_test = RngTest::default();
        damage::do_damage_1(&mut tw.w, false, s, d, None, DefType::MDef, Element::Neutral, 50, 1.0, ignore);
        (tw.w.resolve(d).unwrap().actor.hp, tw.w.rng_test.args())
    };
    assert_eq!(run(0.0), run(0.9));
}

fn opts() -> CalcOpts {
    CalcOpts {
        def_type: DefType::Def,
        element: Element::Neutral,
        ele_value: 0,
        atk_bonus: 1.0,
        skill_cri_bonus: 0,
        cri_damage_bonus: 0,
        ignore: 0.0,
    }
}

/// intentional: `calc_damage` applies the attacker's own type discount.
#[test]
fn calc_damage_uses_attacker_discount() {
    let mut tw = tw();
    let (s, d) = (mob(&mut tw, 500), mob(&mut tw, 5000));
    let st = &mut tw.w.actor_mut(s).unwrap().status;
    (st.min_atk1, st.max_atk1, st.damage_atk1_discount) = (100, 100, 0.5);
    tw.w.rng_test = RngTest::default();
    let mut arg = SkillArg::default();
    let o = opts();
    let (dmg, _) = calc_damage(&mut tw.w, true, s, d, Some(&mut arg), &o);
    assert_eq!(dmg, 50);
}

/// intentional: a physical `calc_damage` with no arg returns (0, Miss).
#[test]
fn physical_calc_damage_without_arg() {
    let mut tw = tw();
    let (s, d) = (mob(&mut tw, 500), mob(&mut tw, 500));
    tw.w.rng_test = RngTest::default();
    let o = opts();
    assert_eq!(calc_damage(&mut tw.w, true, s, d, None, &o), (0, AttackResult::Miss));
}

/// A destroyed weapon without a repair item deletes itself, not the last item added to the inventory.
#[test]
fn destroyed_weapon_deletes_itself() {
    let mut tw = tw();
    let k = pc(&mut tw);
    let p = tw.w.pc_mut(k).unwrap();
    for c in [ContainerType::Body, ContainerType::RightBag] {
        p.inventory.set_max_payload(c, 100_000);
        p.inventory.set_max_volume(c, 100_000);
    }
    let mut sword = items().new_item(SWORD, true);
    (sword.durability, sword.max_durability) = (0, 10);
    p.inventory.add_item(ContainerType::RightHand, sword, items()).unwrap();
    let potion = p.inventory.add_item(ContainerType::Body, items().new_item(POTION, true), items()).unwrap().slot;
    tw.w.rng_test = RngTest::strict([0]);
    wear::weapon_worn(&mut tw.w, k);
    let inv = &tw.w.pc(k).unwrap().inventory;
    assert!(inv.equipment(EquipSlot::RightHand).is_none());
    assert!(inv.get_item_by(SWORD, lumeris_db::item::types::SearchType::ItemId).is_none());
    assert!(inv.get_item(potion).is_some());
}

/// A PC killed by a PC on a WRP map runs `death_penalty`, then `process_wrp`, inside the kill block.
#[test]
fn death_penalty_then_wrp_at_expected_position() {
    let mut tw = tw();
    let (s, d) = (pc(&mut tw), pc(&mut tw));
    let p = tw.w.pc_mut(d).unwrap();
    (p.cexp, p.jexp) = (1000, 1000);
    p.set_level(1);
    p.set_wrp(10);
    let (ws, wd) = (tw.w.pc(s).unwrap().wrp(), tw.w.pc(d).unwrap().wrp());
    tw.w.actor_mut(d).unwrap().hp = 0;
    tw.w.rng_test = RngTest::default();
    damage::apply_damage_2(&mut tw.w, s, d, 10, false, None);
    assert!(tw.w.pc(d).unwrap().cexp < 1000);
    assert_ne!(tw.w.pc(s).unwrap().wrp(), ws);
    assert_ne!(tw.w.pc(d).unwrap().wrp(), wd);
}

/// The kill block runs with the default hooks in place: a PC victim at 0 HP goes through it to `on_die` (its
/// auto-revive roll is the last draw) without a panic.
#[test]
fn kill_block_runs_with_stubs() {
    let mut tw = tw();
    let (s, d) = (pc(&mut tw), pc(&mut tw));
    tw.w.actor_mut(d).unwrap().hp = 0;
    tw.w.rng_test = RngTest::strict([6000, 3500, 99]);
    damage::apply_damage_2(&mut tw.w, s, d, 100, false, None);
    assert_eq!(tw.w.rng_test.args(), vec![(0, 6000), (0, 3500), (0, 99)]);
}

/// Only the eleven NOTOUCH types are skipped, and a skipped target does not advance the result slot; INSECT_NOTOUCH
/// is attacked and takes the freed slot 0.
#[test]
fn magic_skips_only_the_notouch_list() {
    let mut tw = tw();
    let s = mob(&mut tw, 500);
    let skip = mob_typed(&mut tw, 500, MobType::ANIMAL_NOTOUCH);
    let hit = mob_typed(&mut tw, 500, MobType::INSECT_NOTOUCH);
    tw.w.rng_test = RngTest::strict([]);
    let mut arg = SkillArg::default();
    damage::magic_attack_14(&mut tw.w, s, &[skip, hit], &mut arg, DefType::MDef, Element::Neutral, 50, -100.0, 0, true, false);
    assert_eq!(arg.hp, vec![-100, 0]);
}

/// intentional: a missing `DispelField` variable aborts the call: no damage, no flag.
#[test]
fn dispel_field_without_variable_aborts() {
    let mut tw = tw();
    let s = mob(&mut tw, 500);
    let t = mob(&mut tw, 500);
    buff(&mut tw, t, "DispelField");
    tw.w.rng_test = RngTest::strict([]);
    let mut arg = SkillArg::default();
    damage::magic_attack_14(&mut tw.w, s, &[t], &mut arg, DefType::MDef, Element::Neutral, 50, -100.0, 0, true, false);
    assert_eq!((arg.hp, arg.flag), (vec![0], vec![0]));
}

/// Security: reflex odds >= 1.0 with a shield would bounce a self-targeted spell forever; the chain is capped
/// instead of overflowing the stack.
#[test]
fn reflex_self_bounce_is_bounded() {
    let mut tw = tw();
    let s = pc(&mut tw);
    let p = tw.w.pc_mut(s).unwrap();
    p.inventory.add_item(ContainerType::LeftHand, items().new_item(SHIELD, true), items()).unwrap();
    p.status.reflex_odds = 2.0;
    tw.w.rng_test = RngTest::default();
    let mut arg = SkillArg::default();
    damage::magic_attack_14(&mut tw.w, s, &[s], &mut arg, DefType::MDef, Element::Neutral, 50, -1.0, 0, true, false);
    assert_eq!(arg.affected_actors, vec![s]);
}
