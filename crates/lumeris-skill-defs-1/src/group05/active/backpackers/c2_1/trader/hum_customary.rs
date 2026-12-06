//! Trader skill: the PC pays gold and its human pet casts 6401 at the target.
//! Registered ids: 6400.

use lumeris_map_core::combat::skill_util::{check_mob_type, get_pet};
use lumeris_map_core::hooks::hooks;
use lumeris_skill::prelude::*;

use crate::group05::active::backpackers::c2_1::blacksmith::pet_attack::pet_ai;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Needs a HUMAN pet; the PC pays `30 * lv` gold, then the pet casts 6401 at `d`. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, _arg: &mut SkillArg, lv: u8) {
    pay_and_cast(w, s, d, lv, 30 * i64::from(lv), 6401);
}

/// The body shared with `hum_additional`: pay `money`, then the pet casts `skill` at `d`.
// a ridden pet has no AI; the AI is checked before paying, so a ridden pet never costs gold
pub(crate) fn pay_and_cast(w: &mut World, s: ActorKey, d: ActorKey, lv: u8, money: i64, skill: u32) {
    let Some(pet) = get_pet(w, s) else { return };
    if !w.resolve(pet).is_some_and(|m| check_mob_type(&m.actor, "HUMAN")) {
        return;
    }
    let Some(ai) = pet_ai(w, Some(pet)) else { return };
    // security: the target is resolved before paying, so a vanished target never costs gold
    let Some((x, y)) = w.resolve(d).map(|m| (m.actor.x, m.actor.y)) else { return };
    let Ok(pc) = w.pc_mut(s) else { return };
    if pc.gold() < money {
        return;
    }
    pc.set_gold(pc.gold() - money);
    (hooks().ai.cast_skill)(w, ai, skill, lv, d.id.0, x, y);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    /// Without a pet no gold is taken.
    #[test]
    fn hum_customary_without_pet() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        let gold = fx.t.w.pc(pc).map(|p| p.gold()).ok();
        assert_eq!(cast(&mut fx, 6400, pc, mob, 1).0, 0);
        assert_eq!(fx.t.w.pc(pc).map(|p| p.gold()).ok(), gold);
        assert!(fx.trace().is_empty());
        assert!(fx.rng_args().is_empty());
        fx.check_clean("6400 lv1");
    }

    /// A HUMAN pet of the fixture PC, which holds 1000 gold.
    fn human_pet(fx: &mut SkillFixture, ride: bool) {
        use std::sync::Arc;

        use lumeris_db::actor::{Actor, ActorMob, ActorPet};
        use lumeris_db::mob::MobType;
        use lumeris_db::mob::data::MobData;
        use lumeris_map_core::testkit::FIXTURE_MAP;
        use lumeris_map_core::world::HandlerKind;
        use lumeris_map_core::world::actors::{current_key, insert_actor, register_actor};

        let pc = fx.pc;
        let data = MobData { mob_type: MobType::HUMAN, ..MobData::default() };
        let pet = ActorPet { base: ActorMob { base_data: Some(Arc::new(data)), ..ActorMob::default() }, ride, ..ActorPet::default() };
        let mut a = Actor::Pet(Box::new(pet));
        (a.map_id, a.hp) = (FIXTURE_MAP, 1);
        let w = &mut fx.t.w;
        let k = insert_actor(w, a, HandlerKind::Mob);
        register_actor(w, k, FIXTURE_MAP);
        let k = current_key(w, k).unwrap_or(k);
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            p.pet = Some(k);
            p.set_gold(1000);
        }
    }

    /// A ridden HUMAN pet has no AI: nothing is cast and the gold stays.
    #[test]
    fn hum_customary_ridden_pet_keeps_gold() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        human_pet(&mut fx, true);
        cast(&mut fx, 6400, pc, mob, 1);
        assert_eq!(fx.t.w.pc(pc).map(|p| p.gold()).ok(), Some(1000));
    }

    /// security: a target that is gone costs no gold.
    #[test]
    fn hum_customary_gone_target_keeps_gold() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        human_pet(&mut fx, false);
        lumeris_map_core::world::actors::drop_actor(&mut fx.t.w, mob);
        let e = entry(6400);
        let mut a = arg(&fx, 6400, 1, pc, pc);
        fx.t.step(|w| (e.proc)(w, pc, mob, &mut a, 1));
        assert_eq!(fx.t.w.pc(pc).map(|p| p.gold()).ok(), Some(1000));
    }
}
