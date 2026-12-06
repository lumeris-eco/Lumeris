//! `physical_attack`, `process_attack_possession` and the arrow / card ammo use (`get_long_arrow` /
//! `get_long_card`), under a strict scripted RNG. Needs the `testkit` feature (`cargo test --workspace` unifies it on
//! through lumeris-skill's dev-dependency).
#![cfg(feature = "testkit")]

use std::sync::{Arc, Once};

use lumeris_db::actor::{Actor, ActorMob};
use lumeris_db::data::GameData;
use lumeris_db::global::{Element, PossessionPosition};
use lumeris_db::ids::ActorKey;
use lumeris_db::item::{ContainerType, EquipSlot};
use lumeris_db::mob::{MobData, MobType};
use lumeris_db::skill::Skill;
use lumeris_map_core::combat::damage::{self, DefType, possession};
use lumeris_map_core::combat::{damage::ammo, flag};
use lumeris_map_core::events::SkillArg;
use lumeris_map_core::testkit::{FIXTURE_MAP, TestWorld, fixture};
use lumeris_map_core::world::World;
use lumeris_map_core::world::actors::{current_key, insert_actor, register_actor};
use lumeris_map_core::world::rng::RngTest;
use lumeris_map_core::world::HandlerKind;

const BOW: u32 = 9101;
const ARROW: u32 = 9102;
const SWORD: u32 = 9103;

fn install() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let row = |id: u32, ty: &str| {
            let mut f = vec!["0".to_string(); 171];
            (f[0], f[5]) = (id.to_string(), ty.into());
            f.join(",")
        };
        let mut gd: GameData = fixture();
        let csv = [row(BOW, "BOW"), row(ARROW, "ARROW"), row(SWORD, "SWORD")].join("\n");
        gd.items.items.add_csv("t.csv", &csv, &Default::default());
        lumeris_db::data::install(gd);
    });
}

fn world() -> TestWorld {
    install();
    TestWorld::new()
}

/// A mob on the fixture map with the shared hit inputs (hit_melee 50 / avoid_melee 100, Lv 30 attacker vs Lv 40).
fn mob(w: &mut World, ty: MobType, level: u8) -> ActorKey {
    let mut m = ActorMob { level, ..Default::default() };
    m.base_data = Some(Arc::new(MobData { mob_type: ty, ..Default::default() }));
    let mut a = Actor::Mob(Box::new(m));
    (a.map_id, a.x, a.y, a.hp, a.max_hp) = (FIXTURE_MAP, 1000, 1000, 1000, 1000);
    (a.status.hit_melee, a.status.avoid_melee) = (50, 100);
    let k = insert_actor(w, a, HandlerKind::Mob);
    register_actor(w, k, FIXTURE_MAP);
    current_key(w, k).unwrap_or(k)
}

/// The attacker: min/max atk1 100/110, aspd 0.
fn attacker(w: &mut World) -> ActorKey {
    let s = mob(w, MobType::default(), 30);
    let a = w.actor_mut(s).unwrap();
    (a.status.min_atk1, a.status.max_atk1) = (100, 110);
    s
}

fn script(w: &mut World, v: impl IntoIterator<Item = i32>) {
    w.rng_test = RngTest::strict(v);
}

#[track_caller]
fn draws(w: &World) -> Vec<(i32, i32)> {
    assert!(w.rng_test.script.is_empty(), "unused draws {:?}", w.rng_test.script);
    w.rng_test.args()
}

fn give(w: &mut World, pc: ActorKey, c: ContainerType, id: u32, stack: u16) -> u32 {
    let items = &lumeris_db::data::gd().items.items;
    let mut it = items.new_item(id, true);
    it.stack = stack;
    let p = w.pc_mut(pc).unwrap();
    p.inventory.add_item(c, it, items).unwrap();
    p.inventory.last_item().unwrap()
}

fn stack(w: &World, pc: ActorKey, s: EquipSlot) -> u16 {
    w.pc(pc).unwrap().inventory.equipment(s).map_or(0, |i| i.stack)
}

