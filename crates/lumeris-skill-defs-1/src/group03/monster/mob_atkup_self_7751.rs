//! Monster skill 7751: a self attack buff.
//! Registered ids: 7751.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::prelude::*;

const FIELDS: [(&str, var_stat::Field); 3] = [
    ("MobAtkupSelf_max_atk1", |s| &mut s.max_atk1_skill),
    ("MobAtkupSelf_max_atk2", |s| &mut s.max_atk2_skill),
    ("MobAtkupSelf_max_atk3", |s| &mut s.max_atk3_skill),
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the 50000 ms "MobAtkupSelf" buff on the caster.
/// RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let b = default_buff(arg.skill.clone(), "MobAtkupSelf", 50000, 50000, FnBehavior { start: Some(start), end: Some(end), ..Default::default() });
    additions::apply(w, s, b);
}

/// +20 on each `max_atk1/2/3_skill`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let list: Vec<_> = FIELDS.iter().map(|&(k, f)| (k, f, 20)).collect();
    var_stat::start(w, a, c, &list);
}

/// Reverts the amounts `start` recorded.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group03::monster::mob_darkart_7543::t::*;

    fn atk(fx: &SkillFixture, k: ActorKey) -> [i16; 3] {
        fx.t.w.actor(k).map(|a| [a.status.max_atk1_skill, a.status.max_atk2_skill, a.status.max_atk3_skill]).unwrap_or_default()
    }

    /// Cast on the PC: the caster mob gets +20 max atk for 50000 ms.
    #[tokio::test(start_paused = true)]
    async fn mob_atkup_self_trace_and_symmetry() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script([]);
        cast(&mut fx, 7751, mob, pc, 1);
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.trace(), [Tr::Apply { name: "MobAtkupSelf".into(), target: mob, life: 50000 }]);
        assert_eq!(atk(&fx, mob), [20; 3]);
        fx.t.advance(50_001).await;
        assert_eq!(atk(&fx, mob), [0; 3]);
        fx.check_clean("7751");
    }
}
