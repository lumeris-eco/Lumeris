//! The concrete additions against fixed test vectors. The behaviours are driven directly (start / update / end in
//! the order the addition lifecycle calls them), so these tests pin each behaviour independently of the timer;
//! whole-lifecycle timing is covered by the framework tests.

use std::sync::Arc;

use lumeris_db::actor::{Actor, ActorMob};
use lumeris_db::buff::BuffFlag;
use lumeris_db::global::{AbnormalStatus, Element};
use lumeris_db::ids::ActorKey;
use lumeris_db::item::ContainerType;
use lumeris_db::mob::{MobData, MobType};
use lumeris_map_core::combat::additions::concrete::*;
use lumeris_map_core::combat::additions::{self, AdditionPlaceholder, Buff, has};
use lumeris_map_core::testkit::{FIXTURE_MAP, TestWorld, hex};
use lumeris_map_core::world::actors::{current_key, insert_actor, register_actor};
use lumeris_map_core::world::{HandlerKind, World};

fn mob(w: &mut World, mob_type: MobType, hp: u32, max_hp: u32) -> ActorKey {
    if !w.maps.contains_key(&FIXTURE_MAP) {
        lumeris_map_core::world::instance::load_maps(w, &[FIXTURE_MAP]);
    }
    let mut m = ActorMob {
        base_data: Some(Arc::new(MobData { id: 10010100, speed: 410, mob_type, ..Default::default() })),
        ..Default::default()
    };
    m.x = 50;
    m.y = 50;
    m.hp = hp;
    m.max_hp = max_hp;
    let k = insert_actor(w, Actor::Mob(Box::new(m)), HandlerKind::Mob);
    assert!(register_actor(w, k, FIXTURE_MAP));
    current_key(w, k).expect("registered")
}

fn start(w: &mut World, a: ActorKey, b: &mut Buff) {
    b.core.activated = true;
    for x in &mut b.beh {
        x.start(w, a, &mut b.core);
    }
}

fn tick(w: &mut World, a: ActorKey, b: &mut Buff) {
    for x in &mut b.beh {
        x.update(w, a, &mut b.core);
    }
}

fn end(w: &mut World, a: ActorKey, b: &mut Buff) {
    for x in &mut b.beh {
        x.end(w, a, &mut b.core);
    }
}

/// The placeholder slot the lifecycle timer leaves while the object is out for its own update.
fn hold(w: &mut World, a: ActorKey, b: &Buff) {
    w.actor_mut(a)
        .expect("actor")
        .status
        .additions
        .insert(b.core.name.clone(), Box::new(AdditionPlaceholder { serial: 0 }));
}

fn word0(w: &World, a: ActorKey) -> u32 {
    w.actor(a).expect("actor").buff.words()[0]
}

#[test]
fn v3_poison() {
    let mut t = TestWorld::new();
    let m = mob(&mut t.w, MobType::HUMAN, 1000, 1234);
    {
        let s = &mut t.w.actor_mut(m).expect("mob").status;
        (s.max_atk_bs, s.min_atk_bs, s.max_matk_bs, s.min_matk_bs) = (101, 51, 9, 0);
    }
    let mut b = poison(&mut t.w, None, m, 10000);
    assert_eq!(
        (b.core.name.as_str(), b.core.lifetime_ms, b.core.period_ms, b.core.enabled),
        ("Poison", 10000, 2000, true)
    );
    start(&mut t.w, m, &mut b);
    for (k, v) in [("max_atk1", 50), ("max_atk3", 50), ("min_atk2", 25), ("min_matk", 0), ("max_matk", 4)] {
        assert_eq!(b.core.var(&format!("Poison_{k}")), v, "{k}");
    }
    let s = &t.w.actor(m).expect("mob").status;
    assert_eq!(
        (s.max_atk1_skill, s.max_atk3_skill, s.min_atk1_skill, s.max_matk_skill, s.min_matk_skill),
        (-50, -50, -25, -4, 0)
    );
    assert_eq!(word0(&t.w, m), 1);
    let mut hp = Vec::new();
    for _ in 0..5 {
        tick(&mut t.w, m, &mut b);
        hp.push(t.w.actor(m).expect("mob").hp);
    }
    assert_eq!(hp, [940, 880, 820, 760, 700]);
    end(&mut t.w, m, &mut b);
    let s = &t.w.actor(m).expect("mob").status;
    assert_eq!((s.max_atk1_skill, s.min_atk3_skill, s.max_matk_skill), (0, 0, 0));
    assert_eq!(word0(&t.w, m), 0);
    // never below 1
    t.w.actor_mut(m).expect("mob").hp = 50;
    tick(&mut t.w, m, &mut b);
    assert_eq!(t.w.actor(m).expect("mob").hp, 1);
}

