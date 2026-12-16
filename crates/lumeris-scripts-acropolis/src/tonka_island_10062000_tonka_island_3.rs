//! Tonka Island townsfolk, the Tonka Express and bulletin boards, the Tonka shops, the residence and the town hall.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, QuestTexts, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::PSTFlags;

use crate::aion_city_aion_city_lower_1::{APPRAISER as BASE_APPRAISER, ITEM_REFINER as BASE_REFINER};
use crate::aion_city_aion_city_lower_2::WELCOME_BUNNY as BASE_BUNNY;
use crate::tonka_island_10062000_tonka_island_1::GUILD_MERCHANT as TONKA_GUILD_MERCHANT;

fn nothing(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

// ---- Tonka Island: Self-Proclaimed Genius Machinist (11001064) -----------------------------------------------------

/// Self-Proclaimed Genius Machinist (11001064), Tonka Island (map 10062000): shows off a remodeled Mechagant that
/// sways and stalls.
pub const GENIUS_MACHINIST: EventDef =
    event_def(11001064, "Script.M10062000.S11001064", EventKind::Npc, genius_machinist);

fn genius_machinist(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "This is a monster called Mechagant from$R;the 'Tower of Light' on Morgan Island$R;$PDon't be afraid$R;$RI've already remodeled it into a kindly monster.$R;")?;
        ctx.show_effect_on(12001126, 4539)?;
        ctx.wait(1000)?;
        for y in [21, 20, 19, 18, 17, 18, 19, 20, 21] {
            ctx.show_effect_at(147, y, 8047)?;
            ctx.wait(200)?;
        }
        ctx.show_effect_at(147, 20, 8047)?;
        ctx.wait(1000)?;
        ctx.show_effect_on(11001064, 4539)?;
        ctx.say(131, "Oh no, this is bad, this is bad$R;What suddenly happened, where's the problem?$R;$PAh, I see, it's right here.$R;It's all the switch's fault$R;$RIt's fine now.$R;")
    })
}

// ---- Tonka Island: Shy Boy (11001060) -------------------------------------------------------------------------------

/// Shy Boy (11001060), Tonka Island (map 10062000): marvels at the town.
pub const SHY_BOY: EventDef = event_def(11001060, "Script.M10062000.S11001060", EventKind::Npc, shy_boy);

fn shy_boy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if lumeris_scripts_quests::main_story::hook(ctx).await? {
            return Ok(());
        }
        ctx.say(131, "A place where humans and marionettes coexist,$R;$Rwhat a wondrous place...$R;")
    })
}

// ---- Tonka Island: Teddy (11001121) ---------------------------------------------------------------------------------

/// Teddy (11001121), Tonka Island (map 10062000): asks to be washed; a marionette hears another line.
pub const TEDDY: EventDef = event_def(11001121, "Script.M10062000.S11001121", EventKind::Npc, teddy);

fn teddy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.marionette.is_some())? {
            return ctx.say(255, "When you have time, get cleaned up,$R or you'll start to smell$R;");
        }
        ctx.say(255, "Wash me clean and tidy$R;")
    })
}

// ---- Tonka Island: Tonka Bulletin Boards (12001062, 12001063) -------------------------------------------------------

fn tonka_bbs(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.open_bbs(11, 0).await })
}

/// Tonka Bulletin Board (12001062), Tonka Island (map 10062000): opens board 11.
pub const TONKA_BULLETIN_BOARD_1: EventDef =
    event_def(12001062, "Script.M10062000.S12001062", EventKind::Npc, tonka_bbs);

/// Tonka Bulletin Board (12001063), Tonka Island (map 10062000): opens board 11.
pub const TONKA_BULLETIN_BOARD_2: EventDef =
    event_def(12001063, "Script.M10062000.S12001063", EventKind::Npc, tonka_bbs);

// ---- Tonka Island: Tonka Express Staff (11001336) -------------------------------------------------------------------

const ACROPOLIS_MAP: u32 = 10023000;
const EXPRESS_FAREWELL: &str = "Thank you for using the Tonka Express$R;service to Acropolis$R;today.$R;We truly appreciate your patronage.$R;$PAlong the way, due to strong winds$R;the garden may shake greatly, however$R;please take care not to be$R;thrown off.$R;$PNow then,$R;departing for Acropolis!$R;";

