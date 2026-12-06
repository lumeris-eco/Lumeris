//! Swordman skill Feint: draws a mob's aggro onto the caster.
//! Registered ids: 2102.

use lumeris_map_core::combat::additions::{self, concrete::skill_cd};
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_map_core::combat::skill_util::attract_mob;
use lumeris_map_core::world::broadcast::send_effect;
use lumeris_skill::prelude::*;

/// -30 while `"TauntCD"` is on the caster.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if additions::has(w, s, "TauntCD") { -30 } else { 0 }
}

/// `skill_cd("TauntCD", 5000)` on s, `attract_mob(s, d, max atk * 15)` (truncated to i32), effect 4539 on d.
/// RNG: none.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    additions::apply(w, s, skill_cd(arg.skill.clone(), "TauntCD", 5000));
    let atk = w.resolve(s).map_or(0, |a| {
        let st = &a.actor.status;
        st.max_atk1.max(st.max_atk2).max(st.max_atk3)
    });
    attract_mob(w, s, d, cast_i32_f32(f32::from(atk) * 15f32));
    send_effect(w, d, 4539);
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    #[tokio::test(start_paused = true)]
    async fn feint_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2102, pc, mob, 1).0, 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "TauntCD".into(), target: pc, life: 5000 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(cast(&mut fx, 2102, pc, mob, 1).0, -30);
        fx.t.advance(5001).await;
        assert_eq!(cast(&mut fx, 2102, pc, mob, 1).0, 0);
    }
}
