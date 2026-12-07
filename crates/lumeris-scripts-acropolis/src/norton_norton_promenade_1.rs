//! Norton Promenade, shops and underground, and the Pastel City guild rooms, cottage and cafe: the sweetheart,
//! trash cans, guild merchants, shop clerks, the frozen citizens, the World Tree portals and the Norton Queen, the
//! Farmer Guild deputies, the Green Shield soldier, the Mystery Group password and the cafe owner.

use futures::future::BoxFuture;
use lumeris_db::item::WarehousePlace;
use lumeris_map_core::script::registry::{EventKind, QuestTexts, event_def};
use lumeris_map_core::script::runner::portal_event;
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult, npc_name};
use lumeris_scripts::flags::{NDFlags, Neko_01, Neko_06, PSTFlags, World_01};

/// An event whose body is empty: activating it only ends the dialog.
fn no_op(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

// ---- Northern Promenade: Sweetheart (11000211) -------------------------------------------------------------------

/// Sweetheart (11000211), Northern Promenade (map 10065000): asks not to be disturbed.
pub const SWEETHEART: EventDef = event_def(11000211, "Script.M10065000.S11000211", EventKind::Npc, sweetheart);

fn sweetheart(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "We're on a date, please don't disturb us$R;") })
}

/// The Valentine's Day scene; no event calls it.
#[allow(dead_code)]
fn valentines_day(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say(131, "It's a homemade chocolate cake!$R;")?;
    ctx.say_npc(11000210, 131, "Wow~ thank you so much$R;")?;
    ctx.say(131, "(When White Day comes,$R I have to get back many times more in return)$R;")
}

/// The White Day scene; no event calls it.
#[allow(dead_code)]
fn white_day(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_npc(11000210, 131, "Here's your White Day gift$R;")?;
    ctx.say(131, "Wow... thanks so much$R;(I'll have to check the price later)$R;")
}

// ---- Northern Promenade: Trash Can (12000079..12000090) ----------------------------------------------------------

/// Trash Can (12000079), Northern Promenade (map 10065000): discards items through a trade window; part of the
/// Nekomata Momo quest.
pub const TRASH_CAN_79: EventDef = event_def(12000079, "Script.M10065000.S12000079", EventKind::Npc, trash_can);
/// Trash Can (12000080), Northern Promenade (map 10065000): discards items through a trade window; part of the
/// Nekomata Momo quest.
pub const TRASH_CAN_80: EventDef = event_def(12000080, "Script.M10065000.S12000080", EventKind::Npc, trash_can);
/// Trash Can (12000081), Northern Promenade (map 10065000): discards items through a trade window; part of the
/// Nekomata Momo quest.
pub const TRASH_CAN_81: EventDef = event_def(12000081, "Script.M10065000.S12000081", EventKind::Npc, trash_can);
/// Trash Can (12000082), Northern Promenade (map 10065000): discards items through a trade window; part of the
/// Nekomata Momo quest.
pub const TRASH_CAN_82: EventDef = event_def(12000082, "Script.M10065000.S12000082", EventKind::Npc, trash_can);
/// Trash Can (12000083), Northern Promenade (map 10065000): discards items through a trade window; part of the
/// Nekomata Momo quest.
pub const TRASH_CAN_83: EventDef = event_def(12000083, "Script.M10065000.S12000083", EventKind::Npc, trash_can);
/// Trash Can (12000084), Northern Promenade (map 10065000): discards items through a trade window; part of the
/// Nekomata Momo quest.
pub const TRASH_CAN_84: EventDef = event_def(12000084, "Script.M10065000.S12000084", EventKind::Npc, trash_can);
/// Trash Can (12000085), Northern Promenade (map 10065000): discards items through a trade window; part of the
/// Nekomata Momo quest.
pub const TRASH_CAN_85: EventDef = event_def(12000085, "Script.M10065000.S12000085", EventKind::Npc, trash_can);
/// Trash Can (12000086), Northern Promenade (map 10065000): discards items through a trade window; part of the
/// Nekomata Momo quest.
pub const TRASH_CAN_86: EventDef = event_def(12000086, "Script.M10065000.S12000086", EventKind::Npc, trash_can);
/// Trash Can (12000087), Northern Promenade (map 10065000): discards items through a trade window; part of the
/// Nekomata Momo quest.
pub const TRASH_CAN_87: EventDef = event_def(12000087, "Script.M10065000.S12000087", EventKind::Npc, trash_can);
/// Trash Can (12000088), Northern Promenade (map 10065000): discards items through a trade window; part of the
/// Nekomata Momo quest.
pub const TRASH_CAN_88: EventDef = event_def(12000088, "Script.M10065000.S12000088", EventKind::Npc, trash_can);
/// Trash Can (12000089), Northern Promenade (map 10065000): discards items through a trade window; part of the
/// Nekomata Momo quest.
pub const TRASH_CAN_89: EventDef = event_def(12000089, "Script.M10065000.S12000089", EventKind::Npc, trash_can);
/// Trash Can (12000090), Northern Promenade (map 10065000): discards items through a trade window; part of the
/// Nekomata Momo quest.
pub const TRASH_CAN_90: EventDef = event_def(12000090, "Script.M10065000.S12000090", EventKind::Npc, trash_can);