/// aspd 300, `delay_rate` 1.5 (combo 1), perc 0 → 2000 − 600 = 1400 × 1.5 = 2100. The only target is skipped
/// (NOTOUCH), so nothing is drawn.
#[test]
fn delay_combo() {
    let mut t = world();
    let w = &mut t.w;
    let s = attacker(w);
    w.actor_mut(s).unwrap().status.aspd = 300;
    let d = mob(w, MobType::ANIMAL_NOTOUCH, 40);
    script(w, []);
    let mut arg = SkillArg { delay_rate: 1.5, ..SkillArg::default() };
    assert_eq!(damage::physical_attack_1(w, s, d, &mut arg, Element::Neutral, 1.0), 0);
    assert_eq!(arg.delay, 2100);
    assert_eq!(draws(w), []);
}

/// aspd 750 + aspd_skill 100 → capped at 800 → 2000 − 1600 = 400.
#[test]
fn delay_cap() {
    let mut t = world();
    let w = &mut t.w;
    let s = attacker(w);
    (w.actor_mut(s).unwrap().status.aspd, w.actor_mut(s).unwrap().status.aspd_skill) = (750, 100);
    let d = mob(w, MobType::ANIMAL_NOTOUCH, 40);
    script(w, []);
    let mut arg = SkillArg::default();
    damage::physical_attack_1(w, s, d, &mut arg, Element::Neutral, 1.0);
    assert_eq!(arg.delay, 400);
    assert_eq!(draws(w), []);
}

/// One possessor at CHEST, `possession_cancel` 10, R=[50, 5]: 50 ≥ 10 keeps it, 5 < 12 hits it.
#[test]
fn possession_chest() {
    let mut t = world();
    let (_, host) = t.add_pc(FIXTURE_MAP, 1000, 1000);
    let (_, p) = t.add_pc(FIXTURE_MAP, 1000, 1000);
    let w = &mut t.w;
    give(w, host, ContainerType::RightHand, SWORD, 1);
    let pc_char = w.pc(p).unwrap().char_id;
    w.pc_mut(host).unwrap().inventory.equipment_mut(EquipSlot::RightHand).unwrap().possessioned_actor = Some(pc_char);
    let pp = w.pc_mut(p).unwrap();
    (pp.possession_position, pp.status.possession_cancel) = (PossessionPosition::Chest, 10);
    script(w, [50, 5]);
    assert_eq!(possession::process_attack_possession(w, host), vec![p]);
    assert_eq!(draws(w), [(0, 99), (0, 99)]);
    // cancelled: no position draw
    script(w, [9]);
    assert!(possession::process_attack_possession(w, host).is_empty());
    assert_eq!(draws(w), [(0, 99)]);
}

fn archer(t: &mut TestWorld, skill_2035: Option<u8>) -> ActorKey {
    let (_, pc) = t.add_pc(FIXTURE_MAP, 1000, 1000);
    give(&mut t.w, pc, ContainerType::RightHand, BOW, 1);
    give(&mut t.w, pc, ContainerType::LeftHand, ARROW, 10);
    if let Some(lv) = skill_2035 {
        let data = Arc::new(lumeris_db::skill::SkillData { id: 2035, ..Default::default() });
        t.w.pc_mut(pc).unwrap().skills.insert(2035, Skill { data, level: lv, job_lv: 0, no_save: false });
    }
    pc
}

/// Skill 2035 at level 3, R=[29]: 29 ≥ 30 fails → no arrow is used.
#[test]
fn getlong_arrow_saved() {
    let mut t = world();
    let pc = archer(&mut t, Some(3));
    script(&mut t.w, [29]);
    ammo::get_long_arrow(&mut t.w, pc, &mut SkillArg::default());
    assert_eq!(stack(&t.w, pc, EquipSlot::LeftHand), 10);
    script(&mut t.w, [30]);
    ammo::get_long_arrow(&mut t.w, pc, &mut SkillArg::default());
    assert_eq!(stack(&t.w, pc, EquipSlot::LeftHand), 9);
    assert_eq!(draws(&t.w), [(0, 99)]);
}

/// Without skill 2035 one arrow is always used and nothing is drawn.
#[test]
fn getlong_arrow_without_2035_always_uses_one() {
    let mut t = world();
    let pc = archer(&mut t, None);
    script(&mut t.w, []);
    ammo::get_long_arrow(&mut t.w, pc, &mut SkillArg::default());
    assert_eq!(stack(&t.w, pc, EquipSlot::LeftHand), 9);
    assert_eq!(draws(&t.w), []);
}

