//! Wizard skill Intense Heat Sheld: an empty marker buff.
//! Registered ids: 3100.

use lumeris_skill::prelude::*;

use crate::group11::active::spell::c1_0::wizard::aqualung::empty_buff;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `"IntenseHeatSheld"` on `d` for `300000*lv` ms with empty handlers; nothing reads the name.
/// RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    empty_buff(w, d, arg, "IntenseHeatSheld", 300000 * i32::from(lv));
}

#[cfg(test)]
mod tests {
    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;
    use super::*;

    #[tokio::test(start_paused = true)]
    async fn intense_heat_sheld_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 3100, pc, pc, 2).0, 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "IntenseHeatSheld".into(), target: pc, life: 600000 }]);
        fx.t.advance(600000 + 1).await;
        assert!(!lumeris_map_core::combat::additions::has(&fx.t.w, pc, "IntenseHeatSheld"));
    }
}
