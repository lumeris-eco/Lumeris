//! Event skill 9100: mini size.
//! Holds the body shared with 9101 (`maxi_mum_9101`).
//! Registered ids: 9100.

use lumeris_map_core::combat::additions::{self, AdditionCore, BehFn, FnBehavior};
use lumeris_map_core::pc::view::on_player_size_change;
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// The 600 s "Mini" buff: size 500 on the caster. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    size_buff(w, s, arg, "Mini", start);
}

/// Size 500.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    set_size(w, a, 500);
}

/// The shared body. The buff is stored on the caster, whose size its handlers change, so removing it from the caster
/// finds it.
pub(crate) fn size_buff(w: &mut World, s: ActorKey, arg: &SkillArg, name: &str, start: BehFn) {
    let b = default_buff(arg.skill.clone(), name, 600000, 600000, FnBehavior { start: Some(start), end: Some(size_end), ..Default::default() });
    additions::apply(w, s, b);
}

/// Size 1000.
// intentional: Mini and Maxi coexist; ending either one resets the size to 1000, and the client shows that size.
fn size_end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    set_size(w, a, 1000);
}

/// Sets `pc.size` and calls `on_player_size_change`, which updates the PC's own client only.
pub(crate) fn set_size(w: &mut World, a: ActorKey, v: u32) {
    let Ok(pc) = w.pc_mut(a) else { return };
    pc.size = v;
    if let Some(sid) = w.session_of(a) {
        on_player_size_change(w, sid, a, None);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group01::reg::ROWS;

    /// Cast on the mob: the buff and the size land on the caster PC.
    pub(crate) async fn check(id: u32, name: &str, size: u32) {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let e = ROWS.iter().find(|e| e.id == id).expect("registered");
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(fx.cast(e, pc, mob, 1), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: name.into(), target: pc, life: 600000 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.t.w.pc(pc).map(|p| p.size), Ok(size));
        assert!(!additions::has(&fx.t.w, mob, name));
        fx.t.advance(600_001).await;
        assert_eq!(fx.t.w.pc(pc).map(|p| p.size), Ok(1000));
        fx.check_clean(name);
    }

    #[tokio::test(start_paused = true)]
    async fn mini_mum_stored_on_caster() {
        check(9100, "Mini", 500).await;
    }
}
