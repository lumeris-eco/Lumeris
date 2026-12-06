//! Soul of Wind: extends the weapon-enchant and poison-coat additions on the target.
//! Registered ids: 2304.

use lumeris_map_core::combat::additions;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Every addition of `d` whose name contains "WeaponDC" or "PoisonReate", in map order, gets 5000 * lv ms more
/// total lifetime (`set_total_lifetime`). No packet. No random draws.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, _arg: &mut SkillArg, lv: u8) {
    let names: Vec<String> = w
        .resolve(d)
        .map(|a| {
            a.actor
                .status
                .additions
                .keys()
                .filter(|n| n.contains("WeaponDC") || n.contains("PoisonReate"))
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    for n in names {
        if let Some(life) = additions::get(w, d, &n).map(|b| b.core.lifetime_ms) {
            additions::set_total_lifetime(w, d, &n, life.wrapping_add(5000 * i32::from(lv)));
        }
    }
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions::{self, concrete::default_buff};

    use super::super::soul_of_fire::t::*;

    /// lv 2: "SwordWeaponDC" and "PoisonReate2" gain 10 s, "Other" keeps its lifetime; no draw, no packet.
    #[test]
    fn soul_of_wind_lv2_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        for n in ["SwordWeaponDC", "Other", "PoisonReate2"] {
            additions::apply(&mut fx.t.w, mob, default_buff(None, n, 30_000));
        }
        fx.trace();
        fx.script([]);
        assert_eq!(cast(&mut fx, 2304, 2, pc, mob), 0);
        let life = |fx: &SkillFixture, n: &str| {
            additions::get(&fx.t.w, mob, n).map(|b| b.core.lifetime_ms)
        };
        assert_eq!(life(&fx, "SwordWeaponDC"), Some(40_000));
        assert_eq!(life(&fx, "PoisonReate2"), Some(40_000));
        assert_eq!(life(&fx, "Other"), Some(30_000));
        assert!(fx.trace().is_empty());
        assert!(fx.rng_args().is_empty());
    }
}
