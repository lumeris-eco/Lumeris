//! Uptown streets: the ECO Ticket Collector, the marionette guide Elena, the Furniture Craftsman, the merchant-quest
//! helpers around Grandpa, the Guild Palace Guide Robot and the silent boards.

use futures::future::BoxFuture;
use lumeris_db::item::types::EquipSlot;
use lumeris_map_core::content::knight_army::{Faction, faction_of};
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, QuestTexts, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::{JobBasic_12, Knights, Neko_04, Puppetry};

/// The body of an NPC without dialog: the click only ends the event.
fn silent(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

// ---- Uptown: ECO Ticket Collector (18001578) ----------------------------------------------------------------------

const ECO_TICKET: u32 = 10048005;
const HAIR_COST: u16 = 30;
const HAIR_SPECIAL_COST: u16 = 200;
const HAIR_WAKAMIDORI: u32 = 10074808;
const HOUSE_ACROPOLIS: u32 = 30000000;
const HOUSE_FAREAST: u32 = 30000100;
const HOUSE_MOOG: u32 = 30000200;
const HOUSE_IRONSOUTH: u32 = 30000300;
const HOUSE_NORTHERN: u32 = 30000400;
const HOUSE_ACROPOLIS_COST: u16 = 15;
const HOUSE_ARMY_COST: u16 = 30;
const ENH_CRYSTAL_COST: u16 = 1;
const ENH_BASE_QTY: u16 = 10;
const BASE_LIFE: u32 = 90000043;
const ENH_LIFE: u32 = 90000053;
const BASE_STRENGTH: u32 = 90000044;
const ENH_STRENGTH: u32 = 90000054;
const BASE_MAGIC: u32 = 90000045;
const ENH_MAGIC: u32 = 90000055;
const BASE_CRITICAL: u32 = 90000046;
const ENH_CRITICAL: u32 = 90000056;
const EXCHANGE_WHICH: &str = "Exchange which item?";

/// ECO Ticket Collector (18001578), Uptown (map 10023000): trades ECO Tickets for items, hair letters and house
/// exteriors.
pub const ECO_TICKET_COLLECTOR: EventDef =
    event_def(18001578, "Script.M10023000.S18001578", EventKind::Npc, eco_ticket_collector);

fn eco_ticket_collector(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Hee hee~$R;I'm Econa, the ECO Ticket Collector!$R;$RGot any ECO Tickets?$R;I'll trade you all sorts of goodies for them.$R;")?;
        let have = ctx.count_item(ECO_TICKET)?;
        ctx.say(131, &format!("You currently have$R;{have} ECO Tickets.$R;"))?;
        match ctx
            .select(
                "What would you like to do?",
                "",
                &["Exchange Item", "Hair Introduction Challenge", "Airship House Challenge", "Cancel"],
            )
            .await?
        {
            1 => exchange_pages(ctx).await,
            2 => hair_challenge(ctx).await,
            3 => airship_house_challenge(ctx).await,
            4 => ctx.say(131, "Aww, leaving already?$R;Come back when you've got more tickets!$R;"),
            _ => Ok(()),
        }
    })
}

/// The three-page exchange catalogue; "Next page" and "Previous page" move between the pages.
async fn exchange_pages(ctx: &mut ScriptCtx) -> ScriptResult {
    let mut page = 1;
    loop {
        match page {
            1 => match ctx
                .select(
                    EXCHANGE_WHICH,
                    "",
                    &[
                        "Young Green Introduction Letter (200)",
                        "Young Green Knee High Tights (100)",
                        "Legendary Idol Microphone (10)",
                        "Halloween Dress (EX) (10)",
                        "Halloween Dress (EX) (Light Blue) (10)",
                        "Christmas Wreath (6)",
                        "Next page",
                        "Cancel",
                    ],
                )
                .await?
            {
                1 => return exchange_one(ctx, 10074808, 1, 200),
                2 => return exchange_one(ctx, 50011580, 1, 100),
                3 => return exchange_one(ctx, 60085405, 1, 10),
                4 => return exchange_one(ctx, 60126050, 1, 10),
                5 => return exchange_one(ctx, 60126051, 1, 10),
                6 => return exchange_one(ctx, 31116500, 1, 6),
                7 => page = 2,
                _ => return Ok(()),
            },
            2 => match ctx
                .select(
                    EXCHANGE_WHICH,
                    "",
                    &[
                        "~Enhanced Life Crystal (1 + 10 crystal)",
                        "~Enhanced Strength Crystal (1 + 10 crystal)",
                        "~Enhanced Magic Crystal (1 + 10 crystal)",
                        "~Enhanced Critical Crystal (1 + 10 crystal)",
                        "Previous page",
                        "Next page",
                        "Cancel",
                    ],
                )
                .await?
            {
                1 => return exchange_crystal(ctx, ENH_LIFE, BASE_LIFE),
                2 => return exchange_crystal(ctx, ENH_STRENGTH, BASE_STRENGTH),
                3 => return exchange_crystal(ctx, ENH_MAGIC, BASE_MAGIC),
                4 => return exchange_crystal(ctx, ENH_CRITICAL, BASE_CRITICAL),
                5 => page = 1,
                6 => page = 3,
                _ => return Ok(()),
            },
            _ => match ctx
                .select(
                    EXCHANGE_WHICH,
                    "",
                    &[
                        "~Hair Color (3)",
                        "Fashioned Bran (2)",
                        "Grace Feast Tray (2)",
                        "Old-Fashioned Bran (2)",
                        "Farm Seeds (5 pcs) (1)",
                        "Fishing Bait (1)",
                        "~Slot Drill (Beginner) (10)",
                        "Previous page",
                        "Cancel",
                    ],
                )
                .await?
            {
                1 => return exchange_one(ctx, 20050598, 1, 3),
                2 => return exchange_one(ctx, 31114951, 1, 2),
                3 => return exchange_one(ctx, 50075700, 1, 2),
                4 => return exchange_one(ctx, 31114950, 1, 2),
                5 => return exchange_one(ctx, 10064400, 5, 1),
                6 => return exchange_one(ctx, 10001406, 1, 1),
                7 => return exchange_one(ctx, 16001406, 1, 10),
                8 => page = 2,
                _ => return Ok(()),
            },
        }
    }
}

