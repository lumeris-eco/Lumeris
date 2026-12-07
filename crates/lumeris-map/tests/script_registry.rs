//! Boot of the event script registry as `main` does it: no event id is defined twice across the script crates, and
//! every id of `tests/data/expected_event_ids.txt` is registered.

use std::collections::HashMap;

use lumeris_map_core::script::{EventDef, Registry};

/// The sets in `main`'s load order.
fn sets() -> Vec<&'static [EventDef]> {
    [
        &[&lumeris_scripts::EVENTS[..], &lumeris_scripts::portals::PORTALS[..]][..],
        lumeris_scripts_acropolis::SETS,
        lumeris_scripts_quests::SETS,
        lumeris_scripts_fields::SETS,
        lumeris_scripts_misc::SETS,
    ]
    .concat()
}

/// Ids defined twice in the game's own script data: the first in load order wins.
const ALLOWED_DUPLICATES: &[u32] = &[
    // the Hair Color and Hair Dye item scripts both define the hair dye items; Hair Color loads first
    11000416, 11000417, 11000418, 11000419, 11000420, 11000421, 11000422, 11000423, 11000424, 11000425, 11000426,
    11000427, 11000439, 11000440, 11000441, 11000442, 11000443, 11000444, 11000445, 11000446, 11000447, 90000052,
    90000053, 90000054, 90000055,
    // the Cat Clothes and Motion Learner item scripts both define the Nekomata motion items; Cat Clothes loads first
    90000511, 90000512, 90000513,
];

#[test]
fn no_event_id_is_defined_twice() {
    let mut seen: HashMap<u32, &str> = HashMap::new();
    let mut dups = Vec::new();
    for ev in sets().iter().flat_map(|s| s.iter()).filter(|e| e.id != 0) {
        if let Some(first) = seen.insert(ev.id, ev.name)
            && !ALLOWED_DUPLICATES.contains(&ev.id)
        {
            dups.push(format!("{} ({first} / {})", ev.id, ev.name));
        }
    }
    assert!(dups.is_empty(), "duplicate event ids: {dups:#?}");
}

#[test]
fn every_expected_event_is_registered() {
    let r = Registry::build(&sets());
    let data = include_str!("data/expected_event_ids.txt");
    let ids: Vec<u32> = data
        .lines()
        .filter_map(|l| l.split('#').next().map(str::trim).filter(|s| !s.is_empty()))
        .map(|s| s.parse().expect("event id"))
        .collect();
    assert!(!ids.is_empty());
    let missing: Vec<u32> = ids.into_iter().filter(|&id| !r.contains(id)).collect();
    assert!(missing.is_empty(), "events not registered: {missing:?}");
}
