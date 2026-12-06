//! The public step functions exist with the expected signatures (compile-time check) and the world steps.

mod common;

use lumeris_map_core::world::World;
use lumeris_map_core::{HResult, SessionId};

type Step = fn(&mut World, SessionId) -> HResult;

#[test]
fn unit_steps_exist() {
    use lumeris_map_core::*;
    let steps: [Step; 14] = [
        world::actors::on_logout,
        pc::on_logout,
        script::on_logout,
        item::on_logout,
        item::window::on_logout,
        social::on_logout,
        quest::on_logout,
        combat::on_logout,
        partner::on_logout,
        housing::on_logout,
        content::on_logout,
        timed::on_logout,
        world::actors::on_map_loaded,
        pc::on_map_loaded,
    ];
    let loaded: [Step; 10] = [
        script::on_map_loaded,
        item::on_map_loaded,
        item::window::on_map_loaded,
        social::on_map_loaded,
        quest::on_map_loaded,
        combat::on_map_loaded,
        partner::on_map_loaded,
        housing::on_map_loaded,
        content::on_map_loaded,
        timed::on_map_loaded,
    ];
    let mut tw = common::TestWorld::new();
    for f in steps.iter().chain(&loaded) {
        assert!(f(&mut tw.w, SessionId(1)).is_ok());
    }
}

#[test]
fn server_step_runs() {
    let srv = lumeris_map_core::server::Server::new(World::new(), None);
    let n = srv.step(lumeris_map_core::server::StepKind::Console, |w| w.sessions.len());
    assert_eq!(n, 0);
}
