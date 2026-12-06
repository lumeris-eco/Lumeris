//! Treasure Hunter skill 129: Rope Dam Up, a passive attack and hit bonus with a rope.
//! Registered ids: 129.

use lumeris_db::item::ItemType;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior, concrete::default_passive_skill};
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_map_core::combat::skill_util::is_equipment_right;
use lumeris_skill::kit::var_stat;
use lumeris_skill::prelude::*;

use crate::group06::active::backpackers::c2_2::gambler::card_boom_eran::right_or_hand2;

const FIELDS: [(&str, var_stat::Field); 5] = [
    ("RopeDamUp_min_atk1", |s| &mut s.min_atk1_skill),
    ("RopeDamUp_min_atk2", |s| &mut s.min_atk2_skill),
    ("RopeDamUp_min_atk3", |s| &mut s.min_atk3_skill),
    ("RopeDamUp_hit_melee", |s| &mut s.hit_melee_skill),
    ("RopeDamUp_hit_melee_add", |s| &mut s.hit_melee_skill),
];
const HIT_UP: [f32; 6] = [0.0, 0.02, 0.03, 0.05, 0.08, 0.12];

/// Needs a rope (or any RIGHT_HAND2 item), else -5.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if right_or_hand2(w, s, ItemType::ROPE) { 0 } else { -5 }
}

/// PC only: puts the passive "RopeDamUp" on the caster, active only with a ROPE in the right hand. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    let active = is_equipment_right(w, s, &[ItemType::ROPE]);
    let mut b = default_passive_skill(arg.skill.clone(), "RopeDamUp", active);
    b.beh.push(Box::new(FnBehavior { start: Some(start), end: Some(end), ..Default::default() }));
    additions::apply(w, s, b);
}

/// min atk ×3 `+ 25 + 5 * level`; melee hit `+ hit_melee_bs * HIT_UP[level]` (truncated to i32) and `+ 2 * level`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = c.skill.as_ref().map_or(0, |s| s.level);
    // a level above 5 is past `HIT_UP` and ends the handler before anything is added; skill data stops at 5
    let Some(&up) = HIT_UP.get(usize::from(lv)) else { return };
    let Some(bs) = w.resolve(a).map(|m| m.actor.status.hit_melee_bs) else { return };
    let l = i32::from(lv);
    let atk = 25 + 5 * l;
    let v = [atk, atk, atk, cast_i32_f32(f32::from(bs) * up), 2 * l];
    let list: Vec<_> = FIELDS.iter().zip(v).map(|(&(k, f), v)| (k, f, v)).collect();
    var_stat::start(w, a, c, &list);
}

/// Takes the added values back off.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::card_boom_eran::tests::hand2;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::entry;

    /// lv 4 as an active passive, applied directly so it is active without a rope: min atk +45, hit
    /// `100 * 0.08` (truncated) + 8.
    #[test]
    fn rope_dam_up_lv4_trace() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.status.hit_melee_bs = 100;
        }
        let skill = Some(lumeris_db::skill::Skill { level: 4, ..fx.arg(129, 4, pc, pc).skill.unwrap_or_default() });
        let mut b = default_passive_skill(skill, "RopeDamUp", true);
        b.beh.push(Box::new(FnBehavior { start: Some(start), end: Some(end), ..Default::default() }));
        additions::apply(&mut fx.t.w, pc, b);
        let get = |fx: &SkillFixture| fx.t.w.actor(pc).map(|a| (a.status.min_atk1_skill, a.status.min_atk3_skill, a.status.hit_melee_skill));
        assert_eq!(get(&fx), Ok((45, 45, 16)));
        additions::remove(&mut fx.t.w, pc, "RopeDamUp");
        assert_eq!(get(&fx), Ok((0, 0, 0)));
    }

    /// No rope in the right hand: the cast applies an inactive passive.
    #[test]
    fn rope_dam_up_cast_inactive() {
        let mut fx = SkillFixture::new();
        hand2(&mut fx);
        fx.script([]);
        assert_eq!(fx.cast(entry(129), fx.pc, fx.pc, 1), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "RopeDamUp".into(), target: fx.pc, life: 0 }]);
        assert_eq!(fx.t.w.actor(fx.pc).map(|a| a.status.min_atk1_skill), Ok(0));
        fx.check_clean("129");
    }

    #[test]
    fn rope_dam_up_try_cast_no_rope() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(fx.cast(entry(129), fx.pc, fx.pc, 1), -5);
    }
}
