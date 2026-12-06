//! Edge sweep (overflow/indexing hunt) with the real game data when present (see `edge_nodata.rs` for the fixture
//! data), one test per caster.

use lumeris_skill::registry::{self, Registry};
use lumeris_skill::testkit::{Caster, edge_sweep, install_sweep_data};
use lumeris_skill_defs_2::ROWS;

fn edge(c: Caster) {
    install_sweep_data();
    registry::set(Registry::build(&[ROWS]));
    let (n, fails) = edge_sweep(ROWS, c);
    eprintln!("edge sweep {c:?}: {n} cases, {} panics", fails.len());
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