#[test]
fn v4_stone() {
    let mut t = TestWorld::new();
    let m = mob(&mut t.w, MobType::HUMAN, 100, 100);
    t.w.actor_mut(m).expect("mob").elements[Element::Earth] = 20;
    let mut b = stone(&mut t.w, None, m, 5000);
    assert_eq!((b.core.lifetime_ms, b.core.period_ms), (5000, 100));
    start(&mut t.w, m, &mut b);
    assert_eq!((b.core.var("StoneFrozenElement"), t.w.actor(m).expect("mob").elements[Element::Earth]), (80, 100));
    assert_eq!(word0(&t.w, m), 1 << 1);
    end(&mut t.w, m, &mut b);
    assert_eq!(t.w.actor(m).expect("mob").elements[Element::Earth], 20);
}

#[test]
fn resist_sleep() {
    let mut t = TestWorld::new();
    let m = mob(&mut t.w, MobType::HUMAN, 100, 100);
    for (abn, l) in [(99, 10000), (100, 0), (250, -10000)] {
        t.w.actor_mut(m).expect("mob").abnormal[AbnormalStatus::Sleep] = abn;
        let b = sleep(&mut t.w, None, m, 10000);
        assert_eq!((b.core.lifetime_ms, b.core.period_ms), (l, l), "abn {abn}");
    }
    let mut b = sleep(&mut t.w, None, m, 10000);
    start(&mut t.w, m, &mut b);
    assert_eq!(word0(&t.w, m), 1 << 3);
    end(&mut t.w, m, &mut b);
    assert_eq!(word0(&t.w, m), 0);
}

#[test]
fn v6_boss_stun_twice() {
    let mut t = TestWorld::new();
    let boss = mob(&mut t.w, MobType::HUMAN_BOSS, 100, 100);
    let first = stun(&mut t.w, None, boss, 5000);
    assert!(first.core.enabled);
    assert!(has(&t.w, boss, "BOSSStunImmune"));
    let second = stun(&mut t.w, None, boss, 5000);
    assert!(!second.core.enabled);
    // every boss block: Poison's immunity lives 60 s, Freeze also refuses under DebuffDef
    let p = poison(&mut t.w, None, boss, 5000);
    assert!(p.core.enabled && has(&t.w, boss, "BOSSPoisonImmune"));
    let plain = mob(&mut t.w, MobType::HUMAN, 100, 100);
    assert!(stun(&mut t.w, None, plain, 5000).core.enabled);
    assert!(!has(&t.w, plain, "BOSSStunImmune"));
}

#[test]
fn medicine_period() {
    let mut t = TestWorld::new();
    let (_, pc) = t.add_pc(FIXTURE_MAP, 10, 10);
    for (m, p) in
        [(0, 2000), (333, 1334), (500, 1000), (667, 666), (750, 500), (889, 222), (999, 1), (1000, 0), (1200, -400)]
    {
        t.w.pc_mut(pc).expect("pc").status.cspd = m;
        assert_eq!(medicine1(&t.w, None, pc, 10000).core.period_ms, p, "cspd {m}");
        t.w.pc_mut(pc).expect("pc").status.cspd = 0;
        t.w.pc_mut(pc).expect("pc").status.aspd = m;
        assert_eq!(medicine3(&t.w, None, pc, 10000).core.period_ms, p, "aspd {m}");
        t.w.pc_mut(pc).expect("pc").status.aspd = 0;
    }
}

