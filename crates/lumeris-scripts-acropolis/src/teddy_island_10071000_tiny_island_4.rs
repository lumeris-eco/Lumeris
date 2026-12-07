//! Teddy Island: Teddy's greeting, marionette transform and way home, the shower sisters, the beach stalls and
//! shops, the furniture craftsman, the first-magnitude star trade and idle islanders.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::Tinyis_Land_01;

/// An event whose NPC has nothing to say: the click only ends the dialog.
fn nothing(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

// ---- Teddy Island: Sea-Gazing Teddy (11000724) ---------------------------------------------------------------------

/// Sea-Gazing Teddy (11000724), Teddy Island (map 10071000): beach shop closed out of season, then a firework show.
pub const SEA_GAZING_TEDDY: EventDef = event_def(
    11000724,
    "Script.M10071000.S11000724",
    EventKind::Npc,
    sea_gazing_teddy,
);

fn sea_gazing_teddy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(
            11000724,
            131,
            "The sea is so beautiful!!$R;$RI hope summer comes soon.$R;$PYou're a customer?$R;$RSorry...$R;The \"Beach Shop\" is only open in summer.$R;$PWhen \"Beach Season\" opens,$R;be sure to come back,$R;I also sell swimsuits.$R;",
            "Teddy Looking at the Sea",
        )?;
        for target in [
            10005, 10012, 10012, 10009, 10005, 10008, 10010, 10005, 10007, 10005, 10005, 10010,
        ] {
            ctx.show_effect_on(target, 4516)?;
        }
        Ok(())
    })
}

// ---- Teddy Island: Shower Manager (13000123) -----------------------------------------------------------------------

/// Shower Manager (13000123), Teddy Island (map 10071000): the marionette sisters wash and dry the PC.
pub const SHOWER_MANAGER: EventDef = event_def(
    13000123,
    "Script.M10071000.S13000123",
    EventKind::Npc,
    shower_manager,
);

fn shower_manager(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            65535,
            "I'm the shower attendant.$R;I'll wash off the sand and sweat.$R;",
            "Shower Manager",
        )?;
        ctx.show_effect(5031)?;
        ctx.wait(660)?;
        ctx.show_effect(5031)?;
        ctx.wait(660)?;
        ctx.show_effect(5031)?;
        ctx.wait(2640)?;

        ctx.say_npc_t(
            13000120,
            65535,
            "Let's warm up that wet body.$R;",
            "Hot Wind Manager",
        )?;
        ctx.show_effect(5101)?;
        ctx.wait(2640)?;

        ctx.say_npc_t(
            13000122,
            65535,
            "I'll blow off the moisture with wind!$R;Heeere we go!$R;",
            "Wind Sender",
        )?;
        ctx.show_effect(4029)?;
        ctx.wait(3300)?;

        ctx.say_t(65535, "All done!$R;", "Marionette Three Sisters")
    })
}

// ---- Teddy Island: Sky-Gazing Native (13000128) --------------------------------------------------------------------

/// Sky-Gazing Native (13000128), Teddy Island (map 10071000): star packing (synthesis 2025) and shop 189.
pub const SKY_GAZING_NATIVE: EventDef = event_def(
    13000128,
    "Script.M10071000.S13000128",
    EventKind::Npc,
    sky_gazing_native,
);

fn sky_gazing_native(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx
            .select("What will you do?", "", &["Pack stars", "Shop", "Nothing"])
            .await?
        {
            1 => ctx.synthese(2025, 3, false).await,
            2 => ctx.open_shop_buy(189).await,
            _ => Ok(()),
        }
    })
}

// ---- Teddy Island: beach stalls ------------------------------------------------------------------------------------

/// Slacker Tiny (13000242), Teddy Island (map 10071000): on a break.
pub const SLACKER_TINY: EventDef = event_def(
    13000242,
    "Script.M10071000.S13000242",
    EventKind::Npc,
    slacker_tiny,
);

fn slacker_tiny(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            135,
            "Phew~ I'm on break~$R;No plans to reopen~$R;",
            "Slacker Tiny",
        )
    })
}

