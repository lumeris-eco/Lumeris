//! L Hit Up: the Marksman aura, a timed ranged hit-rate buff.
//! Registered ids: 2049.

use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::skill_util::get_possessed_actor;
use lumeris_map_core::social::chat::send_system_text;
use lumeris_skill::kit::default_buff;
use lumeris_skill::kit::common::{hand, lv, rh2};
use lumeris_skill::kit::var_stat::add_i16;
use lumeris_skill::prelude::*;

use super::super::fl2_1::a_storm_sword::bc;

/// A non-PC passes; a PC's possession host needs a right-hand BOW, GUN or RIFLE, or (with any right-hand item) a
/// non-empty second right-hand slot (`rh2`).
fn possible(w: &World, s: ActorKey) -> bool {
    if w.pc(s).is_err() {
        return true;
    }
    let pc = get_possessed_actor(w, s);
    match hand(w, pc, EquipSlot::RightHand) {
        Some(t) => matches!(t, ItemType::BOW | ItemType::GUN | ItemType::RIFLE) || rh2(w, pc),
        None => false,
    }
}

/// -5 unless `possible`, else 0.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if possible(w, s) { 0 } else { -5 }
}

/// `default_buff(possession host, "MarkMannAura", 180 s)`; a non-PC caster buffs itself. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let real = get_possessed_actor(w, s);
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, real, default_buff(arg.skill.clone(), "MarkMannAura", 180_000, 180_000, beh));
}

fn message(w: &mut World, a: ActorKey, text: &str) {
    if w.pc(a).is_ok()
        && let Some(sid) = w.session_of(a)
    {
        send_system_text(w, sid, text);
    }
}

/// `hit_ranged_skill += 6 * level`, a system message, BUFF_CHANGE.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = 6 * i32::from(lv(c));
    c.set_var("MarkMannAura_LHit", v);
    add_i16(w, a, &[|s| &mut s.hit_ranged_skill], v);
    message(w, a, "Affected by Marksman aura effect");
    bc(w, a);
}

/// Reverts the stored bonus, sends the removal message and BUFF_CHANGE.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    add_i16(w, a, &[|s| &mut s.hit_ranged_skill], c.var("MarkMannAura_LHit").wrapping_neg());
    message(w, a, "Marksman aura effect removed");
    bc(w, a);
}

#[cfg(test)]
mod tests {
    use super::super::super::fl2_1::a_storm_sword::fx::*;
    use super::*;

    #[test]
    fn l_hit_up_try_cast_needs_a_ranged_weapon() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(try_(&mut fx, 2049, pc, pc, 1), -5);
        assert_eq!(try_(&mut fx, 2049, mob, mob, 1), 0);
    }

    #[tokio::test(start_paused = true)]
    async fn l_hit_up_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        fx.t.step(|w| {
            let mut a = SkillArg { skill: skill(2049, 2), ..Default::default() };
            proc(w, pc, pc, &mut a, 2);
        });
        assert_eq!(fx.trace(), [Tr::Apply { name: "MarkMannAura".into(), target: pc, life: 180_000 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(st(&fx, pc).hit_ranged_skill, 12);
        fx.t.advance(180_001).await;
        assert_eq!(st(&fx, pc).hit_ranged_skill, 0);
        fx.check_clean("2049");
    }

    /// A mob caster buffs itself.
    #[test]
    fn l_hit_up_edge_non_pc_caster() {
        let mut fx = SkillFixture::new();
        let mob = fx.mob;
        proc_only(&mut fx, 2049, mob, mob, 1);
        assert_eq!(fx.trace(), [Tr::Apply { name: "MarkMannAura".into(), target: mob, life: 180_000 }]);
    }
}