fn trash_can(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (used, momo_heart, momo_start, momo_open) = ctx.pc_mut(|pc| {
            let (a, c) = (&pc.a_mask, &pc.c_mask);
            let big = pc.fame() > 9 && pc.level() > 19;
            (
                c.test_flag(World_01::UsedTrashCan),
                a.test_flag(Neko_06::AnzuQuestStarted)
                    && !a.test_flag(Neko_06::GotAnzu)
                    && a.test_flag(Neko_01::MomokoQuestDone)
                    && c.test_flag(Neko_06::LearnedRecoveryMethod)
                    && !c.test_flag(Neko_06::GotMomokoShard),
                !a.test_flag(Neko_01::MomokoQuestStarted) && !a.test_flag(Neko_01::MomokoQuestDone) && big,
                !a.test_flag(Neko_01::MomokoQuestDone) && !a.test_flag(Neko_01::GotUnknownWhiskers) && big,
            )
        })?;
        if !used {
            return first_trash_can_use(ctx).await;
        }
        if momo_heart {
            return momo_heart_recovered(ctx);
        }
        if momo_start {
            ctx.pc_mut(|pc| pc.a_mask.set_flag(Neko_01::MomokoQuestStarted, true))?;
            ctx.say_npc_t(0, 65535, "Meow!$R;", " ")?;
            ctx.say_npc_t(0, 65535, "...?!$R;", " ")?;
            return ctx.say_npc_t(0, 65535, "Where is that crying coming from...?$R;", " ");
        }
        if momo_open {
            unknown_whiskers(ctx)?;
        }
        ctx.pc_mut(|pc| pc.c_int["Disposition"] += 1)?;
        trash_trade(ctx).await
    })
}

/// Opens the trade window; whatever is handed over is gone.
async fn trash_trade(ctx: &mut ScriptCtx) -> ScriptResult {
    let name = npc_name(ctx.here().event_id);
    ctx.npc_trade(&name).await?;
    Ok(())
}

/// The first use: the rules of the trash bin, then the trade window.
async fn first_trash_can_use(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(World_01::UsedTrashCan, true))?;
    ctx.say_npc_t(0, 65535, "This is the 'trash bin'.$R;To keep this world clean,$R;please throw trash into the bin.$R;$RGod is watching over you anytime, anywhere.$R;", " ")?;
    match ctx.select("Would you like to see the instructions?", "", &["View", "Skip"]).await? {
        1 => {
            ctx.say_npc_t(0, 65535, "You can throw anything into the trash bin.$R;$REven special items that normally cannot be discarded$R;can be thrown into the trash bin.$R;$PDiscarded items$R;can NEVER be recovered.$R;$RBe careful when discarding items!$R;$PIf you consider it trash,$R;even if it was originally expensive,$R;it's just trash.$R;$PTrash can be thrown away through the trade window.$R;$PDrag the items you want to discard to the trade window,$R;press 'Confirm' and 'Trade'.$R;", " ")?;
            trash_trade(ctx).await
        }
        2 => trash_trade(ctx).await,
        _ => Ok(()),
    }
}

/// Momo's heart is found in the trash bin during the Anzu quest.
fn momo_heart_recovered(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.wait(990)?;
    ctx.show_effect(5058)?;
    ctx.wait(990)?;
    ctx.show_effect(5179)?;
    ctx.wait(1980)?;
    ctx.say_npc_t(0, 131, "(...Ah!$R;$RSomehow there's a nostalgic feeling...?!$R;$RThis presence... is Momo!!)$R;", " ")?;
    ctx.say_npc_t(0, 131, "Nyaaa~~~n!$R;", " ")?;
    ctx.wait(990)?;
    ctx.play_sound(4012, false, 100, 50)?;
    ctx.show_effect(4131)?;
    ctx.wait(5940)?;
    ctx.say_npc_t(0, 131, "Recovered the heart of$R'Burdened Demon - Nekomata (Momo)'!$R;", " ")?;
    ctx.say_npc_t(0, 131, "Big sister!$R;", "Nekomata (Anzu)")?;
    ctx.say_npc_t(0, 131, "Anzu!?$R;$RHuh? ...What was I doing...?$R;$RWhy am I in a trash bin...$R;", "Nekomata (Momo)")?;
    ctx.say_npc_t(0, 131, "(...Thank goodness.)$R;", " ")?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_06::GotMomokoShard, true))
}