/// Hair letters: a random one from the ECONA_HAIR treasure group, or Wakamidori's letter.
async fn hair_challenge(ctx: &mut ScriptCtx) -> ScriptResult {
    match ctx
        .select("Which challenge?", "", &["Random Hair Letter (30)", "Wakamidori's Letter (200)", "Cancel"])
        .await?
    {
        1 => {
            if !enough_tickets(ctx, HAIR_COST)? {
                return Ok(());
            }
            ctx.take_item(ECO_TICKET, HAIR_COST)?;
            draw_effect(ctx)?;
            ctx.give_random_treasure("ECONA_HAIR")?;
            ctx.say(131, "Ta-da! A hair introduction letter!$R;Take it to a hair salon to use it.$R;")
        }
        2 => {
            if !ctx.check_inventory(HAIR_WAKAMIDORI, 1)? {
                return inventory_full(ctx);
            }
            if !enough_tickets(ctx, HAIR_SPECIAL_COST)? {
                return Ok(());
            }
            ctx.take_item(ECO_TICKET, HAIR_SPECIAL_COST)?;
            draw_effect(ctx)?;
            ctx.give_item(HAIR_WAKAMIDORI, 1, 0, 0)?;
            ctx.say(131, "Here you go!$R;Wakamidori's Letter of Introduction!$R;")
        }
        _ => Ok(()),
    }
}

/// House exteriors: Acropolis style for anyone, the four army styles only for members of that army.
async fn airship_house_challenge(ctx: &mut ScriptCtx) -> ScriptResult {
    let choice = ctx
        .select(
            "Which house style?",
            "",
            &[
                "Acropolis Style (15)",
                "Far East Style (30)",
                "Moog Style (30)",
                "Iron South Style (30)",
                "Northern Style (30)",
                "Cancel",
            ],
        )
        .await?;
    let (house, cost, army) = match choice {
        1 => (HOUSE_ACROPOLIS, HOUSE_ACROPOLIS_COST, None),
        2 => (HOUSE_FAREAST, HOUSE_ARMY_COST, Some((Knights::JoinedEastArmy, "Eastern"))),
        3 => (HOUSE_MOOG, HOUSE_ARMY_COST, Some((Knights::JoinedWestArmy, "Western"))),
        4 => (HOUSE_IRONSOUTH, HOUSE_ARMY_COST, Some((Knights::JoinedSouthArmy, "Southern"))),
        5 => (HOUSE_NORTHERN, HOUSE_ARMY_COST, Some((Knights::JoinedNorthArmy, "Northern"))),
        _ => return Ok(()),
    };
    if let Some((joined, name)) = army
        && !ctx.pc_mut(|pc| pc.c_mask.test_flag(joined))?
    {
        return ctx.say(131, &format!("Sorry, that house style is only$R;for members of the {name} Army.$R;"));
    }
    buy_house(ctx, house, cost)
}

/// Plain ticket exchange: enough tickets and bag room, then the tickets for the reward.
fn exchange_one(ctx: &mut ScriptCtx, reward: u32, count: u16, cost: u16) -> ScriptResult {
    if ctx.count_item(ECO_TICKET)? < i32::from(cost) {
        return ctx.say(131, &format!("You need {cost} ECO Tickets$R;for that one.$R;"));
    }
    if !ctx.check_inventory(reward, i32::from(count))? {
        return inventory_full(ctx);
    }
    if !ctx.exchange(&[(ECO_TICKET, cost)], &[(reward, count)])? {
        return Ok(());
    }
    ctx.play_sound(4006, false, 100, 50)?;
    ctx.say_npc_t(0, 0, "Exchange complete!$R;", " ")
}

