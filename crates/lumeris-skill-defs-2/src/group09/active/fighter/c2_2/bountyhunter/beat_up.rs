//! Bounty Hunter skill 2352: an area strike around the caster that can confuse.
//! Registered ids: 2352.

use lumeris_map_core::combat::additions::{self, concrete::confuse};
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use super::slash::{self, weapon_element};

/// A valid attack target, else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    slash::try_cast(w, s, d, arg)
}

/// Each valid target within 150 of the caster rolls confuse at rate `20+5*lv` → 4 s confuse; then one physical attack
/// over all of them with the weapon element at `2.75+0.25*lv`. RNG: one `rnd(0, 99)` per target →
/// [`physical_attack_2` draws].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let rate = 20 + 5 * i32::from(lv);
    let factor = 2.75f32 + 0.25f32 * f32::from(lv);
    let list = area::targets(w, s, s, 150, false);
    for &act in &list {
        if can_addition_apply_default(w, s, act, DefaultAdditions::Confuse, rate) {
            let c = confuse(w, arg.skill.clone(), act, 4000);
            additions::apply(w, act, c);
        }
    }
    let element = weapon_element(w, s);
    physical_attack_2(w, s, &list, arg, element, factor);
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;
    use lumeris_skill::prelude::*;

    /// lv 1: confuse rate 25, draw 24 confuses the mob; then a physical attack at factor 3.0 over it.
    #[test]
    fn beat_up_lv1_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script([24].into_iter().chain(phys1()));
        assert_eq!(fx.cast(entry(2352), pc, mob, 1), 0);
        assert_eq!(fx.rng_args().first(), Some(&(0, 99)));
        let tr = fx.trace();
        assert!(tr.contains(&Tr::Apply { name: "Confuse".into(), target: mob, life: 4000 }));
        assert_eq!(tr.last(), Some(&phys_tr(1, 3.0, 2)));
    }
}
