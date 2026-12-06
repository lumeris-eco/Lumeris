//! Gladiator skill Disarm: a hit that weakens a mob or strips a PC's hands.
//! Registered ids: 2528.

use lumeris_db::buff::BuffFlag;
use lumeris_db::data::gd;
use lumeris_db::global::ActorType;
use lumeris_db::item::{ContainerType, EquipSlot};
use lumeris_db::status::Status;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::cast_i16_f32;
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::check_mob_type;
use lumeris_map_core::item::equip::on_item_move;
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::kit::common::lv_index;
use lumeris_skill::kit::var_stat::add;
use lumeris_skill::prelude::*;

use crate::group10::active::fighter::c2_2::gunner::fast_draw::weapon_element;
use crate::group10::active::fighter::c3_0::eraser::avoid_communion::{bc, flag};

const MOB_FLAGS: [BuffFlag; 4] =
    [BuffFlag::MinAtkDown, BuffFlag::MaxAtkDown, BuffFlag::MinMagicAtkDown, BuffFlag::MaxMagicAtkDown];

type Row = (&'static str, fn(&Status) -> u16, var_stat::Field);
const MOB_ROWS: [Row; 8] = [
    ("DisarmMOB_MAXATK1_DOWN", |s| s.max_atk1, |s| &mut s.max_atk1_skill),
    ("DisarmMOB_MAXATK2_DOWN", |s| s.max_atk2, |s| &mut s.max_atk2_skill),
    ("DisarmMOB_MAXATK3_DOWN", |s| s.max_atk3, |s| &mut s.max_atk3_skill),
    ("DisarmMOB_MINATK1_DOWN", |s| s.min_atk1, |s| &mut s.min_atk1_skill),
    ("DisarmMOB_MINATK2_DOWN", |s| s.min_atk2, |s| &mut s.min_atk2_skill),
    ("DisarmMOB_MINATK3_DOWN", |s| s.min_atk3, |s| &mut s.min_atk3_skill),
    ("DisarmMOB_MAXMATK_DOWN", |s| s.max_matk, |s| &mut s.max_matk_skill),
    ("DisarmMOB_MINMATK_DOWN", |s| s.min_matk, |s| &mut s.min_matk_skill),
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// One `physical_attack_1` on `d`, k `1+0.5·lv`; a mob gets `"DisarmMOB"` (`15000+5000·lv` ms, a boss
/// `4000+2000·lv`); a PC gets `"DisarmPC"` (`4000+2000·lv` ms) and its RIGHT_HAND then LEFT_HAND items move to the
/// body through the client item-move handler. RNG: [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // security: a caster cannot hit and disarm itself; a self-target does nothing
    if d == s {
        return;
    }
    let factor = 1f32 + 0.5f32 * f32::from(lv);
    let l = i32::from(lv);
    let e = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, e, factor);
    let Some((ty, boss)) = w.resolve(d).map(|a| (a.actor.actor_type(), check_mob_type(&a.actor, "boss"))) else {
        return;
    };
    if ty == ActorType::Mob {
        let life = if boss { 4000 + 2000 * l } else { 15000 + 5000 * l };
        let beh = FnBehavior { start: Some(start_mob), end: Some(end_mob), ..Default::default() };
        additions::apply(w, d, default_buff(arg.skill.clone(), "DisarmMOB", life, life, beh));
    }
    if ty == ActorType::Pc {
        let life = 4000 + 2000 * l;
        let beh = FnBehavior { start: Some(start_pc), end: Some(end_pc), ..Default::default() };
        additions::apply(w, d, default_buff(arg.skill.clone(), "DisarmPC", life, life, beh));
        for hand in [EquipSlot::RightHand, EquipSlot::LeftHand] {
            unequip(w, d, hand);
        }
    }
}