/// Enhanced crystal: one ticket and ten matching base crystals.
fn exchange_crystal(ctx: &mut ScriptCtx, enhanced: u32, base: u32) -> ScriptResult {
    if ctx.count_item(ECO_TICKET)? < i32::from(ENH_CRYSTAL_COST) {
        return ctx.say(131, &format!("You need {ENH_CRYSTAL_COST} ECO Ticket$R;for that.$R;"));
    }
    if ctx.count_item(base)? < i32::from(ENH_BASE_QTY) {
        return ctx.say(131, &format!("You also need {ENH_BASE_QTY}$R;matching base crystals.$R;"));
    }
    if !ctx.check_inventory(enhanced, 1)? {
        return inventory_full(ctx);
    }
    if !ctx.exchange(&[(ECO_TICKET, ENH_CRYSTAL_COST), (base, ENH_BASE_QTY)], &[(enhanced, 1)])? {
        return Ok(());
    }
    ctx.play_sound(4006, false, 100, 50)?;
    ctx.say_npc_t(0, 0, "Exchange complete!$R;", " ")
}

fn buy_house(ctx: &mut ScriptCtx, house: u32, cost: u16) -> ScriptResult {
    if ctx.count_item(ECO_TICKET)? < i32::from(cost) {
        return ctx.say(131, &format!("You need {cost} ECO Tickets$R;for that house style.$R;"));
    }
    if !ctx.check_inventory(house, 1)? {
        return inventory_full(ctx);
    }
    if !ctx.exchange(&[(ECO_TICKET, cost)], &[(house, 1)])? {
        return Ok(());
    }
    ctx.play_sound(4006, false, 100, 50)?;
    ctx.say(131, "Here's your new house exterior!$R;Set it up on your Sky Garden.$R;")
}

fn inventory_full(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.play_sound(2041, false, 100, 50)?;
    ctx.say(131, "Your bag is too full!$R;Make some room first.$R;")
}

/// Whether the PC holds `cost` tickets; says how many are needed when not.
fn enough_tickets(ctx: &mut ScriptCtx, cost: u16) -> Result<bool, ScriptError> {
    if ctx.count_item(ECO_TICKET)? < i32::from(cost) {
        ctx.say(131, &format!("Oh? You don't have enough$R;ECO Tickets for that.$R;$RYou need {cost} of them.$R;"))?;
        return Ok(false);
    }
    Ok(true)
}

fn draw_effect(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.show_effect(8013)
}

// ---- Uptown: East Boards (12001044, 12001045) ---------------------------------------------------------------------

/// East Board 1 (12001044), Uptown (map 10023000): no dialog.
pub const EAST_BOARD_1: EventDef = event_def(12001044, "Script.M10023000.S12001044", EventKind::Npc, silent);

/// East Board 2 (12001045), Uptown (map 10023000): no dialog.
pub const EAST_BOARD_2: EventDef = event_def(12001045, "Script.M10023000.S12001045", EventKind::Npc, silent);

// ---- Uptown: Elena (11000155) -------------------------------------------------------------------------------------

const ELENA: u32 = 11000155;
const TOO_HEAVY: &str = "Looks like you can't carry it, too heavy$R;";

/// Elena (11000155), Uptown (map 10023000): explains possession and marionettes and gives one free marionette.
pub const ELENA_EVENT: EventDef = event_def(ELENA, "Script.M10023000.S11000155", EventKind::Npc, elena);

fn elena(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (level, met) = ctx.pc_mut(|pc| (pc.level(), pc.a_mask.test_flag(Puppetry::FirstTalkWithElena)))?;
        if level < 8 {
            return ctx.say(131, "My name is Elena$R;$RI'm interested in the world of Emil$R;so I came to look around$R;$PIf you get a bit stronger$R;I'll tell you about something good$R;$RDeal!$R;");
        }
        if met {
            ctx.say(131, "Anything I can help with...?$R;")?;
            return elena_chat(ctx).await;
        }

        ctx.npc_change_view(ELENA, 11000139)?;
        ctx.show_effect_on(ELENA, 8015)?;
        ctx.say(131, "Ahhh~!! Hey!!$R;Don't surprise me like that!$R;")?;
        ctx.wait(3000)?;
        ctx.say(131, "......$R;$RWhat are you staring at with those wide eyes?!$R;")?;
        ctx.select(
            "Why are you staring?",
            "",
            &["Heh... well... that...", "You look like a mermaid", "You're so beautiful"],
        )
        .await?;
        ctx.say(131, "Ah! Don't tell me right now I'm...?$R;Have I turned into a Merman?!$R;")?;
        ctx.npc_change_view(ELENA, 11000181)?;
        ctx.show_effect_on(ELENA, 8015)?;
        ctx.wait(2000)?;
        ctx.say(131, "Sorry for startling you$R;$RI accidentally transformed using a 'Marionette'$R;$RLet me share some info as an apology$R;")?;
        ctx.pc_mut(|pc| pc.a_mask.set_flag(Puppetry::FirstTalkWithElena, true))?;
        elena_chat(ctx).await
    })
}

