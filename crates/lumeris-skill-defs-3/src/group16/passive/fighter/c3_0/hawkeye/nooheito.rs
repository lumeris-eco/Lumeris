//! Hawkeye skill 1103: Nooheito, lowers the hate a partner builds.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_map_core::combat::numcast::cast_u8;
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::{apply_passive, level};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the always-active passive "Nooheito" on the caster. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    apply_passive(w, s, arg, "Nooheito", true, start, end);
}

/// Sets `nooheito_rate` to `lv * 10` (as u8); the partner hate step (`on_attacked`) divides it by 100 in integers,
/// so it never has an effect.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.nooheito_rate = cast_u8(i32::from(level(c)) * 10);
    }
}

/// Resets `nooheito_rate` to 0.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.nooheito_rate = 0;
    }
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::{forced, st, traced};

    #[test]
    fn nooheito_trace() {
        traced(&mut SkillFixture::new(), 1103, 1, "Nooheito", true);
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        forced(&mut fx, 1103, 1, "Nooheito", start, end);
        assert_eq!(st(&fx, pc).nooheito_rate, 10);
        forced(&mut fx, 1103, 5, "Nooheito", start, end);
        assert_eq!(st(&fx, pc).nooheito_rate, 50);
        additions::remove(&mut fx.t.w, pc, "Nooheito");
        assert_eq!(st(&fx, pc).nooheito_rate, 0);
    }
}
