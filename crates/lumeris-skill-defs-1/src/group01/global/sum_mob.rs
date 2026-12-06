//! SumMob: a mob summons its slaves.
//! Registered ids: 7654, 7655, 7656, 7657, 7658, 7659, 7660, 7661, 7662, 7663, 7690, 7710, 7757, 9002, 9190.

use lumeris_skill::kit::summon;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _mob_id: u32, _count: i32) -> i32 {
    0
}

/// With an empty slave list, `count` x (random position around the caster, `spawn_slave` with move range 2500, pushed
/// to the list, `NULL_SLAVE` included). RNG per spawn: x in `x-100..=x+100`, then y in `y-100..=y+100`; nothing when
/// the list is not empty.
// intentional: any slave in the list, dead or alive, blocks the summon, so dead slaves are never respawned and a
// `NULL_SLAVE` slot is never touched
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, _arg: &mut SkillArg, _lv: u8, mob_id: u32, count: i32) {
    if !w.resolve(s).is_some_and(|a| a.actor.slaves.is_empty()) {
        return;
    }
    for _ in 0..count {
        let m = summon::spawn_slave(w, s, mob_id).unwrap_or(summon::NULL_SLAVE);
        if let Ok(a) = w.actor_mut(s) {
            a.slaves.push(m);
        }
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::kit::summon::NULL_SLAVE;
    use lumeris_skill::testkit::SkillFixture;

    use crate::group01::reg::ROWS;

    /// 7654 summons 1 (fixture: no mob data, the spawn fails after its two draws and `NULL_SLAVE` is kept).
    #[test]
    fn sum_mob_trace() {
        let mut fx = SkillFixture::new();
        fx.script([10100, 10000]);
        let e = ROWS.iter().find(|e| e.id == 7654).expect("7654 registered");
        let mob = fx.mob;
        assert_eq!(fx.cast(e, mob, fx.pc, 1), 0);
        assert_eq!(fx.rng_args(), [(10050, 10250), (9950, 10150)]);
        assert_eq!(fx.t.w.actor(mob).map(|a| a.slaves.clone()).ok(), Some(vec![NULL_SLAVE]));
    }

    /// A second cast while the list holds a slave, even one that has died, summons nothing and draws nothing.
    #[test]
    fn sum_mob_never_respawns() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let e = ROWS.iter().find(|e| e.id == 7654).expect("7654 registered");
        let (mob, pc) = (fx.mob, fx.pc);
        if let Ok(a) = fx.w().actor_mut(mob) {
            a.slaves = vec![pc, NULL_SLAVE];
        }
        if let Ok(a) = fx.w().actor_mut(pc) {
            a.buff.set(lumeris_db::buff::BuffFlag::Dead, true);
        }
        assert_eq!(fx.cast(e, mob, pc, 1), 0);
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.t.w.actor(mob).map(|a| a.slaves.len()).ok(), Some(2));
    }
}
