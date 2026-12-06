//! Guardian skill 2533: Strong Body, a defence and max HP buff for the caster or its nearby allies.
//! Registered ids: 2533.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_map_core::content::enshu::{are_faction_allies, is_player_in_match};
use lumeris_skill::kit::{area, default_buff};
use lumeris_skill::kit::common::lv_index;
use lumeris_skill::kit::var_stat::add;
use lumeris_skill::prelude::*;

use crate::group10::active::fighter::c3_0::eraser::avoid_communion::{bc, flag};

const LEFT_ADD: [i32; 6] = [0, 5, 7, 9, 11, 13];
const LEFT_ADD_ANOTHER: [i32; 6] = [0, 1, 3, 5, 7, 9];
const RIGHT_ADD: [f32; 6] = [0.0, 0.02, 0.04, 0.06, 0.08, 0.1];
const HP_ADD: [f32; 6] = [0.0, 0.1, 0.15, 0.2, 0.25, 0.3];
const LIFETIME: [i32; 6] = [0, 30000, 40000, 50000, 60000, 70000];
const FLAGS: [BuffFlag; 3] = [BuffFlag::DefUp, BuffFlag::DefRateUp, BuffFlag::MaxHPUp];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// In a party or a match: the allied, alive, non-possessing PCs of `area::area(s, 300, true)` without NoRegen; solo:
/// the caster. Each gets the default buff "RustBody" for `LIFETIME[lv]` ms. RNG: none.
// the caster is stored on each buff (`s_actor`), so every buff picks its own table
// a non-PC caster does nothing
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let Ok(sp) = w.pc(s) else { return };
    let party = sp.party_id;
    // a level above 5 is past the table and does nothing
    let Some(&life) = LIFETIME.get(usize::from(lv)) else { return };
    let in_match = is_player_in_match(w, s);
    let targets: Vec<ActorKey> = if party.is_some() || in_match {
        area::area(w, s, 300, true)
            .into_iter()
            .filter(|&a| {
                let Ok(p) = w.pc(a) else { return false };
                let ally = if in_match {
                    are_faction_allies(w, s, a)
                } else {
                    p.party_id.is_some_and(|id| Some(id) == party && id.0 != 0)
                };
                ally && !p.buff.test(BuffFlag::Dead) && p.possession_target == 0 && !p.buff.test(BuffFlag::NoRegen)
            })
            .collect()
    } else {
        vec![s]
    };
    for act in targets {
        let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
        let mut b = default_buff(arg.skill.clone(), "RustBody", life, life, beh);
        b.core.s_actor = Some(s);
        additions::apply(w, act, b);
    }
}

/// Adds the flat def (`LEFT_ADD` for the caster, `LEFT_ADD_ANOTHER` for others), `def_add * RIGHT_ADD[lv]` and
/// `max_hp * HP_ADD[lv]`, and raises the DefUp/DefRateUp/MaxHPUp flags.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let l = lv_index(c);
    let left = if c.s_actor == Some(a) { LEFT_ADD.get(l) } else { LEFT_ADD_ANOTHER.get(l) };
    // a level above 5 is past the tables and adds nothing
    let (Some(&left), Some(&right), Some(&hp)) = (left, RIGHT_ADD.get(l), HP_ADD.get(l)) else { return };
    let Ok(x) = w.actor(a) else { return };
    let def = cast_i32_f32(f32::from(x.status.def_add) * right);
    let max_hp = cast_i32_f32(x.max_hp as f32 * hp);
    c.set_var("Rust_LEFT_DEF", left);
    c.set_var("Rust_RIGHT_DEF", def);
    c.set_var("Rust_MAXHP", max_hp);
    add(w, a, |s| &mut s.def_skill, left);
    add(w, a, |s| &mut s.def_add_skill, def);
    add(w, a, |s| &mut s.hp_skill, max_hp);
    for f in FLAGS {
        flag(w, a, f, true);
    }
    bc(w, a, true);
}

/// Reverts the three stored bonuses, clears the flags and broadcasts BUFF_CHANGE.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    add(w, a, |s| &mut s.def_skill, c.var("Rust_LEFT_DEF").wrapping_neg());
    add(w, a, |s| &mut s.def_add_skill, c.var("Rust_RIGHT_DEF").wrapping_neg());
    add(w, a, |s| &mut s.hp_skill, c.var("Rust_MAXHP").wrapping_neg());
    for f in FLAGS {
        flag(w, a, f, false);
    }
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::{cast, party, run};

    /// Solo lv 1: only the caster, def +5 (caster table), RustBody 30 s; reverted on removal.
    #[test]
    fn strong_body_lv1_solo_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 2533, 1, pc, pc), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "RustBody".into(), target: pc, life: 30000 }]);
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.def_skill), Ok(5));
        additions::remove(&mut fx.t.w, pc, "RustBody");
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.def_skill), Ok(0));
        assert!(fx.rng_args().is_empty());
    }

    /// In a party, a NoRegen member (the caster here) is skipped.
    #[test]
    fn strong_body_party_skips_no_regen() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        party(&mut fx);
        let pc = fx.pc;
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.buff.set(BuffFlag::NoRegen, true);
        }
        run(&mut fx, 2533, 1, pc, pc);
        assert!(fx.trace().is_empty());
    }

    /// The caster table follows the buff's own caster, not the last cast.
    #[test]
    fn strong_body_caster_carried_per_buff() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        let skill = Some(lumeris_db::skill::Skill { level: 1, ..Default::default() });
        let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
        let mut b = default_buff(skill, "RustBody", 30000, 30000, beh);
        b.core.s_actor = Some(mob);
        additions::apply(&mut fx.t.w, pc, b);
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.def_skill), Ok(1), "another caster's buff uses the ally table");
    }
}
