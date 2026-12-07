//! Tiny Island: the Native and Pirate Teddies, the pirate treasure exchange, the food stands, the swimsuit shop, the
//! recycle device, the resting Teddies and the NPCs that have nothing to say.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::Tinyis_Land_01;

use crate::aion_city_aion_city_upper_1::RECYCLE_DEVICE as RECYCLE;

const TEDDY_BADGE: u32 = 10050300;
const RAINBOW_BADGE: u32 = 10050350;
const NATIVE: &str = "Native Teddy";
const PIRATE: &str = "Pirate Teddy";
const RESTING: &str = "Resting Teddy";
const QUIET: &str = "Quiet Teddy";
const BRIDGE: &str =
    "The other side of the bridge is occupied by bad guys.$R;$RNative Teddies will reclaim it one day.$R;";
const REST: &str = "Ah, let me rest a bit.$R;";

/// An event whose NPC has nothing to say: the click only ends the dialog.
fn nothing(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

// ---- Tiny Island: Native Teddies (11000709-11000713) ---------------------------------------------------------------

/// Native Teddy (11000709), Tiny Island (map 10071000): talks about the bridge.
pub const NATIVE_TEDDY_709: EventDef =
    event_def(11000709, "Script.M10071000.S11000709", EventKind::Npc, native_teddy_709);

fn native_teddy_709(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_npc_t(11000709, 131, BRIDGE, NATIVE) })
}

/// Native Teddy (11000710), Tiny Island (map 10071000): talks about the bridge.
pub const NATIVE_TEDDY_710: EventDef =
    event_def(11000710, "Script.M10071000.S11000710", EventKind::Npc, native_teddy_710);

fn native_teddy_710(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_npc_t(11000710, 131, BRIDGE, NATIVE) })
}

/// Native Teddy (11000711), Tiny Island (map 10071000): threatens a fight.
pub const NATIVE_TEDDY_711: EventDef =
    event_def(11000711, "Script.M10071000.S11000711", EventKind::Npc, native_teddy_711);

fn native_teddy_711(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_npc_t(11000711, 131, "Wanna fight? I'll punch you!$R;", NATIVE) })
}

/// Native Teddy (11000712), Tiny Island (map 10071000): warns about the pirates.
pub const NATIVE_TEDDY_712: EventDef =
    event_def(11000712, "Script.M10071000.S11000712", EventKind::Npc, native_teddy_712);

fn native_teddy_712(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(
            11000712,
            131,
            "You can also become a friend of Native Teddy!$R;$RPirates are very, very bad Teddies.$R;",
            NATIVE,
        )
    })
}

/// Native Teddy (11000713), Tiny Island (map 10071000): welcomes visitors to the village.
pub const NATIVE_TEDDY_713: EventDef =
    event_def(11000713, "Script.M10071000.S11000713", EventKind::Npc, native_teddy_713);

fn native_teddy_713(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(
            11000713,
            131,
            "This is the village of \"Native Teddy\",$R;we have lived on this island since long ago.$R;$PThis island is our land,$R;come play and become our friend.$R;",
            NATIVE,
        )
    })
}

// ---- Tiny Island: Okonomiyaki Shop (13000250) ----------------------------------------------------------------------

/// Okonomiyaki Shop (13000250), Tiny Island (map 10071000): greets and opens shop 256.
pub const OKONOMIYAKI_SHOP: EventDef =
    event_def(13000250, "Script.M10071000.S13000250", EventKind::Npc, okonomiyaki_shop);

fn okonomiyaki_shop(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "Welcome!$R;You'll be in heaven! Enjoy this exquisite taste!$R;$RInstead of those big but bland okonomiyaki,$R;I'll serve you the real, quality taste!$R;",
            "Okonomiyaki Stand",
        )?;
        ctx.open_shop_buy(256).await
    })
}

// ---- Tiny Island: silent NPCs --------------------------------------------------------------------------------------

/// Old Bell (Bru) (18000174), Tiny Island (map 10071000): has nothing to say.
pub const OLD_BELL: EventDef = event_def(18000174, "Script.M10071000.S18000174", EventKind::Npc, nothing);

