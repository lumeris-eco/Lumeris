//! Alchemist skill 2263: shares plant knowledge with nearby PCs.
//! Registered ids: 2263.

use lumeris_db::global::ActorType;
use lumeris_map_core::combat::additions::{self, concrete::default_buff};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Every PC within 550 of the caster (caster excluded, no party check) gets the empty "PlantInfo" buff for
/// `15000+15000*lv` ms. RNG: none.
// intentional: the buff shares its name with the PC's passive knowledge "PlantInfo" and replaces it, so the
// special-drop bonus is lost until passives are applied again
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let lifetime = 15000 + 15000 * i32::from(lv);
    for act in area::area(w, s, 550, false) {
        if w.resolve(act).is_some_and(|m| m.actor.actor_type() == ActorType::Pc) {
            additions::apply(w, act, default_buff(arg.skill.clone(), "PlantInfo", lifetime));
        }
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    /// lv 1: a second PC in range gets the plant-info buff for 30000 ms; the caster and the mob do not.
    #[test]
    fn support_plant_info_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        let (_, pa) = fx.t.add_pc(lumeris_map_core::testkit::FIXTURE_MAP, 10050, 10250);
        assert_eq!(cast(&mut fx, 2263, pc, pc, 1).0, 0);
        assert_eq!(fx.trace(), [apply("PlantInfo", pa, 30000)]);
        assert!(fx.rng_args().is_empty());
        fx.check_clean("2263 lv1");
    }

    /// A PC's passive knowledge "PlantInfo" is replaced by the empty buff.
    #[test]
    fn support_plant_info_replaces_knowledge() {
        use lumeris_map_core::combat::additions::{self, BaseKind, concrete::default_passive_skill};
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        let (_, pa) = fx.t.add_pc(lumeris_map_core::testkit::FIXTURE_MAP, 10050, 10250);
        additions::apply(&mut fx.t.w, pa, default_passive_skill(None, "PlantInfo", true));
        cast(&mut fx, 2263, pc, pc, 1);
        assert_eq!(additions::get(&fx.t.w, pa, "PlantInfo").map(|b| b.core.kind), Some(BaseKind::Buff));
    }
}
