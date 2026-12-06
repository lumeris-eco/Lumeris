//! Hawkeye skill 2539: Mirage Shot, spends ammunition to summon a shadow of the caster that fights with 2540.
//! Registered ids: 2539.

use std::any::Any;
use std::sync::Arc;

use lumeris_db::actor::{Actor, ActorShadow};
use lumeris_db::mob::AiMode;
use lumeris_map_core::combat::additions::{self, AdditionCore, Behavior, Class, clear_task_addition, concrete::default_buff};
use lumeris_map_core::combat::numcast::{cast_i16, cast_u32_f32};
use lumeris_map_core::combat::skill_util::{check_pc_long_attack, create_auto_cast_info, pc_arrow_and_bullet_down};
use lumeris_map_core::hooks::SpawnAi;
use lumeris_map_core::world::HandlerKind;
use lumeris_map_core::world::actors::{current_key, delete_actor, drop_actor, insert_actor, register_actor};
use lumeris_map_core::world::visibility::{on_actor_visibility_change, send_visible_actors_to_actor};
use lumeris_skill::mob_ai::events;
use lumeris_skill::prelude::*;

/// The `check_pc_long_attack` result for `level * 3` ammunition (-5, -34, -55, -35, -56).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    let n = i32::from(arg.skill.as_ref().map_or(0, |k| k.level)) * 3;
    check_pc_long_attack(w, s, n)
}

/// A PC with `level * 3` ammunition spends it one unit at a time (one item update each); then the "MirageShotbuff"
/// buff (5000 ms) is applied twice on the caster (the second ends the first: shadow 1 appears and goes at once), then
/// auto-cast 2540 after 1000 ms.
/// RNG: draws 1-2 shadow 1 `rnd(-1, 1)` X, Y; draws 3-4 shadow 2 X, Y.
// a non-PC caster does nothing, since the shadow is built from a PC
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    let n = i32::from(lv) * 3;
    if check_pc_long_attack(w, s, n) == 0 {
        for _ in 0..n {
            pc_arrow_and_bullet_down(w, s, 1);
        }
    }
    for _ in 0..2 {
        let mut b = default_buff(arg.skill.clone(), "MirageShotbuff", 5000);
        b.class = Class::Custom("MirageShotbuff");
        b.beh.push(Box::new(Mirage { shadow: None }));
        additions::apply(w, s, b);
    }
    arg.auto_cast.push(create_auto_cast_info(2540, lv, 1000, 0, 0));
}

/// The shadow of one buff.
struct Mirage {
    shadow: Option<ActorKey>,
}

impl Behavior for Mirage {
    /// Summons the shadow through `mirage_me` at the skill level.
    fn start(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        self.shadow = mirage_me(w, a, c.skill.as_ref().map_or(0, |k| k.level));
    }