/// A 9% chance per visit to find the whiskers of the unknown object, once per account.
fn unknown_whiskers(ctx: &mut ScriptCtx) -> ScriptResult {
    const WHISKERS: u32 = 10035610;
    if ctx.random(1, 99)? >= 10 || !ctx.check_inventory(WHISKERS, 1)? {
        return Ok(());
    }
    ctx.pc_mut(|pc| pc.a_mask.set_flag(Neko_01::GotUnknownWhiskers, true))?;
    ctx.say_npc_t(0, 65535, "...?$R;", " ")?;
    ctx.say_npc_t(0, 65535, "What was that flash...?$R;", " ")?;
    ctx.play_sound(2040, false, 100, 50)?;
    // gift: once per account, guarded by `GotUnknownWhiskers` set above in this segment
    ctx.give_item(WHISKERS, 1, 0, 0)?;
    ctx.say_npc_t(0, 65535, "Obtained 'Whiskers of Unknown Object'!$R;", " ")
}

// ---- Northern Promenade: Vladimir (11000249) ---------------------------------------------------------------------

/// Vladimir (11000249), Northern Promenade (map 10065000): fears heights.
pub const VLADIMIR: EventDef = event_def(11000249, "Script.M10065000.S11000249", EventKind::Npc, vladimir);

fn vladimir(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(158, "Yikes! I hate high places!$R;I actually have a fear of heights$R;$RBut down there is the$R;Norton Citizens' Street,$R;how come I can't see it?$R;")
    })
}

// ---- Northern Shop: Guild Merchant (11000216, 11000066) ----------------------------------------------------------

const GUILD_MERCHANT_TITLE: &str = "Guild Merchant";

/// Guild Merchant (11000216), Northern Shop (map 30060001): shop, bank, warehouse for 100 gold and Token Jewels.
pub const GUILD_MERCHANT_216: EventDef =
    event_def(11000216, "Script.M30060001.S11000216", EventKind::Npc, guild_merchant_216);

fn guild_merchant_216(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(guild_merchant(ctx, 72, 100, WarehousePlace::KingdomOfNorthan))
}

/// Guild Merchant (11000066), Northern Shop (map 30060002): shop, bank, warehouse for 100 gold and Token Jewels.
pub const GUILD_MERCHANT_066: EventDef =
    event_def(11000066, "Script.M30060001.S11000066", EventKind::Npc, guild_merchant_066);

fn guild_merchant_066(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(guild_merchant(ctx, 75, 100, WarehousePlace::KingdomOfNorthan))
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

// ---- Northern Tailor Shop: Tailor Shop (11000218) ----------------------------------------------------------------

/// Tailor Shop (11000218), Northern Tailor Shop (map 30020002): buys and sells clothes.
pub const TAILOR_SHOP: EventDef = event_def(11000218, "Script.M30020002.S11000218", EventKind::Npc, tailor_shop);

fn tailor_shop(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx.select("Welcome!", "", &["Buy", "Sell", "Do Nothing"]).await? {
            1 => ctx.open_shop_buy(77).await?,
            2 => ctx.open_shop_sell(77).await?,
            _ => {}
        }
        ctx.say(131, "Come again$R;")
    })
}

// ---- Norton Underground, Citizen Street: Citizens of Norton Kingdom (11003366..11003370) --------------------------

const CITIZEN: &str = "Citizen of Norton Kingdom";

/// Citizen of Norton Kingdom (11003366), Civilian Street (map 20210000): wonders what a stranger is doing here.
pub const CITIZEN_66: EventDef = event_def(11003366, "Script.M80061062.S11003366", EventKind::Npc, citizen_66);

