//! Spirit Burn: drains part of the target's SP.
//! Registered ids: 2317.

use lumeris_skill::prelude::*;

use super::soul_burn::{Pool, burn};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// The SP burn (`burn`). No random draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, _arg: &mut SkillArg, lv: u8) {
    burn(w, s, d, lv, Pool::Sp);
}

#[cfg(test)]
mod tests {
    use super::super::super::enchanter::soul_of_fire::t::*;

    /// lv 2 on the mob (SP 1000 of 1000): 1000 * 0.55 truncated = 550 burnt; no draw.
    #[test]
    fn spirit_burn_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(m) = fx.t.w.actor_mut(mob) {
            (m.sp, m.max_sp) = (1000, 1000);
        }
        assert_eq!(cast(&mut fx, 2317, 2, pc, mob), 0);
        assert_eq!(fx.t.w.actor(mob).map(|m| m.sp), Ok(450));
        assert!(fx.rng_args().is_empty());
        fx.check_clean("2317");
    }
}
