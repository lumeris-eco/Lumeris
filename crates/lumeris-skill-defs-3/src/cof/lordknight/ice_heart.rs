//! Ice Heart: the Lord Knight leaps onto a healer near its target, stuns and blasts it.
//! Registered ids: 20011.

use lumeris_db::actor::Actor;
use lumeris_db::global::PcJob;
use lumeris_map_core::combat::additions::{self, concrete::stun};
use lumeris_map_core::combat::damage::magic_attack_1;
use lumeris_map_core::events::MoveType;
use lumeris_map_core::world::movement::{MoveKind, move_actor};
use lumeris_skill::kit::area::targets;
use lumeris_skill::mob_ai::{hate, hate_mut, set_next_surely_skill};
use lumeris_skill::prelude::*;

/// Does nothing before the cast.
pub fn before_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _lv: u8) {}

/// `ec` = the last valid VATES/DRUID/CARDINAL/BARD PC within 3000 of `d`, else `d` when it is a PC; a plain mob
/// caster sets `hate[ec] = hate[d] + 500` and its next skill to 20012; the caster jumps to `ec` (`move_actor(Start,
/// s, ec, 20000, 20000, true, RUN)`), `ec` gets `stun` for 5000 ms and a neutral magic attack (x3.0).
/// RNG: the magic attack draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let mut ec = None;
    for acs in targets(w, s, d, 3000, false) {
        if w.pc(acs).is_ok_and(|p| matches!(p.job, PcJob::VATES | PcJob::DRUID | PcJob::CARDINAL | PcJob::BARD)) {
            ec = Some(acs);
        }
    }
    let ec_char = ec.and_then(|k| w.pc(k).ok()).map_or(0, |p| p.char_id.0);
    if w.pc(d).is_ok() && ec_char == 0 {
        ec = Some(d);
    }
    // with no healer and a non-PC `d` there is no target: nothing happens (no hate, jump or stun on a blank PC)
    let Some(ec) = ec else { return };
    if w.resolve(s).is_some_and(|a| matches!(&a.actor, Actor::Mob(m) if !m.another)) {
        // a `d` missing from the hate table counts as 0
        let v = hate(w, s).and_then(|h| h.get(&d.id).copied()).unwrap_or(0).wrapping_add(500);
        if let Some(h) = hate_mut(w, s) {
            h.insert(ec.id, v);
        }
        set_next_surely_skill(w, s, 20012);
    }
    let Some((x, y)) = w.resolve(ec).map(|a| (a.actor.x, a.actor.y)) else { return };
    move_actor(w, MoveKind::Start, s, [x, y, 0], 20000, 20000, true, MoveType::RUN);
    let b = stun(w, arg.skill.clone(), ec, 5000);
    additions::apply(w, ec, b);
    magic_attack_1(w, s, ec, arg, Element::Neutral, 3.0);
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::hooks::SpawnAi;
    use lumeris_skill::mob_ai::{events::init_spawned, obj};
    use lumeris_skill::testkit::{PC_POS, SkillFixture};

    use super::*;
    use crate::sunflower::passive_str::tests::{run, tr};

    fn with_ai(fx: &mut SkillFixture) {
        let mob = fx.mob;
        init_spawned(&mut fx.t.w, mob, SpawnAi::default());
    }

    /// d = PC (no healer around): hate[PC] = 100 + 500, next skill 20012, the boss jumps onto the PC, stun, magic
    /// attack.
    #[test]
    fn ice_heart_trace() {
        let mut fx = SkillFixture::new();
        with_ai(&mut fx);
        let (pc, mob) = (fx.pc, fx.mob);
        if let Some(h) = hate_mut(&mut fx.t.w, mob) {
            h.insert(pc.id, 100);
        }
        // the fixture PC has not been sent the mob yet; its APPEAR would fail and abort the move
        if let Ok(p) = fx.t.w.actor_mut(pc) {
            p.visible_actors.push(mob.id);
        }
        fx.script([0, 3500]);
        run(&mut fx, 20011, mob, pc, 1);
        assert_eq!(
            tr(&mut fx),
            [Tr::Apply { name: "Stun".into(), target: pc, life: 5000 }, Tr::Magic { n: 1, element: Element::Neutral as u8, k: 3.0 }]
        );
        assert_eq!(hate(&fx.t.w, mob).and_then(|h| h.get(&pc.id).copied()), Some(600));
        assert_eq!(obj(&fx.t.w, mob).map(|o| o.next_surely_skill_id), Some(20012));
        assert_eq!(fx.t.w.actor(mob).map(|a| (a.x, a.y)), Ok(PC_POS));
        assert_eq!(fx.rng_args(), [(0, 0), (0, 3500)], "matk, armor_worn");
    }

    /// A `d` missing from the hate table counts as 0 (hate 500).
    #[test]
    fn ice_heart_edge_missing_hate() {
        let mut fx = SkillFixture::new();
        with_ai(&mut fx);
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script([0, 3500]);
        run(&mut fx, 20011, mob, pc, 1);
        assert_eq!(hate(&fx.t.w, mob).and_then(|h| h.get(&pc.id).copied()), Some(500));
    }

    /// No healer and a non-PC `d`: nothing happens.
    #[test]
    fn ice_heart_edge_blank_target() {
        let mut fx = SkillFixture::new();
        with_ai(&mut fx);
        fx.script([]);
        let (mob, partner) = (fx.mob, fx.partner);
        run(&mut fx, 20011, mob, partner, 1);
        assert!(tr(&mut fx).is_empty());
        assert_eq!(hate(&fx.t.w, mob).map(|h| h.len()), Some(0));
    }

    /// A CARDINAL PC near d is picked instead of d.
    #[test]
    fn ice_heart_picks_healer() {
        let mut fx = SkillFixture::new();
        with_ai(&mut fx);
        let (mob, partner) = (fx.mob, fx.partner);
        let (_, healer) = fx.t.add_pc(lumeris_map_core::testkit::FIXTURE_MAP, 10050, 10250);
        if let Ok(p) = fx.t.w.pc_mut(healer) {
            (p.job, p.hp, p.max_hp, p.invisible, p.char_id) = (PcJob::CARDINAL, 1000, 1000, false, 77.into());
        }
        fx.script([0, 3500]);
        run(&mut fx, 20011, mob, partner, 1);
        assert!(tr(&mut fx).contains(&Tr::Apply { name: "Stun".into(), target: healer, life: 5000 }));
    }
}