/// Elena's topic menu: possession, marionettes, and how to get them.
fn elena_chat(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx
            .select(
                "What would you like to ask?",
                "",
                &["About Possession", "About Marionettes", "How to obtain Marionettes", "Nothing in particular"],
            )
            .await?
        {
            1 => {
                ctx.say(131, "'Possession' means inhabiting another body$R;Simple, right?$R;$RWhen you possess$R;$Ryour 'Strength' and 'Magic' get a big boost$R;")?;
                ctx.say(131, "How does it work?$R;Open your mouth and breathe in deep~!!$R;$RThen exhale with all your might~!$R;$PWith that, your breath and soul$R;will leave your body$R;$Rand attach to whatever target you wish$R;$RSoul movement is hard$R;so possessing someone nearby works best!$R;")?;
                ctx.say(131, "Confused about what's what?$R;$PLet me put it simply...$R;$PStand next to your target$R;and right-click on them!!$R;Then select Possession!$R;Then choose the possession item!$R;$PClick again to release the possession automatically$R;")?;
                ctx.say(131, "You can possess things like shields or clothes$R;important equipment$R;$ROf course someone else's gear, or$R;your own gear works too$R;$PThere are a few conditions though$R;you have to be compatible$R;$RBut even if possession fails you won't die$R;$PJust try them one by one!$R;")
            }
            2 => {
                ctx.say(131, "Marionettes are mysterious items that let you transform$R;Unlike possessing another body$R;you just need the item to transform$R;$PWhen you use a Marionette...$R;")?;
                ctx.npc_change_view(ELENA, 11000357)?;
                ctx.show_effect_on(ELENA, 8015)?;
                ctx.wait(2000)?;
                ctx.say(113, "You can transform into all sorts of forms$R;$RFun, isn't it?$R;")?;
                ctx.say(133, "Marionettes are not just fun$R;they let you use various powers$R;$PFor example, the 'Merman'!$R;")?;
                ctx.npc_change_view(ELENA, 11000139)?;
                ctx.show_effect_on(ELENA, 8015)?;
                ctx.wait(2000)?;
                ctx.say(137, "Like this, you can breathe underwater!$R;$PThere's also the 'Salamander'!$R;")?;
                ctx.npc_change_view(ELENA, 11000260)?;
                ctx.show_effect_on(ELENA, 8015)?;
                ctx.wait(2000)?;
                ctx.say(364, "With this you can boost your fire power$R;and use the skill 'Flame Whip'$R;")?;
                ctx.say(131, "What kind of skill it is$R;you'll know once you try it yourself$R;$PBut you can only stay transformed for '3 minutes'!$R;$RAnd for a while after reverting$R;you can't transform again, so be careful!$R;")?;
                ctx.npc_change_view(ELENA, 11000181)?;
                ctx.show_effect_on(ELENA, 8015)?;
                ctx.wait(2000)?;
                if !ctx.pc_mut(|pc| pc.a_mask.test_flag(Puppetry::GotPuppet))? {
                    return elena_give_puppet(ctx).await;
                }
                elena_chat(ctx).await
            }
            3 => {
                ctx.say(131, "There are different methods to obtain Marionettes$R;$PEach Marionette has its own method$R;$RI can tell you$R;everything I know about getting them$R;")?;
                elena_how_to_get(ctx).await
            }
            _ => Ok(()),
        }
    })
}

/// How each marionette is obtained; asks again until the PC leaves the menu.
async fn elena_how_to_get(ctx: &mut ScriptCtx) -> ScriptResult {
    loop {
        let text = match ctx
            .select(
                "What would you like to know?",
                "",
                &[
                    "Never mind",
                    "How to get the Salamander Marionette",
                    "How to get the Merman Marionette",
                    "How to get the Mandragora Marionette",
                    "How to get the Circuit-Machina Marionette",
                ],
            )
            .await?
        {
            2 => "Combine 'Poison Lizard Tail', 'Gold Component'$R;and 'Crystal of Vows' to$R;create the 'Salamander Necklace' item$R;$PShow that to the Fire Spirit$R;and you can make a pact with the Salamander$R;$PBut Fire Spirits hate Mermen$R;If you've ever turned a dried fish back$R;into a Merman$R;they won't make a pact with you$R;",
            3 => "Have you heard about 'Dried Fish'?$R;I sometimes see strange dried fish,$R;have you seen any?$R;$RIt's actually a dried-up Merman, all skinny...$R;Maybe they don't know how to eat?$R;$RAnyway, if you restore one from$R;dried fish back to its original form, it'll follow you$R;$RTo restore it, you have to go to$R;the depths of Daliu Cavern,$R;to a place called 'Merman's Hometown'$R;you have to go there$R;$PFor how to get there, ask the 'Merman'$R;on the 5th floor of the Guild Palace$R;$RIf you have a dried fish, he'll tell you$R;",
            4 => "Know the legend of the cursed 'Tree Seed'?$R;$RIf you cultivate that cursed 'Tree Seed'$R;they say it grows into 'Moku Grass'$R;$PBut if you defeat the Moku Grass$R;and break the curse$R;it becomes a Mandragora that'll repay you$R;$PHmm... Mandragoras are a bit fickle though$R;so it's hard to say if they'll really repay you$R;",
            5 => "Circuit-Machinas are a real bother$R;$RGather all the parts that make up$R;a Circuit-Machina and you can assemble one$R;but there are way too many parts...$R;$PSomeone like me who doesn't know machines$R;couldn't possibly assemble one alone$R;$RBut there are all kinds of people in the world$R;some even like that sort of thing$R;...I mean the Antique Shop$R;$PTake the materials to the Antique Shop$R;and the antique dealer will explain it nicely$R;$RI don't get what's so exciting about it$R;you have no idea how loud they get...$R;",
            _ => return Ok(()),
        };
        ctx.say(131, text)?;
    }
}

