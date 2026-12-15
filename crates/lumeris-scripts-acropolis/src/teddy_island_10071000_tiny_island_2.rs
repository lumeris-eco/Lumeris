//! Tiny Island (map 10071000): the Guild Merchant, the shower crew, the food stalls, Lakeside Tita, the Magic
//! Stylist, the fox children of the fireworks festival and idle islanders.

use futures::future::BoxFuture;
use lumeris_db::data::gd;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::{Hanabi1, Tinyis_Land_01};

/// An event whose NPC has nothing to say: the click only ends the dialog.
fn nothing(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

// ---- Tiny Island: Guild Merchant (11000734) -----------------------------------------------------------------------

const GUILD_MERCHANT_ID: u32 = 11000734;
const MERCHANT: &str = "Guild Merchant";

/// Guild Merchant (11000734), Tiny Island (map 10071000): an introduction on the first visit, then shop 148.
pub const GUILD_MERCHANT: EventDef = event_def(
    GUILD_MERCHANT_ID,
    "Script.M10071000.S11000734",
    EventKind::Npc,
    guild_merchant,
);

fn guild_merchant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let talked = ctx.pc_mut(|pc| pc.c_mask.test_flag(Tinyis_Land_01::TalkedToGuildMerchant))?;
        if !talked {
            merchant_first_talk(ctx)?;
        }
        ctx.say_npc_t(GUILD_MERCHANT_ID, 131, "Welcome!!$R;", MERCHANT)?;
        match ctx
            .select("Welcome!!", "", &["Buy items", "Sell items", "Do Nothing"])
            .await?
        {
            1 => ctx.open_shop_buy(148).await,
            2 => ctx.open_shop_sell(148).await,
            _ => Ok(()),
        }
    })
}

/// The merchant's story of the storm and the Flying Garden, told once.
fn merchant_first_talk(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Tinyis_Land_01::TalkedToGuildMerchant, true))?;
    ctx.say_npc_t(GUILD_MERCHANT_ID, 131, "Hello,$R;I'm a 'Guild Merchant' belonging to the 'Merchant Guild'!$R;$RI sell things to adventurers.$R;$PI heard there's a good place to do business here,$R;so I rode the Flying Garden to this island.$R;$PMerchants can go anywhere$R;as long as business is good.$R;$RHaha!!$R;", MERCHANT)?;
    ctx.say_npc_t(GUILD_MERCHANT_ID, 131, "What? What is a 'Flying Garden'?$R;$RAs the name suggests, 'Flying Garden'$R;means a 'Garden' that flies into the sky.$R;$PWe merchants mainly use it to transport goods.$R;$RBut it can also be used to grow crops,$R;or fitted with large sails to travel around.$R;$PRecently,$R;it's popular to build your own 'house'$R;on the garden.$R;$PYou should hurry and get one too.$R;", MERCHANT)?;
    ctx.say_npc_t(GUILD_MERCHANT_ID, 131, "Oh, I've been rambling.$R;$RDuring the flight, we ran into a storm,$R;I lost consciousness,$R;and when I woke up, I was on this island.$R;$PTo reduce the goods on the 'Flying Garden',$R;everything is on sale now.$R;$RPlease come visit!!$R;", MERCHANT)?;
    ctx.say_npc_t(GUILD_MERCHANT_ID, 131, "If you don't have enough money,$R;you can collect various items on this island$R;and sell them to me.$R;$RI'll give you a good price.$R;", MERCHANT)
}

// ---- Tiny Island: idle islanders ----------------------------------------------------------------------------------

/// Gurudo (11001240), Tiny Island (map 10071000): no dialog.
pub const GURUDO: EventDef = event_def(11001240, "Script.M10071000.S11001240", EventKind::Npc, nothing);

/// Homesick Boy (11001245), Tiny Island (map 10071000): no dialog.
pub const HOMESICK_BOY: EventDef = event_def(11001245, "Script.M10071000.S11001245", EventKind::Npc, nothing);

// ---- Tiny Island: Hot Wind Manager (13000120) ---------------------------------------------------------------------

/// Hot Wind Manager (13000120), Tiny Island (map 10071000): the shower, warm air and wind show.
pub const HOT_WIND_MANAGER: EventDef =
    event_def(13000120, "Script.M10071000.S13000120", EventKind::Npc, hot_wind_manager);

