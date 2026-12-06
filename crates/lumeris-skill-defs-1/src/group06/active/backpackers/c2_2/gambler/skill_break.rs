//! Gambler skill: skill break (single physical hit); also holds helpers shared by this group.
//! Registered ids: 2376.

use lumeris_db::actor::ActorPc;
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `physical_attack_1` on `d` with the weapon element, factor 1.0. RNG: [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let element = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, element, 1f32);
}

pub(crate) use lumeris_skill::kit::common::{is_boss as is_boss_mob, weapon_element};

/// Whether the PC's dual-job skill list holds `id`.
pub(crate) fn dual_has(pc: &ActorPc, id: u32) -> bool {
    pc.dual_job_skills.iter().any(|s| s.id() == id)
}

/// Test helpers shared by the files of this group.
#[cfg(test)]
pub(crate) mod testutil {
    use lumeris_skill::registry::SkillEntry;

    use crate::group06::reg::ROWS;

    pub(crate) fn entry(id: u32) -> &'static SkillEntry {
        ROWS.iter().find(|e| e.id == id).expect("registered")
    }

    /// `SkillFixture::cast` with `arg.skill.level` forced to `lv` (the fixture has no skill data).
    pub(crate) fn cast_lv(fx: &mut lumeris_skill::testkit::SkillFixture, id: u32, s: ActorKey, d: ActorKey, lv: u8) -> i32 {
        let e = entry(id);
        let mut arg = fx.arg(id, lv, s, d);
        arg.skill = Some(lumeris_db::skill::Skill { level: lv, ..arg.skill.unwrap_or_default() });
        fx.t.step(|w| {
            let r = (e.try_cast)(w, s, Some(d), &mut arg);
            if r == 0 {
                (e.proc)(w, s, d, &mut arg, lv);
            }
            r
        })
    }

    /// One PC→mob physical attack hit on the fixture, in draw order: hit/avoid/crit/guard, atk, weapon wear.
    pub(crate) const PHYS: [i32; 6] = [6, 10, 40, 17, 0, 6000];
    /// One PC→mob magic attack entry on the fixture: matk `rnd(0, 0)`, weapon wear.
    pub(crate) const MAG: [i32; 2] = [0, 6000];

    /// `n` physical attack entries.
    pub(crate) fn phys(n: usize) -> Vec<i32> {
        PHYS.repeat(n)
    }

    /// A visible mob with 1000 HP at a 16-bit position of the fixture map.
    pub(crate) fn mob_at(w: &mut World, x: i16, y: i16) -> ActorKey {
        let mut a = Actor::Mob(Box::default());
        a.map_id = FIXTURE_MAP;
        a.x = x;
        a.y = y;
        a.hp = 1000;
        a.max_hp = 1000;
        let k = insert_actor(w, a, HandlerKind::Mob);
        register_actor(w, k, FIXTURE_MAP);
        let k = current_key(w, k).unwrap_or(k);
        if let Ok(a) = w.actor_mut(k) {
            a.invisible = false;
        }
        k
    }

    use lumeris_db::actor::Actor;
    use lumeris_db::ids::ActorKey;
    use lumeris_map_core::testkit::FIXTURE_MAP;
    use lumeris_map_core::world::actors::{current_key, insert_actor, register_actor};
    use lumeris_map_core::world::{HandlerKind, World};
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::testutil::{PHYS, entry};
    use super::*;

    /// `physical_attack_1(d, Neutral, 1.0)` at any level.
    #[test]
    fn skill_break_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS);
        assert_eq!(fx.cast(entry(2376), fx.pc, fx.mob, 1), 0);
        fx.rng_args();
        assert_eq!(fx.trace(), [Tr::Phys { n: 1, element: Element::Neutral as u8, atk_bonus: 1.0, def_type: 0, overload: 1 }]);
        fx.check_clean("2376");
    }
}
