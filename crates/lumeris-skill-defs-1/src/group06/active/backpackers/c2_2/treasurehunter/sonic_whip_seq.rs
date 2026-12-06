//! Treasure Hunter skill 2431: the second step of Sonic Whip, a seven-hit lash.
//! Registered ids: 2431.

use lumeris_map_core::combat::skill_util::{check_valid_attack_target, create_auto_cast_info};
use lumeris_skill::prelude::*;

use super::conth_whip::whip_hits;
use super::sonic_whip::{sonic_factor, sonic_try_cast};

/// The cast check of skill 2430 (`sonic_try_cast`).
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    sonic_try_cast(w, s, d)
}

/// A valid attack target → 7 slash hits on `d`, `delay_rate` 4.5, then auto-cast 2432 at `lv` after 5000 ms, which
/// the auto-cast task ignores (a chained step's own list is dropped). RNG: [`physical_attack_2` draws] per hit.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if !check_valid_attack_target(w, s, d) {
        return;
    }
    let factor = sonic_factor(w, s, lv);
    whip_hits(w, s, d, arg, 7, factor);
    arg.auto_cast.push(create_auto_cast_info(2432, lv, 5000, 0xFF, 0xFF));
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::{entry, phys};

    /// lv 1: 7 hits at 0.55, auto-cast 2432 after 5000 ms.
    #[test]
    fn sonic_whip_seq_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(phys(7));
        let (pc, mob, e) = (fx.pc, fx.mob, entry(2431));
        let mut arg = fx.arg(2431, 1, pc, mob);
        fx.t.step(|w| (e.proc)(w, pc, mob, &mut arg, 1));
        fx.rng_args();
        assert_eq!(fx.trace(), [Tr::Phys { n: 7, element: 0, atk_bonus: 0.3f32 + 0.25f32, def_type: 0, overload: 2 }]);
        let ac: Vec<_> = arg.auto_cast.iter().map(|i| (i.skill_id, i.level, i.delay)).collect();
        assert_eq!(ac, [(2432, 1, 5000)]);
        fx.check_clean("2431");
    }

    /// An invalid target (self) does nothing.
    #[test]
    fn sonic_whip_seq_invalid_target() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, e) = (fx.pc, entry(2431));
        let mut arg = fx.arg(2431, 1, pc, pc);
        fx.t.step(|w| (e.proc)(w, pc, pc, &mut arg, 1));
        assert_eq!(fx.trace(), []);
        assert!(arg.auto_cast.is_empty());
    }

    #[test]
    fn sonic_whip_seq_try_cast() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(fx.cast(entry(2431), fx.pc, fx.mob, 1), -5);
    }
}
