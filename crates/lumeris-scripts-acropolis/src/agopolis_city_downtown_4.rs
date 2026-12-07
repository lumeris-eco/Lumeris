//! Agopolis Downtown: the east open-air stall, the merchant job errands of the Forgetful Old Man, the guild
//! merchants with their Token Jewel service, the item boxes and ticket machines, the Job Board's Eco-bo quest,
//! Kokkokko and the Lab Guide to the DEM Customize Room, plus idle townsfolk.

use futures::future::BoxFuture;
use lumeris_db::global::{pos_x8to16, pos_y8to16};
use lumeris_db::item::{EquipSlot, WarehousePlace};
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::{Acropolisut_01, DEMNewbie, EcoboJob, Halloween_00, JobBasic_12, TutorialStep};

/// An event whose NPC has nothing to say: the click only ends the dialog.
fn nothing(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

// ---- Downtown: East Open-Air Shop Clerk (11000006) ---------------------------------------------------------------

const EAST_CLERK: &str = "East Open-Air Shop Clerk";
const COME_BACK: &str = "Come back again next time!!$R;";
const HALLOWEEN_HATS: [u32; 14] = [
    50025800, 50024350, 50024351, 50024352, 50024353, 50024354, 50024355, 50024356, 50024357, 50024358, 50022500,
    50022600, 50022700, 50022800,
];

/// East Open-Air Shop Clerk (11000006), Downtown (map 10024000): pancake ingredient shop and wood processing.
pub const EAST_STALL_CLERK: EventDef =
    event_def(11000006, "Script.M10024000.S11000006", EventKind::Npc, east_stall_clerk);

fn east_stall_clerk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // intentional: the Halloween period flag is cleared before it is tested, so the Halloween line never shows
        let halloween = ctx.pc_mut(|pc| {
            pc.c_mask.set_flag(Halloween_00::EventActive, false);
            pc.c_mask.test_flag(Halloween_00::EventActive)
        })?;
        if halloween {
            halloween_greeting(ctx)?;
        }
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(Acropolisut_01::TalkedToEastStallClerk))? {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Acropolisut_01::TalkedToEastStallClerk, true))?;
            ctx.say_t(131, "Want to do 'Wood Processing' here?$R;$RAh, you're decorating an Airship Garden!$R;$PWhen it comes to 'Wood Processing',$R;I'm pretty confident in my skills!$R;", EAST_CLERK)?;
        }
        let opts = ["Buy something", "Sell something", "Request 'Wood Processing'", "Nothing"];
        match ctx.select("Come take a look! What would you like to do?", "", &opts).await? {
            1 => {
                if !ctx.pc_mut(|pc| pc.c_mask.test_flag(Acropolisut_01::FirstEastStallPurchase))? {
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(Acropolisut_01::FirstEastStallPurchase, true))?;
                    ctx.say_t(131, "Want to use the ingredients from our shop$R;to try making a delicious 'Pancake'?$R;$RWhat we sell here are top-quality ingredients,$R;exactly the same as the$R;'Pancake Ingredients' from specialty shops.$R;$PAfter buying 'Dough' and 'Filling',$R;add other ingredients you like,$R;and you'll have your very own 'Pancake'!$R;$PThere are 5 kinds of 'Pancake' in total.$R;$REvery one of them is incredibly tasty!!$R;", EAST_CLERK)?;
                }
                ctx.open_shop_buy(3).await?;
                ctx.say_t(131, COME_BACK, EAST_CLERK)
            }
            2 => {
                ctx.open_shop_sell(3).await?;
                ctx.say_t(131, COME_BACK, EAST_CLERK)
            }
            3 => ctx.synthese(2020, 3, false).await,
            4 => ctx.say_t(131, COME_BACK, EAST_CLERK),
            _ => Ok(()),
        }
    })
}

/// A PC wearing a Halloween hat gets the ghost-customer line.
fn halloween_greeting(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.pc_mut(|pc| pc.inventory.equipment(EquipSlot::Head).is_some_and(|i| HALLOWEEN_HATS.contains(&i.id)))? {
        ctx.say_t(131, "Ghost customers are customers too!!$R;Hurry, come take a look~!!$R;", EAST_CLERK)?;
    }
    Ok(())
}

