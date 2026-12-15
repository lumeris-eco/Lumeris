//! Agopolis Downtown: the Tiny Merchant coupon exchange, the trash cans, the West Mixed Knight Order member, the
//! West Open-Air Shop, Wrecker Bakia, Famous Fortune Teller Remia and idle townsfolk.

use futures::future::BoxFuture;
use lumeris_db::item::EquipSlot;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult, npc_name};
use lumeris_scripts::flags::{Crystal, Halloween_00, INSD, Iris_1, Neko_01, Neko_06, World_01};

/// An event whose NPC has nothing to say: the click only ends the dialog.
fn nothing(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

// ---- Downtown: Tiny Merchant (18000238) ---------------------------------------------------------------------------

const TINY: &str = "Tiny Merchant";
const TORN_COUPON: u32 = 16002801;
pub const SPECIAL_COUPON: u32 = 16002800;
pub const TINY_MEDAL: u32 = 10050300;
pub const APPLE: u32 = 10002800;
const PROCEED: &str = "Proceed with the exchange?";

/// Tiny Merchant (18000238), Downtown (map 10024000): combines torn coupons and trades special coupons for items.
pub const TEDDY_MERCHANT: EventDef =
    event_def(18000238, "Script.M10024000.S18000238", EventKind::Npc, teddy_merchant);

fn teddy_merchant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "Welcome!$R;$RWe exchange Tiny's Special Exchange Coupons$R;for wonderful items.$R;$PYou can also exchange 2 Torn Exchange Coupons$R;for 1 Special Exchange Coupon$R;if you'd like.$R;", TINY)?;
        match ctx
            .select("What would you like to do?", "", &["Combine Torn Exchange Coupons", "Exchange items", "Cancel"])
            .await?
        {
            1 => combine_coupons(ctx).await,
            2 => exchange_items(ctx).await,
            3 => ctx.say_t(131, "We hope to see you$R;again soon.$R;", TINY),
            _ => Ok(()),
        }
    })
}

async fn combine_coupons(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.count_item(TORN_COUPON)? < 2 {
        return ctx.say_t(131, "You need 2 Torn Exchange Coupons$R;for this.$R;", TINY);
    }
    ctx.say_t(131, "I'll exchange 2 Torn Exchange Coupons$R;for 1 Special Exchange Coupon.$R;$RIs that alright?$R;", TINY)?;
    if ctx.select(PROCEED, "", &["Yes", "No"]).await? == 1 {
        // security: the coupons are counted again after the menu and traded in one step; a short or full bag ends
        // the talk without a trade
        if !ctx.exchange(&[(TORN_COUPON, 2)], &[(SPECIAL_COUPON, 1)])? {
            return Ok(());
        }
        ctx.say_t(131, "Thank you very much!$R;Please come again.$R;", TINY)?;
    }
    Ok(())
}

/// Menu label, coupon cost, item, count. The official list (all but the last two) is
/// http://manchi.extrem.ne.jp/ecohp/econline.gungho.jp/gamedata/item/extraitem/tinyticket.html
const TRADES: &[(&str, u16, u32, u16)] = &[
    ("Little Demon's Dress (F) (35 Coupons)", 35, 50002300, 1),
    ("Mysterious Cat Ears: Akane (25 Coupons)", 25, 50031258, 1),
    ("Cat Ears: Akane (25 Coupons)", 25, 50031257, 1),
    ("Cat Ears: Mike (25 Coupons)", 25, 50031259, 1),
    ("Mysterious Hair Catalog 1 (10 Coupons)", 10, 10020772, 1),
    ("Mysterious Hair Catalog 2 (10 Coupons)", 10, 10020778, 1),
    ("Cat Tail (Mike) (5 Coupons)", 5, 61021400, 1),
    ("Cat Tail (Akane) (5 Coupons)", 5, 61020459, 1),
    ("Mike's Baton (2 Coupons)", 2, 60072900, 1),
    ("Tiny Medal (5 Coupons)", 5, TINY_MEDAL, 1),
    ("Apple x10 (1 Coupon)", 1, APPLE, 10),
];

async fn exchange_items(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "Here are the items available$R;for Special Exchange Coupons.$R;", TINY)?;
    let mut opts: Vec<&str> = TRADES.iter().map(|t| t.0).collect();
    opts.push("Cancel");
    let r = ctx.select("What would you like to exchange for?", "", &opts).await?;
    match usize::from(r).checked_sub(1).and_then(|i| TRADES.get(i)) {
        Some(&(_, cost, item, n)) => coupon_trade(ctx, cost, item, n).await,
        None => Ok(()),
    }
}

