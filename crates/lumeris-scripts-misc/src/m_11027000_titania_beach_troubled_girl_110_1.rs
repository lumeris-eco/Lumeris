//! Taitania NPCs: Tedania Beach, Watereia, Tower to Heaven Island, ECO Town Ruins and the ECO Hot Spring.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult, npc_name};

/// An event with nothing to say: the dialog just ends.
fn silent(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

/// Troubled Girl (11001842), Tedania Beach (map 11027000): no dialog.
pub const TROUBLED_GIRL: EventDef = event_def(11001842, "Script.M11027000.S11001842", EventKind::Npc, silent);

/// Ancient Turtle 1 (11001509), Watereia (map 11053000): two lines.
pub const ANCIENT_TURTLE_1: EventDef =
    event_def(11001509, "Script.M11053000.S11001509", EventKind::Npc, ancient_turtle_1);

fn ancient_turtle_1(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(0, "Mew!!!!!!!!!!!!$R;")?;
        ctx.say(0, "(Wah! $R It's leering at my panties...$R;")
    })
}

/// Ancient Turtle 2 (11001510), Watereia (map 11053000): one line.
pub const ANCIENT_TURTLE_2: EventDef =
    event_def(11001510, "Script.M11053000.S11001510", EventKind::Npc, ancient_turtle_2);

fn ancient_turtle_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(0, "Huff~ Huff~$R;") })
}

/// Ancient Turtle 3 (11001511), Watereia (map 11053000): asks to be saved.
pub const ANCIENT_TURTLE_3: EventDef =
    event_def(11001511, "Script.M11053000.S11001511", EventKind::Npc, ancient_turtle_3);

fn ancient_turtle_3(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(
            0,
            "Hello adventurer..... huff... $R You see, among all these turtles$R I'm the only one who speaks human language...$R;",
        )?;
        ctx.say(0, "Please save us$R;")
    })
}

/// Ancient Turtle 4 (11001512), Watereia (map 11053000): one line.
pub const ANCIENT_TURTLE_4: EventDef =
    event_def(11001512, "Script.M11053000.S11001512", EventKind::Npc, ancient_turtle_4);

fn ancient_turtle_4(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(0, "Hiss.... hiss......$R;") })
}

/// Ancient Turtle 5 (11001513), Watereia (map 11053000): a nonsense menu with one answer per choice.
pub const ANCIENT_TURTLE_5: EventDef =
    event_def(11001513, "Script.M11053000.S11001513", EventKind::Npc, ancient_turtle_5);

fn ancient_turtle_5(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Yalananaka?$R;")?;
        let opts = ["Auntie wash railway", "Auntie wash highway", "Auntie wash dirt road", "What are you saying?"];
        match ctx.select("What to do", "", &opts).await? {
            1 => ctx.say(0, "Huff! Huff! Hoo hoo!!!$R Hiss!!!!!!!!!!!!!!!!$R;"),
            2 => ctx.say(0, "Huff hiss huff hiss$R;"),
            3 => ctx.say(0, "Huff!$R;"),
            4 => ctx.say(0, "Hoo..............."),
            _ => Ok(()),
        }
    })
}

/// Ancient Turtle 6 (11001514), Watereia (map 11053000): one line.
pub const ANCIENT_TURTLE_6: EventDef =
    event_def(11001514, "Script.M11053000.S11001514", EventKind::Npc, ancient_turtle_6);

fn ancient_turtle_6(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(0, "Quack quack$R;") })
}

/// Ancient Turtle 7 (11001515), Watereia (map 11053000): one line.
pub const ANCIENT_TURTLE_7: EventDef =
    event_def(11001515, "Script.M11053000.S11001515", EventKind::Npc, ancient_turtle_7);

fn ancient_turtle_7(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(0, "Hiss...............$R;") })
}

const MERMAID_MOTHER_TITLE: &str = "Mermaid Mother";
const PEARL_ANKLET: u32 = 50067500;
const SHELLS: [(u32, u16); 3] = [(10061702, 1), (10061703, 1), (10061750, 1)];

/// Mermaid Mother (11001486), Watereia (map 11053000): trades a Pearl Anklet and a set of three shells for gifts.
pub const MERMAID_MOTHER: EventDef =
    event_def(11001486, "Script.M11053000.S11001486", EventKind::Npc, mermaid_mother);

