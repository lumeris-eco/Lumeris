//! Dark Stalker skill 500: Ruthless, extra damage against a debuffed target.

use lumeris_map_core::combat::additions::concrete::default_passive_skill;
use lumeris_map_core::combat::additions::{self, AdditionCore};
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::{Attached, level};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the always-active passive "ruthless" attached to the caster and stored on `d` (the same actor when run from
/// `cast_passive_skills`). `check_buff_for_damage` reads it: damage ×(1 + t_int["ruthless"] * 0.1) on a debuffed
/// target. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let mut b = default_passive_skill(arg.skill.clone(), "ruthless", true);
    b.core.attached = Some(s);
    b.beh.push(Box::new(Attached { actor: s, start, end }));
    additions::apply(w, d, b);
}

/// A PC gets `t_int["ruthless"] = lv`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = i32::from(level(c));
    if let Ok(pc) = w.pc_mut(a) {
        pc.t_int["ruthless"] = lv;
    }
}

/// Resets `t_int["ruthless"]` to 0.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if let Ok(pc) = w.pc_mut(a) {
        pc.t_int["ruthless"] = 0;
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::{run, traced};

    /// lv 5 (the highest level): t_int 5; removal resets it to 0. A partner gets the entry but no t_int value.
    #[test]
    fn ele_dam_up_trace() {
        let mut fx = SkillFixture::new();
        traced(&mut fx, 500, 5, "ruthless", true);
        let pc = fx.pc;
        assert_eq!(fx.t.w.actor(pc).map(|a| a.t_int["ruthless"]).ok(), Some(5));
        additions::remove(&mut fx.t.w, pc, "ruthless");
        assert_eq!(fx.t.w.actor(pc).map(|a| a.t_int["ruthless"]).ok(), Some(0));
        let p = fx.partner;
        run(&mut fx, 500, p, p, 1);
        assert!(additions::has(&fx.t.w, p, "ruthless"));
        assert_eq!(fx.t.w.actor(p).map(|a| a.t_int["ruthless"]).ok(), Some(0));
    }
}