async fn coupon_trade(ctx: &mut ScriptCtx, cost: u16, item: u32, n: u16) -> ScriptResult {
    if ctx.count_item(SPECIAL_COUPON)? < i32::from(cost) {
        return ctx.say_t(131, "You don't have enough coupons...$R;", TINY);
    }
    if ctx.select(PROCEED, "", &["Yes", "No"]).await? == 1 {
        // security: the coupons are counted again after the menu and traded in one step; a short or full bag ends
        // the talk without a trade
        if !ctx.exchange(&[(SPECIAL_COUPON, cost)], &[(item, n)])? {
            return Ok(());
        }
        ctx.say_t(131, "Thanks as always!$R;", TINY)?;
    }
    Ok(())
}

// ---- Downtown: idle townsfolk ---------------------------------------------------------------------------------------

/// Tent (18000047), Downtown (map 10024000): nothing to say.
pub const TENT: EventDef = event_def(18000047, "Script.M10024000.S18000047", EventKind::Npc, nothing);

/// Senior Thief (18000038), Downtown (map 10024000): nothing to say.
pub const THIEF_SENIOR: EventDef = event_def(18000038, "Script.M10024000.S18000038", EventKind::Npc, nothing);

/// Tom's Mother (11000107), Downtown (map 10024000): nothing to say.
pub const TOMS_MOTHER: EventDef = event_def(11000107, "Script.M10024000.S11000107", EventKind::Npc, nothing);

// ---- Downtown: Trash Cans (12000023-12000052) ---------------------------------------------------------------------

const WHISKERS: u32 = 10035610;

/// Trash Can (12000023), Downtown (map 10024000): takes any item as trash.
pub const TRASH_CAN_01: EventDef = event_def(12000023, "Script.M10024000.S12000023", EventKind::Npc, trash_can);
/// Trash Can (12000024), Downtown (map 10024000): takes any item as trash.
pub const TRASH_CAN_02: EventDef = event_def(12000024, "Script.M10024000.下城垃圾桶02", EventKind::Npc, trash_can);
/// Trash Can (12000025), Downtown (map 10024000): takes any item as trash.
pub const TRASH_CAN_03: EventDef = event_def(12000025, "Script.M10024000.下城垃圾桶03", EventKind::Npc, trash_can);
/// Trash Can (12000026), Downtown (map 10024000): takes any item as trash.
pub const TRASH_CAN_04: EventDef = event_def(12000026, "Script.M10024000.下城垃圾桶04", EventKind::Npc, trash_can);
/// Trash Can (12000027), Downtown (map 10024000): takes any item as trash.
pub const TRASH_CAN_05: EventDef = event_def(12000027, "Script.M10024000.下城垃圾桶05", EventKind::Npc, trash_can);
/// Trash Can (12000028), Downtown (map 10024000): takes any item as trash.
pub const TRASH_CAN_06: EventDef = event_def(12000028, "Script.M10024000.下城垃圾桶06", EventKind::Npc, trash_can);
/// Trash Can (12000029), Downtown (map 10024000): takes any item as trash.
pub const TRASH_CAN_07: EventDef = event_def(12000029, "Script.M10024000.下城垃圾桶07", EventKind::Npc, trash_can);
/// Trash Can (12000030), Downtown (map 10024000): takes any item as trash.
pub const TRASH_CAN_08: EventDef = event_def(12000030, "Script.M10024000.下城垃圾桶08", EventKind::Npc, trash_can);
/// Trash Can (12000031), Downtown (map 10024000): takes any item as trash.
pub const TRASH_CAN_09: EventDef = event_def(12000031, "Script.M10024000.下城垃圾桶09", EventKind::Npc, trash_can);
/// Trash Can (12000032), Downtown (map 10024000): takes any item as trash.
pub const TRASH_CAN_10: EventDef = event_def(12000032, "Script.M10024000.下城垃圾桶10", EventKind::Npc, trash_can);
/// Trash Can (12000033), Downtown (map 10024000): takes any item as trash.
pub const TRASH_CAN_11: EventDef = event_def(12000033, "Script.M10024000.下城垃圾桶11", EventKind::Npc, trash_can);
/// Trash Can (12000034), Downtown (map 10024000): takes any item as trash.
pub const TRASH_CAN_12: EventDef = event_def(12000034, "Script.M10024000.下城垃圾桶12", EventKind::Npc, trash_can);
/// Trash Can (12000035), Downtown (map 10024000): takes any item as trash.
pub const TRASH_CAN_13: EventDef = event_def(12000035, "Script.M10024000.下城垃圾桶13", EventKind::Npc, trash_can);
/// Trash Can (12000036), Downtown (map 10024000): takes any item as trash.
pub const TRASH_CAN_14: EventDef = event_def(12000036, "Script.M10024000.下城垃圾桶14", EventKind::Npc, trash_can);
/// Trash Can (12000037), Downtown (map 10024000): takes any item as trash.
pub const TRASH_CAN_15: EventDef = event_def(12000037, "Script.M10024000.下城垃圾桶15", EventKind::Npc, trash_can);
/// Trash Can (12000038), Downtown (map 10024000): takes any item as trash.
pub const TRASH_CAN_16: EventDef = event_def(12000038, "Script.M10024000.下城垃圾桶16", EventKind::Npc, trash_can);
/// Trash Can (12000039), Downtown (map 10024000): takes any item as trash.
pub const TRASH_CAN_17: EventDef = event_def(12000039, "Script.M10024000.下城垃圾桶17", EventKind::Npc, trash_can);
/// Trash Can (12000040), Downtown (map 10024000): takes any item as trash.
pub const TRASH_CAN_18: EventDef = event_def(12000040, "Script.M10024000.下城垃圾桶18", EventKind::Npc, trash_can);
/// Trash Can (12000041), Downtown (map 10024000): takes any item as trash.
pub const TRASH_CAN_19: EventDef = event_def(12000041, "Script.M10024000.下城垃圾桶19", EventKind::Npc, trash_can);
/// Trash Can (12000042), Downtown (map 10024000): takes any item as trash.
pub const TRASH_CAN_20: EventDef = event_def(12000042, "Script.M10024000.下城垃圾桶20", EventKind::Npc, trash_can);
/// Trash Can (12000043), Downtown (map 10024000): takes any item as trash.
pub const TRASH_CAN_21: EventDef = event_def(12000043, "Script.M10024000.下城垃圾桶21", EventKind::Npc, trash_can);
/// Trash Can (12000044), Downtown (map 10024000): takes any item as trash.
pub const TRASH_CAN_22: EventDef = event_def(12000044, "Script.M10024000.下城垃圾桶22", EventKind::Npc, trash_can);
/// Trash Can (12000045), Downtown (map 10024000): takes any item as trash.
pub const TRASH_CAN_23: EventDef = event_def(12000045, "Script.M10024000.下城垃圾桶23", EventKind::Npc, trash_can);
/// Trash Can (12000046), Downtown (map 10024000): takes any item as trash.
pub const TRASH_CAN_24: EventDef = event_def(12000046, "Script.M10024000.下城垃圾桶24", EventKind::Npc, trash_can);
/// Trash Can (12000047), Downtown (map 10024000): takes any item as trash.
pub const TRASH_CAN_25: EventDef = event_def(12000047, "Script.M10024000.下城垃圾桶25", EventKind::Npc, trash_can);
/// Trash Can (12000048), Downtown (map 10024000): takes any item as trash.
pub const TRASH_CAN_26: EventDef = event_def(12000048, "Script.M10024000.下城垃圾桶26", EventKind::Npc, trash_can);
/// Trash Can (12000049), Downtown (map 10024000): takes any item as trash.
pub const TRASH_CAN_27: EventDef = event_def(12000049, "Script.M10024000.下城垃圾桶27", EventKind::Npc, trash_can);
/// Trash Can (12000050), Downtown (map 10024000): takes any item as trash.
pub const TRASH_CAN_28: EventDef = event_def(12000050, "Script.M10024000.下城垃圾桶28", EventKind::Npc, trash_can);
/// Trash Can (12000051), Downtown (map 10024000): takes any item as trash.
pub const TRASH_CAN_29: EventDef = event_def(12000051, "Script.M10024000.下城垃圾桶29", EventKind::Npc, trash_can);
/// Trash Can (12000052), Downtown (map 10024000): takes any item as trash.
pub const TRASH_CAN_30: EventDef = event_def(12000052, "Script.M10024000.下城垃圾桶30", EventKind::Npc, trash_can);

