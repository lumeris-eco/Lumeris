//! Morgan City NPCs: mining supervisor's office, dark weapon shop, Diamant private smeltery, Merchant Guild
//! headquarters, miner's room, government building, junk shop, tavern and the airport food shop.

use futures::future::BoxFuture;
use lumeris_db::global::PcJob;
use lumeris_db::item::WarehousePlace;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, QuestTexts, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::{MorgFlags, Sinker, TravelFGarden};

// ---- Mining Supervisor's Office ---------------------------------------------------------------------------------

/// Craftsman's Mistress (11000823), Mining Supervisor's Office (map 30098000): busy-housewife dialog.
pub const CRAFTSMANS_MISTRESS: EventDef =
    event_def(11000823, "Script.M30098000.S11000823", EventKind::Npc, craftsmans_mistress);

fn craftsmans_mistress(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "What is it?$R;The men have all gone to work...$R;If it's nothing important, please leave$R;$RCleaning, doing laundry... cooking...$R;I'm busy, you know$R;")
    })
}

// ---- Dark Weapon Shop -------------------------------------------------------------------------------------------

/// Gun Shop (11000846), Dark Weapon Shop (map 30002002): shop 169.
pub const GUN_SHOP: EventDef = event_def(11000846, "Script.M30002002.S11000846", EventKind::Npc, gun_shop);

fn gun_shop(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx.select("Welcome...", "", &["Buy", "Sell", "Nothing"]).await? {
            1 => ctx.open_shop_buy(169).await,
            2 => ctx.open_shop_sell(169).await,
            _ => Ok(()),
        }
    })
}

// ---- Diamant Private Smeltery -----------------------------------------------------------------------------------

const REFINERY_DEPUTY_ID: u32 = 11000858;

/// Dark Merchant (11000864), Diamant Private Smeltery (map 30099001): dialog with the refinery deputy.
pub const DARK_MERCHANT: EventDef = event_def(11000864, "Script.M30099001.S11000864", EventKind::Npc, dark_merchant);

fn dark_merchant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Well then, I'm counting on you$R;")?;
        ctx.say_npc(REFINERY_DEPUTY_ID, 131, "Understood... thanks for your hard work$R;")
    })
}

/// Employee (11000866), Diamant Private Smeltery (map 30099001): dialog.
pub const EMPLOYEE: EventDef = event_def(11000866, "Script.M30099001.S11000866", EventKind::Npc, employee);

fn employee(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "That silver-haired assassin...$R;The new guy...$RDon't know why, but I always suspect them$R;")
    })
}

/// Lucky Mel (11000862), Diamant Private Smeltery (map 30099001): silent dialog.
pub const LUCKY_MEL: EventDef = event_def(11000862, "Script.M30099001.S11000862", EventKind::Npc, lucky_mel);

fn lucky_mel(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(255, "......$R;") })
}

/// Newly Rich Man (11000865), Diamant Private Smeltery (map 30099001): dialog.
pub const NEWLY_RICH_MAN: EventDef =
    event_def(11000865, "Script.M30099001.S11000865", EventKind::Npc, newly_rich_man);

fn newly_rich_man(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "Hahaha!$R;Got Morgo Charcoal at a cheap price$R;") })
}

/// Refinery Deputy (11000858), Diamant Private Smeltery (map 30099001): dialog.
pub const REFINERY_DEPUTY: EventDef =
    event_def(REFINERY_DEPUTY_ID, "Script.M30099001.S11000858", EventKind::Npc, refinery_deputy);

fn refinery_deputy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "This is Mr. Diamante's$R;private smelter$R;$RIf you're not authorized personnel, please leave$R;")
    })
}

// ---- Merchant Guild Main Headquarters ---------------------------------------------------------------------------

/// Celebrity Shop (11000851), Merchant Guild Main Headquarters (map 30097000): shop 180 for PCs carrying at least
/// level x 1000 gold.
pub const CELEBRITY_SHOP_A: EventDef =
    event_def(11000851, "Script.M30097000.S11000851", EventKind::Npc, celebrity_shop_a);

