//! Edge sweep (overflow/indexing hunt) on the fixture data only: no skill rows, so every level gets a synthetic
//! skill. Its own binary: game data installs once per process.

use lumeris_map_core::testkit::install_fixture;
use lumeris_skill::registry::{self, Registry};
use lumeris_skill::testkit::{Caster, edge_sweep};
use lumeris_skill_defs_2::ROWS;

fn edge(c: Caster) {
    install_fixture();
    registry::set(Registry::build(&[ROWS]));
    let (n, fails) = edge_sweep(ROWS, c);
    eprintln!("edge sweep (no data) {c:?}: {n} cases, {} panics", fails.len());
    assert!(fails.is_empty(), "{} panics:\n{}", fails.len(), fails.join("\n"));
}

#[test]
fn edge_sweep_pc() {
    edge(Caster::Pc);
}

#[test]
fn edge_sweep_mob() {
    edge(Caster::Mob);
}

#[test]
fn edge_sweep_partner() {
    edge(Caster::Partner);
}