/// Moves the item of the main slot that `hand` belongs to into the body through `on_item_move`.
// A hand without a main-slot entry is skipped.
fn unequip(w: &mut World, pc: ActorKey, hand: EquipSlot) {
    let Some((slot, stack)) = w.pc(pc).ok().and_then(|p| {
        let inv = &p.inventory;
        let main = *inv.equipment(hand)?.equip_slots(&gd().items.items).first()?;
        let it = inv.equipment(main)?;
        Some((it.slot, it.stack))
    }) else {
        return;
    };
    on_item_move(w, pc, slot, ContainerType::Body as u8, stack, false);
}

/// Lowers VIT by `10·level` (16-bit wrap, stored), sets the flag, BC.
fn start_pc(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = i32::from(10i16.wrapping_mul(i16::try_from(lv_index(c)).unwrap_or(0)));
    c.set_var("DisarmPC_VIT_DOWN", v);
    add(w, a, |s| &mut s.vit_skill, v.wrapping_neg());
    flag(w, a, BuffFlag::VITDown, true);
    bc(w, a, true);
}

/// Restores the stored VIT, clears the flag, BC.
fn end_pc(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    add(w, a, |s| &mut s.vit_skill, c.var("DisarmPC_VIT_DOWN"));
    flag(w, a, BuffFlag::VITDown, false);
    bc(w, a, true);
}

/// Lowers every atk/matk `*_skill` stat by `base × (0.15+0.05·level)` truncated to i16 (stored), sets the flags, BC.
fn start_mob(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let k = 0.15f32 + 0.05f32 * u8::try_from(lv_index(c)).map_or(0.0, f32::from);
    let Ok(x) = w.actor(a) else { return };
    let downs = MOB_ROWS.map(|(_, base, _)| i32::from(cast_i16_f32(f32::from(base(&x.status)) * k)));
    for ((name, _, f), v) in MOB_ROWS.into_iter().zip(downs) {
        c.set_var(name, v);
        add(w, a, f, v.wrapping_neg());
    }
    for f in MOB_FLAGS {
        flag(w, a, f, true);
    }
    bc(w, a, true);
}

/// Restores the stored atk/matk changes, clears the flags, BC.
fn end_mob(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    for (name, _, f) in MOB_ROWS {
        add(w, a, f, c.var(name));
    }
    for f in MOB_FLAGS {
        flag(w, a, f, false);
    }
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::{PHYS, run};

    /// lv 1 on the mob: DisarmMOB 20 s, max_atk1 200 → -40.
    #[test]
    fn disarm_lv1_mob_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            a.status.max_atk1 = 200;
        }
        fx.script(PHYS);
        run(&mut fx, 2528, 1, pc, mob);
        let tr = fx.trace();
        assert_eq!(tr[1], Tr::Apply { name: "DisarmMOB".into(), target: mob, life: 20000 });
        assert_eq!(fx.t.w.actor(mob).map(|a| a.status.max_atk1_skill), Ok(-40));
        additions::remove(&mut fx.t.w, mob, "DisarmMOB");
        assert_eq!(fx.t.w.actor(mob).map(|a| a.status.max_atk1_skill), Ok(0));
        fx.rng_args();
    }

    /// The DisarmPC buff at lv 2: vit -20, VITDown; reverted on removal (the fixture has no items to unequip).
    #[test]
    fn disarm_pc_buff_lv2() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        let skill = Some(lumeris_db::skill::Skill { level: 2, ..Default::default() });
        let beh = FnBehavior { start: Some(start_pc), end: Some(end_pc), ..Default::default() };
        additions::apply(&mut fx.t.w, pc, default_buff(skill, "DisarmPC", 8000, 8000, beh));
        let st = |fx: &SkillFixture| fx.t.w.actor(pc).map(|a| (a.status.vit_skill, a.buff.test(BuffFlag::VITDown)));
        assert_eq!(st(&fx), Ok((-20, true)));
        additions::remove(&mut fx.t.w, pc, "DisarmPC");
        assert_eq!(st(&fx), Ok((0, false)));
    }

    /// A self-targeted Disarm does nothing.
    #[test]
    fn disarm_self_target_does_nothing() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        run(&mut fx, 2528, 1, pc, pc);
        assert!(fx.trace().is_empty());
    }
}
