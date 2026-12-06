//! Bird pet swoop: lowers melee hit and confuses the targets around the pet.
//! Registered ids: 6501.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior, concrete::confuse};
use lumeris_skill::kit::{area, default_buff, var_stat};
use lumeris_skill::prelude::*;

const FIELDS: [(&str, var_stat::Field); 1] = [("PetBirdAtkRowCircle_hit_melee", |s| &mut s.hit_melee_skill)];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Each valid attack target within 200 of the caster gets the
/// 30000 ms "PetBirdAtkRowCircle" debuff, then a 30000 ms confusion without a roll. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let lifetime = 30000;
    for act in area::targets(w, s, s, 200, false) {
        let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
        additions::apply(w, act, default_buff(arg.skill.clone(), "PetBirdAtkRowCircle", lifetime, lifetime, beh));
        let c = confuse(w, arg.skill.clone(), act, lifetime);
        additions::apply(w, act, c);
    }
}

/// Melee hit `-6·lv` (no buff-change broadcast).
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = i32::from(c.skill.as_ref().map_or(0, |s| s.level));
    var_stat::start(w, a, c, &[(FIELDS[0].0, FIELDS[0].1, -(6 * lv))]);
}

/// Removes the debuff.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;
    use lumeris_skill::prelude::*;

    /// The mob next to the caster gets the hit debuff and confusion, no draw; the debuff is reverted at the end.
    #[tokio::test(start_paused = true)]
    async fn pet_bird_atk_row_circle2_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        let mut arg = fx.arg(6501, 1, pc, mob);
        arg.skill = Some(lumeris_db::skill::Skill { level: 1, ..arg.skill.unwrap_or_default() });
        fx.t.step(|w| super::proc(w, pc, mob, &mut arg, 1));
        assert!(fx.rng_args().is_empty());
        let tr = fx.trace();
        assert_eq!(tr[1..], [
            Tr::Apply { name: "PetBirdAtkRowCircle".into(), target: mob, life: 30000 },
            Tr::Apply { name: "Confuse".into(), target: mob, life: 30000 },
        ]);
        let hit = |fx: &SkillFixture| fx.t.w.actor(mob).map(|a| a.status.hit_melee_skill);
        assert_eq!(hit(&fx), Ok(-6));
        fx.t.advance(30_001).await;
        assert_eq!(hit(&fx), Ok(0));
    }
}
