//! Force Master skill 3394: Thunder Spray, neutral area magic that also spreads the caster's learned curses and
//! stat debuffs.

use lumeris_db::buff::BuffFlag;
use lumeris_db::global::ActorType;
use lumeris_map_core::combat::additions::concrete::{is_boss, poison, silence, stone};
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, SkillList, can_addition_apply_default};
use lumeris_skill::kit::var_stat::Field;
use lumeris_skill::kit::{area, default_buff};
use lumeris_skill::kit::common::{lv, lv_index};
use lumeris_skill::kit::var_stat::add;
use lumeris_skill::prelude::*;

use super::force_master::{bc, flag, learned};

const LIFETIME: [i32; 6] = [0, 4000, 6000, 8000, 10000, 12000];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `factor = 2 + lv` (+0.7 with 2330 in `skills2_2` or dual); per valid attack target of `area(d, 200, true)`: a PC
/// caster tries its learned curses on non-bosses (3135 Poison, 3136 Stone, 3139 Silence at `15 + 15 * max_lv`,
/// `2000 + 2000 * lv` ms), then applies StrVitAgiDownOne (3255) / MagIntDexDownOne (3256, both `skills2_1` or dual)
/// for `{0,4,6,8,10,12}[lv]` s; after the loop neutral magic on all of them.
/// RNG: per target, per learned curse the `can_addition_apply_default` draw `rnd(0, 99)` (when it gets that far) →
/// after the loop the `magic_attack_6` draws per target.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let mut factor = 2.0f32 + f32::from(lv);
    if learned(w, s, 2330, SkillList::Skills2_2).is_some() {
        factor += 0.7;
    }
    // a level above 5 is not in the table; it uses the lv 5 debuff time
    let debuff_life = LIFETIME[usize::from(lv).min(LIFETIME.len() - 1)];
    let curse_life = 2000 + 2000 * i32::from(lv);
    let list = area::targets(w, s, d, 200, true);
    for &i in &list {
        if !is_boss(w, i) {
            curse(w, s, i, arg, 3135, DefaultAdditions::Poison, curse_life);
            curse(w, s, i, arg, 3136, DefaultAdditions::Stone, curse_life);
            curse(w, s, i, arg, 3139, DefaultAdditions::Silence, curse_life);
        }
        if learned(w, s, 3255, SkillList::Skills2_1).is_some() {
            let beh = FnBehavior { start: Some(start1), end: Some(end1), ..Default::default() };
            additions::apply(w, i, default_buff(arg.skill.clone(), "StrVitAgiDownOne", debuff_life, debuff_life, beh));
        }
        if learned(w, s, 3256, SkillList::Skills2_1).is_some() {
            let beh = FnBehavior { start: Some(start2), end: Some(end2), ..Default::default() };
            additions::apply(w, i, default_buff(arg.skill.clone(), "MagIntDexDownOne", debuff_life, debuff_life, beh));
        }
    }
    magic_attack_6(w, s, &list, arg, Element::Neutral, factor);
}

/// One curse: a PC caster knowing `id` (first-job `skills` or dual) rolls `can_addition_apply_default` at
/// `15 + 15 * max_lv`.
fn curse(w: &mut World, s: ActorKey, i: ActorKey, arg: &SkillArg, id: u32, which: DefaultAdditions, life: i32) {
    let Some(m) = learned(w, s, id, SkillList::Skills) else { return };
    if can_addition_apply_default(w, s, i, which, 15 + i32::from(m) * 15) {
        let b = match which {
            DefaultAdditions::Poison => poison(w, arg.skill.clone(), i, life),
            DefaultAdditions::Stone => stone(w, arg.skill.clone(), i, life),
            _ => silence(w, arg.skill.clone(), i, life),
        };
        additions::apply(w, i, b);
    }
}

#[derive(PartialEq)]
enum Kind {
    Pc,
    /// Anything `as_mob` accepts: mobs, pets, shadows and the other mob-like actors.
    Mob,
    Other,
}