fn celebrity_shop_a(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let poor = ctx.pc_mut(|pc| pc.gold() < i64::from(pc.level()) * 1000)?;
        if poor {
            return ctx.say(131, "Customer?$R;$ROur shop only sells brand-name items$R;$RThat amount of money is not enough,$R you're underestimating our shop$R;");
        }
        match ctx.select("Welcome", "", &["Buy items", "Sell items", "Do Nothing"]).await? {
            1 => {
                ctx.open_shop_buy(180).await?;
                ctx.say(131, "Oh! Customer!$R;Done looking already?$R;$RThese items$R;would suit you well!!$R;")?;
                match ctx.select("What to do?", "", &["Alright", "What items?"]).await? {
                    1 => ctx.say(131, "Thank you$R;Come again$R;"),
                    2 => ctx.open_shop_buy(180).await,
                    _ => Ok(()),
                }
            }
            2 => {
                ctx.open_shop_sell(180).await?;
                ctx.say(131, "Thank you$R;Come again$R;")
            }
            _ => Ok(()),
        }
    })
}

/// Celebrity Shop (11000852), Merchant Guild Main Headquarters (map 30097000): shop 179 for PCs carrying at least
/// level x 1000 gold.
pub const CELEBRITY_SHOP_B: EventDef =
    event_def(11000852, "Script.M30097000.S11000852", EventKind::Npc, celebrity_shop_b);

fn celebrity_shop_b(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let poor = ctx.pc_mut(|pc| pc.gold() < i64::from(pc.level()) * 1000)?;
        if poor {
            return ctx.say(131, "Oh dear... need to borrow money?$R;$PHuh? Not really?$R;$RAh... I'm sorry$R;Your wallet looks a bit light, so$R;I'm sorry, I made a mistake...$R;");
        }
        match ctx.select("Welcome", "", &["Buy items", "Sell items", "Do Nothing"]).await? {
            1 => {
                ctx.open_shop_buy(179).await?;
                ctx.say(131, "Oh! Customer!$R;Done looking already?$R;$RThese items would suit you well$R;")?;
                match ctx.select("What to do?", "", &["Alright", "What items?"]).await? {
                    1 => ctx.say(131, "Thank you$R;Please come again$R;"),
                    2 => ctx.open_shop_buy(179).await,
                    _ => Ok(()),
                }
            }
            2 => {
                ctx.open_shop_sell(179).await?;
                ctx.say(131, "Thank you$R;Please come again$R;")
            }
            _ => Ok(()),
        }
    })
}

/// Rosen (11000816), Merchant Guild Main Headquarters (map 30097000): dialog.
pub const ROSEN: EventDef = event_def(11000816, "Script.M30097000.S11000816", EventKind::Npc, rosen);

fn rosen(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "My father is the richest in Morgo$R;") })
}

const PRESIDENT_LETTER: u32 = 10043083;
const ALLOY_FRAGMENT: u32 = 10019302;
const UNKNOWN_ALLOY: u32 = 10011202;
const AMETHYST: u32 = 10011900;

/// Tycoon Diamond (11000815), Merchant Guild Main Headquarters (map 30097000): Sinker delivery (alloy and amethyst
/// for the president's letter), Tower of Light garden ticket, bank and the Morg warehouse.
pub const TYCOON_DIAMOND: EventDef =
    event_def(11000815, "Script.M30097000.S11000815", EventKind::Npc, tycoon_diamond);

fn tycoon_diamond(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.a_mask.test_flag(Sinker::AwaitingPresidentLetter))? {
            return president_letter(ctx);
        }
        ctx.say(131, "Hello! Customer!$R;Welcome to the Merchant Guild Headquarters$R;$RWhat brings you here today?$R;")?;
        if ctx.count_item(UNKNOWN_ALLOY)? >= 1 && ctx.count_item(AMETHYST)? >= 1 {
            ctx.say(131, "The items to deliver?$R;Ah... thank you so much$R;")?;
            ctx.play_sound(2040, false, 100, 50)?;
            ctx.say(131, "Gave him 'Unknown Alloy'$R;Gave him 'Amethyst'$R;")?;
            ctx.take_item(UNKNOWN_ALLOY, 1)?;
            ctx.take_item(AMETHYST, 1)?;
            ctx.say(131, "Hmm... something sent by the steel factory owner?$R;You're asking if it's expensive?$R;It can't be that expensive...$R;$RThis kind of thing is also called expensive,$R;the steel factory owner is really something$R;$PBut this won't do,$R;this is an unsellable counterfeit$R;$RWe'll have to commission the steel factory owner again$R;$PReceived 'Amethyst'$R;$RAh...$R;If possible, can you deliver this letter to the boss?$R;$PCan't really call it a reward,$R but I'll give you some alloy.$R;")?;
            return president_letter(ctx);
        }
        let opts = [
            "Buy Flying Garden ticket to Tower of Light",
            "Deposit money at the bank",
            "Withdraw money from the bank",
            "Use warehouse (20 gold fee)",
            "Do Nothing",
        ];
        match ctx.select("What can I do for you today?", "", &opts).await? {
            1 => garden_ticket(ctx).await,
            2 => ctx.bank(true).await,
            3 => ctx.bank(false).await,
            4 => {
                let paid = ctx.pc_mut(|pc| {
                    if pc.gold() < 20 {
                        return false;
                    }
                    pc.set_gold(pc.gold() - 20);
                    true
                })?;
                if paid {
                    ctx.open_ware_house(WarehousePlace::Morg).await
                } else {
                    ctx.say_t(131, "Insufficient funds!$R;", "Guild Merchant")
                }
            }
            _ => Ok(()),
        }
    })
}

