//! Event skill 9220: rice seed.
//! Holds the body shared with pan tick (9221).
//! Registered ids: 9220.

use lumeris_map_core::combat::damage::fix_attack_1;
use lumeris_map_core::combat::flag;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `recover` with 9999. RNG: [`fix_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    recover(w, s, d, arg, 9999);
}

/// The shared body: `fix_attack_1(s, d, Neutral, +n)`, MP += n capped at `max_mp`, SP capped at `max_sp`, then
/// `arg.init()` and `flag[0] = HP_HEAL | MP_HEAL | SP_HEAL`.
// intentional: the positive factor deals n damage while the packet flags it as a heal; the client shows a heal.
pub(crate) fn recover(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, n: u32) {
    fix_attack_1(w, s, d, arg, Element::Neutral, n as f32);
    if let Ok(a) = w.actor_mut(d) {
        a.mp = a.mp.saturating_add(n).min(a.max_mp);
        a.sp = a.sp.min(a.max_sp);
    }
    arg.init();
    if let Some(f) = arg.flag.get_mut(0) {
        *f = flag::HP_HEAL | flag::MP_HEAL | flag::SP_HEAL;
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group01::reg::ROWS;

    /// On the mob: fixed damage `n`, MP filled to max, flag 0 = the three heal bits.
    pub(crate) fn check(id: u32, n: i32) {
        let mut fx = SkillFixture::new();
        fx.script([6000]);
        let e = ROWS.iter().find(|e| e.id == id).expect("registered");
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            (a.mp, a.max_mp) = (1, 5000);
        }
        let mut arg = fx.arg(id, 1, pc, mob);
        fx.t.step(|w| (e.proc)(w, pc, mob, &mut arg, 1));
        assert_eq!(fx.rng_args(), [(0, 6000)]);
        assert_eq!(fx.trace().first(), Some(&Tr::Fix { dmg: n }));
        assert_eq!(fx.t.w.actor(mob).map(|a| a.mp), Ok(5000.min(1 + n.cast_unsigned())));
        assert_eq!(arg.flag.first(), Some(&(flag::HP_HEAL | flag::MP_HEAL | flag::SP_HEAL)));
    }

    #[test]
    fn rice_seed_damage_with_heal_flags() {
        check(9220, 9999);
    }
}