fn kind(w: &World, a: ActorKey) -> Kind {
    match w.resolve(a).map(|x| &x.actor) {
        Some(x) if x.actor_type() == ActorType::Pc => Kind::Pc,
        Some(x) if x.as_mob().is_some() => Kind::Mob,
        _ => Kind::Other,
    }
}

/// `0.1 + 0.04 * lv` in f32 (lv 5 is 0.29999998).
fn p(c: &AdditionCore) -> f32 {
    0.1f32 + 0.04 * f32::from(lv(c))
}

const PC1: [(&str, Field, [i32; 6]); 3] = [
    ("StrVitAgiDownOne_str", |s| &mut s.str_skill, [0, 5, 6, 7, 8, 10]),
    ("StrVitAgiDownOne_agi", |s| &mut s.agi_skill, [0, 9, 12, 14, 16, 18]),
    ("StrVitAgiDownOne_vit", |s| &mut s.vit_skill, [0, 6, 7, 8, 11, 12]),
];

type Base = fn(&lumeris_db::status::Status) -> u16;
const MOB1: [(&str, Base, Field); 7] = [
    ("StrVitAgiDownOne_minatk1", |s| s.min_atk1, |s| &mut s.min_atk1_skill),
    ("StrVitAgiDownOne_minatk2", |s| s.min_atk2, |s| &mut s.min_atk2_skill),
    ("StrVitAgiDownOne_minatk3", |s| s.min_atk3, |s| &mut s.min_atk3_skill),
    ("StrVitAgiDownOne_maxatk1", |s| s.max_atk1, |s| &mut s.max_atk1_skill),
    ("StrVitAgiDownOne_maxatk2", |s| s.max_atk2, |s| &mut s.max_atk2_skill),
    ("StrVitAgiDownOne_maxatk3", |s| s.max_atk3, |s| &mut s.max_atk3_skill),
    ("StrVitAgiDownOne_savoid", |s| s.avoid_melee, |s| &mut s.avoid_melee_skill),
];
const PC1_FLAGS: [BuffFlag; 3] = [BuffFlag::STRDown, BuffFlag::AGIDown, BuffFlag::VITDown];
const MOB1_FLAGS: [BuffFlag; 4] =
    [BuffFlag::MinAtkDown, BuffFlag::MaxAtkDown, BuffFlag::ShortDodgeDown, BuffFlag::DefDown];

/// StrVitAgiDownOne: PC str/agi/vit down by table; mob atk1-3 and avoid_melee down `(stat * p) as i32`, def down
/// `10 + 4 * lv`.
fn start1(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    // a level above 5 is not in the PC tables; it uses the lv 5 row
    let l = lv_index(c).min(5);
    match kind(w, a) {
        Kind::Pc => {
            for (k, f, t) in PC1 {
                c.set_var(k, t[l]);
                add(w, a, f, t[l].wrapping_neg());
            }
            PC1_FLAGS.iter().for_each(|&f| flag(w, a, f, true));
        }
        Kind::Mob => {
            let Some(st) = w.resolve(a).map(|x| x.actor.status.clone()) else { return };
            let p = p(c);
            let vals: Vec<i32> = MOB1.iter().map(|(_, b, _)| cast_i32_f32(f32::from(b(&st)) * p)).collect();
            for ((k, _, _), &v) in MOB1.iter().zip(&vals) {
                c.set_var(k, v);
            }
            // the mob branch reads no table, so it uses the unclamped level
            let def = 10 + 4 * i32::from(lv(c));
            c.set_var("StrVitAgiDownOne_def", def);
            for ((_, _, f), &v) in MOB1.iter().zip(&vals) {
                add(w, a, *f, v.wrapping_neg());
            }
            add(w, a, |s| &mut s.def_skill, def.wrapping_neg());
            MOB1_FLAGS.iter().for_each(|&f| flag(w, a, f, true));
        }
        Kind::Other => {}
    }
    bc_kind(w, a);
}

