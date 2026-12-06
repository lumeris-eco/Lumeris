//! Weeping Willow 2: confuses everyone nearby, then the casting mob leaves.
//! Registered ids: 9193.

use lumeris_db::global::ActorType;
use lumeris_map_core::combat::additions::{self, clear_task_addition, concrete::confuse};
use lumeris_map_core::world::actors::{delete_actor, drop_actor};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Every PC, pet or shadow within 200 gets `confuse` for 3000 ms (no resist roll), then a mob caster clears its task
/// additions and leaves the map. RNG: none.
// security: only a mob caster removes itself; a PC, partner or pet caster stays on its map, so a player cannot
// delete their own actor (or a partner's) from the world with this skill
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    for act in area::area(w, s, 200, false) {
        if w.resolve(act).is_some_and(|a| matches!(a.actor.actor_type(), ActorType::Pc | ActorType::Pet | ActorType::Shadow)) {
            let b = confuse(w, arg.skill.clone(), act, 3000);
            additions::apply(w, act, b);
        }
    }
    if w.resolve(s).is_none_or(|a| a.actor.actor_type() != ActorType::Mob) {
        return;
    }
    clear_task_addition(w, s);
    delete_actor(w, s);
    drop_actor(w, s);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group01::reg::ROWS;

    fn entry() -> &'static lumeris_skill::registry::SkillEntry {
        ROWS.iter().find(|e| e.id == 9193).expect("9193 registered")
    }

    /// Cast by the mob: the PC 100 away is confused, the mob leaves the world.
    #[test]
    fn weeping_willow2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        let mut arg = fx.arg(9193, 1, mob, pc);
        fx.t.step(|w| (entry().proc)(w, mob, pc, &mut arg, 1));
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.trace(), [Tr::Apply { name: "Confuse".into(), target: pc, life: 3000 }]);
        assert!(fx.t.w.resolve(mob).is_none());
    }

    /// A PC caster stays on its map.
    #[test]
    fn weeping_willow2_pc_caster_not_deleted() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        fx.cast(entry(), pc, pc, 1);
        assert!(fx.t.w.resolve(pc).is_some());
    }

    /// security: a partner caster (act-cube cast) is not deleted either.
    #[test]
    fn weeping_willow2_partner_caster_not_deleted() {
        let mut fx = SkillFixture::new();
        let (partner, mob) = (fx.partner, fx.mob);
        let mut arg = fx.arg(9193, 1, partner, mob);
        fx.t.step(|w| (entry().proc)(w, partner, mob, &mut arg, 1));
        assert!(fx.t.w.resolve(partner).is_some());
    }
}