/// The NPC trade window of this trash can; whatever the player hands over is destroyed.
async fn discard(ctx: &mut ScriptCtx) -> ScriptResult {
    let name = npc_name(ctx.event_id);
    ctx.npc_trade(&name).await?;
    Ok(())
}

fn trash_can(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (used, momo, quest1, quest2) = ctx.pc_mut(|pc| {
            let (a, c) = (&pc.a_mask, &pc.c_mask);
            let veteran = pc.fame() > 9 && pc.level() > 19;
            (
                c.test_flag(World_01::UsedTrashCan),
                a.test_flag(Neko_06::AnzuQuestStarted)
                    && !a.test_flag(Neko_06::GotAnzu)
                    && a.test_flag(Neko_01::MomokoQuestDone)
                    && c.test_flag(Neko_06::LearnedRecoveryMethod)
                    && !c.test_flag(Neko_06::GotMomokoShard),
                !a.test_flag(Neko_01::MomokoQuestStarted) && !a.test_flag(Neko_01::MomokoQuestDone) && veteran,
                !a.test_flag(Neko_01::MomokoQuestDone) && !a.test_flag(Neko_01::GotUnknownWhiskers) && veteran,
            )
        })?;
        if !used {
            return first_use(ctx).await;
        }
        if momo {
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
            return ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_06::GotMomokoShard, true));
        }
        if quest1 {
            ctx.pc_mut(|pc| pc.a_mask.set_flag(Neko_01::MomokoQuestStarted, true))?;
            ctx.say_npc_t(0, 65535, "Meow!$R;", " ")?;
            ctx.say_npc_t(0, 65535, "...?!$R;", " ")?;
            return ctx.say_npc_t(0, 65535, "Where is that crying coming from...?$R;", " ");
        }
        if quest2 && ctx.random(1, 100)? < 10 && ctx.check_inventory(WHISKERS, 1)? {
            ctx.say_npc_t(0, 65535, "...?$R;", " ")?;
            ctx.say_npc_t(0, 65535, "What was that flash...?$R;", " ")?;
            ctx.play_sound(2040, false, 100, 50)?;
            // gift: the whiskers come once; GotUnknownWhiskers is set with the give and blocks this branch
            ctx.give_item(WHISKERS, 1, 0, 0)?;
            ctx.pc_mut(|pc| pc.a_mask.set_flag(Neko_01::GotUnknownWhiskers, true))?;
            ctx.say_npc_t(0, 65535, "Obtained 'Whiskers of Unknown Object'!$R;", " ")?;
        }
        ctx.pc_mut(|pc| pc.c_int["Disposition"] += 1)?;
        discard(ctx).await
    })
}

