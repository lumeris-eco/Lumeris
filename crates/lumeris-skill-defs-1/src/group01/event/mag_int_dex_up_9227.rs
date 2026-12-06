//! Event skill 9227: MAG/INT/DEX up.
//! Shares its body with `str_vit_agi_up_9226`.
//! Registered ids: 9227.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::kit::var_stat;
use lumeris_skill::prelude::*;

use super::str_vit_agi_up_9226::{flags, stat_buff};

const KEYS: [(&str, var_stat::Field); 3] =
    [("MAG_INT_DEX_UP_DEX", |s| &mut s.dex_skill), ("MAG_INT_DEX_UP_INT", |s| &mut s.int_skill), ("MAG_INT_DEX_UP_MAG", |s| &mut s.mag_skill)];
const FLAGS: [BuffFlag; 3] = [BuffFlag::MagUp, BuffFlag::INTUp, BuffFlag::DEXUp];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Level is forced to 5, then the 30 s buff goes on `d`. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    stat_buff(w, d, arg, "MAG_INT_DEX_UP", start, end);
}

/// DEX +14, INT +11, MAG +10 (level 5).
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let [d, i, m] = KEYS;
    var_stat::start(w, a, c, &[(d.0, d.1, 14), (i.0, i.1, 11), (m.0, m.1, 10)]);
    flags(w, a, &FLAGS, true);
}

/// Takes the bonuses and flags back off.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &KEYS);
    flags(w, a, &FLAGS, false);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group01::reg::ROWS;

    #[tokio::test(start_paused = true)]
    async fn mag_int_dex_up_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let e = ROWS.iter().find(|e| e.id == 9227).expect("9227 registered");
        let mob = fx.mob;
        assert_eq!(fx.cast(e, fx.pc, mob, 1), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "MAG_INT_DEX_UP".into(), target: mob, life: 30000 }]);
        assert!(fx.rng_args().is_empty());
        let get = |fx: &SkillFixture| fx.t.w.actor(mob).map(|a| (a.status.dex_skill, a.status.int_skill, a.status.mag_skill, a.buff.test(BuffFlag::MagUp)));
        assert_eq!(get(&fx), Ok((14, 11, 10, true)));
        fx.t.advance(30_001).await;
        assert_eq!(get(&fx), Ok((0, 0, 0, false)));
        fx.check_clean("9227");
    }
}
