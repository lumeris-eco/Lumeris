//! `checkbuff` and `checkdebuff`: the buff-driven damage adjustments and the ApplyPoison proc of an attack.

use lumeris_db::buff::BuffFlag;
use lumeris_db::data::gd;
use lumeris_db::global::{Element, pos_x8to16, pos_x16to8, pos_y8to16, pos_y16to8};
use lumeris_db::ids::ActorKey;

use super::hit_cri::AttackResult;
use super::{DefType, calc_damage_1, cause_damage};
use crate::combat::additions;
use crate::combat::numcast::{cast_i32_f32, cast_i32_f64, cast_u8};
use crate::combat::skill::show_effect_on_actor;
use crate::combat::skill_util::{show_effect_at, show_effect_by_actor, show_vessel};
use crate::events::SkillArg;
use crate::pc::ride_pet;
use crate::world::World;
use crate::world::movement::teleport_actor;

/// Adjusts `damage` from `s` to `d` by the buffs of both sides. `arg` and `ty` are unused; a vanished actor returns
/// 0. `damage` is the input, the local result starts from it (scaled by the attacker's damage rate).
/// RNG: [ShieldReflect: the nested `cause_damage` draws] → [ApplyPoison: the nested `calc_damage_1` draws].
pub fn checkbuff(w: &mut World, s: ActorKey, d: ActorKey, arg: Option<&mut SkillArg>, ty: u8, damage: i32) -> i32 {
    let _ = (arg, ty);
    let (Some(sa), Some(da)) = (w.resolve(s), w.resolve(d)) else { return 0 };
    let mut dmg = cast_i32_f32(damage as f32 * sa.actor.status.damage_rate);
    let (ride, fictitious) = da.actor.as_pc().map_or((false, false), |pc| (ride_pet(w, pc), pc.fictitious));
    if ride {
        dmg = if damage > 0 { cast_i32_f32(damage as f32 * 2.0) } else { cast_i32_f64(f64::from(damage) * 0.3) };
    }
    if fictitious {
        show_vessel(w, d, 0, damage, 0, AttackResult::Hit);
        show_effect_on_actor(w, d, 4174);
        dmg = if damage > 0 { damage.wrapping_neg() } else { damage };
    }
    if damage > 0 && additions::has(w, d, "Substitute") {
        substitute(w, s, d, &mut dmg);
    }
    let reflect = |w: &World, k| additions::has(w, k, "ShieldReflect");
    if reflect(w, d) && !(reflect(w, d) && reflect(w, s)) && w.pc(s).is_ok() {
        show_effect_by_actor(w, d, 5092);
        cause_damage(w, d, s, damage, false);
        show_vessel(w, s, damage, 0, 0, AttackResult::Hit);
        dmg = 0;
    }
    if additions::has(w, s, "ApplyPoison") {
        let Ok(sa) = w.actor(s) else { return 0 };
        let mut fac = sa.t_int["PoisonDamageUP"] as f32 / 100.0;
        if additions::has(w, d, "Poison1") {
            fac *= 1.5;
        }
        let dp = calc_damage_1(w, false, s, d, None, DefType::MDef, Element::Dark, 50, fac, 0.0);
        dmg = dmg.wrapping_add(dp);
        show_effect_on_actor(w, d, 8048);
    }
    if w.actor(s).is_ok_and(|a| a.buff.test(BuffFlag::SoulHand)) {
        dmg = damage.wrapping_mul(2);
    }
    if w.actor(d).is_ok_and(|a| a.buff.test(BuffFlag::SoulHand)) {
        dmg = if damage > 0 { damage.wrapping_mul(3) } else { cast_i32_f32(damage as f32 * 0.2) };
    }
    dmg
}

/// The Substitute swap back to the recorded tile.
fn substitute(w: &mut World, s: ActorKey, d: ActorKey, dmg: &mut i32) {
    let Ok(da) = w.actor(d) else { return };
    let (rx, ry) = (da.t_int["SubstituteRecordX"], da.t_int["SubstituteRecordY"]);
    if rx == 0 || ry == 0 {
        return;
    }
    let (mw, mh) = gd().maps.get_or_template(da.map_id).map_or((0, 0), |m| (m.width, m.height));
    let (dx, dy) = (da.x, da.y);
    *dmg = 0;
    let (x, y) = (cast_u8(rx), cast_u8(ry));
    additions::remove(w, d, "Substitute");
    if let Ok(da) = w.actor_mut(d) {
        // intentional: `SubstituteRecordX` is reset twice and `SubstituteRecordY` keeps its value
        da.t_int["SubstituteRecordX"] = 0;
        da.t_int["SubstituteRecordX"] = 0;
    }
    let (px, py) = (pos_x8to16(x, mw), pos_y8to16(y, mh));
    show_effect_at(w, d, pos_x16to8(dx, mw), pos_y16to8(dy, mh), 4251);
    // intentional, client-visible: a 10 s `invisible` addition is applied to the attacker, not the defender
    additions::apply(w, s, additions::concrete::invisible(None, 10000));
    teleport_actor(w, d, px, py);
}

/// The ApplyPoison proc of a physical hit (type 0): a roll against `ApplyPoisonRate`, then Poison on the target.
/// RNG: one `rnd(0,100)` when s has ApplyPoison and type 0 → [the nested `calc_damage_1` draws].
pub fn checkdebuff(w: &mut World, s: ActorKey, d: ActorKey, arg: Option<&mut SkillArg>, ty: u8) {
    if ty != 0 || !additions::has(w, s, "ApplyPoison") {
        return;
    }
    let Ok(sa) = w.actor(s) else { return };
    let (rate, research) = (sa.t_int["ApplyPoisonRate"], sa.t_int["PoisonResearchUp"]);
    // proc roll
    if w.rnd(0, 100) >= rate {
        return;
    }
    let factor = if research != 0 { 1.0 + research as f32 * 0.5 } else { 1.0 };
    let skill = arg.as_ref().and_then(|a| a.skill.clone());
    let dmg = calc_damage_1(w, false, s, d, arg, DefType::MDef, Element::Holy, 50, factor, 0.0);
    // intentional: the damage is passed as the Poison lifetime
    let b = additions::concrete::poison(w, skill, d, dmg);
    additions::apply(w, d, b);
    show_effect_on_actor(w, d, 4126);
}
