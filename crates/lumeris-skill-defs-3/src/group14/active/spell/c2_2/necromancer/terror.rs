//! Terror: a marker debuff on the enemies around the caster.
//! Registered ids: 3297.

use lumeris_map_core::combat::additions;
use lumeris_map_core::combat::skill_util::can_addition_apply;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use super::super::enchanter::soul_of_fire::buff;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// For each valid attack target within 100 of the caster: `can_addition_apply("Terror", 10 * lv)` → a marker buff
/// "Terror" for 2000 + 1000 * lv ms (no handlers; nothing reads it). Random draws: one `rnd(0, 99)` per target from
/// `can_addition_apply` (none for a boss).
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let life = 2000 + 1000 * i32::from(lv);
    for a in area::targets(w, s, s, 100, false) {
        if can_addition_apply(w, s, a, "Terror", 10 * i32::from(lv)) {
            additions::apply(w, a, buff(arg, "Terror", life, Default::default()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::enchanter::soul_of_fire::t::*;

    /// lv 3 (rate 30): the adjacent mob rolls 29 → Terror 5000 ms.
    #[test]
    fn terror_lv3_trace() {
        let mut fx = SkillFixture::new();
        fx.script([29]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3297, 3, pc, mob), 0);
        assert_eq!(
            fx.trace(),
            [
                Tr::Area {
                    center: PC_POS,
                    r: 100,
                    n: 2
                },
                apply("Terror", mob, 5000)
            ]
        );
        assert_eq!(fx.rng_args(), [(0, 99)]);
        fx.check_clean("3297 lv3");
    }
}
