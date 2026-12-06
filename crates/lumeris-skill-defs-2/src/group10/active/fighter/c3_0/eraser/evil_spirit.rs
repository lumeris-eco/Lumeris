//! Eraser skill Evil Spirit: four stabs that may lower the target's stats.
//! Registered ids: 2516.

use lumeris_db::buff::BuffFlag;
use lumeris_db::global::AttackType;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill::set_next_combo_skill;
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_map_core::events::SkillArgType;
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::kit::common::lv_index;
use lumeris_skill::kit::var_stat::add;
use lumeris_skill::prelude::*;

use crate::group10::active::fighter::c2_2::gunner::fast_draw::weapon_element;
use crate::group10::active::fighter::c3_0::eraser::avoid_communion::{bc, flag};

const VALUE: [i32; 4] = [0, 15, 17, 20];

/// Requires a valid attack target, else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if d.is_some_and(|d| check_valid_attack_target(w, s, d)) { 0 } else { -14 }
}

/// `arg_type = Attack`, STAB, next combo 2543, one `physical_attack_2` on `[d] × 4`, k `1.5+0.5·lv`; then
/// `rnd(0, 100) < 20·lv` puts "EvilSpirit" on `d` for `15000+15000·lv` ms (a plain roll: bosses are affected).
/// RNG: [`physical_attack_2` draws] → one `rnd(0, 100)`.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = 1.5f32 + 0.5f32 * f32::from(lv);
    let life = 15000 + 15000 * i32::from(lv);
    let rate = i32::from(20u8.wrapping_mul(lv)); // `20·lv` wraps as a u8
    arg.arg_type = SkillArgType::Attack;
    arg.attack_type = AttackType::Stab as u8;
    set_next_combo_skill(w, s, 2543);
    let e = weapon_element(w, s);
    physical_attack_2(w, s, &[d; 4], arg, e, factor);
    // the debuff roll comes after the physical draws
    if w.rnd(0, 100) < rate {
        let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
        additions::apply(w, d, default_buff(arg.skill.clone(), "EvilSpirit", life, life, beh));
    }
}

type Fields = &'static [(&'static str, var_stat::Field)];

/// `(variable, field)` per stat; the PC lowers AGI/DEX/VIT, others the derived avoid/hit/def.
fn fields(pc: bool, l: usize) -> Fields {
    const PC1: Fields = &[("EvilSpirit_agi_down", |s| &mut s.agi_skill)];
    const PC2: Fields = &[
        ("EvilSpirit_agi_down", |s| &mut s.agi_skill),
        ("EvilSpirit_dex_down", |s| &mut s.dex_skill),
        ("EvilSpirit_vit_down", |s| &mut s.vit_skill),
    ];
    const NPC1: Fields =
        &[("EvilSpirit_agi_down", |s| &mut s.avoid_melee_skill), ("EvilSpirit_agi_down", |s| &mut s.avoid_ranged_skill)];
    const NPC2: Fields = &[
        ("EvilSpirit_agi_down", |s| &mut s.avoid_melee_skill),
        ("EvilSpirit_agi_down", |s| &mut s.avoid_ranged_skill),
        ("EvilSpirit_dex_down", |s| &mut s.hit_melee_skill),
        ("EvilSpirit_dex_down", |s| &mut s.hit_ranged_skill),
        ("EvilSpirit_vit_down", |s| &mut s.def_skill),
    ];
    match (pc, l >= 2) {
        (true, false) => PC1,
        (true, true) => PC2,
        (false, false) => NPC1,
        (false, true) => NPC2,
    }
}

fn flags(w: &mut World, a: ActorKey, l: usize, on: bool) {
    flag(w, a, BuffFlag::AGIDown, on);
    if l >= 2 {
        flag(w, a, BuffFlag::DEXDown, on);
        flag(w, a, BuffFlag::VITDown, on);
    }
}

/// Lowers the stats by `VALUE[level]` (stored per variable), sets the flags, BC (sent to the actor itself only for
/// a PC).
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let l = lv_index(c);
    // a level outside the table lowers nothing
    let Some(&v) = VALUE.get(l) else { return };
    let pc = w.pc(a).is_ok();
    for &(name, f) in fields(pc, l) {
        c.set_var(name, v);
        add(w, a, f, v.wrapping_neg());
    }
    flags(w, a, l, true);
    bc(w, a, pc);
}

/// Restores the stored stat changes, clears the flags, BC (sent to the actor itself only for a PC).
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let l = lv_index(c);
    let pc = w.pc(a).is_ok();
    for &(name, f) in fields(pc, l) {
        add(w, a, f, c.var(name));
    }
    flags(w, a, l, false);
    bc(w, a, pc);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::{cast, run};

    #[test]
    fn evil_spirit_try_cast_needs_a_valid_target() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 2516, 1, pc, pc), -14);
    }

    /// lv 2 on the mob: 4 hits, then draw 39 (< 40) applies EvilSpirit 45 s: avoid -17, hit -17, def -17.
    #[test]
    fn evil_spirit_lv2_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        let hit = [6, 10, 40, 17, 50, 0];
        let mut s = vec![6, 10, 40, 17, 0];
        for _ in 0..3 {
            s.extend(hit);
        }
        s.extend([6000, 39]);
        fx.script(s);
        let arg = run(&mut fx, 2516, 2, pc, mob);
        assert_eq!(arg.attack_type, AttackType::Stab as u8);
        let tr = fx.trace();
        assert_eq!(tr[0], Tr::Phys { n: 4, element: 0, atk_bonus: 2.5, def_type: 0, overload: 2 });
        assert_eq!(tr[1], Tr::Apply { name: "EvilSpirit".into(), target: mob, life: 45000 });
        let st = |fx: &SkillFixture| {
            fx.t.w.actor(mob).map(|a| (a.status.avoid_melee_skill, a.status.hit_ranged_skill, a.status.def_skill))
        };
        assert_eq!(st(&fx), Ok((-17, -17, -17)));
        additions::remove(&mut fx.t.w, mob, "EvilSpirit");
        assert_eq!(st(&fx), Ok((0, 0, 0)));
        assert_eq!(fx.rng_args().last(), Some(&(0, 100)));
    }
}
