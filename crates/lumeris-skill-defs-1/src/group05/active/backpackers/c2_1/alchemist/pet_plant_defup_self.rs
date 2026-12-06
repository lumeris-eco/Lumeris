//! Alchemist plant pet skill 6207: a DEF/MDEF self-buff.
//! Registered ids: 6207.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::prelude::*;

const FIELDS: [(&str, var_stat::Field); 4] = [
    ("PetPlantDefupSelf_def", |s| &mut s.def_skill),
    ("PetPlantDefupSelf_def_add", |s| &mut s.def_add_skill),
    ("PetPlantDefupSelf_mdef", |s| &mut s.mdef_skill),
    ("PetPlantDefupSelf_mdef_add", |s| &mut s.mdef_add_skill),
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Pet skill: puts a 90000 ms "PetPlantDefupSelf" buff on the caster. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, s, default_buff(arg.skill.clone(), "PetPlantDefupSelf", 90000, 90000, beh));
}

/// def, def_add, mdef and mdef_add each get `2 + 3 * lv`, stored on the addition.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = 2 + 3 * i32::from(c.skill.as_ref().map_or(0, |s| s.level));
    let list: Vec<_> = FIELDS.iter().map(|&(k, f)| (k, f, v)).collect();
    var_stat::start(w, a, c, &list);
}

/// Reverts the stored values.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    /// lv 2 cast by the partner on itself: 90000 ms, every def field +8.
    #[test]
    fn pet_plant_defup_self_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pa, mob) = (fx.partner, fx.mob);
        proc(&mut fx, 6207, pa, mob, 2);
        assert_eq!(fx.trace(), [apply("PetPlantDefupSelf", pa, 90000)]);
        assert!(fx.rng_args().is_empty());
        let st = status(&fx, pa);
        assert_eq!((st.def_skill, st.def_add_skill, st.mdef_skill, st.mdef_add_skill), (8, 8, 8, 8));
        fx.check_clean("6207 lv2");
    }
}
