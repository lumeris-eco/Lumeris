//! Eastern Cape houses, the merchant's shop and the synthesis shop, plus the Ice Spirits of Icy Island.

use futures::future::BoxFuture;
use lumeris_db::global::PcJob;
use lumeris_db::item::WarehousePlace;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult, npc_name};
use lumeris_scripts::flags::{AYSD, DFHJFlags, Job2X_11, Job2X_12, Neko_06, World_01};

/// The character mask key the Eastern Cape flags are stored under.
const DFHJ: &str = "DFHJ";

fn dfhj(ctx: &mut ScriptCtx, f: DFHJFlags) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| pc.c_mask.test(DFHJ, f as i32))
}

fn set_dfhj(ctx: &mut ScriptCtx, f: DFHJFlags, on: bool) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_value(DFHJ, f as i32, on))
}

/// Reads the GM level of the PC's account (0 without one).
fn gm_level(ctx: &mut ScriptCtx) -> Result<u8, ScriptError> {
    ctx.with(|w, h| h.sid.and_then(|s| w.session(s).ok()).and_then(|s| s.account.as_ref()).map_or(0, |a| a.gm_level))
}

// ---- Eastern Cape Residence: Mama (11000330) ----------------------------------------------------------------------

/// The server variable counting the carapaces handed in by everyone.
const CARAPACES: &str = "Mamasan_Carapace";
const CARAPACE: u32 = 10007500;
const WELCOME: &str = "Welcome!";
const MAMA_MENU: [&str; 4] = ["Browse items", "Submit Carapace", "How many carapaces are collected?", "Do Nothing."];

/// One stage of the pet shop: below `below` carapaces, `flag` marks the opening talk, then shop `shop` and `thanks`.
/// The save field asks for a save of the server variables when a hand-in counts any carapace.
struct Stage {
    below: i32,
    flag: DFHJFlags,
    intro: &'static str,
    shop: u32,
    thanks: &'static str,
    save: bool,
}

const STAGES: [Stage; 10] = [
    Stage {
        below: 200000,
        flag: DFHJFlags::ShellCollect100k,
        intro: "The pet shop with lots of cute puppies$R;is about to open$R;$POnce we collect 100,000 'Carapaces', $Rwe'll also sell pet food$R;",
        shop: 87,
        thanks: "Thank you$R;",
        save: true,
    },
    Stage {
        below: 500000,
        flag: DFHJFlags::ShellCollect200k,
        intro: "We've already got 200,000 carapaces!$R;$RTime to sell delicious 'Pet Food'!$R;$RAnd plants count as pets too$R;I hear customers buy different 'Plant Nutrients' $R;based on their needs.$R;Once we collect 300,000 'Carapaces'$R;we'll start selling new puppies$R;",
        shop: 100,
        thanks: "Come again!$R;",
        save: true,
    },
    Stage {
        below: 550000,
        flag: DFHJFlags::ShellCollect500k,
        intro: "We've already got 500,000 carapaces!$R;$RNew puppies have arrived too$R;",
        shop: 101,
        thanks: "Come again$R;",
        save: true,
    },
    Stage {
        below: 600000,
        flag: DFHJFlags::ShellCollect550k,
        intro: "We've already got 550,000 carapaces!$R;$RNew merchandise has arrived too$R;",
        shop: 160,
        thanks: "Come again!$R;",
        save: true,
    },
    Stage {
        below: 650000,
        flag: DFHJFlags::ShellCollect600k,
        intro: "We've already got 600,000 carapaces!$R;$RNew merchandise has arrived too$R;",
        shop: 161,
        thanks: "Come again$R;",
        save: false,
    },
    Stage {
        below: 700000,
        flag: DFHJFlags::ShellCollect650k,
        intro: "We've already got 650,000 carapaces!$R;$RNew merchandise has arrived too$R;",
        shop: 162,
        thanks: "Come again$R;",
        save: false,
    },
    Stage {
        below: 750000,
        flag: DFHJFlags::ShellCollect700k,
        intro: "We've already got 700,000 carapaces!$R;$RNew merchandise has arrived too$R;",
        shop: 163,
        thanks: "Come again!$R;",
        save: false,
    },
    Stage {
        below: 800000,
        flag: DFHJFlags::ShellCollect750k,
        intro: "We've already got 750,000 carapaces!$R;$RNew merchandise has arrived too$R;",
        shop: 164,
        thanks: "Come again$R;",
        save: false,
    },
    Stage {
        below: 900000,
        flag: DFHJFlags::ShellCollect800k,
        intro: "We've already got 800,000 carapaces!$R;$RNew merchandise has arrived too$R;",
        shop: 165,
        thanks: "Come again!$R;",
        save: false,
    },
    Stage {
        below: 1000000,
        flag: DFHJFlags::ShellCollect900k,
        intro: "We've already got 900,000 carapaces!$R;$RNew merchandise has arrived too$R;",
        shop: 194,
        thanks: "Come again$R;",
        save: false,
    },
];

/// Mama (11000330), Eastern Cape Residence (map 30020001): collects carapaces server-wide and opens a pet shop that
/// grows with the total; GMs can adjust the total.
pub const MAMA: EventDef = event_def(11000330, "Script.M30020001.S11000330", EventKind::Npc, mama);