// ---- Downtown: idle townsfolk ------------------------------------------------------------------------------------

/// Elementalist Senior (18000041), Downtown (map 10024000): no dialog.
pub const ELEMENTALIST_SENIOR: EventDef = event_def(18000041, "Script.M10024000.S18000041", EventKind::Npc, nothing);

/// Farmer Senior (18000045), Downtown (map 10024000): no dialog.
pub const FARMER_SENIOR: EventDef = event_def(18000045, "Script.M10024000.S18000045", EventKind::Npc, nothing);

/// Fickle Painter (13000157), Downtown (map 10024000): no dialog.
pub const FICKLE_PAINTER: EventDef = event_def(13000157, "Script.M10024000.S13000157", EventKind::Npc, nothing);

// ---- Downtown: Forgetful Old Man (11000080) and the merchant job errands -----------------------------------------

const OLD_MAN: &str = "Forgetful Old Man";
const NOT_YET: &str = "Ahh... haven't you gotten what I asked for yet?$R;";
const LETTER: u32 = 10043080;
const WALLET: u32 = 80002600;
const HANDKERCHIEF: u32 = 80021300;
const WAND: u32 = 80040900;
const GLASSES: u32 = 80040800;
const PANTS: u32 = 80010100;
const DENTURES: u32 = 80022000;
const MERCHANT_SEAL: u32 = 80008500;

/// Forgetful Old Man (11000080), Downtown (map 10024000): the merchant job errands, item by item, ending with the
/// Merchant's Seal.
pub const FORGETFUL_OLD_MAN: EventDef =
    event_def(11000080, "Script.M10024000.S11000080", EventKind::Npc, forgetful_old_man);

fn job12(ctx: &mut ScriptCtx, f: JobBasic_12) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| pc.c_mask.test_flag(f))
}

fn forgetful_old_man(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if job12(ctx, JobBasic_12::ChoseMerchant)? && !job12(ctx, JobBasic_12::QuestDone)? {
            return merchant_errands(ctx);
        }
        ctx.say_t(131, "What did I forget?$R;", OLD_MAN)
    })
}

