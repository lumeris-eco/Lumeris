//! Command skill 2414: a four-hit blow flurry on the target.
//! Registered ids: 2414.

use lumeris_db::global::AttackType;
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill_util::{SkillList, lvmax};
use lumeris_map_core::events::SkillArgType;
use lumeris_skill::prelude::*;

use crate::group09::active::fighter::c2_2::bountyhunter::slash::{self, weapon_element};

/// A valid attack target, else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    slash::try_cast(w, s, d, arg)
}

/// `k = 0.4*lv`, plus `0.24*level` of skill 125 (martial art damage up) in `skills2_2` or dual job; arg type Attack,
/// attack type BLOW, `delay_rate = 4`; four physical attacks on `d` with the weapon element at `k`.
/// RNG: [`physical_attack_2` draws] × 4.
// A non-PC caster gets no bonus.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let mut factor = 0.4f32 * f32::from(lv);
    let bonus = w.pc(s).map_or(0, |p| lvmax(p, 125, &[SkillList::Skills2_2]));
    if bonus > 0 {
        factor += 0.24f32 * f32::from(bonus);
    }
    arg.arg_type = SkillArgType::Attack;
    arg.attack_type = AttackType::Blow as u8;
    arg.delay_rate = 4.0;
    let element = weapon_element(w, s);
    physical_attack_2(w, s, &[d; 4], arg, element, factor);
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;
    use lumeris_skill::prelude::*;

    /// lv 2 with skill 125 at level 2 as a dual-job skill: k 0.8+0.48.
    #[test]
    fn wild_dance2_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script(phys1().repeat(4));
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            p.dual_job_skills.push(sk(125, 2));
        }
        assert_eq!(fx.cast(entry(2414), pc, mob, 2), 0);
        fx.rng_args();
        let k = 0.4f32 * 2.0 + 0.24f32 * 2.0;
        assert_eq!(fx.trace(), [Tr::Phys { n: 4, element: 0, atk_bonus: k, def_type: 0, overload: 2 }]);
    }
}
