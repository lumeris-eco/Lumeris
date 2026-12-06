//! Oratorio: an area buff that regenerates HP over time.
//! Registered ids: 3321.

use lumeris_db::buff::BuffFlag;
use lumeris_db::global::ActorType;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::skill_util::show_effect_by_actor;
use lumeris_skill::kit::common::{bc, hpmpsp, set_flag, test_flag};
use lumeris_skill::kit::{area, default_buff};
use lumeris_skill::prelude::*;

use super::change_music::strings;

/// Needs a string instrument (`strings`).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    strings(w, s)
}

/// Every PC, pet or partner of `area(s, 150, true)` (no party or enemy filter) gets the "ORaToRiO" buff for
/// 45000 + 15000 * lv ms with a 3000 ms period; then effect 5316 shows at the caster. No random draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let life = 45000 + 15000 * i32::from(lv);
    for act in area::area(w, s, 150, true) {
        let t = w.resolve(act).map(|a| a.actor.actor_type());
        if matches!(t, Some(ActorType::Pc | ActorType::Pet | ActorType::Partner)) {
            let beh = FnBehavior { start: Some(start), end: Some(end), update: Some(update), ..Default::default() };
            additions::apply(w, act, default_buff(arg.skill.clone(), "ORaToRiO", life, 3000, beh));
        }
    }
    show_effect_by_actor(w, s, 5316);
}

fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    set_flag(w, a, BuffFlag::Oritorio, true);
    bc(w, a);
}

fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    set_flag(w, a, BuffFlag::Oritorio, false);
    bc(w, a);
}

/// Unless `NoRegen` is set, heals 50 + 10 * level HP capped at `max_hp` (u32 wrapping add before the cap), then
/// sends the HP/MP/SP update.
fn update(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    if test_flag(w, a, BuffFlag::NoRegen) {
        return;
    }
    let add = 50 + 10 * u32::from(c.skill.as_ref().map_or(0, |k| k.level));
    let Ok(x) = w.actor_mut(a) else { return };
    let hp = x.hp.wrapping_add(add);
    x.hp = if hp < x.max_hp { hp } else { x.max_hp };
    hpmpsp(w, a);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group13::active::spell::c2_1::sorcerer::hexa_gram::tu::*;

    /// lv 1: PC and partner get 60000 ms; every 3 s the PC heals 60 up to its max.
    #[tokio::test(start_paused = true)]
    async fn o_ra_to_ri_o_lv1_trace() {
        let mut fx = SkillFixture::new();
        let (pc, partner) = (fx.pc, fx.partner);
        assert_eq!(cast(&mut fx, 3321, pc, pc, 1).0, -5);
        give_strings(&mut fx);
        fx.script([]);
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.hp = 900;
        }
        assert_eq!(cast(&mut fx, 3321, pc, pc, 1).0, 0);
        let tr = fx.trace();
        assert!(tr.contains(&apply("ORaToRiO", pc, 60000)));
        assert!(tr.contains(&apply("ORaToRiO", partner, 60000)));
        assert!(flag(&fx, pc, BuffFlag::Oritorio));
        let max = fx.t.w.actor(pc).map(|a| a.max_hp).unwrap_or_default();
        fx.t.advance(3_000).await;
        assert_eq!(fx.t.w.actor(pc).map(|a| a.hp).ok(), Some(960.min(max)));
        fx.t.advance(57_100).await;
        assert!(!flag(&fx, pc, BuffFlag::Oritorio));
        assert!(fx.rng_args().is_empty());
        fx.check_clean("3321");
    }
}