/// The next open errand: each one hands over the item fetched for the old man.
fn merchant_errands(ctx: &mut ScriptCtx) -> ScriptResult {
    use JobBasic_12 as J;
    if !job12(ctx, J::DeliveredGuildMasterLetter)? {
        hand_over(ctx, J::DeliveredGuildMasterLetter, LETTER, "Handed him the 'Letter (Quest)'.$R;", "Ah! This is terrible!!$R;$PI seem to have left my wallet with my child,$R;could someone go fetch it for me?$R;", None)?;
        return Ok(());
    }
    if !job12(ctx, J::GaveOldManWallet)? {
        hand_over(ctx, J::GaveOldManWallet, WALLET, "Handed him the 'Old Man's Wallet'.$R;", "Ohh! Isn't this my wallet!$R;Did you bring it all the way back for me?$R;What a kind child you are!$R;$RWithout this, I couldn't even afford tea!$R;Thank you so much...$R;$PPhew... I didn't even notice I was sweating,$R;...wait a moment, let me wipe the sweat first...$R;$RAh!?$R;Ah! This is terrible!!$R;I left my handkerchief at my grandchild's place!$R;$RCould someone go fetch it for me?$R;", Some(NOT_YET))?;
        return Ok(());
    }
    if !job12(ctx, J::GaveOldManHandkerchief)? {
        hand_over(ctx, J::GaveOldManHandkerchief, HANDKERCHIEF, "Handed him the 'Old Man's Handkerchief'.$R;", "Ohh! Isn't this my handkerchief?$R;Did you bring it all the way back for me?$R;What a kind child you are!$R;$RWithout a handkerchief I couldn't wipe my sweat!$R;Thank you so much...$R;$PPhew... so exhausting,$R;I'm suddenly so tired.$R;$RAh!?$R;$POh no! Oh no!!$R;I think I left my magic wand at a friend's house.$R;$RCould someone go fetch it for me?$R;", Some(NOT_YET))?;
        return Ok(());
    }
    if !job12(ctx, J::GaveOldManWand)? {
        hand_over(ctx, J::GaveOldManWand, WAND, "Handed him the 'Old Man's Magic Wand'.$R;", "This is my magic wand!$R;Did you bring it back for me?$R;What a kind child you are!$R;$RIt was tough without my wand,$R;thank you so much...$R;$PPhew... now let me slowly admire the young ladies...$R;$RAh!?$R;$PThis is a disaster,$R;I think my glasses are with my subordinate!$R;$RCould someone go fetch them for me?$R;", Some(NOT_YET))?;
        return Ok(());
    }
    if !job12(ctx, J::GaveOldManGlasses)? {
        hand_over(ctx, J::GaveOldManGlasses, GLASSES, "Handed him the 'Old Man's Glasses'.$R;", "Oh! Aren't these my glasses?!$R;You went through all that trouble for me?$R;What a kind child you are!$R;$RIt was tough without my glasses,$R;thank you so much...$R;$PPhew... now there's nothing else I've forgotten, right?$R;I am such a perfect person...$R;$RAh!?$R;$PThis is a disaster,$R;my favorite pants, my daughter-in-law said she'd wash them,$R;and they're not done yet?$R;$RCould you go fetch them for me?$R;", Some(NOT_YET))?;
        return Ok(());
    }
    if !job12(ctx, J::GaveOldManPants)? {
        hand_over(ctx, J::GaveOldManPants, PANTS, "Handed him the 'Old Man's Pants'.$R;", "Ah ee oh oh oh oh oh$R;Ah oh oh ah buh buh$R;Ah buh buh buh ah buh ah buh buh$R;$ROoh oh oh oh oh oo buh buh buh?$R;Ah oh oh ah buh buh$R;$POoh ba ba oo ah ah ah$R;$ROoh oh?$R;$PBuh buh oo buh buh... oo ah oh oh$R;Ooh oh oh oh oh oo buh buh buh?$R;Ah buh buh buh ah buh ah buh buh$R;$ROo buh... buh buh... oo buh buh buh buh$R;", Some("Oo oh... oo ah oh oh oo buh buh buh oo?$R;"))?;
        return Ok(());
    }
    if !job12(ctx, J::GaveOldManDentures)? {
        return give_dentures(ctx);
    }
    if ctx.count_item(MERCHANT_SEAL)? > 0 {
        return ctx.say_t(131, "Hurry back to the Merchant Manager!$R", OLD_MAN);
    }
    Ok(())
}

/// Takes one `item` and sets `step` when the PC holds it, then the old man's lines; without the item he says
/// `missing` (when given). Returns whether the item was handed over.
fn hand_over(
    ctx: &mut ScriptCtx,
    step: JobBasic_12,
    item: u32,
    handed: &str,
    talk: &str,
    missing: Option<&str>,
) -> Result<bool, ScriptError> {
    if ctx.count_item(item)? > 0 {
        ctx.play_sound(2040, false, 100, 50)?;
        ctx.take_item(item, 1)?;
        ctx.pc_mut(|pc| pc.c_mask.set_flag(step, true))?;
        ctx.say_npc_t(0, 0, handed, " ")?;
        ctx.say_t(131, talk, OLD_MAN)?;
        return Ok(true);
    }
    if let Some(m) = missing {
        ctx.say_t(131, m, OLD_MAN)?;
    }
    Ok(false)
}

/// The last errand: the dentures for the Merchant's Seal.
fn give_dentures(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.count_item(DENTURES)? == 0 {
        return ctx.say_t(131, NOT_YET, OLD_MAN);
    }
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.take_item(DENTURES, 1)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic_12::GaveOldManDentures, true))?;
    ctx.say_npc_t(0, 0, "Handed him the 'Old Man's Dentures'.$R;", " ")?;
    ctx.say_t(131, "Ahh... thank you so much!$R;I think I have everything I need now.$R;$RBut what does it have to do with me?$R;$RThe letter from the Merchant Manager you just gave me?$R;Ha... I'd completely forgotten... let me take a look...$R;$RThis fellow dropped his seal at my house?!$R;$PWhat a careless guy...$R;$RI'm sorry to ask......$R;but could you deliver the seal to the Manager for me?$R;", OLD_MAN)?;
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.give_item(MERCHANT_SEAL, 1, 0, 0)?;
    ctx.say_npc_t(0, 0, "Obtained 'Merchant's Seal'!$R;", " ")
}