/// Onigiri Kado (11001241), Tiny Island (map 10071000): has nothing to say.
pub const ONIGIRI_KADO: EventDef = event_def(11001241, "Script.M10071000.S11001241", EventKind::Npc, nothing);

// ---- Tiny Island: Part-Time Girl (13000124) ------------------------------------------------------------------------

/// Part-Time Girl (13000124), Tiny Island (map 10071000): bakes Teddy-yaki with an effect.
pub const PART_TIME_GIRL: EventDef = event_def(13000124, "Script.M10071000.S13000124", EventKind::Npc, part_time_girl);

fn part_time_girl(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.show_effect_on(13000124, 4505)?;
        ctx.say_t(
            65535,
            "I'm getting pretty good$R;at making Teddy-yaki!$R;",
            "Part-time Working Girl",
        )
    })
}

// ---- Tiny Island: Pirate Teddies (11000702-11000707) ---------------------------------------------------------------

/// Pirate Teddy (11000702), Tiny Island (map 10071000): asks for loyalty and blocks the way either way.
pub const PIRATE_TEDDY_702: EventDef =
    event_def(11000702, "Script.M10071000.S11000702", EventKind::Npc, pirate_teddy_702);

fn pirate_teddy_702(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(
            11000702,
            131,
            "From here on is our$R;\"Pirate Teddy\" territory!$R;$RWill you swear loyalty to us?$R;",
            PIRATE,
        )?;
        match ctx
            .select("Swear loyalty to us?", "", &["Swear loyalty", "Don't swear"])
            .await?
        {
            1 => ctx.say_npc_t(11000702, 131, "Good... but you still can't pass!$R;", PIRATE),
            2 => ctx.say_npc_t(11000702, 131, "You can't pass,$R;absolutely not!!$R;", PIRATE),
            _ => Ok(()),
        }
    })
}

/// Pirate Teddy (11000703), Tiny Island (map 10071000): suspects a spy.
pub const PIRATE_TEDDY_703: EventDef =
    event_def(11000703, "Script.M10071000.S11000703", EventKind::Npc, pirate_teddy_703);

fn pirate_teddy_703(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(
            11000703,
            131,
            "You're a Native spy, aren't you?$R;$RI can't let you pass!!$R;",
            PIRATE,
        )
    })
}

/// Pirate Teddy (11000704), Tiny Island (map 10071000): points out the pirate headquarters.
pub const PIRATE_TEDDY_704: EventDef =
    event_def(11000704, "Script.M10071000.S11000704", EventKind::Npc, pirate_teddy_704);

fn pirate_teddy_704(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(
            11000704,
            131,
            "We came here by boat,$R;$Pthat's our \"Pirate Teddy\" headquarters,$R;don't go near it, or there'll be trouble.$R;",
            PIRATE,
        )
    })
}

/// Pirate Teddy (11000705), Tiny Island (map 10071000): warns about the cannons.
pub const PIRATE_TEDDY_705: EventDef =
    event_def(11000705, "Script.M10071000.S11000705", EventKind::Npc, pirate_teddy_705);

fn pirate_teddy_705(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(
            11000705,
            131,
            "Come closer and the cannons will fire!!$R;$RBoom! With a single shot.$R;That's quite scary.$R;",
            PIRATE,
        )
    })
}

/// Pirate Teddy (11000706), Tiny Island (map 10071000): keeps visitors away.
pub const PIRATE_TEDDY_706: EventDef =
    event_def(11000706, "Script.M10071000.S11000706", EventKind::Npc, pirate_teddy_706);

fn pirate_teddy_706(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_npc_t(11000706, 131, "Hey, no getting close!$R;", PIRATE) })
}

/// Badge treasures: (badges needed, item given).
const BADGE_TREASURES: [(u16, u32); 7] = [
    (1, 60072200),
    (1, 31080402),
    (1, 31090202),
    (1, 31131402),
    (3, 50071051),
    (3, 50071052),
    (10, RAINBOW_BADGE),
];
const RAINBOW_TREASURES: [(u16, u32); 3] = [(1, 50001761), (3, 50071750), (3, 50071751)];

