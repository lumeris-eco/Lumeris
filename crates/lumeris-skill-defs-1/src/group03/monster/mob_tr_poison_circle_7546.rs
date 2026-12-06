//! MobTrPoisonCircle: poisons the possessors of a PC target.
//! Registered ids: 7546.

use lumeris_map_core::combat::additions::concrete::poison;
use lumeris_map_core::combat::skill_util::DefaultAdditions;
use lumeris_skill::prelude::*;

use crate::group03::monster::mob_tr_silence_atk_7544::tr_possessed;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Poison at rate 20 for 30000 ms on each possessor of a PC target (`tr_possessed`).
/// RNG: one `rnd(0, 99)` addition roll per possessor.
// intentional: despite "Circle" in its name this is not an area skill
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    tr_possessed(w, s, d, arg, DefaultAdditions::Poison, 20, 30000, poison);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group03::monster::mob_darkart_7543::t::*;
    use lumeris_skill::prelude::*;

    /// One possessor: draw 19 < 20 applies Poison (30000 ms) on it, not on the target PC.
    #[test]
    fn mob_tr_poison_circle_trace() {
        let mut fx = SkillFixture::new();
        let p = possessor(&mut fx);
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script([19]);
        cast(&mut fx, 7546, mob, pc, 1);
        assert_eq!(fx.rng_args(), [(0, 99)]);
        assert_eq!(fx.trace()[0], Tr::Apply { name: "Poison".into(), target: p, life: 30000 });
        assert!(adds(&fx, pc).is_empty());
        fx.check_clean("7546");
    }

    /// Draw 20 is not below 20: nothing applied.
    #[test]
    fn mob_tr_poison_circle_roll_fails() {
        let mut fx = SkillFixture::new();
        let p = possessor(&mut fx);
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script([20]);
        cast(&mut fx, 7546, mob, pc, 1);
        fx.rng_args();
        assert!(adds(&fx, p).is_empty());
    }
}