fn mama(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if gm_level(ctx)? >= 100
            && ctx.select("What would you like to do?", "", &["Enter management mode", "Cancel"]).await? == 1
        {
            return mama_admin(ctx).await;
        }
        let total = ctx.sint(CARAPACES)?;
        if total < 100000 {
            if !dfhj(ctx, DFHJFlags::ShellCollectStarted)? {
                set_dfhj(ctx, DFHJFlags::ShellCollectStarted, true)?;
                ctx.say(131, "My son actually$R;secretly raised a puppy.$R;")?;
                ctx.say(131, "Sorry, Mom.$R;")?;
                return ctx.say(131, "I had wanted to throw it away.$R;But then I grew attached to it......$R;$RAren't they cute when they bark woof woof?$R;$PNow I feel uneasy without a puppy around$R;so I'm thinking of opening a pet shop.$R;$PPuppies really love 'Carapaces'$R;If I have lots of carapaces, I can open the shop.$R;$RIt's hard to collect them alone.$R;$PIf you find any$R;don't throw them away, just give them to me$R;$PThe goal is 100,000.$R;Once I find 100,000, I'll open the shop.$R;");
            }
            let opts = ["Submit Carapace", "How many carapaces are collected?", "Do Nothing."];
            match ctx.select(WELCOME, "", &opts).await? {
                1 => {
                    submit_carapaces(ctx, false).await?;
                    ctx.save_server_svar()?;
                }
                2 => collected(ctx)?,
                _ => {}
            }
            return Ok(());
        }
        if let Some(st) = STAGES.iter().find(|s| total < s.below) {
            if !dfhj(ctx, st.flag)? {
                set_dfhj(ctx, st.flag, true)?;
                ctx.say(131, st.intro)?;
                ctx.open_shop_buy(st.shop).await?;
                return ctx.say(131, st.thanks);
            }
            match ctx.select(WELCOME, "", &MAMA_MENU).await? {
                1 => {
                    ctx.open_shop_buy(st.shop).await?;
                    ctx.say(131, st.thanks)?;
                }
                2 => submit_carapaces(ctx, st.save).await?,
                3 => collected(ctx)?,
                _ => {}
            }
            return Ok(());
        }
        if !dfhj(ctx, DFHJFlags::ShellCollect1M)? {
            set_dfhj(ctx, DFHJFlags::ShellCollect1M, true)?;
            ctx.say(131, "Truly thank you, everyone,$R;we've finally got 1,000,000 carapaces!$R;$RNew merchandise has arrived too$R;")?;
            ctx.open_shop_buy(195).await?;
            return ctx.say(131, "Come again!$R;");
        }
        let opts = [
            "Browse items (Shop 1)",
            "Browse items (Shop 2)",
            "Submit Carapace",
            "How many carapaces are collected?",
            "Do Nothing.",
        ];
        match ctx.select(WELCOME, "", &opts).await? {
            1 => {
                ctx.open_shop_buy(194).await?;
                ctx.say(131, "Come again$R;")
            }
            2 => {
                ctx.open_shop_buy(195).await?;
                ctx.say(131, "Come again!$R;")
            }
            3 => submit_carapaces(ctx, false).await,
            4 => collected(ctx),
            _ => Ok(()),
        }
    })
}

/// Opens the NPC trade; every carapace handed over adds to the server total (other items handed over are kept by
/// the NPC). `save` saves the server variables when something was counted.
async fn submit_carapaces(ctx: &mut ScriptCtx, save: bool) -> ScriptResult {
    let name = npc_name(ctx.event_id);
    let traded = ctx.npc_trade(&name).await?;
    let count: i32 = traded.iter().filter(|i| i.id == CARAPACE).map(|i| i32::from(i.stack)).sum();
    if count > 0 {
        ctx.say(131, &format!("Submitted {count} carapaces"))?;
        // security: the total saturates, so it never wraps to a negative count
        let total = ctx.sint(CARAPACES)?.saturating_add(count);
        ctx.set_sint(CARAPACES, total)?;
        if save {
            ctx.save_server_svar()?;
        }
    }
    Ok(())
}

/// Tells the server total and what the next goal unlocks.
fn collected(ctx: &mut ScriptCtx) -> ScriptResult {
    let total = ctx.sint(CARAPACES)?;
    ctx.say(131, &format!("Currently......$R;{total} carapaces!$R;"))?;
    const NEXT: [(DFHJFlags, &str); 11] = [
        (DFHJFlags::ShellCollect1M, "Thank you so much.$RThanks to you,$Rour shop has plenty of 'Carapaces' now$R;$RIf there's anything else next time$Rwe'll be counting on you$R;"),
        (DFHJFlags::ShellCollect900k, "Once we collect 1,000,000 'Carapaces'$R;we'll start selling items pets love$R;"),
        (DFHJFlags::ShellCollect800k, "Once we collect 900,000 'Carapaces'$R;we'll start selling items pets love$R;"),
        (DFHJFlags::ShellCollect750k, "Once we collect 800,000 'Carapaces'$R;we'll start selling items pets love$R;"),
        (DFHJFlags::ShellCollect700k, "Once we collect 750,000 'Carapaces'$R;we'll start selling items pets love$R;"),
        (DFHJFlags::ShellCollect650k, "Once we collect 700,000 'Carapaces'$R;we'll start selling items pets love$R;"),
        (DFHJFlags::ShellCollect600k, "Once we collect 650,000 'Carapaces'$R;we'll start selling items pets love$R;"),
        (DFHJFlags::ShellCollect550k, "Once we collect 600,000 'Carapaces'$R;we'll start selling items pets love$R;"),
        (DFHJFlags::ShellCollect500k, "Once we collect 550,000 'Carapaces'$R;we'll start selling items pets love$R;"),
        (DFHJFlags::ShellCollect200k, "Once we collect 500,000 'Carapaces'$R;we'll start selling new puppies$R;"),
        (DFHJFlags::ShellCollect100k, "Once we collect 500,000 'Carapaces'$R;we'll start selling pet food$R;$PAlso, the new batch of puppies$R;seems about to be born!$R;$RIf we start selling pet food$R;I hope we can also expand the puppy varieties$R;"),
    ];
    for (f, text) in NEXT {
        if dfhj(ctx, f)? {
            return ctx.say(131, text);
        }
    }
    ctx.say(131, "Find 100,000 'Carapaces'$R;and we can open the shop!$R;")
}