fn food_fighter(w: &mut World, a: ActorKey, v: i32) {
    let mut ff = default_passive_skill(None, "FoodFighter", true);
    ff.core.set_var("FoodFighter", v);
    w.actor_mut(a).expect("actor").status.additions.insert("FoodFighter".into(), Box::new(ff));
}

#[test]
fn medicine1_end() {
    let mut t = TestWorld::new();
    let (_, pc) = t.add_pc(FIXTURE_MAP, 10, 10);
    food_fighter(&mut t.w, pc, 20);
    {
        let p = t.w.pc_mut(pc).expect("pc");
        (p.base.hp, p.base.max_hp, p.status.hp_medicine) = (800, 1000, 300);
    }
    let mut b = medicine1(&t.w, None, pc, 10000);
    start(&mut t.w, pc, &mut b);
    assert_eq!(b.core.var("MedicineHealing1"), 300);
    end(&mut t.w, pc, &mut b);
    let p = t.w.pc(pc).expect("pc");
    assert_eq!((p.base.hp, p.status.hp_medicine), (1000, 0));
    // overflow: max_hp 100, Var 150, HP 50, no FoodFighter → `100 - 150` would wrap to HP 200; security: caps at 100
    t.w.pc_mut(pc).expect("pc").status.additions.remove("FoodFighter");
    {
        let p = t.w.pc_mut(pc).expect("pc");
        (p.base.hp, p.base.max_hp, p.status.hp_medicine) = (50, 100, 150);
    }
    let mut b = medicine1(&t.w, None, pc, 10000);
    start(&mut t.w, pc, &mut b);
    end(&mut t.w, pc, &mut b);
    assert_eq!(t.w.pc(pc).expect("pc").base.hp, 100);
}

#[test]
fn food_fighter_rate() {
    let mut t = TestWorld::new();
    let (_, pc) = t.add_pc(FIXTURE_MAP, 10, 10);
    for (ff, var, heal) in [(20, 300, 360), (25, 1000, 1250)] {
        food_fighter(&mut t.w, pc, ff);
        {
            let p = t.w.pc_mut(pc).expect("pc");
            (p.base.hp, p.base.max_hp, p.status.hp_medicine) = (1, 100000, i16::try_from(var).expect("i16"));
        }
        let mut b = medicine1(&t.w, None, pc, 10000);
        start(&mut t.w, pc, &mut b);
        tick(&mut t.w, pc, &mut b);
        assert_eq!(t.w.pc(pc).expect("pc").base.hp, 1 + heal, "ff {ff}");
    }
    // FoodFighter without its variable: the missing key aborts the tick (no heal)
    let mut ff = default_passive_skill(None, "FoodFighter", true);
    ff.core.vars.clear();
    t.w.pc_mut(pc).expect("pc").status.additions.insert("FoodFighter".into(), Box::new(ff));
    t.w.pc_mut(pc).expect("pc").base.hp = 1;
    let mut b = medicine1(&t.w, None, pc, 10000);
    start(&mut t.w, pc, &mut b);
    tick(&mut t.w, pc, &mut b);
    assert_eq!(t.w.pc(pc).expect("pc").base.hp, 1);
}

