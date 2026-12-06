//! Marionest skill 2331: Enemy Charming, kills a PC outright or turns a mob into the caster's puppet.
//! Registered ids: 2331.

use lumeris_db::global::ActorType;
use lumeris_map_core::combat::additions::{self, Class, clear_task_addition, concrete::default_buff};
use lumeris_map_core::combat::flag;
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_map_core::events::on_die;
use lumeris_map_core::world::actors::{delete_actor, drop_actor};
use lumeris_map_core::world::spatial::spawn_mob;
use lumeris_skill::prelude::*;

use crate::group06::active::backpackers::c2_2::gambler::skill_break::is_boss_mob;
use crate::group06::active::backpackers::c2_2::gambler::sum_arcana_card4::MobOwner;

fn actor_type(w: &World, a: ActorKey) -> Option<ActorType> {
    w.resolve(a).map(|x| x.actor.actor_type())
}

/// Needs a PC or a non-boss MOB target, else -13; a PC that is not a valid attack target gives -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    // no target: -13
    let Some(d) = d else { return -13 };
    match actor_type(w, d) {
        // security: only a PC that is a valid attack target can be charmed, so party members, PCs in town and
        // non-PvP PCs cannot be killed outright
        Some(ActorType::Pc) if !check_valid_attack_target(w, s, d) => -14,
        Some(ActorType::Pc) => 0,
        Some(ActorType::Mob) if !is_boss_mob(w, d) => 0,
        _ => -13,
    }
}

/// PC: `rnd(0, 99) < 10 + 10 * lv` → HP 0, `on_die`, DIE flag. MOB: `rnd(0, 99) < 40 + 10 * lv` → the mob is
/// deleted and the same mob id spawned at its cell with the caster as master, held by the 600 s "EnemyCharming" buff
/// on the caster (class "EnemyCharmingBuff", its end deletes the mob). RNG: one `rnd(0, 99)` (PC or MOB target).
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    match actor_type(w, d) {
        Some(ActorType::Pc) => {
            // security: `proc` checks the target again, since some cast paths skip `try_cast`
            if !check_valid_attack_target(w, s, d) {
                return;
            }
            if w.rnd(0, 99) < 10 + 10 * i32::from(lv) {
                if let Ok(a) = w.actor_mut(d) {
                    a.hp = 0;
                }
                on_die(w, d);
                arg.affected_actors.push(d);
                arg.init();
                if let Some(f) = arg.flag.first_mut() {
                    *f = flag::DIE;
                }
            }
        }
        Some(ActorType::Mob) => {
            if w.rnd(0, 99) >= 40 + 10 * i32::from(lv) {
                return;
            }
            let Some((mob_id, map_id, x, y)) = w.resolve(d).and_then(|a| {
                let id = a.actor.as_mob()?.base_data.as_ref()?.id;
                Some((id, a.actor.map_id, a.actor.x, a.actor.y))
            }) else {
                return;
            };
            delete_actor(w, d);
            // the deleted mob also leaves the world together with its pending tasks
            clear_task_addition(w, d);
            drop_actor(w, d);
            // the buff is only put on when the spawn succeeded, so its end always has a mob to delete
            let Some(mob) = spawn_mob(w, map_id, mob_id, x, y, 2500, Some(s)) else { return };
            let mut b = default_buff(arg.skill.clone(), "EnemyCharming", 600000);
            b.class = Class::Custom("EnemyCharmingBuff");
            b.beh.push(Box::new(MobOwner { mob }));
            additions::apply(w, s, b);
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::entry;
    use crate::group06::active::backpackers::c2_2::treasurehunter::catch::tests::{boss, plain};

    /// lv 1 on a mob: rate 50; 49 deletes the mob (the fixture data has no mob row, so no tamed copy), 50 keeps it.
    #[test]
    fn enemy_charming_lv1_mob_trace() {
        for (roll, taken) in [(49, true), (50, false)] {
            let mut fx = SkillFixture::new();
            plain(&mut fx);
            fx.script([roll]);
            let mob = fx.mob;
            assert_eq!(fx.cast(entry(2331), fx.pc, mob, 1), 0);
            assert_eq!(fx.rng_args(), [(0, 99)]);
            assert_eq!(fx.t.w.resolve(mob).is_none(), taken);
            assert_eq!(fx.trace(), []);
            fx.check_clean("2331");
        }
    }

    /// security: a non-PvP PC is refused (-14) and never rolled, by `try_cast` and by `proc`.
    #[test]
    fn enemy_charming_pc_target_validity_fix() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(fx.cast(entry(2331), pc, pc, 1), -14);
        let (e, mut arg) = (entry(2331), fx.arg(2331, 1, pc, pc));
        fx.t.step(|w| (e.proc)(w, pc, pc, &mut arg, 1));
        assert!(fx.t.w.actor(pc).is_ok_and(|a| a.hp > 0));
    }

    #[test]
    fn enemy_charming_try_cast() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(try_cast(&mut fx.t.w, fx.pc, None, &mut SkillArg::default()), -13);
        boss(&mut fx);
        assert_eq!(fx.cast(entry(2331), fx.pc, fx.mob, 1), -13);
    }
}