fn hot_wind_manager(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(
            13000123,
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

        ctx.say_t(65535, "Let's warm up that wet body.$R;", "Hot Wind Manager")?;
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

        ctx.say_npc_t(13000123, 65535, "All done!$R;", "Marionette Three Sisters")
    })
}

/// Hunting Goddess (13000131), Tiny Island (map 10071000): no dialog.
pub const HUNTING_GODDESS: EventDef = event_def(13000131, "Script.M10071000.S13000131", EventKind::Npc, nothing);

/// Imp Boy (11001247), Tiny Island (map 10071000): no dialog.
pub const IMP_BOY: EventDef = event_def(11001247, "Script.M10071000.S11001247", EventKind::Npc, nothing);

// ---- Tiny Island: Puppy Park ----------------------------------------------------------------------------------------

/// Effect of the puppies running around the park.
const PUPPY_EFFECT: u32 = 4516;

/// Imp Gabriel (11000722), Tiny Island (map 10071000): one line and two playing puppies.
pub const IMP_GABRIEL: EventDef = event_def(11000722, "Script.M10071000.S11000722", EventKind::Npc, imp_gabriel);

fn imp_gabriel(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(11000722, 131, "The puppy looks really happy!$R;", "Imp Gabri")?;
        ctx.show_effect_on(10009, PUPPY_EFFECT)?;
        ctx.show_effect_on(10011, PUPPY_EFFECT)
    })
}

// ---- Tiny Island: one-line NPCs -------------------------------------------------------------------------------------

/// Item Refiner (11000736), Tiny Island (map 10071000): one line about the merchant's Flying Garden.
pub const ITEM_REFINER: EventDef = event_def(11000736, "Script.M10071000.S11000736", EventKind::Npc, item_refiner);

fn item_refiner(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(11000736, 131, "So you have trouble?$R;I told you to borrow the merchant's Flying Garden,$R;why did you make it like this?$R;", "Item Refiner")
    })
}

/// Item Ticket Exchanger (12001061), Tiny Island (map 10071000): a broken machine.
pub const ITEM_TICKET_EXCHANGER: EventDef = event_def(
    12001061,
    "Script.M10071000.S12001061",
    EventKind::Npc,
    item_ticket_exchanger,
);

fn item_ticket_exchanger(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(
            0,
            0,
            "Malfunction.$R;$P...$R;Looking carefully,$R;you can see scorch marks.$R;",
            " ",
        )
    })
}

// ---- Tiny Island: food stalls -------------------------------------------------------------------------------------

/// Jumbo Okonomiyaki Shop (13000251), Tiny Island (map 10071000): a sales pitch, then shop 259.
pub const JUMBO_OKONOMIYAKI_SHOP: EventDef = event_def(
    13000251,
    "Script.M10071000.S13000251",
    EventKind::Npc,
    jumbo_okonomiyaki_shop,
);

fn jumbo_okonomiyaki_shop(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "Great taste and big portions,$R;absolutely the best deal okonomiyaki!$R;$RThere's no time to be eating$R;those tiny ones next door!$R;", "Jumbo Okonomiyaki Stand")?;
        ctx.open_shop_buy(259).await
    })
}

/// Jumbo Takoyaki Shop (13000241), Tiny Island (map 10071000): a sales pitch, then shop 252.
pub const JUMBO_TAKOYAKI_SHOP: EventDef = event_def(
    13000241,
    "Script.M10071000.S13000241",
    EventKind::Npc,
    jumbo_takoyaki_shop,
);

fn jumbo_takoyaki_shop(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "Jumbo and cool takoyaki!$R;Of course, the taste is the best in the world!$R;The only flaw is that it's cold!$R;", "Jumbo Takoyaki Stand")?;
        ctx.open_shop_buy(252).await
    })
}

/// Kumajiro (13000129), Tiny Island (map 10071000): no dialog.
pub const KUMAJIRO: EventDef = event_def(13000129, "Script.M10071000.S13000129", EventKind::Npc, nothing);

// ---- Tiny Island: Lakeside Weiwei (11000725) ------------------------------------------------------------------------

const LAKESIDE_ID: u32 = 11000725;
const TITA: &str = "Lakeside Tita";
const BACK_TO_ACROPOLIS: &str = "If you want to return to \"Acropolis\",$R;ask the cute \"Teddy\" on the coast!$R;$RI told him I want to go back,$R;but he said it's still too early for me.$R;";

