//! Druid skill 3345: All Healing, an area heal with revive prompts and a regen buff; it hurts the undead.
//! Registered ids: 3345.

use lumeris_db::buff::BuffFlag;
use lumeris_db::global::ActorType;
use lumeris_map_core::combat::additions::{self, AdditionCore};
use lumeris_map_core::combat::numcast::cast_i16;
use lumeris_map_core::combat::damage::{DefType, magic_attack_6, magic_attack_8};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use crate::group12::active::spell::c1_0::wizard::mag_silence::common::{bc, buff, dead, flags_bc, set_flag, test_flag};

const RECOVER: [f32; 6] = [0.0, -2.8, -3.2, -3.6, -4.2, -5.0];
const DAMAGE: [f32; 6] = [0.0, 3.0, 3.4, 4.2, 5.2, 6.0];
const LIFETIME: [i32; 6] = [0, 30000, 50000, 75000, 95000, 120000];
const KEYS: [&str; 3] = ["AllHealing_MP", "AllHealing_HP", "AllHealing_SP"];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// The revive prompt of a dead PC, in this order: TurningPurple, BUFF_CHANGE, `t_int["Revive"] = lv`,
/// `event_activate(0xF1000000)`, `t_str["Revive"] = caster name`, the system message.
// a PC without a session (offline) gets the state changes but no packets
fn revive_prompt(w: &mut World, pc: ActorKey, lv: u8, name: &str) {
    set_flag(w, pc, BuffFlag::TurningPurple, true);
    let sid = w.session_of(pc);
    if sid.is_some() {
        bc(w, pc);
    }
    if let Ok(p) = w.actor_mut(pc) {
        p.t_int["Revive"] = i32::from(lv);
    }
    if let Some(sid) = sid {
        lumeris_map_core::script::event_activate(w, sid, 0xF100_0000);
    }
    if let Ok(p) = w.actor_mut(pc) {
        p.t_str["Revive"] = name.to_owned();
    }
    if let Some(sid) = sid {
        lumeris_map_core::social::chat::send_system_text(w, sid, &format!("Player {name} is requesting you to revive them"));
    }
}

/// Within 200 of the cast cell: PCs (alive → heal; dead and not TurningPurple → revive prompt; then the
/// `"AllHealing"` regen buff unless already held or Undead-flagged; Undead-flagged → damage), undead mobs → damage;
/// `magic_attack_8(heal, IgnoreAll, Holy, rec)` then `magic_attack_6(damage, Holy, dmg)` (the cardinal rank makes
/// both stronger). RNG: [magic attack draws] x2.
// intentional: with both lists non-empty the damage call replaces the heal entries of the packet the client gets;
// there is no party or validity filter
// a level past the tables does nothing
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let i = usize::from(lv);
    let (Some(&rec), Some(&dmg), Some(&life)) = (RECOVER.get(i), DAMAGE.get(i), LIFETIME.get(i)) else { return };
    let (mut rec, mut dmg) = (rec, dmg);
    if additions::has(w, s, "Cardinal") {
        let rank = w.resolve(s).map_or(0.0, |a| a.actor.status.cardinal_rank);
        rec += rank;
        dmg -= rank;
    }
    let (Some((x, y)), Some((map_id, name))) = (area::ground(w, s, arg), w.resolve(s).map(|a| (a.actor.map_id, a.actor.name.clone())))
    else {
        return;
    };
    let (mut heal, mut hurt) = (Vec::new(), Vec::new());
    for act in area::area_xy(w, map_id, x, y, 200, true) {
        match w.resolve(act).map(|a| a.actor.actor_type()) {
            Some(ActorType::Pc) => {
                if !dead(w, act) {
                    heal.push(act);
                } else if !test_flag(w, act, BuffFlag::TurningPurple) {
                    revive_prompt(w, act, lv, &name);
                }
                let undead = test_flag(w, act, BuffFlag::Undead);
                if !additions::has(w, act, "AllHealing") && !undead {
                    additions::apply(w, act, buff(arg, "AllHealing", life, start, end));
                }
                if undead {
                    hurt.push(act);
                }
            }
            Some(ActorType::Mob) if w.resolve(act).and_then(|a| a.actor.as_mob()?.base_data.as_ref().map(|b| b.undead)) == Some(true) => {
                hurt.push(act);
            }
            _ => {}
        }
    }
    magic_attack_8(w, s, &heal, arg, DefType::IgnoreAll, Element::Holy, rec);
    magic_attack_6(w, s, &hurt, arg, Element::Holy, dmg);
}

