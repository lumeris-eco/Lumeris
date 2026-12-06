//! Alchemist skill 2389: dust explosion, an area hit that lowers melee hit.
//! Registered ids: 2389.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::{cast_i16, cast_i32_f32};
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::kit::{area, default_buff};
use lumeris_skill::prelude::*;

const KEY: &str = "DustExplosion_hit_melee";

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Valid attack targets within 100 of `d` (self included) each get the "DustExplosion" buff for
/// `3000 + 2000 * lv` ms without a roll; then `physical_attack_2` with the weapon element, factor `4.0 + 0.5 * lv`.
/// RNG: [`physical_attack_2` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = 4.0f32 + 0.5f32 * f32::from(lv);
    let lifetime = 3000 + 2000 * i32::from(lv);
    let list = area::targets(w, s, d, 100, true);
    for &act in &list {
        let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
        additions::apply(w, act, default_buff(arg.skill.clone(), "DustExplosion", lifetime, lifetime, beh));
    }
    let element = w.resolve(s).map_or(Element::Neutral, |a| a.actor.weapon_element());
    physical_attack_2(w, s, &list, arg, element, factor);
}

/// `x = hit_melee * (0.2 + 0.05 * lv)` truncated to i32 and stored, sets `ShortHitDown`,
/// `hit_melee_skill -= x` (as i16), BUFF_CHANGE.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = f32::from(c.skill.as_ref().map_or(0, |s| s.level));
    let Ok(x) = w.actor_mut(a) else { return };
    let add = cast_i32_f32(f32::from(x.status.hit_melee) * (0.2f32 + 0.05f32 * lv));
    c.set_var(KEY, add);
    x.buff.set(BuffFlag::ShortHitDown, true);
    x.status.hit_melee_skill = x.status.hit_melee_skill.wrapping_sub(cast_i16(add));
    broadcast(w, EventType::BuffChange, None, a, true);
}

/// Gives the stored amount back, clears `ShortHitDown`, BUFF_CHANGE.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let Ok(x) = w.actor_mut(a) else { return };
    x.status.hit_melee_skill = x.status.hit_melee_skill.wrapping_add(cast_i16(c.var(KEY)));
    x.buff.set(BuffFlag::ShortHitDown, false);
    broadcast(w, EventType::BuffChange, None, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_db::buff::BuffFlag;
    use lumeris_skill::testkit::{MOB_POS, SkillFixture};

    use super::*;
    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    /// lv 1 on the mob: the 5000 ms buff first (hit_melee 100 → -25, `ShortHitDown`), then a physical hit of k 4.5;
    /// reverted at the end.
    #[tokio::test(start_paused = true)]
    async fn dust_explosion_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS);
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(m) = fx.t.w.actor_mut(mob) {
            m.status.hit_melee = 100;
        }
        assert_eq!(cast(&mut fx, 2389, pc, mob, 1).0, 0);
        fx.rng_args();
        assert_eq!(
            fx.trace(),
            [Tr::Area { center: MOB_POS, r: 100, n: 3 }, apply("DustExplosion", mob, 5000), physl(1, 4.5)]
        );
        assert_eq!(status(&fx, mob).hit_melee_skill, -25);
        assert!(fx.t.w.actor(mob).is_ok_and(|m| m.buff.test(BuffFlag::ShortHitDown)));
        fx.t.advance(5001).await;
        assert_eq!(status(&fx, mob).hit_melee_skill, 0);
        assert!(fx.t.w.actor(mob).is_ok_and(|m| !m.buff.test(BuffFlag::ShortHitDown)));
        fx.check_clean("2389 lv1");
    }
}