/// Tonka Express Staff (11001336), Tonka Island (map 10062000): flies the PC to Acropolis for 1000 gold (800 when
/// short), or for free to a holder of skill 706.
pub const TONKA_EXPRESS_STAFF: EventDef =
    event_def(11001336, "Script.M10062000.S11001336", EventKind::Npc, tonka_express_staff);

fn tonka_express_staff(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "High-speed flying garden, the Tonka Express!$R;Boarding for Acropolis is right here, ya hear~$R;")?;
        let (known, name) =
            ctx.pc_mut(|pc| (pc.skills2.contains_key(&706) || pc.skills_reserve.contains_key(&706), pc.name.clone()))?;
        if known {
            ctx.say(131, &format!("Oh hey, you there!$R;Aren't you {name}?$R;$PWell now, I know all about you,$R;ya hear.$R;$RIf you wanna go to Acropolis City$R;I'll let ya hop on quietly,$R;what'll it be?$R;"))?;
            if ctx.select("What'll it be?", "", &["Don't board", "Board"]).await? == 2 {
                ctx.say(131, "Alright then, this way, this way!$R;Hide in the corner of this luggage area,$R;ya hear!$R;")?;
                ctx.play_sound(2426, false, 100, 50)?;
                express_depart(ctx)?;
            }
            return Ok(());
        }
        if ctx.select("What'll it be?", "", &["Don't board", "Board (1000 Gold)"]).await? != 2 {
            return Ok(());
        }
        ctx.say(131, "That'll be 1000 Gold~$R;")?;
        if pay(ctx, 1000)? {
            return express_board(ctx, "Paid 1000 Gold.$R;");
        }
        ctx.say(131, "...Oh, you don't have enough?$R;Now we've got a problem, ya hear.$R;Hmm, hmm......$R;$PCan't be helped then.$R;I'll cut ya a little discount, ya hear.$R;How about 800 Gold?$R;")?;
        if pay(ctx, 800)? {
            return express_board(ctx, "Paid 800 Gold.$R;");
        }
        ctx.say(131, "...Oh, still don't have enough?$R;Hmm, I can't$R;discount any more than this, ya hear.$R;$RSorry about that~$R;$PIt's a bit of a walk, but$R;if you go via Iansaus,$R;it'll only cost 100 Gold, ya hear.$R;")
    })
}

/// Takes `fare` gold when the PC holds at least that much; the check and the take are one step.
fn pay(ctx: &mut ScriptCtx, fare: i64) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| {
        if pc.gold() < fare {
            return false;
        }
        pc.set_gold(pc.gold() - fare);
        true
    })
}

/// The paid boarding: the payment line, the seat line, then the departure.
fn express_board(ctx: &mut ScriptCtx, paid: &str) -> ScriptResult {
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.say(131, paid)?;
    ctx.say(131, "Now then, I'll show ya to your seat.$R;")?;
    ctx.play_sound(2426, false, 100, 50)?;
    express_depart(ctx)
}

/// The departure: the farewell, the take-off effect, then the warp to Acropolis.
fn express_depart(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say(131, EXPRESS_FAREWELL)?;
    ctx.play_sound(2438, false, 100, 50)?;
    ctx.show_effect_at(94, 215, 8066)?;
    ctx.wait(2000)?;
    ctx.warp(ACROPOLIS_MAP, 153, 194)
}

// ---- Tonka Island: Tonka's Mother (11000868) ------------------------------------------------------------------------

/// Tonka's Mother (11000868), Tonka Island (map 10062000): no dialog.
pub const TONKAS_MOTHER: EventDef = event_def(11000868, "Script.M10062000.S11000868", EventKind::Npc, nothing);

// ---- Tonka Island: Traveling Pino (11001059) ------------------------------------------------------------------------

/// Traveling Pino (11001059), Tonka Island (map 10062000): a Pino who wants to become an Emil.
pub const TRAVELING_PINO: EventDef =
    event_def(11001059, "Script.M10062000.S11001059", EventKind::Npc, traveling_pino);

fn traveling_pino(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.marionette.is_some())? {
            return ctx.say(131, "I'm a traveling Pino!$R;$RTraveling the world to become an Emil.$R;");
        }
        ctx.say(131, "Can I become an Emil here?$R;")?;
        ctx.say_npc(11001060, 131, "I don't know if it's possible,$R;you should be able to find clues...$R;$RThis is the home of your very first Pino doll!$R;")
    })
}

