//! Invisible Break: reveals every transparent actor around the cast cell and the caster.
//! Registered ids: 3098, 3171.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions;
use lumeris_skill::kit::area;
use lumeris_skill::kit::common::{bc, set_flag, test_flag};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// The actors within 300 of the cast cell (invisible ones included), then those within 300 of the caster (itself
/// excluded); every transparent one is made visible, in that order, allies too. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Some(map_id) = w.resolve(s).map(|a| a.actor.map_id) else { return };
    let Some((x, y)) = area::ground(w, s, arg) else { return };
    let first = area::area_xy(w, map_id, x, y, 300, true);
    let second = area::area(w, s, 300, false);
    for act in first.into_iter().chain(second) {
        if test_flag(w, act, BuffFlag::Transparent) {
            set_visible(w, act);
        }
    }
}

/// Clears `Transparent`, ends the "Hiding", "Cloaking" and "Invisible" additions, BUFF_CHANGE.
fn set_visible(w: &mut World, act: ActorKey) {
    set_flag(w, act, BuffFlag::Transparent, false);
    for n in ["Hiding", "Cloaking", "Invisible"] {
        additions::end_only(w, act, n);
    }
    bc(w, act);
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions::FnBehavior;
    use lumeris_skill::kit::default_buff;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group13::active::spell::c2_1::sorcerer::hexa_gram::tu::*;

    /// A hidden partner (its "Invisible" buff) next to the cast cell is revealed once and loses the buff.
    #[test]
    fn mob_invisible_break_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, partner) = (fx.pc, fx.partner);
        let b = default_buff(None, "Invisible", 30000, 30000, FnBehavior::default());
        additions::apply(&mut fx.t.w, partner, b);
        set_flag(&mut fx.t.w, partner, BuffFlag::Transparent, true);
        fx.trace();
        assert_eq!(cast_at_pc(&mut fx, 3098, pc, pc, 1).0, 0);
        assert!(!flag(&fx, partner, BuffFlag::Transparent));
        assert!(!additions::has(&fx.t.w, partner, "Invisible"));
        assert!(fx.trace().is_empty());
        assert!(fx.rng_args().is_empty());
        fx.check_clean("3098");
    }
}
