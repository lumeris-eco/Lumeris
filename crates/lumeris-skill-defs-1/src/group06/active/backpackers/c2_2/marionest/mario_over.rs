//! Marionest skill 2329: Mario Over, which has no server-side effect.
//! Registered ids: 2329.

use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Does nothing. RNG: none.
pub fn proc(_w: &mut World, _s: ActorKey, _d: ActorKey, _arg: &mut SkillArg, _lv: u8) {}

#[cfg(test)]
mod tests {
    #[test]
    fn mario_over_stub() {
        crate::group06::active::backpackers::c2_2::gambler::rand_chgstate_circle::tests::check_stub(2329);
    }
}
