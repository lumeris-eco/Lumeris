//! ElementAddUp: Soul of light / Soul of darkness, a marker passive.
//! Registered ids: 934 (Holy, "LightAddUp"), 935 (Dark, "DarkAddUp").

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::prelude::*;

use super::max_hp_up::apply_passive;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _e: Element, _name: &str) -> i32 {
    0
}

/// Always-active passive `name` with empty handlers (nothing reads it). RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8, _e: Element, name: &str) {
    apply_passive(w, s, arg, name, true, nothing, nothing);
}

/// The empty start and end handlers.
fn nothing(_w: &mut World, _a: ActorKey, _c: &mut AdditionCore) {}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;
    use lumeris_skill::testkit::SkillFixture;

    use crate::group02::global::passive::max_hp_up::tests::run;

    /// 934 → "LightAddUp", 935 → "DarkAddUp": stored and active, nothing else.
    #[test]
    fn element_add_up_names() {
        for (id, name) in [(934, "LightAddUp"), (935, "DarkAddUp")] {
            let mut fx = SkillFixture::new();
            fx.script([]);
            let pc = fx.pc;
            run(&mut fx, id, pc, pc, 1);
            assert_eq!(fx.trace(), [lumeris_skill::prelude::Tr::Apply { name: name.into(), target: pc, life: 0 }]);
            assert!(additions::get(&fx.t.w, pc, name).is_some_and(|b| b.core.activated));
            assert!(fx.rng_args().is_empty());
            fx.check_clean(name);
        }
    }
}
