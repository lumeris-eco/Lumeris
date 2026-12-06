//! The MP recovery addition, plain or in the marionette form. It has no start/end handlers (no packet).

use lumeris_db::actor::ActorPc;
use lumeris_db::buff::BuffFlag;
use lumeris_db::ids::ActorKey;
use lumeris_db::skill::Skill;

use super::hp_recovery::marionette;
use super::{any_impl, end_self, hpu, low32, new_buff, test_flag};
use crate::combat::additions::{AdditionCore, Behavior, Buff, Class};
use crate::world::World;

/// An MP recovery ticking every `period` ms: name `Marionette_MPRecovery` for the marionette form.
pub fn mp_recovery(skill: Option<Skill>, lifetime: i32, period: i32, is_marionette: bool) -> Buff {
    let name = if is_marionette { "Marionette_MPRecovery" } else { "MPRecovery" };
    let mut b = new_buff(name, skill, lifetime, period, Class::MpRecovery);
    b.beh.push(Box::new(MpRecoveryBeh { is_marionette }));
    b
}

#[derive(Debug, Clone, Copy)]
pub struct MpRecoveryBeh {
    pub is_marionette: bool,
}

/// `max_mp * (100 + (mag + mag_item + mag_mario + mag_rev) / 3) / 2000`, in i64.
fn base(p: &ActorPc) -> i64 {
    let s = &p.status;
    let sum = i32::from(p.mag) + i32::from(s.mag_item) + i32::from(s.mag_mario) + i32::from(s.mag_rev);
    i64::from(p.base.max_mp).wrapping_mul(i64::from(100 + sum / 3)) / 2000
}

fn no_end(_w: &mut World, _a: ActorKey, _c: &mut AdditionCore) {}

impl Behavior for MpRecoveryBeh {
    /// One tick: adds the formula (plus `mp_recover_skill` in the plain form), clamped to max MP.
    fn update(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        if test_flag(w, a, BuffFlag::NoRegen) {
            return;
        }
        // A non-PC (partner skill 6766) skips the tick; the addition still ends at its lifetime.
        let Some(has_mario) = marionette(w, a) else {
            return;
        };
        if self.is_marionette && !has_mario {
            // intentional: the tick ends the addition and still heals once.
            end_self(w, a, c, no_end);
        }
        let Ok(p) = w.pc_mut(a) else { return };
        let add =
            if self.is_marionette { low32(base(p)) } else { low32(base(p) + i64::from(p.status.mp_recover_skill)) };
        p.base.mp = p.base.mp.wrapping_add(add);
        if p.base.mp > p.base.max_mp {
            p.base.mp = p.base.max_mp;
        }
        hpu(w, a);
    }
    any_impl!();
}
