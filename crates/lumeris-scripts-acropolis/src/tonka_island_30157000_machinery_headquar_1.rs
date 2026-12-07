//! Tonka Island Machinery Headquarters: Subordinate No.2 and the guard robot report.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};

// ---- Machinery Headquarters: Subordinate No.2 (11001070) --------------------------------------------------------

const REPRESENTATIVE: u32 = 11001052;
const COMMUNICATOR: &str = "Communicator";

/// Subordinate No.2 (11001070), Machinery Headquarters (map 30157000): plays the guard robot's report.
pub const SUBORDINATE_NO2: EventDef = event_def(
    11001070,
    "Script.M30157000.S11001070",
    EventKind::Npc,
    subordinate_no2,
);

fn subordinate_no2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(
            0,
            131,
            "Beep beep beep beep! Beep beep beep~~~!$R;",
            COMMUNICATOR,
        )?;
        ctx.say(
            255,
            "Mr. Representative,$R;$Rthe guard robot is calling.$R;",
        )?;
        ctx.say_npc(REPRESENTATIVE, 131, "Patch it through$R;")?;
        ctx.say_npc_t(
            0,
            131,
            "Beep beep beep beep! Beep beep beep~~~!$R;$PThis is the guard robot.$R;Spotted a wanted criminal of the Guild Council.$R;$RBeginning pursuit.$R;",
            COMMUNICATOR,
        )?;
        ctx.say_npc(REPRESENTATIVE, 131, "Mm$R;")?;
        ctx.say_npc_t(
            0,
            131,
            "Entered a residence in the back streets.$R;",
            COMMUNICATOR,
        )?;
        ctx.say_npc(REPRESENTATIVE, 131, "What's the situation inside?$R;")?;
        ctx.say_npc_t(
            0,
            131,
            "We need a small recon robot.$R;$P......$R;$PAh, it's back$R;Hmm... no... no$R;",
            COMMUNICATOR,
        )?;
        ctx.say_npc(REPRESENTATIVE, 131, "What is it, hurry up and report$R;")?;
        ctx.say_npc_t(
            0,
            131,
            "Looks like they're trying to sell$R the puppies from Puppy Plaza overseas.$R;",
            COMMUNICATOR,
        )?;
        ctx.say_npc(REPRESENTATIVE, 131, "What?$R;Arrest them at once.$R;")?;
        ctx.say_npc_t(
            0,
            131,
            "Understood$R;$PBoom! Boom! Boom!$R;$PGuard robot, hands up.$R;$PWhat the, this is?$R;$RWe're spotted, no choice,$R;annihilate them all$R;$PBoom! Boom!$R;$PCrack! Boom!$R;$PCrack! Crack! Crack!$R;$RWow, too powerful$R;We surrender!! We surrender!!$R;$PRepresentative, the criminals are arrested.$R;The puppies are safe.$R;",
            COMMUNICATOR,
        )?;
        ctx.say_npc(
            REPRESENTATIVE,
            131,
            "Oh, guard robot$R;Excellent work$R;Everyone, give a round of applause$R;",
        )?;
        ctx.say(255, "Clap clap clap clap......$R;")?;
        ctx.say_npc(
            REPRESENTATIVE,
            131,
            "We've protected the peace of Tonka City$R;but we cannot let our guard down$R;To prevent further incidents,$R;for the peace of Tonka City,$R;we'll resume guard duty immediately.$R;Burn bright, guard robot.$R;",
        )?;
        ctx.say_npc_t(0, 131, "Understood$R;", COMMUNICATOR)?;
        ctx.say(255, "End of report.$R;")?;
        Ok(())
    })
}

pub static EVENTS: &[EventDef] = &[SUBORDINATE_NO2];