/// The free marionette: one of four, once per account.
async fn elena_give_puppet(ctx: &mut ScriptCtx) -> ScriptResult {
    loop {
        ctx.say(131, "Ah, since you came all this way,$R;let me give you a Marionette!$R;$RWhich one would you like?$R;")?;
        let (item, text) = match ctx
            .select(
                "What kind of Marionette would you like?",
                "",
                &[
                    "Let me think",
                    "Salamander Marionette",
                    "Merman Marionette",
                    "Mandragora Marionette",
                    "Circuit-Machina Marionette",
                ],
            )
            .await?
        {
            1 => {
                ctx.say(131, "Salamander is a Fire Spirit$R;Merman is a Water Spirit$R;Mandragora is an Earth Spirit$R;Circuit-Machina is a Wind Spirit$R;$PEach has its own strengths$R;so depending on the situation, their power varies$R;$RYour bond with the Marionette$R;doesn't end here$R;$POnce you start adventuring$R;you'll surely find other Marionettes$R;$RYou can pick the right one then$R;")?;
                continue;
            }
            2 => (10013850, "The Salamander, as the Fire Spirit's incarnation$R;is a Marionette stronger than Water but weaker than Wind$R;$RSince Marionettes are items$R;they'll wear out one day$R;$RSo please use it with care!$R;"),
            3 => (10019400, "The Merman, as the Water Spirit's incarnation$R;is a Marionette stronger than Earth but weaker than Fire$R;$RSince Marionettes are items$R;they'll wear out one day$R;$RSo please use it with care!$R;"),
            4 => (10019200, "The Mandragora, as the Earth Spirit's incarnation$R;is a Marionette stronger than Wind but weaker than Water$R;$RSince Marionettes are items$R;they'll wear out one day$R;$RSo please use it with care!$R;"),
            5 => (10030001, "The Circuit-Machina, as the Wind Spirit's incarnation$R;is a Marionette stronger than Fire but weaker than Earth$R;$RSince Marionettes are items$R;they'll wear out one day$R;$RSo please use it with care!$R;"),
            _ => return Ok(()),
        };
        // security: the once-per-account flag is read again after the menu, so the marionette is given only once
        if ctx.pc_mut(|pc| pc.a_mask.test_flag(Puppetry::GotPuppet))? {
            return Ok(());
        }
        if !ctx.check_inventory(item, 1)? {
            return ctx.say(131, TOO_HEAVY);
        }
        // gift: one free marionette per account, guarded by `Puppetry::GotPuppet`
        ctx.give_item(item, 1, 0, 0)?;
        ctx.say(131, text)?;
        ctx.pc_mut(|pc| pc.a_mask.set_flag(Puppetry::GotPuppet, true))?;
        return elena_chat(ctx).await;
    }
}

// ---- Uptown: Emil (11000512), Emil Girl's Supporter (13000074) ----------------------------------------------------

/// Emil (11000512), Uptown (map 10023000): no dialog.
pub const EMIL: EventDef = event_def(11000512, "Script.M10023000.S11000512", EventKind::Npc, silent);

/// Emil Girl's Supporter (13000074), Uptown (map 10023000): no dialog.
pub const EMIL_GIRL_SUPPORTER: EventDef =
    event_def(13000074, "Script.M10023000.S13000074", EventKind::Npc, silent);

// ---- Uptown: Furniture Craftsman (11000794) -----------------------------------------------------------------------

const CRAFTSMAN: &str = "Furniture Craftsman";
const NOT_QUALIFIED: &str = "Sorry, you don't seem to qualify$R;";

/// Furniture Craftsman (11000794), Uptown (map 10023000): furniture shops and the house renovation styles.
pub const FURNITURE_CRAFTSMAN: EventDef =
    event_def(11000794, "Script.M10023000.S11000794", EventKind::Npc, furniture_craftsman);

fn furniture_craftsman(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "Want to buy furniture materials or Morgan Charcoal?$R;", CRAFTSMAN)?;
        match ctx
            .select(
                "What would you like to do?",
                "",
                &[
                    "Buy materials",
                    "Buy furniture",
                    "Buy placement blocks",
                    "Buy Morgan Charcoal",
                    "Renovate house",
                    "Nothing",
                ],
            )
            .await?
        {
            1 => ctx.open_shop_buy(1000).await,
            2 => ctx.open_shop_buy(243).await,
            3 => ctx.open_shop_buy(244).await,
            4 => ctx.open_shop_buy(220).await,
            5 => renovate(ctx).await,
            _ => Ok(()),
        }
    })
}

/// The Small House that every city style is built from.
const SMALL_HOUSE: u32 = 30001200;
const RENOVATE_COST: u16 = 30;