async fn first_use(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(World_01::UsedTrashCan, true))?;
    ctx.say_npc_t(0, 65535, "This is the 'trash bin'.$R;To keep this world clean,$R;please throw trash into the bin.$R;$RGod is watching over you anytime, anywhere.$R;", " ")?;
    match ctx.select("Would you like to see the instructions?", "", &["View", "Skip"]).await? {
        1 => {
            ctx.say_npc_t(0, 65535, "You can throw anything into the trash bin.$R;$REven special items that normally cannot be discarded$R;can be thrown into the trash bin.$R;$PDiscarded items$R;can NEVER be recovered.$R;$RBe careful when discarding items!$R;$PIf you consider it trash,$R;even if it was originally expensive,$R;it's just trash.$R;$PTrash can be thrown away through the trade window.$R;$PDrag the items you want to discard to the trade window,$R;press 'Confirm' and 'Trade'.$R;", " ")?;
            discard(ctx).await
        }
        2 => discard(ctx).await,
        _ => Ok(()),
    }
}

// ---- Downtown: Underground Bulletin Boards (12001048-12001051) ----------------------------------------------------

/// Underground Bulletin Board (12001048), Downtown (map 10024000): nothing to read.
pub const BULLETIN_BOARD_1: EventDef = event_def(12001048, "Script.M10024000.S12001048", EventKind::Npc, nothing);

/// Underground Bulletin Board (12001049), Downtown (map 10024000): nothing to read.
pub const BULLETIN_BOARD_2: EventDef = event_def(12001049, "Script.M10024000.S12001049", EventKind::Npc, nothing);

/// Underground Bulletin Board (12001050), Downtown (map 10024000): nothing to read.
pub const BULLETIN_BOARD_3: EventDef = event_def(12001050, "Script.M10024000.S12001050", EventKind::Npc, nothing);

/// Underground Bulletin Board (12001051), Downtown (map 10024000): nothing to read.
pub const BULLETIN_BOARD_4: EventDef = event_def(12001051, "Script.M10024000.S12001051", EventKind::Npc, nothing);

// ---- Downtown: West Mixed Knight Order Member (11000905) ----------------------------------------------------------

const RUINS_MAP: u32 = 20080012;
const THANKS_HELP: &str = "Thank you so much for your help!$R;Talk to me again when you're ready!$R;";

/// West Mixed Knight Order Member (11000905), Downtown (map 10024000): asks for help in the ruins and leads the PC
/// there; a GM can warp straight in.
pub const WEST_KNIGHT: EventDef = event_def(11000905, "Script.M10024000.S11000905", EventKind::Npc, west_knight);

fn west_knight(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let gm = ctx.with(|w, h| {
            h.sid.and_then(|s| w.session(s).ok()).and_then(|s| s.account.as_ref()).map_or(0, |a| a.gm_level)
        })?;
        if gm >= 100 {
            match ctx.select("GM Selection List", "", &["Enter Plaza", "Regular Player Dialogue", "Do Nothing"]).await? {
                1 => return ctx.warp(RUINS_MAP, 22, 28),
                3 => return Ok(()),
                _ => {}
            }
        }
        let (fame, help, asked) = ctx.pc_mut(|pc| {
            (
                pc.fame(),
                pc.c_mask.test_flag(INSD::WestLegionAskedHelp),
                pc.c_mask.test_flag(INSD::WestLegionAskedRuins),
            )
        })?;
        if fame < 10 {
            return ctx.say(131, "...I'm sorry$R;This might be too difficult for you$R;");
        }
        if help {
            ctx.say(131, "Are you all ready now?$R;Then let me lead you to the ruins$R;")?;
            return ctx.warp(RUINS_MAP, 22, 28);
        }
        if asked {
            ctx.say(131, "The Mixed Knight Order is really looking forward to your help!$R;")?;
            if ctx.select("What will you do?", "", &["I want to go to the ruins!", "Nothing"]).await? == 1 {
                ctx.pc_mut(|pc| pc.c_mask.set_flag(INSD::WestLegionAskedHelp, true))?;
                ctx.say(131, THANKS_HELP)?;
            }
            return Ok(());
        }
        ctx.say(131, "Hey! You there!$R;Looks like you came from the arena$R;You must have great confidence in your strength!$R;$RWould you like to help us investigate the ruins?$R;")?;
        if ctx.select("What will you do?", "", &["I won't help!", "Ruins?"]).await? == 2 {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(INSD::WestLegionAskedRuins, true))?;
            ctx.say(131, "It's a massive ruin. Of all the ruins$R;discovered so far, none can compare to it$R;$REvery country is paying attention$R;Even this country has sent an investigation team$R;$PThe Mixed Knight Order is also cooperating in the investigation$R;We usually keep a wary eye on each other$R;But sometimes we should work together, right?$R;$RAh... sorry$R;$PBack to the topic$R;So, would you like to help with the investigation?$R;")?;
            if ctx.select("What will you do?", "", &["Help", "Decline"]).await? == 1 {
                ctx.pc_mut(|pc| pc.c_mask.set_flag(INSD::WestLegionAskedHelp, true))?;
                ctx.say(131, THANKS_HELP)?;
            }
        }
        Ok(())
    })
}

