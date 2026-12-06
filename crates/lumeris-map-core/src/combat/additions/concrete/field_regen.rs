//! The field regen addition: one resource per instance, ticking every 5 s.

use lumeris_db::buff::BuffFlag;
use lumeris_db::ids::ActorKey;

use super::{any_impl, hpu, new_buff, test_flag};
use crate::combat::additions::{AdditionCore, Behavior, Buff, Class};
use crate::combat::numcast::cast_u32_f32;
use crate::world::World;

/// Field regen resource ids: MP and SP; anything else is HP.
pub const FIELD_REGEN_MP: i32 = 1;
pub const FIELD_REGEN_SP: i32 = 2;

/// A field regen: name `FieldRegen_MP`/`_SP`/`_HP`, period 5000, no skill.
pub fn field_regen(lifetime: i32, resource: i32) -> Buff {
    let name = match resource {
        FIELD_REGEN_MP => "FieldRegen_MP",
        FIELD_REGEN_SP => "FieldRegen_SP",
        _ => "FieldRegen_HP",
    };
    let mut b = new_buff(name, None, lifetime, 5000, Class::FieldRegen);
    b.beh.push(Box::new(FieldRegenBeh { resource }));
    b
}

#[derive(Debug, Clone, Copy)]
pub struct FieldRegenBeh {
    pub resource: i32,
}

/// `cur += 10% of max` (truncated to u32, wrapping add), clamped to `max`.
fn regen(cur: &mut u32, max: u32) {
    *cur = cur.wrapping_add(cast_u32_f32(0.1f32 * max as f32));
    if *cur > max {
        *cur = max;
    }
}

impl Behavior for FieldRegenBeh {
    /// One tick: nothing under `BuffFlag::NoRegen`, else regen the resource and send hpmpsp-update.
    fn update(&mut self, w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
        if test_flag(w, a, BuffFlag::NoRegen) {
            return;
        }
        let Ok(x) = w.actor_mut(a) else { return };
        let x: &mut lumeris_db::actor::ActorCommon = x;
        match self.resource {
            FIELD_REGEN_MP => regen(&mut x.mp, x.max_mp),
            FIELD_REGEN_SP => regen(&mut x.sp, x.max_sp),
            _ => regen(&mut x.hp, x.max_hp),
        }
        hpu(w, a);
    }
    any_impl!();
}