/// GM menu: raises or lowers the server carapace total (never below 0 when lowering).
async fn mama_admin(ctx: &mut ScriptCtx) -> ScriptResult {
    let parse = |s: String| s.trim().parse::<i32>().map_err(|_| ScriptError::Msg("not a number".into()));
    // input type 3: the item code box
    match ctx.select("What would you like to do?", "", &["Increase", "Decrease", "Do Nothing."]).await? {
        1 => {
            let n = parse(ctx.input_box("Enter the amount to increase", 3).await?)?;
            let total = ctx.sint(CARAPACES)?.saturating_add(n);
            ctx.set_sint(CARAPACES, total)
        }
        2 => {
            let n = parse(ctx.input_box("Enter the amount to decrease", 3).await?)?;
            let total = ctx.sint(CARAPACES)?;
            ctx.set_sint(CARAPACES, if total > n { total.saturating_sub(n) } else { 0 })
        }
        _ => Ok(()),
    }
}

// ---- Eastern Cape Residence: Zorn (11000332) ----------------------------------------------------------------------

/// Zorn (11000332), Eastern Cape Residence (map 30020001): Imp Gabriel introduces the timid dog.
pub const ZORN: EventDef = event_def(11000332, "Script.M30020001.S11000332", EventKind::Npc, zorn);

fn zorn(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc(11000434, 131, "His name is Zorn!$R;He's quiet and a bit timid$R;")?;
        ctx.say(500, "Hm?$R;")
    })
}

// ---- Eastern Cape Residence 2: the dogs, Imp Gabriel and Kind Gurudo ---------------------------------------------

/// Dooley (11000595), Eastern Cape Residence (map 30020004): one line.
pub const DOOLEY: EventDef = event_def(11000595, "Script.M30020004.S11000595", EventKind::Npc, dooley);

fn dooley(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(111, "Haha!!$R;") })
}

/// Genie (11000596), Eastern Cape Residence (map 30020004): one line.
pub const GENIE: EventDef = event_def(11000596, "Script.M30020004.S11000596", EventKind::Npc, genie);

fn genie(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(501, "Hehe!!$R;") })
}

/// Go Game (11000594), Eastern Cape Residence (map 30020004): one line.
pub const GO_GAME: EventDef = event_def(11000594, "Script.M30020004.S11000594", EventKind::Npc, go_game);

fn go_game(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(111, "Yap yap yap yap!!!$R;") })
}

const GURUDO: u32 = 11000583;
const GABRIEL: u32 = 11000588;
const GIANT_WHEAT_FLOUR: u32 = 10001100;

/// Imp Gabriel (11000588), Eastern Cape Residence (map 30020004): Merchant job change, takes the 10 Giant Wheat
/// Flour delivery together with Kind Gurudo.
pub const IMP_GABRIEL: EventDef = event_def(11000588, "Script.M30020004.S11000588", EventKind::Npc, imp_gabriel);

fn imp_gabriel(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(Job2X_12::CollectingOil))? {
            return ctx.say(131, "Uncle Gurudu is really kind to the doggies!$R;");
        }
        flour_delivery(ctx)
    })
}

/// Kind Gurudo (11000583), Eastern Cape Residence (map 30020004): Merchant job change, takes the 10 Giant Wheat
/// Flour delivery and sends the player on with the oil.
pub const KIND_GURUDO: EventDef = event_def(11000583, "Script.M30020004.S11000583", EventKind::Npc, kind_gurudo);

fn kind_gurudo(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { flour_delivery(ctx) })
}

/// The flour step of the Merchant job change: 10 Giant Wheat Flour move the quest on to the oil delivery.
fn flour_delivery(ctx: &mut ScriptCtx) -> ScriptResult {
    let (started, collecting, given) = ctx.pc_mut(|pc| {
        let m = &pc.c_mask;
        (
            m.test_flag(Job2X_12::JobChangeStarted),
            m.test_flag(Job2X_12::CollectingYellowFlour),
            m.test_flag(Job2X_12::GaveYellowFlour),
        )
    })?;
    if !started {
        return Ok(());
    }
    if collecting && !given {
        ctx.say_npc(GURUDO, 131, "Why so slow!!$R;$RThe doggies... the doggies...$Rare going hungry!!$R;$P'Giant Wheat Flour' is an essential material$Rwhen making pet food!$R;")?;
        ctx.say_npc(GABRIEL, 131, "Uncle Gurudu... why are you so angry?$RYou're usually so kind...$R;")?;
        ctx.say_npc(GURUDO, 131, "Ah... no, that's not... that... that$Rumm... umm...$RPhew... kid, just be quiet$R;$RHm...?$R;")?;
        if ctx.count_item(GIANT_WHEAT_FLOUR)? >= 10 {
            ctx.take_item(GIANT_WHEAT_FLOUR, 10)?;
            ctx.pc_mut(|pc| {
                let m = &mut pc.c_mask;
                m.set_flag(Job2X_12::GaveYellowFlour, true);
                m.set_flag(Job2X_12::CollectingOil, true);
                m.set_flag(Job2X_12::CollectingYellowFlour, false);
            })?;
            ctx.say_npc(GURUDO, 131, "Yes, 10 portions of 'Giant Wheat Flour'$Rdelivered for sure!$R;$RDelivering goods accurately$Raccording to customer orders$Ris the most important thing for a merchant$R;")?;
            return ctx.say_npc(GURUDO, 131, "The next delivery destination is...$RHey... stop complaining!$R;$PPlease deliver 10 portions of 'Petroleum'$Rto Plantz at Einsaus for me$R;$RI'll head over later too...$RI'm counting on you$R;");
        }
        return ctx.say_npc(GURUDO, 131, "!!$RThis isn't 10 'Giant Wheat Flour'!!$RBring it again!$R;");
    }
    ctx.say_npc(GURUDO, 131, "Please deliver 10 portions of 'Oil'$Rto Plantz at Einsaus$R;$RI'm counting on you$R;")
}