fn mermaid_mother(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let t = MERMAID_MOTHER_TITLE;
        if ctx.count_item(PEARL_ANKLET)? >= 1 {
            ctx.say_t(0, "Is that a..!$R;Pearl Anklet! Can you give it to me$R", t)?;
            match ctx.select("Give it to her?", "", &["No way", "Give it to her"]).await? {
                1 => ctx.say_t(0, "Stingy~$R;", t)?,
                2 => {
                    ctx.say_t(0, "Wah!$R;Thank you! Here's my thank-you gift!$R;", t)?;
                    // security: the anklet and the gift change hands in one step, after the menu; a dropped anklet
                    // or a full bag ends the dialog without a gift
                    if !ctx.exchange(&[(PEARL_ANKLET, 1)], &[(10061400, 1)])? {
                        return Ok(());
                    }
                }
                _ => {}
            }
        }
        let has_shells = SHELLS.iter().try_fold(true, |ok, &(id, _)| Ok(ok && ctx.count_item(id)? >= 1))?;
        if has_shells {
            ctx.say_t(0, "These shells...$R;Can you give them to me.. here..$RI have what you need..$R", t)?;
            match ctx.select("Give them to her?", "", &["No way", "Give them to her"]).await? {
                1 => ctx.say_t(0, "Stingy~$R;", t)?,
                2 => {
                    ctx.say_t(0, "....Thank you$R;", t)?;
                    // security: the shells and the gift change hands in one step, after the menu; a missing shell or
                    // a full bag ends the dialog without a gift
                    if !ctx.exchange(&SHELLS, &[(30001600, 1)])? {
                        return Ok(());
                    }
                }
                _ => {}
            }
        }
        ctx.say_t(0, "I really want a Pearl Anklet!$R;", t)
    })
}

/// Mermaid Porter (11001475), Watereia (map 11053000): quest counter 6 and shop 4.
pub const MERMAID_PORTER: EventDef =
    event_def(11001475, "Script.M11053000.S11001475", EventKind::Npc, mermaid_porter);

fn mermaid_porter(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let t = "Mermaid Porter";
        ctx.say_t(
            131,
            "Oh? A customer?$R;$R It's really quiet here$R;I don't produce mermaids...$R;I'm just nature's porter$R;Really, why don't people come anymore$R;Get ready! Strive for Tedania's cause!$R;You can buy things here too!$R;",
            t,
        )?;
        ctx.say_t(131, "I'm very free now, is there anything I can help with?$R;", t)?;
        match ctx.select("What to do", "", &[", Nothing", "Quest counter", "Buy", "Sell"]).await? {
            2 => ctx.handle_quest(6).await,
            3 => ctx.open_shop_buy(4).await,
            4 => ctx.open_shop_sell(4).await,
            _ => Ok(()),
        }
    })
}

/// Navigator (11001471), Watereia (map 11053000): boat to the Tower to Heaven or to Tedania.
pub const NAVIGATOR_WATEREIA: EventDef =
    event_def(11001471, "Script.M11053000.S11001471", EventKind::Npc, navigator_watereia);

fn navigator_watereia(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Want to rent our boat?$R This way you can return to the Tower to Heaven.$R;")?;
        match ctx.select("Rent a boat?", "", &["Need to rent a boat", "Go to Tedania", "Cancel"]).await? {
            // intentional: 11001470 is not a map id, so this warp does nothing
            1 => ctx.warp(11001470, 126, 250),
            2 => ctx.warp(11075000, 17, 9),
            _ => Ok(()),
        }
    })
}

/// Sea Turtle (11001516), Watereia (map 11053000): one line.
pub const SEA_TURTLE: EventDef = event_def(11001516, "Script.M11053000.S11001516", EventKind::Npc, sea_turtle);

fn sea_turtle(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(0, "Hmm???$R;") })
}

/// Skerte (11001474), Watereia (map 11053000): one line.
pub const SKELT: EventDef = event_def(11001474, "Script.M11053000.S11001474", EventKind::Npc, skelt);

fn skelt(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(0, "I'm flying away QAQ") })
}

/// Trash Bin (12000166), Watereia (map 11053000): opens the trade window; whatever is handed over is gone.
pub const TRASH_BIN: EventDef = event_def(12000166, "Script.M11053000.S12000166", EventKind::Npc, trash_bin);

fn trash_bin(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let name = npc_name(ctx.here().event_id);
        ctx.npc_trade(&name).await?;
        Ok(())
    })
}

const TURTLE_HERMIT_WELCOME: &str = "It's been so long since anyone came here!$RWelcome, traveler from afar!$R;";

/// Turtle Sage (11001508), Watereia (map 11053000): waits for adventurers.
pub const TURTLE_HERMIT: EventDef =
    event_def(11001508, "Script.M11053000.S11001508", EventKind::Npc, turtle_hermit);

fn turtle_hermit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(0, TURTLE_HERMIT_WELCOME)?;
        ctx.say(
            0,
            "For years...$Rwe've been waiting for$Radventurers to visit....$RBut... why is no one$Rcoming anymore!!!",
        )
    })
}

/// Turtle Sage (13001522), Watereia (map 11053000): welcome and a sigh.
pub const TURTLE_HERMIT_2: EventDef =
    event_def(13001522, "Script.M11053000.S13001522", EventKind::Npc, turtle_hermit_2);

fn turtle_hermit_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(0, TURTLE_HERMIT_WELCOME)?;
        ctx.say(0, "Sigh!!$R;")
    })
}

