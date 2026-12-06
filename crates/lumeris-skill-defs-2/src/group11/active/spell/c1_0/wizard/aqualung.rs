//! Wizard skill Aqualung: an empty marker buff.
//! Registered ids: 3033.
//!
//! Also `empty_buff`, the marker-buff helper shared by Aqualung, Heating, Intense Heat Sheld and Cabin.

use lumeris_map_core::combat::additions::{self, concrete::default_buff};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `"Aqualung"` on `d` for `300000*lv` ms with empty handlers; nothing reads the name.
/// RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    empty_buff(w, d, arg, "Aqualung", 300000 * i32::from(lv));
}

/// Applies the default buff `name` on `d` for `lifetime` ms with empty start/end handlers.
pub(crate) fn empty_buff(w: &mut World, d: ActorKey, arg: &SkillArg, name: &str, lifetime: i32) {
    additions::apply(w, d, default_buff(arg.skill.clone(), name, lifetime));
}

#[cfg(test)]
mod tests {
    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;
    use super::*;

    #[tokio::test(start_paused = true)]
    async fn aqualung_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 3033, pc, pc, 2).0, 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "Aqualung".into(), target: pc, life: 600000 }]);
        fx.t.advance(600000 + 1).await;
        assert!(!lumeris_map_core::combat::additions::has(&fx.t.w, pc, "Aqualung"));
    }
}
