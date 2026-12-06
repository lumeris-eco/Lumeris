//! Change-status block: may strip every non-passive addition from the target.
//! Registered ids: 3292.

use lumeris_map_core::combat::additions::{self, Class};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Rolls `rnd(0, 99) < 30 + 10 * lv`; on success every addition of `d` that is not a passive is removed (its end
/// handler runs), in the key order of the additions map. One random draw.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, _arg: &mut SkillArg, lv: u8) {
    if w.rnd(0, 99) >= 30 + 10 * i32::from(lv) {
        return;
    }
    let names: Vec<String> = w
        .resolve(d)
        .map(|a| {
            a.actor
                .status
                .additions
                .keys()
                .filter(|n| additions::get(w, d, n).is_none_or(|b| b.class != Class::Passive))
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    for n in names {
        additions::remove(w, d, &n);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions::{self, concrete::default_buff};

    use super::super::super::enchanter::soul_of_fire::t::*;

    /// lv 1 (rate 40): 40 strips nothing; 39 strips the mob's buff.
    #[test]
    fn chgst_block_lv1_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        additions::apply(&mut fx.t.w, mob, default_buff(None, "A", 30_000));
        fx.trace();
        fx.script([40, 39]);
        cast(&mut fx, 3292, 1, pc, mob);
        assert!(has(&fx, mob, "A"));
        cast(&mut fx, 3292, 1, pc, mob);
        assert!(!has(&fx, mob, "A"));
        assert_eq!(fx.trace(), [Tr::Remove { name: "A".into() }]);
        assert_eq!(fx.rng_args(), [(0, 99), (0, 99)]);
    }
}
