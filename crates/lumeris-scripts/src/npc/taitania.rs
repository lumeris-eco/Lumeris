//! Taitania NPCs: the ECO Town bank counter and an Abyss quest giver.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};

use crate::flags::ECOchen;

/// ecoin Counter (11001729), ECO Town Welcome Center (map 31300000): bank deposit and withdrawal.
pub const ECOIN_COUNTER: EventDef = event_def(11001729, "Script.M31300000.S11001729", EventKind::Npc, ecoin_counter);

fn ecoin_counter(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let opts = ["No business", "Buy 'ecoin'", "Deposit money in bank", "Withdraw money from bank"];
        match ctx.select("Feel free to ask anything!", "", &opts).await? {
            3 => ctx.bank(true).await?,
            4 => ctx.bank(false).await?,
            _ => {}
        }
        ctx.say_npc_t(11001724, 131, "Well then, please continue$R;to enjoy ECO Town!$R;", "ecoin Counter")
    })
}

/// Cole (11001784), ECO Town Abyss (map 21193000): quest 70 after the water dragon.
pub const COLE: EventDef = event_def(11001784, "Script.M21193000.S11001784", EventKind::Npc, cole);

fn cole(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(ECOchen::AfterWaterDragon))? {
            return ctx.handle_quest(70).await;
        }
        ctx.say_t(0, "....I'm making a snowman, but$R;somehow it feels like something is missing.$R;$RI wonder what's missing....?$R;", "Cole")
    })
}
