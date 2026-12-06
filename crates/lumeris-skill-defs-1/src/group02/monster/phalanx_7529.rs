//! Monster skill Phalanx: may stiffen everyone around the caster, then a physical hit.
//! Registered ids: 7529.
//!
//! Also holds the area-strike body that skills 7530 and 7531 share.

use lumeris_db::global::AttackType;
use lumeris_map_core::combat::additions::concrete::stiff;
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill_util::DefaultAdditions;
use lumeris_skill::kit::area::targets;
use lumeris_skill::prelude::*;

use super::poison_7500::{Make, roll};

/// BLOW; for each valid target within `r` of the caster, in area order, a 30% `kind` roll applies `make` for
/// 5000 ms; then `physical_attack_2` on all of them with the caster's `weapon_element()`, factor 1.1.
/// RNG: one roll per target, then the physical attack draws.
pub(crate) fn area_strike(w: &mut World, s: ActorKey, arg: &mut SkillArg, r: i16, kind: DefaultAdditions, make: Make) {
    arg.attack_type = AttackType::Blow as u8;
    let Ok(e) = w.actor(s).map(|a| a.weapon_element()) else { return };
    let list = targets(w, s, s, r, false);
    for &t in &list {
        // status roll
        roll(w, s, t, arg, kind, 30, make, 5000);
    }
    physical_attack_2(w, s, &list, arg, e, 1.1);
}

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `area_strike` with radius 200 and `Stiff`. RNG: one status roll per target, then the physical attack draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    area_strike(w, s, arg, 200, DefaultAdditions::Stiff, stiff);
}

#[cfg(test)]
pub(crate) mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group02::global::passive::max_hp_up::tests::run;
    use crate::group02::monster::poison_7500::tests::PA;

    /// Mob caster: PC and partner around it. `rolls` are the two per-target draws (area order PC, partner), then a
    /// physical attack on each (crit/hit/avoid → Avoid; a partner has no guard roll). Returns fixture and trace.
    pub(crate) fn mob_area(id: u32, rolls: &[i32], d: Option<ActorKey>) -> (SkillFixture, Vec<Tr>) {
        let mut fx = SkillFixture::new();
        fx.script(rolls.iter().copied().chain(PA).chain(PA));
        let (pc, mob) = (fx.pc, fx.mob);
        run(&mut fx, id, mob, d.unwrap_or(pc), 1);
        let tr = fx.trace().into_iter().filter(|t| !matches!(t, Tr::Area { .. } | Tr::Remove { .. })).collect();
        fx.check_clean(&id.to_string());
        (fx, tr)
    }

    /// Roll 29 < 30 on the PC → `name`; 30 on the partner → nothing; then one physical attack over both, BLOW.
    pub(crate) fn area_strike_case(id: u32, name: &str) {
        let (fx, tr) = mob_area(id, &[29, 30], None);
        assert_eq!(
            tr,
            [
                Tr::Apply { name: name.into(), target: fx.pc, life: 5000 },
                Tr::Phys { n: 2, element: 0, atk_bonus: 1.1, def_type: 0, overload: 2 },
            ]
        );
        assert_eq!(&fx.rng_args()[..2], [(0, 99), (0, 99)]);
    }

    #[test]
    fn phalanx_trace() {
        area_strike_case(7529, "Stiff");
    }
}