// ---- Tonka Island: Wandering Mercenary (11001137) -------------------------------------------------------------------

/// Wandering Mercenary (11001137), Tonka Island (map 10062000): saw someone sneak into the marionette headquarters.
pub const WANDERING_MERCENARY: EventDef =
    event_def(11001137, "Script.M10062000.S11001137", EventKind::Npc, wandering_mercenary);

fn wandering_mercenary(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "This is the marionette headquarters.$R;$RJust now someone snuck in suspiciously,$R;$Rwas it a thief?$R;")
    })
}

// ---- Tonka Island: Welcome Bunny (11001902) -------------------------------------------------------------------------

/// Welcome Bunny (11001902), Tonka Island (map 10062000): takes a Rainbow Key from a PC who has been to ECO City and
/// sends it back there; a GM goes for free.
pub const WELCOME_BUNNY: EventDef =
    event_def(11001902, "Script.M10062000.S11001902", EventKind::Npc, BASE_BUNNY.on_event);

// ---- Tonka Back Alley Shop: Gun Shop (11001051) ---------------------------------------------------------------------

/// Gun Shop (11001051), Tonka Back Alley Shop (map 30002003): shop 169.
pub const GUN_SHOP: EventDef = event_def(11001051, "Script.M30014003.S11001051", EventKind::Npc, gun_shop);

fn gun_shop(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx.select("How did you find this place...?", "", &["Buy items", "Sell items", "Do Nothing"]).await? {
            1 => ctx.open_shop_buy(169).await,
            2 => ctx.open_shop_sell(169).await,
            _ => Ok(()),
        }
    })
}

// ---- Tonka Tavern: Cafe Owner (11001050) ----------------------------------------------------------------------------

/// Cafe Owner (11001050), Tonka Tavern (map 30010010): shop 4 and quest counter (group 6).
pub const CAFE_OWNER: EventDef = EventDef {
    texts: QuestTexts {
        not_enough_quest_point: "Let me see...$R;$RNothing needs help right now$R;Go enjoy your adventure$R;",
        least_quest_point: 1,
        quest_failed: "...$PFailed?$R;$RWhat a pain! How do I explain to the customer...$R;$PCan't be helped this time$R;but be careful from now on!$R;",
        already_has_quest: "How's the quest going?$R;",
        got_normal_quest: "Then please$R;$RWhen the quest is done, come tell me$R;",
        got_transport_quest: "Yes, the items are too heavy$R;so if you can't deliver them all at once$R;splitting it into a few trips is fine!;",
        quest_completed: "Good work$R;$RQuest successful!$R Please accept the reward!$R;",
        transport: "Have you gathered them all?;",
        quest_canceled: "If it's you, I trust you can do it...$R;",
        quest_too_easy: "Hmm... but for you$R;this might be too simple$R;$RIs that alright?$R;",
        ..QuestTexts::DEFAULT
    },
    ..event_def(11001050, "Script.M30010010.S11001050", EventKind::Npc, cafe_owner)
};

fn cafe_owner(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let opts = ["Buy items", "Sell items", "Quest counter", "Do Nothing"];
        match ctx.select("Come quickly!", "", &opts).await? {
            1 => {
                ctx.open_shop_buy(4).await?;
                ctx.say(131, "Come again!$R;")
            }
            2 => ctx.open_shop_sell(4).await,
            3 => {
                // intentional: the introduction plays only once the flag is already set
                if ctx.pc_mut(|pc| pc.c_mask.test_flag(PSTFlags::CafeOwnerFirstQuest))? {
                    ctx.say(131, "What? You want to take a quest?$R;$RHere, regardless of class or experience$R;you can choose from various quests$R;$PSome are difficult,$R;so think carefully before choosing!$R;")?;
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(PSTFlags::CafeOwnerFirstQuest, true))?;
                }
                ctx.handle_quest(6).await
            }
            _ => Ok(()),
        }
    })
}

// ---- Tonka Appraisal Shop: Appraiser (11001045), Item Refiner (11001044) --------------------------------------------

/// Appraiser (11001045), Tonka Appraisal Shop (map 30011006): first-talk introduction, then item appraisal.
pub const APPRAISER: EventDef =
    event_def(11001045, "Script.M30011006.S11001045", EventKind::Npc, BASE_APPRAISER.on_event);

