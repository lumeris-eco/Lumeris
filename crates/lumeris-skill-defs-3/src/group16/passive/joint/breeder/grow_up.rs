//! Breeder skill 1000: Grow Up, extra partner experience.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::apply_passive;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the always-active passive "PartnerExpUP" on the caster; the partner exp bonus in `apply_partner_lv_exp`
/// reads it. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    apply_passive(w, s, arg, "PartnerExpUP", true, start, end);
}

/// A PC gets `t_int["PartnerExpUPRate"] = 5`.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if let Ok(pc) = w.pc_mut(a) {
        pc.t_int["PartnerExpUPRate"] = 5;
    }
}

/// Resets `t_int["PartnerExpUPRate"]` to 0.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if let Ok(pc) = w.pc_mut(a) {
        pc.t_int["PartnerExpUPRate"] = 0;
    }
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;
    use lumeris_skill::testkit::SkillFixture;

    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::traced;

    #[test]
    fn grow_up_trace() {
        let mut fx = SkillFixture::new();
        traced(&mut fx, 1000, 1, "PartnerExpUP", true);
        let pc = fx.pc;
        assert_eq!(fx.t.w.actor(pc).map(|a| a.t_int["PartnerExpUPRate"]).ok(), Some(5));
        additions::remove(&mut fx.t.w, pc, "PartnerExpUP");
        assert_eq!(fx.t.w.actor(pc).map(|a| a.t_int["PartnerExpUPRate"]).ok(), Some(0));
    }
}
