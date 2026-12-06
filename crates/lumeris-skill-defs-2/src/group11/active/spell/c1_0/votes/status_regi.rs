//! Vates skill Status Regi: a long resistance buff against one status.
//! Registered ids: 3057, 3059, 3061, 3063, 3065, 3149, 3151, 3153.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::common::{bc_to, set_flag};
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _status_name: &'static str) -> i32 {
    0
}

/// `<name>Regi` on `d` for `1200000+120000*lv` ms; the buff name itself cuts that status's apply chance by
/// 90 % (`can_addition_apply`). RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8, status_name: &'static str) {
    let life = 1200000 + 120000 * i32::from(lv);
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, d, default_buff(arg.skill.clone(), &format!("{status_name}Regi"), life, life, beh));
}

/// Sets or clears the status's resist icon flag (`BuffFlag::SleepResist` and the like), then BUFF_CHANGE.
fn icon(w: &mut World, a: ActorKey, c: &AdditionCore, on: bool) {
    let f = match c.name.strip_suffix("Regi") {
        Some("Sleep") => Some(BuffFlag::SleepResist),
        Some("Poison") => Some(BuffFlag::PoisonResist),
        Some("Stun") => Some(BuffFlag::FaintResist),
        Some("Silence") => Some(BuffFlag::SilenceResist),
        Some("Stone") => Some(BuffFlag::StoneResist),
        Some("Confuse") => Some(BuffFlag::ConfuseResist),
        Some("SlowFoot") => Some(BuffFlag::SpeedDownResist),
        Some("Frozen") => Some(BuffFlag::FrozenResist),
        _ => None,
    };
    if let Some(f) = f {
        set_flag(w, a, f, on);
    }
    bc_to(w, a, true);
}

/// Shows the resist icon.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    icon(w, a, c, true);
}

/// Clears the resist icon.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    icon(w, a, c, false);
}

#[cfg(test)]
mod tests {
    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;

    use super::*;

    /// 3057 Stun lv 1: "StunRegi" for 1320 s with the FaintResist icon.
    #[tokio::test(start_paused = true)]
    async fn status_regi_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 3057, pc, pc, 1).0, 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "StunRegi".into(), target: pc, life: 1320000 }]);
        assert!(flag(&fx, pc, BuffFlag::FaintResist));
        fx.t.advance(1_320_001).await;
        assert!(!flag(&fx, pc, BuffFlag::FaintResist));
    }

    /// Every registered id applies `<Name>Regi` (lv 2: 1440 s) with its own icon flag.
    #[test]
    fn status_regi_every_id() {
        let ids = [
            (3065, "Sleep", BuffFlag::SleepResist),
            (3059, "Poison", BuffFlag::PoisonResist),
            (3057, "Stun", BuffFlag::FaintResist),
            (3061, "Silence", BuffFlag::SilenceResist),
            (3149, "Stone", BuffFlag::StoneResist),
            (3063, "Confuse", BuffFlag::ConfuseResist),
            (3151, "SlowFoot", BuffFlag::SpeedDownResist),
            (3153, "Frozen", BuffFlag::FrozenResist),
        ];
        for (id, name, f) in ids {
            let mut fx = SkillFixture::new();
            fx.script([]);
            let pc = fx.pc;
            assert_eq!(cast(&mut fx, id, pc, pc, 2).0, 0);
            assert_eq!(fx.trace(), [Tr::Apply { name: format!("{name}Regi"), target: pc, life: 1440000 }]);
            assert!(flag(&fx, pc, f), "{id}");
        }
    }
}
