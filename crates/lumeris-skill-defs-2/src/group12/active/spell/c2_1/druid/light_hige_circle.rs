//! Druid skill 3266: Light Hige Circle, holy damage on the undead mobs around the caster.
//! Registered ids: 3266.

use lumeris_db::global::ActorType;
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::combat::skill_util::check_mob_type;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `f = 2.3 + 0.2 * lv`, plus `0.5 + 0.5 * level` of Turn Undead (3078) when it is in the caster's first skill list;
/// every mob within 300 of the caster (itself excluded) whose type name contains "undead" (no validity check) takes
/// `magic_attack_6(Holy, f)`. RNG: [magic attack draws].
// a non-PC caster does nothing
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let Ok(turn) = w.pc(s).map(|p| p.skills.get(&3078).map(|k| k.level)) else { return };
    let mut factor = 2.3f32 + 0.2f32 * f32::from(lv);
    if let Some(t) = turn {
        factor += 0.5f32 + 0.5f32 * f32::from(t);
    }
    let list: Vec<_> = area::area(w, s, 300, false)
        .into_iter()
        .filter(|&a| w.resolve(a).is_some_and(|x| x.actor.actor_type() == ActorType::Mob && check_mob_type(&x.actor, "undead")))
        .collect();
    magic_attack_6(w, s, &list, arg, Element::Holy, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_db::mob::MobType;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    /// lv 1 with TurnUndead lv 2: an UNDEAD mob takes k 2.5 + 1.5 = 4.0.
    #[test]
    fn light_hige_circle_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        let data = lumeris_db::mob::MobData { mob_type: MobType::UNDEAD, ..Default::default() };
        fx.t.w.resolve_mut(mob).and_then(|a| a.actor.as_mob_mut()).expect("mob").base_data = Some(std::sync::Arc::new(data));
        if let Some(sk) = skill(3078, 2) {
            fx.t.w.pc_mut(pc).expect("pc").skills.insert(3078, sk);
        }
        assert_eq!(tc(&mut fx, 3266, 1, pc, Some(mob)), 0);
        fx.script(MAG);
        run(&mut fx, 3266, 1, pc, mob);
        fx.rng_args();
        assert_eq!(core(&mut fx), [mag(1, Element::Holy, 2.3f32 + 0.2f32 + (0.5f32 + 0.5f32 * 2.0))]);
    }

    /// A plain mob is skipped; a mob caster does nothing.
    #[test]
    fn light_hige_circle_filters() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script([]);
        run(&mut fx, 3266, 1, pc, mob);
        assert_eq!(core(&mut fx), [mag(0, Element::Holy, 2.5)]);
        run(&mut fx, 3266, 1, mob, pc);
        assert!(fx.trace().is_empty());
    }
}
