//! Trader pet follow-up skill: defence up.
//! Registered ids: 6406.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::prelude::*;

const FIELDS: [(&str, var_stat::Field); 4] = [
    ("PetAtkupSelf_def", |s| &mut s.def_skill),
    ("PetAtkupSelf_def_add", |s| &mut s.def_add_skill),
    ("PetAtkupSelf_mdef", |s| &mut s.mdef_skill),
    ("PetAtkupSelf_mdef_add", |s| &mut s.mdef_add_skill),
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Pet follow-up: the "PetDefupSelf" buff for `10000 - 1000 * lv` ms on the cast target. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let lifetime = 10000 - 1000 * i32::from(lv);
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, d, default_buff(arg.skill.clone(), "PetDefupSelf", lifetime, lifetime, beh));
}

/// `def * 5 * lv`, `def_add * 8 + 2 * lv`, `mdef * 4 + lv`, `mdef_add * 5 + 2 * lv` (wrapping i32 math; adding to
/// the i16 stat field truncates).
// intentional: the multipliers are absurdly large, and the client shows the result
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = i32::from(c.skill.as_ref().map_or(0, |s| s.level));
    let Some(st) = w.resolve(a).map(|m| &m.actor.status) else { return };
    let v = [
        i32::from(st.def).wrapping_mul(5).wrapping_mul(lv),
        i32::from(st.def_add).wrapping_mul(8).wrapping_add(2 * lv),
        i32::from(st.mdef).wrapping_mul(4).wrapping_add(lv),
        i32::from(st.mdef_add).wrapping_mul(5).wrapping_add(2 * lv),
    ];
    let list: Vec<_> = FIELDS.iter().zip(v).map(|(&(k, f), v)| (k, f, v)).collect();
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

    /// lv 1 on a target with def 10, def_add 2, mdef 3, mdef_add 4: +50, +18, +13, +22 for 9000 ms.
    #[test]
    fn pet_defup_self_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pa, mob) = (fx.partner, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            (a.status.def, a.status.def_add, a.status.mdef, a.status.mdef_add) = (10, 2, 3, 4);
        }
        proc(&mut fx, 6406, pa, mob, 1);
        assert_eq!(fx.trace(), [apply("PetDefupSelf", mob, 9000)]);
        assert!(fx.rng_args().is_empty());
        let st = status(&fx, mob);
        assert_eq!((st.def_skill, st.def_add_skill, st.mdef_skill, st.mdef_add_skill), (50, 18, 13, 22));
        fx.check_clean("6406 lv1");
    }
}