/// Urz (11001472), Watereia (map 11053000): two lines.
pub const URZ: EventDef = event_def(11001472, "Script.M11053000.S11001472", EventKind::Npc, urz);

fn urz(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(0, "The one I love has flown away~. The one who loves me------$R hasn't come yet~~~")?;
        ctx.say(0, "(Better keep my distance from her.)")
    })
}

/// Belldandy (11001473), Watereia (map 11053000): one line.
pub const VERDANDI: EventDef = event_def(11001473, "Script.M11053000.S11001473", EventKind::Npc, verdandi);

fn verdandi(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(0, "Where did I come from...$Rand where am I going?$R") })
}

/// Keyhole (12002088), Tower to Heaven Island (map 11058000): the door effect, then a warp back to map 10058000.
pub const KEYHOLE: EventDef = event_def(12002088, "Script.M11058000.S12002088", EventKind::Npc, keyhole);

fn keyhole(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.select("Return to the Emil World?", "", &["Don't return", "Return"]).await? == 2 {
            ctx.show_effect_at(127, 153, 5306)?;
            ctx.play_sound(2407, false, 100, 50)?;
            ctx.wait(990)?;
            ctx.npc_motion(12002087, 621)?;
            ctx.wait(3960)?;
            ctx.warp(10058000, 126, 157)?;
            ctx.npc_motion(627, 135)?;
        }
        Ok(())
    })
}

/// Mermaid Keeper (11001484), Tower to Heaven Island (map 11058000): talks about the door.
pub const MERMAID_KEEPER_1: EventDef =
    event_def(11001484, "Script.M11058000.S11001484", EventKind::Npc, mermaid_keeper_1);

fn mermaid_keeper_1(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "This door is being opened....$R;Will what greets us be light or darkness...$R;$R... that's just what I've heard.$R;Can't be helped... we can only stop hoping$R;for the light to appear...$R;",
            "",
        )
    })
}

/// Mermaid Keeper (11001485), Tower to Heaven Island (map 11058000): tells of the sealed door.
pub const MERMAID_KEEPER_2: EventDef =
    event_def(11001485, "Script.M11058000.S11001485", EventKind::Npc, mermaid_keeper_2);

fn mermaid_keeper_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "300 years ago... the Tedanian King$R;sealed this door...$R;And the place where I lived was also sealed$R;$R After that, no one ever came again....$R;.$R;",
            "",
        )?;
        ctx.say_t(
            131,
            "Sorry....$R;I shouldn't bring up the past$R;Let's open up the dust-covered Tedania together!$R;$R I look forward to it with you...$R;",
            "",
        )
    })
}

/// Navigator (11001470), Tower to Heaven Island (map 11058000): boat to Watereia or to Tedania.
pub const NAVIGATOR_TOWER: EventDef =
    event_def(11001470, "Script.M11058000.S11001470", EventKind::Npc, navigator_tower);

fn navigator_tower(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Want to rent our boat?$R This way you can go to our island.$R;")?;
        match ctx.select("Rent a boat?", "", &["Need to rent a boat", "Go to Tedania", "Cancel"]).await? {
            1 => ctx.warp(11053000, 19, 230),
            2 => ctx.warp(11075000, 17, 9),
            _ => Ok(()),
        }
    })
}

/// Tedania Soldier (11002279), ECO Town Ruins (map 11073000): no dialog.
pub const TAITANIA_SOLDIER_1: EventDef = event_def(11002279, "Script.M11073000.S11002279", EventKind::Npc, silent);

/// Tedania Soldier (11002280), ECO Town Ruins (map 11073000): no dialog.
pub const TAITANIA_SOLDIER_2: EventDef = event_def(11002280, "Script.M11073000.S11002280", EventKind::Npc, silent);

/// Bathing Boy (11001867), ECO Hot Spring (map 31303000): no dialog.
pub const BATHING_BOY: EventDef = event_def(11001867, "Script.M31303000.S11001867", EventKind::Npc, silent);

pub static EVENTS: &[EventDef] = &[
    TROUBLED_GIRL,
    ANCIENT_TURTLE_1,
    ANCIENT_TURTLE_2,
    ANCIENT_TURTLE_3,
    ANCIENT_TURTLE_4,
    ANCIENT_TURTLE_5,
    ANCIENT_TURTLE_6,
    ANCIENT_TURTLE_7,
    MERMAID_MOTHER,
    MERMAID_PORTER,
    NAVIGATOR_WATEREIA,
    SEA_TURTLE,
    SKELT,
    TRASH_BIN,
    TURTLE_HERMIT,
    TURTLE_HERMIT_2,
    URZ,
    VERDANDI,
    KEYHOLE,
    MERMAID_KEEPER_1,
    MERMAID_KEEPER_2,
    NAVIGATOR_TOWER,
    TAITANIA_SOLDIER_1,
    TAITANIA_SOLDIER_2,
    BATHING_BOY,
];
