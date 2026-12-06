//! Gambler skill: double up.
//! Registered ids: 2377.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior, concrete::default_passive_skill};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the "DoubleUp" passive from an active skill; it lives until the next `cast_passive_skills`, which
/// removes it by exact type. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let mut b = default_passive_skill(arg.skill.clone(), "DoubleUp", true);
    b.beh.push(Box::new(FnBehavior { start: Some(start), end: Some(end), ..Default::default() }));
    additions::apply(w, s, b);
}

/// Adds 2127, 3286, 3287, 2374 and 2375 to the caster's `double_up_list`.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.double_up_list.extend([2127, 3286, 3287, 2374, 2375]);
    }
}

/// Clears `double_up_list`.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.double_up_list.clear();
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::entry;

    fn list(fx: &SkillFixture) -> Vec<u16> {
        fx.t.w.actor(fx.pc).map(|a| a.status.double_up_list.clone()).unwrap_or_default()
    }

    /// The five ids are listed on the caster; a recast ends (clears) and restarts the list.
    #[test]
    fn double_up_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(fx.cast(entry(2377), fx.pc, fx.pc, 1), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "DoubleUp".into(), target: fx.pc, life: 0 }]);
        assert_eq!(list(&fx), [2127, 3286, 3287, 2374, 2375]);
        fx.cast(entry(2377), fx.pc, fx.pc, 1);
        assert_eq!(list(&fx), [2127, 3286, 3287, 2374, 2375]);
        additions::remove(&mut fx.t.w, fx.pc, "DoubleUp");
        assert!(list(&fx).is_empty());
        assert!(fx.rng_args().is_empty());
        fx.check_clean("2377");
    }
}
