//! Skill definitions, crate 3 of 3.

#![deny(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap)]
// a skill module may share the name of its folder (`cardinal/cardinal.rs`)
#![allow(clippy::module_inception)]

use lumeris_skill::registry::SkillEntry;

pub mod group13;
pub mod group14;
pub mod group15;
pub mod group16;
pub mod group17;
pub mod group18;
pub mod cof;
pub mod extra;
pub mod sunflower;

/// Every registry table of this crate, for `lumeris_skill::install`.
pub static ROWS: &[&[SkillEntry]] = &[group13::reg::ROWS, group14::reg::ROWS, group15::reg::ROWS, group16::reg::ROWS, group17::reg::ROWS, group18::reg::ROWS, cof::reg::ROWS, extra::reg::ROWS, sunflower::reg::ROWS];