#[test]
fn medicine2_heals_mp() {
    let mut t = TestWorld::new();
    let (_, pc) = t.add_pc(FIXTURE_MAP, 10, 10);
    {
        let p = t.w.pc_mut(pc).expect("pc");
        // a running HP potion must not leak into the MP one
        (p.base.hp, p.base.mp, p.base.max_mp, p.status.hp_medicine, p.status.mp_medicine) = (10, 0, 1000, 70, 400);
    }
    let mut b = medicine2(&t.w, None, pc, 10000);
    start(&mut t.w, pc, &mut b);
    assert_eq!(b.core.var("MedicineHealing2"), 400);
    tick(&mut t.w, pc, &mut b);
    assert_eq!(t.w.pc(pc).expect("pc").base.mp, 400);
    end(&mut t.w, pc, &mut b);
    let p = t.w.pc(pc).expect("pc");
    assert_eq!((p.base.mp, p.status.mp_medicine, p.status.hp_medicine), (800, 0, 70));
}

#[test]
fn v10_zombie() {
    let mut t = TestWorld::new();
    let m = mob(&mut t.w, MobType::HUMAN, 30, 1000);
    let mut b = zombie();
    assert_eq!((b.core.lifetime_ms, b.core.period_ms), (i32::MAX, 10000));
    start(&mut t.w, m, &mut b);
    hold(&mut t.w, m, &b);
    tick(&mut t.w, m, &mut b);
    assert_eq!(t.w.actor(m).expect("mob").hp, 10);
    tick(&mut t.w, m, &mut b);
    let x = t.w.actor(m).expect("mob");
    assert_eq!(x.hp, 0);
    assert!(x.buff.test(BuffFlag::Dead));
    // its end ran inline: Zombie (5:0) cleared, Dead kept, the object not activated
    assert!(!x.buff.test(BuffFlag::Zombie));
    assert!(!b.core.activated);
}

#[test]
fn v11_field_regen_mp() {
    let mut t = TestWorld::new();
    let (_, pc) = t.add_pc(FIXTURE_MAP, 10, 10);
    {
        let p = t.w.pc_mut(pc).expect("pc");
        (p.base.mp, p.base.max_mp) = (0, 1234);
    }
    let mut b = field_regen(12000, FIELD_REGEN_MP);
    assert_eq!((b.core.name.as_str(), b.core.period_ms), ("FieldRegen_MP", 5000));
    tick(&mut t.w, pc, &mut b);
    assert_eq!(t.w.pc(pc).expect("pc").base.mp, 123);
    t.w.pc_mut(pc).expect("pc").base.buff.set(BuffFlag::NoRegen, true);
    tick(&mut t.w, pc, &mut b);
    assert_eq!(t.w.pc(pc).expect("pc").base.mp, 123);
    assert_eq!(field_regen(1, 7).core.name, "FieldRegen_HP");
}

#[test]
fn v12_speed() {
    let mut t = TestWorld::new();
    let m = mob(&mut t.w, MobType::HUMAN, 100, 100);
    for (speed, cut) in [(410, 328), (600, 480), (333, 266)] {
        t.w.actor_mut(m).expect("mob").set_speed(speed);
        let mut b = move_speed_down(&mut t.w, None, m, 5000);
        start(&mut t.w, m, &mut b);
        assert_eq!(t.w.actor(m).expect("mob").status.speed_skill, -cut);
        end(&mut t.w, m, &mut b);
        assert_eq!(t.w.actor(m).expect("mob").status.speed_skill, 0);
    }
    t.w.actor_mut(m).expect("mob").set_speed(410);
    let mut b = slow_foot(&mut t.w, None, m, 5000);
    start(&mut t.w, m, &mut b);
    assert_eq!(t.w.actor(m).expect("mob").speed(), 82);
    assert_eq!(word0(&t.w, m), 1 << 5);
    end(&mut t.w, m, &mut b);
    assert_eq!(t.w.actor(m).expect("mob").speed(), 410);
}

