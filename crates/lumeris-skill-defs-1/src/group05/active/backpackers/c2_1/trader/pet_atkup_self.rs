//! Trader pet follow-up skill: attack up.
//! Registered ids: 6404.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::prelude::*;

const FIELDS: [(&str, var_stat::Field); 3] = [
    ("PetAtkupSelf_max_atk1", |s| &mut s.max_atk1_skill),
    ("PetAtkupSelf_max_atk2", |s| &mut s.max_atk2_skill),
    ("PetAtkupSelf_max_atk3", |s| &mut s.max_atk3_skill),
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Pet follow-up: the "PetAtkupSelf" buff for `10000 - 1000 * lv` ms on the cast target, not the pet.
/// RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let lifetime = 10000 - 1000 * i32::from(lv);
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, d, default_buff(arg.skill.clone(), "PetAtkupSelf", lifetime, lifetime, beh));
}

/// max_atk1..3 `+10 * lv`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = 10 * i32::from(c.skill.as_ref().map_or(0, |s| s.level));
    let list: Vec<_> = FIELDS.iter().map(|&(k, f)| (k, f, v)).collect();
    var_stat::start(w, a, c, &list);
}

/// Takes the bonuses back off.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    /// lv 3 on the target: 7000 ms, max_atk +30.
    #[test]
    fn pet_atkup_self_lv3_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pa, mob) = (fx.partner, fx.mob);
        proc(&mut fx, 6404, pa, mob, 3);
        assert_eq!(fx.trace(), [apply("PetAtkupSelf", mob, 7000)]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(status(&fx, mob).max_atk2_skill, 30);
        fx.check_clean("6404 lv3");
    }
}
