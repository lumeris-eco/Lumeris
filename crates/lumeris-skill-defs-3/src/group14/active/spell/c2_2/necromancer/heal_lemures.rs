//! Heal Lemures: heals the caster's summoned lemure.
//! Registered ids: 2321.

use lumeris_map_core::combat::additions;
use lumeris_map_core::combat::flag;
use lumeris_skill::kit::common::hpmpsp;
use lumeris_skill::prelude::*;

use super::super::enchanter::soul_of_fire::at;
use super::summon_lemures::Lemures;

const HP_ADD: [u32; 6] = [0, 550, 880, 1100, 1320, 1540];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// The mob of the caster's "SummonLemures" buff goes into the arg; its HP rises by `HP_ADD[lv]` capped at
/// `max_hp`, the arg flag gets `HP_HEAL | NO_DAMAGE` (amount 0), and the mob's HP/MP/SP update is sent. No random
/// draws.
// intentional: the buff outlives a dead lemure, so the arg still names it; the HP change and the HP/MP/SP update
// are skipped for a mob that left the world
// a level above 5 does nothing (the level is checked before the arg is filled)
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let Some(mob) = additions::get(w, s, "SummonLemures")
        .and_then(|b| b.behavior::<Lemures>())
        .and_then(|l| l.mob)
    else {
        return;
    };
    let Some(add) = at(&HP_ADD, lv) else { return };
    arg.affected_actors.push(mob);
    let alive = if let Ok(m) = w.actor_mut(mob) {
        m.hp = m.hp.saturating_add(add).min(m.max_hp);
        true
    } else {
        false
    };
    arg.init();
    if let Some(f) = arg.flag.first_mut() {
        *f |= flag::HP_HEAL | flag::NO_DAMAGE;
    }
    if alive {
        hpmpsp(w, mob);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions::{self, AdditionCore, Buff, Class};

    use super::super::super::enchanter::soul_of_fire::t::*;
    use super::Lemures;

    fn hold(fx: &mut SkillFixture, mob: ActorKey) {
        let pc = fx.pc;
        let mut b = Buff::new(
            AdditionCore::new(
                "SummonLemures",
                additions::BaseKind::Buff,
                None,
                i32::MAX,
                i32::MAX,
            ),
            Class::DefaultBuff,
        );
        b.beh.push(Box::new(Lemures {
            mob: Some(mob),
            x: 0,
            y: 0,
        }));
        additions::apply(&mut fx.t.w, pc, b);
    }

    /// lv 1: the lemure (HP 100 of 1000) gains 550; the arg names it with HP_HEAL | NO_DAMAGE; no draw.
    #[test]
    fn heal_lemures_lv1_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(m) = fx.t.w.actor_mut(mob) {
            m.hp = 100;
        }
        hold(&mut fx, mob);
        fx.script([]);
        let a = run(&mut fx, 2321, 1, pc, pc);
        assert_eq!(
            (a.affected_actors.clone(), a.flag.clone(), a.hp.clone()),
            (vec![mob], vec![0x19], vec![0])
        );
        assert_eq!(fx.t.w.actor(mob).map(|m| m.hp), Ok(650));
        run(&mut fx, 2321, 5, pc, pc);
        assert_eq!(fx.t.w.actor(mob).map(|m| m.hp), Ok(1000));
        assert!(fx.rng_args().is_empty());
    }

    /// A lemure that left the world is still named in the arg; nothing else happens.
    #[test]
    fn heal_lemures_gone_mob_keeps_the_arg() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        hold(&mut fx, mob);
        lumeris_skill::kit::ground::remove(&mut fx.t.w, mob);
        let a = run(&mut fx, 2321, 1, pc, pc);
        assert_eq!(a.affected_actors, [mob]);
    }
}
