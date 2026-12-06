//! The berserk addition: raises min/max attack by their base values and removes the added defence.

use lumeris_db::buff::BuffFlag;
use lumeris_db::ids::ActorKey;
use lumeris_db::skill::Skill;
use lumeris_db::status::Status;

use super::{bc, new_buff, set_flag};
use crate::combat::additions::{AdditionCore, Buff, Class, FnBehavior};
use crate::combat::numcast::cast_i16;
use crate::world::World;

/// A berserk addition of `lifetime` ms.
pub fn berserk(skill: Option<Skill>, lifetime: i32) -> Buff {
    let mut b = new_buff("Berserk", skill, lifetime, lifetime, Class::Berserk);
    b.beh.push(Box::new(FnBehavior { start: Some(start), end: Some(end), ..Default::default() }));
    b
}

type Field = fn(&mut Status) -> &mut i16;
type Value = fn(&Status) -> i32;

/// The seven `*_skill` fields, in apply order, with the value they gain.
const FIELDS: [(&str, Field, Value); 7] = [
    ("Berserk_max_atk1", |s| &mut s.max_atk1_skill, |s| i32::from(s.max_atk_bs)),
    ("Berserk_max_atk2", |s| &mut s.max_atk2_skill, |s| i32::from(s.max_atk_bs)),
    ("Berserk_max_atk3", |s| &mut s.max_atk3_skill, |s| i32::from(s.max_atk_bs)),
    ("Berserk_min_atk1", |s| &mut s.min_atk1_skill, |s| i32::from(s.min_atk_bs)),
    ("Berserk_min_atk2", |s| &mut s.min_atk2_skill, |s| i32::from(s.min_atk_bs)),
    ("Berserk_min_atk3", |s| &mut s.min_atk3_skill, |s| i32::from(s.min_atk_bs)),
    ("Berserk_def_add", |s| &mut s.def_add_skill, |s| -i32::from(s.def_add)),
];

/// Adds each gain (stored in a var, wrapping as i16), sets `BuffFlag::Berserker`, BUFF_CHANGE.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let Ok(x) = w.actor_mut(a) else { return };
    for (key, field, value) in FIELDS {
        let v = value(&x.status);
        c.set_var(key, v);
        let f = field(&mut x.status);
        *f = f.wrapping_add(cast_i16(v));
    }
    set_flag(w, a, BuffFlag::Berserker, true);
    bc(w, a);
}

/// Takes the stored gains back off, clears `BuffFlag::Berserker`, BUFF_CHANGE.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        for (key, field, _) in FIELDS {
            let f = field(&mut x.status);
            *f = f.wrapping_sub(cast_i16(c.var(key)));
        }
    }
    set_flag(w, a, BuffFlag::Berserker, false);
    bc(w, a);
}
