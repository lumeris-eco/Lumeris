//! Gunner skill Grenade Stun: a grenade that may confuse every valid target around the main target.
//! Registered ids: 2292.

use lumeris_map_core::combat::additions::{self, concrete::confuse};
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use super::grenade_shot::grenade_try_cast;

/// Requires a gun and a grenade (`grenade_try_cast`).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    grenade_try_cast(w, s)
}

/// Every valid target of a 100-unit area around `d` gets a `Confuse` addition roll at `20+10·lv` → `confuse` for
/// 6000 ms. RNG: one `rnd(0, 99)` per target.
// intentional: the skill deals no damage even though it collects the hit targets, and the grenade is never
// consumed.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let rate = 20 + 10 * i32::from(lv);
    for act in area::targets(w, s, d, 100, true) {
        // one draw per target
        if can_addition_apply_default(w, s, act, DefaultAdditions::Confuse, rate) {
            let b = confuse(w, arg.skill.clone(), act, 6000);
            additions::apply(w, act, b);
        }
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::{cast, run};

    #[test]
    fn grenade_stan_try_cast_needs_a_gun() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2292, 1, pc, mob), -5);
    }

    /// lv 2: rate 40; draw 39 confuses the mob for 6000 ms; no attack.
    #[test]
    fn grenade_stan_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([39]);
        let (pc, mob) = (fx.pc, fx.mob);
        run(&mut fx, 2292, 2, pc, mob);
        let tr = fx.trace();
        assert_eq!(tr.last(), Some(&Tr::Apply { name: "Confuse".into(), target: mob, life: 6000 }));
        assert!(!tr.iter().any(|t| matches!(t, Tr::Phys { .. })));
        assert_eq!(fx.rng_args(), [(0, 99)]);
    }
}