/// Gift Porter (13000024), Downtown (map 10024000): no dialog.
pub const GIFT_PORTER: EventDef = event_def(13000024, "Script.M10024000.S13000024", EventKind::Npc, nothing);

/// Graffiti Machine (12001009), Downtown (map 10024000): no dialog.
pub const GRAFFITI_MACHINE: EventDef = event_def(12001009, "Script.M10024000.S12001009", EventKind::Npc, nothing);

/// Old Man's Grandchild (11000082), Downtown (map 10024000): hands out the old man's handkerchief during the merchant
/// errands.
pub const GRANDPAS_GRANDCHILD: EventDef =
    event_def(11000082, "Script.M10024000.S11000082", EventKind::Npc, grandpas_grandchild);

fn grandpas_grandchild(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        const CHILD: &str = "Old Man's Grandchild";
        let errand = job12(ctx, JobBasic_12::GaveOldManWallet)? && !job12(ctx, JobBasic_12::GaveOldManHandkerchief)?;
        if !errand {
            return ctx.say_t(181, "Ah... I wish I could go and play.$R;", CHILD);
        }
        if ctx.count_item(HANDKERCHIEF)? != 0 {
            return ctx.say_t(181, "Hurry back to grandpa!$R;", CHILD);
        }
        ctx.say_t(181, "Looking for grandpa's handkerchief?$R;$PHere! It's right here.$R;Please give this handkerchief back to grandpa!$R;", CHILD)?;
        ctx.play_sound(2030, false, 100, 50)?;
        // gift: quest item, only during the handkerchief errand and only while the PC holds none
        ctx.give_item(HANDKERCHIEF, 1, 0, 0)?;
        ctx.say_npc_t(0, 0, "Obtained 'Old Man's Handkerchief'!$R;", " ")
    })
}

/// Old Man's Subordinate (11000084), Downtown (map 10024000): hands out the old man's glasses during the merchant
/// errands.
pub const GRANDPAS_SUBORDINATE: EventDef =
    event_def(11000084, "Script.M10024000.S11000084", EventKind::Npc, grandpas_subordinate);

fn grandpas_subordinate(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        const SUBORDINATE: &str = "Old Man's Subordinate";
        let errand = job12(ctx, JobBasic_12::GaveOldManWand)? && !job12(ctx, JobBasic_12::GaveOldManGlasses)?;
        if !errand {
            return ctx.say_t(131, "...I'm on a top secret mission!!$R;", SUBORDINATE);
        }
        if ctx.count_item(GLASSES)? != 0 {
            return ctx.say_t(181, "Hurry back to the old man!$R;", SUBORDINATE);
        }
        ctx.say_t(181, "There's an old man looking for his glasses?$R;$PIs it the old man in front of the \"Tavern\"?$R;$RIf so, here they are!$R;Please give them back to him!$R;", SUBORDINATE)?;
        ctx.play_sound(2030, false, 100, 50)?;
        // gift: quest item, only during the glasses errand and only while the PC holds none
        ctx.give_item(GLASSES, 1, 0, 0)?;
        ctx.say_npc_t(0, 0, "Obtained 'Old Man's Glasses'!$R;", " ")
    })
}

// ---- Downtown: Guide Robots --------------------------------------------------------------------------------------

/// Guide Robot (11000338), Downtown (map 10024000): no dialog.
pub const GUIDE_ROBOT_338: EventDef = event_def(11000338, "Script.M10024000.S11000338", EventKind::Npc, nothing);

/// Guide Robot (11000340), Downtown (map 10024000): no dialog.
pub const GUIDE_ROBOT_340: EventDef = event_def(11000340, "Script.M10024000.S11000340", EventKind::Npc, nothing);

/// Guide Robot (11000341), Downtown (map 10024000): no dialog.
pub const GUIDE_ROBOT_341: EventDef = event_def(11000341, "Script.M10024000.S11000341", EventKind::Npc, nothing);

/// Guide Robot (11000367), Downtown (map 10024000): no dialog.
pub const GUIDE_ROBOT_367: EventDef = event_def(11000367, "Script.M10024000.S11000367", EventKind::Npc, nothing);

/// Guide Robot (11000368), Downtown (map 10024000): no dialog.
pub const GUIDE_ROBOT_368: EventDef = event_def(11000368, "Script.M10024000.S11000368", EventKind::Npc, nothing);