/// Lakeside Weiwei (11000725), Tiny Island (map 10071000): Tita's story on the first visit, then a hint on the way
/// back to Acropolis.
pub const LAKESIDE_WEIWEI: EventDef = event_def(
    LAKESIDE_ID,
    "Script.M10071000.S11000725",
    EventKind::Npc,
    lakeside_weiwei,
);

fn lakeside_weiwei(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if lumeris_scripts_quests::main_story::hook(ctx).await? {
            return Ok(());
        }
        let talked = ctx.pc_mut(|pc| pc.c_mask.test_flag(Tinyis_Land_01::TalkedToLakesideWeiwei))?;
        if !talked {
            return lakeside_first_talk(ctx);
        }
        ctx.say_npc_t(LAKESIDE_ID, 131, BACK_TO_ACROPOLIS, TITA)
    })
}

/// Tita introduces the lake, herself and Emir, told once.
fn lakeside_first_talk(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Tinyis_Land_01::TalkedToLakesideWeiwei, true))?;
    ctx.say_npc_t(LAKESIDE_ID, 131, "This lake is called \"Lake Yundinni\".$R;$RThe source of Lake Yundinni$R;is a very sacred place!$R;$PThe Yundinni clan$R;are the natives living in this world,$R;and are the race most similar$R;to us Tedanians or Dominions!$R;$PHowever, they have no emotions,$R;but possess eternal life.$R;$RBut if they have human emotions,$R;they gain love and joy,$R;but also the sadness of death.$R;", TITA)?;
    ctx.say_npc_t(LAKESIDE_ID, 131, "I'm sorry,$R;I didn't greet you sooner.$R;$PMy name is \"Tita\".$R;$RI am the great angel of the third Tedania tribe.$R;$PDue to certain circumstances,$R;I came to this mysterious island.$R;$RMy real body is left in the original world,$R;I didn't bring it here.$R;", TITA)?;
    ctx.say_npc_t(LAKESIDE_ID, 131, "Oh?$R;$RHave we met somewhere?$R;That's right! Probably in your dream.$R;$PI'm sorry about then,$R;for disturbing your rest.$R;$RDo you know,$R;the dreams of all living things$R;are connected.$R;", TITA)?;
    ctx.say_npc_t(LAKESIDE_ID, 131, BACK_TO_ACROPOLIS, TITA)?;
    ctx.say_npc_t(LAKESIDE_ID, 131, "...!!$R;Oh?!$R;You've met \"Emir\"?$R;$R\"Emir\"...$R;How is \"Emir\" doing?$R;$PIs that so? That's good then.$R;$P\"Emir\" and I are companions on adventures.$R;$PI keep causing trouble for Emir!$R;$R\"Emir\" took a fatal blow$R;to save me in the \"Frozen Cave\".$R;$RHe lost his life...$R;$PI gave all my power$R;to save \"Emir\".$R;$RBut I have no regrets,$R;he is a very important person to me.$R;$PHowever, I'm worried about my brother,$R;my brother doesn't really like \"Emir\".$R;$RIt seems a bit harsh.$R;", TITA)
}

/// Lucky Maos (13000119), Tiny Island (map 10071000): asks for water.
pub const LUCKY_MAOS: EventDef = event_def(13000119, "Script.M10071000.S13000119", EventKind::Npc, lucky_maos);

fn lucky_maos(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_t(65535, "...W-water!$R;", "Lucky Maos") })
}

// ---- Tiny Island: Magic Stylist (11003341) --------------------------------------------------------------------------

const STYLIST_ID: u32 = 11003341;
const STYLIST: &str = "Magic Stylist";

/// Magic Stylist (11003341), Tiny Island (map 10071000): trades a hair salon introduction letter for one of its
/// hairstyles, and puts a partner dressed in a costume back in its own look (a returnable costume comes back).
pub const MAGIC_STYLIST: EventDef = event_def(STYLIST_ID, "Script.M10071000.S11003341", EventKind::Npc, magic_stylist);

/// Partner costumes the Stylist takes off and hands back.
const RETURNED_COSTUMES: &[u32] = &[
    10128001, 10128401, 10128701, 10130301, 10131601, 10131901, 10132501, 10133101, 10136301, 10136701, 10164001,
    10164002, 10175400,
];
/// Partner looks the Stylist takes off without handing anything back (the item is used up): Moonstone, Glasses.
const REVERTED_COSTUMES: &[u32] = &[10166901, 10167201];

