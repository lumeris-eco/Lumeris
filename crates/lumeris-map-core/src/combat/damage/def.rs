//! Defence formulas, and the two defender-side damage cuts that `physical_attack`, `magic_attack` and
//! `calc_damage` all apply.

use lumeris_db::actor::Actor;
use lumeris_db::global::{DemForm, Element, PcRace};
use lumeris_db::status::{Stat, Status};

use super::DefType;
use super::hit_cri::AttackResult;
use crate::combat::numcast::cast_i32_f32;

fn is_mob(a: &Actor) -> bool {
    a.as_mob().is_some()
}

/// `def (+def_skill if mob)` and `def_add (+def_add_skill if mob)`; `mdef_pair` is the same for mdef.
fn def_pair(d: &Actor) -> (i32, i32) {
    let (st, mob) = (&d.status, is_mob(d));
    let def = i32::from(st.def) + if mob { i32::from(st.def_skill) } else { 0 };
    let def_add = i32::from(st.def_add) + if mob { i32::from(st.def_add_skill) } else { 0 };
    (def, def_add)
}

fn mdef_pair(d: &Actor) -> (i32, i32) {
    let (st, mob) = (&d.status, is_mob(d));
    let mdef = i32::from(st.mdef) + if mob { i32::from(st.mdef_skill) } else { 0 };
    let mdef_add = i32::from(st.mdef_add) + if mob { i32::from(st.mdef_add_skill) } else { 0 };
    (mdef, mdef_add)
}

/// `atk - def2` (or 1 when `atk <= def2`) times `dmgreduce`, truncated (the non-PC target branch).
fn non_pc(atk: i32, def2: i32, dmgreduce: f32) -> i32 {
    let divright = if atk > def2 { atk.wrapping_sub(def2) as f32 } else { 1.0 };
    cast_i32_f32(divright * dmgreduce)
}

/// Physical damage after defence. `ignore` is unused; `DefType`s without a case (`MDefIgnoreLeft` …
/// `DefIgnoreRight`) keep `def1 = def2 = 0`.
pub fn calc_phy_damage(s: &Actor, d: &Actor, def_type: DefType, atk: i32, ignore: f32, res: AttackResult) -> i32 {
    let _ = ignore;
    let (mut def1, mut def2) = match def_type {
        DefType::Def => def_pair(d),
        DefType::MDef => mdef_pair(d),
        DefType::IgnoreLeft => (0, def_pair(d).1),
        DefType::IgnoreRight => (def_pair(d).0, 0),
        _ => (0, 0),
    };
    if res == AttackResult::Critical {
        def2 = 0;
    }
    let purger = i32::from(s.status.purger_lv);
    if purger > 0 {
        def1 = (def1 - 10 * purger).max(0);
        def2 = cast_i32_f32(def2 as f32 * (1.0 - purger as f32 / 10.0));
    }
    def1 = def1.max(0);
    def2 = def2.max(0);
    let dt = &d.status;
    match d {
        Actor::Pc(pc) => {
            let vit = i32::from(pc.vit)
                + i32::from(dt.vit_rev)
                + i32::from(dt.vit_item)
                // the vit chip counts only for a DEM outside its normal form
                + i32::from(dt.chip(Stat::Vit, pc.race == PcRace::Dem && pc.form != DemForm::Normal))
                + i32::from(dt.vit_mario)
                + i32::from(dt.vit_skill);
            cast_i32_f32(atk as f32 * (1.0 - def1 as f32 / 100.0) - def2 as f32 - vit as f32 / 3.0)
        }
        _ => {
            let dmgreduce = if matches!(s, Actor::Pc(_)) && s.status.def_ratio_atk {
                1.0 + (def1 + i32::from(dt.vit_skill)) as f32 / 100.0
            } else {
                1.0 - def1 as f32 / 100.0
            };
            non_pc(atk, def2, dmgreduce)
        }
    }
}

/// Magic damage after defence. `ignore` is unused. `IgnoreLeft`/`IgnoreRight` read the mdef fields,
/// `DefIgnoreRight` reads `def`; no crit, Purger or `def_ratio_atk`.
pub fn calc_mag_damage(s: &Actor, d: &Actor, def_type: DefType, atk: i32, ignore: f32) -> i32 {
    let _ = ignore;
    let (mut def1, mut def2) = match def_type {
        DefType::Def => def_pair(d),
        DefType::MDef => mdef_pair(d),
        DefType::IgnoreLeft => (0, mdef_pair(d).1),
        DefType::IgnoreRight => (mdef_pair(d).0, 0),
        DefType::DefIgnoreRight => (def_pair(d).0, 0),
        _ => (0, 0),
    };
    let fm = usize::from(s.status.force_master_lv);
    if fm > 0 && def_type == DefType::MDef {
        // Force Master levels above 5 use the level-5 value
        def1 -= [24, 30, 36, 42, 50][fm.min(5) - 1];
    }
    def1 = def1.max(0);
    def2 = def2.max(0);
    match d {
        Actor::Pc(_) => cast_i32_f32(atk as f32 * (1.0 - def1 as f32 / 100.0) - def2 as f32),
        _ => non_pc(atk, def2, 1.0 - def1 as f32 / 100.0),
    }
}

/// The party cut on a target PC, shared by `physical_attack`, `magic_attack` and `calc_damage`: in a party with
/// `pt_dmg_down_iris < 100`, damage = trunc(damage * `pt_dmg_up_iris` / 100).
pub fn pt_dmg_down(in_party: bool, d: &Status, damage: i32) -> i32 {
    if in_party && d.pt_dmg_down_iris < 100 {
        // intentional, client-visible: gated on `pt_dmg_down_iris` but multiplies by `pt_dmg_up_iris`
        return cast_i32_f32(damage as f32 * (f32::from(d.pt_dmg_up_iris) / 100.0));
    }
    damage
}

/// The neutral/element damage-down pair on the target status `d`, shared by `physical_attack`, `magic_attack` and
/// `calc_damage`.
pub fn element_damage_down(d: &Status, element: Element, damage: i32) -> i32 {
    let mut damage = damage;
    if d.neutral_damage_down_rate > 0 && element == Element::Neutral {
        damage = cast_i32_f32(damage as f32 * (1.0 - f32::from(d.neutral_damage_down_rate) / 100.0));
    }
    // intentional, client-visible: the element branch is gated on the neutral rate
    if d.neutral_damage_down_rate > 0 && element != Element::Neutral {
        damage = cast_i32_f32(damage as f32 * (1.0 - f32::from(d.element_damage_down_rate) / 100.0));
    }
    damage
}