/// Zorn (11000593), Eastern Cape Residence (map 30020004): one line.
pub const ZORN_2: EventDef = event_def(11000593, "Script.M30020004.S11000593", EventKind::Npc, zorn_2);

fn zorn_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(501, "Grrr~$R;") })
}

// ---- Eastern Cape Merchant's Shop: Guild Merchant (11000060) ------------------------------------------------------

const GUILD_MERCHANT_TITLE: &str = "Guild Merchant";

/// Guild Merchant (11000060), Eastern Cape Merchant's Shop (map 30060000): shop 22, bank, warehouse for 100 gold and
/// Token Jewels.
pub const GUILD_MERCHANT: EventDef =
    event_def(11000060, "Script.M30060000.S11000060", EventKind::Npc, guild_merchant_far_east);

fn guild_merchant_far_east(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(guild_merchant(ctx, 22, 100, WarehousePlace::FarEast))
}

/// The guild merchant menu: buy and sell in `shop`, the bank, the warehouse at `place` for `ware_fee` gold, and the
/// Token Jewel service.
async fn guild_merchant(ctx: &mut ScriptCtx, shop: u32, ware_fee: i64, place: WarehousePlace) -> ScriptResult {
    let fee = if ware_fee > 0 { format!("{ware_fee} gold") } else { "free".to_string() };
    let ware = format!("Use warehouse ({fee})");
    let opts = ["Buy", "Sell", "Bank deposit", "Bank withdraw", ware.as_str(), "'Token Jewel' service", "Nothing"];
    match ctx.select("What would you like to do?", "", &opts).await? {
        1 => ctx.open_shop_buy(shop).await?,
        2 => ctx.open_shop_sell(shop).await?,
        3 => ctx.bank(true).await?,
        4 => ctx.bank(false).await?,
        5 => {
            let paid = ctx.pc_mut(|pc| {
                if pc.gold() < ware_fee {
                    return false;
                }
                pc.set_gold(pc.gold() - ware_fee);
                true
            })?;
            if paid {
                ctx.open_ware_house(place).await?;
            } else {
                ctx.say_t(131, "Not enough funds!$R;", GUILD_MERCHANT_TITLE)?;
            }
        }
        6 => lumeris_scripts::bases::token_jewel_service(ctx).await?,
        _ => {}
    }
    ctx.say_t(131, "Welcome back next time!$R;", GUILD_MERCHANT_TITLE)
}

// ---- Eastern Cape Merchant's Shop: Mr. Liji (11000171) ------------------------------------------------------------

const LIJI_TITLE: &str = "What would you like to ask?";
const LIJI_WEAPON: &str = "Ah! This?$R;You noticed something special, didn't you$R;$RThis is a 'Furoshiki' my mother made for me$R;$PEven though it's just two pieces of cloth folded together$R;$RIt's used in more ways than you'd think$R;$PTo sew the cloth, you need 'Needle' and 'Thread'$R;$ROf course, that goes without saying$R;";
const LIJI_JACKET: &str = "This 'Worker's Jacket' is$R;a special jacket with light attribute$R;If you can get the 'Light Summoning Stone'$R;from the Acronia Coast$R;the tailor lady will make it for you$R;$PIf light summoning works$R;I wonder if 'Dark Summoning Stone' would also work$R;$RI'd like to try it as an experiment$R;But I'm scared to go to the 'Isle of the Undead'$R;Could you go in my place?$R;";
const LIJI_PANTS: &str = "Ah! This?$R;You noticed something special, these are 'Long Pants'$R;$RSince Dad gave them to me after he stopped wearing them$R;they're a bit loose$R;$PDad is from Morgan$R;$RSo he probably bought them in the west$R;";
const LIJI_SANDALS: &str = "Ah! This?$R;You noticed something special, didn't you$R;$RThese are 'Genuine Leather Sandals'$R;The uncle next door is selling them$R;If you like them, why not buy a pair?$R;";

/// Mr. Liji (11000171), Eastern Cape Merchant's Shop (map 30060000): talks about his outfit; after the greens were
/// given to his Cargo Crawler Lika, one Lika talk may give his snack.
pub const MR_LIJI: EventDef = event_def(11000171, "Script.M30060000.S11000171", EventKind::Npc, mr_liji);