// ---- Downtown: Guild Merchants (11000055, 11000619) --------------------------------------------------------------

const MERCHANT: &str = "Guild Merchant";
pub use lumeris_scripts::bases::TOKEN_JEWEL;
/// Shop 1, a free warehouse in Acropolis.
const MERCHANT_SHOP: u32 = 1;
const WARE_FEE: i64 = 0;

/// Guild Merchant (11000055), Downtown (map 10024000): shop, bank, free warehouse and the Token Jewel service.
pub const GUILD_MERCHANT_55: EventDef =
    event_def(11000055, "Script.M10024000.S11000055", EventKind::Npc, guild_merchant);

/// Guild Merchant (11000619), Downtown (map 10024000): shop, bank, free warehouse and the Token Jewel service.
pub const GUILD_MERCHANT_619: EventDef =
    event_def(11000619, "Script.M10024000.S11000619", EventKind::Npc, guild_merchant);

fn guild_merchant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let fee = if WARE_FEE > 0 { format!("{WARE_FEE} gold") } else { "free".to_owned() };
        let ware = format!("Use warehouse ({fee})");
        let opts = ["Buy", "Sell", "Bank deposit", "Bank withdraw", &ware, "'Token Jewel' service", "Nothing"];
        match ctx.select("What would you like to do?", "", &opts).await? {
            1 => ctx.open_shop_buy(MERCHANT_SHOP).await?,
            2 => ctx.open_shop_sell(MERCHANT_SHOP).await?,
            3 => ctx.bank(true).await?,
            4 => ctx.bank(false).await?,
            5 => {
                let paid = ctx.pc_mut(|pc| {
                    if pc.gold() < WARE_FEE {
                        return false;
                    }
                    pc.set_gold(pc.gold() - WARE_FEE);
                    true
                })?;
                if paid {
                    ctx.open_ware_house(WarehousePlace::Acropolis).await?;
                } else {
                    ctx.say_t(131, "Not enough funds!$R;", MERCHANT)?;
                }
            }
            6 => lumeris_scripts::bases::token_jewel_service(ctx).await?,
            _ => {}
        }
        ctx.say_t(131, "Welcome back next time!$R;", MERCHANT)
    })
}

// ---- Downtown: Item Boxes (12001008, 12001010, 12001011) ---------------------------------------------------------

pub const COPPER_MEDAL: u32 = 10009500;
pub const EMIL_MEDAL: u32 = 10009550;

/// Item Box (12001008), Downtown (map 10024000): a Copper or Emil Medal buys one treasure draw.
pub const ITEM_BOX: EventDef = event_def(12001008, "Script.M10024000.S12001008", EventKind::Npc, item_box);

fn item_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.play_sound(2559, false, 100, 50)?;
        ctx.say_npc(0, 131, "What amazing items might be inside?$R;What an exciting Item Box!$R;")?;
        match ctx.select("Which medal will you put in?", "", &["Copper Medal", "Emil Medal", "Not interested"]).await? {
            1 => pull_handle(ctx, COPPER_MEDAL, "Which handle will you pull?", "No Copper Medal$R;").await,
            2 => pull_handle(ctx, EMIL_MEDAL, "What kind of handle?", "No Emil Medal$R;").await,
            _ => Ok(()),
        }
    })
}

/// One medal for one draw from the handle's treasure group.
async fn pull_handle(ctx: &mut ScriptCtx, medal: u32, title: &str, none: &str) -> ScriptResult {
    if ctx.count_item(medal)? < 1 {
        return ctx.say_npc(0, 131, none);
    }
    ctx.play_sound(2060, false, 100, 50)?;
    let group = match ctx.select(title, "", &["'Cute'", "'Cool'", "'Practical'"]).await? {
        1 => "COPPER_D1",
        2 => "COPPER_D2",
        3 => "COPPER_D3",
        _ => return Ok(()),
    };
    ctx.play_sound(2429, false, 100, 50)?;
    ctx.wait(1000)?;
    // security: the medal is taken before the draw, and the take fails when it left the bag during the menu
    ctx.take_item(medal, 1)?;
    ctx.give_random_treasure(group)?;
    ctx.say_npc(0, 131, "Item obtained!$R;")
}

