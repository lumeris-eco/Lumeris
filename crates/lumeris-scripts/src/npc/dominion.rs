//! Dominion: the keyhole back to the Emil world (effect, sound, waits, warp, home point).

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};


/// Keyhole (12002096), Island of the Tower Reaching the Heavens (map 12058000).
pub const KEYHOLE: EventDef = event_def(12002096, "Script.M12002096.S12002096", EventKind::Npc, keyhole);

const TURN_IN: &str = "You can only pass after turning in the quest.";

fn keyhole(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.quest.is_some())? {
            return ctx.say(131, TURN_IN);
        }
        if ctx.select("Return to the Emil world?", "", &["Don't go back", "Go back"]).await? != 2 {
            return Ok(());
        }
        if ctx.possessioned_count()? != 0 {
            return ctx.say(131, "You can only pass after releasing the possession.");
        }
        if ctx.pc_mut(|pc| pc.quest.is_some())? {
            return ctx.say(131, TURN_IN);
        }
        ctx.show_effect_at(127, 153, 5306)?;
        ctx.play_sound(2407, false, 100, 50)?;
        ctx.wait(990)?;
        ctx.wait(3960)?;
        ctx.warp(10058000, 126, 157)?;
        ctx.set_home_point(10058000, 127, 155)
    })
}
