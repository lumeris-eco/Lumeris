//! MobTrStun: stuns the possessors of a PC target.
//! Registered ids: 7583.

use lumeris_map_core::combat::additions::concrete::stun;
use lumeris_map_core::combat::skill_util::DefaultAdditions;
use lumeris_skill::prelude::*;

use crate::group03::monster::mob_tr_silence_atk_7544::tr_possessed;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Stun at rate 99 for 5000 ms on each possessor of a PC target (`tr_possessed`).
/// RNG: one `rnd(0, 99)` addition roll per possessor.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    tr_possessed(w, s, d, arg, DefaultAdditions::Stun, 99, 5000, stun);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group03::monster::mob_darkart_7543::t::*;
    use lumeris_skill::prelude::*;

    /// One possessor: draw 98 < 99 applies Stun (5000 ms) on it, not on the target PC.
    #[test]
    fn mob_tr_stun_trace() {
        let mut fx = SkillFixture::new();
        let p = possessor(&mut fx);
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script([98]);
        cast(&mut fx, 7583, mob, pc, 1);
        assert_eq!(fx.rng_args(), [(0, 99)]);
        assert_eq!(fx.trace()[0], Tr::Apply { name: "Stun".into(), target: p, life: 5000 });
        assert!(adds(&fx, pc).is_empty());
        fx.check_clean("7583");
    }

    /// Draw 99 is not below 99: nothing applied.
    #[test]
    fn mob_tr_stun_roll_fails() {
        let mut fx = SkillFixture::new();
        let p = possessor(&mut fx);
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script([99]);
        cast(&mut fx, 7583, mob, pc, 1);
        fx.rng_args();
        assert!(adds(&fx, p).is_empty());
    }
}