/// Offers to put a dressed-up partner back in its own look. True when the player chose it (the dialog is done).
async fn stylist_partner_costume(ctx: &mut ScriptCtx) -> Result<bool, lumeris_map_core::script::ScriptError> {
    let items = &gd().items.items;
    let pict = |id: u32| items.get(id).map_or(0, |d| d.pet_id);
    let Some((_, cur)) = ctx.partner_look()?.filter(|l| l.1 != 0) else { return Ok(false) };
    let back = RETURNED_COSTUMES.iter().copied().find(|&i| pict(i) == cur);
    if back.is_none() && !REVERTED_COSTUMES.iter().any(|&i| pict(i) == cur) {
        return Ok(false);
    }
    if ctx.select("What can I do for you?", "", &["Change my partner's look back", "A new hairstyle"]).await? != 1 {
        return Ok(false);
    }
    // security: the costume comes back only once the look really went back
    if ctx.clear_partner_look()? != Some(cur) {
        return Ok(true);
    }
    if let Some(item) = back {
        // gift: the costume taken off the partner just now goes back to the bag
        ctx.give_item(item, 1, 0, 0)?;
    }
    ctx.show_effect(4112)?;
    ctx.say_npc_t(STYLIST_ID, 131, "All done!$R;Your partner is back to its usual look.$R;", STYLIST)?;
    Ok(true)
}

fn magic_stylist(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if stylist_partner_costume(ctx).await? {
            return Ok(());
        }
        let (marionette, hair) = ctx.pc_mut(|pc| (pc.marionette.is_some(), pc.hair_style()))?;
        if marionette {
            return ctx.say_npc_t(
                STYLIST_ID,
                131,
                "Please release your marionette first,$R;then come back and see me!$R;",
                STYLIST,
            );
        }
        if hair == 10 {
            return ctx.say_npc_t(
                STYLIST_ID,
                131,
                "Aww, what a shame!$R;$RYour hair is hidden under that hat,$R;come back when you take it off!$R;",
                STYLIST,
            );
        }
        let tickets = ctx.get_hair_list()?;
        ctx.say_npc_t(STYLIST_ID, 131, "Welcome to the Magic Stylist!$R;$RWith a hair salon introduction letter,$R;I can give you any hairstyle you like.$R;", STYLIST)?;
        if tickets.is_empty() {
            return ctx.say_npc_t(STYLIST_ID, 131, "Oh? You don't seem to have$R;any introduction letters with you.$R;$RBring one and come see me again!$R;", STYLIST);
        }

        let items = &gd().items.items;
        let mut names = vec!["Don't use one"];
        names.extend(tickets.iter().map(|&id| items.get(id).map_or("", |d| d.name.as_str())));
        let selected = ctx
            .select("Which introduction letter would you like to use?", "", &names)
            .await?;
        let Some(&ticket) = tickets
            .get(usize::from(selected).wrapping_sub(2))
            .filter(|_| selected > 1)
        else {
            return stylist_cancel(ctx);
        };

        let styles = ctx.get_hair_styles(ticket)?;
        if styles.is_empty() {
            return ctx.say_npc_t(
                STYLIST_ID,
                131,
                "Hmm... I can't make any hairstyle$R;for you with that letter right now.$R;",
                STYLIST,
            );
        }
        let mut opts = vec!["Never mind"];
        opts.extend(styles.iter().map(|s| s.name.as_str()));
        let selected = ctx.select("Which hairstyle would you like?", "", &opts).await?;
        let Some(chosen) = styles
            .get(usize::from(selected).wrapping_sub(2))
            .filter(|_| selected > 1)
        else {
            return stylist_cancel(ctx);
        };

        if !chosen.say_before.is_empty() {
            ctx.say_npc_t(STYLIST_ID, 131, &chosen.say_before, STYLIST)?;
        }
        match ctx
            .select("Change to this hairstyle?", "", &["Never mind", "Yes"])
            .await?
        {
            2 => {
                if ctx.count_item(ticket)? < 1 {
                    return ctx.say_npc_t(STYLIST_ID, 131, "Oh? You don't have that letter anymore.$R;", STYLIST);
                }
                ctx.take_item(ticket, 1)?;
                ctx.show_effect(4112)?;
                ctx.play_sound(2213, false, 100, 50)?;
                ctx.set_hair_style(chosen.hair_style)?;
                ctx.set_wig(if chosen.wig == 0 { 255 } else { chosen.wig })?;
                if !chosen.say_after.is_empty() {
                    ctx.say_npc_t(STYLIST_ID, 131, &chosen.say_after, STYLIST)
                } else {
                    ctx.say_npc_t(
                        STYLIST_ID,
                        131,
                        "All done!$R;Looking great! It really suits you!$R;Please come again!$R;",
                        STYLIST,
                    )
                }
            }
            _ => stylist_cancel(ctx),
        }
    })
}