fn citizen_66(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // intentional: the roll is always 1, so the second greeting never shows
        match ctx.random(1, 1)? {
            1 => {
                ctx.say_npc_t(11003366, 131, "Huh.. huh huh!?$R;You don't look like a Norton resident$R;Why are you here?$R;", CITIZEN)?;
                ctx.say_npc_t(11003366, 131, "But... well...$R;Since you've made it all the way here$R;go take a look at the civilian street$R;$R;Though it's a bit cold$R;", CITIZEN)
            }
            2 => {
                ctx.say_npc_t(11003366, 131, "Welcome! To the Norton civilian street$R;$R;It's all frozen over, but$R;feel free to look around$R;", CITIZEN)?;
                ctx.say_npc_t(11003366, 131, "What$R;My body looks strange?$R;That's a small thing$R;If you mind too much, you can't live here$R;", CITIZEN)
            }
            _ => Ok(()),
        }
    })
}

/// Citizen of Norton Kingdom (11003367), Civilian Street (map 20210000): cannot climb the stairs.
pub const CITIZEN_67: EventDef = event_def(11003367, "Script.M80061062.S11003367", EventKind::Npc, citizen_67);

fn citizen_67(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(11003367, 131, "Without any clue what was going on, I just turned into$R;this. My consciousness is clear, and there's a strange$R;feeling about it$R;$R;But... the trouble is, for some reason, I can't go up the stairs?$R;", CITIZEN)
    })
}

/// Citizen of Norton Kingdom (11003368), Civilian Street (map 20210000): the talk about people with bodies.
pub const CITIZEN_68: EventDef = event_def(11003368, "Script.M80061062.S11003368", EventKind::Npc, citizen_pair);

/// Citizen of Norton Kingdom (11003369), Civilian Street (map 20210000): the talk about people with bodies.
pub const CITIZEN_69: EventDef = event_def(11003369, "Script.M80061062.S11003369", EventKind::Npc, citizen_pair);

/// The two citizens talk about keeping the underground a secret.
fn citizen_pair(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(11003368, 131, "Hey hey$R;", CITIZEN)?;
        ctx.say_npc_t(11003369, 131, "Hm?$R;", CITIZEN)?;
        ctx.say_npc_t(11003368, 131, "Don't you think we've been seeing fewer ordinary folk lately?$R;", CITIZEN)?;
        ctx.say_npc_t(11003369, 131, "Ordinary folk? Aren't we ordinary folk too?$R;", CITIZEN)?;
        ctx.say_npc_t(11003368, 131, "No no, I mean people with bodies$R;", CITIZEN)?;
        ctx.say_npc_t(11003369, 131, "Ahh, I see$R;$R;But if we let those people know we exist,$R;isn't there a chance someone will come along$R;to resolve this situation?$R;", CITIZEN)?;
        ctx.say_npc_t(11003368, 131, "No good, this place mustn't be known$R;Didn't the Grand Master say so?$R;", CITIZEN)?;
        ctx.say_npc_t(11003369, 131, "After all, we do get chances to talk with the people above$R;Though I don't think it's a great idea either$R;", CITIZEN)?;
        ctx.say_npc_t(11003368, 131, "Even up there$R;only some people know about this place$R;", CITIZEN)?;
        ctx.say_npc_t(11003368, 131, "True enough$R;", CITIZEN)
    })
}

/// Citizen of Norton Kingdom (11003370), Civilian Street (map 20210000): on those who forced their way out.
pub const CITIZEN_70: EventDef = event_def(11003370, "Script.M80061060.S11003370", EventKind::Npc, citizen_70);

fn citizen_70(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(11003370, 131, "Ha, the friends who got their old bodies back$R;and excitedly pushed their way out, what are they up to now?$R;$R;I heard if you force your way out, your spirit collapses$R;and you can't protect yourself or anything...$R;", CITIZEN)
    })
}

// ---- Norton Underground: portals (10002168, 10002186, 10002188) ---------------------------------------------------

/// Ice Cave portal (10002168), Ice Cave (map 20211000): warns of the power ahead and leads to the World Tree on
/// request.
pub const ICE_CAVE_TO_WORLD_TREE: EventDef = event_def(
    10002168,
    "Script.P10002168",
    EventKind::RandomPortal { map: 0, x1: 0, y1: 0, x2: 0, y2: 0 },
    ice_cave_to_world_tree,
);

fn ice_cave_to_world_tree(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc(0, 0, "!!!!!!!!!!!$P;This doesn't feel like this world$R;Such terrifying knowledge and presence...$P;I can feel an immense and terrifying power$R;")?;
        ctx.say_npc(0, 0, "If you go any further, your safety can't be guaranteed$R;")?;
        if ctx.select("What to do?", "", &["Press on!!", "Run away quickly!!"]).await? == 1 {
            ctx.warp(20212000, 102, 125)?;
        }
        Ok(())
    })
}