/// Gives the president's letter and the alloy fragment, or keeps the pending flag when the bag is full.
fn president_letter(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.check_inventory(PRESIDENT_LETTER, 1)? && ctx.check_inventory(ALLOY_FRAGMENT, 1)? {
        // gift: paid by the alloy and amethyst delivery; the pending flag is cleared in the same step
        ctx.give_item(PRESIDENT_LETTER, 1, 0, 0)?;
        // gift: same reward as above
        ctx.give_item(ALLOY_FRAGMENT, 1, 0, 0)?;
        ctx.pc_mut(|pc| pc.a_mask.set_flag(Sinker::AwaitingPresidentLetter, false))?;
        ctx.play_sound(2040, false, 100, 50)?;
        ctx.say(131, "Got 'Letter to the President'$R;Got 'Unknown Alloy Fragment'$R;")?;
        return ctx.say(131, "Please take care of it$R;");
    }
    ctx.say(131, "Oh? Your bag is too full, I can't give it to you$R;")?;
    ctx.pc_mut(|pc| pc.a_mask.set_flag(Sinker::AwaitingPresidentLetter, true))
}

/// The Tower of Light garden ticket: level x 100 gold (shown next to the level x 200 list price).
async fn garden_ticket(ctx: &mut ScriptCtx) -> ScriptResult {
    let (bought, level) = ctx.pc_mut(|pc| (pc.c_mask.test_flag(TravelFGarden::BoughtTicket), i64::from(pc.level())))?;
    if bought {
        ctx.say(131, "Oh? Customer already...?$R;$RAh! It's nothing!$R;No problem at all$R;")?;
    }
    let (a, b) = (level * 200, level * 100);
    ctx.say(131, &format!("Understood$R;It's the Flying Garden ticket to Tower of Light, right?$R;$RLet me see...$R;Let me measure your height and weight...$R;{a} gold$R;$PBut today is special!$R;$RDid you know?$R;$PJust for you, our customer$R;we're offering a special service!$R;{b} gold$R;we're offering it to you!$R;$RNow is the best chance!$R;"))?;
    if ctx.select("Will you buy the Flying Garden ticket?", "", &["Buy", "Don't Buy"]).await? != 1 {
        return Ok(());
    }
    let paid = ctx.pc_mut(|pc| {
        if b > pc.gold() {
            return false;
        }
        pc.set_gold(pc.gold() - b);
        true
    })?;
    if !paid {
        return ctx.say(255, "Swish...$R;");
    }
    ctx.say(131, &format!("That's right$R;{b} gold$R;$POur guild is trying to save$R;so we're using a substitute stamp$R;$RShow the stamped hand to the person in charge$R;"))?;
    ctx.show_effect(8013)?;
    ctx.play_sound(3277, false, 100, 50)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(TravelFGarden::BoughtTicket, true))
}

/// Usher (11000828), Merchant Guild Main Headquarters (map 30097000): greeting, extra line once the hair tonic or
/// a skill point reward was handled.
pub const USHER_A: EventDef = event_def(11000828, "Script.M30097000.S11000828", EventKind::Npc, usher_a);

fn usher_a(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(159, "Welcome~$R;")?;
        let done = ctx.pc_mut(|pc| {
            pc.c_mask.test_flag(MorgFlags::AcceptedBasicJob)
                || pc.c_mask.test_flag(MorgFlags::AcceptedExpertJob)
                || pc.c_mask.test_flag(MorgFlags::AcceptedTechJob)
                || pc.c_mask.test_flag(MorgFlags::HairTonicGiven)
        })?;
        if done {
            ctx.say(131, "$RDoes brother think changing hairstyle$R;will let him beat me?$R;")?;
        }
        Ok(())
    })
}