fn stylist_cancel(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_npc_t(
        STYLIST_ID,
        131,
        "Alright then,$R;come back anytime you want a new hairstyle!$R;",
        STYLIST,
    )
}

// ---- Tiny Island: Mama (11000721) ---------------------------------------------------------------------------------

/// The puppies that run around the park, in order.
const PARK_PUPPIES: [u32; 50] = [
    10006, 10007, 10011, 10008, 10006, 10010, 10012, 10008, 10005, 10011, 10006, 10010, 10012, 10007, 10011, 10010,
    10009, 10006, 10009, 10007, 10012, 10011, 10012, 10010, 10006, 10008, 10011, 10008, 10010, 10006, 10007, 10012,
    10011, 10009, 10006, 10008, 10012, 10011, 10006, 10009, 10011, 10005, 10010, 10005, 10011, 10010, 10011, 10007,
    10007, 10008,
];

/// Mama (11000721), Tiny Island (map 10071000): introduces the Puppy Park and its puppies play.
pub const MAMA: EventDef = event_def(11000721, "Script.M10071000.S11000721", EventKind::Npc, mama);

fn mama(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(
            11000721,
            131,
            "This is the \"Puppy Park\",$R;a playground where dogs can$R;play freely.$R;",
            "Mama",
        )?;
        for puppy in PARK_PUPPIES {
            ctx.show_effect_on(puppy, PUPPY_EFFECT)?;
        }
        Ok(())
    })
}

/// Moon (13000130), Tiny Island (map 10071000): no dialog.
pub const MOON: EventDef = event_def(13000130, "Script.M10071000.S13000130", EventKind::Npc, nothing);

/// Moon Pegasus (11001893), Tiny Island (map 10071000): drinks from the lake while Tita explains it.
pub const MOON_PEGASUS: EventDef = event_def(11001893, "Script.M10071000.S11001893", EventKind::Npc, moon_pegasus);

fn moon_pegasus(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "Gulp, gulp, gulp...$R;(Drinking from the spring)$R;",
            "Moon Pegasus",
        )?;
        ctx.say_npc_t(LAKESIDE_ID, 131, "That one is the Moon Pegasus.$R;$RA rare pegasus that$R;has gained healing powers.$R;$RSometimes I see it come$R;to drink from this lake.$R;$PThis lake is the 'Lake of Undine,'$R;a sacred place where the$R;Undine people, the natives$R;of this world, are born.$R;$RPerhaps there is some$R;mysterious power here.$R;", "Tita of the Lakeside")
    })
}

// ---- Tiny Island: fireworks festival foxes --------------------------------------------------------------------------

/// Lump of Explosive Love, dropped by the skinks.
const EXPLOSIVE_LOVE: u32 = 10066100;
/// The stall food the Mysterious Boy likes.
const FAVORITE_FOOD: u32 = 10066001;
/// The five fireworks the Fox Girl wants one of each.
const FIREWORKS: [u32; 5] = [10048566, 10048565, 10048564, 10048563, 10048562];

const BOY: &str = "Mysterious Boy";
const FOX_BOY: &str = "Fox Boy";

/// Mysterious Boy (13000275), Tiny Island (map 10071000): asks for stall food, then trades three Lumps of Explosive
/// Love for a hanten coat.
pub const MYSTERIOUS_BOY: EventDef = event_def(13000275, "Script.M10071000.S13000275", EventKind::Npc, mysterious_boy);

