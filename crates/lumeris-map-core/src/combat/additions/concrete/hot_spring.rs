//! The hot spring status: HP regen at the in-town rate every 5 s. Sources: see the item source notes.

use lumeris_db::buff::BuffFlag;
use lumeris_db::ids::ActorKey;

use super::{any_impl, bc, hpu, new_buff, set_flag, test_flag};
use crate::combat::additions::{AdditionCore, Behavior, Buff, Class};
use crate::world::World;

pub const HOT_SPRING: &str = "HotSpring";

/// A hot spring status of `lifetime` ms. It is an in-memory addition, so it stays on a map change and is gone after
/// death (the death reaction clears additions) or logout. Its own name keeps it apart from the town regen task and
/// the HP recovery buffs, so they all stack.
pub fn hot_spring(lifetime: i32) -> Buff {
    let mut b = new_buff(HOT_SPRING, None, lifetime, 5000, Class::Custom(HOT_SPRING));
    b.beh.push(Box::new(HotSpringBeh));
    b
}

#[derive(Debug, Clone, Copy)]
pub struct HotSpringBeh;

impl Behavior for HotSpringBeh {
    fn start(&mut self, w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
        set_flag(w, a, BuffFlag::EffectOfHotSpring, true);
        bc(w, a);
    }
    fn end(&mut self, w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
        set_flag(w, a, BuffFlag::EffectOfHotSpring, false);
        bc(w, a);
    }
    /// One tick: nothing under `BuffFlag::NoRegen` or at full HP, else the town HP amount, clamped to max HP.
    fn update(&mut self, w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
        if test_flag(w, a, BuffFlag::NoRegen) {
            return;
        }
        let Ok(pc) = w.pc_mut(a) else { return };
        if pc.hp >= pc.max_hp {
            return;
        }
        let add = u32::try_from(crate::pc::tasks::town_hp_regen(pc)).unwrap_or(u32::MAX);
        pc.hp = pc.hp.saturating_add(add).min(pc.max_hp);
        hpu(w, a);
    }
    any_impl!();
}