/// Snowman (11001246), Teddy Island (map 10071000): no dialog.
pub const SNOWMAN: EventDef = event_def(
    11001246,
    "Script.M10071000.S11001246",
    EventKind::Npc,
    nothing,
);

const SQUID_STAND: &str = "Grilled Squid Stand";

/// Squid Grill Shop (13000244), Teddy Island (map 10071000): shaved ice, shop 257.
pub const SQUID_GRILL_SHOP_ICE: EventDef = event_def(
    13000244,
    "Script.M10071000.S13000244",
    EventKind::Npc,
    squid_grill_shop_ice,
);

fn squid_grill_shop_ice(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "Ikayaki is sold out, you see.$R;$RNothing to do about it, so I'm selling shaved ice now!$R;How about one?$R;",
            SQUID_STAND,
        )?;
        ctx.open_shop_buy(257).await
    })
}

/// Squid Grill Shop (13000247), Teddy Island (map 10071000): sold out.
pub const SQUID_GRILL_SHOP_SOLD_OUT: EventDef = event_def(
    13000247,
    "Script.M10071000.S13000247",
    EventKind::Npc,
    squid_grill_shop_sold_out,
);

fn squid_grill_shop_sold_out(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "Sorry, Ikayaki is sold out.$R;Some guy bought up everything.$R;$RHe was saying something about needing$R;a lot for some kind of lottery...$R;",
            SQUID_STAND,
        )
    })
}

/// Squid Grill Shop (13000249), Teddy Island (map 10071000): yakisoba, shop 255.
pub const SQUID_GRILL_SHOP_YAKISOBA: EventDef = event_def(
    13000249,
    "Script.M10071000.S13000249",
    EventKind::Npc,
    squid_grill_shop_yakisoba,
);

fn squid_grill_shop_yakisoba(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "How about some yakisoba?$R;$REh? Ikayaki?$R;Well, it sold out,$R;so I switched to yakisoba.$R;",
            SQUID_STAND,
        )?;
        ctx.open_shop_buy(255).await
    })
}

/// Stall Tiny (13000246), Teddy Island (map 10071000): too short to reach the counter.
pub const STALL_TINY: EventDef = event_def(
    13000246,
    "Script.M10071000.S13000246",
    EventKind::Npc,
    stall_tiny,
);

fn stall_tiny(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            134,
            "Ugh!$R;I'm too short... I can't reach...$R;",
            "Stall Tiny",
        )
    })
}

// ---- Teddy Island: Star-Loving Pirate (13000127) -------------------------------------------------------------------

const FIRST_MAGNITUDE_STAR: u32 = 10013107;
const STAR_REWARD: u32 = 60082500;

/// Star-Loving Pirate (13000127), Teddy Island (map 10071000): trades 100 first-magnitude stars for item 60082500.
pub const STAR_LOVING_PIRATE: EventDef = event_def(
    13000127,
    "Script.M10071000.S13000127",
    EventKind::Npc,
    star_loving_pirate,
);

fn star_loving_pirate(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "I'm gonna launch the biggest star$R;in the world up into this night sky!$R;$RCome on, let's all gather first-magnitude stars!$R;",
            "Star-Loving Pirate",
        )?;
        if ctx
            .select(
                "What will you do?",
                "",
                &["Hand over 100 first-magnitude stars", "Do nothing"],
            )
            .await?
            == 1
        {
            // security: the stars are counted after the select and traded in one step; a short or full bag changes
            // nothing.
            ctx.exchange(&[(FIRST_MAGNITUDE_STAR, 100)], &[(STAR_REWARD, 1)])?;
        }
        Ok(())
    })
}

// ---- Teddy Island: Sweetheart (11000720) ---------------------------------------------------------------------------

/// Sweetheart (11000720), Teddy Island (map 10071000): a couple talks about how the sea formed.
pub const SWEETHEART: EventDef = event_def(
    11000720,
    "Script.M10071000.S11000720",
    EventKind::Npc,
    sweetheart,
);