const USHER_B_ID: u32 = 11000829;
const CONDITIONER: u32 = 10000608;

const FIRST_JOBS: [PcJob; 13] = [
    PcJob::NOVICE,
    PcJob::SWORDMAN,
    PcJob::FENCER,
    PcJob::SCOUT,
    PcJob::ARCHER,
    PcJob::WIZARD,
    PcJob::SHAMAN,
    PcJob::VATES,
    PcJob::WARLOCK,
    PcJob::TATARABE,
    PcJob::FARMASIST,
    PcJob::RANGER,
    PcJob::MERCHANT,
];

/// Usher (11000829), Merchant Guild Main Headquarters (map 30097000): takes a conditioner and gives one skill point
/// (base, 2X or 2T pool) once.
pub const USHER_B: EventDef = event_def(USHER_B_ID, "Script.M30097000.S11000829", EventKind::Npc, usher_b);

fn accepted_any(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| {
        pc.c_mask.test_flag(MorgFlags::AcceptedBasicJob)
            || pc.c_mask.test_flag(MorgFlags::AcceptedExpertJob)
            || pc.c_mask.test_flag(MorgFlags::AcceptedTechJob)
    })
}

fn usher_b(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(159, "Welcome$R;")?;
        if accepted_any(ctx)? {
            return Ok(());
        }
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(MorgFlags::HairTonicGiven))? {
            return skill_point_reward(ctx).await;
        }
        ctx.say(112, "Oh...$R;")?;
        if ctx.select("What's the matter?", "", &["Ask what happened", "Do Nothing"]).await? != 1 {
            return Ok(());
        }
        ctx.say(131, "You want to hear about my problem?$R;You're such a kind person...$R;$PIt's not a big deal...$R;$RActually I got a haircut this morning$R;$PLook! It's been cut too short$R;Look at this, way too short!$R;$RWhat should I do... really$R;Looking like this, I'll definitely lose to my brother$R in this month's fan vote$R;$PIf I had long hair 'Conditioner',$R I could change my hairstyle...$R;")?;
        if ctx.count_item(CONDITIONER)? <= 0 {
            return Ok(());
        }
        if ctx.select("What to do?", "", &["Do Nothing", "Give him conditioner"]).await? != 2 {
            return Ok(());
        }
        // security: the hair tonic is given once; a second dialog opened meanwhile cannot hand over another one
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(MorgFlags::HairTonicGiven))? {
            return Ok(());
        }
        ctx.take_item(CONDITIONER, 1)?;
        ctx.pc_mut(|pc| pc.c_mask.set_flag(MorgFlags::HairTonicGiven, true))?;
        ctx.say(131, "Really, this is for me?$R;You're so kind$R;$RI'll use it right now$R;")?;
        ctx.wait(1000)?;
        ctx.show_effect_on(USHER_B_ID, 4112)?;
        ctx.wait(1000)?;
        ctx.say(131, "Oh, not bad$R;Grew quite well, didn't it? I'm very satisfied!$R;")?;
        skill_point_reward(ctx).await
    })
}

/// The skill point reward for the hair tonic: second-job PCs pick the pool, first-job PCs get a base point.
async fn skill_point_reward(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say(131, "Thanks! As a token of my gratitude$R;I'll give you skill points as a gift!$R;")?;
    let second_job = ctx.pc_mut(|pc| !FIRST_JOBS.contains(&pc.job))?;
    let pick = if second_job {
        ctx.select("Which skill points do you want?", "", &["Think about it", "Basic Job", "Advanced Job", "Reserved Job"])
            .await?
    } else {
        match ctx.select("Accept skill points?", "", &["Think about it", "Accept!"]).await? {
            2 => 2,
            _ => 1,
        }
    };
    let (flag, pool, text) = match pick {
        2 => (MorgFlags::AcceptedBasicJob, 0, "Basic job$R;skill points increased by 1$R;"),
        3 => (MorgFlags::AcceptedExpertJob, 1, "Advanced job$R;skill points increased by 1$R;"),
        4 => (MorgFlags::AcceptedTechJob, 2, "Reserved job$R;skill points increased by 1$R;"),
        _ => return Ok(()),
    };
    // security: the skill point is given once; the flags are read again after the menu
    if accepted_any(ctx)? {
        return Ok(());
    }
    ctx.pc_mut(|pc| pc.c_mask.set_flag(flag, true))?;
    ctx.wait(1000)?;
    ctx.play_sound(3087, false, 100, 50)?;
    ctx.show_effect(4131)?;
    ctx.wait(1000)?;
    ctx.skill_point_bonus(pool, 1)?;
    ctx.say(131, text)
}

