//! Dejion: a chance to kill the target outright.
//! Registered ids: 3331.

use lumeris_map_core::combat::additions::concrete::is_boss;
use lumeris_map_core::combat::flag;
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_map_core::events::on_die;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// A boss → nothing; a `(0, 99)` roll below 5 * lv → HP 0, `on_die`, and the arg carries `d` with only the DIE
/// flag. Random draws: that one roll (none for a boss or a target that cannot be attacked).
// security: only a valid attack target can be killed; without this check the skill would kill any target (another
// PC in town, a party member, a pet)
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if !check_valid_attack_target(w, s, d) || is_boss(w, d) {
        return;
    }
    if w.rnd(0, 99) < 5 * i32::from(lv) {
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

#[cfg(test)]
mod tests {
    use super::super::super::enchanter::soul_of_fire::t::*;

    /// lv 2 on the mob: draw 9 < 10 kills it (HP 0, flag DIE only); draw 10 does not.
    #[test]
    fn dejion_lv2_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script([10]);
        let a = run(&mut fx, 3331, 2, pc, mob);
        assert!(a.affected_actors.is_empty());
        assert_eq!(fx.t.w.actor(mob).map(|a| a.hp), Ok(1000));
        fx.script([9]);
        let a = run(&mut fx, 3331, 2, pc, mob);
        assert_eq!(
            (a.affected_actors.clone(), a.flag.clone()),
            (vec![mob], vec![0x4000])
        );
        assert_eq!(fx.rng_args(), [(0, 99)]);
        assert!(fx.t.w.resolve(mob).is_none_or(|m| m.actor.hp == 0));
    }

    /// security: no roll is made against the caster itself (not attackable).
    #[test]
    fn dejion_needs_an_attackable_target() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        run(&mut fx, 3331, 5, pc, pc);
        assert!(fx.rng_args().is_empty());
    }
}
