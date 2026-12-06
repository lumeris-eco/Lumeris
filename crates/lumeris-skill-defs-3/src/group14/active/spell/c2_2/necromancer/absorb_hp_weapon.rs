//! Absorb HP Weapon: gives the target an HP-leech buff.
//! Registered ids: 2318.

use lumeris_map_core::combat::additions::concrete::{SpLeechBeh, blood_leech};
use lumeris_map_core::combat::additions::{self, Buff};
use lumeris_map_core::world::broadcast::send_effect;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Self cast → effect 5238 on `d`; `blood_leech` for 50000 ms at rate 0.1 * lv on `d`; the **caster's** "SpLeech"
/// (if any) gets rate 0. No random draws.
// intentional: zeroes the caster's "SpLeech", not the target's (gameplay)
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if s == d {
        send_effect(w, d, 5238);
    }
    let b = blood_leech(arg.skill.clone(), 50000, 0.1f32 * f32::from(lv));
    if let Some(sp) = w
        .actor_mut(s)
        .ok()
        .and_then(|x| x.status.additions.get_mut("SpLeech"))
        .and_then(|o| o.as_any_mut().downcast_mut::<Buff>())
        .and_then(|b| b.behavior_mut::<SpLeechBeh>())
    {
        sp.rate = 0.0;
    }
    additions::apply(w, d, b);
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions::concrete::{BloodLeechBeh, SpLeechBeh, sp_leech};
    use lumeris_map_core::combat::additions::{self};

    use super::super::super::enchanter::soul_of_fire::t::*;

    /// lv 3 self cast with an "SpLeech": its rate drops to 0 and "BloodLeech" (50000 ms, 0.3) is applied; no draw.
    #[test]
    fn absorb_hp_weapon_lv3_trace() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        additions::apply(&mut fx.t.w, pc, sp_leech(None, 60000, 0.2));
        fx.trace();
        fx.script([]);
        assert_eq!(cast(&mut fx, 2318, 3, pc, pc), 0);
        assert_eq!(fx.trace(), [apply("BloodLeech", pc, 50000)]);
        let rate = |n: &str| {
            additions::get(&fx.t.w, pc, n).map(|b| {
                (
                    b.behavior::<SpLeechBeh>().map(|x| x.rate),
                    b.behavior::<BloodLeechBeh>().map(|x| x.rate),
                )
            })
        };
        assert_eq!(rate("SpLeech"), Some((Some(0.0), None)));
        assert_eq!(rate("BloodLeech"), Some((None, Some(0.3f32 * 1.0))));
        assert!(fx.rng_args().is_empty());
        fx.check_clean("2318 lv3");
    }
}
