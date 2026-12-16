//! Every story field stage places its bosses and the PC on walkable cells of its map.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_scripts_quests::main_story_walk::{FIELDS, field_maps};

#[tokio::test]
async fn field_stages_stand_on_walkable_cells() {
    if support::no_pg() {
        return;
    }
    let maps = field_maps();
    let Some(s) = support::start(&[], &maps).await else {
        return;
    };
    s.step(|w| {
        let mut bad = Vec::new();
        for f in FIELDS {
            for st in f.stages() {
                let info = w.maps[&st.field].info;
                for (what, (x, y)) in [("boss", st.at), ("entry", st.enter)] {
                    if info.walkable_at(x, y).is_none_or(|c| c == 0) {
                        bad.push(format!(
                            "step {} map {} {what} ({x},{y}), nearest {:?}",
                            f.step,
                            st.field,
                            near(info, x, y)
                        ));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "cells not walkable:\n{}", bad.join("\n"));
    });
}

/// The walkable cell nearest to (x, y).
fn near(i: &lumeris_db::map::info::MapInfo, x: u8, y: u8) -> Option<(u8, u8)> {
    let mut best: Option<(i32, u8, u8)> = None;
    for cy in 0..i.height {
        for cx in 0..i.width {
            if i.walkable_at(cx as u8, cy as u8).is_some_and(|c| c != 0) {
                let d = (cx as i32 - x as i32).pow(2) + (cy as i32 - y as i32).pow(2);
                if best.is_none_or(|(bd, _, _)| d < bd) {
                    best = Some((d, cx as u8, cy as u8));
                }
            }
        }
    }
    best.map(|(_, x, y)| (x, y))
}
