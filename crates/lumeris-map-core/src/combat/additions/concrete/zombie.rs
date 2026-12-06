//! The zombie addition. It is only created when a Rebone mob revives.

use lumeris_db::buff::BuffFlag;
use lumeris_db::ids::ActorKey;

use super::{FlagBeh, alive, bc, hpu, new_buff, remove_self};
use crate::combat::additions::{AdditionCore, Behavior, Buff, Class};
use crate::world::World;

/// A zombie: `i32::MAX` lifetime, period 10000 (a timer, ending after ≈ 24.85 days); no skill.
pub fn zombie() -> Buff {
    let mut b = new_buff("Zombie", None, i32::MAX, 10000, Class::Zombie);
    b.beh.push(Box::new(ZombieBeh));
    b
}

#[derive(Debug, Clone, Copy)]
struct ZombieBeh;

const FLAG: FlagBeh = FlagBeh { flag: BuffFlag::Zombie, cancel_cast: false };

fn end_handler(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    { FLAG }.end(w, a, c);
}

impl Behavior for ZombieBeh {
    /// Sets `BuffFlag::Zombie`, BUFF_CHANGE.
    fn start(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        { FLAG }.start(w, a, c);
    }
    /// Clears `BuffFlag::Zombie`, BUFF_CHANGE.
    fn end(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        end_handler(w, a, c);
    }
    /// One tick while alive: `max(max_hp / 50, 1)` damage; the killing tick sets `BuffFlag::Dead`, sends
    /// BUFF_CHANGE, calls `on_die`, removes "Zombie" (its end runs inline) and then sends hpmpsp-update.
    fn update(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        if !alive(w, a) {
            return;
        }
        let Ok(x) = w.actor_mut(a) else { return };
        // a u32 max HP / 50 always fits an i32
        let amount = (x.max_hp / 50).max(1);
        if x.hp > amount {
            x.hp -= amount;
        } else {
            x.hp = 0;
            x.buff.set(BuffFlag::Dead, true);
            bc(w, a);
            // intentional: the mob death handler returns at once because `BuffFlag::Dead` is already set, so the mob
            // stays at HP 0 on the map (no exp, drops, delete or respawn).
            crate::events::on_die(w, a);
            remove_self(w, a, c, end_handler);
        }
        hpu(w, a);
    }
    super::any_impl!();
}