/// Item Box (12001010), Downtown (map 10024000): badge item box, not in service.
pub const BADGE_BOX_1010: EventDef = event_def(12001010, "Script.M10024000.S12001010", EventKind::Npc, badge_box);

/// Item Box (12001011), Downtown (map 10024000): badge item box, not in service.
pub const BADGE_BOX_1011: EventDef = event_def(12001011, "Script.M10024000.S12001011", EventKind::Npc, badge_box);

/// The badge item box offers the Emil and Bronze Badge slots; neither gives anything.
fn badge_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.play_sound(2559, false, 100, 50)?;
        ctx.say_npc_t(0, 65535, "What amazing item could it be?$R;What an exciting item box!$R;", " ")?;
        match ctx.select("Which badge to insert?", "", &["Emil Badge", "Bronze Badge", "Not interested"]).await? {
            1 => {
                ctx.say_npc_t(0, 65535, "Not yet implemented$R;", " ")?;
                ctx.say_npc_t(0, 65535, "No Bronze Badge!$R;", " ")
            }
            2 => {
                ctx.say_npc_t(0, 65535, "Not yet implemented$R;", " ")?;
                ctx.say_npc_t(0, 65535, "No Emil Badge!$R;", " ")
            }
            _ => Ok(()),
        }
    })
}

// ---- Downtown: Item Ticket Exchange Machines (12001020-12001023) -------------------------------------------------

/// Item Ticket Exchange Machine (12001020), Downtown (map 10024000): instructions only; no exchange.
pub const TICKET_EXCHANGER_1020: EventDef =
    event_def(12001020, "Script.M10024000.S12001020", EventKind::Npc, ticket_exchanger);

/// Item Ticket Exchange Machine (12001021), Downtown (map 10024000): instructions only; no exchange.
pub const TICKET_EXCHANGER_1021: EventDef =
    event_def(12001021, "Script.M10024000.S12001021", EventKind::Npc, ticket_exchanger);

/// Item Ticket Exchange Machine (12001022), Downtown (map 10024000): instructions only; no exchange.
pub const TICKET_EXCHANGER_1022: EventDef =
    event_def(12001022, "Script.M10024000.S12001022", EventKind::Npc, ticket_exchanger);

/// Item Ticket Exchange Machine (12001023), Downtown (map 10024000): instructions only; no exchange.
pub const TICKET_EXCHANGER_1023: EventDef =
    event_def(12001023, "Script.M10024000.S12001023", EventKind::Npc, ticket_exchanger);

fn ticket_exchanger(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.play_sound(2559, false, 100, 50)?;
        match ctx.select("Welcome", "", &["Exchange Item Ticket", "View Instructions", "Nothing"]).await? {
            1 => {
                ctx.say_npc_t(0, 65535, "Wait a moment!$R;Before exchanging, please confirm$R;weight/volume/quantity carried,$R;exchange in the lightest state possible.$R;$RItems that cannot be received because$R;weight/volume/quantity exceeds the limit$R;will NOT have their item tickets restored,$R;please be careful!$R;", " ")?;
                ctx.say_npc_t(0, 65535, "Not yet implemented$R;", " ")?;
                ctx.say_npc_t(0, 65535, "Incorrect number entered!$R;$RPlease enter the number again.$R;", " ")
            }
            2 => ctx.say_npc_t(0, 65535, "The 'Item Ticket Exchange Machine' uses 'Item Tickets'$R;to exchange for the items written on them.$R;$PInsert the item ticket you have$R;into the red arrow slot above,$R;being careful not to bend it.$R;$PThen enter the 'number' printed on the ticket,$R;and finally collect your item$R;from the glass box inside the machine.$R;", " "),
            _ => Ok(()),
        }
    })
}

/// Jade (11001173), Downtown (map 10024000): no dialog.
pub const JADE: EventDef = event_def(11001173, "Script.M10024000.S11001173", EventKind::Npc, nothing);

// ---- Downtown: Job Board (18002358) ------------------------------------------------------------------------------

const BOARD: &str = "Job Board";
pub const INVITATION_ECOBO: u32 = 10048020;
pub const PARTNER_ECOBO: u32 = 10164000;
pub const WORK_STRING: u32 = 10024000;
pub const WORK_SILK: u32 = 10024001;
const NEED_STRING: u16 = 10;
const NEED_SILK: u16 = 10;

