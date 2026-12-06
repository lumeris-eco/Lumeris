//! Knight holy strike that briefly stiffens the target.
//! Registered ids: 2125.

use lumeris_map_core::combat::additions::{self, concrete::stiff};
use lumeris_map_core::combat::damage::{DefType, physical_attack_4};
use lumeris_skill::prelude::*;

const FACTORS: [f32; 6] = [0f32, 2.0, 3.4, 4.8, 6.2, 7.6];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `physical_attack_4(IgnoreRight, Holy, 0, f, false)`, then a 500 ms stiff on d (no roll; it
/// ends on the first timer pass). RNG: [`physical_attack_4` draws].
// a level past the table (6 and up) does nothing, not even the hit
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let Some(&f) = FACTORS.get(usize::from(lv)) else { return };
    physical_attack_4(w, s, &[d], arg, DefType::IgnoreRight, Element::Holy, 0, f, false);
    let b = stiff(w, arg.skill.clone(), d, 500);
    additions::apply(w, d, b);
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    #[test]
    fn valkyrie_lv2_trace() {
        let mut fx = SkillFixture::new();
        loose(&mut fx);
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 2125, pc, mob, 2);
        let t = fx.trace();
        let holy = Element::Holy as u8;
        assert!(
            matches!(t[0], Tr::Phys { n: 1, element, atk_bonus, overload: 4, .. } if element == holy && (atk_bonus - 3.4).abs() < 1e-6)
        );
        assert_eq!(t.last(), Some(&Tr::Apply { name: "Stiff".into(), target: mob, life: 500 }));
    }

    /// Level 6 is past the table: nothing happens.
    #[test]
    fn valkyrie_lv6_no_effect() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 2125, pc, mob, 6);
        assert!(fx.trace().is_empty());
    }
}