/// Ends StrVitAgiDownOne: gives the stored values back and clears the flags.
fn end1(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    match kind(w, a) {
        Kind::Pc => {
            for (k, f, _) in PC1 {
                add(w, a, f, c.var(k));
            }
            PC1_FLAGS.iter().for_each(|&f| flag(w, a, f, false));
        }
        Kind::Mob => {
            for (k, _, f) in MOB1 {
                add(w, a, f, c.var(k));
            }
            add(w, a, |s| &mut s.def_skill, c.var("StrVitAgiDownOne_def"));
            MOB1_FLAGS.iter().for_each(|&f| flag(w, a, f, false));
        }
        Kind::Other => {}
    }
    bc_kind(w, a);
}

/// Broadcasts the buff change to the PC itself too, to the others only for anything else.
fn bc_kind(w: &mut World, a: ActorKey) {
    let pc = kind(w, a) == Kind::Pc;
    bc(w, a, pc);
}

const INT_MAG: [i32; 6] = [0, 6, 7, 9, 11, 12];
const PC2_FLAGS: [BuffFlag; 3] = [BuffFlag::INTDown, BuffFlag::DEXDown, BuffFlag::MAGDown];
const MOB2_FLAGS: [BuffFlag; 4] =
    [BuffFlag::MinMagicAtkDown, BuffFlag::MaxMagicAtkDown, BuffFlag::MagicDefRateDown, BuffFlag::MagicDefDown];

/// MagIntDexDownOne: PC values are stored negative and subtracted; mob min/max matk down `(stat * p) as i32`,
/// `magic_reduce_rate -= (p * 100) as i32`, mdef down `10 + 4 * lv`.
// intentional: on a PC the "debuff" raises INT/MAG/DEX (only reachable in PvP); kept as the game behaves
fn start2(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let l = lv_index(c).min(5);
    match kind(w, a) {
        Kind::Pc => {
            let int = INT_MAG[l].wrapping_neg();
            let dex = -(6 + 2 * i32::try_from(l).unwrap_or(0));
            c.set_var("MagIntDexDownOne_int", int);
            add(w, a, |s| &mut s.int_skill, int.wrapping_neg());
            c.set_var("MagIntDexDownOne_mag", int);
            add(w, a, |s| &mut s.mag_skill, int.wrapping_neg());
            c.set_var("MagIntDexDownOne_dex", dex);
            add(w, a, |s| &mut s.dex_skill, dex.wrapping_neg());
            PC2_FLAGS.iter().for_each(|&f| flag(w, a, f, true));
        }
        Kind::Mob => {
            let Some((max, min)) = w.resolve(a).map(|x| (x.actor.status.max_matk, x.actor.status.min_matk)) else {
                return;
            };
            let p = p(c);
            let max_v = cast_i32_f32(f32::from(max) * p);
            let min_v = cast_i32_f32(f32::from(min) * p);
            let reduce = cast_i32_f32(p * 100.0);
            let mdef = 10 + 4 * i32::from(lv(c));
            c.set_var("MagIntDexDownOne_MinMatk", min_v);
            add(w, a, |s| &mut s.min_matk_skill, min_v.wrapping_neg());
            c.set_var("MagIntDexDownOne_MaxMatk", max_v);
            add(w, a, |s| &mut s.max_matk_skill, max_v.wrapping_neg());
            c.set_var("MagIntDexDownOne_MagicReduce", reduce);
            if let Ok(x) = w.actor_mut(a) {
                x.status.magic_reduce_rate -= reduce as f32;
            }
            c.set_var("MagIntDexDownOne_MDef", mdef);
            add(w, a, |s| &mut s.mdef_skill, mdef.wrapping_neg());
            MOB2_FLAGS.iter().for_each(|&f| flag(w, a, f, true));
        }
        Kind::Other => {}
    }
    bc_kind(w, a);
}

