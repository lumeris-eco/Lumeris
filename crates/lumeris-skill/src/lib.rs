//! Skill engine: registry and dispatch, hook bodies, `kit` helpers, passives and cast glue
//! (`engine`), mob AI, partner AI and pathfinding. Skill bodies live in the `lumeris-skill-defs-{1,2,3}` crates; the
//! binary wires them with `hooks::install(lumeris_skill::install(&[defs1::ROWS, defs2::ROWS, defs3::ROWS]))`.
//! `lib.rs`, `registry.rs`, `hooks_impl.rs`, `prelude.rs` and `testkit/` form the stable interface of the crate.

pub mod engine;
pub mod hooks_impl;
pub mod kit;
pub mod mob_ai;
pub mod partner_ai;
pub mod path;
pub mod prelude;
pub mod registry;
#[cfg(feature = "testkit")]
pub mod testkit;

use lumeris_map_core::hooks::Hooks;

use registry::{MOB_ROWS, PLAYER_ROWS, Registry, SkillEntry};

/// Builds the registry from every definition crate (after the partner skill-effect table is loaded), checks the
/// expected player and mob handler counts, adds the GenericPartnerSkill ids of the installed
/// game data and returns the hook table. Game data must be installed first.
pub fn install(crates: &[&'static [&'static [SkillEntry]]]) -> Hooks {
    let mut reg = Registry::build(crates);
    assert_eq!((reg.player.len(), reg.mob.len()), (PLAYER_ROWS, MOB_ROWS), "skill registry self-check");
    let generic = reg.add_generic_partner(lumeris_db::data::gd().partners.skill_effects.iter().map(|e| e.skill_id));
    tracing::info!("skills: {} player + {} mob handlers, {generic} GenericPartnerSkill ids (838 expected)", reg.player.len(), reg.mob.len());
    registry::set(reg);
    hooks_impl::HOOKS
}