fn sweetheart(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(11000719, 131, "How beautiful!$R;", "Baby")?;
        ctx.say_npc_t(
            11000720,
            131,
            "The sea really is full of romance!$R;",
            "Sweetheart",
        )?;
        ctx.say_npc_t(
            11000719,
            131,
            "The sea appeared not long after stars formed,$R;It was formed from$R;gases and water vapor rising from the ground.$R;$POver a long time, the heat gradually accumulated,$R;and water vapor in the atmosphere$R;fell as acid rain.$R;$RThe reason the sea is salty$R;is because the rain contained salt components,$R;and the rainwater accumulated on the ground combined$R;with sodium in the rocks and flowed into the sea.$R;",
            "Baby",
        )
    })
}

// ---- Teddy Island: Tailor Auntie (11001238) ------------------------------------------------------------------------

const COME_BACK: &str = "Come back and play$R;";

/// Tailor Auntie (11001238), Teddy Island (map 10071000): clothing shops 19 and 20, selling, tailoring and cooking.
pub const TAILOR_AUNTIE: EventDef = event_def(
    11001238,
    "Script.M10071000.S11001238",
    EventKind::Npc,
    tailor_auntie,
);

fn tailor_auntie(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let opts = [
            "Buy men's clothing",
            "Buy women's clothing",
            "Sell items",
            "Commission Tailoring",
            "Commission Cooking",
            "Do nothing",
        ];
        match ctx.select("What would you like to do?", "", &opts).await? {
            1 => {
                ctx.open_shop_buy(19).await?;
                ctx.say(131, COME_BACK)
            }
            2 => {
                ctx.open_shop_buy(20).await?;
                ctx.say(131, COME_BACK)
            }
            3 => {
                ctx.open_shop_sell(20).await?;
                ctx.say(131, COME_BACK)
            }
            4 => ctx.synthese(2054, 5, false).await,
            5 => ctx.synthese(2040, 5, false).await,
            _ => Ok(()),
        }
    })
}

// ---- Teddy Island: Takoyaki Shop (13000245, 13000248) --------------------------------------------------------------

const TAKOYAKI_STAND: &str = "Takoyaki Stand";

/// Takoyaki Shop (13000245), Teddy Island (map 10071000): hot-plate shaved ice, shop 258.
pub const TAKOYAKI_SHOP_ICE: EventDef = event_def(
    13000245,
    "Script.M10071000.S13000245",
    EventKind::Npc,
    takoyaki_shop_ice,
);

fn takoyaki_shop_ice(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "Takoyaki has too much competition,$R;so I quit and started selling shaved ice...$R;$RHehehe,$R;a new style of shaved ice grilled on a hot plate...$R;Care to try some?$R;",
            TAKOYAKI_STAND,
        )?;
        ctx.open_shop_buy(258).await
    })
}

/// Takoyaki Shop (13000248), Teddy Island (map 10071000): takoyaki, shop 253.
pub const TAKOYAKI_SHOP: EventDef = event_def(
    13000248,
    "Script.M10071000.S13000248",
    EventKind::Npc,
    takoyaki_shop,
);

fn takoyaki_shop(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "We're selling Takoyaki, desu!$R;$RWon't you buy some, desu?$R;$RIt's surely delicious, desu!$R;",
            TAKOYAKI_STAND,
        )?;
        ctx.open_shop_buy(253).await
    })
}

// ---- Teddy Island: Teddy (11000723) --------------------------------------------------------------------------------

const TEDDY: u32 = 11000723;
const SILENCE: &str = ".....$R..........$R;";
const NO_COMPANIONS: &str = ".....$RHaven't found your companions yet?$R;";

/// Teddy (11000723), Teddy Island (map 10071000): first greeting, the Teddy marionette once every marionette was
/// greeted, and the way back to Acropolis Uptown once Tita was met.
pub const TEDDY_NPC: EventDef =
    event_def(TEDDY, "Script.M10071000.S11000723", EventKind::Npc, teddy);