    /// Pauses the shadow's AI, clears its tasks and deletes it.
    // the shadow is deleted through its own key, so a map change of the PC within 5 s leaves nothing behind
    fn end(&mut self, w: &mut World, _a: ActorKey, _c: &mut AdditionCore) {
        if let Some(k) = self.shadow.take() {
            events::pause(w, k);
            clear_task_addition(w, k);
            delete_actor(w, k);
            drop_actor(w, k);
        }
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// Builds an `ActorShadow` of the PC next to it (AI mode 1, master the PC, attack event {2540: 100}, range 12),
/// `max_hp = pc.max_hp * (0.1 + 0.2 * lv)`, `hp = pc.max_hp`.
/// RNG: draw 1 `rnd(-1, 1)` X, draw 2 `rnd(-1, 1)` Y.
// intentional: hp is the PC's max_hp, above the shadow's own max_hp; the client shows it that way
fn mirage_me(w: &mut World, pc_key: ActorKey, level: u8) -> Option<ActorKey> {
    let pc = w.pc(pc_key).ok()?;
    let mut sh = ActorShadow::new(pc);
    sh.base.owner_pc = Some(pc_key);
    let (map_id, px, py, max_hp, speed) = (pc.map_id, pc.x, pc.y, pc.max_hp, pc.speed());
    sh.base.base.name = pc.name.clone();
    sh.base.base.map_id = map_id;
    // draws 1 and 2: the offset around the PC
    sh.base.base.x = cast_i16(i32::from(px) + w.rnd(-1, 1));
    sh.base.base.y = cast_i16(i32::from(py) + w.rnd(-1, 1));
    let b = &mut sh.base.base;
    b.max_hp = cast_u32_f32(max_hp as f32 * (0.1f32 + 0.2f32 * f32::from(level)));
    b.hp = max_hp;
    b.set_speed(speed);
    sh.data_mut().range = 12f32;
    let key = insert_actor(w, Actor::Shadow(Box::new(sh)), HandlerKind::Pet);
    let mode = AiMode { ai: 1, event_attacking: vec![(2540, 100)], event_attacking_skill_rate: 100, ..AiMode::default() };
    events::init_spawned(w, key, SpawnAi { master: Some(pc_key), mode_override: Some(Arc::new(mode)), ..SpawnAi::default() });
    if !register_actor(w, key, map_id) {
        drop_actor(w, key);
        return None;
    }
    let key = current_key(w, key)?;
    w.actor_mut(key).ok()?.invisible = false;
    on_actor_visibility_change(w, key);
    send_visible_actors_to_actor(w, key);
    events::start(w, key);
    Some(key)
}

#[cfg(test)]
mod tests {
    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;

    use super::*;

    fn shadows(fx: &SkillFixture) -> Vec<ActorKey> {
        fx.t.w.actors.values().filter(|a| matches!(a.actor, Actor::Shadow(_))).map(|a| a.rt.key).collect()
    }

    #[test]
    fn mirage_shot_try_cast_needs_a_long_weapon() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(try_only(&mut fx, 2539, pc, Some(mob), 1), -5);
    }

    /// lv 2: 4 draws, two applies (the first shadow is gone at once), the second shadow lives 5 s with
    /// `max_hp = 50 * 0.5` and `hp = 50` (the fixture PC); auto-cast 2540 lv 2 after 1000 ms.
    #[tokio::test(start_paused = true)]
    async fn mirage_shot_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([-1, 0, 1, 1]);
        let (pc, mob) = (fx.pc, fx.mob);
        let arg = proc_only(&mut fx, 2539, pc, mob, 2);
        assert_eq!(fx.rng_args(), [(-1, 1); 4]);
        let apply = Tr::Apply { name: "MirageShotbuff".into(), target: pc, life: 5000 };
        assert_eq!(fx.trace().iter().filter(|t| **t == apply).count(), 2);
        let sh = shadows(&fx);
        assert_eq!(sh.len(), 1, "shadow 1 ended at the second apply");
        let a = fx.t.w.actor(sh[0]).expect("shadow");
        assert_eq!((a.x, a.y, a.max_hp, a.hp), (10051, 10051, 25, 50));
        assert_eq!(arg.auto_cast.len(), 1);
        assert_eq!((arg.auto_cast[0].skill_id, arg.auto_cast[0].level, arg.auto_cast[0].delay), (2540, 2, 1000));
        fx.t.advance(5_001).await;
        assert!(shadows(&fx).is_empty());
        assert!(!additions::has(&fx.t.w, pc, "MirageShotbuff"));
    }

    /// A mob caster does nothing.
    #[test]
    fn mirage_shot_mob_caster() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        let arg = proc_only(&mut fx, 2539, mob, pc, 1);
        assert!(fx.trace().is_empty());
        assert!(arg.auto_cast.is_empty());
    }

    /// The shadow is deleted through its own key, not through the PC's current map.
    #[tokio::test(start_paused = true)]
    async fn mirage_shot_shadow_deleted_by_key() {
        let mut fx = SkillFixture::new();
        fx.script([0, 0, 0, 0]);
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 2539, pc, mob, 1);
        let sh = shadows(&fx);
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.map_id = 0;
        }
        fx.t.advance(5_001).await;
        assert!(fx.t.w.resolve(sh[0]).is_none());
    }
}
