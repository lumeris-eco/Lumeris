//! Marionest skill 2335: Mario Earth Water, and the area attack shared by the four marionette element skills.
//! Registered ids: 2335.

use lumeris_db::global::ActorType;
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::combat::skill_util::{SkillList, lvmax};
use lumeris_skill::kit::area::{area, targets};
use lumeris_skill::prelude::*;

use crate::group06::active::backpackers::c2_2::gambler::skill_break::dual_has;

fn marionette_id(w: &World, a: ActorKey) -> Option<u32> {
    w.pc(a).ok().and_then(|p| p.marionette.as_ref()).map(|m| m.id)
}

/// The four marionette element AoEs: `factor = 0.4 + 0.1 * lv`; a caster with skill 981 and any PC within 400 whose
/// marionette is `partner` → `+ 1.2 + 0.7 * lv(981)`; the caster's own marionette `own` → `+ 2.0 + 0.1 * lv`; then
/// one `magic_attack_6` with Earth over the valid targets within 400 of the caster. RNG: [`magic_attack_6` draws].
pub(crate) fn mario_aoe(w: &mut World, s: ActorKey, arg: &mut SkillArg, lv: u8, partner: u32, own: u32) {
    let l = f32::from(lv);
    let mut factor = 0.4f32 + 0.1f32 * l;
    if let Ok(pc) = w.pc(s) {
        let combo = (pc.skills2_2.contains_key(&981) || dual_has(pc, 981)).then(|| lvmax(pc, 981, &[SkillList::Skills2_2]));
        if let Some(c) = combo
            && area(w, s, 400, false)
                .into_iter()
                .any(|a| w.resolve(a).is_some_and(|x| x.actor.actor_type() == ActorType::Pc) && marionette_id(w, a) == Some(partner))
        {
            factor += 1.2f32 + 0.7f32 * f32::from(c);
        }
        if marionette_id(w, s) == Some(own) {
            factor += 2.0f32 + 0.1f32 * l;
        }
    }
    let list = targets(w, s, s, 400, false);
    // intentional: all four skills hit with Earth whatever their name says; the client shows Earth damage
    magic_attack_6(w, s, &list, arg, Element::Earth, factor);
}

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Partner Fishman 10019400, own Mandragora 10019200. RNG: [`magic_attack_6` draws].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    mario_aoe(w, s, arg, lv, 10019400, 10019200);
}

#[cfg(test)]
pub(crate) mod tests {
    use lumeris_db::marionette::Marionette;
    use lumeris_db::skill::Skill;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::{MAG, entry};

    pub(crate) fn set_marionette(fx: &mut SkillFixture, id: u32) {
        let pc = fx.pc;
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            p.marionette = Some(Marionette { id, ..Marionette::default() });
        }
    }

    /// Runs `id` at `lv` from the fixture PC and returns the Magic factor of the trace.
    pub(crate) fn cast_factor(fx: &mut SkillFixture, id: u32, lv: u8) -> Option<f32> {
        fx.script(MAG);
        let (pc, mob, e) = (fx.pc, fx.mob, entry(id));
        let mut arg = fx.arg(id, lv, pc, mob);
        fx.t.step(|w| (e.proc)(w, pc, mob, &mut arg, lv));
        fx.rng_args();
        fx.trace().into_iter().find_map(|t| match t {
            Tr::Magic { n: 1, element, k } if element == Element::Earth as u8 => Some(k),
            _ => None,
        })
    }

    /// lv 1, no marionette: 0.5 Earth on the mob.
    #[test]
    fn mario_earth_water_lv1_trace() {
        let mut fx = SkillFixture::new();
        assert_eq!(cast_factor(&mut fx, 2335, 1), Some(0.4f32 + 0.1f32));
        fx.check_clean("2335");
    }

    /// All four marionette element skills (2332, 2333, 2334 and 2335) hit with Earth.
    #[test]
    fn mario_all_four_use_earth() {
        for id in [2332, 2333, 2334, 2335] {
            let mut fx = SkillFixture::new();
            assert!(cast_factor(&mut fx, id, 1).is_some(), "{id}");
        }
    }

    /// Caster with 981 lv 2 and another PC nearby with a Fishman: +1.2+0.7*2.
    #[test]
    fn mario_earth_water_partner_combo() {
        use lumeris_db::actor::{Actor, ActorPc};
        use lumeris_map_core::testkit::FIXTURE_MAP;
        use lumeris_map_core::world::HandlerKind;
        use lumeris_map_core::world::actors::{insert_actor, register_actor};

        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        let (x, y) = fx.t.w.actor(pc).map(|a| (a.x, a.y)).unwrap_or_default();
        let mut other = ActorPc::default();
        other.marionette = Some(Marionette { id: 10019400, ..Marionette::default() });
        (other.map_id, other.x, other.y, other.hp) = (FIXTURE_MAP, x, y + 100, 100);
        let k = insert_actor(&mut fx.t.w, Actor::Pc(Box::new(other)), HandlerKind::Pc(None));
        register_actor(&mut fx.t.w, k, FIXTURE_MAP);
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            p.skills2_2.insert(981, Skill { level: 2, ..Skill::default() });
        }
        assert_eq!(cast_factor(&mut fx, 2335, 1), Some(0.4f32 + 0.1f32 + (1.2f32 + 0.7f32 * 2.0)));
    }

    /// Own Mandragora: +2.1; the caster is its own "other PC" in the area scan only if included (it is not), so a
    /// caster with 981 and a Fishman gets no combo from itself.
    #[test]
    fn mario_earth_water_own_marionette() {
        let mut fx = SkillFixture::new();
        set_marionette(&mut fx, 10019200);
        let pc = fx.pc;
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            p.skills2_2.insert(981, Skill { level: 3, ..Skill::default() });
        }
        assert_eq!(cast_factor(&mut fx, 2335, 1), Some(0.4f32 + 0.1f32 + (2.0f32 + 0.1f32)));
        let mut fx = SkillFixture::new();
        set_marionette(&mut fx, 10019400);
        assert_eq!(cast_factor(&mut fx, 2335, 1), Some(0.4f32 + 0.1f32));
    }
}
