//! MobReflection: puts a magic reflect buff on the target.
//! Registered ids: 7608.

use lumeris_map_core::combat::additions::{self, FnBehavior};
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies `MagicReflect` (120000 ms) with empty handlers on `d`; the damage code checks the addition by
/// name. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let b = default_buff(arg.skill.clone(), "MagicReflect", 120000, 120000, FnBehavior::default());
    additions::apply(w, d, b);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group03::monster::mob_darkart_7543::t::*;

    #[tokio::test(start_paused = true)]
    async fn mob_reflection_trace() {
        let mut fx = SkillFixture::new();
        let mob = fx.mob;
        fx.script([]);
        cast(&mut fx, 7608, mob, mob, 1);
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.trace(), [Tr::Apply { name: "MagicReflect".into(), target: mob, life: 120000 }]);
        fx.t.advance(120_001).await;
        assert!(adds(&fx, mob).is_empty());
        fx.check_clean("7608");
    }
}
