//! Item events, engine group 01: partner changes that keep the partner (Black Wolf, Wise/Sphar Sphinx, Cannon
//! Carriers). Sources: see the item source notes.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult, USED_ITEM};

const ANOTHER_WOLF: u32 = 10012611;
/// Golden Wolf (partner 10136010) -> Black Wolf (partner 10136013).
const WOLF: [(u32, u32); 1] = [(10035650, 10035651)];
/// Intimidation, Fang Bind, Strike Fang, Limitation Edge, Strengthening Hunting (Specialized): the partner list lists the
/// hunting cube among the Black Wolf's skills and as the one lost on an account move, so it is a cube given here.
const WOLF_CUBES: [u32; 5] = [68310620, 68310621, 68310622, 68310623, 68400300];

const ROSETTA_STONE: u32 = 10146700;
const POWER_STONE: u32 = 10146701;
const SPHINX: u32 = 10142200;
const WISE_SPHINX: u32 = 10142201;
const SPHAR_SPHINX: u32 = 10142202;

const CARRIER_CANNON: u32 = 10168900;
/// Crawler and Mini Carrier (green, red, purple, blue, yellow, rock, white, fluffy) -> the Cannon Carrier of the same
/// colour, by item name in item.csv (the cannon ids run green, red, purple, blue, yellow, fur, white, rock).
const CARRIERS: [(u32, u32); 16] = [
    (10007581, 10169000),
    (10007582, 10169001),
    (10007583, 10169002),
    (10007584, 10169003),
    (10007585, 10169004),
    (10007586, 10169007),
    (10007587, 10169006),
    (10007588, 10169005),
    (10007589, 10169100),
    (10007590, 10169101),
    (10007591, 10169102),
    (10007592, 10169103),
    (10007593, 10169104),
    (10007594, 10169107),
    (10007595, 10169106),
    (10007596, 10169105),
];
/// The cube columns of every Cannon Carrier row in partner_info.csv (30615-30619) as cube items: Cure Shot, Flare
/// Burst, Poison Grenade, Vital Shot, Rouse Body.
const CANNON_CUBES: [u32; 5] = [68310615, 68310616, 68310617, 68310618, 68310619];

/// The Power of Another Wolf (90000813), item 10012611: with the Golden Wolf summoned, it becomes the Black Wolf with
/// its level, trust and skills, and the player gets the Black Wolf's cubes. Without one the item stays.
pub const S90000813: EventDef =
    event_def(90000813, "Script.ItemSpecific.S90000813", EventKind::Item, another_wolf);

fn another_wolf(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(evolve(ctx, ANOTHER_WOLF, &WOLF, &WOLF_CUBES))
}

/// Carrier-Only Cannon (90000812), item 10168900: with a Crawler or Mini Carrier summoned, it becomes the Cannon
/// Carrier of its colour with Base Lv, trust and skills kept, and the player gets the new partner's cubes.
pub const S90000812: EventDef =
    event_def(90000812, "Script.ItemSpecific.S90000812", EventKind::Item, carrier_cannon);

fn carrier_cannon(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(evolve(ctx, CARRIER_CANNON, &CARRIERS, &CANNON_CUBES))
}

/// Changes the summoned partner, then takes the used item and gives the cubes in one step.
async fn evolve(ctx: &mut ScriptCtx, used: u32, pairs: &[(u32, u32)], cubes: &[u32]) -> ScriptResult {
    // the item is checked before the change, so a used-up stack cannot change a partner for free
    if ctx.count_item(used)? == 0 || ctx.change_partner(pairs, 0, false)?.is_none() {
        return Ok(());
    }
    let give: Vec<(u32, u16)> = cubes.iter().map(|&c| (c, 1)).collect();
    // guess: with a bag too full for the cubes the item is still used up (the partner has changed and its own cubes
    // are equipped on summon anyway); the cube items are then not given
    if !ctx.exchange(&[(used, 1)], &give)? {
        ctx.take_item(used, 1)?;
    }
    Ok(())
}

/// Rosetta Stone and Power Stone (90000726), items 10146700 / 10146701, used with the Sphinx summoned. Rosetta: a
/// Sphinx of base Lv70+ or reborn becomes the Wise Sphinx in place, growth kept (its new cubes come with the partner).
/// Power Stone: the Sphinx becomes a new Sphar Sphinx at Lv1 with growth and skills reset; its equipment goes back to
/// the bag.
pub const S90000726: EventDef =
    event_def(90000726, "Script.ItemSpecific.S90000726", EventKind::Item, sphinx_stone);

fn sphinx_stone(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let used = ctx.pc_mut(|pc| pc.base.t_int[USED_ITEM] as u32)?;
        let (pair, min_level, fresh) = match used {
            ROSETTA_STONE => ((SPHINX, WISE_SPHINX), 70, false),
            POWER_STONE => ((SPHINX, SPHAR_SPHINX), 0, true),
            _ => return Ok(()),
        };
        // guess: only the summoned Sphinx is changed, like the other partner changes; nothing happens otherwise
        if ctx.count_item(used)? > 0 && ctx.change_partner(&[pair], min_level, fresh)?.is_some() {
            ctx.take_item(used, 1)?;
        }
        Ok(())
    })
}

pub static EVENTS: &[EventDef] = &[S90000726, S90000812, S90000813];
