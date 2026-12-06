//! Force Master skill 3430: Dispel Field, an area ally buff whose charges each cancel one incoming magic attack.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_map_core::l10n::{fmt_net, strings};
use lumeris_map_core::social::chat::send_system_text;
use lumeris_skill::kit::{area, default_buff};
use lumeris_skill::kit::common::lv_index;
use lumeris_skill::prelude::*;

const TIMES: [i32; 6] = [0, 1, 1, 1, 2, 3];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Every PC of `area(s, 200, true)` that is not a valid attack target gets `default_buff("DispelField",
/// 60000 * lv)`, in area order. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let life = 60_000 * i32::from(lv);
    let list: Vec<_> = area::area(w, s, 200, true)
        .into_iter()
        .filter(|&i| w.pc(i).is_ok() && !check_valid_attack_target(w, s, i))
        .collect();
    for i in list {
        let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
        additions::apply(w, i, default_buff(arg.skill.clone(), "DispelField", life, life, beh));
    }
}

fn status_text(w: &mut World, a: ActorKey, c: &AdditionCore, tpl: Option<&str>) {
    if w.pc(a).is_err() {
        return;
    }
    let name = c.skill.as_ref().map(|s| s.data.name.clone()).unwrap_or_default();
    let (Some(sid), Some(text)) = (w.session_of(a), tpl.and_then(|t| fmt_net(t, &[&name]))) else { return };
    send_system_text(w, sid, &text);
}

/// Stores `DispelField = {0,1,1,1,2,3}[lv]` charges (the magic attack code spends them); a PC gets the
/// `skill_status_enter` message.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    // a level above 5 is not in the skill data (max 5); it uses the lv 5 charges
    c.set_var("DispelField", TIMES[lv_index(c).min(TIMES.len() - 1)]);
    status_text(w, a, c, strings().skill_status_enter);
}

/// A PC gets the `skill_status_leave` message.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    status_text(w, a, c, strings().skill_status_leave);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::*;

    /// lv 4: the caster (the only PC in range) gets 2 charges for 240 s and the enter message; the mob is skipped.
    #[test]
    fn dispel_field_lv4_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        fx.t.sent(fx.sid);
        assert_eq!(cast(&mut fx, 3430, 4, pc, pc), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "DispelField".into(), target: pc, life: 240_000 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(additions::variable(&fx.t.w, pc, "DispelField", "DispelField"), Some(2));
        assert!(!additions::has(&fx.t.w, mob, "DispelField"));
        assert!(!fx.t.sent(fx.sid).is_empty());
        fx.check_clean("3430");
    }
}
