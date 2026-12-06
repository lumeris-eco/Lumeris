//! Gambler skill: random damage (a big hit, or the caster falls to 1 HP and is stunned).
//! Registered ids: 2350.

use lumeris_map_core::combat::additions::{self, concrete::stun};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::{SkillList, lvmax};
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::prelude::*;

use super::skill_break::{dual_has, weapon_element};

const FACTOR: [f32; 6] = [0.0, 0.1, 3.4, 4.8, 6.2, 7.77];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Factor `FACTOR[lv]` and `rate = 6000 + 500 * lv` (+300 and +4.44 per level of skill 1114); `rnd(0, 10000) < rate`
/// hits `d` with `physical_attack_1` (weapon element), otherwise the caster drops to 1 HP and is stunned for
/// `1000 + 1000 * lv` ms.
/// RNG: one `rnd(0, 10000)` draw, then [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // intentional: a level past the table ends the skill here
    let Some(&base) = FACTOR.get(usize::from(lv)) else { return };
    let mut factor = base;
    let mut rate = 6000 + 500 * i32::from(lv);
    if let Ok(pc) = w.pc(s)
        && (pc.skills3.contains_key(&1114) || dual_has(pc, 1114))
    {
        // intentional (the client sees the result): skill 1114 is looked up in `skills3` (or the dual-job list),
        // but its level is read from `skills2_2`
        let l = lvmax(pc, 1114, &[SkillList::Skills2_2]);
        rate += i32::from(l) * 300;
        factor += f32::from(l) * 4.44f32;
    }
    if w.rnd(0, 10000) < rate {
        // the roll hit
        let element = weapon_element(w, s);
        physical_attack_1(w, s, d, arg, element, factor);
    } else {
        if let Ok(a) = w.actor_mut(s) {
            a.hp = 1;
        }
        let lifetime = 1000 + 1000 * i32::from(lv);
        let b = stun(w, arg.skill.clone(), s, lifetime);
        // the stun is held by the caster and applied to the caster's own additions, so it never ends the target's own
        // stun or leaves a stale key that blocks the target's attacks
        additions::apply(w, s, b);
        broadcast(w, EventType::HpmpspUpdate, None, s, true);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::{PHYS, entry};

    /// lv 2: rate 7000, draw 6999 hits with factor 3.4.
    #[test]
    fn rand_dam_one_lv2_hit_trace() {
        let mut fx = SkillFixture::new();
        fx.script([6999].into_iter().chain(PHYS));
        let (pc, mob, e) = (fx.pc, fx.mob, entry(2350));
        let mut arg = fx.arg(2350, 2, pc, mob);
        fx.t.step(|w| (e.proc)(w, pc, mob, &mut arg, 2));
        assert_eq!(fx.rng_args()[0], (0, 10000));
        assert_eq!(fx.trace(), [Tr::Phys { n: 1, element: 0, atk_bonus: 3.4, def_type: 0, overload: 1 }]);
        fx.check_clean("2350");
    }

    /// Draw 7000 misses: the caster drops to 1 HP and gets a 3000 ms "Stun" in its own additions; the mob keeps
    /// nothing.
    #[test]
    fn rand_dam_one_miss_stuns_caster_not_target() {
        let mut fx = SkillFixture::new();
        fx.script([7000]);
        let (pc, mob, e) = (fx.pc, fx.mob, entry(2350));
        let mut arg = fx.arg(2350, 2, pc, mob);
        fx.t.step(|w| (e.proc)(w, pc, mob, &mut arg, 2));
        assert_eq!(fx.rng_args(), [(0, 10000)]);
        assert_eq!(fx.trace(), [Tr::Apply { name: "Stun".into(), target: pc, life: 3000 }]);
        assert_eq!(fx.t.w.actor(pc).map(|a| a.hp), Ok(1));
        assert!(additions::has(&fx.t.w, pc, "Stun"));
        assert!(!additions::has(&fx.t.w, mob, "Stun"));
    }

    /// Skill 1114 held only in `skills3` adds +0, since its level is read from `skills2_2`.
    #[test]
    fn rand_dam_one_1114_read_from_skills2_2() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            p.skills3.insert(1114, lumeris_db::skill::Skill { level: 3, ..Default::default() });
        }
        fx.script([6999].into_iter().chain(PHYS));
        let (mob, e) = (fx.mob, entry(2350));
        let mut arg = fx.arg(2350, 2, pc, mob);
        fx.t.step(|w| (e.proc)(w, pc, mob, &mut arg, 2));
        fx.rng_args();
        assert_eq!(fx.trace(), [Tr::Phys { n: 1, element: 0, atk_bonus: 3.4, def_type: 0, overload: 1 }]);
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            p.skills2_2.insert(1114, lumeris_db::skill::Skill { level: 3, ..Default::default() });
        }
        // rate 7000 + 900: draw 7899 still hits
        fx.script([7899].into_iter().chain(PHYS));
        let mut arg = fx.arg(2350, 2, pc, mob);
        fx.t.step(|w| (e.proc)(w, pc, mob, &mut arg, 2));
        fx.rng_args();
        assert_eq!(fx.trace(), [Tr::Phys { n: 1, element: 0, atk_bonus: 3.4f32 + 3.0 * 4.44f32, def_type: 0, overload: 1 }]);
    }
}