/// Job Board (18002358), Downtown (map 10024000): the Eco-bo and Alma job, String and Tarantula Silk for the Eco-bo
/// Alma partner.
pub const JOB_BOARD: EventDef = event_def(18002358, "Script.M10024000.S18002358", EventKind::Npc, job_board);

fn job_board(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (done, started) =
            ctx.pc_mut(|pc| (pc.c_mask.test_flag(EcoboJob::QuestComplete), pc.c_mask.test_flag(EcoboJob::QuestStarted)))?;
        if done {
            return ctx.say_t(131, "- Job Bulletin Board -$R;$R'Thanks for helping out before!'$R;'Eco-bo and Alma are doing great.'$R;", BOARD);
        }
        if started {
            return turn_in_work(ctx);
        }
        offer_job(ctx).await
    })
}

/// Introduces the job and hands out the invitation.
async fn offer_job(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "- Job Bulletin Board -$R;$RWANTED: someone to lend a hand to$R;'Eco-bo' and 'Alma'.$R;$PThey are looking for a reliable partner.$R;Take the job and you may earn a friend for life.$R;", BOARD)?;
    if ctx.select("Take the job for Eco-bo & Alma?", "", &["Accept the job", "Maybe later"]).await? != 1 {
        return Ok(());
    }
    if ctx.item_free_slot_count()? < 1 {
        return ctx.say_t(131, "Make some room in your bag first,$R;then take the invitation.$R;", BOARD);
    }
    // security: the started flag is read again after the menu, so a second open menu cannot hand out another
    if ctx.pc_mut(|pc| pc.c_mask.test_flag(EcoboJob::QuestStarted))? {
        return Ok(());
    }
    ctx.play_sound(2040, false, 100, 50)?;
    // gift: the invitation is given once, guarded by the started flag set right after it
    ctx.give_item(INVITATION_ECOBO, 1, 0, 0)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(EcoboJob::QuestStarted, true))?;
    ctx.say_npc_t(0, 0, "Obtained 'Invitation to Work (Eco-kun)'!$R;", " ")?;
    ctx.say_t(131, &format!("Here is your invitation.$R;$PEco-bo and Alma need work materials:$R;- String x{NEED_STRING}$R;- Tarantula Silk x{NEED_SILK}$R;$RBring them back here once you have them.$R;"), BOARD)
}

/// Takes the work materials and the invitation for the partner.
fn turn_in_work(ctx: &mut ScriptCtx) -> ScriptResult {
    let have_string = ctx.count_item(WORK_STRING)?;
    let have_silk = ctx.count_item(WORK_SILK)?;
    if have_string < i32::from(NEED_STRING) || have_silk < i32::from(NEED_SILK) {
        return ctx.say_t(131, &format!("Eco-bo and Alma are still waiting.$R;$PStill needed:$R;- String {have_string}/{NEED_STRING}$R;- Tarantula Silk {have_silk}/{NEED_SILK}$R;"), BOARD);
    }
    if ctx.item_free_slot_count()? < 1 {
        return ctx.say_t(131, "You finished the work!$R;$RBut your bag is full —$R;make room to receive your partner.$R;", BOARD);
    }
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.take_item(WORK_STRING, NEED_STRING)?;
    ctx.take_item(WORK_SILK, NEED_SILK)?;
    // intentional: the invitation is taken when held; the materials alone complete the job
    if ctx.count_item(INVITATION_ECOBO)? > 0 {
        ctx.take_item(INVITATION_ECOBO, 1)?;
    }
    ctx.say_npc_t(0, 0, "Handed over the work materials.$R;", " ")?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(EcoboJob::QuestComplete, true))?;
    ctx.give_item(PARTNER_ECOBO, 1, 0, 0)?;
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.say_npc_t(0, 0, "Obtained the partner 'Eco-bo Alma'!$R;", " ")?;
    ctx.say_t(131, "Wonderful work!$R;$PEco-bo and Alma want to travel with you now.$R;Equip 'Eco-bo Alma' to bring your new partner along.$R;$RThank you for your help!$R;", BOARD)
}

/// Knight Senior (18000037), Downtown (map 10024000): no dialog.
pub const KNIGHT_SENIOR: EventDef = event_def(18000037, "Script.M10024000.S18000037", EventKind::Npc, nothing);

