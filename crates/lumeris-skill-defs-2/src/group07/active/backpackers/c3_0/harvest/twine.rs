//! Harvest skill Twine: vines that may bind the enemies around the caster and halve their attack.
//! Registered ids: 3370.

use lumeris_db::buff::BuffFlag;
use lumeris_db::status::Status;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior, life::end_self};
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_map_core::social::chat::send_system_text;
use lumeris_skill::kit::{area, default_buff};
use lumeris_skill::prelude::*;

use crate::group07::active::backpackers::c2_2::treasurehunter::warn::{add16, buff_change};

pub(crate) use lumeris_skill::kit::common::is_boss;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Per valid attack target within 400 of the caster (the caster included in the scan): `rnd(0,99) < 50` (boss `< 10`)
/// → buff "Twine" of `3000+3000*lv` ms, update period 2000 ms.
/// RNG: one `rnd(0, 99)` per valid target in region order.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let lifetime = 3000 + 3000 * i32::from(lv);
    arg.affected_actors.clear();
    for i in area::area(w, s, 400, true) {
        if !check_valid_attack_target(w, s, i) {
            continue;
        }
        let rate = if is_boss(w, i) { 10 } else { 50 };
        // one draw per valid target
        if w.rnd(0, 99) < rate {
            let beh = FnBehavior { start: Some(start), end: Some(end), update: Some(update), ..Default::default() };
            let mut b = default_buff(arg.skill.clone(), "Twine", lifetime, 2000, beh);
            b.core.s_actor = Some(s);
            additions::apply(w, i, b);
        }
    }
}

/// The eight stats of the Twine buff: variable key, base stat, `*_skill` field.
type Field = (&'static str, fn(&Status) -> u16, fn(&mut Status) -> &mut i16);
const FIELDS: [Field; 8] = [
    ("Twine_min_atk1", |s| s.min_atk1, |s| &mut s.min_atk1_skill),
    ("Twine_min_atk2", |s| s.min_atk2, |s| &mut s.min_atk2_skill),
    ("Twine_min_atk3", |s| s.min_atk3, |s| &mut s.min_atk3_skill),
    ("Twine_max_atk1", |s| s.max_atk1, |s| &mut s.max_atk1_skill),
    ("Twine_max_atk2", |s| s.max_atk2, |s| &mut s.max_atk2_skill),
    ("Twine_max_atk3", |s| s.max_atk3, |s| &mut s.max_atk3_skill),
    ("Twine_min_matk", |s| s.min_matk, |s| &mut s.min_matk_skill),
    ("Twine_max_matk", |s| s.max_matk, |s| &mut s.max_matk_skill),
];

/// Sends `text` as a system message to the caster when it is a PC.
fn tell_caster(w: &mut World, c: &AdditionCore, text: &str) {
    if let Some(sid) = c.s_actor.filter(|&s| w.pc(s).is_ok()).and_then(|s| w.session_of(s)) {
        send_system_text(w, sid, text);
    }
}

/// Sends "Initialize" to a PC caster; lowers each stat by `stat * 0.5` (truncated) and remembers the amount.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    // intentional (client-visible): the caster gets the debug system messages "Initialize" and "Update"
    tell_caster(w, c, "Initialize");
    for (key, stat, field) in FIELDS {
        let Some(base) = w.resolve(a).map(|x| stat(&x.actor.status)) else { return };
        let down = cast_i32_f32(f32::from(base) * 0.5);
        c.set_var(key, down);
        add16(w, a, field, -down);
    }
    buff_change(w, a);
}

/// Gives back the remembered stat reductions.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    for (key, _, field) in FIELDS {
        add16(w, a, field, c.var(key));
    }
    buff_change(w, a);
}

/// Sends "Update" to a PC caster; a dead target ends the buff.
// intentional: the periodic tick drains no HP; it only checks whether the target is still alive
fn update(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    tell_caster(w, c, "Update");
    let alive = w.resolve(a).is_some_and(|x| x.actor.hp > 0 && !x.actor.buff.test(BuffFlag::Dead));
    if !alive {
        end_self(w, a, c, end);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::run;

    /// lv 1: the mob passes the 50 roll (49): Twine 6 s, period 2 s; "Initialize" goes to the caster; ATK halved.
    #[tokio::test(start_paused = true)]
    async fn twine_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([49]);
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(m) = fx.t.w.actor_mut(mob) {
            m.status.max_atk1 = 101;
        }
        run(&mut fx, 3370, 1, pc, pc);
        assert_eq!(fx.rng_args(), [(0, 99)]);
        assert_eq!(fx.trace(), [Tr::Apply { name: "Twine".into(), target: mob, life: 6000 }]);
        let m = fx.t.w.actor(mob).expect("mob");
        assert_eq!(m.status.max_atk1_skill, -50);
        fx.t.advance(6_001).await;
        assert_eq!(fx.t.w.actor(mob).map(|m| m.status.max_atk1_skill).ok(), Some(0));
        assert!(!additions::has(&fx.t.w, mob, "Twine"));
        fx.check_clean("3370 lv1");
    }

    /// A failed roll (50) applies nothing.
    #[test]
    fn twine_roll_fails() {
        let mut fx = SkillFixture::new();
        fx.script([50]);
        let pc = fx.pc;
        run(&mut fx, 3370, 1, pc, pc);
        assert!(fx.trace().is_empty());
    }

    /// The tick drains no HP; a dead target only ends the buff.
    #[tokio::test(start_paused = true)]
    async fn twine_drain_unimplemented_dead_target_ends() {
        let mut fx = SkillFixture::new();
        fx.script([0]);
        let (pc, mob) = (fx.pc, fx.mob);
        run(&mut fx, 3370, 5, pc, pc);
        let hp = fx.t.w.actor(mob).map(|m| m.hp).unwrap_or_default();
        fx.t.advance(2_000).await;
        assert_eq!(fx.t.w.actor(mob).map(|m| m.hp).unwrap_or_default(), hp, "no drain");
        if let Ok(m) = fx.t.w.actor_mut(mob) {
            m.buff.set(BuffFlag::Dead, true);
        }
        fx.t.advance(2_000).await;
        assert!(!additions::has(&fx.t.w, mob, "Twine"));
    }
}