// ---- Downtown: West Open-Air Shop Clerk (11000007) ----------------------------------------------------------------

const WEST_CLERK: u32 = 11000007;
const WEST_CLERK_NAME: &str = "West Open-Air Shop Clerk";
const GHOST_HATS: [u32; 14] = [
    50025800, 50024350, 50024351, 50024352, 50024353, 50024354, 50024355, 50024356, 50024357, 50024358, 50022500,
    50022600, 50022700, 50022800,
];

/// West Open-Air Shop Clerk (11000007), Downtown (map 10024000): shop 5.
pub const WEST_SHOP_CLERK: EventDef =
    event_def(WEST_CLERK, "Script.M10024000.S11000007", EventKind::Npc, west_shop_clerk);

fn west_shop_clerk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // intentional: the Halloween period is switched off here on every talk, so the greeting below never shows
        let halloween = ctx.pc_mut(|pc| {
            pc.c_mask.set_flag(Halloween_00::EventActive, false);
            pc.c_mask.test_flag(Halloween_00::EventActive)
        })?;
        if halloween {
            let ghost = ctx
                .pc_mut(|pc| pc.inventory.equipment(EquipSlot::Head).is_some_and(|i| GHOST_HATS.contains(&i.id)))?;
            if ghost {
                ctx.say_npc_t(WEST_CLERK, 131, "What's life like in the ghost world?$R;", WEST_CLERK_NAME)?;
            }
        }
        match ctx
            .select("Come take a look! What would you like to do?", "", &["Buy something", "Sell something", "Nothing"])
            .await?
        {
            1 => ctx.open_shop_buy(5).await?,
            2 => ctx.open_shop_sell(5).await?,
            _ => {}
        }
        ctx.say_npc_t(WEST_CLERK, 131, "Come back again next time!!$R;", WEST_CLERK_NAME)
    })
}

/// Senior Mage (18000040), Downtown (map 10024000): nothing to say.
pub const WIZARD_SENIOR: EventDef = event_def(18000040, "Script.M10024000.S18000040", EventKind::Npc, nothing);

// ---- Downtown: Wrecker Bakia (11001975) ---------------------------------------------------------------------------

/// Wrecker Bakia (11001975), Downtown (map 10024000): warps the PC to the laboratory once Iris has been met.
pub const WRECKER_BAKIA: EventDef = event_def(11001975, "Script.M10024000.S11001975", EventKind::Npc, wrecker_bakia);

fn wrecker_bakia(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(Iris_1::AfterFirstTalk))? {
            ctx.say_t(131, "Ah! Thanks for your hard work$R;Going to the laboratory?$R;", "Wrecker Bakia")?;
            if ctx.select("Going to the laboratory?", "", &["Go", "Don't go"]).await? == 1 {
                return ctx.warp(30166000, 9, 16);
            }
            ctx.say_t(131, "Not going.$R;Stop by sometimes, alright?$R;We'll always welcome you$R;", "Wrecker Bakia")?;
        }
        Ok(())
    })
}

// ---- Fortune Teller's Mansion: Famous Fortune Teller Remia (11000383) ---------------------------------------------

