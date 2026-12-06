//! IkspiariArm: a weapon strike that may first cleanse the caster.
//! Registered ids: 2523.

use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_skill::prelude::*;

use crate::group04::partner::partner_support_skills::common::{CLEANSE9, cleanse, welem};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `rnd(0, 99) < 70` → cleanses the caster of `CLEANSE9`; then `physical_attack` on `d` with the weapon
/// element and k `1.4 + 0.3 * lv`. RNG: one `rnd(0, 99)`, then the `physical_attack` draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // the cleanse roll
    if w.rnd(0, 99) < 70 {
        cleanse(w, s, &CLEANSE9);
    }
    let factor = 1.4f32 + 0.3f32 * f32::from(lv);
    let e = welem(w, s);
    physical_attack_1(w, s, d, arg, e, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group04::partner::partner_support_skills::common::{PHYS_PC_MOB, fcast};

    /// Draw 69 < 70 removes the caster's Stun, then one physical attack with k 1.4 + 0.3*3.
    #[test]
    fn ikspiari_arm_trace() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        let b = additions::concrete::default_buff(None, "Stun", 30000);
        fx.t.step(|w| additions::apply(w, pc, b));
        fx.trace();
        let mut draws = vec![69];
        draws.extend(PHYS_PC_MOB);
        fx.script(draws);
        fcast!(fx, 2523, pc, mob, 3);
        assert_eq!(fx.rng_args()[0], (0, 99));
        assert_eq!(
            fx.trace(),
            [
                Tr::Remove { name: "Stun".into() },
                Tr::Phys { n: 1, element: Element::Neutral as u8, atk_bonus: 1.4f32 + 0.3f32 * 3.0, def_type: 0, overload: 1 },
            ]
        );
    }
}
