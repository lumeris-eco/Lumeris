//! ElementLimitUp: the per-element mastery passives, markers only.
//! Registered ids: 936 (Fire), 937 (Water), 938 (Wind), 939 (Earth), 940 (Holy), 941 (Dark).

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::prelude::*;

use super::max_hp_up::apply_passive;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _e: Element) -> i32 {
    0
}

/// Always-active passive `"<E>LimitUp"` (the element's name plus "LimitUp") with empty handlers. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8, e: Element) {
    apply_passive(w, s, arg, &format!("{e:?}LimitUp"), true, nothing, nothing);
}

/// The empty start and end handlers.
fn nothing(_w: &mut World, _a: ActorKey, _c: &mut AdditionCore) {}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;
    use lumeris_skill::testkit::SkillFixture;

    use crate::group02::global::passive::max_hp_up::tests::run;

    #[test]
    fn element_limit_up_names() {
        let names = [(936, "FireLimitUp"), (937, "WaterLimitUp"), (938, "WindLimitUp"), (939, "EarthLimitUp"), (940, "HolyLimitUp"), (941, "DarkLimitUp")];
        for (id, name) in names {
            let mut fx = SkillFixture::new();
            fx.script([]);
            let pc = fx.pc;
            run(&mut fx, id, pc, pc, 1);
            assert_eq!(fx.trace(), [lumeris_skill::prelude::Tr::Apply { name: name.into(), target: pc, life: 0 }]);
            assert!(additions::has(&fx.t.w, pc, name));
            assert!(fx.rng_args().is_empty());
            fx.check_clean(name);
        }
    }
}
