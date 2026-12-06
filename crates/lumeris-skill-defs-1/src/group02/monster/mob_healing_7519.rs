//! Monster skill Mob Healing: heals the most damaged mob nearby.
//! Registered ids: 7519.
//!
//! Also holds the heal body that skill 7520 shares.

use lumeris_db::global::ActorType;
use lumeris_map_core::combat::damage::{DefType, magic_attack_4};
use lumeris_map_core::combat::skill_util::check_mob_type;
use lumeris_skill::kit::area::area;
use lumeris_skill::prelude::*;

/// `hp / max_hp` as u32 integer division: 1 at full HP, 0 when damaged; `None` when `max_hp` is 0.
fn ratio(w: &World, a: ActorKey) -> Option<u32> {
    let x = &w.resolve(a)?.actor;
    x.hp.checked_div(x.max_hp)
}

/// Factor `boss` for a boss caster, else `normal`. The target is the caster unless a mob within 500 of it has a
/// lower ratio (the first such mob wins); then `magic_attack_4(s, best, IgnoreAll, Holy, f)` (a negative factor
/// heals). RNG: only the magic attack draws.
// intentional: the ratio is integer division, so every damaged mob ties at 0 and the target choice is coarse
// security: a `max_hp` of 0 stops the skill instead of panicking on a division by zero
pub(crate) fn heal(w: &mut World, s: ActorKey, arg: &mut SkillArg, boss: f32, normal: f32) {
    let Some(sa) = w.resolve(s) else { return };
    let f = if check_mob_type(&sa.actor, "boss") { boss } else { normal };
    let mut best = s;
    for a in area(w, s, 500, false) {
        if w.resolve(a).is_none_or(|x| x.actor.actor_type() != ActorType::Mob) {
            continue;
        }
        let (Some(ra), Some(rb)) = (ratio(w, a), ratio(w, best)) else { return };
        if ra < rb {
            best = a;
        }
    }
    magic_attack_4(w, s, best, arg, DefType::IgnoreAll, Element::Holy, f);
}

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `heal` with factor -14.3 for a boss, else -1.43. RNG: only the magic attack draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    heal(w, s, arg, -14.3, -1.43);
}

#[cfg(test)]
pub(crate) mod tests {
    use lumeris_db::actor::Actor;
    use lumeris_map_core::world::HandlerKind;
    use lumeris_map_core::world::actors::{current_key, insert_actor, register_actor};
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group02::global::passive::max_hp_up::tests::run;

    /// A second visible mob next to the fixture mob with `hp` of 1000.
    fn mob2(fx: &mut SkillFixture, hp: u32) -> ActorKey {
        let mut a = Actor::Mob(Box::default());
        (a.map_id, a.x, a.y, a.hp, a.max_hp) = (lumeris_map_core::testkit::FIXTURE_MAP, 10250, 10050, hp, 1000);
        let k = insert_actor(&mut fx.t.w, a, HandlerKind::Mob);
        register_actor(&mut fx.t.w, k, lumeris_map_core::testkit::FIXTURE_MAP);
        let k = current_key(&fx.t.w, k).unwrap_or(k);
        if let Ok(a) = fx.t.w.actor_mut(k) {
            a.invisible = false;
        }
        k
    }

    fn set_hp(fx: &mut SkillFixture, k: ActorKey, hp: u32) {
        if let Ok(a) = fx.t.w.actor_mut(k) {
            a.hp = hp;
        }
    }

    /// Runs `id` from the fixture mob (HP `caster_hp`) with a second mob at `other_hp`; returns (other, target, trace).
    pub(crate) fn heal_case(id: u32, caster_hp: u32, other_hp: u32) -> (ActorKey, ActorKey, Vec<Tr>) {
        let mut fx = SkillFixture::new();
        let m2 = mob2(&mut fx, other_hp);
        let mob = fx.mob;
        set_hp(&mut fx, mob, caster_hp);
        fx.script([0]);
        let arg = run(&mut fx, id, mob, mob, 1);
        assert_eq!(fx.rng_args(), [(0, 0)]);
        let tr = fx.trace().into_iter().filter(|t| !matches!(t, Tr::Remove { .. })).collect();
        fx.check_clean(&id.to_string());
        (m2, arg.affected_actors.first().copied().unwrap_or(mob), tr)
    }

    /// Caster at full HP, the other mob damaged: the other mob is healed with Holy k -1.43.
    #[test]
    fn mob_healing_trace() {
        let (m2, target, tr) = heal_case(7519, 1000, 500);
        assert_eq!(target, m2);
        assert_eq!(tr, [Tr::Magic { n: 1, element: Element::Holy as u8, k: -1.43 }]);
    }

    /// Integer ratio: the caster at 999/1000 and the other mob at 1/1000 both have ratio 0, so the caster heals
    /// itself, not the lower mob.
    #[test]
    fn mob_healing_edge_integer_ratio() {
        let (m2, target, _) = heal_case(7519, 999, 1);
        assert_ne!(target, m2);
    }

    /// A `max_hp` of 0 stops the skill: no heal, no division by zero, no panic.
    #[test]
    fn mob_healing_zero_max_hp_stops() {
        let mut fx = SkillFixture::new();
        let m2 = mob2(&mut fx, 0);
        if let Ok(a) = fx.t.w.actor_mut(m2) {
            a.max_hp = 0;
        }
        fx.script([]);
        let mob = fx.mob;
        run(&mut fx, 7519, mob, mob, 1);
        assert!(!fx.trace().iter().any(|t| matches!(t, Tr::Magic { .. })));
    }
}
