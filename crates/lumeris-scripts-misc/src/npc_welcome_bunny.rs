//! The Welcome Bunny on the Acronia plains, the North Central Mountain Range and Far East City: takes a Rainbow Key
//! from a PC who has been to ECO City and sends it back there. The Morgo (11001899), Iron City Lower Floor (11001900)
//! and Tonka Island (11001902) bunnies live with the rest of those towns in the Acropolis scripts.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::Tinyis_Land_01;

pub const RAINBOW_KEY: u32 = 10022953;
pub const ECO_CITY_MAP: u32 = 11027000;

/// Welcome Bunny (11001894), East Acronia Plains (map 10025000): takes a Rainbow Key and sends the PC to ECO City.
pub const EAST_PLAINS: EventDef = event_def(11001894, "Script.M10066000.S11001894", EventKind::Npc, welcome_bunny);
/// Welcome Bunny (11001895), West Acronia Plains (map 10022000): takes a Rainbow Key and sends the PC to ECO City.
pub const WEST_PLAINS: EventDef = event_def(11001895, "Script.M10022000.S11001895", EventKind::Npc, welcome_bunny);
/// Welcome Bunny (11001896), South Acronia Plains (map 10031000): takes a Rainbow Key and sends the PC to ECO City.
pub const SOUTH_PLAINS: EventDef = event_def(11001896, "Script.M10031000.S11001896", EventKind::Npc, welcome_bunny);
/// Welcome Bunny (11001897), North Acronia Plains (map 10014000): takes a Rainbow Key and sends the PC to ECO City.
pub const NORTH_PLAINS: EventDef = event_def(11001897, "Script.M10014000.S11001897", EventKind::Npc, welcome_bunny);
/// Welcome Bunny (11001898), Far East City (map 10057000): takes a Rainbow Key and sends the PC to ECO City.
pub const FAR_EAST_CITY: EventDef = event_def(11001898, "Script.M10057000.S11001898", EventKind::Npc, welcome_bunny);
/// Welcome Bunny (11001901), North Central Mountain Range (South Side) (map 10050000): takes a Rainbow Key and sends
/// the PC to ECO City.
pub const NORTH_CENTRAL_MOUNTAINS: EventDef =
    event_def(11001901, "Script.M10050000.S11001901", EventKind::Npc, welcome_bunny);

pub static EVENTS: &[EventDef] =
    &[EAST_PLAINS, WEST_PLAINS, SOUTH_PLAINS, NORTH_PLAINS, FAR_EAST_CITY, NORTH_CENTRAL_MOUNTAINS];

/// Reads the GM level of the PC's account (0 without one).
fn gm_level(ctx: &mut ScriptCtx) -> Result<u8, ScriptError> {
    ctx.with(|w, h| h.sid.and_then(|s| w.session(s).ok()).and_then(|s| s.account.as_ref()).map_or(0, |a| a.gm_level))
}

fn welcome_bunny(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if gm_level(ctx)? >= 100 {
            if ctx.select("Go to ECO City?", "", &["Go", "Don't go"]).await? == 1 {
                return bunny_warp(ctx);
            }
            return Ok(());
        }
        ctx.say_npc_t(0, 131, "...rainbow...key...$R;Dream...gate...open...key...$R;", "Welcome Bunny")?;
        let ready = ctx.count_item(RAINBOW_KEY)? >= 1
            && ctx.pc_mut(|pc| pc.c_mask.test_flag(Tinyis_Land_01::VisitedEcoTown))?;
        if !ready || ctx.select("What to do?", "", &["Nothing", "Give him the 'Rainbow Key'"]).await? != 2 {
            return Ok(());
        }
        // security: the key is counted again after the menu; one traded away meanwhile ends the talk without a warp.
        if ctx.count_item(RAINBOW_KEY)? < 1 {
            return Ok(());
        }
        ctx.take_item(RAINBOW_KEY, 1)?;
        ctx.say_npc_t(0, 0, "Gave the 'Rainbow Key' to the bunny!$R;", " ")?;
        bunny_warp(ctx)
    })
}

/// The bunnies (11001894-11001902) dance, then the PC is sent to ECO City.
fn bunny_warp(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.play_sound(2040, false, 100, 50)?;
    for npc in 11001894..=11001902 {
        ctx.npc_motion_ex(npc, 364, false, 10)?;
    }
    ctx.wait(990)?;
    ctx.show_effect(4011)?;
    ctx.wait(990)?;
    ctx.warp(ECO_CITY_MAP, 252, 7)
}
