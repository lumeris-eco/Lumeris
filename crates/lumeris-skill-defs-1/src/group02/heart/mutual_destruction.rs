//! H.E.ART skill 10105: Mutual Destruction, the caster drops to 1 HP to blast the enemies around it.
//! Registered ids: 10105.

use lumeris_map_core::combat::damage::{DefType, magic_attack_8};
use lumeris_skill::kit::heart;
use lumeris_skill::prelude::*;

use super::heart_skill_base::send_own_hpmpsp;

const EP_COST: i32 = 20;

/// Needs 20 engage points and opens the orb session (`heart::try_cast`).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    heart::try_cast(w, s, arg, EP_COST)
}

/// Closes the orb session, spends the EP and fires with the orb level (`heart::proc`).
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    heart::proc(w, s, d, arg, lv, EP_COST, fire);
}

/// Caster HP = 1 (own client updated); the valid non-PC targets in `area(caster, 600, false)` take
/// `magic_attack_8(IgnoreAll, Neutral, 8.0 * orb)`. RNG: `magic_attack_8` draws only.
fn fire(w: &mut World, caster: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8, orbs: i32) {
    let Ok(a) = w.actor_mut(caster) else { return };
    a.hp = 1;
    send_own_hpmpsp(w, caster);
    // Only valid attack targets are hit: items, event and skill actors and the caster's own partners are skipped.
    let enemies = super::super_laser_cannon::enemies(w, caster);
    if enemies.is_empty() {
        return;
    }
    magic_attack_8(w, caster, &enemies, arg, DefType::IgnoreAll, Element::Neutral, 8.0f32 * orbs as f32);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::prelude::*;
    use lumeris_skill::testkit::SkillFixture;

    use crate::group02::global::passive::max_hp_up::tests::run;
    use crate::group02::heart::heart_skill_base::tests::{ep, heart_fail_paths, one_orb};

    #[test]
    fn mutual_destruction_fail_paths() {
        heart_fail_paths(10105, 20);
    }

    /// One orb: caster HP 1; the fixture mob (valid target) takes a magic attack k 8.0; the partner is the PC's own
    /// and is skipped. Draws: the mob's matk roll (0, 0) and the PC weapon wear roll.
    #[test]
    fn mutual_destruction_one_orb_trace() {
        let mut fx = SkillFixture::new();
        fx.script([0, 6000]);
        one_orb(&mut fx, 10105, 20);
        fx.trace();
        let pc = fx.pc;
        run(&mut fx, 10105, pc, pc, 1);
        assert_eq!(ep(&fx), 0);
        assert_eq!(fx.t.w.actor(pc).map(|a| a.hp), Ok(1));
        let tr = fx.trace();
        assert_eq!(tr.first(), Some(&Tr::Magic { n: 1, element: 0, k: 8.0 }));
        assert_eq!(fx.rng_args(), [(0, 0), (0, 6000)]);
        fx.check_clean("10105");
    }
}