/// Secret Passage portal (10002186), Norton Palace Secret Passage (map 20015001): leads to Civilian Street.
pub const SECRET_PASSAGE_TO_CIVILIAN_STREET: EventDef = event_def(
    10002186,
    "Script.P10002186",
    EventKind::RandomPortal { map: 20210000, x1: 149, y1: 250, x2: 149, y2: 250 },
    portal_event,
);

/// Secret Passage exit (10002188), Norton Palace Secret Passage (map 20015001): sneaks out to Norton on request.
pub const SECRET_PASSAGE_EXIT: EventDef = event_def(10002188, "Script.P10002188", EventKind::Npc, secret_passage_exit);

fn secret_passage_exit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc(0, 0, "Can't see clearly what's outside$R;Looks like there's a guard?$R;")?;
        if ctx.select("What to do?", "", &["Sneak out", "Try the other direction"]).await? == 1 {
            ctx.warp(10065000, 24, 43)?;
        }
        Ok(())
    })
}

// ---- Norton Underground, World Tree: Norton Queen (11003359) ------------------------------------------------------

const VERDIGARDE: &str = "Echo of Verdigarde";
const LEAVE_AT_ONCE: &str = "(For your safety, please leave at once)$R;";

/// The parting gifts of the queen, by roll (1-based): item and count. intentional: the roll is 1..=18, so the last
/// entry is never drawn.
const QUEEN_GIFTS: [(u32, u16); 19] = [
    (10014300, 1),
    (10025300, 1),
    (10013350, 1),
    (10009150, 1),
    (10024900, 1),
    (10050851, 1),
    (10050852, 1),
    (50003352, 1),
    (60001853, 1),
    (10024900, 1),
    (10000103, 50),
    (10000102, 50),
    (10000108, 50),
    (10022600, 1),
    (10024500, 1),
    (10019300, 1),
    (10035602, 1),
    (50031300, 1),
    (10002204, 1),
];

/// Norton Queen (11003359), World Tree (map 20212000): the echo of Verdigarde tells her story and sends the PC back
/// to the surface with a gift.
pub const NORTON_QUEEN: EventDef = event_def(11003359, "Script.M80061062.S11003370", EventKind::Npc, norton_queen);

fn norton_queen(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (met_above, met_here) =
            ctx.pc_mut(|pc| (pc.c_mask.test_flag(NDFlags::TalkedToBerdgard), pc.c_mask.test_flag(NDFlags::TalkedToTrueVerdigard)))?;
        if met_here {
            ctx.say_npc_t(0, 0, LEAVE_AT_ONCE, VERDIGARDE)?;
        } else {
            if !met_above {
                ctx.say_npc_t(0, 0, "(Welcome)$R;(Adventurer who has come from afar)$R;(If I remember right, we've met above)$R;(Forgive me for saying this, but you must leave here at once)$R;(Trust me, staying here only puts you in danger)$R;", VERDIGARDE)?;
            } else {
                ctx.say_npc_t(0, 0, "(First time meeting)$R;(Adventurer who has come from afar)$R;(Forgive me for saying this, but you must leave here at once)$R;(Trust me, staying here only puts you in danger)$R;", VERDIGARDE)?;
            }
            ctx.pc_mut(|pc| pc.c_mask.set_flag(NDFlags::TalkedToTrueVerdigard, true))?;
        }
        match ctx.select("???", "", &["Who are you", "What happened here", "Can you send me back"]).await? {
            1 => {
                ctx.say_npc_t(0, 0, "(I am the Norton Queen, Verdigarde)$R;(I am the only queen this frozen$R;Norton Kingdom has had in a long time)$R;", VERDIGARDE)?;
                if !ctx.pc_mut(|pc| pc.c_mask.test_flag(NDFlags::TalkedToBerdgard))? {
                    ctx.say_npc_t(0, 0, "(I know you must have doubted my identity above)$R;(I'm not sure if this explanation and the scene before you)$R;(make any sense to you?)$R;", VERDIGARDE)?;
                }
                Ok(())
            }
            2 => {
                ctx.say_npc_t(0, 0, "...$P;(All of this is my fault)$R;(I destroyed my own kingdom with my own hands)$R;(Of course, there are still things worth being grateful for)$R;(My people, my descendants, still live on tenaciously)$R;(Here, going on and on)$R;", VERDIGARDE)?;
                ctx.say_npc_t(0, 0, "(As for me)$R;(Whether I am Verdigarde or not, even I)$R;(don't really know. Strictly speaking, I am)$R;(only one fragment of Verdigarde's soul)$R;(If I weren't this scattered soul,)$R;(I might treat you completely differently)$P;(Also, I can sense in this world that)$R;(there seem to be others in a state similar to mine?)$R;", VERDIGARDE)?;
                ctx.say_npc_t(0, 0, "(This divine punishment)$R;(when you get down to it, was self-inflicted)$R;(I committed so many sins, after all)$R;(Compared to that, this punishment is)$R;(unbelievably lenient)$R;", VERDIGARDE)
            }
            3 => {
                let a = ctx.random(1, 18)?;
                if let Some(&(item, n)) = usize::try_from(a - 1).ok().and_then(|i| QUEEN_GIFTS.get(i)) {
                    // gift: one per trip to the World Tree; the warp below sends the PC back to the surface
                    ctx.give_item(item, n, 0, 0)?;
                }
                ctx.warp(10023000, 132, 151)?;
                ctx.say_npc_t(0, 0, "(Forgive me for not entertaining you well after such a long journey)$R;(Please keep what you've seen here a secret)$R;(My body still has many)$R;(other unfinished missions here)$R;(Even if it's by chance, I'm glad someone came to see me)$R;(Please accept this......)$P;(......don't worry, one day)$R;(we'll meet again......)$R;", VERDIGARDE)
            }
            _ => Ok(()),
        }
    })
}

