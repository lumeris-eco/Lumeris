//! Force Master skill 3383: Decrease Shield, a timed body-element buff on an ally or an enemy, depending on the level.
//!
//! Also holds the cast check and proc shared with Decrease Weapon.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, BehFn, FnBehavior};
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

use super::force_master::{bc, flag, self_effect};

/// The cast check of Decrease Shield and Decrease Weapon. Levels 2 and 4 need an attackable target. Other levels need
/// an ally: the caster itself passes; when both are PCs in parties, a dead target gives -11, a possessing one -4 and
/// the same party passes; anything else gives -12.
pub(crate) fn decrease_try_cast(w: &World, s: ActorKey, d: Option<ActorKey>, arg: &SkillArg) -> i32 {
    let Some(d) = d else { return -12 };
    let level = arg.skill.as_ref().map_or(0, |k| k.level);
    let attackable = check_valid_attack_target(w, s, d);
    if level == 2 || level == 4 {
        return if attackable { 0 } else { -12 };
    }
    if attackable {
        return -12;
    }
    if s.id == d.id {
        return 0;
    }
    let (Ok(sp), Ok(dp)) = (w.pc(s), w.pc(d)) else { return -12 };
    let (Some(sparty), Some(dparty)) = (sp.party_id, dp.party_id) else { return -12 };
    if dp.buff.test(BuffFlag::Dead) {
        -11
    } else if dp.possession_target != 0 {
        -4
    } else if sparty == dparty {
        0
    } else {
        -12
    }
}

/// The shared proc: `default_buff(name, 40000 + 40000 * lv)` on `d`; shows `effect` on a self-cast.
#[allow(clippy::too_many_arguments)]
pub(crate) fn decrease_proc(
    w: &mut World,
    s: ActorKey,
    d: ActorKey,
    arg: &SkillArg,
    lv: u8,
    name: &str,
    effect: u32,
    start: BehFn,
    end: BehFn,
) {
    let life = 40_000 + 40_000 * i32::from(lv);
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, d, default_buff(arg.skill.clone(), name, life, life, beh));
    self_effect(w, s, d, effect);
}

/// See [`decrease_try_cast`].
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    decrease_try_cast(w, s, d, arg)
}

/// Buff `"DecreaseShield"`, effect 4294. RNG: none.
// intentional: the enemy levels put an "Up" icon flag on the enemy; the client shows it that way
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    decrease_proc(w, s, d, arg, lv, "DecreaseShield", 4294, start, end);
}

/// Sets `BodyNatureElementUp` (icon only; nothing on the server reads it).
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    flag(w, a, BuffFlag::BodyNatureElementUp, true);
    bc(w, a, true);
}

/// Clears `BodyNatureElementUp`.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    flag(w, a, BuffFlag::BodyNatureElementUp, false);
    bc(w, a, true);
}

#[cfg(test)]
pub(crate) mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::*;

    /// The cast-check table of both skills.
    pub(crate) fn check_try_cast(id: u32) {
        let mut fx = SkillFixture::new();
        let (pc, mob, partner) = (fx.pc, fx.mob, fx.partner);
        assert_eq!(tc(&mut fx, id, 2, pc, mob), 0, "enemy level on a mob");
        assert_eq!(tc(&mut fx, id, 4, pc, pc), -12, "enemy level on self");
        assert_eq!(tc(&mut fx, id, 1, pc, mob), -12, "ally level on a mob");
        assert_eq!(tc(&mut fx, id, 3, pc, pc), 0, "ally level on self");
        assert_eq!(tc(&mut fx, id, 5, pc, partner), -12, "ally level on a non-PC");
    }

    /// A self-cast at `lv`: buff of `40000+40000*lv` with `f` set; no draw.
    pub(crate) fn check_trace(id: u32, name: &str, f: BuffFlag) {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, id, 3, pc, pc), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: name.into(), target: pc, life: 160_000 }]);
        assert!(fx.rng_args().is_empty());
        assert!(fx.t.w.actor(pc).is_ok_and(|a| a.buff.test(f)));
        additions::remove(fx.w(), pc, name);
        assert!(fx.t.w.actor(pc).is_ok_and(|a| !a.buff.test(f)));
        fx.check_clean(name);
    }

    #[test]
    fn decrease_shield_try_cast() {
        check_try_cast(3383);
    }

    #[test]
    fn decrease_shield_lv3_trace() {
        check_trace(3383, "DecreaseShield", BuffFlag::BodyNatureElementUp);
    }
}