// ---- Miner's Room -----------------------------------------------------------------------------------------------

/// Pot (12001119), Miner's Room (map 30092000): an empty pot.
pub const POT: EventDef = event_def(12001119, "Script.M30092000.S12001119", EventKind::Npc, pot);

fn pot(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.select("Look inside?", "", &["Look", "Don't Look"]).await? == 1 {
            ctx.say(255, "There's nothing inside$R;")?;
        }
        Ok(())
    })
}

// ---- Morg Government Building -----------------------------------------------------------------------------------

const DEPUTY_B_ID: u32 = 11000854;

/// Deputy (11000853), Morg Government Building (map 30095000): greeting and a menu without effect.
pub const DEPUTY_A: EventDef = event_def(11000853, "Script.M30095000.S11000853", EventKind::Npc, deputy_a);

fn deputy_a(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Welcome to the Morgo Government Building$R;")?;
        ctx.select("What can I do for you?", "", &["Cleaning Plan", "Nothing"]).await?;
        Ok(())
    })
}

/// Deputy (11000854), Morg Government Building (map 30095000): dialog.
pub const DEPUTY_B: EventDef = event_def(DEPUTY_B_ID, "Script.M30095000.S11000854", EventKind::Npc, deputy_b);

fn deputy_b(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "I'm a bit busy right now$R;") })
}

/// Reporter Zhiqi (11000855), Morg Government Building (map 30095000): dialog with the deputy.
pub const REPORTER_ZHIQI: EventDef =
    event_def(11000855, "Script.M30095000.S11000855", EventKind::Npc, reporter_zhiqi);

fn reporter_zhiqi(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Want to invite other councilors$R;to be interviewed...$R;")?;
        ctx.say_npc(DEPUTY_B_ID, 131, "Interview about what?$R;")?;
        ctx.say(131, "I want to closely connect with Diamante... oh... no$R;$RHaha... actually I want to ask$R;about the Morgo Charcoal export volume$R;")?;
        ctx.say_npc(DEPUTY_B_ID, 131, "The other councilors are very busy people$R;$RYou can't meet them without an appointment$R;")?;
        ctx.say(131, "Make an appointment in advance?$R;How do I do that?$R;")?;
        ctx.say_npc(DEPUTY_B_ID, 131, "First contact the secretary$R;The secretary will arrange it.$R;Then they'll notify you$R;Please write your contact info here...$R;")?;
        ctx.say_npc(DEPUTY_B_ID, 131, "Oh dear... too much trouble!$R;Can't talk to you!!$R;$RForget it! No need to contact!$R;I'll just wait here$R;for the other councilors to come back!!$R;")
    })
}

// ---- Morg Junk Shop ---------------------------------------------------------------------------------------------

const FAILED_ITEM: u32 = 10001250;

/// Antique Shop Clerk (11000838), Morg Junk Shop (map 30014002): shop 174 and the synthesis-failure-item exchange
/// (Jericho, Mold, Yellow Jericho).
pub const ANTIQUE_SHOP_CLERK: EventDef =
    event_def(11000838, "Script.M30014002.S11000838", EventKind::Npc, antique_shop_clerk);

fn antique_shop_clerk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let opts = ["Buy items", "Sell items", "Exchange 'Synthesis Failure Item'", "Do Nothing"];
        match ctx.select("What can I do for you?", "", &opts).await? {
            1 => ctx.open_shop_buy(174).await,
            2 => ctx.open_shop_sell(174).await,
            3 => {
                let opts = ["Jericho", "1 Mold = 10 Synthesis Failure Items", "Yellow Jericho", "Don't exchange"];
                match ctx.select("Exchange 'Synthesis Failure Item'", "", &opts).await? {
                    1 => failed_item_exchange(ctx, 1, 10032800, "Jericho").await,
                    2 => failed_item_exchange(ctx, 1, 10034502, "Mold").await,
                    3 => failed_item_exchange(ctx, 10, 10032807, "Yellow Jericho").await,
                    _ => Ok(()),
                }
            }
            _ => Ok(()),
        }
    })
}