fn teddy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (all_greeted, talked) = ctx.pc_mut(|pc| {
            let m = &pc.c_mask;
            let all = !m.test_flag(Tinyis_Land_01::GreetedTeddyFriends)
                && m.test_flag(Tinyis_Land_01::GreetedPuppetAis)
                && m.test_flag(Tinyis_Land_01::GreetedPuppetMaos)
                && m.test_flag(Tinyis_Land_01::GreetedPuppetGreenOreSpirit)
                && m.test_flag(Tinyis_Land_01::GreetedPuppetSalamander)
                && m.test_flag(Tinyis_Land_01::GreetedPuppetMandragora)
                && m.test_flag(Tinyis_Land_01::GreetedPuppetHumra)
                && m.test_flag(Tinyis_Land_01::GreetedPuppetTai)
                && m.test_flag(Tinyis_Land_01::GreetedPuppetPino);
            (all, m.test_flag(Tinyis_Land_01::TalkedToTeddy))
        })?;
        if all_greeted {
            return teddy_transform(ctx).await;
        }
        if talked {
            return teddy_second_talk(ctx).await;
        }

        ctx.pc_mut(|pc| pc.c_mask.set_flag(Tinyis_Land_01::TalkedToTeddy, true))?;
        // The navi quest "First Adventure" asks to talk to this NPC (navi id 10000150); the first talk completes it.
        ctx.navi_quest_completed_up(10000150)?;
        ctx.say_npc(
            TEDDY,
            131,
            "Hello$R;$ROh? Did I scare you? Where is this?$R;$PThis is Teddy Island$R;$RA mysterious island that can only be seen in dreams$R;$PMy name is Teddy, the \"Marionette Teddy\"!$R;$PThis island is full of my friends,$Rgo find them$R;$PListen to what others have to say first,$Rthen come back and talk to me$R;",
        )?;
        ctx.say_npc(
            TEDDY,
            131,
            "Oh? What is a \"Marionette\"?$R;$RA \"Marionette\" is$Ra mysterious item that$Rsouls can possess$R;$PHere, the phenomenon$Rof souls inhabiting human-like objects often occurs$R;$PMarionettes$Rare like me, dolls or robots, plants, etc.$Rspirits taking form as$R;$Rwith very diverse forms$R;$PThe transformation lasts only 3 minutes$R;$RBut after the transformation ends,$Ryou cannot transform again for 5 minutes, please note$R;",
        )
    })
}

/// Marks the marionettes as greeted and offers the Teddy marionette (10022000).
async fn teddy_transform(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| {
        pc.c_mask
            .set_flag(Tinyis_Land_01::GreetedTeddyFriends, true)
    })?;
    ctx.say_npc(
        TEDDY,
        131,
        "Did you greet my marionette companions?$RFinally, let me introduce myself.$R;$PMy name is Teddy, the \"$RMarionette Teddy\"$R;",
    )?;
    ctx.say_npc(
        TEDDY,
        131,
        "I am a doll-shaped$Rmysterious marionette$R;$PWhen you become me, you can use$R\"Wuwuwu Ah~\",$Rconfusing surrounding monsters$Rand making them unable to move.$R;$PAlso, during transformation,$RyourMP recovers automatically$R;",
    )?;
    ctx.say_npc(TEDDY, 131, "How about it? Do you want to become me?$R;")?;
    if ctx
        .select("What to do?", "", &["Transform", "Give up"])
        .await?
        == 1
    {
        ctx.marionette_activate(10022000, false, true)?;
        ctx.show_effect(8015)?;
        ctx.heal()?;
    }
    Ok(())
}

async fn teddy_second_talk(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_npc(TEDDY, 131, "Hello$R;")?;
    if ctx.pc_mut(|pc| pc.c_mask.test_flag(Tinyis_Land_01::TalkedToLakesideWeiwei))? {
        return teddy_send_home(ctx).await;
    }
    ctx.say_npc(
        TEDDY,
        131,
        "??$R;Do you want to go back?$R;$POh, that's no fun,$Rwon't you stay a bit longer?$R;$RBut, if you insist on going back...$R;$PMeet the girl by the lake$Rand then come back.$R;$RHer name is \"Tita\"$R;$Ror you can't leave$R;$PThere are many people on this island,$R;listening to their stories will be helpful.$R;",
    )
}