// ---- Northern Weapon Shop: Weapon Shop Clerk (11000221) -----------------------------------------------------------

/// Weapon Shop Clerk (11000221), Northern Weapon Shop (map 30012001): buys and sells weapons.
pub const WEAPON_SHOP_CLERK: EventDef =
    event_def(11000221, "Script.M30012001.S11000221", EventKind::Npc, weapon_shop_clerk);

fn weapon_shop_clerk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx.select("Lots of great weapons here!", "", &["Buy", "Sell", "Do Nothing"]).await? {
            1 => ctx.open_shop_buy(71).await,
            2 => ctx.open_shop_sell(71).await,
            _ => Ok(()),
        }
    })
}

// ---- Farmer Guild Master's Room: the deputies and the president (11000744..11000746, 11000697) -------------------

/// Adventurer Steward Deputy (11000745), Farmer Guild Master's Room (map 30133000): praises the chief's cooking.
pub const ADVENTURER_DEPUTY: EventDef =
    event_def(11000745, "Script.M30133000.S11000745", EventKind::Npc, adventurer_deputy);

fn adventurer_deputy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc(11000745, 190, "Ahh~ stuffed! That was really delicious!!$R;$RThe Farmer Guild Chief is a really good cook!$R;")?;
        ctx.say(190, "No no! It's nothing like that!$R;These are just the basics for becoming a farmer$R;")?;
        ctx.say_npc(11000745, 190, "I'm really moved!$R;$RA man who can cook well$R;is so cool~$R;")?;
        ctx.say_npc(11000744, 190, "You know?$R;$RA man who can cook well$R;is very popular!$R;")?;
        ctx.show_effect_on(11000745, 4505)?;
        ctx.say_npc(11000745, 190, "Make me your backup lover!$R;")?;
        ctx.say_npc(11000744, 190, "No way! I called dibs first... ah!$R;")?;
        ctx.wait(1000)?;
        ctx.show_effect_on(11000746, 4510)?;
        ctx.wait(1000)?;
        ctx.say_npc(11000746, 190, "(Ugh... I want out of here)$R;")
    })
}

/// Farmer Guild President (11000697), Farmer Guild Master's Room (map 30133000): explains the guild branch.
pub const FARMER_GUILD_PRESIDENT: EventDef =
    event_def(11000697, "Script.M30133000.S11000697", EventKind::Npc, farmer_guild_president);

fn farmer_guild_president(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(190, "This isn't just the Farmer Guild$R;Other production guilds come here often$R;so it also serves as a branch for various guilds$R;")
    })
}

/// Merchant Steward Deputy (11000746), Farmer Guild Master's Room (map 30133000): grumbles about the chatter.
pub const MERCHANT_DEPUTY: EventDef = event_def(11000746, "Script.M30133000.S11000746", EventKind::Npc, merchant_deputy);

fn merchant_deputy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc(11000746, 190, "Women are so chatty$R;")?;
        ctx.say_npc(11000697, 190, "...indeed$R;")
    })
}

