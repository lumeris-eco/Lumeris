//! Agopolis Downtown: Shabotan's event is registered (Rokey's tutorial talk moved to the Amis tutorial).

use lumeris_scripts_acropolis::agopolis_city_downtown_5::EVENTS;

const SHABOTAN: u32 = 18001601;

#[test]
fn registry_holds_the_tutorial_almas() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    assert_eq!(r.get(SHABOTAN).unwrap().name, "Script.M10024000.S18001601");
}