/// Ends MagIntDexDownOne: gives the stored values back and clears the flags.
fn end2(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    match kind(w, a) {
        Kind::Pc => {
            add(w, a, |s| &mut s.int_skill, c.var("MagIntDexDownOne_int"));
            add(w, a, |s| &mut s.mag_skill, c.var("MagIntDexDownOne_mag"));
            add(w, a, |s| &mut s.dex_skill, c.var("MagIntDexDownOne_dex"));
            PC2_FLAGS.iter().for_each(|&f| flag(w, a, f, false));
        }
        Kind::Mob => {
            add(w, a, |s| &mut s.min_matk_skill, c.var("MagIntDexDownOne_MinMatk"));
            add(w, a, |s| &mut s.max_matk_skill, c.var("MagIntDexDownOne_MaxMatk"));
            let reduce = c.var("MagIntDexDownOne_MagicReduce");
            if let Ok(x) = w.actor_mut(a) {
                x.status.magic_reduce_rate += reduce as f32;
            }
            add(w, a, |s| &mut s.mdef_skill, c.var("MagIntDexDownOne_MDef"));
            MOB2_FLAGS.iter().for_each(|&f| flag(w, a, f, false));
        }
        Kind::Other => {}
    }
    bc_kind(w, a);
}

#[cfg(test)]
mod tests {
    use lumeris_db::skill::Skill;
    use lumeris_map_core::combat::additions::BaseKind;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::*;