pub const CRYSTAL: u32 = 10014300;
const CAT_SPIRIT: &str = "The 'Cat Spirit' won't harm its host$R;$RIt just causes a bit of mischief$R;$PIf you want to deal with it$Rfind someone who wields the power of light$Pand they may be able to drive it out$R;";
const BRING_CRYSTAL: &str = "Please infuse the spirits' power into the 'Crystal'$R;and bring it back to me$R;I'll be counting on you…$R;";
const HAND_OVER: &str = "Hand over the 'Crystal'$R;";
const TOO_MUCH: &str = "You're carrying too much$R;";
const NEXT_TIME: &str = "I'll read your fortune again next time$R;";
const COME_AGAIN: &str = "Come back and visit again$R;";
const HINT_CARD: &str = "I've seen your future……$R;$RWhen you don't know what to do$R;open this and take a look$R;";
const SPIRITS: [Crystal; 6] = [
    Crystal::MetLightSpirit,
    Crystal::MetDarkSpirit,
    Crystal::MetFireSpirit,
    Crystal::MetWaterSpirit,
    Crystal::MetEarthSpirit,
    Crystal::MetWindSpirit,
];
/// The Time-Space Wand of each spirit, in the order the spirits are checked.
pub const WANDS: [(Crystal, u32, &str); 6] = [
    (Crystal::MetLightSpirit, 60072054, "Received 'Time-Space Wand - Light'$R;"),
    (Crystal::MetDarkSpirit, 60072055, "Received 'Time-Space Wand - Dark'$R;"),
    (Crystal::MetFireSpirit, 60072050, "Received 'Time-Space Wand - Fire'$R;"),
    (Crystal::MetWaterSpirit, 60072051, "Received 'Time-Space Wand - Water'$R;"),
    (Crystal::MetEarthSpirit, 60072053, "Received 'Time-Space Wand - Earth'$R;"),
    (Crystal::MetWindSpirit, 60072052, "Received 'Time-Space Wand - Wind'$R;"),
];

/// Famous Fortune Teller Remia (11000383), Fortune Teller's Mansion (map 30001000): fortune shop, the cat spirit
/// talk and the spirit crystal quest with its wand and skill point rewards.
pub const REMIA: EventDef = event_def(11000383, "Script.M30001000.S11000383", EventKind::Npc, remia);

fn crystal(ctx: &mut ScriptCtx, f: Crystal) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| pc.c_mask.test_flag(f))
}

fn set_crystal(ctx: &mut ScriptCtx, f: Crystal, on: bool) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(f, on))
}

fn no_spirit(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| !SPIRITS.iter().any(|&s| pc.c_mask.test_flag(s)))
}

/// Gives the wand of `spirit` when it fits the bag and clears the spirit; says `full` otherwise.
fn claim_wand(ctx: &mut ScriptCtx, spirit: Crystal, wand: u32, got: &str, full: &str) -> ScriptResult {
    if !ctx.check_inventory(wand, 1)? {
        return ctx.say(131, full);
    }
    // gift: one wand per spirit crystal; the spirit flag and AskedForWand clear with the give
    ctx.give_item(wand, 1, 0, 0)?;
    ctx.pc_mut(|pc| {
        pc.c_mask.set_flag(Crystal::MetLightSpirit, false);
        pc.c_mask.set_flag(spirit, false);
        // security: AskedForWand clears with the wand, so a claimed wand cannot be claimed again on the next talk
        pc.c_mask.set_flag(Crystal::AskedForWand, false);
    })?;
    ctx.say(131, got)?;
    ctx.say(131, NEXT_TIME)
}