#[test]
fn v14_seals() {
    let mut t = TestWorld::new();
    let m = mob(&mut t.w, MobType::HUMAN, 100, 100);
    let mut cur = seals(None, 20000);
    for n in 1..=6u8 {
        // the Seals skill sets `is_seals` = 1 before the apply; the replaced one's end keeps `seals`
        t.w.actor_mut(m).expect("mob").is_seals = 1;
        end(&mut t.w, m, &mut cur);
        cur = seals(None, 20000);
        start(&mut t.w, m, &mut cur);
        let x = t.w.actor(m).expect("mob");
        assert_eq!((x.seals, x.is_seals), (n.min(5), 0));
    }
    end(&mut t.w, m, &mut cur);
    assert_eq!(t.w.actor(m).expect("mob").seals, 0);
}

#[test]
fn v19_freeze() {
    let mut t = TestWorld::new();
    let m = mob(&mut t.w, MobType::HUMAN, 100, 100);
    {
        let x = t.w.actor_mut(m).expect("mob");
        x.elements[Element::Water] = 10;
        x.speed_cut = 3;
    }
    let mut b = freeze(&mut t.w, None, m, 5000);
    assert_eq!((b.core.name.as_str(), b.core.period_ms), ("Frozen", 1000));
    start(&mut t.w, m, &mut b);
    assert_eq!((b.core.var("WaterFrozenElement"), t.w.actor(m).expect("mob").elements[Element::Water]), (10, 110));
    assert_eq!(word0(&t.w, m), 1 << 7);
    end(&mut t.w, m, &mut b);
    let x = t.w.actor(m).expect("mob");
    assert_eq!((x.elements[Element::Water], x.speed_cut), (10, 0));
    additions::apply(&mut t.w, m, default_buff(None, "DebuffDef", 10000));
    assert!(!freeze(&mut t.w, None, m, 5000).core.enabled);
}

#[test]
fn medicine_reuse() {
    let mut t = TestWorld::new();
    let (_, pc) = t.add_pc(FIXTURE_MAP, 10, 10);
    let set = |w: &mut World, hp: u32, med: i16| {
        let p = w.pc_mut(pc).expect("pc");
        (p.base.hp, p.base.max_hp, p.status.hp_medicine) = (hp, 1000, med);
    };
    // same potion twice: the old end heals 300 and zeroes hp_medicine, the new one stores 0
    set(&mut t.w, 800, 300);
    let mut old = medicine1(&t.w, None, pc, 10000);
    start(&mut t.w, pc, &mut old);
    t.w.pc_mut(pc).expect("pc").status.hp_medicine = 300;
    end(&mut t.w, pc, &mut old);
    assert_eq!(t.w.pc(pc).expect("pc").base.hp, 1000);
    let mut new = medicine1(&t.w, None, pc, 10000);
    start(&mut t.w, pc, &mut new);
    assert_eq!(new.core.var("MedicineHealing1"), 0);
    // weaker after stronger: Var = 300 - 500 = -200 → the tick takes 200 off: HP 800 becomes 600
    set(&mut t.w, 800, 500);
    let mut old = medicine1(&t.w, None, pc, 10000);
    start(&mut t.w, pc, &mut old);
    t.w.pc_mut(pc).expect("pc").status.hp_medicine = 300;
    end(&mut t.w, pc, &mut old);
    let mut new = medicine1(&t.w, None, pc, 10000);
    start(&mut t.w, pc, &mut new);
    assert_eq!(new.core.var("MedicineHealing1"), -200);
    t.w.pc_mut(pc).expect("pc").base.hp = 800;
    tick(&mut t.w, pc, &mut new);
    assert_eq!(t.w.pc(pc).expect("pc").base.hp, 600);
}