/// The renovation styles: 30 ECO Coupons and a Small House become the chosen city house. The Acropolis style is
/// open to everyone; each other style needs membership of its Knight Army.
async fn renovate(ctx: &mut ScriptCtx) -> ScriptResult {
    let (text, option, house, army) = match ctx
        .select(
            "What style would you like?",
            "",
            &["Acropolis Style", "Faist Style", "Morgan Style", "Iansaus Style", "Norson Style", "Nothing"],
        )
        .await?
    {
        1 => (
            "Acropolis style, as the name suggests,$R;represents the new urban architectural style$R;of \"Acropolis\"!$R;$PThis style receives sponsorship from$R;the \"Acropolis Council\".$R;$RSo it's simpler than other styles.$R;$PRequired items are$R;$R30 \"ECO Coupons\" and 1 \"Small House\".$R;$PJust participate in the \"Cleanup Plan\"$R;specially run by the \"Acropolis Council\",$R;and you'll get \"ECO Coupons\"!$R;$PHow about it?$R;Want to renovate to this style?$R;",
            "Renovate to Acropolis style",
            30000000,
            None,
        ),
        2 => (
            "Faist style, as the name suggests,$R;represents the nomadic architectural style$R;of the \"Faist Region\"!$R;$PFaist holds the renovation rights for this style.$R;$RSo only members of$R;the \"Mixed Knights East Army\" can renovate.$R;$PIf you get renovation permission,$R;the East Army will provide funds, making renovation easier.$R;$PRequired items are$R;$R30 \"ECO Coupons\" and 1 \"Small House\".$R;$PJust participate in the \"Cleanup Plan\"$R;specially run by the \"Acropolis Council\",$R;and you'll get \"ECO Coupons\"!$R;$PHow about it?$R;Want to renovate to this style?$R;",
            "Renovate to Faist style",
            30000100,
            Some(Faction::East),
        ),
        3 => (
            "Morgan style, as the name suggests,$R;is the practical wooden architectural style$R;representing the \"Morgan Region\"!$R;$PMorgan holds the renovation rights for this style.$R;$RSo only members of$R;the \"Mixed Knights West Army\" can renovate.$R;$PIf you get renovation permission,$R;the West Army will provide funds, making renovation easier.$R;$PRequired items are$R;$R30 \"ECO Coupons\" and 1 \"Small House\".$R;$PJust participate in the \"Cleanup Plan\"$R;specially run by the \"Acropolis Council\",$R;and you'll get \"ECO Coupons\"!$R;$PHow about it?$R;Want to renovate to this style?$R;",
            "Renovate to Morgan style",
            30000200,
            Some(Faction::West),
        ),
        4 => (
            "Iansaus style, as the name suggests,$R;is the sturdy iron-built architectural style$R;representing the \"Iansaus Region\"!$R;$PIansaus holds the renovation rights for this style.$R;$RSo only members of$R;the \"Mixed Knights South Army\" can renovate.$R;$PIf you get renovation permission,$R;the South Army will provide funds, making renovation easier.$R;$PRequired items are$R;$R30 \"ECO Coupons\" and 1 \"Small House\".$R;$PJust participate in the \"Cleanup Plan\"$R;specially run by the \"Acropolis Council\",$R;and you'll get \"ECO Coupons\"!$R;$PHow about it?$R;Want to renovate to this style?$R;",
            "Renovate to Iansaus style",
            30000300,
            Some(Faction::South),
        ),
        5 => (
            "Norson style, as the name suggests,$R;is the elegant architectural style$R;representing the \"Norson Region\"!$R;$PNorson holds the renovation rights for this style.$R;$RSo only members of$R;the \"Mixed Knights North Army\" can renovate.$R;$PIf you get renovation permission,$R;the North Army will provide funds, making renovation easier.$R;$PRequired items are$R;$R30 \"ECO Coupons\" and 1 \"Small House\".$R;$PJust participate in the \"Cleanup Plan\"$R;specially run by the \"Acropolis Council\",$R;and you'll get \"ECO Coupons\"!$R;$PHow about it?$R;Want to renovate to this style?$R;",
            "Renovate to Norson style",
            30000400,
            Some(Faction::North),
        ),
        _ => return Ok(()),
    };
    ctx.say_t(131, text, CRAFTSMAN)?;
    if ctx.select("What would you like?", "", &["Think it over", option]).await? != 2 {
        return Ok(());
    }
    // faction and items are read after the last select, so leaving the army or dropping an item meanwhile counts
    let mine = ctx.pc_mut(|pc| faction_of(pc))?;
    if army.is_some_and(|a| a != mine) {
        return ctx.say_t(131, NOT_QUALIFIED, CRAFTSMAN);
    }
    // security: coupons and the Small House are taken and the house given in one step, or nothing changes
    if !ctx.exchange(&[(ECO_TICKET, RENOVATE_COST), (SMALL_HOUSE, 1)], &[(house, 1)])? {
        return ctx.say_t(131, "You'll need 30 \"ECO Coupons\"$R;and 1 \"Small House\" for that.$R;$PAlso make sure$R;you have room in your bag!$R;", CRAFTSMAN);
    }
    ctx.play_sound(4006, false, 100, 50)?;
    ctx.say_t(131, "All done!$R;$RTake good care of your new house!$R;", CRAFTSMAN)
}

// ---- Uptown: Grandpa's family and friend (11000081, 11000085, 11000083) -------------------------------------------

