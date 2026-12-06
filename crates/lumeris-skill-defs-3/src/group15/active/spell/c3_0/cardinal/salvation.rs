//! Salvation: a holy heal with a chance to cure eight ailments.
//! Registered ids: 3436.

use lumeris_db::buff::BuffFlag;
use lumeris_db::global::{ActorType, PossessionPosition};
use lumeris_db::mob::ai::ai_flag;
use lumeris_map_core::combat::additions;
use lumeris_map_core::combat::damage::{DefType, magic_attack_8};
use lumeris_map_core::combat::skill_util::{SkillList, check_valid_attack_target};
use lumeris_map_core::world::actors::possessed_actors;
use lumeris_skill::kit::area;
use lumeris_skill::mob_ai;
use lumeris_skill::prelude::*;

use crate::group15::active::spell::c3_0::forcemaster::force_master::learned;

const BASE_FACTOR: [f32; 7] = [-0.0, -1.8, -1.5, -2.8, -2.5, -4.1, -50.0];
const FLAS_FACTOR: [f32; 12] = [-0.0, -0.4, -0.5, -0.6, -0.7, -0.8, -0.9, -1.0, -1.1, -1.3, -1.5, -50.0];
const BASE_RATE: [i32; 7] = [0, 20, 25, 30, 35, 40, 100];
const FLAS_RATE: [i32; 12] = [0, 10, 15, 20, 25, 30, 35, 40, 45, 50, 100, 100];
const CURED: [&str; 8] = ["Poison", "MoveSpeedDown", "Stone", "Silence", "Stun", "Sleep", "Frozen", "Confuse"];

/// A mob target with the SYMBOL AI flag → -14.
pub fn try_cast(w: &mut World, _s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    let mob = d.filter(|&d| w.resolve(d).is_some_and(|a| a.actor.actor_type() == ActorType::Mob));
    if mob.and_then(|d| mob_ai::obj(w, d)).is_some_and(|o| o.has(ai_flag::SYMBOL)) { -14 } else { 0 }
}

/// Factor `BASE_FACTOR[lv]` and cure rate `BASE_RATE[lv]`; a caster knowing 3146 (`skills2_1` or dual job) adds the
/// `FLAS_FACTOR`/`FLAS_RATE` rows of that level; then `cardinal_rank` is added to the factor. Even levels take every
/// actor within 200 of `d` (`d` included), odd levels `d` only; valid attack targets are skipped, and a PC brings the
/// online PCs possessing it (no NoRegen, possession position set) in first. Holy magic ignoring all defence heals
/// the list, then each affected actor rolls `rnd(0, 99) < rate` → the eight `CURED` ailments are removed.
/// Random draws: those of `magic_attack_8`, then one per affected actor.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // A level above 6 (the top level in the skill data) does nothing.
    let (Some(&f), Some(&r)) = (BASE_FACTOR.get(usize::from(lv)), BASE_RATE.get(usize::from(lv))) else { return };
    let (mut factor, mut rate) = (f, r);
    if let Some(m) = learned(w, s, 3146, SkillList::Skills2_1) {
        let m = usize::from(m).min(FLAS_FACTOR.len() - 1);
        factor += FLAS_FACTOR[m];
        rate += FLAS_RATE[m];
    }
    factor += w.resolve(s).map_or(0.0, |a| a.actor.status.cardinal_rank);
    let candidates = if lv.is_multiple_of(2) { area::area(w, d, 200, true) } else { vec![d] };
    let mut affected = Vec::new();
    for i in candidates {
        if check_valid_attack_target(w, s, i) {
            continue;
        }
        if w.pc(i).is_ok() {
            for p in possessed_actors(w, i) {
                let ok = w.pc(p).is_ok_and(|x| {
                    x.online
                        && !x.base.buff.test(BuffFlag::NoRegen)
                        && x.possession_position != PossessionPosition::None
                });
                if ok {
                    affected.push(p);
                }
            }
        }
        affected.push(i);
    }
    magic_attack_8(w, s, &affected, arg, DefType::IgnoreAll, Element::Holy, factor);
    for i in affected {
        if w.rnd(0, 99) < rate {
            for n in CURED {
                additions::remove(w, i, n);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions::FnBehavior;
    use lumeris_skill::kit::default_buff;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::*;

    #[test]
    fn salvation_try_cast_plain_mob() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(tc(&mut fx, 3436, 1, pc, mob), 0);
    }

    /// lv 1 on self: heal factor -1.8, then a cure roll of 19 < 20 removes Poison.
    #[test]
    fn salvation_lv1_trace() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        additions::apply(fx.w(), pc, default_buff(None, "Poison", 10_000, 10_000, FnBehavior::default()));
        fx.trace();
        fx.script([1, 0, 19]);
        assert_eq!(cast(&mut fx, 3436, 1, pc, pc), 0);
        let tr = fx.trace();
        assert_eq!(tr[0], Tr::Magic { n: 1, element: Element::Holy as u8, k: -1.8 });
        assert!(tr.contains(&Tr::Remove { name: "Poison".into() }));
        assert_eq!(fx.rng_args(), [(1, 4), (0, 6000), (0, 99)]);
        fx.check_clean("3436");
    }

    /// lv 2 (even) on the mob: the area is scanned around it; the attackable mob is skipped, caster and partner healed;
    /// rolls of 25 are not under 25.
    #[test]
    fn salvation_lv2_area() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        additions::apply(fx.w(), pc, default_buff(None, "Stun", 10_000, 10_000, FnBehavior::default()));
        fx.script([1, 0, 1, 0, 25, 25]);
        run(&mut fx, 3436, 2, pc, mob);
        assert!(additions::has(&fx.t.w, pc, "Stun"));
        assert!(fx.trace().iter().any(|t| matches!(t, Tr::Magic { element, .. } if *element == Element::Holy as u8)));
    }
}