fn mr_liji(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Aren't I handsome??$R;$RFeel free to ask me anything!$R;")?;
        if dfhj(ctx, DFHJFlags::GaveVegetables)? {
            let opts = [
                "About the weapon",
                "About the hat",
                "About the T-shirt",
                "About the pants",
                "About the shoes",
                "About you",
                "About Lika",
                "Nothing to ask",
            ];
            match ctx.select(LIJI_TITLE, "", &opts).await? {
                1 => ctx.say(131, LIJI_WEAPON)?,
                2 => ctx.say(131, "Ah! This?$R;You noticed something special, didn't you$R;$RThis is a 'Cloth Headband'$R;It's like a symbol of merchants$R;$PIt's made by rolling up 'Cloth'$R;$RLook at this 'Glass Bead'$R;It's stuck on with 'Glue'$R;It won't fall off easily$R;$RYou're asking where I got the glass bead?$R;$RWell? I got it from my dad, so...$R;But 'Glass Material' is the raw material$R;That much I'm sure of...$R;")?,
                3 => ctx.say(131, LIJI_JACKET)?,
                4 => ctx.say(131, LIJI_PANTS)?,
                5 => ctx.say(131, LIJI_SANDALS)?,
                6 => liji_about_me(ctx)?,
                7 => {
                    // security: the greens flag is read again after the menu, so two open menus give one snack chance
                    if !dfhj(ctx, DFHJFlags::GaveVegetables)? {
                        return Ok(());
                    }
                    set_dfhj(ctx, DFHJFlags::GaveVegetables, false)?;
                    match ctx.random(1, 4)? {
                        1 => ctx.say(131, "Lika is the name of my$R;'Cargo Crawler' that I raise$R;$RI've raised it since it was little!$R;")?,
                        2 => {
                            ctx.say(131, "Thanks for giving the 'Greens' to Lika$R;Really, thank you$R;$RThis is my snack for today$R;Take it... go ahead$R;")?;
                            // gift: one snack chance per greens, guarded by `GaveVegetables` cleared above in this segment
                            ctx.give_item(10009000, 1, 0, 0)?;
                        }
                        3 => ctx.say(131, "Lika especially loves greens$R;Won't even look at 'Lettuce'!$R;")?,
                        _ => ctx.say(131, "Lika has siblings$R;But I have no idea where they all went$R;")?,
                    }
                }
                _ => {}
            }
            return Ok(());
        }
        let opts = [
            "About the weapon",
            "About the shield",
            "About the hair accessory",
            "About the clothes",
            "About the shoes",
            "About you",
            "Nothing to ask",
        ];
        match ctx.select(LIJI_TITLE, "", &opts).await? {
            1 => ctx.say(131, LIJI_WEAPON),
            2 => ctx.say(131, "Ah! This?$R;You noticed something special, didn't you$R;$RThis is a 'Cloth Headband'$R;It's like a symbol of merchants$R;$PIt's made by rolling up 'Cloth'$R;$RLook at this 'Glass Bead'$R;It's stuck on with 'Glue'$R;It won't fall off easily$R;$RAsking where I got the glass bead?$R;$RWell? I got it from my dad, so...$R;But 'Glass Material' is the raw material$R;That much I'm sure of...$R;"),
            3 => ctx.say(131, LIJI_JACKET),
            4 => ctx.say(131, LIJI_PANTS),
            5 => ctx.say(131, LIJI_SANDALS),
            6 => liji_about_me(ctx),
            _ => Ok(()),
        }
    })
}

fn liji_about_me(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say(131, "My name is Lucky$R;I travel with my dad while doing business$R;$RIf you find something you like, why not buy it?$R;")?;
    ctx.say(131, "What?!$R;What kind of way is that to talk to a customer?$R;")
}

// ---- Eastern Cape Synthesis Shop: Appraiser (11000451), Item Refiner (11000448) ----------------------------------

/// Appraiser (11000451), Eastern Cape Synthesis Shop (map 30011000): first-talk introduction, then item appraisal.
pub const APPRAISER: EventDef = event_def(11000451, "Script.M30011000.S11000451", EventKind::Npc, appraiser);

fn appraiser(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let talked = ctx.pc_mut(|pc| pc.c_mask.test_flag(World_01::TalkedToAppraiser))?;
        if !talked {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(World_01::TalkedToAppraiser, true))?;
            return ctx.say_t(131, "Hello! I am the 'Appraiser'.$R;$RThere's a saying: an old horse knows the way.$R;$PI use my long life experience$R;to 'Appraise' unidentified items.$R;$PWhen you find unidentified items,$R;bring them to me.$R;", "Appraiser");
        }
        ctx.identify().await
    })
}

/// Item Refiner (11000448), Eastern Cape Synthesis Shop (map 30011000): hair tonic tutorial, treasure boxes,
/// synthesis and the repair toolbox shop.
pub const ITEM_REFINER: EventDef = event_def(11000448, "Script.M30011000.S11000448", EventKind::Npc, item_refiner);

const REFINER: &str = "Item Refiner";

fn item_refiner(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (tonic_done, talked, level) = ctx.pc_mut(|pc| {
            (
                pc.c_mask.test_flag(World_01::HairTonicQuestDone),
                pc.c_mask.test_flag(World_01::TalkedToItemRefiner),
                pc.level(),
            )
        })?;
        if !tonic_done {
            return hair_tonic_quest(ctx).await;
        }
        if !talked {
            return refiner_first_talk(ctx).await;
        }
        let (free, money) = if level < 16 { ("free", 0) } else { ("100 gold", 100) };
        let box_opt = format!("Open Treasure Box ({free})");
        let opts =
            [box_opt.as_str(), "Refine Item", "Medicine Synthesis", "Wood Processing", "Buy Repair Toolbox", "Cancel"];
        match ctx.select("What to do?", "", &opts).await? {
            1 => {
                let paid = ctx.pc_mut(|pc| {
                    if pc.gold() < money {
                        return false;
                    }
                    pc.set_gold(pc.gold() - money);
                    true
                })?;
                if paid {
                    ctx.open_treasure_box().await
                } else {
                    ctx.say(131, "Not enough funds!$R;")
                }
            }
            2 => ctx.synthese(2009, 4, false).await,
            3 => ctx.synthese(2022, 5, false).await,
            4 => ctx.synthese(2020, 3, false).await,
            5 => ctx.open_shop_buy(6).await,
            _ => Ok(()),
        }
    })
}