fn mysterious_boy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (hanten, eaten) = ctx.pc_mut(|pc| {
            (
                pc.c_mask.test_flag(Hanabi1::GotHanten),
                pc.c_mask.test_flag(Hanabi1::FoodEaten),
            )
        })?;
        if hanten {
            return ctx.say_t(140, "Oh, it's you.$R;", BOY);
        }
        if eaten {
            if ctx.count_item(EXPLOSIVE_LOVE)? >= 3 {
                ctx.say_t(140, "Oh, this is it.$R;", BOY)?;
                let choice = ctx
                    .select("Hanten Coat", "", &["Red", "Blue", "White", "Green", "Orange"])
                    .await?;
                let coat = match choice {
                    1 => Some(60118101),
                    2 => Some(60118102),
                    3 => Some(60118100),
                    4 => Some(60118103),
                    5 => Some(60118104),
                    _ => None,
                };
                if let Some(coat) = coat {
                    // security: the lumps are counted again after the menu and traded in one step.
                    if !ctx.exchange(&[(EXPLOSIVE_LOVE, 3)], &[(coat, 1)])? {
                        return Ok(());
                    }
                    // intentional: only the orange coat ends the trade; the other colours can be traded again.
                    if choice == 5 {
                        ctx.pc_mut(|pc| pc.c_mask.set_flag(Hanabi1::GotHanten, true))?;
                        return Ok(());
                    }
                }
            }
            ctx.say_t(
                132,
                "As for where the skinks are,$R;the girl in the yukata over there$R;might know something.$R;",
                FOX_BOY,
            )?;
        }

        let (kimono, food_given) = ctx.pc_mut(|pc| {
            (
                pc.c_mask.test_flag(Hanabi1::GotFoxKimono),
                pc.c_mask.test_flag(Hanabi1::FoodGiven),
            )
        })?;
        if !kimono {
            return ctx.say_t(131, "That mysterious girl...$R;I'm curious about her.$R;", BOY);
        }
        if food_given {
            if ctx.count_item(FAVORITE_FOOD)? >= 1 {
                ctx.say_t(133, "Yay!$R;Thank you!!$R;$PMunch munch.$R;$P...Wow, this is delicious!!$R;Oh, that's right, as thanks$R;maybe I should give you this hanten,$R;or maybe not?$R;$P...Hmm, since we've come this far,$R;I'd like you to keep me company a bit longer.$R;", BOY)?;
                ctx.take_item(FAVORITE_FOOD, 1)?;
                ctx.say_t(140, "Actually, I'm...$R;", BOY)?;
                ctx.say_t(131, "a fox!$R;$RHehe, surprised?$R;$PYou're so kind!$R;Listening to my selfish requests like this!$R;$RSo I have another favor for someone as kind as you!!$R;$PAh, don't make that face.$R;$RThere's an item I really want,$R;but I'm not good with those guys...$R;$PPlease! Keep me company!$R;$RBring me three Lumps of Explosive Love$R;that the skinks have!!$R;", FOX_BOY)?;
                ctx.pc_mut(|pc| pc.c_mask.set_flag(Hanabi1::FoodEaten, true))?;
                return Ok(());
            }
            ctx.say_t(131, "Hurry up and buy me something to eat.$R;", BOY)?;
        }
        ctx.say_t(131, "I want to eat what they sell at the stalls,$R;but I have no money!$R;$PHey, hey, please help me out and$R;treat me to something to eat?$R;", BOY)?;
        if ctx
            .select("What will you do?", "", &["Treat him", "I won't treat you!"])
            .await?
            == 1
        {
            ctx.say_t(159, "Thank you!$R;Buy one item from the stalls$R;over there.$R;$RIf you bring me my favorite food,$R;something good might happen.$R;$POh, but I won't tell you$R;what my favorite is!$R;", BOY)?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Hanabi1::FoodGiven, true))?;
        }
        Ok(())
    })
}

const GIRL: &str = "Mysterious Girl";
const FOX_GIRL: &str = "Fox Girl";
const DID_YOU_HAVE_FUN: &str = "Hehehe... How was it? Did you have fun?$R;";
const BACK_AGAIN: &str = "Huh? Back again?$R;$RCould it be...$R;you want to play with the skinks again?$R;";
const OF_COURSE: &str = "Hehehe, of course!$R;Well, whenever you feel like going,$R;just let me know!$R;";
const FUNNY: &str = "Ahaha!$R;You're funny!$R;$PSure, go again!$R;I left the entrance open for you!$R;";

/// Mysterious Girl (13000237), Tiny Island (map 10071000): leads the PC to the Skink Garden behind the shrine and
/// trades a Lump of Explosive Love for the fox haori and five fireworks for the fox kimono.
pub const MYSTERIOUS_GIRL: EventDef =
    event_def(13000237, "Script.M10071000.S13000237", EventKind::Npc, mysterious_girl);

