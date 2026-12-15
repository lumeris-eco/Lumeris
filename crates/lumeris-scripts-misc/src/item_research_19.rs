//! Item events, research group 19: the beginner Surprise Box (Lv 30).

use futures::future::BoxFuture;
use lumeris_db::global::{PcGender, PcRace};
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};

/// Rental costumes last 30 days from opening the box.
pub(crate) const RENTAL_MINUTES: i32 = 30 * 24 * 60;

/// Male rental costume groups 1-3.
pub(crate) const MALE_SETS: [&[u32]; 3] = [
    &[50093602, 50044601, 50219302, 60138002, 50202002],
    &[60139104, 50223204, 50229803, 50118701, 50093901],
    &[60136502, 50220603, 50093001, 50045101],
];

/// Female rental costume groups 1-3.
pub(crate) const FEMALE_SETS: [&[u32]; 3] = [
    &[60139703, 50223603, 50119103, 50119402, 50223703],
    &[60141803, 50227003, 50093501, 50120704, 50120104],
    &[60140203, 50224303, 50120803, 50094201, 50044301],
];

const SURPRISE_BOX_LV30_ITEM: u32 = 10073601;
const SURPRISE_BOX_LV35_ITEM: u32 = 10073602;

/// Surprise Box (Lv 30) (90000724), item 10073601: opens at base level 30 and gives one 30-day rental costume set
/// plus Surprise Box (Lv 35). The Lv 15 box gives the race's own group (Emil 1, Titania 2, Dominion 3) and the Lv 20
/// and Lv 30 boxes each give one of the other two; which one is not known, so this box assumes the group two after
/// the race group (the Lv 20 box then takes the one right after it). DEM and raceless characters have no listed
/// group and get only the next box.
pub const SURPRISE_BOX_LV30: EventDef =
    event_def(90000724, "Script.ItemSpecific.S90000724", EventKind::Item, surprise_box_lv30);

fn surprise_box_lv30(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (level, race, gender) = ctx.pc_mut(|pc| (pc.level(), pc.race, pc.gender))?;
        if level < 30 {
            return ctx.say_t(0, "This box opens at base level 30.", "");
        }
        // security: the box and the next box change hands in one step, so a missing box or a full bag gives nothing
        if !ctx.exchange(&[(SURPRISE_BOX_LV30_ITEM, 1)], &[(SURPRISE_BOX_LV35_ITEM, 1)])? {
            return Ok(());
        }
        let race_group = match race {
            PcRace::Emil => Some(0),
            PcRace::Titania => Some(1),
            PcRace::Dominion => Some(2),
            PcRace::Dem | PcRace::None => None,
        };
        if let Some(g) = race_group {
            let sets = if gender == PcGender::Female { &FEMALE_SETS } else { &MALE_SETS };
            // security: the box is already taken above; rentals cannot go through `exchange`, and an item that does
            // not fit the bag goes to the warehouse
            for &id in sets[(g + 2) % 3] {
                ctx.give_item(id, 1, 0, RENTAL_MINUTES)?;
            }
        }
        ctx.play_sound(2040, false, 100, 50)
    })
}

pub static EVENTS: &[EventDef] = &[SURPRISE_BOX_LV30];
