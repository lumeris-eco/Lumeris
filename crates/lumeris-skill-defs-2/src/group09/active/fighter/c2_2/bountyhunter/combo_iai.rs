//! Bounty Hunter skill 2270: chains every iai skill the caster knows.
//! Registered ids: 2270.

use lumeris_db::global::AttackType;
use lumeris_map_core::combat::skill::set_next_combo_skill;
use lumeris_map_core::combat::skill_util::{SkillList, create_auto_cast_info, lvmax};
use lumeris_skill::prelude::*;

use super::slash;

/// (iai skill id, auto-cast delay in ms), queued in this order.
const CHAIN: [(u32, i32); 3] = [(2115, 300), (2201, 1000), (2202, 1000)];

/// A valid attack target, else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    slash::try_cast(w, s, d, arg)
}

/// Opens next combo 2115 and sets the attack type to SLASH; then queues one auto-cast per known iai skill (`skills`
/// or dual job, highest level) at that level. RNG: none.
// A non-PC caster has no skill lists and queues nothing.
// security: a level-0 entry is never queued, so an unlearned skill cannot cast.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    set_next_combo_skill(w, s, 2115);
    arg.attack_type = AttackType::Slash as u8;
    let Ok(pc) = w.pc(s) else { return };
    for (id, delay) in CHAIN {
        let lv = lvmax(pc, id, &[SkillList::Skills]);
        if lv > 0 {
            arg.auto_cast.push(create_auto_cast_info(id, lv, delay, 0xFF, 0xFF));
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;

    /// Knows 2115 lv 3 and 2202 lv 1: two autocasts (300 ms, 1000 ms), no draw.
    #[test]
    fn combo_iai_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            p.skills.insert(2115, sk(2115, 3));
            p.skills.insert(2202, sk(2202, 1));
        }
        let mut arg = fx.arg(2270, 1, pc, mob);
        fx.t.step(|w| super::proc(w, pc, mob, &mut arg, 1));
        assert!(fx.rng_args().is_empty());
        let ac: Vec<_> = arg.auto_cast.iter().map(|a| (a.skill_id, a.level, a.delay)).collect();
        assert_eq!(ac, [(2115, 3, 300), (2202, 1, 1000)]);
    }

    /// A partner caster: no crash, no autocast.
    #[test]
    fn combo_iai_hard_cast_non_pc_caster() {
        let mut fx = SkillFixture::new();
        let (p, mob) = (fx.partner, fx.mob);
        let mut arg = fx.arg(2270, 1, p, mob);
        fx.t.step(|w| super::proc(w, p, mob, &mut arg, 1));
        assert!(arg.auto_cast.is_empty());
    }
}
