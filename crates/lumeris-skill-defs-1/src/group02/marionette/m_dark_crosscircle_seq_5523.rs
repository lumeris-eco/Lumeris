//! Marionette skill 5523: dark cross circle, an area magic attack around the caster.
//! Registered ids: 5523.

use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_skill::kit::area::targets;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `magic_attack_6` over the valid targets in `area(s, 200, false)`, with the caster's weapon element, k 3.5.
/// RNG: `magic_attack_6` draws only.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Ok(e) = w.actor(s).map(|a| a.weapon_element()) else { return };
    let list = targets(w, s, s, 200, false);
    magic_attack_6(w, s, &list, arg, e, 3.5);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::group02::marionette::m_flame_whip_5504::tests::area_magic;

    /// Unarmed PC → Neutral, k 3.5 on the fixture mob.
    #[test]
    fn m_dark_crosscircle_seq_trace() {
        let tr = area_magic(5523, &[0, 6000]);
        assert_eq!(tr.first(), Some(&Tr::Magic { n: 1, element: Element::Neutral as u8, k: 3.5 }));
    }
}
