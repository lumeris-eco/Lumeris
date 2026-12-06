//! Partner skill 15179: I'm so angry, doubles the caster's ATK for 6 s.
//! Registered ids: 15179.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::cast_i16;
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

use super::partner_support_skills::common::bc;

const KEYS: [&str; 6] = [
    "ImSoAngry_min_atk1",
    "ImSoAngry_min_atk2",
    "ImSoAngry_min_atk3",
    "ImSoAngry_max_atk1",
    "ImSoAngry_max_atk2",
    "ImSoAngry_max_atk3",
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `default_buff("ImSoAngry", 6000)` on s. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, s, default_buff(arg.skill.clone(), "ImSoAngry", 6000, 6000, beh));
}

/// The six `*_skill` slots in [`KEYS`] order.
fn slots(st: &mut lumeris_db::status::Status) -> [&mut i16; 6] {
    [
        &mut st.min_atk1_skill,
        &mut st.min_atk2_skill,
        &mut st.min_atk3_skill,
        &mut st.max_atk1_skill,
        &mut st.max_atk2_skill,
        &mut st.max_atk3_skill,
    ]
}

/// Buff start: each slot += the current total (stored on the addition).
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        let st = &x.status;
        let cur = [st.min_atk1, st.min_atk2, st.min_atk3, st.max_atk1, st.max_atk2, st.max_atk3].map(i32::from);
        for ((slot, k), v) in slots(&mut x.status).into_iter().zip(KEYS).zip(cur) {
            c.set_var(k, v);
            *slot = slot.wrapping_add(cast_i16(v));
        }
    }
    bc(w, a, false);
}

/// Buff end: each slot -= the stored amount.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        for (slot, k) in slots(&mut x.status).into_iter().zip(KEYS) {
            *slot = slot.wrapping_sub(cast_i16(c.var(k)));
        }
    }
    bc(w, a, false);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group04::partner::partner_support_skills::common::fcast;

    /// Start adds the current ATK, end takes the stored amount back.
    #[test]
    fn im_so_angry_trace() {
        let mut fx = SkillFixture::new();
        let pa = fx.partner;
        fx.t.step(|w| (w.actor_mut(pa).unwrap().status.min_atk2, w.actor_mut(pa).unwrap().status.max_atk3) = (40, 90));
        fx.script([]);
        fcast!(fx, 15179, partner, mob, 1);
        assert_eq!(fx.trace(), [Tr::Apply { name: "ImSoAngry".into(), target: pa, life: 6000 }]);
        let st = |fx: &SkillFixture| fx.t.w.actor(pa).map(|a| (a.status.min_atk2_skill, a.status.max_atk3_skill));
        assert_eq!(st(&fx), Ok((40, 90)));
        fx.t.step(|w| additions::remove(w, pa, "ImSoAngry"));
        assert_eq!(st(&fx), Ok((0, 0)));
    }
}