fn mysterious_girl(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (haori, kimono, second, first, lantern) = ctx.pc_mut(|pc| {
            let m = &pc.c_mask;
            (
                m.test_flag(Hanabi1::GotFoxHaori),
                m.test_flag(Hanabi1::GotFoxKimono),
                m.test_flag(Hanabi1::SecondTalkDone),
                m.test_flag(Hanabi1::FirstTalkDone),
                m.test_flag(Hanabi1::WishLanternLit),
            )
        })?;
        if haori {
            ctx.say_t(
                131,
                "Just like before, the entrance is behind the shrine.$R;$REnjoy yourself!$R;Hehehe!$R;",
                FOX_GIRL,
            )?;
            if kimono {
                return Ok(());
            }
            return fox_kimono(ctx).await;
        }
        if second {
            return girl_second_talk(ctx).await;
        }
        if first {
            if lantern {
                ctx.say_t(132, DID_YOU_HAVE_FUN, GIRL)?;
                ctx.say_t(132, "Hehehe! Sorry for tricking you!$R;How does it feel to be fooled by a fox?$R;$PCome on, come on,$R;don't be so grumpy!$R;Forgive me, okay?$R;", FOX_GIRL)?;
                ctx.say_t(131, "Ahh, but that was fun!$R;This is why I just can't$R;stop with the pranks!$R;$PThanks for keeping me company!$R;I can take you to the Skink Garden$R;anytime you want!$R;$POh, by the way,$R;those skinks have$R;some interesting items!$R;$PIf you get any, share them with me!$R;Hehehe!$R;", FOX_GIRL)?;
                ctx.say_t(131, BACK_AGAIN, FOX_GIRL)?;
                if ctx
                    .select("Play with skinks?", "", &["I'm hooked", "I'll pass"])
                    .await?
                    == 2
                {
                    ctx.say_t(132, OF_COURSE, FOX_GIRL)?;
                } else {
                    ctx.say_t(162, FUNNY, FOX_GIRL)?;
                }
                return ctx.pc_mut(|pc| pc.c_mask.set_flag(Hanabi1::SecondTalkDone, true));
            }
            return ctx.say_t(132, DID_YOU_HAVE_FUN, GIRL);
        }
        ctx.say_t(131, "Eek!$R;You're totally my type!$R;$PHey, hey,$R;let's go play behind the shrine!$R;$RHow about it? Yeah?$R;", GIRL)?;
        if ctx.select("Let's play~", "", &["Sure, let's play", "No way!"]).await? == 1 {
            ctx.say_t(133, "Yay!$R;$PWell then,$R;there's a secret entrance in the back,$R;go in first and wait for me!$R;$PI'll be right there, go on ahead!$R;", GIRL)?;
            return ctx.pc_mut(|pc| pc.c_mask.set_flag(Hanabi1::FirstTalkDone, true));
        }
        ctx.say_t(134, "I see...$R;How lonely...$R;I'm all alone...$R;", GIRL)
    })
}

/// After the second talk: trades a Lump of Explosive Love for the fox haori, otherwise offers the Skink Garden.
async fn girl_second_talk(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.count_item(EXPLOSIVE_LOVE)? >= 1 {
        ctx.say_t(131, "Ah!$R;That's a Lump of Explosive Love!$R;$PFor a fox-person, the Lump of Explosive Love$R;is something we really want!$R;$RIf processed a bit,$R;it becomes super-spicy seasoning!$R;$PHey, hey, would you give it to me?$R;", FOX_GIRL)?;
        if ctx.select("Give it to me~", "", &["I'll give it", "No way!"]).await? == 1 {
            // security: the lump is counted again after the menu.
            if ctx.count_item(EXPLOSIVE_LOVE)? < 1 {
                return Ok(());
            }
            ctx.say_t(133, "Yay! Thank you!$R;$POh, here, take this as thanks!$R;", FOX_GIRL)?;
            ctx.say_t(111, "Now I can make the fox clan's spicy dumpling...$R;$ROh, I let it slip,$R;so I won't let you taste it!$R;$PWho should I prank next?$R;Hehehe!$R;", FOX_GIRL)?;
            // security: the lump and the haori change hands in one step.
            if ctx.exchange(&[(EXPLOSIVE_LOVE, 1)], &[(60114000, 1)])? {
                ctx.pc_mut(|pc| pc.c_mask.set_flag(Hanabi1::GotFoxHaori, true))?;
            }
            return Ok(());
        }
    }
    ctx.say_t(131, BACK_AGAIN, FOX_GIRL)?;
    match ctx
        .select("Play with skinks?", "", &["I'm hooked", "I'll pass"])
        .await?
    {
        1 => ctx.say_t(132, OF_COURSE, FOX_GIRL),
        2 => ctx.say_t(162, FUNNY, FOX_GIRL),
        _ => Ok(()),
    }
}