/// Grandpa's Child (11000081), Uptown (map 10023000): hands over Grandpa's Wallet during the merchant quest.
/// Destination of the DEM tutorial 2 lost-item quest.
pub const GRANDPAS_CHILD: EventDef = EventDef {
    texts: QuestTexts {
        transport_dest: lumeris_scripts_quests::dem_tutorial_2::CHILD_TAKES,
        ..QuestTexts::DEFAULT
    },
    ..event_def(11000081, "Script.M10023000.S11000081", EventKind::Npc, grandpas_child)
};

fn grandpas_child(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        const TITLE: &str = "Grandpa's Child";
        const WALLET: u32 = 80002600;
        let on_quest = ctx.pc_mut(|pc| {
            pc.c_mask.test_flag(JobBasic_12::DeliveredGuildMasterLetter)
                && !pc.c_mask.test_flag(JobBasic_12::GaveOldManWallet)
        })?;
        if on_quest {
            if ctx.count_item(WALLET)? == 0 {
                ctx.say_t(181, "Looking for Grandpa's wallet?$R;$RIs this it?$R;", TITLE)?;
                ctx.play_sound(2030, false, 100, 50)?;
                // gift: a quest item, given only while the merchant quest needs it and the PC holds none
                ctx.give_item(WALLET, 1, 0, 0)?;
                return ctx.say_npc_t(0, 0, "Got \"Grandpa's Wallet\"!$R;", " ");
            }
            return ctx.say_t(181, "Grandpa's looking for you!$R", TITLE);
        }
        ctx.say_t(131, "When you're tired, drinking a potion is best.$R;$RIt doesn't take as long as eating food,$R;really convenient.$R;", TITLE)
    })
}

/// Grandpa's Daughter-in-Law (11000085), Uptown (map 10023000): hands over Grandpa's Pants during the merchant quest.
pub const GRANDPAS_DAUGHTER_IN_LAW: EventDef =
    event_def(11000085, "Script.M10023000.S11000085", EventKind::Npc, grandpas_daughter_in_law);

fn grandpas_daughter_in_law(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        const TITLE: &str = "Grandpa's Daughter-in-law";
        const PANTS: u32 = 80010100;
        let on_quest = ctx.pc_mut(|pc| {
            pc.c_mask.test_flag(JobBasic_12::GaveOldManGlasses) && !pc.c_mask.test_flag(JobBasic_12::GaveOldManPants)
        })?;
        if on_quest {
            if ctx.count_item(PANTS)? == 0 {
                ctx.say_t(181, "Oh... did you need something?$R;$RAh? Grandpa's pants?$R;I've washed them clean already, please tell him.$R;", TITLE)?;
                ctx.play_sound(2030, false, 100, 50)?;
                // gift: a quest item, given only while the merchant quest needs it and the PC holds none
                ctx.give_item(PANTS, 1, 0, 0)?;
                return ctx.say_npc_t(0, 0, "Got \"Grandpa's Pants\"!$R;", " ");
            }
            return ctx.say_t(181, "Oh... haven't you gone to find Grandpa yet?$R;", TITLE);
        }
        ctx.say_t(131, "Lovely weather!$R;", TITLE)
    })
}

/// Grandpa's Friend (11000083), Uptown (map 10023000): hands over Grandpa's Magic Staff during the merchant quest.
pub const GRANDPAS_FRIEND: EventDef =
    event_def(11000083, "Script.M10023000.S11000083", EventKind::Npc, grandpas_friend);

fn grandpas_friend(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        const TITLE: &str = "Grandpa's Friend";
        const STAFF: u32 = 80040900;
        let on_quest = ctx.pc_mut(|pc| {
            pc.c_mask.test_flag(JobBasic_12::GaveOldManHandkerchief) && !pc.c_mask.test_flag(JobBasic_12::GaveOldManWand)
        })?;
        if on_quest {
            if ctx.count_item(STAFF)? == 0 {
                ctx.say_t(181, "Looking for the old man's staff?$R;$RIf it's his staff, here it is!$R;Please pass it on to him.$R;", TITLE)?;
                ctx.play_sound(2030, false, 100, 50)?;
                // gift: a quest item, given only while the merchant quest needs it and the PC holds none
                ctx.give_item(STAFF, 1, 0, 0)?;
                return ctx.say_npc_t(0, 0, "Got \"Grandpa's Magic Staff\"!$R;", " ");
            }
            return ctx.say_t(131, "Need something?$R;", TITLE);
        }
        ctx.say_t(181, "Mm...$R;$PAhem!$R;$P...$R;$P(itchy itchy...)$R;$P(itchy)$R;$PAhem...$R;Mm...$R;$PAhem...$R;$PAhem!$R;$P...$R;$P(it won't come out...)$R;$P(ah, annoying!)$R;$P(can't I get something out smoothly?)$R;$P(itchy itchy...)$R;$P...$R;$P(it won't come out?)$R;$PAhem... ACHOO!$R;$P...$R;$PAh! That feels good!$R;", TITLE)
    })
}

// ---- Uptown: Guide Robot (11000339) -------------------------------------------------------------------

const YAMABUKI: &str = "\"Cat Spirit (Yamabuki)\"";
const MOMO: &str = "\"Cat Spirit (Momo)\"";
/// The Cat Spirit pet that carries the Neko_04 conversation.
const CAT_SPIRIT: u32 = 10017900;