/// A normal bow attack consumes ammo before the targets (here the only target is skipped).
#[test]
fn normal_bow_attack_uses_an_arrow() {
    let mut t = world();
    let pc = archer(&mut t, None);
    let d = mob(&mut t.w, MobType::ANIMAL_NOTOUCH, 40);
    script(&mut t.w, []);
    damage::physical_attack_1(&mut t.w, pc, d, &mut SkillArg::default(), Element::Neutral, 1.0);
    assert_eq!(stack(&t.w, pc, EquipSlot::LeftHand), 9);
}

/// s mob atk 100/110 on a def-0 mob, R=[6, 10, 40, 17, 105]: Hit, atk 105, flag 0x2001, hp[0] 105, delay 2000.
#[test]
fn one_mob_target() {
    let mut t = world();
    let w = &mut t.w;
    let s = attacker(w);
    let d = mob(w, MobType::default(), 40);
    script(w, [6, 10, 40, 17, 105]);
    let mut arg = SkillArg::default();
    assert_eq!(damage::physical_attack_1(w, s, d, &mut arg, Element::Neutral, 1.0), 105);
    assert_eq!((arg.flag.clone(), arg.hp.clone(), arg.delay), (vec![0x2001], vec![105], 2000));
    assert_eq!(w.actor(d).unwrap().hp, 895);
    assert_eq!(draws(w), [(1, 100), (1, 100), (1, 100), (1, 100), (100, 110)]);
}

/// [NOTOUCH mob, mob]: slot 0 gets the hit mob's 0x2001/105, slot 1 stays 0/0 (a skipped target takes no slot).
#[test]
fn notouch_shifts_slots() {
    let mut t = world();
    let w = &mut t.w;
    let s = attacker(w);
    let n = mob(w, MobType::PLANT_NOTOUCH, 40);
    let d = mob(w, MobType::default(), 40);
    script(w, [6, 10, 40, 17, 105]);
    let mut arg = SkillArg::default();
    assert_eq!(damage::physical_attack_2(w, s, &[n, d], &mut arg, Element::Neutral, 1.0), 105);
    assert_eq!((arg.flag, arg.hp), (vec![0x2001, 0], vec![105, 0]));
    assert_eq!(draws(w), [(1, 100), (1, 100), (1, 100), (1, 100), (100, 110)]);
}

/// With `set_atk` (no element roll): the skipped NOTOUCH target leaves the last slot empty.
#[test]
fn skip_keeps_counter() {
    let mut t = world();
    let w = &mut t.w;
    let s = attacker(w);
    let n = mob(w, MobType::NONE_NOTOUCH, 40);
    let d = mob(w, MobType::default(), 40);
    script(w, [6, 10, 40, 17]);
    let mut arg = SkillArg::default();
    damage::physical_attack_4(w, s, &[n, d], &mut arg, DefType::Def, Element::Neutral, 0, 50.0, true);
    assert_eq!((arg.flag, arg.hp), (vec![flag::HP_DAMAGE | flag::ATTACK_EFFECT, 0], vec![50, 0]));
    assert_eq!(draws(w), [(1, 100); 4]);
}

/// intentional: the body returns the last target's damage, not the sum; a miss keeps the stale damage.
#[test]
fn returns_last_target_damage() {
    let mut t = world();
    let w = &mut t.w;
    let s = attacker(w);
    let a = mob(w, MobType::default(), 40);
    let b = mob(w, MobType::default(), 40);
    w.actor_mut(b).unwrap().status.def = 50;
    // a: Hit → 300; b: Hit → 300 × 0.5, truncated = 150
    script(w, [6, 10, 40, 17, 6, 10, 40, 17]);
    let mut arg = SkillArg::default();
    let r = damage::physical_attack_4(w, s, &[a, b], &mut arg, DefType::Def, Element::Neutral, 0, 300.0, true);
    assert_eq!((r, arg.hp.clone()), (150, vec![300, 150]));
    assert_eq!(draws(w), [(1, 100); 8]);
    // a: Hit → 300; b: Miss (70 > 64.29) → flag MISS, return stays 300
    script(w, [6, 10, 40, 17, 6, 70]);
    let mut arg = SkillArg::default();
    let r = damage::physical_attack_4(w, s, &[a, b], &mut arg, DefType::Def, Element::Neutral, 0, 300.0, true);
    assert_eq!((r, arg.flag.clone()), (300, vec![flag::HP_DAMAGE | flag::ATTACK_EFFECT, flag::MISS]));
    assert_eq!(draws(w), [(1, 100); 6]);
}