/// Miner Steward Deputy (11000744), Farmer Guild Master's Room (map 30133000): gossips about the chiefs.
pub const MINER_DEPUTY: EventDef = event_def(11000744, "Script.M30133000.S11000744", EventKind::Npc, miner_deputy);

fn miner_deputy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc(11000744, 190, "How's the chief over there doing?$R;$RHehehe! This is a secret, okay$R;Our chief seems to like the Thieves Chief!$R;")?;
        ctx.show_effect_on(11000745, 4501)?;
        ctx.say_npc(11000745, 190, "What? Really?$R;$ROur chief seems to have her eye on$R;$Rthe Thieves Chief too$R;")?;
        ctx.say_npc(11000744, 190, "If that's the case, are we rivals?$R;$RWho will the Thieves Chief fall for?$R;")?;
        ctx.say_npc(11000745, 190, "Right!$R;I heard the chief has been getting close with the answer guy lately...$R;")?;
        ctx.say_npc(11000744, 190, "Wow!$RThe chief is so popular!$R;")
    })
}

// ---- Green Shield Army HQ: Green Shield Soldier (11000655) ---------------------------------------------------------

/// Green Shield Soldier (11000655), Green Shield Army HQ (map 30131000): talks about the monsters around town.
pub const GREEN_SHIELD_SOLDIER: EventDef =
    event_def(11000655, "Script.M30131000.S11000655", EventKind::Npc, green_shield_soldier);

fn green_shield_soldier(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(PSTFlags::TalkedToGreenShieldSoldier))? {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(PSTFlags::TalkedToGreenShieldSoldier, true))?;
            ctx.say(131, "Recently, monster activity has been picking up$R;in the southern ancient city and the eastern forest$R;$PTo protect the safety of this city$R;we Green Shield Army regularly drive them off$R;$RWill you also do something$R;for the safety of this town?$R;")?;
        } else {
            ctx.say(131, "Welcome$R;$RThe others all said the weather was nice and went out for a stroll$R;Anyway, those guys really know how to slack off...$R;")?;
            ctx.say(131, "What is it?$R;")?;
        }
        // the quest counter choice has no action
        ctx.select("What do you want to do?", "", &["Quest Counter", "Do Nothing"]).await?;
        Ok(())
    })
}

// ---- Far East Town Hall: Bureau Uncle (11000696) -----------------------------------------------------------------

/// Bureau Uncle (11000696), Far East Town Hall (map 30130000): greets the rare adventurer.
pub const BUREAU_UNCLE: EventDef = event_def(11000696, "Script.M30130000.S11000696", EventKind::Npc, bureau_uncle);

fn bureau_uncle(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "Wow! An adventurer!$RIt's been ages since we've seen one!!$R;") })
}

// ---- Far East Cottage: Dark Merchant (11000665), Mystery Group Liaison (11000678) --------------------------------

const MYSTERY_PASS: u32 = 10048001;

/// Dark Merchant (11000665), Far East Cottage (map 30002001): the Mystery Group password gives the pass.
pub const DARK_MERCHANT: EventDef = event_def(11000665, "Script.M30002001.S11000665", EventKind::Npc, mystery_password);

/// Mystery Group Liaison (11000678), Far East Cottage (map 30002001): the Mystery Group password gives the pass.
pub const MYSTERY_LIAISON: EventDef = event_def(11000678, "Script.M30002001.S11000678", EventKind::Npc, mystery_password);

/// Asks for the password; the right one gives the pass, a wrong one sends the PC outside.
fn mystery_password(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(MYSTERY_PASS)? >= 1 {
            return ctx.say(190, "The Mystery Group's fortress is to the north!$R;");
        }
        ctx.say_npc(11000665, 190, "So, the goods are over there...$R;")?;
        ctx.say_npc(11000678, 190, "Alright, I'm counting on you$R;")?;
        ctx.wait(2000)?;
        ctx.show_effect_on(11000678, 4501)?;
        ctx.show_effect_on(11000665, 4501)?;
        ctx.wait(2000)?;
        ctx.say_npc(11000678, 190, "What is it?$R;")?;
        // input type 4: the free text box
        let a = ctx.input_box("Please say the password", 4).await?;
        ctx.wait(1000)?;
        if a.trim().eq_ignore_ascii_case("Friend of Enigma Group") {
            // security: the pass count is read again after the input, so a second run gives no second pass
            if ctx.count_item(MYSTERY_PASS)? < 1 {
                // gift: only while the PC holds no pass, checked on the line above
                ctx.give_item(MYSTERY_PASS, 1, 0, 0)?;
            }
            return ctx.say(190, "...whoosh...$R;Glory to the Mystery Group!$R;");
        }
        ctx.say(190, "What a strange person!$R;")?;
        ctx.warp(10057000, 94, 114)
    })
}

