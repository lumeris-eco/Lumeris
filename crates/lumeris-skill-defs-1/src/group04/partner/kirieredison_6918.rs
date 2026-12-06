//! Partner skill 6918: kirieredison, an area heal, revive prompt and regeneration buff that hurts the undead.
//! Registered ids: 6918.

use lumeris_db::buff::BuffFlag;
use lumeris_db::global::ActorType;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::cast_i16;
use lumeris_map_core::combat::damage::{DefType, magic_attack_6, magic_attack_8};
use lumeris_skill::kit::{area, default_buff};
use lumeris_skill::prelude::*;

use super::partner_support_skills::common::{Step, bc, dead, flag, revive_prompt, set_flag};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Every actor within 200 of the ground cell: PCs (alive → heal, dead → revive prompt, then the "AllHealing" regen
/// buff unless undead; undead flag → damage list), partners/pets (alive → heal, undead flag → damage list), undead
/// mobs (damage list); `magic_attack_8(heal, IgnoreAll, Holy, -5.0)` then `magic_attack_6(damage, Holy, -6.0)`.
/// RNG: [`magic_attack_8` draws] then [`magic_attack_6` draws].
// intentional: the -6.0 call heals an undead-flagged PC/partner a second time (the sign flip tests the undead
// status, not the flag), and there is no attack-target check (enemy players are healed)
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let Some((x, y)) = area::ground(w, s, arg) else { return };
    let Some(map_id) = w.resolve(s).map(|a| a.actor.map_id) else { return };
    let name = w.resolve(s).map(|a| a.actor.name.clone()).unwrap_or_default();
    let msg = format!("Player {name} is requesting you to revive them");
    let (mut heal, mut hurt) = (Vec::new(), Vec::new());
    for act in area::area_xy(w, map_id, x, y, 200, true) {
        let Some(ty) = w.resolve(act).map(|a| a.actor.actor_type()) else { continue };
        let undead = flag(w, act, BuffFlag::Undead);
        match ty {
            ActorType::Pc => {
                if !dead(w, act) {
                    heal.push(act);
                } else if !flag(w, act, BuffFlag::TurningPurple) {
                    // a PC without a session gets no prompt packets
                    revive_prompt(w, act, lv, ("Revive", &name), &[Step::Bc, Step::Event, Step::Msg(&msg)]);
                }
                if !additions::has(w, act, "AllHealing") && !undead {
                    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
                    additions::apply(w, act, default_buff(arg.skill.clone(), "AllHealing", 120000, 120000, beh));
                }
                if undead {
                    hurt.push(act);
                }
            }
            ActorType::Partner | ActorType::Pet => {
                if !dead(w, act) {
                    heal.push(act);
                }
                if undead {
                    hurt.push(act);
                }
            }
            ActorType::Mob
                if w.resolve(act).and_then(|a| a.actor.as_mob()).and_then(|m| m.base_data.as_ref()).is_some_and(|b| b.undead) =>
            {
                hurt.push(act);
            }
            _ => {}
        }
    }
    magic_attack_8(w, s, &heal, arg, DefType::IgnoreAll, Element::Holy, -5.0);
    magic_attack_6(w, s, &hurt, arg, Element::Holy, -6.0);
}

const KEYS: [&str; 3] = ["AllHealing_MP", "AllHealing_HP", "AllHealing_SP"];

fn regen(w: &mut World, a: ActorKey, v: [i16; 3], on: bool) {
    if let Ok(x) = w.actor_mut(a) {
        let st = &mut x.status;
        st.mp_recover_skill = st.mp_recover_skill.wrapping_add(v[0]);
        st.hp_recover_skill = st.hp_recover_skill.wrapping_add(v[1]);
        st.sp_recover_skill = st.sp_recover_skill.wrapping_add(v[2]);
    }
    for f in [BuffFlag::HPRegenUp, BuffFlag::SPRegenUp, BuffFlag::MPRegenUp] {
        set_flag(w, a, f, on);
    }
    bc(w, a, true);
}

/// Buff start: HP/MP/SP regeneration +15 each (stored), regen icons on.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    for k in KEYS {
        c.set_var(k, 15);
    }
    regen(w, a, [15; 3], true);
}

/// Buff end: takes the stored regeneration back, regen icons off.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = KEYS.map(|k| cast_i16(c.var(k)).wrapping_neg());
    regen(w, a, v, false);
}

#[cfg(test)]
mod tests {
    use lumeris_db::global::{pos_x16to8, pos_y16to8};
    use lumeris_skill::testkit::{PC_POS, SkillFixture};

    use super::*;
    use crate::group04::partner::partner_support_skills::common::relement;

    fn run(fx: &mut SkillFixture, draws: &[i32]) {
        let pa = fx.partner;
        let info = fx.t.w.maps[&fx.t.w.actor(pa).unwrap().map_id].info;
        let mut arg = fx.arg(6918, 1, pa, pa);
        arg.x = pos_x16to8(PC_POS.0, info.width);
        arg.y = pos_y16to8(PC_POS.1, info.height);
        fx.script(draws.iter().copied());
        fx.t.step(|w| proc(w, pa, pa, &mut arg, 1));
    }

    /// At the PC's cell: the PC gets AllHealing, PC and partner are healed (k -5.0); the plain mob is skipped.
    #[test]
    fn kirieredison_trace() {
        let mut fx = SkillFixture::new();
        run(&mut fx, &[0, 0]);
        assert_eq!(fx.rng_args(), [(0, 0), (0, 0)]);
        let pc = fx.pc;
        assert_eq!(
            fx.trace(),
            [
                Tr::Apply { name: "AllHealing".into(), target: pc, life: 120000 },
                Tr::Magic { n: 2, element: Element::Holy as u8, k: -5.0 },
                relement(),
                Tr::Magic { n: 0, element: Element::Holy as u8, k: -6.0 },
            ]
        );
        assert_eq!(fx.t.w.actor(pc).unwrap().status.sp_recover_skill, 15);
    }

    /// An undead-flagged PC is healed twice (both lists) and gets no "AllHealing".
    #[test]
    fn kirieredison_undead_pc_healed_twice() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        set_flag(&mut fx.t.w, pc, BuffFlag::Undead, true);
        run(&mut fx, &[0, 0, 0]);
        assert_eq!(fx.rng_args(), [(0, 0); 3]);
        assert_eq!(
            fx.trace(),
            [
                Tr::Magic { n: 2, element: Element::Holy as u8, k: -5.0 },
                relement(),
                Tr::Magic { n: 1, element: Element::Holy as u8, k: -6.0 },
                relement(),
            ]
        );
    }
}
