//! Elementaler skill 3311: Spell Cancel, cancels the caster's running cast.
//! Registered ids: 3311.

use lumeris_map_core::combat::skill::send_skill_dummy;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `send_skill_dummy` (3311 lv 1): a running `SKILL_CAST` task is cancelled and the dummy SKILL is broadcast; the
/// cast task removal that follows this skill finds nothing left. RNG: none.
// a non-PC caster, or a PC without a session, does nothing
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, _arg: &mut SkillArg, _lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    if let Some(sid) = w.session_of(s) {
        send_skill_dummy(w, sid, 3311, 1);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    /// Without a running cast the dummy is not sent (`send_skill_dummy` checks the task first); a mob does nothing.
    #[test]
    fn spell_cancel_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script([]);
        assert_eq!(tc(&mut fx, 3311, 1, pc, Some(pc)), 0);
        run(&mut fx, 3311, 1, pc, pc);
        run(&mut fx, 3311, 1, mob, mob);
        assert!(fx.trace().is_empty());
        assert!(fx.rng_args().is_empty());
    }
}