/// Asks twice, then marks the island as visited and warps to Acropolis Uptown (10023000).
async fn teddy_send_home(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_npc(TEDDY, 131, "What to do? Going back?$R;")?;
    if ctx
        .select("What to do?", "", &["Go back", "Give up"])
        .await?
        == 1
    {
        ctx.say_npc(TEDDY, 131, "Oh?$RDo you really want to go back?$R;")?;
        if ctx
            .select("What to do?", "", &["Go back", "Give up"])
            .await?
            == 1
        {
            ctx.pc_mut(|pc| {
                pc.c_mask
                    .set_flag(Tinyis_Land_01::GuideTeddyMarkedIslandVisited, true)
            })?;
            ctx.say_npc(
                TEDDY,
                131,
                "Is that so? Then there's no helping it$R;$RI'll send you back to your world$R;$PTeddy Island is the Island of Dreams$R;$RCome anytime, I'll be waiting$R;",
            )?;
            return ctx.warp(10023000, 127, 150);
        }
    }
    if !ctx.pc_mut(|pc| pc.c_mask.test_flag(Tinyis_Land_01::GreetedTeddyFriends))? {
        ctx.say_npc(TEDDY, 131, NO_COMPANIONS)?;
    }
    ctx.say_npc(TEDDY, 131, SILENCE)
}

// ---- Teddy Island: Teddy Babies (11000714, 11000715, 11000716) -----------------------------------------------------

/// Teddy Baby (11000714), Teddy Island (map 10071000): babbles.
pub const TEDDY_BABY_1: EventDef = event_def(
    11000714,
    "Script.M10071000.S11000714",
    EventKind::Npc,
    teddy_baby_1,
);

fn teddy_baby_1(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_npc_t(11000714, 131, "Mom ma... Mom ma...$R;", "Teddy Baby") })
}

/// Teddy Baby (11000715), Teddy Island (map 10071000): babbles.
pub const TEDDY_BABY_2: EventDef = event_def(
    11000715,
    "Script.M10071000.S11000715",
    EventKind::Npc,
    teddy_baby_2,
);

fn teddy_baby_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_npc_t(11000715, 131, "Aba ba...$R;", "Teddy Baby") })
}

/// Teddy Baby (11000716), Teddy Island (map 10071000): babbles.
pub const TEDDY_BABY_3: EventDef = event_def(
    11000716,
    "Script.M10071000.S11000716",
    EventKind::Npc,
    teddy_baby_3,
);

fn teddy_baby_3(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_npc_t(11000716, 131, "Ga ga...$R;", "Teddy Baby") })
}

// ---- Teddy Island: Teddy Furniture Craftsman (11000799) ------------------------------------------------------------

const CRAFTSMAN: &str = "Teddy Furniture Craftsman";
const HOUSE_LICENSE: u32 = 10022700;
const TEDDY_MEDAL: u32 = 10050300;
const APPLE: u32 = 10002800;
const SMALL_HOUSE: u32 = 30001200;
const TEDDY_HOUSE: u32 = 30000600;

/// Teddy Furniture Craftsman (11000799), Teddy Island (map 10071000): remodels a Small House into Teddy style for
/// 3 Teddy Medals and 100 Apples, for a PC holding item 10022700.
pub const TEDDY_FURNITURE_CRAFTSMAN: EventDef = event_def(
    11000799,
    "Script.M10071000.S11000799",
    EventKind::Npc,
    teddy_furniture_craftsman,
);

