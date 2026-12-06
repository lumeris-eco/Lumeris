//! Shield Defence: lowers the damage the target takes for a while.
//! Registered ids: 25021.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::cast_i16_f32;
use lumeris_skill::kit::default_buff;
use lumeris_skill::kit::common::lv;
use lumeris_skill::prelude::*;

/// Always castable (0).
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `default_buff(d, "ShieldDefence", 30..50 s by level)`.
/// RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let life = match lv {
        1..=5 => 25000 + 5000 * i32::from(lv),
        _ => 0,
    };
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, d, default_buff(arg.skill.clone(), "ShieldDefence", life, life, beh));
}

/// `def = 0.2 + 0.05 * level` and the speed change `def as i16 * 200` (always 0).
fn def(c: &AdditionCore) -> (f32, i32) {
    let def = 0.2f32 + 0.05f32 * f32::from(lv(c));
    (def, i32::from(cast_i16_f32(def)) * 200)
}

/// `damage_atk1/2/3_discount += def`, `speed_skill -= def as i16 * 200` (0). No flag, no BUFF_CHANGE.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let (def, speed) = def(c);
    if let Ok(x) = w.actor_mut(a) {
        let st = &mut x.status;
        st.damage_atk1_discount += def;
        st.damage_atk2_discount += def;
        st.damage_atk3_discount += def;
        st.speed_skill = st.speed_skill.wrapping_sub(speed);
    }
}

/// Undoes exactly what `start` added: the same `def` off each discount and the same speed change back.
// both handlers derive the values from `def`, so the holder never keeps a leftover discount or speed change
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let (def, speed) = def(c);
    if let Ok(x) = w.actor_mut(a) {
        let st = &mut x.status;
        st.damage_atk1_discount -= def;
        st.damage_atk2_discount -= def;
        st.damage_atk3_discount -= def;
        st.speed_skill = st.speed_skill.wrapping_add(speed);
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::fl2_1::a_storm_sword::fx::*;
    use super::*;

    #[tokio::test(start_paused = true)]
    async fn shield_defence_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        let before = st(&fx, mob);
        assert_eq!(cast(&mut fx, 25021, pc, mob, 1).0, 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "ShieldDefence".into(), target: mob, life: 30000 }]);
        assert!(fx.rng_args().is_empty());
        let s = st(&fx, mob);
        assert!((s.damage_atk2_discount - 0.25).abs() < 1e-6);
        assert_eq!(s.speed_skill, before.speed_skill);
        fx.t.advance(30_001).await;
        fx.check_clean("25021");
    }

    /// After expiry the discount and speed are back to their start values.
    #[tokio::test(start_paused = true)]
    async fn shield_defence_edge_end_restores() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        let before = st(&fx, mob);
        cast(&mut fx, 25021, pc, mob, 5);
        fx.t.advance(50_001).await;
        let s = st(&fx, mob);
        assert!(s.damage_atk1_discount.abs() < 1e-6, "{}", s.damage_atk1_discount);
        assert_eq!(s.speed_skill, before.speed_skill);
    }
}
