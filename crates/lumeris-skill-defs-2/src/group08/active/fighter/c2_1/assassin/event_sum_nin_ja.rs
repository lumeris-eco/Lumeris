//! Assassin skill EventSumNinJa: summons shadow decoys of the caster.
//! Registered ids: 2251.

use std::sync::Arc;

use lumeris_db::actor::{Actor, ActorShadow};
use lumeris_db::mob::AiMode;
use lumeris_map_core::HResult;
use lumeris_map_core::combat::numcast::{cast_i16, cast_u32_f32};
use lumeris_map_core::hooks::SpawnAi;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_map_core::world::actors::{current_key, delete_actor, drop_actor, insert_actor, register_actor};
use lumeris_map_core::world::visibility::{on_actor_visibility_change, send_visible_actors_to_actor};
use lumeris_skill::kit::Ticker;
use lumeris_skill::kit::summon::delete_slave;
use lumeris_skill::mob_ai::events;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Lv 1: the old shadow goes, a new decoy with AI mode 0 appears at `s + (rnd(1,10), rnd(1,10))`. Lv 2+: when the
/// caster has `lv-1` or more slaves the first one goes; a decoy with AI mode 1 and master s, `max_hp/hp * 0.5*lv`,
/// appears on s. Each lives `lv*10000` ms (task "Shadow").
/// RNG: lv 1: `rnd(1, 10)` for X, then `rnd(1, 10)` for Y; lv 2+: none.
// Only a PC caster summons; for any other caster nothing happens.
// Lv 1 removes the first slave that is a shadow, skipping other slave kinds.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, _arg: &mut SkillArg, lv: u8) {
    let Ok(pc) = w.pc(s) else { return };
    let mut sh = ActorShadow::new(pc);
    let decoy = lumeris_map_core::l10n::strings().skill_decoy.unwrap_or("");
    sh.base.base.name = format!("{decoy}{}", pc.name);
    sh.base.base.map_id = pc.map_id;
    sh.base.owner_pc = Some(s);
    let d = sh.data_mut();
    let less10 = |v: u16| v.saturating_sub(10);
    (d.intel, d.str, d.mag, d.dex, d.agi, d.vit) =
        (less10(pc.int), less10(pc.str), less10(pc.mag), less10(pc.dex), less10(pc.agi), less10(pc.vit));
    let (px, py, max_hp, hp, speed) = (pc.x, pc.y, pc.max_hp, pc.hp, pc.speed());
    let k = f32::from(lv) * 0.5f32;
    let (mode, master) = if lv == 1 {
        if let Some(old) = first_shadow(w, s) {
            events::pause(w, old);
            delete_actor(w, old);
            remove_slave(w, s, old);
            w.remove_task(old, "Shadow");
            drop_actor(w, old);
        }
        sh.base.base.x = cast_i16(i32::from(px) + w.rnd(1, 10));
        sh.base.base.y = cast_i16(i32::from(py) + w.rnd(1, 10));
        (0, None)
    } else {
        // compared as signed: level 0 compares the slave count against -1
        let first = w
            .resolve(s)
            .filter(|a| i64::try_from(a.actor.slaves.len()).unwrap_or(i64::MAX) >= i64::from(lv) - 1)
            .and_then(|a| a.actor.slaves.first().copied());
        if let Some(first) = first {
            delete_slave(w, s, first);
        }
        let b = &mut sh.base.base;
        (b.x, b.y) = (px, py);
        b.max_hp = cast_u32_f32(max_hp as f32 * k);
        b.hp = cast_u32_f32(hp as f32 * k);
        b.set_speed(speed);
        sh.data_mut().range = 1f32;
        (1, Some(s))
    };
    let map_id = sh.base.base.map_id;
    let key = insert_actor(w, Actor::Shadow(Box::new(sh)), HandlerKind::Pet);
    let mode_override = Some(Arc::new(AiMode { ai: mode, ..AiMode::default() }));
    events::init_spawned(w, key, SpawnAi { master, mode_override, ..SpawnAi::default() });
    if !register_actor(w, key, map_id) {
        drop_actor(w, key);
        return;
    }
    let Some(key) = current_key(w, key) else { return };
    if let Ok(a) = w.actor_mut(key) {
        a.invisible = false;
    }
    on_actor_visibility_change(w, key);
    send_visible_actors_to_actor(w, key);
    events::start(w, key);
    let life = i32::from(lv) * 10000;
    Ticker::new("Shadow", (s, key), expire).start_on(w, key, life, life);
    if let Ok(a) = w.actor_mut(s) {
        a.slaves.push(key);
    }
}

