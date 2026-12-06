//! Knight sacrifice: revives a dead PC at the cost of the caster's life.
//! Registered ids: 3251.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::numcast::cast_u32_f32;
use lumeris_map_core::combat::flag;
use lumeris_map_core::combat::skill::send_change_status;
use lumeris_map_core::events::{EventType, on_die};
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Revives a dead PC d, then **always** kills s (`hp = 0`,
/// `on_die`) and reports s as the one affected actor with DIE. RNG: none here (the death path draws).
// intentional: the caster dies even when d was not revived
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    process_revive(w, d, lv);
    if let Ok(a) = w.actor_mut(s) {
        a.hp = 0;
    }
    on_die(w, s);
    arg.affected_actors.push(s);
    arg.init();
    if let Some(f) = arg.flag.first_mut() {
        *f = flag::DIE;
    }
}

/// A dead PC with a client: `battle_status = 0`,
/// `send_change_status`, `t_int["Revive"] = 5`, event 0xF1000000, `hp = max_hp*0.1*lv` (as u32), hpmpsp-update.
fn process_revive(w: &mut World, d: ActorKey, lv: u8) {
    let Some(sid) = w.session_of(d) else { return };
    let Ok(pc) = w.pc_mut(d) else { return };
    if !pc.buff.test(BuffFlag::Dead) {
        return;
    }
    pc.battle_status = 0;
    send_change_status(w, d);
    if let Ok(pc) = w.pc_mut(d) {
        pc.t_int["Revive"] = 5;
    }
    lumeris_map_core::script::event_activate(w, sid, 0xF100_0000);
    if let Ok(pc) = w.pc_mut(d) {
        pc.hp = cast_u32_f32(pc.max_hp as f32 * 0.1f32 * f32::from(lv));
    }
    broadcast(w, EventType::HpmpspUpdate, None, d, true);
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    /// d alive: no revive; the caster still dies and is the single DIE entry.
    #[test]
    fn vicariously_resu_trace() {
        let mut fx = SkillFixture::new();
        loose(&mut fx);
        let (pc, mob) = (fx.pc, fx.mob);
        let arg = proc_only(&mut fx, 3251, pc, mob, 1);
        assert_eq!(arg.affected_actors, [pc]);
        assert_eq!(arg.flag, [flag::DIE]);
        assert_eq!(fx.t.w.actor(pc).expect("pc").hp, 0);
    }
}