fn remia(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (done, remia, maos, priest) = ctx.pc_mut(|pc| {
            (
                pc.a_mask.test_flag(Neko_01::MomokoQuestDone),
                pc.c_mask.test_flag(Neko_01::TalkedToRemia),
                pc.c_mask.test_flag(Neko_01::TalkedToMaos),
                pc.c_mask.test_flag(Neko_01::TalkedToPriest),
            )
        })?;
        if !done && remia && !priest {
            return ctx.say(131, CAT_SPIRIT);
        }
        if !done && maos && !remia {
            ctx.say(131, "It seems something is possessing you$R;$RIt says it wants to talk to me?$RAlright$R;$PClose your eyes$Rand calm yourself$R;")?;
            ctx.say(131, "……$R;$PHmm…$RThere's a cat spirit inside$PIt's a cat spirit$RDon't you want to hear it out?$R;")?;
            if ctx.select("What is a cat spirit?", "", &["Ask about it", "Decline"]).await? == 1 {
                ctx.say(131, "Cat spirits are the souls of animals called 'cats'$Rfrom the old mechanical civilization era$R;$R'Cats' were the first to go extinct$Rdue to the poison created during the war$R;$PNowadays, in the streets or caves$Rthere are cases where cat souls$Rattach to humans or other races$R;$PThe one inside you is one of those cat souls$R;")?;
                ctx.say_npc_t(0, 131, "Meow$R;", " ")?;
            }
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_01::TalkedToRemia, true))?;
            return ctx.say(131, CAT_SPIRIT);
        }
        let asked = crystal(ctx, Crystal::AskedForWand)?;
        if asked {
            for (spirit, wand, got) in WANDS {
                if crystal(ctx, spirit)? {
                    return claim_wand(ctx, spirit, wand, got, TOO_MUCH);
                }
            }
        }
        if crystal(ctx, Crystal::FirstCrystal)? && crystal(ctx, Crystal::StartedCollecting)? {
            if no_spirit(ctx)? {
                return ctx.say(131, BRING_CRYSTAL);
            }
            if ctx.count_item(CRYSTAL)? >= 1 {
                ctx.take_item(CRYSTAL, 1)?;
                let name = ctx.pc_mut(|pc| pc.name.clone())?;
                ctx.say(131, HAND_OVER)?;
                ctx.say(131, &format!("……$R;I'll keep trying until I succeed!$R;$RJust one time… please!!$R;$P……$R;$R…………$R;$R………………$R;$PThis is!?$R;$P……$R;$RStill no good………$R;$RBut I won't give up……$R;I have to find a way to see my own future…$R;$RThank you so much$R;{name}……really, thank you$R;"))?;
                ctx.pc_mut(|pc| {
                    pc.c_mask.set_flag(Crystal::SecondCrystal, true);
                    pc.c_mask.set_flag(Crystal::StartedCollecting, false);
                    for s in SPIRITS {
                        pc.c_mask.set_flag(s, false);
                    }
                })?;
                ctx.skill_point_bonus(0, 1)?;
                ctx.wait(2000)?;
                ctx.play_sound(3087, false, 100, 50)?;
                ctx.show_effect(4131)?;
                ctx.wait(2000)?;
                ctx.say(131, "Skill points increased by 1$R;")?;
                return ctx.say(131, "This is to show my gratitude$R;");
            }
            return ctx.say(131, BRING_CRYSTAL);
        }
        if crystal(ctx, Crystal::SecondCrystal)? {
            if crystal(ctx, Crystal::ContinueCollectingCrystals)? {
                if ctx.count_item(CRYSTAL)? >= 1 {
                    ctx.take_item(CRYSTAL, 1)?;
                    set_crystal(ctx, Crystal::ContinueCollectingCrystals, false)?;
                    ctx.say(131, HAND_OVER)?;
                    return ctx.say(131, "Thank you so much$R;");
                }
                return ctx.say(131, "$RA regular 'Crystal' will do this time too$R;$RI'll be counting on you…$R;");
            }
            let name = ctx.pc_mut(|pc| pc.name.clone())?;
            ctx.say(131, &format!("Isn't this {name}?$R;$RWhat brings you here today?$R;"))?;
            return fortune_shop(ctx).await;
        }
        if asked {
            set_crystal(ctx, Crystal::MetLightSpirit, true)?;
            let (spirit, wand, got) = WANDS[0];
            return claim_wand(ctx, spirit, wand, got, TOO_MUCH);
        }
        if crystal(ctx, Crystal::FirstCrystal)? {
            return fortune_shop(ctx).await;
        }
        let (fame, started) = ctx.pc_mut(|pc| (pc.fame(), pc.c_mask.test_flag(Crystal::StartedCollecting)))?;
        if fame > 9 && !started {
            ctx.say(131, "…I see, I see$R;$RIf it's you,$R;I can ask with peace of mind……$R;$PIf you don't mind, will you accept my request?$R;")?;
            match ctx.select("What would you like to do?", "", &["Listen", "Refuse"]).await? {
                1 => {
                    set_crystal(ctx, Crystal::StartedCollecting, true)?;
                    ctx.say(131, "Thank you$R;$RI'd like you to bring back 'Crystals' for me$R;but not ordinary 'Crystals'$R;$PWhat I want are$R;the 'Crystals' said to be in six places in Acronia$R;infused with the spirits' power$R;$RI absolutely need to obtain those powerful 'Crystals'$R;$PI'll be counting on you…$R;")?;
                }
                2 => {
                    ctx.say(131, "I see? This request is so sudden$R;so it might be a bit difficult$R;$RIs there something you came here for today?$R;")?;
                    plain_shop(ctx).await?;
                }
                _ => {}
            }
            return Ok(());
        }
        if !started {
            return plain_shop(ctx).await;
        }
        if no_spirit(ctx)? {
            return ctx.say(131, BRING_CRYSTAL);
        }
        if ctx.count_item(CRYSTAL)? >= 1 {
            ctx.take_item(CRYSTAL, 1)?;
            ctx.say(131, HAND_OVER)?;
            ctx.say(131, "You came back safely$R;$R……$R;$RI've read the future for many people until now$R;but I can't see my own future$R;$P……$R;$RYet I'm so curious about my own future…$R;That's why I need a crystal infused with the spirits' power$R;")?;
            return crystal_shatters(ctx);
        }
        ctx.say(131, BRING_CRYSTAL)
    })
}