/// Security: the heal never wraps. HP ≤ 200 with Var -200 floors at 0 instead of wrapping to ~4.29e9 HP, and a
/// recover larger than max stops at max. HP stays within [0, max].
#[test]
fn medicine_heal_never_wraps() {
    let mut t = TestWorld::new();
    let (_, pc) = t.add_pc(FIXTURE_MAP, 10, 10);
    let mut b = medicine1(&t.w, None, pc, 10000);
    {
        let p = t.w.pc_mut(pc).expect("pc");
        (p.base.hp, p.base.max_hp, p.status.hp_medicine) = (100, 1000, -200);
    }
    start(&mut t.w, pc, &mut b);
    tick(&mut t.w, pc, &mut b);
    assert_eq!(t.w.pc(pc).expect("pc").base.hp, 0);
    {
        let p = t.w.pc_mut(pc).expect("pc");
        (p.base.hp, p.base.max_hp, p.status.hp_medicine) = (10, 100, 300);
    }
    let mut b = medicine1(&t.w, None, pc, 10000);
    start(&mut t.w, pc, &mut b);
    tick(&mut t.w, pc, &mut b);
    assert_eq!(t.w.pc(pc).expect("pc").base.hp, 100);
}

#[test]
fn berserk_and_stat_boosts_are_symmetric() {
    let mut t = TestWorld::new();
    let (_, pc) = t.add_pc(FIXTURE_MAP, 10, 10);
    {
        let s = &mut t.w.pc_mut(pc).expect("pc").status;
        (s.max_atk_bs, s.min_atk_bs, s.def_add) = (100, 40, 30);
    }
    let mut b = berserk(None, 5000);
    start(&mut t.w, pc, &mut b);
    let s = &t.w.pc(pc).expect("pc").status;
    assert_eq!((s.max_atk2_skill, s.min_atk1_skill, s.def_add_skill), (100, 40, -30));
    end(&mut t.w, pc, &mut b);
    let s = &t.w.pc(pc).expect("pc").status;
    assert_eq!((s.max_atk2_skill, s.min_atk1_skill, s.def_add_skill), (0, 0, 0));
    let d = lumeris_map_core::hooks::StatDeltas { str: 5, sp: -3, ..Default::default() };
    let mut b = stat_boost(5000, d);
    start(&mut t.w, pc, &mut b);
    assert_eq!((t.w.pc(pc).expect("pc").status.str_skill, t.w.pc(pc).expect("pc").status.sp_skill), (5, -3));
    end(&mut t.w, pc, &mut b);
    assert_eq!(t.w.pc(pc).expect("pc").status.str_skill, 0);
    let mut b = cast_speed_boost(5000, 30);
    start(&mut t.w, pc, &mut b);
    assert_eq!(t.w.pc(pc).expect("pc").status.cspd_rate_skill, 130);
    end(&mut t.w, pc, &mut b);
    assert_eq!(t.w.pc(pc).expect("pc").status.cspd_rate_skill, 100);
    let mut b = speed_boost(5000, 50);
    start(&mut t.w, pc, &mut b);
    assert!(t.w.pc(pc).expect("pc").base.buff.test(BuffFlag::MoveSpeedUp));
    assert_eq!(t.w.pc(pc).expect("pc").status.speed_skill, 50);
    end(&mut t.w, pc, &mut b);
    assert_eq!(t.w.pc(pc).expect("pc").status.speed_skill, 0);
}

#[test]
fn leech_rate_is_readable() {
    let b = blood_leech(None, 5000, 0.25);
    assert_eq!(b.behavior::<BloodLeechBeh>().map(|x| x.rate), Some(0.25));
    let b = sp_leech(None, 5000, 0.5);
    assert_eq!(b.behavior::<SpLeechBeh>().map(|x| x.rate), Some(0.5));
    let b = knowledge(None, "TreasureInfo", &[MobType::HUMAN_BOSS]);
    assert_eq!(b.behavior::<KnowledgeBeh>().map(|k| k.mob_types.clone()), Some(vec![MobType::HUMAN_BOSS]));
    let mut b = some_type_hit_up(None, "X");
    let st = b.behavior_mut::<SomeTypeBeh>().expect("beh");
    assert!(st.add_mob_type(MobType::HUMAN_BOSS, 5));
    assert!(!st.add_mob_type(MobType::HUMAN_BOSS, 6));
}