/// A kill sets DIE with the hp slot; the HP write never wraps (target HP 100, damage 300).
#[test]
fn kill_sets_die_flag() {
    let mut t = world();
    let w = &mut t.w;
    let s = attacker(w);
    let d = mob(w, MobType::default(), 40);
    w.actor_mut(d).unwrap().hp = 100;
    script(w, [6, 10, 40, 17]);
    let mut arg = SkillArg::default();
    damage::physical_attack_4(w, s, &[d], &mut arg, DefType::Def, Element::Neutral, 0, 300.0, true);
    assert_eq!((arg.flag, arg.hp), (vec![flag::DIE | flag::HP_DAMAGE | flag::ATTACK_EFFECT], vec![300]));
    assert_eq!(draws(w), [(1, 100); 4]);
}

/// intentional: more than 10 targets go through `do_damage` one by one and return 0 (`do_damage` is tested
/// elsewhere).
#[test]
fn more_than_ten_targets_return_zero() {
    let mut t = world();
    let w = &mut t.w;
    let s = attacker(w);
    let ds: Vec<_> = (0..11).map(|_| mob(w, MobType::default(), 40)).collect();
    let mut arg = SkillArg::default();
    assert_eq!(damage::physical_attack_2(w, s, &ds, &mut arg, Element::Neutral, 1.0), 0);
    assert!(arg.flag.is_empty());
}

/// `physical_reduce_rate` > 100 on a huge hit: the reduction 6e9 becomes `i32::MIN` and the subtraction wraps
/// (2e9 − `i32::MIN` → −147483648); intentional: it wraps and never panics in a debug build.
#[test]
fn physical_reduce_rate_wraps() {
    let mut t = world();
    let w = &mut t.w;
    let s = attacker(w);
    let d = mob(w, MobType::default(), 40);
    w.actor_mut(d).unwrap().status.physical_reduce_rate = 200.0;
    script(w, [6, 10, 40, 17]);
    let mut arg = SkillArg::default();
    damage::physical_attack_4(w, s, &[d], &mut arg, DefType::Def, Element::Neutral, 0, 2_000_000_000.0, true);
    assert_eq!(arg.hp, vec![-147_483_648]);
    assert_eq!(draws(w), [(1, 100); 4]);
}

/// Security: two mobs with ArtFullTrap4 that always hit would counter each other's counter until the stack
/// overflows. A counter swing never counters back: one attack plus one counter.
#[test]
fn counter_does_not_recurse() {
    use lumeris_map_core::combat::additions::{self, concrete::default_buff};
    let mut t = world();
    let w = &mut t.w;
    let s = attacker(w);
    let d = attacker(w);
    for k in [s, d] {
        additions::apply(w, k, default_buff(None, "ArtFullTrap4", 60000));
    }
    // non-strict: every draw is 10 → Hit, atk 10, no guard
    w.rng_test = RngTest { script: std::iter::repeat_n(10, 10_000).collect(), ..RngTest::default() };
    let mut arg = SkillArg::default();
    damage::physical_attack_1(w, s, d, &mut arg, Element::Neutral, 1.0);
    let (sh, dh) = (w.actor(s).unwrap().hp, w.actor(d).unwrap().hp);
    assert!(sh < 1000 && dh < 1000, "both hit once: {sh} {dh}");
    assert!(w.rng_test.script.len() > 10_000 - 20, "no counter chain: {} draws", 10_000 - w.rng_test.script.len());
}

/// Security: a missed revenge swing clears `miss_revenge_hit`, so the next hit is not forced critical.
#[test]
fn miss_revenge_flag_cleared_after_swing() {
    let mut t = world();
    let w = &mut t.w;
    let s = attacker(w);
    let d = mob(w, MobType::default(), 40);
    w.actor_mut(s).unwrap().status.miss_revenge_rate = 50;
    // Miss (70), revenge roll 0 < 50 → revenge swing: Miss (70), its own revenge roll 100 fails
    script(w, [6, 70, 0, 6, 70, 100]);
    let mut arg = SkillArg::default();
    damage::physical_attack_1(w, s, d, &mut arg, Element::Neutral, 1.0);
    assert_eq!(draws(w), [(1, 100), (1, 100), (0, 100), (1, 100), (1, 100), (0, 100)]);
    assert!(!w.actor(s).unwrap().status.miss_revenge_hit);
}