fn regen(w: &mut World, a: ActorKey, v: i16) {
    if let Ok(x) = w.actor_mut(a) {
        let st = &mut x.status;
        st.mp_recover_skill = st.mp_recover_skill.wrapping_add(v);
        st.hp_recover_skill = st.hp_recover_skill.wrapping_add(v);
        st.sp_recover_skill = st.sp_recover_skill.wrapping_add(v);
    }
}

/// Adds 15 to `mp_recover_skill`, `hp_recover_skill` and `sp_recover_skill`, sets the regen flags.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    for k in KEYS {
        c.set_var(k, 15);
    }
    regen(w, a, 15);
    flags_bc(w, a, &[BuffFlag::HPRegenUp, BuffFlag::SPRegenUp, BuffFlag::MPRegenUp], true);
}

/// Subtracts the stored amounts and clears the regen flags.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        let st = &mut x.status;
        st.mp_recover_skill = st.mp_recover_skill.wrapping_sub(cast_i16(c.var(KEYS[0])));
        st.hp_recover_skill = st.hp_recover_skill.wrapping_sub(cast_i16(c.var(KEYS[1])));
        st.sp_recover_skill = st.sp_recover_skill.wrapping_sub(cast_i16(c.var(KEYS[2])));
    }
    flags_bc(w, a, &[BuffFlag::HPRegenUp, BuffFlag::SPRegenUp, BuffFlag::MPRegenUp], false);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    /// lv 1 on the PC's cell: the PC gets AllHealing 30000 and is healed (k -2.8); the plain mob is skipped.
    #[test]
    fn all_healing_lv1_trace() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        assert_eq!(tc(&mut fx, 3345, 1, pc, Some(pc)), 0);
        fx.script(MAG1);
        run_at(&mut fx, 3345, 1, pc, pc, pc);
        fx.rng_args();
        assert_eq!(core(&mut fx), [apply("AllHealing", pc, 30000), mag(1, Element::Holy, -2.8), mag(0, Element::Holy, 3.0)]);
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.sp_recover_skill), Ok(15));
    }

    /// A dead PC gets the revive prompt (TurningPurple, `t_int`) and the buff, no heal.
    #[test]
    fn all_healing_dead_pc_revive_prompt() {
        let mut fx = SkillFixture::new();
        let (pc, pa) = (fx.pc, fx.partner);
        set_flag(&mut fx.t.w, pc, BuffFlag::Dead, true);
        fx.script([]);
        run_at(&mut fx, 3345, 2, pa, pa, pc);
        fx.rng_args();
        assert!(test_flag(&fx.t.w, pc, BuffFlag::TurningPurple));
        assert_eq!(fx.t.w.actor(pc).map(|a| a.t_int["Revive"]), Ok(2));
        assert_eq!(core(&mut fx), [apply("AllHealing", pc, 50000), mag(0, Element::Holy, -3.2), mag(0, Element::Holy, 3.4)]);
    }

    /// Level above 5: nothing happens, no draw.
    #[test]
    fn all_healing_level_out_of_table() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        fx.script([]);
        run_at(&mut fx, 3345, 6, pc, pc, pc);
        assert!(fx.trace().is_empty());
        assert!(fx.rng_args().is_empty());
    }

    /// intentional: an Undead-flagged PC gets no buff and is damaged, not healed.
    #[test]
    fn all_healing_undead_pc_damaged() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        set_flag(&mut fx.t.w, pc, BuffFlag::Undead, true);
        fx.script(MAG.into_iter().chain(MAG));
        run_at(&mut fx, 3345, 1, pc, pc, pc);
        fx.rng_args();
        assert_eq!(core(&mut fx), [mag(1, Element::Holy, -2.8), mag(1, Element::Holy, 3.0)]);
    }
}