// ---- Far East Tavern: Cafe Owner (11000686), Mandrake Carrots (11001695, 11001696) -------------------------------

/// Cafe Owner (11000686), Far East Tavern (map 30010006): shop and quest counter.
pub const CAFE_OWNER: EventDef = EventDef {
    texts: QuestTexts {
        not_enough_quest_point: "Let's see...$R;$RThere's nothing to help with right now$R;Go enjoy your adventure$R;",
        least_quest_point: 1,
        quest_failed: "...$PFailed?$R;$RHow troublesome! How do I explain to the customer...$R;$PThere's no helping it this time$R;But be more careful from next time!$R;",
        already_has_quest: "How is the quest going?$R;",
        got_normal_quest: "I'll leave it to you$R;$RAfter you finish the quest, come tell me$R;",
        got_transport_quest: "Yeah, the items are too heavy$R;So if you can't deliver them all at once$R;You can split it into a few trips!;",
        quest_completed: "Great work$R;$RQuest successful!$RPlease take your reward!$R;",
        transport: "Did you gather them all?;",
        quest_canceled: "If it's you, I trust you can do it...$R;",
        quest_too_easy: "Hmm... but for you$R;This might be too easy$R;$RIs that all right?$R;",
        ..QuestTexts::DEFAULT
    },
    ..event_def(11000686, "Script.M30010006.S11000686", EventKind::Npc, cafe_owner)
};

fn cafe_owner(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx.select("Hehe! Welcome!", "", &["Buy", "Sell", "Quest Counter", "Do Nothing"]).await? {
            1 => {
                ctx.open_shop_buy(4).await?;
                ctx.say(131, "Welcome back!$R;")
            }
            2 => ctx.open_shop_sell(4).await,
            3 => {
                // intentional: the guide shows only once the flag is already set, and nothing else sets it
                if ctx.pc_mut(|pc| pc.c_mask.test_flag(PSTFlags::CafeOwnerFirstQuest))? {
                    ctx.say(131, "What? You want to take a quest?$R;$RHere, regardless of class or experience$R;You can choose various quests$R;$PSome of them are quite difficult$R;Think it over carefully before choosing!$R;")?;
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(PSTFlags::CafeOwnerFirstQuest, true))?;
                }
                ctx.handle_quest(6).await
            }
            _ => Ok(()),
        }
    })
}

/// Mandrake Carrot (11001695), Far East Tavern (map 30010006): no dialog.
pub const MANDRAKE_CARROT_95: EventDef = event_def(11001695, "Script.M30010006.S11001695", EventKind::Npc, no_op);

/// Mandrake Carrot (11001696), Far East Tavern (map 30010006): no dialog.
pub const MANDRAKE_CARROT_96: EventDef = event_def(11001696, "Script.M30010006.S11001696", EventKind::Npc, no_op);

pub static EVENTS: &[EventDef] = &[
    SWEETHEART,
    TRASH_CAN_79,
    TRASH_CAN_80,
    TRASH_CAN_81,
    TRASH_CAN_82,
    TRASH_CAN_83,
    TRASH_CAN_84,
    TRASH_CAN_85,
    TRASH_CAN_86,
    TRASH_CAN_87,
    TRASH_CAN_88,
    TRASH_CAN_89,
    TRASH_CAN_90,
    VLADIMIR,
    GUILD_MERCHANT_216,
    GUILD_MERCHANT_066,
    TAILOR_SHOP,
    CITIZEN_66,
    CITIZEN_67,
    CITIZEN_68,
    CITIZEN_69,
    CITIZEN_70,
    ICE_CAVE_TO_WORLD_TREE,
    SECRET_PASSAGE_TO_CIVILIAN_STREET,
    SECRET_PASSAGE_EXIT,
    NORTON_QUEEN,
    WEAPON_SHOP_CLERK,
    ADVENTURER_DEPUTY,
    FARMER_GUILD_PRESIDENT,
    MERCHANT_DEPUTY,
    MINER_DEPUTY,
    GREEN_SHIELD_SOLDIER,
    BUREAU_UNCLE,
    DARK_MERCHANT,
    MYSTERY_LIAISON,
    CAFE_OWNER,
    MANDRAKE_CARROT_95,
    MANDRAKE_CARROT_96,
];