/// Pirate Teddy (11000707), Tiny Island (map 10071000): the pirate treasure exchange for Teddy Badges and Teddy
/// Rainbow Badges.
pub const PIRATE_TEDDY_707: EventDef =
    event_def(11000707, "Script.M10071000.S11000707", EventKind::Npc, pirate_teddy_707);

fn pirate_teddy_707(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "Wow, my friend!$R;", PIRATE)?;
        let opts = [
            "Exchange treasure with Teddy Badge",
            "Exchange treasure with Teddy Rainbow Badge",
            "Do Nothing",
        ];
        match ctx.select("Welcome to the Pirate Treasure Exchange", "", &opts).await? {
            1 => {
                ctx.say_t(
                    131,
                    "Exchanging with Teddy Badges, eh?$R;Here's what's available!$R;",
                    PIRATE,
                )?;
                let opts = [
                    "1 badge - Teddy Magic Wand",
                    "1 badge - Exquisite Table (Teddy)",
                    "1 badge - Picnic Chair (Teddy)",
                    "1 badge - Wall Calendar (Teddy)",
                    "3 badges - Teddy Briefcase (Navy)",
                    "3 badges - Teddy Briefcase (Pink)",
                    "10 badges - Teddy Rainbow Badge",
                    "Do Nothing",
                ];
                let n = ctx.select("Exchange treasure with Teddy Badges?", "", &opts).await?;
                if let Some(&t) = BADGE_TREASURES.get(usize::from(n).wrapping_sub(1)) {
                    treasure_trade(ctx, TEDDY_BADGE, t).await?;
                }
            }
            2 => {
                ctx.say_t(
                    131,
                    "Exchanging with Teddy Rainbow Badges, eh?!$R;Here's what's available!$R;",
                    PIRATE,
                )?;
                let opts = [
                    "1 badge - Waiter Uniform F (Purple)",
                    "3 badges - Teddy Briefcase (Navy/Left Hand)",
                    "3 badges - Teddy Briefcase (Pink/Left Hand)",
                    "Do Nothing",
                ];
                let n = ctx
                    .select("Exchange treasure with Teddy Rainbow Badges", "", &opts)
                    .await?;
                if let Some(&t) = RAINBOW_TREASURES.get(usize::from(n).wrapping_sub(1)) {
                    treasure_trade(ctx, RAINBOW_BADGE, t).await?;
                }
            }
            _ => {}
        }
        ctx.say_t(131, "Don't tell anyone this ship is fake!$R;", PIRATE)
    })
}

/// Confirms and trades `need` of `badge` for one `item` when the PC holds enough badges.
async fn treasure_trade(ctx: &mut ScriptCtx, badge: u32, (need, item): (u16, u32)) -> ScriptResult {
    if ctx.count_item(badge)? < i32::from(need) {
        return Ok(());
    }
    if ctx.select("Exchange?", "", &["No", "Yes"]).await? == 2 {
        // security: the badges are counted again after the confirmation and change hands with the treasure in one
        // step, so dropped badges or a full bag change nothing
        ctx.exchange(&[(badge, need)], &[(item, 1)])?;
    }
    Ok(())
}

// ---- Tiny Island: Pot (18000163) -----------------------------------------------------------------------------------

/// Pot (18000163), Tiny Island (map 10071000): has nothing to say.
pub const POT: EventDef = event_def(18000163, "Script.M10071000.S18000163", EventKind::Npc, nothing);

// ---- Tiny Island: Quiet Teddy (13000126) ---------------------------------------------------------------------------

/// Quiet Teddy (13000126), Tiny Island (map 10071000): swimsuit shops 248 and 249, and shop 250 for a Teddy Badge.
pub const QUIET_TEDDY: EventDef = event_def(13000126, "Script.M10071000.S13000126", EventKind::Npc, quiet_teddy);