#[test]
fn hp_recovery_marionette_leak() {
    let mut t = TestWorld::new();
    let (_, pc) = t.add_pc(FIXTURE_MAP, 10, 10);
    let mut b = hp_recovery(None, 10000, 1000, true);
    assert_eq!(b.core.name, "Marionette_HPRecovery");
    // no marionette at start: no +15; absent at end: -15
    start(&mut t.w, pc, &mut b);
    end(&mut t.w, pc, &mut b);
    assert_eq!(t.w.pc(pc).expect("pc").status.hp_recover_skill, -15);
    // plain form: `hp_recover_skill` / 100 * `max_hp`, in f32
    {
        let p = t.w.pc_mut(pc).expect("pc");
        (p.base.hp, p.base.max_hp, p.status.hp_recover_skill) = (100, 1000, 10);
    }
    let mut b = hp_recovery(None, 10000, 1000, false);
    tick(&mut t.w, pc, &mut b);
    assert_eq!(t.w.pc(pc).expect("pc").base.hp, 200);
    // a marionette tick without the marionette ends itself and still heals
    {
        let p = t.w.pc_mut(pc).expect("pc");
        (p.base.hp, p.base.max_hp, p.vit, p.status.hp_recover_skill) = (0, 1500, 30, 0);
    }
    let mut b = hp_recovery(None, 10000, 1000, true);
    b.core.activated = true;
    hold(&mut t.w, pc, &b);
    tick(&mut t.w, pc, &mut b);
    // the inline end took 15 off (and recalculated the status), then the tick still healed
    let p = t.w.pc(pc).expect("pc");
    assert_eq!(p.status.hp_recover_skill, -15);
    assert!(p.base.hp > 0);
    assert!(!b.core.activated);
}

#[test]
fn mp_recovery_non_pc_is_inert() {
    let mut t = TestWorld::new();
    let m = mob(&mut t.w, MobType::HUMAN, 100, 100);
    let mut b = mp_recovery(None, 10000, 1000, false);
    tick(&mut t.w, m, &mut b);
    assert_eq!(t.w.actor(m).expect("mob").mp, 0);
}

#[test]
fn fishing_result_bytes() {
    assert_eq!(fishing_result(0, 0), hex("21 67 01 00 01 00 00 00 00 01"));
    assert_eq!(fishing_result(2, 10010100), hex("21 67 01 02 01 00 98 BD F4 01"));
}

/// A PC fishing with a rod and two baits (the fixture has no item table: all three are the empty item, id 0).
fn angler(t: &mut TestWorld) -> (lumeris_map_core::ids::SessionId, ActorKey) {
    let (sid, pc) = t.add_pc(FIXTURE_MAP, 10, 10);
    let items = &lumeris_db::data::gd().items.items;
    let p = t.w.pc_mut(pc).expect("pc");
    for _ in 0..2 {
        p.inventory.add_item(ContainerType::Body, items.new_item(10000000, true), items).expect("bait");
    }
    p.inventory.add_item(ContainerType::RightHand, items.new_item(10000000, true), items).expect("rod");
    p.equiped_bait_id = items.new_item(10000000, true).id;
    // DurDownCancel: `weapon_worn` returns before its draw
    p.base.status.additions.insert("DurDownCancel".into(), Box::new(default_buff(None, "DurDownCancel", 100000)));
    t.sent(sid);
    (sid, pc)
}