fn first_shadow(w: &World, s: ActorKey) -> Option<ActorKey> {
    let slaves = &w.resolve(s)?.actor.slaves;
    slaves.iter().copied().find(|&k| w.resolve(k).is_some_and(|a| matches!(a.actor, Actor::Shadow(_))))
}

fn remove_slave(w: &mut World, s: ActorKey, k: ActorKey) {
    if let Ok(a) = w.actor_mut(s)
        && let Some(i) = a.slaves.iter().position(|&x| x == k)
    {
        a.slaves.remove(i);
    }
}

/// Expiry of a shadow: pause the AI, delete the shadow, drop it from the caster's slaves, remove and stop the task.
// Runs on the world scheduler, under the world lock.
fn expire(w: &mut World, st: &mut (ActorKey, ActorKey), me: TaskId) -> HResult {
    let (castor, shadow) = *st;
    events::pause(w, shadow);
    delete_actor(w, shadow);
    remove_slave(w, castor, shadow);
    if let Ok(rt) = w.actor_rt_mut(shadow) {
        rt.tasks.remove("Shadow");
    }
    w.deactivate_task(me);
    drop_actor(w, shadow);
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    fn slaves(fx: &SkillFixture) -> Vec<ActorKey> {
        fx.t.w.actor(fx.pc).expect("pc").slaves.clone()
    }

    /// lv 1: the decoy appears at +(3, 7), lives 10 s, and a recast replaces it.
    #[tokio::test(start_paused = true)]
    async fn event_sum_nin_ja_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([3, 7]);
        let pc = fx.pc;
        let (px, py) = (fx.t.w.actor(pc).expect("pc").x, fx.t.w.actor(pc).expect("pc").y);
        proc_only(&mut fx, 2251, pc, pc, 1);
        assert_eq!(fx.rng_args(), [(1, 10), (1, 10)]);
        assert_eq!(fx.trace(), [Tr::Task { name: "Shadow".into(), due: 10000 }]);
        let sh = slaves(&fx);
        assert_eq!(sh.len(), 1);
        let a = fx.t.w.actor(sh[0]).expect("shadow");
        assert_eq!((a.x, a.y), (px + 3, py + 7));
        assert!(matches!(a, Actor::Shadow(s) if s.base.owner_pc == Some(pc)));
        fx.script([1, 1]);
        proc_only(&mut fx, 2251, pc, pc, 1);
        fx.rng_args();
        let sh2 = slaves(&fx);
        assert_eq!(sh2.len(), 1);
        assert!(fx.t.w.resolve(sh[0]).is_none(), "the old decoy is gone");
        fx.t.advance(10_001).await;
        assert!(slaves(&fx).is_empty());
        assert!(fx.t.w.resolve(sh2[0]).is_none());
    }

    /// lv 3: no draw; HP/MaxHP x1.5 of the caster; the third cast removes the first decoy (count >= 2).
    #[test]
    fn event_sum_nin_ja_lv3_cap() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        {
            let a = fx.t.w.actor_mut(pc).expect("pc");
            (a.max_hp, a.hp) = (100, 80);
        }
        proc_only(&mut fx, 2251, pc, pc, 3);
        proc_only(&mut fx, 2251, pc, pc, 3);
        let first = slaves(&fx)[0];
        let a = fx.t.w.actor(first).expect("shadow");
        assert_eq!((a.max_hp, a.hp), (150, 120));
        proc_only(&mut fx, 2251, pc, pc, 3);
        assert_eq!(slaves(&fx).len(), 2);
        assert!(fx.t.w.resolve(first).is_none());
        assert!(fx.rng_args().is_empty());
    }

    /// Level 0 (slave count >= -1): no u8 underflow; it takes the lv 2+ summon branch.
    #[test]
    fn event_sum_nin_ja_lv0_no_panic() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        proc_only(&mut fx, 2251, pc, pc, 0);
        proc_only(&mut fx, 2251, pc, pc, 0);
        assert_eq!(slaves(&fx).len(), 1);
        assert!(fx.rng_args().is_empty());
    }

    /// A non-PC caster: nothing happens.
    #[test]
    fn event_sum_nin_ja_mob_caster() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (mob, pc) = (fx.mob, fx.pc);
        proc_only(&mut fx, 2251, mob, pc, 1);
        assert!(fx.trace().is_empty());
    }
}
