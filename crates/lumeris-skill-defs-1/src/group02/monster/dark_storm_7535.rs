//! Monster skill 7535: dark storm, a ground-targeted dark magic area attack.
//! Registered ids: 7535.

use lumeris_skill::prelude::*;

use super::water_storm_7534::storm;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `storm(Dark)`. RNG: `magic_attack_6` draws only.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    storm(w, s, arg, Element::Dark);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::prelude::*;

    #[test]
    fn dark_storm_trace() {
        crate::group02::monster::water_storm_7534::tests::storm_case(7535, Element::Dark);
    }
}
