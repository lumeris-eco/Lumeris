//! Wizard skill Decoy: a shadow copy of the caster at the cast cell.
//! Registered ids: 3005.

use std::sync::Arc;

use lumeris_db::actor::{Actor, ActorShadow};
use lumeris_db::mob::AiMode;
use lumeris_map_core::HResult;
use lumeris_map_core::hooks::SpawnAi;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_map_core::world::actors::{current_key, delete_actor, drop_actor, insert_actor, register_actor};
use lumeris_map_core::world::visibility::{on_actor_visibility_change, send_visible_actors_to_actor};
use lumeris_skill::kit::{Ticker, area};
use lumeris_skill::mob_ai::events;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// A PC with 3+ slaves first loses its oldest decoy; then a shadow with AI mode 0, named `skill_decoy + name`
/// (pict 19010032), appears at the ground cell with its "Shadow" task (`lv*10000` ms) and joins the caster's
/// slaves. RNG: none.
// the evicted slave is the oldest shadow that has a "Shadow" task; mob slaves and marks without that task are
// never evicted
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let Some((x, y)) = area::ground(w, s, arg) else { return };
    let Ok(pc) = w.pc(s) else { return };
    let slaves = pc.slaves.clone();
    let mut sh = ActorShadow::new(pc);
    sh.base.owner_pc = Some(s);
    let decoy = lumeris_map_core::l10n::strings().skill_decoy.unwrap_or("");
    sh.base.base.name = format!("{decoy}{}", pc.name);
    sh.base.base.map_id = pc.map_id;
    (sh.base.base.x, sh.base.base.y) = (x, y);
    sh.base.base.pict_id = 19010032;
    if slaves.len() >= 3
        && let Some(old) = slaves.iter().copied().find(|&k| is_decoy(w, k))
    {
        evict(w, s, old);
    }
    let map_id = sh.base.base.map_id;
    let key = insert_actor(w, Actor::Shadow(Box::new(sh)), HandlerKind::Pet);
    let mode_override = Some(Arc::new(AiMode { ai: 0, ..AiMode::default() }));
    events::init_spawned(w, key, SpawnAi { mode_override, ..SpawnAi::default() });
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

fn is_decoy(w: &World, k: ActorKey) -> bool {
    w.resolve(k).is_some_and(|a| matches!(a.actor, Actor::Shadow(_)) && a.rt.handler == HandlerKind::Pet && a.rt.tasks.contains_key("Shadow"))
}

/// Pause, delete, drop from the caster's slaves, stop the "Shadow" task.
fn evict(w: &mut World, castor: ActorKey, shadow: ActorKey) {
    events::pause(w, shadow);
    delete_actor(w, shadow);
    if let Ok(a) = w.actor_mut(castor)
        && let Some(i) = a.slaves.iter().position(|&x| x == shadow)
    {
        a.slaves.remove(i);
    }
    w.remove_task(shadow, "Shadow");
    drop_actor(w, shadow);
}

/// Task callback: removes the decoy when its lifetime ends.
fn expire(w: &mut World, st: &mut (ActorKey, ActorKey), me: TaskId) -> HResult {
    let (castor, shadow) = *st;
    w.deactivate_task(me);
    evict(w, castor, shadow);
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;

    use super::*;

    fn slaves(fx: &SkillFixture) -> Vec<ActorKey> {
        fx.t.w.actor(fx.pc).map(|a| a.slaves.clone()).unwrap_or_default()
    }

    fn decoy(fx: &mut SkillFixture) {
        let (pc, mob) = (fx.pc, fx.mob);
        let arg = arg_at_pc(fx, 3005);
        cast_with(fx, arg, 3005, pc, mob, 1);
    }

    /// lv 1: a decoy slave with the pict 19010032 for 10 s.
    #[tokio::test(start_paused = true)]
    async fn decoy_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        decoy(&mut fx);
        let s = slaves(&fx);
        assert_eq!(s.len(), 1);
        assert_eq!(fx.t.w.actor(s[0]).map(|a| a.pict_id), Ok(19010032));
        assert!(matches!(&fx.t.w.resolve(s[0]).expect("decoy").actor, Actor::Shadow(sh) if sh.base.owner_pc == Some(fx.pc)));
        assert_eq!(fx.trace(), [Tr::Task { name: "Shadow".into(), due: 10000 }]);
        fx.t.advance(10_001).await;
        assert!(slaves(&fx).is_empty());
        assert!(fx.t.w.resolve(s[0]).is_none());
    }

    /// With a mob as the oldest slave the oldest decoy goes instead; the mob stays.
    #[test]
    fn decoy_evicts_oldest_decoy_not_mob() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.slaves.push(mob);
        }
        decoy(&mut fx);
        decoy(&mut fx);
        let before = slaves(&fx);
        assert_eq!(before.len(), 3);
        decoy(&mut fx);
        let after = slaves(&fx);
        assert_eq!(after.len(), 3);
        assert_eq!(after[0], mob);
        assert!(!after.contains(&before[1]));
        assert!(fx.t.w.resolve(before[1]).is_none());
    }

    /// A mob caster: nothing.
    #[test]
    fn decoy_mob_caster() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 3005, mob, pc, 1);
        assert!(fx.trace().is_empty());
    }
}
