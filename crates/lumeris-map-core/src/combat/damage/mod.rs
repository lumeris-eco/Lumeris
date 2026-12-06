//! The damage pipeline. Each kind of attack has one body (`physical::physical_attack`, `magic::magic_attack`,
//! `calc_damage::calc_damage`, `apply::apply_damage`) and a ladder of numbered entry points: each takes a longer
//! parameter list, fills the rest with defaults and calls the body. Skills pick the entry point whose parameters they
//! pass. Some entry points drop parameters on purpose (marked below); intentional, client-visible.
//!
//! | Function | Parameters (after `s, d, arg` unless stated) |
//! |---|---|
//! | [`physical_attack_1`] | one target, `element, atk_bonus` |
//! | [`physical_attack_2`] | target list, `element, atk_bonus` |
//! | [`physical_attack_3`] | list, `element, index, atk_bonus` |
//! | [`physical_attack_4`] | list, `def_type, element, index, atk_bonus, set_atk` |
//! | [`physical_attack_5`] | `…, set_atk, suck_blood, double_hate` |
//! | [`physical_attack_6`] | `…, double_hate, skill_hit_bonus, skill_cri_bonus` |
//! | [`physical_attack_7`] | `…, skill_cri_bonus, effect_name, lifetime, ignore` (drops all three) |
//! | [`physical_attack_8`] | `…, skill_cri_bonus, cri_damage_bonus, effect_name, lifetime, ignore` (full set) |
//! | [`magic_attack_1`] | one target, `element, matk_bonus` |
//! | [`magic_attack_2`] | one target, `element, matk_bonus, ignore` |
//! | [`magic_attack_3`] | one target, `element, element_value, matk_bonus` |
//! | [`magic_attack_4`] | one target, `def_type, element, matk_bonus` |
//! | [`magic_attack_5`] | one target, `def_type, element, element_value, matk_bonus` |
//! | [`magic_attack_6`] | list, `element, matk_bonus` |
//! | [`magic_attack_7`] | list, `element, element_value, matk_bonus` |
//! | [`magic_attack_8`] | list, `def_type, element, matk_bonus` |
//! | [`magic_attack_9`] | list, `def_type, element, element_value, matk_bonus` |
//! | [`magic_attack_10`] | list, `element, element_value, matk_bonus, index` |
//! | [`magic_attack_11`] | list, `def_type, element, element_value, matk_bonus, index` |
//! | [`magic_attack_12`] | list, `def_type, element, matk_bonus, index, set_atk` |
//! | [`magic_attack_13`] | list, `def_type, element, element_value, matk_bonus, index, set_atk` |
//! | [`magic_attack_14`] | `…, index, set_atk, no_reflect` (drops `no_reflect`) |
//! | [`magic_attack_15`] | `…, no_reflect, suck_blood, weapon_attack, ignore` (drops `no_reflect`) |
//! | [`magic_attack_16`] | `…, matk_bonus, mcri_damage_bonus, index, set_atk, no_reflect, suck_blood, weapon_attack, ignore` (full set) |
//! | [`fix_attack_1`] | one target, `element, damage` |
//! | [`fix_attack_2`] | list, `element, damage` |
//! | [`apply_damage_1`] | `s, d, damage, arg2` |
//! | [`apply_damage_2`] | `s, d, damage, double_hate, arg2` |
//! | [`do_damage_1`] | `is_phy, s, d, arg, def_type, element, ele_value, atk_bonus, ignore` (drops `ignore`) |
//! | [`do_damage_2`] | `…, atk_bonus, skill_cri_bonus, cri_damage_bonus, ignore` (full set) |
//! | [`calc_damage_1`] | `is_phy, s, d, arg, def_type, element, ele_value, atk_bonus, ignore` (drops `ignore`) |
//! | [`calc_damage_2`] | `…, atk_bonus, skill_cri_bonus, cri_damage_bonus, ignore` |
//! | [`calc_damage_3`] | as [`calc_damage_2`], returns `(damage, res)` |
//! | [`calc_damage::cause_damage`] | `s, d, damage, ignore_shield` |
#![deny(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap)]
#![allow(clippy::too_many_arguments)]

pub mod ammo;
pub mod apply;
pub mod calc_damage;
pub mod checkbuff;
pub mod def;
pub mod element;
pub mod hit_cri;
pub mod magic;
pub mod physical;
pub mod possession;
pub mod wear;