/// The Item Refiner introduces himself and answers questions until "Nothing to ask".
async fn refiner_first_talk(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(World_01::TalkedToItemRefiner, true))?;
    ctx.say_t(131, "I am the 'Item Refiner'$R;dispatched by the 'Guild Council'$R;of 'Acropolis'.$R;$PI'm responsible for handling the 'Refinement' and 'Synthesis' of items,$R;and besides that,$R;also opening 'Treasure Boxes'.$R;$RIf there's a 'Treasure Box' that won't open,$R;bring it to me!$R;", REFINER)?;
    let opts = [
        "What is 'Refinement'?",
        "What is 'Synthesis'?",
        "How to request 'Refinement' and 'Synthesis'",
        "What is a 'Treasure Box'?",
        "Nothing to ask",
    ];
    let mut selection = ctx.select("Anything you'd like to ask?", "", &opts).await?;
    while selection != 5 {
        match selection {
            1 => ctx.say_t(131, "'Refinement'$R;is the process of removing impurities from items,$R;turning them into more useful materials.$R;$PIf you are a 'Production-class job',$R;one day,$R;you'll be able to do this yourself.$R;$PIn addition,$R;it also has the effect of reducing 'weight' and 'volume',$R;so when you want to transport items,$R;learning 'Refinement' will be quite handy!$R;", REFINER)?,
            2 => ctx.say_t(131, "'Synthesis'$R;means using 2 or more items$R;to create a new item.$R;$RWhat I'm in charge of is$R;'Medicine Synthesis' and 'Wood Processing'.$R;$P'Medicine Synthesis' is mixing medicinal$R;powders and liquids together$R;to create medicines with better effects.$R;$R'Wood Processing' is the method of$R;processing wood materials into other shaped parts.$R;$PIf you are a 'Production-class job',$R;by using different skills,$R;you can perform different syntheses,$R;and complete it yourself.$R;", REFINER)?,
            3 => ctx.say_t(131, "The way to request is simple!$R;$RWith the materials in hand,$R;just talk to me.$R;$PWith the materials you carry,$R;I'll tell you the recipes you can$R;'Refine' or 'Synthesize'.$R;$RThen decide what and how many to make,$R;and press 'OK'.$R;$PWhen items are insufficient,$R;I'll tell you what's missing.$R;$RUse that as a reference!$R;$P'Refinement' and 'Synthesis'$R;may both fail.$R;$RTo prevent failure,$R;preparing extra materials$R;will give you peace of mind.$R;", REFINER)?,
            4 => ctx.say_t(131, "A 'Treasure Box'$R;is a box found in fields or dungeons,$R;containing items.$R;$PVarious items are inside,$R;but unless opened,$R;no one knows what's inside.$R;$RAh! You can also sell them unopened!$R;$PThere are three types of 'Treasure Boxes':$R;'Wooden Box', 'Treasure Chest', 'Container'.$R;$REspecially the 'Container',$R;which is a product of the Mechanical Era.$R;$RInside are valuable items called 'Excavated Goods'!$R;$POpening 1 'Treasure Box' costs 100 gold,$R;but there's a special bonus for beginners!$R;$RAll free up to LV16,$R;so feel free to bring them in!$R;", REFINER)?,
            _ => {}
        }
        selection = ctx.select("Anything you'd like to ask?", "", &opts).await?;
    }
    Ok(())
}

/// The beginner hair tonic tutorial: hands out the three ingredients once and offers the medicine synthesis.
async fn hair_tonic_quest(ctx: &mut ScriptCtx) -> ScriptResult {
    let started = ctx.pc_mut(|pc| pc.c_mask.test_flag(World_01::HairTonicQuestStarted))?;
    if started {
        ctx.pc_mut(|pc| pc.c_mask.set_flag(World_01::HairTonicQuestDone, true))?;
        return ctx.say_t(131, "All done, want to take a look?$R;$RBy synthesizing this way,$R;you can make interesting things.$R;$RGo experience various syntheses yourself!$R;", REFINER);
    }
    ctx.say_t(131, "Hello, I am the Item Refiner.$R;$RWe currently have a giveaway event$R;for beginners that hands out items.$R;$PWould you like to try a synthesis?$R;", REFINER)?;
    match ctx.select("What will you do?", "", &["Try it", "Don't"]).await? {
        1 => {
            if !(ctx.check_inventory(10000604, 1)?
                && ctx.check_inventory(10001905, 1)?
                && ctx.check_inventory(10035400, 1)?)
            {
                return ctx.say_t(131, "Hmm?$R;$RI cannot give you the items!$R;Reduce what you're carrying and come back!$R;", REFINER);
            }
            // security: the started flag is read again after the menu, so a second run that waited in the same menu
            // gives nothing
            if ctx.pc_mut(|pc| pc.c_mask.test_flag(World_01::HairTonicQuestStarted))? {
                return Ok(());
            }
            ctx.pc_mut(|pc| pc.c_mask.set_flag(World_01::HairTonicQuestStarted, true))?;
            ctx.play_sound(2040, false, 100, 50)?;
            // gift: the tutorial ingredients, once, guarded by `HairTonicQuestStarted` set above in the same segment
            ctx.give_item(10000604, 1, 0, 0)?;
            // gift: the tutorial ingredients, once, guarded by `HairTonicQuestStarted`
            ctx.give_item(10001905, 1, 0, 0)?;
            // gift: the tutorial ingredients, once, guarded by `HairTonicQuestStarted`
            ctx.give_item(10035400, 1, 0, 0)?;
            ctx.say_npc_t(0, 65535, "Obtained 'Honey',$R;'Bark Essence',$R;'Resurrection Potion'!$R;", " ")?;
            ctx.say_t(131, "What we'll make this time is$R;a mysterious potion that makes hair grow rapidly,$R;'Hair Tonic'.$R;$PThe well-moisturizing 'Honey'$R;dropped by Killer Bees!$R;$RGrowing on small trees,$R;the 'Bark Essence' that makes hair$R;soft and shiny!$R;$PAnd the 'Resurrection Potion'$R;that revives dead hair follicles!$R;$PUse the 'Medicine Synthesis' skill$R;with these items, give it a try?$R;", REFINER)?;
            match ctx.select("What will you do?", "", &["Try it", "Just take the items"]).await? {
                1 => ctx.synthese(2022, 5, false).await,
                2 => {
                    ctx.pc_mut(|pc| {
                        pc.c_mask.set_flag(World_01::HairTonicQuestDone, true);
                        // intentional: fame 0 wraps and `set_fame` turns it back into 0
                        pc.set_fame(pc.fame().wrapping_sub(1));
                    })?;
                    ctx.say_t(131, "How cruel...QAQ!$R;", REFINER)
                }
                _ => Ok(()),
            }
        }
        2 => ctx.pc_mut(|pc| pc.c_mask.set_flag(World_01::HairTonicQuestDone, true)),
        _ => Ok(()),
    }
}