/// The first crystal hand-in: the crystal shatters and Remia gives the wand of the infused spirit.
fn crystal_shatters(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| {
        pc.c_mask.set_flag(Crystal::FirstCrystal, true);
        pc.c_mask.set_flag(Crystal::StartedCollecting, false);
    })?;
    ctx.say(131, "With this I can see my future$R;$P……$R;$R…………$R;$R………………$R;$P!?$R;")?;
    ctx.play_sound(2235, false, 100, 50)?;
    ctx.say(131, "The 'Crystal' shattered$R;")?;
    ctx.say(131, "Sigh… still can't see it$R;$RYou worked so hard to bring it$R;I'm really sorry$R;$RWhat will become of me…$R;$P……$R;I should thank you$R;Please accept this as a token of my gratitude$R;")?;
    for (spirit, wand, got) in WANDS {
        if crystal(ctx, spirit)? {
            set_crystal(ctx, Crystal::MetLightSpirit, true)?;
            // intentional: a full bag on the water wand only promises the next reading
            let full = if spirit == Crystal::MetWaterSpirit { NEXT_TIME } else { TOO_MUCH };
            return claim_wand(ctx, spirit, wand, got, full);
        }
    }
    Ok(())
}

async fn plain_shop(ctx: &mut ScriptCtx) -> ScriptResult {
    match ctx
        .select("Welcome…… ", "", &["Buy items", "Sell items", "Fortune-telling", "Buy a hint card", "Nothing"])
        .await?
    {
        1 => {
            ctx.open_shop_buy(10).await?;
            ctx.say(131, COME_AGAIN)
        }
        2 => {
            ctx.open_shop_sell(10).await?;
            ctx.say(131, COME_AGAIN)
        }
        4 => {
            ctx.say(131, HINT_CARD)?;
            ctx.open_shop_buy(152).await
        }
        5 => ctx.say(131, COME_AGAIN),
        _ => Ok(()),
    }
}

async fn fortune_shop(ctx: &mut ScriptCtx) -> ScriptResult {
    let options = [
        "Buy items",
        "Sell items",
        "Fortune-telling",
        "Life consultation (limited time)",
        "Go fetch the 'Crystal'",
        "Buy new merchandise",
        "Buy a hint card",
        "Nothing",
    ];
    match ctx.select("Welcome to the fortune-telling shop…", "", &options).await? {
        1 => {
            ctx.open_shop_buy(10).await?;
            ctx.say(131, COME_AGAIN)
        }
        2 => {
            ctx.open_shop_sell(10).await?;
            ctx.say(131, COME_AGAIN)
        }
        5 => {
            if crystal(ctx, Crystal::SecondCrystal)? {
                set_crystal(ctx, Crystal::ContinueCollectingCrystals, true)?;
                return ctx.say(131, "Will you bring me a 'Crystal' again?$R;$RA regular 'Crystal' will do this time too$R;$RI'm searching for something new$R;");
            }
            set_crystal(ctx, Crystal::StartedCollecting, true)?;
            ctx.say(131, "Will you bring me a 'Crystal' again?$R;$RBut I've already failed once$R;$RAlright. Let's try one more time$R;")
        }
        6 => {
            ctx.open_shop_buy(108).await?;
            ctx.say(131, COME_AGAIN)
        }
        7 => {
            ctx.say(131, HINT_CARD)?;
            ctx.open_shop_buy(152).await
        }
        8 => ctx.say(131, COME_AGAIN),
        _ => Ok(()),
    }
}

// ---- Fortune Teller's Mansion: Fortune Telling Shop Clerk (11000005) ----------------------------------------------

/// Fortune Telling Shop Clerk (11000005), Fortune Teller's Mansion (map 30001000): nothing to say.
pub const FORTUNE_SHOP_CLERK: EventDef = event_def(11000005, "Script.M30001000.S11000005", EventKind::Npc, nothing);

pub static EVENTS: &[EventDef] = &[
    TEDDY_MERCHANT,
    TENT,
    THIEF_SENIOR,
    TOMS_MOTHER,
    TRASH_CAN_01,
    TRASH_CAN_02,
    TRASH_CAN_03,
    TRASH_CAN_04,
    TRASH_CAN_05,
    TRASH_CAN_06,
    TRASH_CAN_07,
    TRASH_CAN_08,
    TRASH_CAN_09,
    TRASH_CAN_10,
    TRASH_CAN_11,
    TRASH_CAN_12,
    TRASH_CAN_13,
    TRASH_CAN_14,
    TRASH_CAN_15,
    TRASH_CAN_16,
    TRASH_CAN_17,
    TRASH_CAN_18,
    TRASH_CAN_19,
    TRASH_CAN_20,
    TRASH_CAN_21,
    TRASH_CAN_22,
    TRASH_CAN_23,
    TRASH_CAN_24,
    TRASH_CAN_25,
    TRASH_CAN_26,
    TRASH_CAN_27,
    TRASH_CAN_28,
    TRASH_CAN_29,
    TRASH_CAN_30,
    BULLETIN_BOARD_1,
    BULLETIN_BOARD_2,
    BULLETIN_BOARD_3,
    BULLETIN_BOARD_4,
    WEST_KNIGHT,
    WEST_SHOP_CLERK,
    WIZARD_SENIOR,
    WRECKER_BAKIA,
    REMIA,
    FORTUNE_SHOP_CLERK,
];
