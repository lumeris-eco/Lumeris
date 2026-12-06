//! Provide: a marker buff that only shows its icon.
//! Registered ids: 2297.

use lumeris_map_core::combat::additions;
use lumeris_skill::prelude::*;

use super::super::enchanter::soul_of_fire::buff;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the marker buff "MaGaNiInfo" to `d` for `1000 * lv` ms with empty handlers. No random draws.
// intentional: nothing reads "MaGaNiInfo"; the skill only shows the icon.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    additions::apply(
        w,
        d,
        buff(arg, "MaGaNiInfo", 1000 * i32::from(lv), Default::default()),
    );
}

#[cfg(test)]
mod tests {
    use super::super::super::enchanter::soul_of_fire::t::*;

    #[test]
    fn provide_lv3_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2297, 3, pc, mob), 0);
        assert_eq!(fx.trace(), [apply("MaGaNiInfo", mob, 3000)]);
        assert!(fx.rng_args().is_empty());
    }
}