use lumeris_db::global::Element;
use lumeris_db::ids::ActorKey;

pub use calc_damage::cause_damage;
pub use hit_cri::AttackResult;

use crate::combat::numcast;
use crate::events::SkillArg;
use crate::testkit::trace::Tr;
use crate::world::World;

/// Puts a thread-local nesting value back on drop: a panic caught by the map step must not leave the physical/magic
/// depth or the counter flag set for every later attack on that thread.
struct Restore<T: Copy + 'static>(&'static std::thread::LocalKey<std::cell::Cell<T>>, T);

impl<T: Copy + 'static> Drop for Restore<T> {
    fn drop(&mut self) {
        self.0.set(self.1);
    }
}

#[test]
fn restore_survives_panic() {
    thread_local!(static N: std::cell::Cell<u32> = const { std::cell::Cell::new(0) });
    let r = std::panic::catch_unwind(|| {
        let _g = Restore(&N, 0);
        N.set(1);
        panic!("nested attack");
    });
    assert!(r.is_err());
    assert_eq!(N.get(), 0);
}

/// Which defence values an attack reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum DefType {
    Def = 0,
    MDef = 1,
    IgnoreAll = 2,
    IgnoreLeft = 3,
    IgnoreRight = 4,
    MDefIgnoreLeft = 5,
    MdefIgnoreRight = 6,
    DefIgnoreLeft = 7,
    DefIgnoreRight = 8,
}

/// The full parameter set of the `physical_attack` body.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PhysOpts {
    pub def_type: DefType,
    pub element: Element,
    pub index: i32,
    pub atk_bonus: f32,
    pub set_atk: bool,
    pub suck_blood: f32,
    pub double_hate: bool,
    pub skill_hit_bonus: i32,
    pub skill_cri_bonus: i32,
    pub cri_damage_bonus: i32,
    pub effect_name: &'static str,
    pub lifetime: i32,
    pub ignore: f32,
}

impl PhysOpts {
    /// Defaults: `Def`, index 0, no bonuses, `"noeffect"`.
    fn base(element: Element, atk_bonus: f32) -> Self {
        Self {
            def_type: DefType::Def,
            element,
            index: 0,
            atk_bonus,
            set_atk: false,
            suck_blood: 0.0,
            double_hate: false,
            skill_hit_bonus: 0,
            skill_cri_bonus: 0,
            cri_damage_bonus: 0,
            effect_name: "noeffect",
            lifetime: 0,
            ignore: 0.0,
        }
    }
}

/// The full parameter set of the `magic_attack` body.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MagOpts {
    pub def_type: DefType,
    pub element: Element,
    pub element_value: i32,
    pub matk_bonus: f32,
    pub mcri_damage_bonus: i32,
    pub index: i32,
    pub set_atk: bool,
    pub no_reflect: bool,
    pub suck_blood: f32,
    pub weapon_attack: bool,
    pub ignore: f32,
}

impl MagOpts {
    /// Defaults: `MDef`, element value 50, index 0, everything else off.
    fn base(element: Element, matk_bonus: f32) -> Self {
        Self {
            def_type: DefType::MDef,
            element,
            element_value: 50,
            matk_bonus,
            mcri_damage_bonus: 0,
            index: 0,
            set_atk: false,
            no_reflect: false,
            suck_blood: 0.0,
            weapon_attack: false,
            ignore: 0.0,
        }
    }
}

/// The full parameter set of the `calc_damage` / `do_damage` bodies after `is_phy, s, d, arg`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CalcOpts {
    pub def_type: DefType,
    pub element: Element,
    pub ele_value: i32,
    pub atk_bonus: f32,
    pub skill_cri_bonus: i32,
    pub cri_damage_bonus: i32,
    pub ignore: f32,
}

fn phys(w: &mut World, s: ActorKey, d: &[ActorKey], arg: &mut SkillArg, o: PhysOpts, overload: u8) -> i32 {
    crate::trace!(w, Tr::Phys {
        n: d.len(),
        element: o.element as u8,
        atk_bonus: o.atk_bonus,
        def_type: o.def_type as u8,
        overload
    });
    physical::physical_attack(w, s, d, arg, &o)
}