#[test]
fn fish_first_tick_and_no_rod() {
    let mut t = TestWorld::new();
    let (sid, pc) = t.add_pc(FIXTURE_MAP, 10, 10);
    let mut b = fish(None, 10000000, 60000, "Freshwater");
    start(&mut t.w, pc, &mut b);
    assert!(t.w.pc(pc).expect("pc").base.buff.test(BuffFlag::FishingState));
    hold(&mut t.w, pc, &b);
    tick(&mut t.w, pc, &mut b);
    assert!(b.core.activated, "the first tick only clears isFirst");
    t.sent(sid);
    // second tick without a RIGHT_HAND item: removing the "fish" addition ends it inline
    tick(&mut t.w, pc, &mut b);
    assert!(!b.core.activated);
    assert!(!t.w.pc(pc).expect("pc").base.buff.test(BuffFlag::FishingState));
}

#[cfg(feature = "testkit")]
#[test]
fn fish_lose_draws() {
    use lumeris_map_core::world::rng::RngTest;
    let mut t = TestWorld::new();
    let (sid, pc) = angler(&mut t);
    let mut b = fish(None, 10000000, 60000, "Freshwater");
    start(&mut t.w, pc, &mut b);
    hold(&mut t.w, pc, &b);
    tick(&mut t.w, pc, &mut b);
    t.w.rng_test = RngTest::strict([95, 2]);
    tick(&mut t.w, pc, &mut b);
    assert_eq!(t.w.rng_test.args(), [(0, 100), (0, 60)]);
    assert!(t.w.rng_test.script.is_empty());
    assert_eq!(t.w.rng_test.args(), [(0, 100), (0, 60)]);
    // mob 10060202 is not in the fixture data, so no Evil Fish and the session goes on
    assert!(t.sent(sid).contains(&hex("21 67 01 00 01 00 00 00 00 01")));
    assert!(b.core.activated);
    // a win with no fish pool for the group draws nothing more and reports a miss
    t.w.rng_test = RngTest::strict([90]);
    tick(&mut t.w, pc, &mut b);
    assert_eq!(t.w.rng_test.args(), [(0, 100)]);
    assert!(t.sent(sid).contains(&hex("21 67 01 00 01 00 00 00 00 01")));
    assert!(b.core.activated);
}

#[test]
fn invisible_and_flag_debuffs() {
    let mut t = TestWorld::new();
    let (_, pc) = t.add_pc(FIXTURE_MAP, 10, 10);
    let mut b = invisible(None, 5000);
    assert_eq!(b.core.period_ms, 2000);
    start(&mut t.w, pc, &mut b);
    assert!(t.w.pc(pc).expect("pc").base.buff.test(BuffFlag::Transparent));
    end(&mut t.w, pc, &mut b);
    assert!(!t.w.pc(pc).expect("pc").base.buff.test(BuffFlag::Transparent));
    for (mut b, flag) in [
        (cannot_move(None, 1000), BuffFlag::CannotMove),
        (exp_up(None, 1000), BuffFlag::EXPUp),
        (stiff(&mut t.w, None, pc, 1000), BuffFlag::Stiff),
        (confuse(&mut t.w, None, pc, 1000), BuffFlag::Confused),
        (silence(&mut t.w, None, pc, 1000), BuffFlag::Silence),
    ] {
        start(&mut t.w, pc, &mut b);
        assert!(t.w.pc(pc).expect("pc").base.buff.test(flag), "{flag:?}");
        end(&mut t.w, pc, &mut b);
        assert!(!t.w.pc(pc).expect("pc").base.buff.test(flag), "{flag:?}");
    }
}

/// Poison through the real lifecycle: updates at t = 0, 2000, …, 8000, end at 10000.
#[tokio::test(start_paused = true)]
async fn poison_lifecycle() {
    let mut t = TestWorld::new();
    let m = mob(&mut t.w, MobType::HUMAN, 1000, 1234);
    let b = poison(&mut t.w, None, m, 10000);
    additions::apply(&mut t.w, m, b);
    t.advance(9000).await;
    assert_eq!(t.w.actor(m).expect("mob").hp, 700);
    assert!(has(&t.w, m, "Poison"));
    t.advance(1000).await;
    assert!(!has(&t.w, m, "Poison"));
    assert_eq!(word0(&t.w, m), 0);
}
