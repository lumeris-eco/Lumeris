//! The poison debuff: halves attack and magic attack from their bases and drains HP every 2 s.

use lumeris_db::buff::BuffFlag;
use lumeris_db::global::AbnormalStatus;
use lumeris_db::ids::ActorKey;
use lumeris_db::skill::Skill;
use lumeris_db::status::Status;

use super::{alive, bc_to, boss_immunity, hpmpsp_self, new_buff, resisted, set_flag};
use crate::combat::additions::{AdditionCore, Buff, Class, FnBehavior};
use crate::combat::numcast::cast_i16;
use crate::world::World;

/// A poison debuff: resisted by `AbnormalStatus::Poison`, period 2000, boss immunity `BOSSPoisonImmune` (60 s).
pub fn poison(w: &mut World, skill: Option<Skill>, a: ActorKey, lifetime: i32) -> Buff {
    let l = resisted(w, a, AbnormalStatus::Poison, lifetime);
    let enabled = boss_immunity(w, &skill, a, "BOSSPoisonImmune", 60000);
    let mut b = new_buff("Poison", skill, l, 2000, Class::Poison);
    b.core.enabled = enabled;
    b.beh.push(Box::new(FnBehavior { start: Some(start), end: Some(end), update: Some(update), ..Default::default() }));
    b
}

type Field = fn(&mut Status) -> &mut i16;
type Base = fn(&Status) -> u16;

/// The eight `*_skill` fields, in apply order, each with the `*_bs` base whose half it loses.
const FIELDS: [(&str, Field, Base); 8] = [
    ("Poison_max_atk1", |s| &mut s.max_atk1_skill, |s| s.max_atk_bs),
    ("Poison_max_atk2", |s| &mut s.max_atk2_skill, |s| s.max_atk_bs),
    ("Poison_max_atk3", |s| &mut s.max_atk3_skill, |s| s.max_atk_bs),
    ("Poison_min_atk1", |s| &mut s.min_atk1_skill, |s| s.min_atk_bs),
    ("Poison_min_atk2", |s| &mut s.min_atk2_skill, |s| s.min_atk_bs),
    ("Poison_min_atk3", |s| &mut s.min_atk3_skill, |s| s.min_atk_bs),
    ("Poison_min_matk", |s| &mut s.min_matk_skill, |s| s.min_matk_bs),
    ("Poison_max_matk", |s| &mut s.max_matk_skill, |s| s.max_matk_bs),
];

fn is_pc(w: &World, a: ActorKey) -> bool {
    w.pc(a).is_ok()
}

/// Each `*_skill -= bs / 2` (as i16, kept in a var), sets `BuffFlag::Poison`, BUFF_CHANGE to itself only if a PC.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let Ok(x) = w.actor_mut(a) else { return };
    for (key, field, bs) in FIELDS {
        let v = i32::from(bs(&x.status) / 2);
        c.set_var(key, v);
        let f = field(&mut x.status);
        *f = f.wrapping_sub(cast_i16(v));
    }
    set_flag(w, a, BuffFlag::Poison, true);
    let pc = is_pc(w, a);
    bc_to(w, a, pc);
}

/// Gives the stored amounts back, clears `BuffFlag::Poison`, BUFF_CHANGE to itself only if a PC.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        for (key, field, _) in FIELDS {
            let f = field(&mut x.status);
            *f = f.wrapping_add(cast_i16(c.var(key)));
        }
    }
    set_flag(w, a, BuffFlag::Poison, false);
    let pc = is_pc(w, a);
    bc_to(w, a, pc);
}

/// One tick while alive: `(max_hp / 100) * 5` (at least 1) damage, never below HP 1, then its own HPMPSP update.
fn update(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if !alive(w, a) {
        return;
    }
    let Ok(x) = w.actor_mut(a) else { return };
    let amount = (x.max_hp / 100).wrapping_mul(5).max(1);
    x.hp = if x.hp > amount { x.hp - amount } else { 1 };
    hpmpsp_self(w, a);
}