fn mag(w: &mut World, s: ActorKey, d: &[ActorKey], arg: &mut SkillArg, o: MagOpts) -> i32 {
    crate::trace!(w, Tr::Magic { n: d.len(), element: o.element as u8, k: o.matk_bonus });
    magic::magic_attack(w, s, d, arg, &o)
}

/// Physical attack on one target with `element` and `atk_bonus`.
pub fn physical_attack_1(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, element: Element, atk_bonus: f32) -> i32 {
    phys(w, s, &[d], arg, PhysOpts::base(element, atk_bonus), 1)
}

/// Physical attack on a target list with `element` and `atk_bonus`.
pub fn physical_attack_2(w: &mut World, s: ActorKey, d: &[ActorKey], arg: &mut SkillArg, element: Element, atk_bonus: f32) -> i32 {
    phys(w, s, d, arg, PhysOpts::base(element, atk_bonus), 2)
}

/// Physical attack on a target list, results written from `index` in `arg`.
pub fn physical_attack_3(w: &mut World, s: ActorKey, d: &[ActorKey], arg: &mut SkillArg, element: Element, index: i32, atk_bonus: f32) -> i32 {
    phys(w, s, d, arg, PhysOpts { index, ..PhysOpts::base(element, atk_bonus) }, 3)
}

/// Physical attack with `def_type`, `index` and `set_atk` (with `set_atk`, `atk_bonus` is the attack itself).
pub fn physical_attack_4(
    w: &mut World,
    s: ActorKey,
    d: &[ActorKey],
    arg: &mut SkillArg,
    def_type: DefType,
    element: Element,
    index: i32,
    atk_bonus: f32,
    set_atk: bool,
) -> i32 {
    phys(w, s, d, arg, PhysOpts { def_type, index, set_atk, ..PhysOpts::base(element, atk_bonus) }, 4)
}

/// As [`physical_attack_4`] plus `suck_blood` and `double_hate`.
pub fn physical_attack_5(
    w: &mut World,
    s: ActorKey,
    d: &[ActorKey],
    arg: &mut SkillArg,
    def_type: DefType,
    element: Element,
    index: i32,
    atk_bonus: f32,
    set_atk: bool,
    suck_blood: f32,
    double_hate: bool,
) -> i32 {
    let o = PhysOpts { def_type, index, set_atk, suck_blood, double_hate, ..PhysOpts::base(element, atk_bonus) };
    phys(w, s, d, arg, o, 5)
}

/// As [`physical_attack_5`] plus the skill hit and crit bonuses.
pub fn physical_attack_6(
    w: &mut World,
    s: ActorKey,
    d: &[ActorKey],
    arg: &mut SkillArg,
    def_type: DefType,
    element: Element,
    index: i32,
    atk_bonus: f32,
    set_atk: bool,
    suck_blood: f32,
    double_hate: bool,
    skill_hit_bonus: i32,
    skill_cri_bonus: i32,
) -> i32 {
    let o = PhysOpts {
        def_type,
        index,
        set_atk,
        suck_blood,
        double_hate,
        skill_hit_bonus,
        skill_cri_bonus,
        ..PhysOpts::base(element, atk_bonus)
    };
    phys(w, s, d, arg, o, 6)
}

/// As [`physical_attack_6`] plus `effect_name`, `lifetime` and `ignore`.
// intentional, client-visible: this entry point uses the defaults `0, "noeffect", 0` and drops effect_name,
// lifetime and ignore
pub fn physical_attack_7(
    w: &mut World,
    s: ActorKey,
    d: &[ActorKey],
    arg: &mut SkillArg,
    def_type: DefType,
    element: Element,
    index: i32,
    atk_bonus: f32,
    set_atk: bool,
    suck_blood: f32,
    double_hate: bool,
    skill_hit_bonus: i32,
    skill_cri_bonus: i32,
    effect_name: &'static str,
    lifetime: i32,
    ignore: f32,
) -> i32 {
    let _ = (effect_name, lifetime, ignore);
    let o = PhysOpts {
        def_type,
        index,
        set_atk,
        suck_blood,
        double_hate,
        skill_hit_bonus,
        skill_cri_bonus,
        ..PhysOpts::base(element, atk_bonus)
    };
    phys(w, s, d, arg, o, 7)
}

