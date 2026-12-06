//! Vates skill Resurrection: offers a dead player a revive.
//! Registered ids: 3055.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::script::event_activate;
use lumeris_map_core::social::chat::send_system_text;
use lumeris_skill::kit::common::{bc_to, set_flag};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// A dead online PC target turns purple (BUFF_CHANGE), gets `t_int["Revive"] = lv`, the system text,
/// `t_str["Reviver"]` and the revive-confirm event 0xF1000000. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, _arg: &mut SkillArg, lv: u8) {
    if !w.pc(d).is_ok_and(|p| p.online && p.buff.test(BuffFlag::Dead)) {
        return;
    }
    let name = w.resolve(s).map(|a| a.actor.name.clone()).unwrap_or_default();
    set_flag(w, d, BuffFlag::TurningPurple, true);
    bc_to(w, d, true);
    if let Ok(a) = w.actor_mut(d) {
        a.t_int["Revive"] = i32::from(lv);
    }
    let Some(sid) = w.session_of(d) else { return };
    send_system_text(w, sid, &format!("Player {name} is reviving you"));
    if let Ok(a) = w.actor_mut(d) {
        a.t_str["Reviver"] = name;
    }
    event_activate(w, sid, 0xF100_0000);
}

#[cfg(test)]
mod tests {
    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;

    use super::*;

    /// Alive: nothing; dead: purple, `t_int["Revive"] = 3`, `t_str["Reviver"]` = the caster.
    #[test]
    fn resurrection_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3055, mob, pc, 3).0, 0);
        assert!(!flag(&fx, pc, BuffFlag::TurningPurple));
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.buff.set(BuffFlag::Dead, true);
        }
        proc_only(&mut fx, 3055, mob, pc, 3);
        assert!(flag(&fx, pc, BuffFlag::TurningPurple));
        let mob_name = fx.t.w.actor(mob).map(|m| m.name.clone()).unwrap_or_default();
        let a = fx.t.w.actor(pc).expect("pc");
        assert_eq!(a.t_int["Revive"], 3);
        assert_eq!(a.t_str["Reviver"], mob_name);
    }
}
