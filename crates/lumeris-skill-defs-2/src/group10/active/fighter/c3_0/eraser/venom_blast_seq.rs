//! Eraser skill 2542, the follow-up of Venom Blast: a delayed poison burst around the target.
//! Registered ids: 2542.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::HResult;
use lumeris_map_core::combat::additions::concrete::{poison, silence, slow_foot, stiff, stun};
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, SkillList, can_addition_apply_default, check_mob_type, check_valid_attack_target};
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_skill::kit::{Ticker, area, default_buff, ground};
use lumeris_skill::prelude::*;

use super::venom_blast::{POISON_MIST, known_lv};
use crate::group10::active::fighter::c2_2::gunner::fast_draw::weapon_element;
use crate::group10::active::fighter::c3_0::eraser::avoid_communion::{bc, flag};

const LISTS: &[SkillList] = POISON_MIST.1;

struct Seq {
    caster: ActorKey,
    placed: ActorKey,
    arg: SkillArg,
    factor: f32,
}

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Places an actor at `d`; one tick after 1000 ms; `factor = 2.0+0.5·lv`, plus `5.0+0.3·(poison mist level)` when the
/// caster knows it. RNG: none here (see [`tick`]).
// Only a PC caster places anything; any other caster stops here.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let Ok(p) = w.pc(s) else { return };
    let mut factor = 2.0f32 + 0.5f32 * f32::from(lv);
    if let Some(m) = known_lv(p, POISON_MIST.0, LISTS) {
        factor += 5.0f32 + 0.3f32 * f32::from(m);
    }
    let Some(skill) = arg.skill.clone() else { return };
    let Some((map_id, x, y)) = w.resolve(d).map(|a| (a.actor.map_id, a.actor.x, a.actor.y)) else { return };
    let Some(placed) = ground::place(w, skill, s, map_id, x, y, HandlerKind::Null, 0) else { return };
    let st = Seq { caster: s, placed, arg: arg.partial_clone(), factor };
    Ticker::new("VenomBlastSeq", st, tick).start(w, 1000, 0);
}

/// For every valid target of a 200-unit area around the placed actor: `Poison`/`Silence`/`SlowFoot`/`Stun` addition
/// rolls at 100 (each debuff from its level on), the no-regen buff (with skill 2361, not on a boss), a `Stiff` roll
/// (with skill 2413); then one `physical_attack_2` on the list, the SKILL event, and the placed actor is removed.
/// RNG: per target four addition rolls `rnd(0, 99)` → [with 2413: one more `rnd(0, 99)`] → [`physical_attack_2`
/// draws].
fn tick(w: &mut World, st: &mut Seq, me: TaskId) -> HResult {
    w.deactivate_task(me);
    let Seq { caster: s, placed, factor, .. } = *st;
    let lv = st.arg.skill.as_ref().map_or(0, |k| k.level);
    // the placed actor's skill is the cast's skill
    let sk = st.arg.skill.clone();
    let (knows_2361, knows_2413) = w
        .pc(s)
        .map_or((false, false), |p| (known_lv(p, 2361, LISTS).is_some(), known_lv(p, 2413, LISTS).is_some()));
    let mut affected = Vec::new();
    for act in area::area(w, placed, 200, true) {
        if !check_valid_attack_target(w, s, act) {
            continue;
        }
        affected.push(act);
        // first roll: poison
        if can_addition_apply_default(w, s, act, DefaultAdditions::Poison, 100) {
            let b = poison(w, sk.clone(), act, 15000);
            additions::apply(w, act, b);
        }
        // second roll: silence (lv 3 and up)
        if can_addition_apply_default(w, s, act, DefaultAdditions::Silence, 100) && lv >= 3 {
            let b = silence(w, sk.clone(), act, 15000);
            additions::apply(w, act, b);
        }
        // third roll: slow foot (lv 4 and up)
        if can_addition_apply_default(w, s, act, DefaultAdditions::SlowFoot, 100) && lv >= 4 {
            let b = slow_foot(w, sk.clone(), act, 15000);
            additions::apply(w, act, b);
        }
        // fourth roll: stun (lv 5)
        if can_addition_apply_default(w, s, act, DefaultAdditions::Stun, 100) && lv == 5 {
            let b = stun(w, sk.clone(), act, 15000);
            additions::apply(w, act, b);
        }
        if knows_2361 && !w.resolve(act).is_some_and(|a| check_mob_type(&a.actor, "boss")) {
            let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
            additions::apply(w, act, default_buff(sk.clone(), "VenomBlastSeq", 15000, 15000, beh));
        }
        // fifth roll, only with skill 2413: stiff
        if knows_2413 && can_addition_apply_default(w, s, act, DefaultAdditions::Stiff, 100) {
            let b = stiff(w, sk.clone(), act, 3000);
            additions::apply(w, act, b);
        }
    }
    let e = weapon_element(w, s);
    physical_attack_2(w, s, &affected, &mut st.arg, e, factor);
    ground::send_skill(w, placed, &st.arg, false);
    ground::remove(w, placed);
    Ok(())
}

/// Sets the no-regen flag, BC.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    flag(w, a, BuffFlag::NoRegen, true);
    bc(w, a, true);
}

/// Clears the no-regen flag, BC.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    flag(w, a, BuffFlag::NoRegen, false);
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::{PHYS, run};

    /// lv 1: after 1000 ms the mob gets poison (4 addition draws, only poison applies at lv 1) and one physical k 2.5;
    /// the placement is gone.
    #[tokio::test(start_paused = true)]
    async fn venom_blast_seq_lv1_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script([0, 0, 0, 0].into_iter().chain(PHYS));
        run(&mut fx, 2542, 1, pc, mob);
        assert!(matches!(fx.trace().last(), Some(Tr::Task { due: 1000, .. })));
        fx.t.advance(1000).await;
        let tr = fx.trace();
        assert!(tr.contains(&Tr::Apply { name: "Poison".into(), target: mob, life: 15000 }));
        assert!(!tr.iter().any(|t| matches!(t, Tr::Apply { name, .. } if name == "Silence")));
        assert!(tr.iter().any(|t| matches!(t, Tr::Phys { n: 1, atk_bonus: 2.5, .. })));
        fx.rng_args();
    }

    #[test]
    fn venom_blast_seq_non_pc_caster_is_skipped() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (mob, pc) = (fx.mob, fx.pc);
        run(&mut fx, 2542, 1, mob, pc);
        assert!(fx.trace().is_empty());
    }
}