fn teddy_furniture_craftsman(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(HOUSE_LICENSE)? > 0 {
            ctx.say_t(
                131,
                "...!$R;$RWith 3 'Teddy Medals' and 100 'Apples,'$R;I can remodel a 'Small House' into 'Teddy Style.'$R;If it's too heavy to carry alone, get a friend to help.$R;",
                CRAFTSMAN,
            )?;
            if ctx.count_item(TEDDY_MEDAL)? >= 3
                && ctx.count_item(APPLE)? >= 100
                && ctx.count_item(SMALL_HOUSE)? >= 1
            {
                ctx.take_item(TEDDY_MEDAL, 3)?;
                ctx.take_item(APPLE, 100)?;
                ctx.take_item(SMALL_HOUSE, 1)?;
                ctx.play_sound(3140, false, 100, 50)?;
                ctx.wait(3000)?;
                ctx.give_item(TEDDY_HOUSE, 1, 0, 0)?;
            } else {
                ctx.say(190, "Not enough materials!$R;")?;
            }
            return Ok(());
        }
        ctx.say_t(
            131,
            "...Hmph!$R;$RCome back when you$R;know more about houses!$R;The bar is high here!$R;",
            CRAFTSMAN,
        )
    })
}

// ---- Teddy Island: idle islanders ----------------------------------------------------------------------------------

/// Tsukuyomi (18000169), Teddy Island (map 10071000): no dialog.
pub const TSUKUYOMI: EventDef = event_def(
    18000169,
    "Script.M10071000.S18000169",
    EventKind::Npc,
    nothing,
);

/// Vice Officer Messia (18000175), Teddy Island (map 10071000): no dialog.
pub const VICE_OFFICER_MESSIA: EventDef = event_def(
    18000175,
    "Script.M10071000.S18000175",
    EventKind::Npc,
    nothing,
);

/// Waiting Woman (11001244), Teddy Island (map 10071000): no dialog.
pub const WAITING_WOMAN: EventDef = event_def(
    11001244,
    "Script.M10071000.S11001244",
    EventKind::Npc,
    nothing,
);

/// Wandering Bard Brad (18000165), Teddy Island (map 10071000): no dialog.
pub const WANDERING_BARD_BRAD: EventDef = event_def(
    18000165,
    "Script.M10071000.S18000165",
    EventKind::Npc,
    nothing,
);

/// Wanwan (11001202), Teddy Island (map 10071000): Imp Gabri remarks on the dog's clothes.
pub const WANWAN: EventDef = event_def(
    11001202,
    "Script.M10071000.S11001202",
    EventKind::Npc,
    wanwan,
);

fn wanwan(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(
            11000722,
            131,
            "The clothes this little guy is wearing,$R;are taken from \"Teddy\"!$R;",
            "Imp Gabri",
        )?;
        ctx.show_effect_on(10005, 4516)
    })
}

/// Watching Maos (13000121), Teddy Island (map 10071000): keeps watch over the old promise with humans.
pub const WATCHING_MAOS: EventDef = event_def(
    13000121,
    "Script.M10071000.S13000121",
    EventKind::Npc,
    watching_maos,
);

fn watching_maos(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            65535,
            "Me, watcher.$R;$PLong ago, made promise with humans.$R;$PLand, yours.$R;$PSea, ours.$R;$PBut humans try to break promise.$R;$PSo, I watch.$R;",
            "Watching Maos",
        )
    })
}

pub static EVENTS: &[EventDef] = &[
    SEA_GAZING_TEDDY,
    SHOWER_MANAGER,
    SKY_GAZING_NATIVE,
    SLACKER_TINY,
    SNOWMAN,
    SQUID_GRILL_SHOP_ICE,
    SQUID_GRILL_SHOP_SOLD_OUT,
    SQUID_GRILL_SHOP_YAKISOBA,
    STALL_TINY,
    STAR_LOVING_PIRATE,
    SWEETHEART,
    TAILOR_AUNTIE,
    TAKOYAKI_SHOP_ICE,
    TAKOYAKI_SHOP,
    TEDDY_NPC,
    TEDDY_BABY_1,
    TEDDY_BABY_2,
    TEDDY_BABY_3,
    TEDDY_FURNITURE_CRAFTSMAN,
    TSUKUYOMI,
    VICE_OFFICER_MESSIA,
    WAITING_WOMAN,
    WANDERING_BARD_BRAD,
    WANWAN,
    WATCHING_MAOS,
];
