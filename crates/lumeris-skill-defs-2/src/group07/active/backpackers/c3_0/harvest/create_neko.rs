//! Harvest skill Create Neko: summons a cat that follows the caster. Sealed: `try_cast` always fails.
//! Registered ids: 3400.

use std::any::Any;
use std::sync::Arc;

use lumeris_db::mob::AiMode;
use lumeris_map_core::combat::additions::life::clear_task_addition;
use lumeris_map_core::combat::additions::{self, AdditionCore, BaseKind, Behavior, Buff, Class};
use lumeris_map_core::combat::numcast::cast_u32_f32;
use lumeris_map_core::world::actors::{delete_actor, drop_actor};
use lumeris_map_core::world::spatial::spawn_mob;
use lumeris_skill::kit::area;
use lumeris_skill::mob_ai::{set_master, set_mode};
use lumeris_skill::prelude::*;

/// Sealed: always -13.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    -13
}

/// lv 1..3 spawn mob `{90010042,90010043,90010044}[lv-1]` at the target cell (move range 2500, master `s`) as an
/// another-mob owned by `s`, max HP `3500 + s.max_hp` (lv 1) or `3500 + s.max_hp * 1.1` truncated to u32, speed
/// 300, AI mode 1 without attack skills; then buff "CreateNeko" of `15000+15000*lv` ms on the caster, whose end
/// removes the cat. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let lifetime = 15000 + 15000 * i32::from(lv);
    let Some(&mob_id) = [90010042u32, 90010043, 90010044].get(usize::from(lv).wrapping_sub(1)) else { return };
    let (Some(sa), Some((x, y))) = (w.resolve(s), area::ground(w, s, arg)) else { return };
    let (map_id, s_max) = (sa.actor.map_id, sa.actor.max_hp);
    // `spawn_mob` can fail (an unknown mob id, for example); the skill then does nothing
    let Some(mob) = spawn_mob(w, map_id, mob_id, x, y, 2500, Some(s)) else { return };
    #[allow(clippy::cast_precision_loss)]
    let extra = if lv == 1 { s_max } else { cast_u32_f32(s_max as f32 * 1.1) };
    if let Ok(m) = w.actor_mut(mob) {
        if let Some(mm) = m.as_mob_mut() {
            mm.another = true;
            mm.owner = Some(s);
        }
        // intentional: HP is not raised to the new max HP
        m.max_hp = 3500u32.wrapping_add(extra);
        m.set_speed(300);
    }
    set_master(w, mob, Some(s));
    set_mode(w, mob, Arc::new(AiMode { ai: 1, event_attacking_skill_rate: 0, ..AiMode::default() }));
    let mut b = Buff::new(AdditionCore::new("CreateNeko", BaseKind::Buff, arg.skill.clone(), lifetime, lifetime), Class::DefaultBuff);
    b.beh.push(Box::new(StaffCtrl { mob }));
    additions::apply(w, s, b);
}

/// Behaviour of the "CreateNeko" buff: its end removes the cat.
struct StaffCtrl {
    mob: ActorKey,
}

impl Behavior for StaffCtrl {
    /// Clears the cat's task additions and removes it from the map.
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
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::{entry, run};

    #[test]
    fn create_neko_is_sealed() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(fx.cast(entry(3400), fx.pc, fx.pc, 1), -13);
        assert!(fx.trace().is_empty());
    }

    /// The fixture has no mob data, so `spawn_mob` fails; nothing is applied.
    #[test]
    fn create_neko_null_spawn_is_skipped() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        run(&mut fx, 3400, 1, pc, pc);
        assert!(fx.trace().is_empty());
        assert!(!additions::has(&fx.t.w, pc, "CreateNeko"));
        fx.check_clean("3400");
    }
}
