//! Monster skill Mob Healing 1: heals the most damaged mob nearby, stronger.
//! Registered ids: 7520.

use lumeris_skill::prelude::*;

use super::mob_healing_7519::heal;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `heal` with factor -35.8 for a boss, else -3.58. RNG: only the magic attack draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    heal(w, s, arg, -35.8, -3.58);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::prelude::*;

    use crate::group02::monster::mob_healing_7519::tests::heal_case;

    /// Caster damaged (ratio 0 < the other's 1): it heals itself with Holy k -3.58.
    #[test]
    fn mob_healing1_trace() {
        let (m2, target, tr) = heal_case(7520, 500, 1000);
        assert_ne!(target, m2);
        assert_eq!(tr, [Tr::Magic { n: 1, element: Element::Holy as u8, k: -3.58 }]);
    }
}
