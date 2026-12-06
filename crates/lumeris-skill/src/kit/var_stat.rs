//! The variable-stat `DefaultBuff` pattern: the start handler stores each value in variable `key` and adds the value
//! (truncated to i16) to a `Status` field, in list order; the end handler subtracts the stored value (truncated to
//! i16) in the same order. `calc_status` + `send_player_info` and the timer belong to the `DefaultBuff` framework;
//! flags and packets stay in the skill file. RNG: none.

use lumeris_db::ids::ActorKey;
use lumeris_db::status::Status;
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_map_core::combat::numcast::cast_i16;
use lumeris_map_core::world::World;

/// An i16 field of `Status` (`|s| &mut s.max_atk1_skill`). The few i32 fields are written out by the skill.
pub type Field = fn(&mut Status) -> &mut i16;

/// Start handler body: `var[key] = v; status.f += v as i16` for each entry.
pub fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore, list: &[(&str, Field, i32)]) {
    let Ok(actor) = w.actor_mut(a) else { return };
    for &(key, f, v) in list {
        c.set_var(key, v);
        let x = f(&mut actor.status);
        *x = x.wrapping_add(cast_i16(v));
    }
}

/// End handler body: `status.f -= var[key] as i16` for each entry.
pub fn end(w: &mut World, a: ActorKey, c: &AdditionCore, list: &[(&str, Field)]) {
    let Ok(actor) = w.actor_mut(a) else { return };
    for &(key, f) in list {
        let x = f(&mut actor.status);
        *x = x.wrapping_sub(cast_i16(c.var(key)));
    }
}

/// `status.f += v as i16`.
pub fn add(w: &mut World, a: ActorKey, f: Field, v: i32) {
    add_i16(w, a, &[f], v);
}

/// `status.f += v as i16` for each field.
pub fn add_i16(w: &mut World, a: ActorKey, fields: &[Field], v: i32) {
    if let Ok(x) = w.actor_mut(a) {
        for f in fields {
            let p = f(&mut x.status);
            *p = p.wrapping_add(cast_i16(v));
        }
    }
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions::{self, FnBehavior};
    use lumeris_map_core::testkit::{FIXTURE_MAP, TestWorld};

    use super::*;
    use crate::kit::default_buff;

    // Synthetic AtkUpOne-like buff: max_atk1 +10, min_atk1 +23 and a value that wraps the short.
    fn on(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        start(
            w,
            a,
            c,
            &[("K_max", |s| &mut s.max_atk1_skill, 10), ("K_min", |s| &mut s.min_atk1_skill, 23), ("K_wrap", |s| &mut s.def_skill, 70_000)],
        );
    }
    fn off(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        end(w, a, c, &[("K_max", |s| &mut s.max_atk1_skill), ("K_min", |s| &mut s.min_atk1_skill), ("K_wrap", |s| &mut s.def_skill)]);
    }

    /// The three fields the buff touches; the base buff's `calc_status` rewrites the rest of the PC's status.
    fn touched(w: &World, a: ActorKey) -> Option<(i16, i16, i16)> {
        w.actor(a).ok().map(|a| (a.status.max_atk1_skill, a.status.min_atk1_skill, a.status.def_skill))
    }

    #[test]
    fn var_stat_applies_and_reverts_in_list_order() {
        let mut t = TestWorld::new();
        t.w.rng_test = lumeris_map_core::world::rng::RngTest::strict([]);
        let (_, pc) = t.add_pc(FIXTURE_MAP, 10050, 10050);
        let before = touched(&t.w, pc);
        let buff = default_buff(None, "AtkUpOne", 70000, 70000, FnBehavior { start: Some(on), end: Some(off), ..Default::default() });
        additions::apply(&mut t.w, pc, buff);
        let st = t.w.actor(pc).map(|a| a.status.clone()).ok();
        let st = st.as_ref();
        assert_eq!(st.map(|s| (s.max_atk1_skill, s.min_atk1_skill)), Some((10, 23)));
        // 70000 as i16 = 4464
        assert_eq!(st.map(|s| s.def_skill), Some(4464));
        additions::remove(&mut t.w, pc, "AtkUpOne");
        assert_eq!(touched(&t.w, pc), before);
        assert!(t.w.rng_test.log.is_empty(), "VarStat draws nothing");
    }
}
