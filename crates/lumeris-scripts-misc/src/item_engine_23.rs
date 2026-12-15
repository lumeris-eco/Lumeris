//! Item events, engine group 23: books used at given spots. The Book of Rebirth writes one page per town spot (the
//! Novice's way to the Joker rebirth); the Unemployed Book is stamped near three NPCs in the "Free Travel" tutorial
//! of Joker's Big Brother (agopolis_city_downtown_3.rs). Sources: see the item source notes.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};

/// Character variable holding the written pages of the Book of Rebirth, one bit per entry of `REBIRTH_SPOTS`.
pub const REBIRTH_PAGES: &str = "RebirthBookPages";

/// Map, inclusive x range, inclusive y range.
type Spot = (u32, (u8, u8), (u8, u8));

/// The seven spots: map, inclusive x range, inclusive y range (a 7x7 area per the sources; the ranges are as given
/// there). guess: only the day map of each town counts.
const REBIRTH_SPOTS: [Spot; 7] = [
    (10065000, (49, 52), (85, 90)),   // Northern Promenade, the circle in the middle of the street
    (10023000, (126, 130), (93, 97)), // Uptown, before the guild building
    (10060000, (107, 112), (142, 146)), // Morg City
    (10062000, (71, 77), (216, 217)), // Tonka Island, before the statue
    (10059000, (98, 104), (44, 50)),  // Mai Mai Island, 101+-3, 47+-3
    (10063100, (45, 51), (54, 60)),   // Upper Iron City, 48+-3, 57+-3
    (10057000, (49, 54), (86, 90)),   // Fareast City, the road by the farming NPC
];

/// Index in `REBIRTH_SPOTS` of the spot holding cell (x, y) of `map`.
fn rebirth_spot(map: u32, x: u8, y: u8) -> Option<usize> {
    REBIRTH_SPOTS
        .iter()
        .position(|&(m, (x0, x1), (y0, y1))| m == map && (x0..=x1).contains(&x) && (y0..=y1).contains(&y))
}

/// Book of Rebirth: A Journey to Find Yourself (90000358), item 10048017: at one of the seven spots writes that
/// spot's page; works while possessing. The book is kept: Mucha reads the seven pages at the rebirth.
pub const S90000358: EventDef = event_def(90000358, "Script.ItemSpecific.S90000358", EventKind::Item, rebirth_book);

fn rebirth_book(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (map, x, y) = ctx.pc_cell()?;
        let Some(i) = rebirth_spot(map, x, y) else {
            // guess: the text away from the spots
            return ctx.say_t(0, "The pages stay blank.$RThis is not the right place.", "");
        };
        let bit = 1 << i;
        let pages = ctx.pc_mut(|pc| pc.c_int[REBIRTH_PAGES])?;
        if pages & bit != 0 {
            // guess: the text at a spot already written
            return ctx.say_t(0, "This page has already been written.", "");
        }
        let pages = pages | bit;
        ctx.pc_mut(|pc| pc.c_int[REBIRTH_PAGES] = pages)?;
        // guess: the texts
        if pages == (1 << REBIRTH_SPOTS.len()) - 1 {
            ctx.say_t(0, "The last page has been written.$RShow the book to Mucha.", "")
        } else {
            ctx.say_t(0, "A new page has been written.", "")
        }
    })
}

/// Character variable of the Free Travel tutorial: bit 0 Joker's Big Brother, bit 1 the Beginner's Guide, bit 2 a
/// Guild Merchant (read by agopolis_city_downtown_3.rs).
pub const FREE_TRAVEL: &str = "FreeTravelBook";
/// Joker's Big Brother, Downtown.
const JOKER: u32 = 18000394;
/// The NPC groups to visit, in bit order: Joker's Big Brother; the Beginner's Guide on the Acropolis East Bridge; the
/// two Guild Merchants of Downtown.
const FREE_TRAVEL_NPCS: [&[u32]; 3] = [&[JOKER], &[11000532], &[11000055, 11000619]];
/// The book counts within this many cells of the NPC.
const FREE_TRAVEL_RANGE: u8 = 2;
/// Navi steps: book used before Joker's Big Brother, then before the others.
const NAVI_JOKER: u32 = 10000650;
const NAVI_OTHERS: u32 = 10000660;

/// Unemployed Book: Free Travel (90000450), item 10048018: within 2 cells of an NPC of the tour stamps that NPC's
/// bit; the book is kept until Joker's Big Brother takes it back.
pub const S90000450: EventDef = event_def(90000450, "Script.ItemSpecific.S90000450", EventKind::Item, free_travel_book);

fn free_travel_book(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let mut at = None;
        for (i, npcs) in FREE_TRAVEL_NPCS.iter().enumerate() {
            for &npc in *npcs {
                if ctx.npc_cell_distance(npc)?.is_some_and(|d| d <= FREE_TRAVEL_RANGE) {
                    at = Some(i);
                }
            }
        }
        let Some(i) = at else {
            // guess: the text away from the NPCs
            return ctx.say_t(0, "Nothing is written yet.$RTry opening it near someone$Rwho can tell you about the town.", "");
        };
        let bit = 1 << i;
        let stamps = ctx.pc_mut(|pc| pc.c_int[FREE_TRAVEL])?;
        if stamps & bit != 0 {
            // guess: the text
            return ctx.say_t(0, "This page has already been filled in.", "");
        }
        let stamps = stamps | bit;
        ctx.pc_mut(|pc| pc.c_int[FREE_TRAVEL] = stamps)?;
        if i == 0 {
            ctx.navi_quest_completed_up(NAVI_JOKER)?;
        }
        if stamps & 0b110 == 0b110 {
            ctx.navi_quest_completed_up(NAVI_OTHERS)?;
        }
        // guess: the texts
        if stamps == 0b111 {
            ctx.say_t(0, "Every page has been filled in.$RReport to Joker's Big Brother.", "")
        } else {
            ctx.say_t(0, "A new page has been filled in.", "")
        }
    })
}

pub static EVENTS: &[EventDef] = &[S90000358, S90000450];

#[cfg(test)]
mod tests {
    use super::rebirth_spot;

    #[test]
    fn rebirth_spots_cover_the_listed_areas() {
        assert_eq!(rebirth_spot(10023000, 128, 95), Some(1));
        assert_eq!(rebirth_spot(10023000, 131, 95), None);
        assert_eq!(rebirth_spot(10059000, 98, 50), Some(4));
        assert_eq!(rebirth_spot(10063100, 48, 61), None);
        assert_eq!(rebirth_spot(10057000, 49, 86), Some(6));
        assert_eq!(rebirth_spot(10057002, 49, 86), None);
    }
}
