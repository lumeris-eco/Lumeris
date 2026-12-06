//! Shared Bounty Hunter slash body and helpers. Not registered as a skill itself; the part slashes and the other
//! skills of this group call into it.

use lumeris_db::global::{ActorType, PossessionPosition};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::{check_valid_attack_target, possession_cancel};
use lumeris_skill::prelude::*;

/// A valid attack target, else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if d.is_some_and(|d| check_valid_attack_target(w, s, d)) { 0 } else { -14 }
}

/// A PC target rolls `rnd(0, 99) < 10+20*lv` to lose the possession at `pos`; then one physical attack with the weapon
/// element at `0.8+0.2*lv`. RNG: one roll (PC target only) → [`physical_attack_1` draws].
pub fn skill_proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8, pos: PossessionPosition) {
    if w.resolve(d).is_some_and(|a| a.actor.actor_type() == ActorType::Pc) {
        let rate = 10 + 20 * i32::from(lv);
        if w.rnd(0, 99) < rate {
            possession_cancel(w, d, pos);
        }
    }
    let factor = 0.8f32 + 0.2f32 * f32::from(lv);
    let element = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, element, factor);
}

pub(crate) use lumeris_skill::kit::common::{is_boss, weapon_element};

/// `table[lv]` on a level-indexed table.
// A level past the end uses the last entry; `None` only for an empty table.
pub(crate) fn at<T: Copy>(table: &[T], lv: u8) -> Option<T> {
    table.get(usize::from(lv)).or(table.last()).copied()
}


/// Test helpers shared by the skills of this group.
#[cfg(test)]
pub(crate) mod t {
    pub use lumeris_skill::testkit::{MOB_POS, PC_POS, SkillFixture};

    pub use crate::group09::reg::ROWS;
    pub use lumeris_skill::registry::SkillEntry;

    pub fn entry(id: u32) -> &'static SkillEntry {
        ROWS.iter().find(|e| e.id == id).expect("registered")
    }

    /// One PC→mob physical attack target on the fixture, in draw order: hit/avoid/crit/guard rolls that hit, atk 0..0,
    /// weapon wear `rnd(0,6000)` = 6000 (no wear).
    pub fn phys1() -> Vec<i32> {
        vec![6, 10, 40, 17, 0, 6000]
    }

    /// PC→PC: hit/avoid/crit, atk, weapon wear 6000, armor wear `rnd(0,3500)` 3500, then the possession-drop roll 99.
    pub fn phys_pc() -> Vec<i32> {
        vec![6, 10, 40, 0, 6000, 3500, 99]
    }

    /// partner/mob→mob: hit/avoid/crit/guard, atk (no wear).
    pub fn phys_npc() -> Vec<i32> {
        vec![6, 10, 40, 17, 0]
    }

    /// One PC→mob magic attack: atk, weapon wear 6000.
    pub fn mag1() -> Vec<i32> {
        vec![0, 6000]
    }

    /// A learned skill record `id` at `lv`.
    pub fn sk(id: u32, lv: u8) -> lumeris_db::skill::Skill {
        let data = lumeris_db::skill::SkillData { id, ..Default::default() };
        lumeris_db::skill::Skill { data: std::sync::Arc::new(data), level: lv, ..Default::default() }
    }

    pub fn phys_tr(n: usize, k: f32, overload: u8) -> lumeris_skill::prelude::Tr {
        lumeris_skill::prelude::Tr::Phys { n, element: 0, atk_bonus: k, def_type: 0, overload }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_arrays_clamp() {
        assert_eq!(at(&[0, 1, 2], 1), Some(1));
        assert_eq!(at(&[0, 1, 2], 9), Some(2));
        assert_eq!(at::<i32>(&[], 1), None);
    }
}
