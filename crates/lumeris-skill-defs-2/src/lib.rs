//! Skill definitions, crate 2 of 3. `lib.rs`, `*/mod.rs` and `*/reg.rs` only list the modules and registry rows.

#![deny(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap)]
// a skill module named like its folder (`joker/joker.rs`) keeps that name
#![allow(clippy::module_inception)]

use lumeris_skill::registry::SkillEntry;

pub mod group07;
pub mod group08;
pub mod group09;
pub mod group10;
pub mod group11;
pub mod group12;

/// Every group table of this crate, for `lumeris_skill::install`.
pub static ROWS: &[&[SkillEntry]] = &[group07::reg::ROWS, group08::reg::ROWS, group09::reg::ROWS, group10::reg::ROWS, group11::reg::ROWS, group12::reg::ROWS];