// ---- Downtown: Kokkokko (18001602) -------------------------------------------------------------------------------

/// Kokkokko (18001602), Downtown (map 10024000): tutorial guide that points to Baruru on East Akronia Plains.
pub const KOKKOKKO: EventDef = event_def(18001602, "Script.M10024000.S18001602", EventKind::Npc, kokkokko);

fn kokkokko(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(TutorialStep::Step5Done))? {
            return ctx.say_t(131, "Kokkokkokko!$R;$RYou did a great job!$R;", "Kokkokko");
        }
        ctx.say_t(131, "Kokkokkokko!$R;$RI'm Kokkokko!$R;$PBaruru is waiting for you$R;at East Akronia Plains!$R;$PGO GO GO!$R;", "Kokkokko")?;
        ctx.navigate(0, 0)
    })
}

// ---- Downtown: Lab Guide (18000146) ------------------------------------------------------------------------------

const LAB_GUIDE_NAME: &str = "Lab Guide";
/// The DEM Customize Room template map.
pub const DEM_CUSTOMIZE_TEMPLATE: i32 = 50072000;

/// Lab Guide (18000146), Downtown (map 10024000): opens a private DEM Customize Room instance and warps the PC into it.
pub const LAB_GUIDE: EventDef = event_def(18000146, "Script.M10024000.S18000146", EventKind::Npc, lab_guide);

fn lab_guide(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "BZZT  BZZT$R;WE  ARE$R;ELEKITER LABORATORY$R;GUIDE.$R;$RWE ARE  CURRENTLY GUIDING$R;ADVENTURERS  TO THE$R;LABORATORY.$R;", LAB_GUIDE_NAME)?;
        ctx.say_t(131, "WILL YOU HEAD TO THE$R;ELEKITER LABORATORY?$R;", LAB_GUIDE_NAME)?;
        let opts = ["Go to \"Elekiter Lab\"", "Go to \"DEM Customize Room\"", "Not now"];
        // intentional: only the Customize Room choice does anything
        if ctx.select("To the Elekiter Lab...", "", &opts).await? != 2 {
            return Ok(());
        }
        ctx.say_t(131, "ONE  PERSON  GUIDED$R;", LAB_GUIDE_NAME)?;
        ctx.say_npc_t(0, 65535, "(The manhole cover$R; at the foot of the Elekiter$R; suddenly burst open with great force)$R;", " ")?;
        let map = lumeris_scripts::bases::renew_instance(ctx, "DEM_Customize_Map", DEM_CUSTOMIZE_TEMPLATE, 10023100, 250, 132)?;
        ctx.pc_mut(|pc| pc.c_mask.set_flag(DEMNewbie::MetLabGuide, true))?;
        // the tiles convert with the live instance's size: an instance id has no map data entry of its own
        let map = map as u32;
        match ctx.with(|w, _| w.maps.get(&map).map(|m| (m.info.width, m.info.height)))? {
            Some((width, height)) => ctx.warp_pos(map, pos_x8to16(13, width), pos_y8to16(11, height)),
            None => Ok(()),
        }
    })
}

pub static EVENTS: &[EventDef] = &[
    EAST_STALL_CLERK,
    ELEMENTALIST_SENIOR,
    FARMER_SENIOR,
    FICKLE_PAINTER,
    FORGETFUL_OLD_MAN,
    GIFT_PORTER,
    GRAFFITI_MACHINE,
    GRANDPAS_GRANDCHILD,
    GRANDPAS_SUBORDINATE,
    GUIDE_ROBOT_338,
    GUIDE_ROBOT_340,
    GUIDE_ROBOT_341,
    GUIDE_ROBOT_367,
    GUIDE_ROBOT_368,
    GUILD_MERCHANT_55,
    GUILD_MERCHANT_619,
    ITEM_BOX,
    BADGE_BOX_1010,
    BADGE_BOX_1011,
    TICKET_EXCHANGER_1020,
    TICKET_EXCHANGER_1021,
    TICKET_EXCHANGER_1022,
    TICKET_EXCHANGER_1023,
    JADE,
    JOB_BOARD,
    KNIGHT_SENIOR,
    KOKKOKKO,
    LAB_GUIDE,
];