fn quiet_teddy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(65535, "...Want to look?$R;", QUIET)?;
        match ctx
            .select(
                "What will you do?",
                "",
                &["Don't look", "Look at men's", "Look at women's"],
            )
            .await?
        {
            2 => ctx.open_shop_buy(248).await?,
            3 => ctx.open_shop_buy(249).await?,
            _ => {}
        }
        if ctx.count_item(TEDDY_BADGE)? <= 0 {
            return Ok(());
        }
        ctx.say_t(
            65535,
            "...If you give me a Teddy Medal,$R;I'll show you even nicer swimsuits.$R;",
            QUIET,
        )?;
        if ctx
            .select("What will you do?", "", &["Don't give", "Give a Teddy Medal"])
            .await?
            != 2
        {
            return Ok(());
        }
        ctx.say_t(65535, "...Are you really sure?$R;", QUIET)?;
        if ctx
            .select(
                "What will you do?",
                "",
                &["On second thought, don't give", "Give a Teddy Medal"],
            )
            .await?
            != 2
        {
            return Ok(());
        }
        ctx.say_t(65535, "...I'm not lying, you know.$R;", QUIET)?;
        if ctx
            .select(
                "What will you do?",
                "",
                &["On second thought, don't give", "Enough already!"],
            )
            .await?
            != 2
        {
            return Ok(());
        }
        ctx.say_t(65535, "It's the same swimsuit as last year, is that okay?$R;", QUIET)?;
        if ctx
            .select(
                "What will you do?",
                "",
                &["On second thought, don't give", "It's fine!"],
            )
            .await?
            != 2
        {
            return Ok(());
        }
        // security: the badge is counted again after the last menu, so a dropped badge opens no shop
        if ctx.count_item(TEDDY_BADGE)? <= 0 {
            return Ok(());
        }
        ctx.play_sound(2041, false, 100, 50)?;
        ctx.say_npc_t(0, 131, "Lost a 'Teddy Medal'.$R;", " ")?;
        ctx.take_item(TEDDY_BADGE, 1)?;
        ctx.say_t(65535, "...Thanks.$R;", QUIET)?;
        ctx.open_shop_buy(250).await
    })
}

// ---- Tiny Island: Recycle Device (11003342) ------------------------------------------------------------------------

/// Recycle Device (11003342), Tiny Island (map 10071000): recycle delivery, ECO Medal exchange, the world gauge and
/// the trip to the Secret Place.
pub const RECYCLE_DEVICE: EventDef =
    event_def(11003342, "Script.M10071000.S11003342", EventKind::Npc, RECYCLE.on_event);

// ---- Tiny Island: Rental Bookstore Owner (18000164) ----------------------------------------------------------------

/// Rental Bookstore Owner (18000164), Tiny Island (map 10071000): invites visitors to read.
pub const RENTAL_BOOKSTORE_OWNER: EventDef = event_def(
    18000164,
    "Script.M10071000.S18000164",
    EventKind::Npc,
    rental_bookstore_owner,
);

fn rental_bookstore_owner(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(
            18000164,
            131,
            "Welcome to the Rental Bookstore.$R;$RI lend out all kinds of books here,$R;from old legends to the latest adventure tales.$R;$PIf you ever want to know more$R;about this world, come and read.$R;",
            "Rental Bookstore Owner",
        )
    })
}

// ---- Tiny Island: Resting Teddies (11000717, 11000718, 11000737, 11000738) -----------------------------------------

/// Resting Teddy (11000717), Tiny Island (map 10071000): watches the sea.
pub const RESTING_TEDDY_717: EventDef = event_def(
    11000717,
    "Script.M10071000.S11000717",
    EventKind::Npc,
    resting_teddy_717,
);

fn resting_teddy_717(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(
            11000717,
            131,
            "Can't you see I'm watching the sea?$R;$RGo away, go away...$R;",
            RESTING,
        )
    })
}

/// Resting Teddy (11000718), Tiny Island (map 10071000): trades a red or blue egg for 3 Teddy Badges.
pub const RESTING_TEDDY_718: EventDef = event_def(
    11000718,
    "Script.M10071000.S11000718",
    EventKind::Npc,
    resting_teddy_718,
);

