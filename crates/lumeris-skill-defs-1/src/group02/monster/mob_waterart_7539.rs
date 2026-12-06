//! Monster skill Mob Waterart: water magic around the caster, the caster included.
//! Registered ids: 7539.

use lumeris_skill::prelude::*;

use super::mob_fireart_7538::art;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `art` with Water. RNG: only the magic attack draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    art(w, s, arg, Element::Water);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::prelude::*;

    #[test]
    fn mob_waterart_trace() {
        crate::group02::monster::mob_fireart_7538::tests::art_case(7539, Element::Water);
    }
}