// ---- Icy Island: Ais (11000200, 11000201), Ais Chief (11000199) --------------------------------------------------

const MYSTERIOUS_CRYSTAL: u32 = 10011000;

/// Ais (11000200), Icy Island (map 10051100): notices a Mysterious Crystal on the player.
pub const AIS: EventDef = event_def(11000200, "Script.M10051100.S11000200", EventKind::Npc, ais);

fn ais(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(MYSTERIOUS_CRYSTAL)? >= 1 {
            return ctx.say(131, "I can feel powerful crystal vibrations from you$R;Could it be that you have$Rthe 'Mysterious Crystal' on you?$R;");
        }
        ctx.say(131, "Sigh...$RIt's been so long since I've$Rmet a living person...$R;")
    })
}

/// Ais (11000201), Icy Island (map 10051100): sends a player with a Mysterious Crystal to the chief.
pub const AIS_2: EventDef = event_def(11000201, "Script.M10051100.S11000201", EventKind::Npc, ais_2);

fn ais_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(MYSTERIOUS_CRYSTAL)? >= 1 {
            return ctx.say(131, "Oh!$RYou have a 'Mysterious Crystal' on you?$RYou must go meet our chief.$R;");
        }
        ctx.say(131, "Welcome to Ice Spirit Island$R;")
    })
}

const CHIEF: &str = "Aysie Chief";
const ANZU: &str = "Nekomata (Anzu)";
const TITUS_CRYSTAL: u32 = 10011001;
const ICE_SPIRIT_FLOWER: u32 = 50035651;
const ICE_SPIRIT_MARIONETTE: u32 = 10019300;

/// Ais Chief (11000199), Icy Island (map 10051100): shapes the Titus Crystal into the Aysie Prism for the Anzu
/// quest, hands Rangers the Ice Spirit Flower, and trades a Mysterious Crystal for the Ice Spirit marionette.
pub const AIS_CHIEF: EventDef = event_def(11000199, "Script.M10051100.S11000199", EventKind::Npc, ais_chief);

fn ais_chief(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (anzu, ranger) = ctx.pc_mut(|pc| {
            let (a, c) = (&pc.a_mask, &pc.c_mask);
            (
                a.test_flag(Neko_06::AnzuQuestStarted)
                    && !a.test_flag(Neko_06::GotAnzu)
                    && c.test_flag(Neko_06::SearchAis)
                    && !c.test_flag(Neko_06::LearnedRecoveryMethod),
                c.test_flag(Job2X_11::JobChangeStarted) && pc.job == PcJob::RANGER,
            )
        })?;
        if anzu && ctx.count_item(TITUS_CRYSTAL)? > 0 {
            return aysie_prism(ctx);
        }
        if ranger && ctx.count_item(ICE_SPIRIT_FLOWER)? == 0 {
            if ctx.check_inventory(ICE_SPIRIT_FLOWER, 1)? {
                if !ctx.pc_mut(|pc| pc.marionette.is_some())? {
                    return ctx.say(131, "Looking for the 'Ice Spirit Flower'?$R;$RIt isn't anything precious, here you go$R;$PThough... if a human touches it with bare hands$R;it'll melt away...$R;$RAfter you transform into a Marionette$R;come talk to me again$R;");
                }
                // gift: the job change flower, given only while the PC holds none
                ctx.give_item(ICE_SPIRIT_FLOWER, 1, 0, 0)?;
                return ctx.say(131, "Looking for the 'Ice Spirit Flower'?$R;$RIt isn't anything precious, here you go$R;$PPlease take it$R;");
            }
            return ctx.say(131, "Looking for the 'Ice Spirit Flower'?$R;$RHere, take it$R;It isn't anything precious$R;$PBut your bags look too full$R;$ROrganize your inventory and come back$R;");
        }
        let (gave, answered) =
            ctx.pc_mut(|pc| (pc.c_mask.test_flag(AYSD::GaveStrangeCrystal), pc.c_mask.test_flag(AYSD::AnsweredCrystalState)))?;
        if gave && !answered {
            ctx.say(131, "Welcome to our island$R;The new life you gave us is thriving$R;")?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(AYSD::AnsweredCrystalState, true))?;
        }
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(AYSD::FirstTalk))? {
            ctx.say(131, "I am the chief of the Ice Spirit clan$R;This island is the homeland of us Ice Spirits...$R;")?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(AYSD::FirstTalk, true))?;
        }
        if ctx.count_item(MYSTERIOUS_CRYSTAL)? == 0 {
            return ctx.say(131, "We signed a treaty with the Nosen Kingdom$R;to protect the independence of this island$R;");
        }
        ctx.say(131, "You have the 'Mysterious Crystal'$R;$PYou came here through the corridor,$Rto bestow new life upon us, didn't you?$R;")?;
        ice_spirit_marionette(ctx).await
    })
}

