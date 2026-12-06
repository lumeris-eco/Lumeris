//! Machinery skill: mirror (a buff that explodes when it ends).
//! Registered ids: 2324.

use std::any::Any;

use lumeris_map_core::combat::additions::{self, AdditionCore, Behavior, Class, concrete::default_buff};
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::events::{EventType, MapEventArgs};
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::kit::area::targets;
use lumeris_skill::prelude::*;

use crate::group06::active::backpackers::c2_2::gambler::skill_break::weapon_element;

/// State of the "MirrorSkill" buff: a clone of the cast's `SkillArg`.
struct Mirror {
    arg: SkillArg,
}

impl Behavior for Mirror {
    /// On any end: `factor = rnd(10, 400) / 100`; `physical_attack_2` from the holder on the valid targets within
    /// 200 of the holder (holder's weapon element, that factor) with the cloned arg, then the SKILL event from the
    /// holder.
    /// RNG: one `rnd(10, 400)` draw, then [`physical_attack_2` draws].
    fn end(&mut self, w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
        let factor = w.rnd(10, 400) as f32 / 100f32; // the factor draw
        let list = targets(w, a, a, 200, false);
        let element = weapon_element(w, a);
        physical_attack_2(w, a, &list, &mut self.arg, element, factor);
        let ev = MapEventArgs::Skill(Box::new(self.arg.clone()));
        broadcast(w, EventType::Skill, Some(&ev), a, false);
    }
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

/// Puts the "MirrorSkill" buff on `d` for `3000 * lv` ms; it explodes when it ends.
/// RNG: none here (the end draws).
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let mut b = default_buff(arg.skill.clone(), "MirrorSkill", 3000 * i32::from(lv));
    b.class = Class::Custom("MirrorSkillBuff");
    b.beh.push(Box::new(Mirror { arg: arg.partial_clone() }));
    additions::apply(w, d, b);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::{PHYS, entry};

    /// lv 1 on the PC: 3000 ms, then `rnd(10, 400)` 250 → factor 2.5 on the mob next to the PC.
    #[tokio::test(start_paused = true)]
    async fn mirror_skill_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([250].into_iter().chain(PHYS));
        assert_eq!(fx.cast(entry(2324), fx.pc, fx.pc, 1), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "MirrorSkill".into(), target: fx.pc, life: 3000 }]);
        fx.t.advance(3_001).await;
        assert_eq!(fx.rng_args()[0], (10, 400));
        let t = fx.trace();
        assert!(t.contains(&Tr::Phys { n: 1, element: 0, atk_bonus: 2.5, def_type: 0, overload: 2 }), "{t:?}");
        assert!(!additions::has(&fx.t.w, fx.pc, "MirrorSkill"));
        fx.check_clean("2324");
    }
}
