//! The SP recovery addition, plain or in the marionette form. It has no start/end handlers (no packet).

use lumeris_db::actor::ActorPc;
use lumeris_db::buff::BuffFlag;
use lumeris_db::ids::ActorKey;
use lumeris_db::skill::Skill;

use super::hp_recovery::marionette;
use super::{any_impl, end_self, hpu, low32, new_buff, test_flag};
use crate::combat::additions::{AdditionCore, Behavior, Buff, Class};
use crate::world::World;

/// An SP recovery ticking every `period` ms: name `Marionette_SPRecovery` for the marionette form.
pub fn sp_recovery(skill: Option<Skill>, lifetime: i32, period: i32, is_marionette: bool) -> Buff {
    let name = if is_marionette { "Marionette_SPRecovery" } else { "SPRecovery" };
    let mut b = new_buff(name, skill, lifetime, period, Class::SpRecovery);
    b.beh.push(Box::new(SpRecoveryBeh { is_marionette }));
    b
}

#[derive(Debug, Clone, Copy)]
pub struct SpRecoveryBeh {
    pub is_marionette: bool,
}

/// `max_sp * (100 + (int + vit + int_item + int_mario + int_rev + vit_rev + vit_mario + vit_item) / 6) / 2000`.
fn base(p: &ActorPc) -> i64 {
    let s = &p.status;
    let sum = i32::from(p.int)
        + i32::from(p.vit)
        + i32::from(s.int_item)
        + i32::from(s.int_mario)
        + i32::from(s.int_rev)
        + i32::from(s.vit_rev)
        + i32::from(s.vit_mario)
        + i32::from(s.vit_item);
    i64::from(p.base.max_sp).wrapping_mul(i64::from(100 + sum / 6)) / 2000
}

fn no_end(_w: &mut World, _a: ActorKey, _c: &mut AdditionCore) {}

impl Behavior for SpRecoveryBeh {
    /// One tick: adds the formula (plus `sp_recover_skill` in the plain form), clamped to max SP.
    fn update(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        if test_flag(w, a, BuffFlag::NoRegen) {
            return;
        }
        // A non-PC skips the tick; the addition still ends at its lifetime.
        let Some(has_mario) = marionette(w, a) else {
            return;
        };
        if self.is_marionette && !has_mario {
            // intentional: the tick ends the addition and still heals once.
            end_self(w, a, c, no_end);
        }
        let Ok(p) = w.pc_mut(a) else { return };
        let add =
            if self.is_marionette { low32(base(p)) } else { low32(base(p) + i64::from(p.status.sp_recover_skill)) };
        p.base.sp = p.base.sp.wrapping_add(add);
        if p.base.sp > p.base.max_sp {
            p.base.sp = p.base.max_sp;
        }
        hpu(w, a);
    }
    any_impl!();
}