/// Item Refiner (11001044), Tonka Appraisal Shop (map 30011006): hair tonic tutorial, treasure boxes, synthesis and
/// the repair toolbox shop.
pub const ITEM_REFINER: EventDef =
    event_def(11001044, "Script.M30011006.S11001044", EventKind::Npc, BASE_REFINER.on_event);

// ---- Tonka Weapon Shop: Weapon Shop Clerk (11001048) ----------------------------------------------------------------

/// Weapon Shop Clerk (11001048), Tonka Weapon Shop (map 30012005): shop 209.
pub const WEAPON_SHOP_CLERK: EventDef =
    event_def(11001048, "Script.M30012005.S11001048", EventKind::Npc, weapon_shop_clerk);

fn weapon_shop_clerk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx.select("What are you looking for?", "", &["Buy items", "Sell items", "Do Nothing"]).await? {
            1 => ctx.open_shop_buy(209).await,
            2 => ctx.open_shop_sell(209).await,
            _ => Ok(()),
        }
    })
}

// ---- Tonka Junk Shop: Antique Shop Clerk (11001049) -----------------------------------------------------------------

const FAILED_ITEM: u32 = 10001250;
const CLERK: &str = "Antique Shop Clerk";

/// Antique Shop Clerk (11001049), Tonka Junk Shop (map 30014003): shop 210 and the synthesis-failure exchange
/// (Jellico, Mold, Purple Jellico).
pub const ANTIQUE_SHOP_CLERK: EventDef =
    event_def(11001049, "Script.M30014003.S11001049", EventKind::Npc, antique_shop_clerk);

fn antique_shop_clerk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let opts = ["Buy items", "Sell items", "Exchange 'Synthesis Failures'", "Do Nothing"];
        match ctx.select("Welcome~!", "", &opts).await? {
            1 => ctx.open_shop_buy(210).await,
            2 => ctx.open_shop_sell(210).await,
            3 => {
                let opts = ["1 = Jellico", "10 = Mold", "100 = Purple Jellico", "Don't want to exchange"];
                match ctx.select("What do you want to exchange?", "", &opts).await? {
                    1 => failed_item_exchange(ctx, 1, 10032800, "Jellico").await,
                    2 => failed_item_exchange(ctx, 10, 10034502, "Mold").await,
                    3 => failed_item_exchange(ctx, 100, 10032803, "Purple Jellico").await,
                    _ => Ok(()),
                }
            }
            _ => Ok(()),
        }
    })
}

/// Trades `cost` synthesis failures per piece of `item`, for a count typed into the bank input box.
async fn failed_item_exchange(ctx: &mut ScriptCtx, cost: u16, item: u32, name: &str) -> ScriptResult {
    // input type 2: the bank number box
    let quantity = ctx.input_box("How many do you want to exchange?", 2).await?;
    if quantity.is_empty() {
        return Ok(());
    }
    // parsed as u16: bad input ends the script with an error
    let number01: u16 = quantity.trim().parse().map_err(|_| ScriptError::Msg("not a number".into()))?;
    // security: the price is computed without wrapping and counted on the item that is taken, so a large count or a
    // stack of another item cannot pay for the exchange
    let have = ctx.count_item(FAILED_ITEM)?;
    let Some(number02) = number01.checked_mul(cost).filter(|&n| have >= i32::from(n)) else {
        return ctx.say_npc_t(11000003, 131, "Not enough 'Synthesis Failures'!$R;", CLERK);
    };
    // security: the room check uses the item that is actually given
    if !ctx.check_inventory(item, i32::from(number01))? {
        return ctx.say_npc_t(11000003, 131, "Too much luggage?$R;", CLERK);
    }
    ctx.take_item(FAILED_ITEM, number02)?;
    ctx.say_npc_t(0, 65535, &format!("Exchanged {quantity} 'Synthesis Failures'.$R;"), " ")?;
    ctx.give_item(item, number01, 0, 0)?;
    ctx.say_npc_t(0, 65535, &format!("Got {quantity} '{name}'.$R;"), " ")
}

// ---- Tonka Tailor Shop: Tailor Shop (11001046) ----------------------------------------------------------------------

