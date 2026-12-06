//! Partner skill 15421: most things burn, a fire weapon enchant on the partner or its owner.
//! Registered ids: 15421.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

use super::partner_support_skills::common::{bc, is_partner, live, owner, set_flag};

const WEAPONS: [&str; 6] = ["FireWeapon", "WaterWeapon", "WindWeapon", "EarthWeapon", "DarkWeapon", "HolyWeapon"];
const BITS: [BuffFlag; 6] = [
    BuffFlag::WeaponDarkElementUp,
    BuffFlag::WeaponEarthElementUp,
    BuffFlag::WeaponFireElementUp,
    BuffFlag::WeaponHolyElementUp,
    BuffFlag::WeaponWaterElementUp,
    BuffFlag::WeaponWindElementUp,
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// A partner caster picks itself (1) or its owner (2); "YugenKeiyaku" → nothing; drop the six element-weapon
/// buffs and bits; `default_buff("FireWeapon", 50000)`. RNG: `w.rnd(1, 2)` (partner caster only).
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let mut t = d;
    if is_partner(w, s) {
        // target roll
        // the draw is inclusive, so 2 picks the owner
        t = match w.rnd(1, 2) {
            2 => match owner(w, s) {
                Some(o) => o,
                // an owner that cannot be resolved: nothing happens
                None => return,
            },
            _ => s,
        };
    }
    if !live(w, t) || additions::has(w, t, "YugenKeiyaku") {
        return;
    }
    for n in WEAPONS {
        if additions::has(w, t, n) {
            additions::remove(w, t, n);
        }
    }
    for b in BITS {
        set_flag(w, t, b, false);
    }
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, t, default_buff(arg.skill.clone(), "FireWeapon", 50000, 50000, beh));
}

fn fire(w: &mut World, a: ActorKey, v: i32) {
    if let Ok(x) = w.actor_mut(a) {
        let e = &mut x.status.attack_elements_skill[Element::Fire];
        *e = e.wrapping_add(v);
    }
}

/// Buff start: fire weapon element +30 (stored), fire weapon icon on.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    c.set_var("ElementWeapon", 30);
    fire(w, a, 30);
    set_flag(w, a, BuffFlag::WeaponFireElementUp, true);
    bc(w, a, true);
}

/// Buff end: also ends "YugenKeiyaku", takes the fire element back, icon off.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    if additions::has(w, a, "YugenKeiyaku") {
        additions::remove(w, a, "YugenKeiyaku");
    }
    fire(w, a, c.var("ElementWeapon").wrapping_neg());
    set_flag(w, a, BuffFlag::WeaponFireElementUp, false);
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group04::partner::partner_support_skills::common::{fcast, flag, set_owner};

    /// Draw 1: the partner enchants itself.
    #[test]
    fn most_things_burn_self() {
        let mut fx = SkillFixture::new();
        fx.script([1]);
        fcast!(fx, 15421, partner, mob, 1);
        assert_eq!(fx.rng_args(), [(1, 2)]);
        let pa = fx.partner;
        assert_eq!(fx.trace(), [Tr::Apply { name: "FireWeapon".into(), target: pa, life: 50000 }]);
        assert_eq!(fx.t.w.actor(pa).unwrap().status.attack_elements_skill[Element::Fire], 30);
        assert!(flag(&fx.t.w, pa, BuffFlag::WeaponFireElementUp));
    }

    /// Draw 2 (the draw is inclusive): the owner gets it.
    #[test]
    fn most_things_burn_owner() {
        let mut fx = SkillFixture::new();
        set_owner(&mut fx);
        fx.script([2]);
        fcast!(fx, 15421, partner, mob, 1);
        assert_eq!(fx.trace(), [Tr::Apply { name: "FireWeapon".into(), target: fx.pc, life: 50000 }]);
    }

    /// Draw 2 with no resolvable owner: nothing happens.
    #[test]
    fn most_things_burn_no_owner() {
        let mut fx = SkillFixture::new();
        fx.script([2]);
        fcast!(fx, 15421, partner, mob, 1);
        assert!(fx.trace().is_empty());
    }

    /// A non-partner caster draws nothing and enchants d.
    #[test]
    fn most_things_burn_pc_caster() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        fcast!(fx, 15421, pc, pc, 1);
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.trace(), [Tr::Apply { name: "FireWeapon".into(), target: fx.pc, life: 50000 }]);
    }
}