fn resting_teddy_718(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(TEDDY_BADGE)? < 2 {
            return ctx.say_npc_t(11000718, 131, REST, RESTING);
        }
        ctx.say_t(
            131,
            "Hmm... You have my favorite Teddy Badge$R;$PCan I trade this strange egg for 3 of yours?$R;",
            RESTING,
        )?;
        let egg = match ctx
            .select("Egg...", "", &["Bright red one", "Blue one", "Nothing"])
            .await?
        {
            1 => 10050852,
            2 => 10050851,
            _ => return Ok(()),
        };
        // security: the egg costs the 3 badges it asks for, taken after the menu in the same step as the egg, so 2
        // badges, dropped badges or a full bag change nothing
        ctx.exchange(&[(TEDDY_BADGE, 3)], &[(egg, 1)])?;
        Ok(())
    })
}

/// Resting Teddy (11000737), Tiny Island (map 10071000): talks about Tita, with a longer first talk.
pub const RESTING_TEDDY_737: EventDef = event_def(
    11000737,
    "Script.M10071000.S11000737",
    EventKind::Npc,
    resting_teddy_737,
);

fn resting_teddy_737(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(Tinyis_Land_01::TalkedToLakeTeddy))? {
            return first_talk_lake_teddy(ctx);
        }
        ctx.say_npc_t(11000737, 131, "Why is Tita watching me...$R;$RBu bu...$R;", RESTING)
    })
}

/// The first talk with the lakeside Teddy: marks it and tells about Tita.
fn first_talk_lake_teddy(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Tinyis_Land_01::TalkedToLakeTeddy, true))?;
    ctx.say_npc_t(11000737, 131, "Whoa!? You scared me.$R;", RESTING)?;
    ctx.say_npc_t(
        11000737,
        131,
        "...$RHer name is Tita$R;$RI don't know when she came to this island,$R;but she's always at the lake.$R;$PBu bu...$R;$POh? No...$R;$RIt's not any kind of special feeling!!$R;",
        RESTING,
    )
}

/// Resting Teddy (11000738), Tiny Island (map 10071000): wants to rest.
pub const RESTING_TEDDY_738: EventDef = event_def(
    11000738,
    "Script.M10071000.S11000738",
    EventKind::Npc,
    resting_teddy_738,
);

fn resting_teddy_738(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_npc_t(11000738, 131, REST, RESTING) })
}

// ---- Tiny Island: more silent NPCs ---------------------------------------------------------------------------------

/// Riro (11001242), Tiny Island (map 10071000): has nothing to say.
pub const RIRO: EventDef = event_def(11001242, "Script.M10071000.S11001242", EventKind::Npc, nothing);

/// Rita's Hallelujah (18000162), Tiny Island (map 10071000): has nothing to say.
pub const RITAS_HALLELUJAH: EventDef = event_def(18000162, "Script.M10071000.S18000162", EventKind::Npc, nothing);

pub static EVENTS: &[EventDef] = &[
    NATIVE_TEDDY_709,
    NATIVE_TEDDY_710,
    NATIVE_TEDDY_711,
    NATIVE_TEDDY_712,
    NATIVE_TEDDY_713,
    OKONOMIYAKI_SHOP,
    OLD_BELL,
    ONIGIRI_KADO,
    PART_TIME_GIRL,
    PIRATE_TEDDY_702,
    PIRATE_TEDDY_703,
    PIRATE_TEDDY_704,
    PIRATE_TEDDY_705,
    PIRATE_TEDDY_706,
    PIRATE_TEDDY_707,
    POT,
    QUIET_TEDDY,
    RECYCLE_DEVICE,
    RENTAL_BOOKSTORE_OWNER,
    RESTING_TEDDY_717,
    RESTING_TEDDY_718,
    RESTING_TEDDY_737,
    RESTING_TEDDY_738,
    RIRO,
    RITAS_HALLELUJAH,
];
