//! Wizard skill Energy Groove: a neutral groove bullet.
//! Registered ids: 3002.

use lumeris_skill::kit::groove::proc_sub;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `proc_sub` with Neutral. RNG: none at cast; the magic-attack draws on each bullet tick.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    proc_sub(w, s, d, arg, lv, Element::Neutral);
}

#[cfg(test)]
mod tests {
    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;
    use super::*;

    /// The bullet actor and its 200 ms task.
    #[test]
    fn energy_groove_places_the_bullet() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3002, pc, mob, 1).0, 0);
        assert_eq!(fx.trace(), [Tr::Task { name: "Groove".into(), due: 200 }]);
    }
}
