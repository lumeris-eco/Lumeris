//! H.E.ART skill 10107: Super Laser Cannon, a magic blast that also lowers the targets' attack.
//! Registered ids: 10107.

use lumeris_db::global::ActorType;
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_map_core::combat::numcast::cast_i16;
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_skill::kit::{area, heart};
use lumeris_skill::prelude::*;

use super::heart_skill_base::buff;

const EP_COST: i32 = 20;

/// Needs 20 engage points and opens the orb session (`heart::try_cast`).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    heart::try_cast(w, s, arg, EP_COST)
}

/// Closes the orb session, spends the EP and fires with the orb level (`heart::proc`).
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    heart::proc(w, s, d, arg, lv, EP_COST, fire);
}

/// The non-PC actors of `area(caster, 600, false)` in area order (Mutual Destruction, Super Laser Cannon).
// Only valid attack targets are kept: items, event and skill actors and the caster's own partners are dropped.
pub(crate) fn enemies(w: &World, caster: ActorKey) -> Vec<ActorKey> {
    area::area(w, caster, 600, false)
        .into_iter()
        .filter(|&a| w.resolve(a).is_some_and(|x| x.actor.actor_type() != ActorType::Pc) && check_valid_attack_target(w, caster, a))
        .collect()
}

/// `magic_attack_6(enemies, Neutral, 5.0 * orb)`, then each enemy gets the buff "SuperLaserCannon" for 10000 ms
/// with min/max atk1 `-= 200 * orb`. RNG: `magic_attack_6` draws only.
fn fire(w: &mut World, caster: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8, orbs: i32) {
    let list = enemies(w, caster);
    if list.is_empty() {
        return;
    }
    magic_attack_6(w, caster, &list, arg, Element::Neutral, 5.0f32 * orbs as f32);
    let down = 200i32.wrapping_mul(orbs);
    for t in list {
        buff(w, t, arg, "SuperLaserCannon", down, start, end);
    }
}

fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = cast_i16(c.var("v"));
    if let Ok(x) = w.actor_mut(a) {
        x.status.min_atk1_skill = x.status.min_atk1_skill.wrapping_sub(v);
        x.status.max_atk1_skill = x.status.max_atk1_skill.wrapping_sub(v);
    }
}

fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = cast_i16(c.var("v"));
    if let Ok(x) = w.actor_mut(a) {
        x.status.min_atk1_skill = x.status.min_atk1_skill.wrapping_add(v);
        x.status.max_atk1_skill = x.status.max_atk1_skill.wrapping_add(v);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::prelude::*;
    use lumeris_skill::testkit::SkillFixture;

    use crate::group02::global::passive::max_hp_up::tests::{run, st};
    use crate::group02::heart::heart_skill_base::tests::{ep, heart_fail_paths, one_orb};

    #[test]
    fn super_laser_cannon_fail_paths() {
        heart_fail_paths(10107, 20);
    }

    /// One orb: a magic attack k 5.0 on the mob, then the mob's atk1 min/max -200 for 10 s.
    #[tokio::test(start_paused = true)]
    async fn super_laser_cannon_one_orb_trace() {
        let mut fx = SkillFixture::new();
        fx.script([0, 6000]);
        one_orb(&mut fx, 10107, 20);
        fx.trace();
        let (pc, mob) = (fx.pc, fx.mob);
        run(&mut fx, 10107, pc, pc, 1);
        assert_eq!(ep(&fx), 0);
        let tr = fx.trace();
        assert_eq!(tr.first(), Some(&Tr::Magic { n: 1, element: 0, k: 5.0 }));
        assert_eq!(tr.last(), Some(&Tr::Apply { name: "SuperLaserCannon".into(), target: mob, life: 10000 }));
        assert_eq!((st(&fx, mob).min_atk1_skill, st(&fx, mob).max_atk1_skill), (-200, -200));
        assert_eq!(fx.rng_args(), [(0, 0), (0, 6000)]);
        fx.t.advance(10_001).await;
        assert_eq!(st(&fx, mob).max_atk1_skill, 0);
        fx.check_clean("10107");
    }

    /// An actor that is no valid target (the dead mob, the dead partner) is skipped, so nothing is fired and no draw
    /// happens.
    #[test]
    fn super_laser_cannon_skips_invalid_targets() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        one_orb(&mut fx, 10107, 20);
        let mob = fx.mob;
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            a.hp = 0;
            a.buff.set(lumeris_db::buff::BuffFlag::Dead, true);
        }
        let p = fx.partner;
        if let Ok(a) = fx.t.w.actor_mut(p) {
            a.hp = 0;
            a.buff.set(lumeris_db::buff::BuffFlag::Dead, true);
        }
        fx.trace();
        let pc = fx.pc;
        run(&mut fx, 10107, pc, pc, 1);
        assert!(fx.trace().is_empty());
        assert!(fx.rng_args().is_empty());
    }
}