/// Physical attack with the full parameter set.
pub fn physical_attack_8(
    w: &mut World,
    s: ActorKey,
    d: &[ActorKey],
    arg: &mut SkillArg,
    def_type: DefType,
    element: Element,
    index: i32,
    atk_bonus: f32,
    set_atk: bool,
    suck_blood: f32,
    double_hate: bool,
    skill_hit_bonus: i32,
    skill_cri_bonus: i32,
    cri_damage_bonus: i32,
    effect_name: &'static str,
    lifetime: i32,
    ignore: f32,
) -> i32 {
    let o = PhysOpts {
        def_type,
        element,
        index,
        atk_bonus,
        set_atk,
        suck_blood,
        double_hate,
        skill_hit_bonus,
        skill_cri_bonus,
        cri_damage_bonus,
        effect_name,
        lifetime,
        ignore,
    };
    phys(w, s, d, arg, o, 8)
}

/// Magic attack on one target with `element` and `matk_bonus`.
pub fn magic_attack_1(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, element: Element, matk_bonus: f32) -> i32 {
    mag(w, s, &[d], arg, MagOpts::base(element, matk_bonus))
}

/// Magic attack on one target with `element`, `matk_bonus` and `ignore`.
pub fn magic_attack_2(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, element: Element, matk_bonus: f32, ignore: f32) -> i32 {
    mag(w, s, &[d], arg, MagOpts { ignore, ..MagOpts::base(element, matk_bonus) })
}

/// Magic attack on one target with `element`, `element_value` and `matk_bonus`.
pub fn magic_attack_3(
    w: &mut World,
    s: ActorKey,
    d: ActorKey,
    arg: &mut SkillArg,
    element: Element,
    element_value: i32,
    matk_bonus: f32,
) -> i32 {
    mag(w, s, &[d], arg, MagOpts { element_value, ..MagOpts::base(element, matk_bonus) })
}

/// Magic attack on one target with `def_type`, `element` and `matk_bonus`.
pub fn magic_attack_4(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, def_type: DefType, element: Element, matk_bonus: f32) -> i32 {
    mag(w, s, &[d], arg, MagOpts { def_type, ..MagOpts::base(element, matk_bonus) })
}

/// Magic attack on one target with `def_type`, `element`, `element_value` and `matk_bonus`.
pub fn magic_attack_5(
    w: &mut World,
    s: ActorKey,
    d: ActorKey,
    arg: &mut SkillArg,
    def_type: DefType,
    element: Element,
    element_value: i32,
    matk_bonus: f32,
) -> i32 {
    mag(w, s, &[d], arg, MagOpts { def_type, element_value, ..MagOpts::base(element, matk_bonus) })
}

/// Magic attack on a target list with `element` and `matk_bonus`.
pub fn magic_attack_6(w: &mut World, s: ActorKey, d: &[ActorKey], arg: &mut SkillArg, element: Element, matk_bonus: f32) -> i32 {
    mag(w, s, d, arg, MagOpts::base(element, matk_bonus))
}

/// Magic attack on a target list with `element`, `element_value` and `matk_bonus`.
pub fn magic_attack_7(
    w: &mut World,
    s: ActorKey,
    d: &[ActorKey],
    arg: &mut SkillArg,
    element: Element,
    element_value: i32,
    matk_bonus: f32,
) -> i32 {
    mag(w, s, d, arg, MagOpts { element_value, ..MagOpts::base(element, matk_bonus) })
}

/// Magic attack on a target list with `def_type`, `element` and `matk_bonus`.
pub fn magic_attack_8(w: &mut World, s: ActorKey, d: &[ActorKey], arg: &mut SkillArg, def_type: DefType, element: Element, matk_bonus: f32) -> i32 {
    mag(w, s, d, arg, MagOpts { def_type, ..MagOpts::base(element, matk_bonus) })
}

/// Magic attack on a target list with `def_type`, `element`, `element_value` and `matk_bonus`.
pub fn magic_attack_9(
    w: &mut World,
    s: ActorKey,
    d: &[ActorKey],
    arg: &mut SkillArg,
    def_type: DefType,
    element: Element,
    element_value: i32,
    matk_bonus: f32,
) -> i32 {
    mag(w, s, d, arg, MagOpts { def_type, element_value, ..MagOpts::base(element, matk_bonus) })
}

/// Magic attack on a target list, results written from `index` in `arg`.
pub fn magic_attack_10(
    w: &mut World,
    s: ActorKey,
    d: &[ActorKey],
    arg: &mut SkillArg,
    element: Element,
    element_value: i32,
    matk_bonus: f32,
    index: i32,
) -> i32 {
    mag(w, s, d, arg, MagOpts { element_value, index, ..MagOpts::base(element, matk_bonus) })
}

