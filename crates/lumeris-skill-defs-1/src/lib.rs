//! Skill definitions, crate 1 of 3. `lib.rs`, `*/mod.rs` and `*/reg.rs` only list the modules and registry rows.

#![deny(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap)]
// a skill module named like its folder (`joker/joker.rs`) keeps that name
#![allow(clippy::module_inception)]

use lumeris_skill::registry::SkillEntry;

pub mod group01;
pub mod group02;
pub mod group03;
pub mod group04;
pub mod group05;
pub mod group06;

/// Every group's registry rows of this crate, for `lumeris_skill::install`.
pub static ROWS: &[&[SkillEntry]] = &[group01::reg::ROWS, group02::reg::ROWS, group03::reg::ROWS, group04::reg::ROWS, group05::reg::ROWS, group06::reg::ROWS];
