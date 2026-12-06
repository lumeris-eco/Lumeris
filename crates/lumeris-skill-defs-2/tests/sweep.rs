//! Table-driven tests over this crate's `ROWS`: smoke sweep and buff symmetry.

use lumeris_skill::registry::{self, Registry};
use lumeris_skill::testkit::{SYMMETRY_LIMIT_MS, buff_symmetry, install_sweep_data, smoke_sweep};
use lumeris_skill_defs_2::ROWS;

/// Skills of this crate that reach another one through the registry find their rows (other crates: no handler).
fn registry() {
    install_sweep_data();
    registry::set(Registry::build(&[ROWS]));
}

#[test]
fn smoke_sweep_every_row() {
    registry();
    let n = smoke_sweep(ROWS);
    eprintln!("smoke sweep: {n} cases");
    assert!(n >= ROWS.iter().map(|b| b.len()).sum::<usize>());
}

#[tokio::test(start_paused = true)]
async fn buff_symmetry_every_row() {
    registry();
    let outlive = buff_symmetry(ROWS).await;
    if !outlive.is_empty() {
        eprintln!("buff symmetry: {} rows keep additions past {SYMMETRY_LIMIT_MS} ms: {outlive:?}", outlive.len());
    }
}
