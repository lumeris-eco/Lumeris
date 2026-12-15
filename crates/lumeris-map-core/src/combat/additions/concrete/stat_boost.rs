//! The timed stat boost, applied through `boost::stat_boost`.

use lumeris_db::ids::ActorKey;
use lumeris_db::status::Status;

use super::{any_impl, new_buff};
use crate::combat::additions::{AdditionCore, Behavior, Buff, Class};
use crate::hooks::StatDeltas;
use crate::world::World;

/// A stat boost of `d` (str, vit, mag, int, dex, agi, hp, mp, sp); no skill.
pub fn stat_boost(lifetime: i32, d: StatDeltas) -> Buff {
    named_stat_boost("StatBoost", lifetime, d)
}

/// [`stat_boost`] under addition `name`.
pub fn named_stat_boost(name: &str, lifetime: i32, d: StatDeltas) -> Buff {
    let mut b = new_buff(name, None, lifetime, lifetime, Class::StatBoost);
    b.beh.push(Box::new(StatBoostBeh(d)));
    b
}

#[derive(Debug, Clone, Copy)]
pub struct StatBoostBeh(pub StatDeltas);

/// `*_skill += d` (or `-= d` when `sub`) for each stat in turn, wrapping as i16.
fn add(s: &mut Status, d: &StatDeltas, sub: bool) {
    let f = |v: &mut i16, x: i16| *v = if sub { v.wrapping_sub(x) } else { v.wrapping_add(x) };
    f(&mut s.str_skill, d.str);
    f(&mut s.vit_skill, d.vit);
    f(&mut s.mag_skill, d.mag);
    f(&mut s.int_skill, d.int);
    f(&mut s.dex_skill, d.dex);
    f(&mut s.agi_skill, d.agi);
    f(&mut s.hp_skill, d.hp);
    f(&mut s.mp_skill, d.mp);
    f(&mut s.sp_skill, d.sp);
}

impl Behavior for StatBoostBeh {
    /// Adds the deltas.
    fn start(&mut self, w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
        if let Ok(x) = w.actor_mut(a) {
            add(&mut x.status, &self.0, false);
        }
    }
    /// Takes the deltas back off.
    fn end(&mut self, w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
        if let Ok(x) = w.actor_mut(a) {
            add(&mut x.status, &self.0, true);
        }
    }
    any_impl!();
}
