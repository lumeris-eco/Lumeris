//! Sorcerer skill 3158: Desist, an MP-absorb buff on the caster or its possession host.
//! Registered ids: 3158.

use lumeris_map_core::combat::additions::{self, AdditionCore};
use lumeris_map_core::combat::skill_util::get_possessed_actor;
use lumeris_skill::prelude::*;

use crate::group12::active::spell::c1_0::wizard::mag_silence::common::{buff, level};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// The default buff "Desist" for `300000 + 300000 * lv` ms on the possession host (else the caster); `apply_damage`
/// reads its "Desist" variable as the MP absorb percent. RNG: none.
// the buff is attached to and stored on the same actor (the host), so a possessing caster never keeps an MP absorb
// that nothing removes
// a non-PC caster does nothing
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    let t = get_possessed_actor(w, s);
    additions::apply(w, t, buff(arg, "Desist", 300_000 + 300_000 * i32::from(lv), start, end));
}

/// Sets the "Desist" variable to `60 + 20 * lv`.
fn start(_w: &mut World, _a: ActorKey, c: &mut AdditionCore) {
    c.set_var("Desist", 60 + 20 * i32::from(level(c)));
}

/// Removes the "Desist" variable.
fn end(_w: &mut World, _a: ActorKey, c: &mut AdditionCore) {
    c.vars.retain(|(k, _)| k != "Desist");
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    #[test]
    fn desist_lv2_trace() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        fx.script([]);
        assert_eq!(tc(&mut fx, 3158, 2, pc, Some(pc)), 0);
        run(&mut fx, 3158, 2, pc, pc);
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.trace(), [apply("Desist", pc, 900_000)]);
        assert_eq!(additions::get(&fx.t.w, pc, "Desist").map(|b| b.core.var("Desist")), Some(100));
    }

    /// A mob caster does nothing.
    #[test]
    fn desist_non_pc_caster_fix() {
        let mut fx = SkillFixture::new();
        let mob = fx.mob;
        run(&mut fx, 3158, 1, mob, mob);
        assert!(fx.trace().is_empty());
    }

    /// A possessing caster's buff goes to the host, not to the caster's own additions.
    #[test]
    fn desist_possessing_applies_to_host_fix() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        let (_, host) = fx.t.add_pc(lumeris_map_core::testkit::FIXTURE_MAP, 10150, 12050);
        fx.t.w.pc_mut(pc).expect("pc").possession_target = host.id.0;
        run(&mut fx, 3158, 1, pc, pc);
        assert!(additions::has(&fx.t.w, host, "Desist"));
        assert!(!additions::has(&fx.t.w, pc, "Desist"));
    }
}
