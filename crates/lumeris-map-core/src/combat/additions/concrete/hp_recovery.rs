//! The HP recovery addition, plain or in the marionette form.

use lumeris_db::buff::BuffFlag;
use lumeris_db::ids::ActorKey;
use lumeris_db::skill::Skill;

use super::{any_impl, bc, end_self, hpu, low32, new_buff, test_flag};
use crate::combat::additions::{AdditionCore, Behavior, Buff, Class};
use crate::combat::numcast::cast_u32_f32;
use crate::world::World;

/// An HP recovery ticking every `period` ms: name `Marionette_HPRecovery` for the marionette form.
pub fn hp_recovery(skill: Option<Skill>, lifetime: i32, period: i32, is_marionette: bool) -> Buff {
    let name = if is_marionette { "Marionette_HPRecovery" } else { "HPRecovery" };
    let mut b = new_buff(name, skill, lifetime, period, Class::HpRecovery);
    b.beh.push(Box::new(HpRecoveryBeh { is_marionette }));
    b
}

#[derive(Debug, Clone, Copy)]
pub struct HpRecoveryBeh {
    pub is_marionette: bool,
}

/// Whether the PC has a marionette; `None` for a non-PC.
pub(super) fn marionette(w: &World, a: ActorKey) -> Option<bool> {
    w.pc(a).ok().map(|p| p.marionette.is_some())
}

fn end_marionette(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    end_body(w, a, true);
}

/// BUFF_CHANGE; the marionette form takes 15 HP recovery off when the marionette is gone.
// intentional: +15 only when the marionette is present at start, -15 only when it is absent at end, so ending
// with the marionette still on keeps the +15.
fn end_body(w: &mut World, a: ActorKey, is_marionette: bool) {
    bc(w, a);
    if is_marionette
        && marionette(w, a) == Some(false)
        && let Ok(p) = w.pc_mut(a)
    {
        p.status.hp_recover_skill = p.status.hp_recover_skill.wrapping_sub(15);
    }
}

impl Behavior for HpRecoveryBeh {
    /// BUFF_CHANGE; the marionette form adds 15 HP recovery when the marionette is present.
    fn start(&mut self, w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
        bc(w, a);
        if self.is_marionette
            && marionette(w, a) == Some(true)
            && let Ok(p) = w.pc_mut(a)
        {
            p.status.hp_recover_skill = p.status.hp_recover_skill.wrapping_add(15);
        }
    }
    fn end(&mut self, w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
        end_body(w, a, self.is_marionette);
    }
    /// One tick: heals by the marionette formula or by `hp_recover_skill` percent of max HP, clamped to max HP.
    fn update(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        if test_flag(w, a, BuffFlag::NoRegen) {
            return;
        }
        let hpadd = if self.is_marionette {
            // a non-PC: the tick does nothing and sends nothing
            let Some(has_mario) = marionette(w, a) else {
                return;
            };
            if !has_mario {
                // intentional: the tick ends the addition and still heals once.
                end_self(w, a, c, end_marionette);
            }
            let Ok(p) = w.pc(a) else { return };
            let s = &p.status;
            let sum = i32::from(p.vit) + i32::from(s.vit_item) + i32::from(s.vit_mario) + i32::from(s.vit_rev);
            low32(i64::from(p.max_hp).wrapping_mul(i64::from(100 + sum / 3)) / 1500)
        } else {
            let Some(x) = w.resolve(a) else { return };
            cast_u32_f32(f32::from(x.actor.status.hp_recover_skill) / 100f32 * x.actor.max_hp as f32)
        };
        if let Ok(x) = w.actor_mut(a) {
            if !x.buff.test(BuffFlag::NoRegen) {
                x.hp = x.hp.wrapping_add(hpadd);
            }
            if x.hp > x.max_hp {
                x.hp = x.max_hp;
            }
        }
        hpu(w, a);
    }
    any_impl!();
}