/// Trades one of each of the five fireworks for the fox kimono.
async fn fox_kimono(ctx: &mut ScriptCtx) -> ScriptResult {
    if !holds_fireworks(ctx)? {
        return Ok(());
    }
    ctx.say_t(131, "Oh?$R;Wow, you have lots of fireworks!$R;$PThey look fun~$R;Especially this fake one is great!$R;It would be useful for tricking people!$R;Hehehe!$R;$PHey hey, would you give me one of each?$R;", FOX_GIRL)?;
    if ctx
        .select("Give them to me~", "", &["I'll give them", "No way!"])
        .await?
        != 1
    {
        return Ok(());
    }
    // security: the fireworks are counted again after the menu.
    if !holds_fireworks(ctx)? {
        return Ok(());
    }
    ctx.say_t(133, "Yay! Thank you!$R;$POh, here, take this as thanks!$R;", FOX_GIRL)?;
    ctx.say_t(111, "The traditional outfit passed down by foxes!$R;Wear this and you can become a fox too!$R;$POf course, that's a lie though!$R;", FOX_GIRL)?;
    // security: the fireworks and the kimono change hands in one step.
    let take = FIREWORKS.map(|id| (id, 1));
    if ctx.exchange(&take, &[(60113900, 1)])? {
        ctx.pc_mut(|pc| pc.c_mask.set_flag(Hanabi1::GotFoxKimono, true))?;
    }
    Ok(())
}

/// The PC holds at least one of each firework.
fn holds_fireworks(ctx: &mut ScriptCtx) -> Result<bool, lumeris_map_core::script::ScriptError> {
    for id in FIREWORKS {
        if ctx.count_item(id)? < 1 {
            return Ok(false);
        }
    }
    Ok(true)
}

// ---- Tiny Island: mystery group members -----------------------------------------------------------------------------

/// Mystery Member Baluru (18000177), Tiny Island (map 10071000): no dialog.
pub const MYSTERY_MEMBER_BALURU: EventDef = event_def(18000177, "Script.M10071000.S18000177", EventKind::Npc, nothing);

/// Mystery Member Bochi (18000173), Tiny Island (map 10071000): no dialog.
pub const MYSTERY_MEMBER_BOCHI: EventDef = event_def(18000173, "Script.M10071000.S18000173", EventKind::Npc, nothing);

/// Mystery Member Gridi (18000171), Tiny Island (map 10071000): no dialog.
pub const MYSTERY_MEMBER_GRIDI: EventDef = event_def(18000171, "Script.M10071000.S18000171", EventKind::Npc, nothing);

/// Mystery Member Kirin (18000172), Tiny Island (map 10071000): no dialog.
pub const MYSTERY_MEMBER_KIRIN: EventDef = event_def(18000172, "Script.M10071000.S18000172", EventKind::Npc, nothing);

/// Native Teddy (11000708), Tiny Island (map 10071000): guards the pirates' territory.
pub const NATIVE_TEDDY_11000708: EventDef = event_def(
    11000708,
    "Script.M10071000.S11000708",
    EventKind::Npc,
    native_teddy_11000708,
);

fn native_teddy_11000708(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(
            11000708,
            131,
            "From here on is the pirates' territory.$R;$RYou can't go in!!$R;",
            "Native Teddy",
        )
    })
}

pub static EVENTS: &[EventDef] = &[
    GUILD_MERCHANT,
    GURUDO,
    HOMESICK_BOY,
    HOT_WIND_MANAGER,
    HUNTING_GODDESS,
    IMP_BOY,
    IMP_GABRIEL,
    ITEM_REFINER,
    ITEM_TICKET_EXCHANGER,
    JUMBO_OKONOMIYAKI_SHOP,
    JUMBO_TAKOYAKI_SHOP,
    KUMAJIRO,
    LAKESIDE_WEIWEI,
    LUCKY_MAOS,
    MAGIC_STYLIST,
    MAMA,
    MOON,
    MOON_PEGASUS,
    MYSTERIOUS_BOY,
    MYSTERIOUS_GIRL,
    MYSTERY_MEMBER_BALURU,
    MYSTERY_MEMBER_BOCHI,
    MYSTERY_MEMBER_GRIDI,
    MYSTERY_MEMBER_KIRIN,
    NATIVE_TEDDY_11000708,
];