/// The Anzu quest step: the Titus Crystal becomes the Aysie Prism and the chief explains how to separate the souls.
fn aysie_prism(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "My, $Rwhat a small, cute visitor!$R;$ROh? $RYou... carry two lives within$R one body, don't you?$R;", CHIEF)?;
    ctx.say_npc_t(0, 131, "Told the Aysie Chief$Rthe story so far.$R;", " ")?;
    ctx.say_t(131, "...Yes, the Titania one is$Rquite right.$R;$PWe project a part of our own life$Ronto the 'Mysterious Crystals'$Rthat adventurers bring us$Rto increase our clan.$R;$PFor that, we use a specially$Rcrafted prism.$R;$RHowever...$RWhether your souls can be separated$R...we won't know until we try.$R;", CHIEF)?;
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.say_npc_t(0, 131, "Lost the 'Titus Crystal'!$R;", " ")?;
    ctx.take_item(TITUS_CRYSTAL, 1)?;
    ctx.say_npc_t(0, 131, "Obtained the 'Aysie Prism'!$R;", " ")?;
    ctx.give_item(10011002, 1, 0, 0)?;
    ctx.say_t(131, "I've shaped the crystal you brought$Rinto a prism form.$R;", CHIEF)?;
    ctx.say_npc_t(0, 131, "Yay, thank you!$R;Hey, hey$R;KOU$R;$RSo, so, from now...$R;", ANZU)?;
    ctx.say_t(131, "Wait! Hold on!$R;$RIf you separate here and now$Ryour souls will be blown$Roff somewhere else.$R;$PIt must be done near your empty shell.$R;$RAnd there's one more important thing...$R;", CHIEF)?;
    ctx.say_npc_t(0, 131, "???$R;", ANZU)?;
    ctx.say_t(131, "Earlier you spoke of the Nekomata$Rwho lost their hearts, didn't you?$R;$RBefore separating$Rbe sure to gather their hearts too.$R;", CHIEF)?;
    ctx.say_npc_t(0, 131, "My sisters' hearts?$R;", ANZU)?;
    ctx.say_t(131, "Yes,$R;when this person's soul returns to their body$Rif the Nekomata's hearts are nearby$R;$Ryour sisters too$Rshould be able to return to their original form.$R;", CHIEF)?;
    ctx.say_npc_t(0, 131, "But, where could they be...$R;", " ")?;
    ctx.say_t(131, "...$R;$RPlaces of memory with you...people of memory...$R;$PThe places the Nekomata$Rstill cling to in their hearts$Rare surely, surely where they are.$R;$RRemember.$R;", CHIEF)?;
    ctx.say_npc_t(0, 131, "...Mm.$R;$RLet's go, Anzu!$RTo find your sisters.$R;", " ")?;
    ctx.say_npc_t(0, 131, "Mm!$R;", ANZU)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_06::LearnedRecoveryMethod, true))
}

/// Offers to trade the Mysterious Crystal for the Ice Spirit marionette; the explanation leads back to the offer.
async fn ice_spirit_marionette(ctx: &mut ScriptCtx) -> ScriptResult {
    let opts = ["Give it to him", "Don't give it", "Why do you need the 'Mysterious Crystal'?"];
    loop {
        match ctx.select("Give him the 'Mysterious Crystal'?", "", &opts).await? {
            1 => {
                if !ctx.check_inventory(ICE_SPIRIT_MARIONETTE, 1)? {
                    return ctx.say(131, "Your bags are too full$R;$RReduce your inventory and come back$R;");
                }
                ctx.take_item(MYSTERIOUS_CRYSTAL, 1)?;
                ctx.say(131, "Gave the 'Mysterious Crystal'$R;")?;
                ctx.say(131, "Thank you$R;$RNow our race$Rwill have a new life born$R;$PPlease accept this$R;$RThis crystal carries the power of us Ice Spirits.$RHold it in your hand and focus your mind$Rand you will gain new power$R;")?;
                ctx.give_item(ICE_SPIRIT_MARIONETTE, 1, 0, 0)?;
                ctx.say(131, "Obtained 'Marionette - Ice Spirit'$R;")?;
                ctx.say(131, "Goodbye$R;")?;
                return ctx.pc_mut(|pc| {
                    pc.c_mask.set_flag(AYSD::GaveStrangeCrystal, true);
                    pc.c_mask.set_flag(AYSD::AnsweredCrystalState, true);
                });
            }
            3 => ctx.say(131, "The souls of us Ice Spirits,$Rare said to be born from the 'Mysterious Crystals'$Rthat appear from land full of vitality$R;$PIn this land of bitter cold$Rthere are no 'Strange Crystals'$R;$RSo to preserve our race$Rwe must rely on the strength of adventurers$R;")?,
            _ => return Ok(()),
        }
    }
}

pub static EVENTS: &[EventDef] = &[
    MAMA,
    ZORN,
    DOOLEY,
    GENIE,
    GO_GAME,
    IMP_GABRIEL,
    KIND_GURUDO,
    ZORN_2,
    GUILD_MERCHANT,
    MR_LIJI,
    APPRAISER,
    ITEM_REFINER,
    AIS,
    AIS_2,
    AIS_CHIEF,
];