/// As [`magic_attack_10`] plus `def_type`.
pub fn magic_attack_11(
    w: &mut World,
    s: ActorKey,
    d: &[ActorKey],
    arg: &mut SkillArg,
    def_type: DefType,
    element: Element,
    element_value: i32,
    matk_bonus: f32,
    index: i32,
) -> i32 {
    mag(w, s, d, arg, MagOpts { def_type, element_value, index, ..MagOpts::base(element, matk_bonus) })
}

/// Magic attack with `def_type`, `index` and `set_atk` (with `set_atk`, `matk_bonus` is the attack itself),
/// element value 50.
pub fn magic_attack_12(
    w: &mut World,
    s: ActorKey,
    d: &[ActorKey],
    arg: &mut SkillArg,
    def_type: DefType,
    element: Element,
    matk_bonus: f32,
    index: i32,
    set_atk: bool,
) -> i32 {
    mag(w, s, d, arg, MagOpts { def_type, index, set_atk, ..MagOpts::base(element, matk_bonus) })
}

/// As [`magic_attack_12`] with an explicit `element_value`.
pub fn magic_attack_13(
    w: &mut World,
    s: ActorKey,
    d: &[ActorKey],
    arg: &mut SkillArg,
    def_type: DefType,
    element: Element,
    element_value: i32,
    matk_bonus: f32,
    index: i32,
    set_atk: bool,
) -> i32 {
    mag(w, s, d, arg, MagOpts { def_type, element_value, index, set_atk, ..MagOpts::base(element, matk_bonus) })
}

/// As [`magic_attack_13`] plus `no_reflect`.
// intentional, client-visible: uses the defaults `false, 0`, so no_reflect never reaches the body
pub fn magic_attack_14(
    w: &mut World,
    s: ActorKey,
    d: &[ActorKey],
    arg: &mut SkillArg,
    def_type: DefType,
    element: Element,
    element_value: i32,
    matk_bonus: f32,
    index: i32,
    set_atk: bool,
    no_reflect: bool,
) -> i32 {
    let _ = no_reflect;
    mag(w, s, d, arg, MagOpts { def_type, element_value, index, set_atk, ..MagOpts::base(element, matk_bonus) })
}

/// As [`magic_attack_14`] plus `suck_blood`, `weapon_attack` and `ignore`. Drops `no_reflect` as
/// [`magic_attack_14`] does.
pub fn magic_attack_15(
    w: &mut World,
    s: ActorKey,
    d: &[ActorKey],
    arg: &mut SkillArg,
    def_type: DefType,
    element: Element,
    element_value: i32,
    matk_bonus: f32,
    index: i32,
    set_atk: bool,
    no_reflect: bool,
    suck_blood: f32,
    weapon_attack: bool,
    ignore: f32,
) -> i32 {
    let _ = no_reflect;
    let o = MagOpts {
        def_type,
        element_value,
        index,
        set_atk,
        suck_blood,
        weapon_attack,
        ignore,
        ..MagOpts::base(element, matk_bonus)
    };
    mag(w, s, d, arg, o)
}

/// Magic attack with the full parameter set.
pub fn magic_attack_16(
    w: &mut World,
    s: ActorKey,
    d: &[ActorKey],
    arg: &mut SkillArg,
    def_type: DefType,
    element: Element,
    element_value: i32,
    matk_bonus: f32,
    mcri_damage_bonus: i32,
    index: i32,
    set_atk: bool,
    no_reflect: bool,
    suck_blood: f32,
    weapon_attack: bool,
    ignore: f32,
) -> i32 {
    let o = MagOpts {
        def_type,
        element,
        element_value,
        matk_bonus,
        mcri_damage_bonus,
        index,
        set_atk,
        no_reflect,
        suck_blood,
        weapon_attack,
        ignore,
    };
    mag(w, s, d, arg, o)
}

/// Fixed-damage attack on one target.
pub fn fix_attack_1(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, element: Element, damage: f32) {
    fix_attack_2(w, s, &[d], arg, element, damage);
}

