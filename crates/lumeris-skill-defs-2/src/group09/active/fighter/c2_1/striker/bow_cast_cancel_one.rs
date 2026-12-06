//! Striker buff that carries a cast-cancel rate.
//! Registered ids: 2267.

use std::any::Any;

use lumeris_map_core::combat::additions::{self, Behavior, Class, concrete::default_buff};
use lumeris_skill::prelude::*;

/// The "BowCastCancelOne" buff: empty
/// handlers and a public `cancel_rate`. Nothing in the map server reads it yet.
#[derive(Debug, Clone, Copy)]
pub struct BowCastCancelOneBuff {
    pub cancel_rate: f32,
}

impl Behavior for BowCastCancelOneBuff {
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the 15000 ms "BowCastCancelOne" buff on `d` with `cancel_rate = lv/10`.
/// RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let mut b = default_buff(arg.skill.clone(), "BowCastCancelOne", 15000);
    b.class = Class::Custom("BowCastCancelOneBuff");
    b.beh.push(Box::new(BowCastCancelOneBuff { cancel_rate: f32::from(lv) / 10f32 }));
    additions::apply(w, d, b);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;

    #[test]
    fn bow_cast_cancel_one_lv3_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(fx.cast(entry(2267), fx.pc, fx.pc, 3), 0);
        assert!(fx.rng_args().is_empty());
        let pc = fx.pc;
        assert_eq!(fx.trace(), [Tr::Apply { name: "BowCastCancelOne".into(), target: pc, life: 15000 }]);
        let rate = lumeris_map_core::combat::skill_util::addition(&fx.t.w, pc, "BowCastCancelOne")
            .and_then(|b| b.behavior::<BowCastCancelOneBuff>())
            .map(|b| b.cancel_rate);
        assert_eq!(rate, Some(3f32 / 10f32));
        fx.check_clean("2267");
    }
}
