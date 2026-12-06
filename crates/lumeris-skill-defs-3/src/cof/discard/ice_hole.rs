//! Ice Hole: slows everyone nearby while casting, then freezes them.
//! Registered ids: 20005.

use lumeris_db::actor::Actor;
use lumeris_map_core::combat::additions::{self, concrete::freeze, concrete::move_speed_down};
use lumeris_skill::kit::area::targets;
use lumeris_skill::mob_ai::set_next_surely_skill;
use lumeris_skill::prelude::*;

use crate::sunflower::assumptio::effect_on;

/// Every valid target within 1000 of the caster gets `MoveSpeedDown` for 5000 ms and show-effect 5078 (from itself);
/// a plain mob caster (actor type MOB, not ANOTHERMOB) casts 20006 next. RNG: none.
pub fn before_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, arg: &mut SkillArg, _lv: u8) {
    for a in targets(w, s, s, 1000, false) {
        let b = move_speed_down(w, arg.skill.clone(), a, 5000);
        additions::apply(w, a, b);
        effect_on(w, a, a, 5078, 0xFF, 0xFF);
    }
    if w.resolve(s).is_some_and(|a| matches!(&a.actor, Actor::Mob(m) if !m.another)) {
        set_next_surely_skill(w, s, 20006);
    }
}

/// Every valid target within 1000 of the caster gets `freeze` for 5000 ms and show-effect 5284 (from itself).
/// RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    for act in targets(w, s, s, 1000, false) {
        let b = freeze(w, arg.skill.clone(), act, 5000);
        additions::apply(w, act, b);
        effect_on(w, act, act, 5284, 0xFF, 0xFF);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::sunflower::passive_str::tests::{before, run, tr};

    #[test]
    fn ice_hole_before_cast() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        let sid = fx.sid;
        fx.t.ops(sid);
        before(&mut fx, 20005, mob, Some(pc), 1);
        assert!(tr(&mut fx).contains(&Tr::Apply { name: "MoveSpeedDown".into(), target: pc, life: 5000 }));
        let eff = fx.t.sent(sid).into_iter().find(|p| p[..2] == [0x06, 0x00]).unwrap_or_default();
        assert_eq!(eff[6..10], 5078u32.to_be_bytes());
        assert_eq!(eff[14..16], [0xFF, 0xFF], "EffectArg x/y keep the 0xFF default");
        assert!(fx.rng_args().is_empty());
    }

    #[test]
    fn ice_hole_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        run(&mut fx, 20005, mob, pc, 1);
        assert!(tr(&mut fx).contains(&Tr::Apply { name: "Frozen".into(), target: pc, life: 5000 }));
        assert!(additions::has(&fx.t.w, pc, "Frozen"));
        assert!(fx.rng_args().is_empty());
        fx.check_clean("20005");
    }
}