/// Fixed-damage attack on a target list: `magic_attack_13(s, d, arg, IgnoreAll, element, 50, damage, 0, true)`.
pub fn fix_attack_2(w: &mut World, s: ActorKey, d: &[ActorKey], arg: &mut SkillArg, element: Element, damage: f32) {
    crate::trace!(w, Tr::Fix { dmg: numcast::cast_i32_f32(damage) });
    magic_attack_13(w, s, d, arg, DefType::IgnoreAll, element, 50, damage, 0, true);
}

/// `apply_damage` without double hate.
pub fn apply_damage_1(w: &mut World, s: ActorKey, d: ActorKey, damage: i32, arg2: Option<&mut SkillArg>) {
    apply::apply_damage(w, s, d, damage, false, arg2);
}

/// `apply_damage` with `double_hate`.
pub fn apply_damage_2(w: &mut World, s: ActorKey, d: ActorKey, damage: i32, double_hate: bool, arg2: Option<&mut SkillArg>) {
    apply::apply_damage(w, s, d, damage, double_hate, arg2);
}

/// `do_damage` without skill crit bonuses.
// intentional, client-visible: `ignore` is replaced by 0
pub fn do_damage_1(
    w: &mut World,
    is_phy: bool,
    s: ActorKey,
    d: ActorKey,
    arg: Option<&mut SkillArg>,
    def_type: DefType,
    element: Element,
    ele_value: i32,
    atk_bonus: f32,
    ignore: f32,
) {
    let _ = ignore;
    let o = CalcOpts { def_type, element, ele_value, atk_bonus, skill_cri_bonus: 0, cri_damage_bonus: 0, ignore: 0.0 };
    calc_damage::do_damage(w, is_phy, s, d, arg, &o);
}

/// `do_damage` with the full parameter set.
pub fn do_damage_2(
    w: &mut World,
    is_phy: bool,
    s: ActorKey,
    d: ActorKey,
    arg: Option<&mut SkillArg>,
    def_type: DefType,
    element: Element,
    ele_value: i32,
    atk_bonus: f32,
    skill_cri_bonus: i32,
    cri_damage_bonus: i32,
    ignore: f32,
) {
    let o = CalcOpts { def_type, element, ele_value, atk_bonus, skill_cri_bonus, cri_damage_bonus, ignore };
    calc_damage::do_damage(w, is_phy, s, d, arg, &o);
}

/// `calc_damage` without skill crit bonuses; returns the damage. `ignore` is replaced by 0, as in `do_damage_1`.
pub fn calc_damage_1(
    w: &mut World,
    is_phy: bool,
    s: ActorKey,
    d: ActorKey,
    arg: Option<&mut SkillArg>,
    def_type: DefType,
    element: Element,
    ele_value: i32,
    atk_bonus: f32,
    ignore: f32,
) -> i32 {
    let _ = ignore;
    let o = CalcOpts { def_type, element, ele_value, atk_bonus, skill_cri_bonus: 0, cri_damage_bonus: 0, ignore: 0.0 };
    calc_damage::calc_damage(w, is_phy, s, d, arg, &o).0
}

/// `calc_damage` with skill crit bonuses; returns the damage.
pub fn calc_damage_2(
    w: &mut World,
    is_phy: bool,
    s: ActorKey,
    d: ActorKey,
    arg: Option<&mut SkillArg>,
    def_type: DefType,
    element: Element,
    ele_value: i32,
    atk_bonus: f32,
    skill_cri_bonus: i32,
    cri_damage_bonus: i32,
    ignore: f32,
) -> i32 {
    let o = CalcOpts { def_type, element, ele_value, atk_bonus, skill_cri_bonus, cri_damage_bonus, ignore };
    calc_damage::calc_damage(w, is_phy, s, d, arg, &o).0
}

/// `calc_damage` with the full parameter set; returns `(damage, res)`.
pub fn calc_damage_3(
    w: &mut World,
    is_phy: bool,
    s: ActorKey,
    d: ActorKey,
    arg: Option<&mut SkillArg>,
    def_type: DefType,
    element: Element,
    ele_value: i32,
    atk_bonus: f32,
    skill_cri_bonus: i32,
    cri_damage_bonus: i32,
    ignore: f32,
) -> (i32, AttackResult) {
    let o = CalcOpts { def_type, element, ele_value, atk_bonus, skill_cri_bonus, cri_damage_bonus, ignore };
    calc_damage::calc_damage(w, is_phy, s, d, arg, &o)
}