    fn learn(fx: &mut SkillFixture, ids: &[(u32, u8, bool)]) {
        let pc = fx.pc;
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            for &(id, lv, first) in ids {
                let sk = Skill { level: lv, ..Default::default() };
                if first {
                    p.skills.insert(id, sk)
                } else {
                    p.skills2_1.insert(id, sk)
                };
            }
        }
    }

    /// lv 1 PC→mob, nothing learned: factor 3, no curse draw, then one magic attack entry.
    #[test]
    fn thunder_spray_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(MAG);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3394, 1, pc, mob), 0);
        let tr = fx.trace();
        assert!(matches!(tr[0], Tr::Area { r: 200, .. }));
        assert_eq!(tr[1], Tr::Magic { n: 1, element: Element::Neutral as u8, k: 3.0 });
        assert_eq!(fx.rng_args(), [(0, 0), (0, 6000)]);
        fx.check_clean("3394");
    }

    /// lv 2 with Poison curse lv 1 (rate 30, draw 29 lands, 6 s), 3255 and 3256: Poison, then both debuffs of 6 s
    /// land on the mob before the damage draws.
    #[test]
    fn thunder_spray_curses_and_debuffs_before_damage() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        learn(&mut fx, &[(3135, 1, true), (3255, 1, false), (3256, 1, false)]);
        fx.script([29, MAG[0], MAG[1]]);
        assert_eq!(cast(&mut fx, 3394, 2, pc, mob), 0);
        let names: Vec<_> = fx
            .trace()
            .into_iter()
            .filter_map(|t| if let Tr::Apply { name, .. } = t { Some(name) } else { None })
            .collect();
        assert_eq!(names, ["Poison", "StrVitAgiDownOne", "MagIntDexDownOne"]);
        assert_eq!(fx.rng_args(), [(0, 99), (0, 0), (0, 6000)]);
    }

    fn start_mob(fx: &mut SkillFixture, level: u8, f: fn(&mut World, ActorKey, &mut AdditionCore)) -> AdditionCore {
        let mob = fx.mob;
        let mut c = AdditionCore::new("x", BaseKind::Buff, Some(Skill { level, ..Default::default() }), 1, 1);
        f(fx.w(), mob, &mut c);
        c
    }

    /// f32 p at lv 5 is 0.29999998: atk 1000 → 299; def 30.
    #[test]
    fn thunder_spray_str_vit_agi_mob_lv5() {
        let mut fx = SkillFixture::new();
        let mob = fx.mob;
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            a.status.max_atk1 = 1000;
        }
        let mut c = start_mob(&mut fx, 5, start1);
        assert_eq!(c.var("StrVitAgiDownOne_maxatk1"), 299);
        assert_eq!(fx.t.w.actor(mob).map(|a| (a.status.max_atk1_skill, a.status.def_skill)).ok(), Some((-299, -30)));
        end1(fx.w(), mob, &mut c);
        assert_eq!(fx.t.w.actor(mob).map(|a| (a.status.max_atk1_skill, a.status.def_skill)).ok(), Some((0, 0)));
    }

    /// The mob branches index no table, so a level 6 keeps `10+4*lv` = 34 (only the PC branch is clamped).
    #[test]
    fn thunder_spray_mob_branch_level_unclamped() {
        let mut fx = SkillFixture::new();
        let mob = fx.mob;
        start_mob(&mut fx, 6, start1);
        start_mob(&mut fx, 6, start2);
        assert_eq!(fx.t.w.actor(mob).map(|a| (a.status.def_skill, a.status.mdef_skill)).ok(), Some((-34, -34)));
    }

    /// `as_mob` accepts a pet: it takes the mob branch (atk down), not the PC one.
    #[test]
    fn thunder_spray_str_vit_agi_pet_takes_mob_branch() {
        use lumeris_db::actor::Actor;
        use lumeris_map_core::world::HandlerKind;
        use lumeris_map_core::world::actors::insert_actor;
        let mut fx = SkillFixture::new();
        let mut pet = Actor::Pet(Box::default());
        pet.status.max_atk1 = 1000;
        let k = insert_actor(fx.w(), pet, HandlerKind::Pet);
        let mut c = AdditionCore::new("x", BaseKind::Buff, Some(Skill { level: 5, ..Default::default() }), 1, 1);
        start1(fx.w(), k, &mut c);
        assert_eq!(fx.t.w.actor(k).map(|a| (a.status.max_atk1_skill, a.status.str_skill)).ok(), Some((-299, 0)));
        end1(fx.w(), k, &mut c);
        assert_eq!(fx.t.w.actor(k).map(|a| a.status.max_atk1_skill).ok(), Some(0));
    }

    /// `magic_reduce_rate` goes down by 14/18/22/26/29 (f32 lv 5 = 29.999998 → 29).
    #[test]
    fn thunder_spray_mag_int_dex_mob_reduce() {
        for (lv, want) in [(1u8, 14), (2, 18), (3, 22), (4, 26), (5, 29)] {
            let mut fx = SkillFixture::new();
            let mob = fx.mob;
            let mut c = start_mob(&mut fx, lv, start2);
            assert_eq!(c.var("MagIntDexDownOne_MagicReduce"), want, "lv {lv}");
            assert_eq!(fx.t.w.actor(mob).map(|a| a.status.magic_reduce_rate).ok(), Some(-(want as f32)));
            end2(fx.w(), mob, &mut c);
            assert_eq!(fx.t.w.actor(mob).map(|a| a.status.magic_reduce_rate).ok(), Some(0.0));
        }
    }

    /// On a PC the MagIntDexDownOne "debuff" raises INT/MAG/DEX (lv 2: +7/+7/+10).
    #[test]
    fn thunder_spray_mag_int_dex_pc_raises_stats() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        let mut c = AdditionCore::new("x", BaseKind::Buff, Some(Skill { level: 2, ..Default::default() }), 1, 1);
        start2(fx.w(), pc, &mut c);
        let st = |fx: &SkillFixture| {
            fx.t.w.actor(pc).map(|a| (a.status.int_skill, a.status.mag_skill, a.status.dex_skill)).ok()
        };
        assert_eq!(st(&fx), Some((7, 7, 10)));
        end2(fx.w(), pc, &mut c);
        assert_eq!(st(&fx), Some((0, 0, 0)));
    }
}
