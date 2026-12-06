//! Dog pet guard: raises the pet's defence and magic defence.
//! Registered ids: 6311.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::prelude::*;

const FIELDS: [(&str, var_stat::Field); 4] = [
    ("DogHpUp_def", |s| &mut s.def_skill),
    ("DogHpUp_def_add", |s| &mut s.def_add_skill),
    ("DogHpUp_mdef", |s| &mut s.mdef_skill),
    ("DogHpUp_mdef_add", |s| &mut s.mdef_add_skill),
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the "PetDogDefUp" buff on the caster for `10000-1000·lv` ms (shorter
/// at a higher level; intentional). RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let lifetime = 10000 - 1000 * i32::from(lv);
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, s, default_buff(arg.skill.clone(), "PetDogDefUp", lifetime, lifetime, beh));
}

/// def `4+lv`, def_add `8+2lv`, mdef `4+2lv`, mdef_add
/// `5+2lv` (no buff-change broadcast).
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = i32::from(c.skill.as_ref().map_or(0, |s| s.level));
    let v = [4 + lv, 8 + 2 * lv, 4 + 2 * lv, 5 + 2 * lv];
    let list: Vec<_> = FIELDS.iter().zip(v).map(|(&(k, f), v)| (k, f, v)).collect();
    var_stat::start(w, a, c, &list);
}

/// Removes the bonuses.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;
    use lumeris_skill::prelude::*;

    #[tokio::test(start_paused = true)]
    async fn pet_dog_def_up_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let mob = fx.mob;
        let mut arg = fx.arg(6311, 2, mob, mob);
        arg.skill = Some(lumeris_db::skill::Skill { level: 2, ..arg.skill.unwrap_or_default() });
        fx.t.step(|w| super::proc(w, mob, mob, &mut arg, 2));
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.trace(), [Tr::Apply { name: "PetDogDefUp".into(), target: mob, life: 8000 }]);
        let st = |fx: &SkillFixture| fx.t.w.actor(mob).map(|a| (a.status.def_skill, a.status.def_add_skill, a.status.mdef_skill, a.status.mdef_add_skill));
        assert_eq!(st(&fx), Ok((6, 12, 8, 9)));
        fx.t.advance(8_001).await;
        assert_eq!(st(&fx), Ok((0, 0, 0, 0)));
    }
}
