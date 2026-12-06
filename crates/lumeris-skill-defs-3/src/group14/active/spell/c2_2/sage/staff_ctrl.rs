//! Staff Control: summons a staff mob at the cast cell that fights for the caster.
//! Registered ids: 2295.

use std::any::Any;
use std::sync::Arc;

use lumeris_db::mob::AiMode;
use lumeris_map_core::combat::additions::{
    self, AdditionCore, BaseKind, Behavior, Buff, Class, clear_task_addition,
};
use lumeris_map_core::world::actors::{delete_actor, drop_actor};
use lumeris_map_core::world::spatial::spawn_mob;
use lumeris_skill::kit::area;
use lumeris_skill::mob_ai::{set_master, set_mode};
use lumeris_skill::kit::common::pos;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Spawns mob 26330000 at the cast cell (move range 2500, master `s`), marked `another` and owned by `s`; AI mode 1
/// with `event_attacking` {3281: 100}, skill rate 100. The "StaffCtrl" buff (`20000 * lv` ms) on `s` removes the mob
/// when it ends. No random draws.
// A failed spawn applies nothing.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let (Some((map, ..)), Some((x, y))) = (pos(w, s), area::ground(w, s, arg)) else {
        return;
    };
    let Some(mob) = spawn_mob(w, map, 26330000, x, y, 2500, Some(s)) else {
        return;
    };
    if let Ok(m) = w.actor_mut(mob)
        && let Some(mm) = m.as_mob_mut()
    {
        mm.another = true;
        mm.owner = Some(s);
    }
    set_master(w, mob, Some(s));
    set_mode(
        w,
        mob,
        Arc::new(AiMode {
            ai: 1,
            event_attacking: vec![(3281, 100)],
            event_attacking_skill_rate: 100,
            ..AiMode::default()
        }),
    );
    let life = 20000 * i32::from(lv);
    let mut b = Buff::new(
        AdditionCore::new("StaffCtrl", BaseKind::Buff, arg.skill.clone(), life, life),
        Class::DefaultBuff,
    );
    b.beh.push(Box::new(Staff { mob }));
    additions::apply(w, s, b);
}

/// Holder state of "StaffCtrl": the summoned staff.
struct Staff {
    mob: ActorKey,
}

impl Behavior for Staff {
    /// Clears the staff's task additions and removes it from the map.
    fn end(&mut self, w: &mut World, _a: ActorKey, _c: &mut AdditionCore) {
        clear_task_addition(w, self.mob);
        delete_actor(w, self.mob);
        drop_actor(w, self.mob);
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::enchanter::soul_of_fire::t::*;

    /// The fixture has no mob data: the spawn fails and nothing is applied; no draw.
    #[test]
    fn staff_ctrl_null_spawn_is_skipped() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        let mut a = arg(&fx, 2295, 1, pc, pc);
        (a.x, a.y) = PC_CELL;
        assert_eq!(cast_arg(&mut fx, 2295, 1, pc, pc, a), 0);
        assert!(!has(&fx, pc, "StaffCtrl"));
        assert!(fx.rng_args().is_empty());
        fx.check_clean("2295");
    }
}
