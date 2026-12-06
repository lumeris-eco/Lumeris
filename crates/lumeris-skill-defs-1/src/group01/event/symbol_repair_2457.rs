//! Symbol Repair: a PC heals a symbol mob.
//! Registered ids: 2457.

use lumeris_db::global::JobType;
use lumeris_db::mob::ai::ai_flag;
use lumeris_map_core::combat::damage::{DefType, magic_attack_12};
use lumeris_skill::mob_ai;
use lumeris_skill::prelude::*;

/// 0 only on a mob whose AI mode has `SYMBOL`, else -14.
// a missing target is -14 as well
pub fn try_cast(w: &mut World, _s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    match d.and_then(|d| mob_ai::obj(w, d)) {
        Some(o) if o.has(ai_flag::SYMBOL) => 0,
        _ => -14,
    }
}

/// A PC heals the symbol by `current_job_level * 10` (x1.5 for a backpacker, cap 320) through
/// `magic_attack_12` with `DefType::IgnoreAll`, `Element::Neutral`, `-amount`, 0, true. RNG: [`magic_attack_12`
/// draws, fixed attack: no MATK roll].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Ok(pc) = w.pc(s) else { return };
    let mut amount = (i32::from(pc.current_job_level()) * 10) as f32;
    if pc.job_type() == JobType::BackPacker {
        amount *= 1.5f32;
    }
    if amount > 320.0 {
        amount = 320.0;
    }
    magic_attack_12(w, s, &[d], arg, DefType::IgnoreAll, Element::Neutral, -amount, 0, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group01::reg::ROWS;

    fn entry() -> &'static lumeris_skill::registry::SkillEntry {
        ROWS.iter().find(|e| e.id == 2457).expect("2457 registered")
    }

    /// Job level 1 (fixture PC): heal of 10 as a fixed attack, MATK bonus -10; only the weapon wear roll is drawn.
    #[test]
    fn symbol_repair_trace() {
        let mut fx = SkillFixture::new();
        fx.script([6000]);
        let (pc, mob) = (fx.pc, fx.mob);
        let lv = fx.t.w.pc(pc).map(|p| p.current_job_level()).unwrap_or(0);
        let mut arg = fx.arg(2457, 1, pc, mob);
        fx.t.step(|w| (entry().proc)(w, pc, mob, &mut arg, 1));
        fx.rng_args();
        let k = -((i32::from(lv) * 10) as f32);
        assert_eq!(fx.trace().first(), Some(&Tr::Magic { n: 1, element: Element::Neutral as u8, k }));
    }

    /// A missing target is -14; a mob without the symbol mode is -14 too.
    #[test]
    fn symbol_repair_null_target_is_minus_14() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        let mut arg = SkillArg::default();
        assert_eq!((entry().try_cast)(fx.w(), pc, None, &mut arg), -14);
        assert_eq!((entry().try_cast)(fx.w(), pc, Some(mob), &mut arg), -14);
        assert_eq!((entry().try_cast)(fx.w(), pc, Some(pc), &mut arg), -14);
    }
}
