//! Monster skill 8500: mob HP heal, a 10 s regeneration buff.
//! Registered ids: 8500.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::cast_u32_f32;
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

use crate::group04::partner::partner_support_skills::common::{flag, hpu};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `default_buff("MobHolyfeather", 10000, 1000)` on d with a 30 % max-HP heal per period (empty start/end).
/// RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let beh = FnBehavior { update: Some(update), ..Default::default() };
    additions::apply(w, d, default_buff(arg.skill.clone(), "MobHolyfeather", 10000, 1000, beh));
}

/// Per period: heals 30 % of max HP unless the target has no regeneration, clamped at max HP.
fn update(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    let no_regen = flag(w, a, BuffFlag::NoRegen);
    let Ok(x) = w.actor_mut(a) else { return };
    #[allow(clippy::cast_precision_loss)]
    let add = cast_u32_f32(x.max_hp as f32 * 0.3f32);
    if !no_regen {
        // intentional: u32 addition wraps
        x.hp = x.hp.wrapping_add(add);
    }
    if x.hp > x.max_hp {
        x.hp = x.max_hp;
    }
    hpu(w, a);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group04::partner::partner_support_skills::common::fcast;

    /// 300 HP per period on the target (first tick at once, due 0), clamped at max HP; gone after 10 s.
    #[tokio::test(start_paused = true)]
    async fn mob_hp_heal_trace() {
        let mut fx = SkillFixture::new();
        fx.t.w.actor_mut(fx.mob).unwrap().hp = 100;
        fx.script([]);
        fcast!(fx, 8500, mob, mob, 1);
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.trace(), [Tr::Apply { name: "MobHolyfeather".into(), target: fx.mob, life: 10000 }]);
        fx.t.advance(1001).await;
        assert_eq!(fx.t.w.actor(fx.mob).unwrap().hp, 700);
        fx.t.advance(10_001).await;
        assert_eq!(fx.t.w.actor(fx.mob).unwrap().hp, 1000);
        assert!(!additions::has(&fx.t.w, fx.mob, "MobHolyfeather"));
    }
}
