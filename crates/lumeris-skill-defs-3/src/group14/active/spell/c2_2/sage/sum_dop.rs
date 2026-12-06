//! Summon Doppelganger: a shadow of the caster at the cast cell that fights with the caster's spells.
//! Registered ids: 3314.

use std::any::Any;
use std::sync::Arc;

use lumeris_db::actor::{Actor, ActorShadow};
use lumeris_db::mob::AiMode;
use lumeris_map_core::combat::additions::{
    self, AdditionCore, BaseKind, Behavior, Buff, Class, clear_task_addition,
};
use lumeris_map_core::combat::numcast::{cast_i16_f32, cast_u32_f32};
use lumeris_map_core::hooks::SpawnAi;
use lumeris_map_core::world::HandlerKind;
use lumeris_map_core::world::actors::{
    current_key, delete_actor, drop_actor, insert_actor, register_actor,
};
use lumeris_map_core::world::visibility::{on_actor_visibility_change, send_visible_actors_to_actor};
use lumeris_skill::kit::area;
use lumeris_skill::mob_ai::events;
use lumeris_skill::kit::common::lv_index;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the holder buff "SumDop" (300000 ms) on the caster, holding the cast cell. No random draws (the shadow's
/// AI draws its own).
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Some(cell) = area::ground(w, s, arg) else {
        return;
    };
    let mut b = Buff::new(
        AdditionCore::new("SumDop", BaseKind::Buff, arg.skill.clone(), 300000, 300000),
        Class::DefaultBuff,
    );
    b.beh.push(Box::new(Dop { cell, shadow: None }));
    additions::apply(w, s, b);
}

/// Holder state of "SumDop": the cast cell and the shadow.
struct Dop {
    cell: (i16, i16),
    shadow: Option<ActorKey>,
}

/// The shadow's `event_attacking` skills and weights per level (other levels: none).
fn attacks(lv: usize) -> Vec<(u32, i32)> {
    match lv {
        1 => vec![(3281, 100)],
        2 => vec![(3281, 50), (3127, 50)],
        3 => vec![(3281, 30), (3127, 30), (3291, 40)],
        _ => Vec::new(),
    }
}

impl Behavior for Dop {
    /// Creates a shadow of the PC at the cell, marked `another`: max HP = HP = the PC's max HP * (0.1 + 0.2 * lv)
    /// (truncated to u32), matk bonus + the PC's matk * 1.5 (truncated to i16), the PC's speed, range 1.5, id and
    /// pict 26330000, AI mode 1 with the per-level `attacks` (skill rate 100), master = PC; then registers it on the
    /// map, shows it and starts its AI.
    // A non-PC holder gets no shadow.
    fn start(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        let level = lv_index(c);
        let Ok(pc) = w.pc(a) else { return };
        let mut sh = ActorShadow::new(pc);
        let (max_hp, speed, max_matk, min_matk) = (
            pc.max_hp,
            pc.speed(),
            pc.status.max_matk,
            pc.status.min_matk,
        );
        let m = &mut sh.base.base;
        m.name.clone_from(&pc.name);
        m.map_id = pc.map_id;
        (m.x, m.y) = self.cell;
        m.max_hp = cast_u32_f32(max_hp as f32 * (0.1f32 + 0.2f32 * level as f32));
        m.hp = m.max_hp;
        m.set_speed(speed);
        m.pict_id = 26330000;
        m.another = true;
        sh.base.owner_pc = Some(a);
        let d = sh.data_mut();
        d.range = 1.5;
        d.id = 26330000;
        let map_id = sh.base.base.map_id;
        let key = insert_actor(w, Actor::Shadow(Box::new(sh)), HandlerKind::Pet);
        if let Ok(x) = w.actor_mut(key) {
            let st = &mut x.status;
            st.max_matk_skill = st
                .max_matk_skill
                .wrapping_add(cast_i16_f32(f32::from(max_matk) * 1.5f32));
            st.min_matk_skill = st
                .min_matk_skill
                .wrapping_add(cast_i16_f32(f32::from(min_matk) * 1.5f32));
        }
        let mode = AiMode {
            ai: 1,
            event_attacking: attacks(level),
            event_attacking_skill_rate: 100,
            ..AiMode::default()
        };
        events::init_spawned(
            w,
            key,
            SpawnAi {
                master: Some(a),
                mode_override: Some(Arc::new(mode)),
                ..SpawnAi::default()
            },
        );
        if !register_actor(w, key, map_id) {
            drop_actor(w, key);
            return;
        }
        let Some(key) = current_key(w, key) else {
            return;
        };
        if let Ok(x) = w.actor_mut(key) {
            x.invisible = false;
        }
        on_actor_visibility_change(w, key);
        send_visible_actors_to_actor(w, key);
        events::start(w, key);
        self.shadow = Some(key);
    }

    /// Pauses the shadow's AI, clears its task additions and removes it from the map.
    fn end(&mut self, w: &mut World, _a: ActorKey, _c: &mut AdditionCore) {
        let Some(k) = self.shadow.take() else { return };
        events::pause(w, k);
        clear_task_addition(w, k);
        delete_actor(w, k);
        drop_actor(w, k);
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use lumeris_db::actor::Actor;

    use super::super::super::enchanter::soul_of_fire::t::*;

    fn shadows(fx: &SkillFixture) -> Vec<ActorKey> {
        fx.t.w
            .actors
            .values()
            .filter(|a| matches!(a.actor, Actor::Shadow(_)))
            .map(|a| a.rt.key)
            .collect()
    }

    /// lv 2 at the PC's cell (PC max HP 1000): a shadow with max HP 1000 * 0.5 = 500 for 300 s, then removed.
    #[tokio::test(start_paused = true)]
    async fn sum_dop_lv2_trace() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        if let Ok(p) = fx.t.w.actor_mut(pc) {
            p.max_hp = 1000;
        }
        let mut a = arg(&fx, 3314, 2, pc, pc);
        (a.x, a.y) = PC_CELL;
        assert_eq!(cast_arg(&mut fx, 3314, 2, pc, pc, a), 0);
        assert_eq!(fx.trace(), [apply("SumDop", pc, 300_000)]);
        let [sh] = shadows(&fx)[..] else {
            panic!("one shadow")
        };
        let s = fx.t.w.actor(sh).map(|a| (a.max_hp, a.hp, a.x, a.y));
        assert_eq!(s, Ok((500, 500, PC_POS.0, PC_POS.1)));
        fx.t.advance(300_001).await;
        assert!(shadows(&fx).is_empty());
    }
}