/// Trades `cost` synthesis failure items per piece of `item`, for a count typed into the bank input box.
async fn failed_item_exchange(ctx: &mut ScriptCtx, cost: u16, item: u32, name: &str) -> ScriptResult {
    // input type 2: the bank number box
    let quantity = ctx.input_box("How many to exchange?", 2).await?;
    if quantity.is_empty() {
        return Ok(());
    }
    // parsed as u16: bad input ends the script with an error
    let number01: u16 = quantity.trim().parse().map_err(|_| ScriptError::Msg("not a number".into()))?;
    // security: the price is computed without wrapping, so a large count cannot cost only a few items
    let have = ctx.count_item(FAILED_ITEM)?;
    let Some(number02) = number01.checked_mul(cost).filter(|&n| have >= i32::from(n)) else {
        return ctx.say(131, "Not enough Synthesis Failure Items?$R;");
    };
    // security: the room check uses the item that is actually given
    if !ctx.check_inventory(item, i32::from(number01))? {
        return ctx.say(131, "Bag is too full$R;");
    }
    ctx.take_item(FAILED_ITEM, number02)?;
    ctx.say_npc_t(0, 65535, &format!("'Synthesis Failure Item' x{quantity} and$R;"), " ")?;
    ctx.give_item(item, number01, 0, 0)?;
    ctx.say_npc_t(0, 65535, &format!("exchanged for '{name}' x{quantity}$R;"), " ")
}

// ---- Morg Tavern ------------------------------------------------------------------------------------------------

/// Cafe Owner (11000812), Morg Tavern (map 30010008): shop 166 and quest counter (group 6).
pub const CAFE_OWNER: EventDef = EventDef {
    texts: QuestTexts {
        not_enough_quest_point: "Let me see...$R;$RNothing to help with right now$R;Go enjoy some adventures$R;",
        least_quest_point: 1,
        quest_failed: "...$PFailed?$R;$RHow troubling! How do I explain to the customer...$R;$PNothing we can do this time$R;but be careful from next time on!$R;",
        already_has_quest: "How is the quest going?$R;",
        got_normal_quest: "Then I'll leave it to you$R;$RAfter completing the quest, come tell me$R;",
        got_transport_quest: "Yes, the items are too heavy$R;so if you can't deliver them all at once$R;delivering them in batches is fine!;",
        quest_completed: "Good work$R;$RQuest succeeded!$R Please accept your reward!$R;",
        transport: "Got them all?;",
        quest_canceled: "If it's you, I believe you can do it...$R;",
        quest_too_easy: "Hmm... but for you$R;this might be too easy$R;$RIs that okay?$R;",
        ..QuestTexts::DEFAULT
    },
    ..event_def(11000812, "Script.M30010008.S11000812", EventKind::Npc, cafe_owner)
};

fn cafe_owner(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx.select("Come on, hurry up!", "", &["Buy items", "Sell items", "Quest counter", "Do Nothing"]).await? {
            1 => {
                ctx.open_shop_buy(166).await?;
                ctx.say(131, "Come again~,$R;")
            }
            2 => ctx.open_shop_sell(166).await,
            3 => ctx.handle_quest(6).await,
            _ => Ok(()),
        }
    })
}

// ---- Morg City --------------------------------------------------------------------------------------------------

/// Airport Food Shop (11000826), Morg City (map 10060000): shop 171.
pub const AIRPORT_FOOD_SHOP: EventDef =
    event_def(11000826, "Script.M10060000.S11000826", EventKind::Npc, airport_food_shop);

fn airport_food_shop(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx.select("Welcome", "", &["Buy", "Sell", "Nothing"]).await? {
            1 => ctx.open_shop_buy(171).await,
            2 => ctx.open_shop_sell(171).await,
            _ => Ok(()),
        }
    })
}

pub static EVENTS: &[EventDef] = &[
    CRAFTSMANS_MISTRESS,
    GUN_SHOP,
    DARK_MERCHANT,
    EMPLOYEE,
    LUCKY_MEL,
    NEWLY_RICH_MAN,
    REFINERY_DEPUTY,
    CELEBRITY_SHOP_A,
    CELEBRITY_SHOP_B,
    ROSEN,
    TYCOON_DIAMOND,
    USHER_A,
    USHER_B,
    POT,
    DEPUTY_A,
    DEPUTY_B,
    REPORTER_ZHIQI,
    ANTIQUE_SHOP_CLERK,
    CAFE_OWNER,
    AIRPORT_FOOD_SHOP,
];