/// Tailor Shop (11001046), Tonka Tailor Shop (map 30020007): shop 208.
pub const TAILOR_SHOP: EventDef = event_def(11001046, "Script.M30020007.S11001046", EventKind::Npc, tailor_shop);

fn tailor_shop(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx.select("Welcome!", "", &["Buy items", "Sell items", "Do Nothing"]).await? {
            1 => ctx.open_shop_buy(208).await,
            2 => ctx.open_shop_sell(208).await,
            _ => Ok(()),
        }
    })
}

// ---- Tonka Jewelry Store: Gem Merchant (11001047) -------------------------------------------------------------------

/// Gem Merchant (11001047), Tonka Jewelry Store (map 30021005): shop 18.
pub const GEM_MERCHANT: EventDef = event_def(11001047, "Script.M30021005.S11001047", EventKind::Npc, gem_merchant);

fn gem_merchant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx.select("Welcome!", "", &["Buy items", "Sell items", "Do Nothing"]).await? {
            1 => ctx.open_shop_buy(18).await?,
            2 => ctx.open_shop_sell(18).await?,
            _ => return Ok(()),
        }
        ctx.say(131, "Come again$R;")
    })
}

// ---- Tonka Shop: Guild Merchants (11001041, 11001042) ---------------------------------------------------------------

/// Guild Merchant (11001041), Tonka Shop (map 30060007): shop 218, the bank, the Tonka warehouse for 100 gold and
/// Token Jewels.
pub const GUILD_MERCHANT_1041: EventDef =
    event_def(11001041, "Script.M30060007.S11001041", EventKind::Npc, TONKA_GUILD_MERCHANT.on_event);

/// Guild Merchant (11001042), Tonka Shop (map 30060008): shop 218, the bank, the Tonka warehouse for 100 gold and
/// Token Jewels.
pub const GUILD_MERCHANT_1042: EventDef =
    event_def(11001042, "Script.M30060008.S11001042", EventKind::Npc, TONKA_GUILD_MERCHANT.on_event);

// ---- Tonka Residence: Cooking-Loving Shira (11001130) ---------------------------------------------------------------

const PEPPER: u32 = 10008500;
const BLACK_CAVIAR: u32 = 10026350;
const BUTTER: u32 = 10008450;
const SALT: u32 = 10045400;

/// Cooking-Loving Shira (11001130), Tonka Residence (map 30150000): trades pepper, black caviar, butter and salt for
/// four Dried Fish and a special fish.
pub const COOKING_LOVING_SHIRA: EventDef =
    event_def(11001130, "Script.M30150000.S11001130", EventKind::Npc, cooking_loving_shira);

fn cooking_loving_shira(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let ready = ctx.count_item(PEPPER)? >= 20
            && ctx.count_item(BLACK_CAVIAR)? >= 10
            && ctx.count_item(BUTTER)? >= 30
            && ctx.count_item(SALT)? >= 30;
        if !ready {
            if ctx.random(1, 2)? == 1 {
                return ctx.say(131, "Sigh......$R;There's a strange fish that likes me,$R;$Rit brings me dried fish every day,$R;I'm sick of it now and have nowhere to keep them.$R;Honestly, it's quite embarrassing.$R;");
            }
            return ctx.say(131, "Big trouble!$R;$R20 'Pepper',$R;10 'Black Caviar',$R;30 'Butter',$R;30 'Salt'$R;are all gone$R;$Roh dear, what to do?$R;");
        }
        ctx.say(131, "You came at the right time. Could you$R;$Rgive me your$R;20 'Pepper',$R;10 'Black Caviar',$R;30 'Butter',$R;30 'Salt'?$R;")?;
        if ctx.select("What now?", "", &["Don't give", "Give them"]).await? != 2 {
            return Ok(());
        }
        // security: the takes and gives are one step after the menu, so ingredients dropped meanwhile buy nothing
        let traded = ctx.exchange(
            &[(PEPPER, 20), (BLACK_CAVIAR, 10), (BUTTER, 30), (SALT, 30)],
            &[(10007400, 4), (10007450, 1)],
        )?;
        if !traded {
            return ctx.say(131, "Sorry to take your things.$R;$RBy the way, if leftovers are okay,$R;how about some 'Dried Fish'?$R;$RReduce your inventory and come back.$R;");
        }
        ctx.say(131, "Sorry to take your things.$R;$RBy the way, if leftovers are okay,$R;how about some 'Dried Fish'?$R;")?;
        ctx.play_sound(2040, false, 100, 50)?;
        ctx.say_npc(0, 131, "Got 'Dried Fish'$R;$PHm?$R;$RThis fish is special,$R;what could this be?$R;")
    })
}

