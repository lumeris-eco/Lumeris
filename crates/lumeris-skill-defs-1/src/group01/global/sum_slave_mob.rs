//! SumSlaveMob: a mob summons slaves and respawns the dead ones.
//! Registered ids: 7559, 7560, 7561, 7562, 7563, 7579, 7580, 7581, 7592, 7593, 7594, 7595, 7596, 7597, 7598, 7599, 7600, 7601, 7605, 7687, 7706, 7717, 7720, 7721, 7722, 7723, 7724, 7725, 7726, 7727, 7733, 7735, 7736, 7744, 7760, 7761, 7766, 7805, 7806, 7807, 7808, 7811, 7818, 7819, 7830, 7867, 7883, 7884, 7885, 7886, 7887, 7888, 7889, 7897, 7898, 7899, 7900, 7901, 7902, 7903, 7904, 7920.

use lumeris_skill::kit::summon;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _mob_id: u32, _count: i32) -> i32 {
    0
}

/// Runs `summon::sum_slave_mob`. RNG: an empty slave list spawns `count` slaves, x in `x-100..=x+100` then y in
/// `y-100..=y+100` each; otherwise, with at most 3 alive, the same two draws per dead slave in list order
/// (`NULL_SLAVE` slots are skipped).
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, _arg: &mut SkillArg, _lv: u8, mob_id: u32, count: i32) {
    summon::sum_slave_mob(w, s, mob_id, count);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::kit::summon::NULL_SLAVE;
    use lumeris_skill::testkit::SkillFixture;

    use crate::group01::reg::ROWS;

    /// 7735 summons 1 (fixture: no mob data, so the spawn fails after its two draws and `NULL_SLAVE` is kept).
    #[test]
    fn sum_slave_mob_trace() {
        let mut fx = SkillFixture::new();
        fx.script([10100, 10000]);
        let e = ROWS.iter().find(|e| e.id == 7735).expect("7735 registered");
        let mob = fx.mob;
        assert_eq!(fx.cast(e, mob, fx.pc, 1), 0);
        assert_eq!(fx.rng_args(), [(10050, 10250), (9950, 10150)]);
        assert_eq!(fx.t.w.actor(mob).map(|a| a.slaves.clone()).ok(), Some(vec![NULL_SLAVE]));
        assert!(fx.trace().is_empty());
    }

    /// The default count is 8 (7559): 16 draws.
    #[test]
    fn sum_slave_mob_default_count_8() {
        let mut fx = SkillFixture::new();
        fx.script([10100, 10000].repeat(8));
        let e = ROWS.iter().find(|e| e.id == 7559).expect("7559 registered");
        let mob = fx.mob;
        assert_eq!(fx.cast(e, mob, fx.pc, 1), 0);
        assert_eq!(fx.rng_args().len(), 16);
    }

    /// A respawn at the slave cap leaves `NULL_SLAVE`; the next cast skips such slots (no draw).
    #[test]
    fn sum_slave_mob_null_slave_no_crash() {
        let mut fx = SkillFixture::new();
        fx.script([10100, 10000]);
        let e = ROWS.iter().find(|e| e.id == 7735).expect("7735 registered");
        let mob = fx.mob;
        assert_eq!(fx.cast(e, mob, fx.pc, 1), 0);
        assert_eq!(fx.cast(e, mob, fx.pc, 1), 0);
        assert_eq!(fx.rng_args().len(), 2);
    }
}