/// Guide Robot (11000339), Uptown (map 10023000): the cat-spirit theft clues, then arrows to the Uptown sights.
pub const GUIDE_ROBOT: EventDef = event_def(11000339, "Script.M10023000.S11000339", EventKind::Npc, guide_robot);

fn guide_robot(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (on_quest, told_child, child_not_seen, cat) = ctx.pc_mut(|pc| {
            let (a, c) = (&pc.a_mask, &pc.c_mask);
            (
                a.test_flag(Neko_04::QuestStarted)
                    && !a.test_flag(Neko_04::QuestDone)
                    && c.test_flag(Neko_04::ToldToFindRobot),
                c.test_flag(Neko_04::ToldCulpritIsChild),
                c.test_flag(Neko_04::ToldChildNotSeen),
                pc.inventory.equipment(EquipSlot::Pet).is_some_and(|i| i.id == CAT_SPIRIT),
            )
        })?;
        if on_quest && told_child && !child_not_seen && cat {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_04::ToldChildNotSeen, true))?;
            ctx.say(131, "A child?$R;$R...No! Haven't seen one!$R;$PIn my memory, among the people coming in and out of the Guild Palace,$Rthere were no children!$R;")?;
            ctx.say_npc_t(0, 131, "...So is that child$Rstill in this building?$R;$RIt has to be somewhere here!$R;", YAMABUKI)?;
            ctx.say_npc_t(0, 131, "Looks like it!$R;$RThis building... the Guild... Eh! What was it again?$R;Besides Master's workshop there are lots of rooms!$R;$RIs someone hiding that bad kid?$R;$RAlright!$RWhatever the case!$RLet's search every room carefully!$R;", MOMO)?;
            ctx.say_npc_t(0, 131, "Momo! What are you so happy about?$RMaster is upset because the deposited items got stolen,$Rdon't you remember?!$R;$RGet serious!$R;", YAMABUKI)?;
            ctx.say_npc_t(0, 131, "Ah! Sorry!$R;$RThis seems so fun... that...$R;", MOMO)?;
            ctx.say_npc_t(0, 131, "Fun??$R;", YAMABUKI)?;
            ctx.say_npc_t(0, 131, "Yeah~$RAren't we adventuring with Master?!$R;$RI've always felt happy^^I'm so glad$R;", MOMO)?;
            ctx.say_npc_t(0, 131, "Is that so?$R;", YAMABUKI)?;
            return ctx.say_npc_t(0, 131, "Hm...?$RGreen, what's wrong...?$R;", MOMO);
        }
        if on_quest && !told_child && cat {
            ctx.say(131, "Hm?$RHave I seen anyone suspicious?$R;$PNo... no suspicious people!$R;$PI guide everyone around,$R;so I'm always coming and going from here$Rand I store the photos I take in my memory.$R;$PAt least over the past two days, yesterday and today,$RI haven't seen any suspicious person$R;$RFor sure!!$R;")?;
            ctx.say_npc_t(0, 131, "Um...$RShouldn't we tell Master?$R;$RI mean about the culprit$R;", YAMABUKI)?;
            ctx.say_npc_t(0, 131, "Well even so,$Rthe things we say...$RMaster doesn't understand them$R;", MOMO)?;
            ctx.say_npc_t(0, 131, "Well, it's because Momo's love for Master$Risn't enough yet$R;", YAMABUKI)?;
            return ctx.say_npc_t(0, 131, "Is that so... no, no!$R;$RImpossible$R;", MOMO);
        }

        ctx.navigate_cancel()?;
        ctx.say(131, "This is the \"Guild Palace\"$R;$RHere, you can change to various$R;classes and accept quests$R;")?;
        ctx.say_npc(11000338, 131, "Want me to take you somewhere else?$R;")?;
        let (text, x, y) = match ctx
            .select(
                "Where would you like to go?",
                "",
                &["White Temple", "Black Temple", "Tailor Auntie's House", "Gem Shop", "Cancel"],
            )
            .await?
        {
            1 => ("Follow the arrow$R;it will take you to the \"White Temple\"$R;", 160, 130),
            2 => ("Follow the arrow$R;it will take you to the \"Black Temple\"$R;", 95, 130),
            3 => ("Follow the arrow$R;it will take you to \"Tailor Auntie's House\"$R;", 89, 97),
            4 => ("Follow the arrow$R;it will take you to the \"Gem Shop\"$R;", 150, 97),
            5 => return ctx.say(131, "Such a shame$R;"),
            _ => return Ok(()),
        };
        ctx.say(131, text)?;
        ctx.navigate(x, y)
    })
}

pub static EVENTS: &[EventDef] = &[
    ECO_TICKET_COLLECTOR,
    EAST_BOARD_1,
    EAST_BOARD_2,
    ELENA_EVENT,
    EMIL,
    EMIL_GIRL_SUPPORTER,
    FURNITURE_CRAFTSMAN,
    GRANDPAS_CHILD,
    GRANDPAS_DAUGHTER_IN_LAW,
    GRANDPAS_FRIEND,
    GUIDE_ROBOT,
];