// ---- Tonka Residence: Maos (11001124) -------------------------------------------------------------------------------

/// Maos (11001124), Tonka Residence (map 30150000): waits for dinner with Shira.
pub const MAOS: EventDef = event_def(11001124, "Script.M30150000.S11001124", EventKind::Npc, maos);

fn maos(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.marionette.is_some())? {
            return ctx.say(255, "The auntie here cooks pretty well,$R;$Rwhat shall we have for dinner tonight?$R;");
        }
        ctx.say(255, "Auntie, isn't dinner ready yet?$R;")?;
        ctx.say_npc(11001130, 131, "Yes, not yet.$R;")?;
        ctx.say(255, "Is that so,$R;$Rmy stomach's a bit empty...$R;hurry with the food!$R;")?;
        ctx.say_npc(11001130, 131, "All right...$R;")
    })
}

// ---- Tonka Town Hall: Steward Deputies (11001298, 11001297), Marsha (11001837) --------------------------------------

/// Adventurer Steward Deputy (11001298), Tonka Town Hall (map 30151000): explains how the Ranger Master is chosen.
pub const ADVENTURER_STEWARD_DEPUTY: EventDef =
    event_def(11001298, "Script.M30151000.S11001298", EventKind::Npc, adventurer_steward_deputy);

fn adventurer_steward_deputy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc(11001296, 190, "How do you decide on$R;the Ranger Master?$R;")?;
        ctx.say_npc(11001298, 190, "Ours is by appointment.$R;When the current master retires,$R;they appoint their successor.$R;")?;
        ctx.say_npc(11001296, 190, "Heh, that's pretty ordinary.$R;")?;
        ctx.say_npc(11001298, 190, "Yeah, well.$R;")
    })
}

/// Farmer Steward Deputy (11001297), Tonka Town Hall (map 30151000): explains the Farmer Master's rotating shift.
pub const FARMER_STEWARD_DEPUTY: EventDef =
    event_def(11001297, "Script.M30151000.S11001297", EventKind::Npc, farmer_steward_deputy);

fn farmer_steward_deputy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc(11001298, 190, "How do you decide on$R;the Farmer Master?$R;")?;
        ctx.say_npc(11001297, 190, "Ours is~ a rotating shift system~.$R;")?;
        ctx.say_npc(11001296, 190, "Rotating shift?$R;")?;
        ctx.say_npc(11001297, 190, "You see~$R;$RWe~ are farmers~.$R;We can't just~ leave~$R;the fields unattended for too long~.$R;")?;
        ctx.say(190, "But, I've only ever seen$R;that easygoing master so far......$R;")?;
        ctx.say(190, "That's~ just by chance~.$R;Just~ a co~in~ci~dence~.$R;$RUfufufu~$R;")
    })
}

/// Marsha (11001837), Tonka Town Hall (map 30151000): no dialog.
pub const MARSHA: EventDef = event_def(11001837, "Script.M30151000.S11001837", EventKind::Npc, nothing);

pub static EVENTS: &[EventDef] = &[
    GENIUS_MACHINIST,
    SHY_BOY,
    TEDDY,
    TONKA_BULLETIN_BOARD_1,
    TONKA_BULLETIN_BOARD_2,
    TONKA_EXPRESS_STAFF,
    TONKAS_MOTHER,
    TRAVELING_PINO,
    WANDERING_MERCENARY,
    WELCOME_BUNNY,
    GUN_SHOP,
    CAFE_OWNER,
    APPRAISER,
    ITEM_REFINER,
    WEAPON_SHOP_CLERK,
    ANTIQUE_SHOP_CLERK,
    TAILOR_SHOP,
    GEM_MERCHANT,
    GUILD_MERCHANT_1041,
    GUILD_MERCHANT_1042,
    COOKING_LOVING_SHIRA,
    MAOS,
    ADVENTURER_STEWARD_DEPUTY,
    FARMER_STEWARD_DEPUTY,
    MARSHA,
];
