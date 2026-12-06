//! Synthese: the crafting skills, run as a script on the caster's client.
//! Registered ids: 2009, 2010, 2017, 2020, 2021, 2022, 2025, 2030, 2031, 2032, 2033, 2034, 2035, 2038, 2039, 2040,
//! 2051, 2054, 2083, 2085, 2086, 2088, 2089.

use lumeris_map_core::script::skill_event::skill_synthese;
use lumeris_skill::kit::skill_event;
use lumeris_skill::prelude::*;

/// -59 while the caster's script runs, else 0.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    skill_event::try_cast(w, s)
}

/// `d_actor = 0`, `show_effect = false`, then `skill_synthese(skill id, level, true)` as the caster's script.
/// RNG: none here.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // security: the script runs on the caster's client only, so a foreign target runs nothing
    if d != s {
        arg.d_actor = 0;
        arg.show_effect = false;
        return;
    }
    let Some(id) = arg.skill.as_ref().and_then(|k| u16::try_from(k.id()).ok()) else { return };
    skill_event::proc(
        w,
        s,
        arg,
        Box::new(move |ctx| {
            Box::pin(async move {
                let mut ctx = ctx;
                skill_synthese(&mut ctx, id, lv, true).await
            })
        }),
    );
}

#[cfg(test)]
mod tests {
    use super::super::super::fl2_1::a_storm_sword::fx::*;

    #[test]
    fn synthese_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        let (r, a) = cast(&mut fx, 2009, pc, pc, 1);
        assert_eq!(r, 0);
        assert_eq!((a.d_actor, a.show_effect), (0, false));
        assert!(fx.rng_args().is_empty());
        fx.check_clean("2009");
    }

    /// security: a foreign target starts no script (the caster stays free).
    #[test]
    fn synthese_foreign_target_runs_nothing() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        let a = proc_only(&mut fx, 2010, pc, mob, 1);
        assert_eq!((a.d_actor, a.show_effect), (0, false));
        assert_eq!(try_(&mut fx, 2010, pc, pc, 1), 0);
    }
}
