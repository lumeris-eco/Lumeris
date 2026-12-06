//! Bounty Hunter skill 2355: dashes onto the target and strikes it.
//! Registered ids: 2355.

use lumeris_db::global::AttackType;
use lumeris_map_core::combat::additions::{self, concrete::default_buff};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_map_core::events::MoveType;
use lumeris_map_core::world::movement::{MoveKind, move_actor};
use lumeris_skill::prelude::*;

use super::slash::{at, weapon_element};

const LIFETIME: [i32; 6] = [0, 1000, 1250, 1500, 1750, 2000];

/// -30 while "StrikeBlow" is on the caster.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if additions::has(w, s, "StrikeBlow") { -30 } else { 0 }
}

/// Puts the "StrikeBlow" buff on the caster for `LIFETIME[lv]` ms; attack type SLASH; dashes to `d` (`MoveKind::Start`,
/// speed 20000, `MoveType::BATTLE_MOTION`, also sent to the caster); one physical attack with the weapon element at
/// `1+0.3*lv`. RNG: [`physical_attack_1` draws].
// security: `try_cast` has no target check, so the dash and the hit need a valid attack target; otherwise the caster
// would dash into and hit any actor the client names (itself, a friendly PC outside PvP).
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let life = at(&LIFETIME, lv).unwrap_or(0);
    additions::apply(w, s, default_buff(arg.skill.clone(), "StrikeBlow", life));
    arg.attack_type = AttackType::Slash as u8;
    let factor = 1.0f32 + 0.3f32 * f32::from(lv);
    if !check_valid_attack_target(w, s, d) {
        return;
    }
    let (Some((x, y)), Some(dir)) = (w.resolve(d).map(|a| (a.actor.x, a.actor.y)), w.resolve(s).map(|a| a.actor.dir))
    else {
        return;
    };
    move_actor(w, MoveKind::Start, s, [x, y, 0], dir, 20000, true, MoveType::BATTLE_MOTION);
    let element = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, element, factor);
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;
    use lumeris_skill::prelude::*;

    /// lv 1: buff 1000 ms on the caster, dash onto the mob, physical attack at factor 1.3; a second cast is refused
    /// (-30).
    #[test]
    fn strike_blow_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(phys1());
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(fx.cast(entry(2355), pc, mob, 1), 0);
        fx.rng_args();
        assert_eq!(fx.trace(), [Tr::Apply { name: "StrikeBlow".into(), target: pc, life: 1000 }, phys_tr(1, 1.3, 1)]);
        assert_eq!(fx.t.w.actor(pc).map(|a| (a.x, a.y)), Ok(MOB_POS));
        assert_eq!(fx.cast(entry(2355), pc, mob, 1), -30);
    }

    /// A self target gets the buff but no dash and no hit.
    #[test]
    fn strike_blow_self_target_is_not_attacked() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(fx.cast(entry(2355), pc, pc, 1), 0);
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.trace(), [Tr::Apply { name: "StrikeBlow".into(), target: pc, life: 1000 }]);
        assert_eq!(fx.t.w.actor(pc).map(|a| (a.x, a.y)), Ok(PC_POS));
    }
}
