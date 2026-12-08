//! Moo Moo Plains, the Partner House, Moosg Cliff and the Mystery Group Fortress outskirts: the Pastel bulletin
//! board, the Pet Keeper and the Pet Deity, the fortress gate guards and signs, Aijia the fusion craftsman and the
//! pirates of the Pirate's Mansion.

use futures::future::BoxFuture;
use lumeris_db::global::PcJob;
use lumeris_db::item::EquipSlot;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::{MZTYSFlags, mogenmogen};

/// Head items that count as the gang mask for the fortress guards and the pirates.
const MYSTERY_MASKS: [u32; 2] = [50025000, 50026800];

/// The account's GM level (0 without an account).
fn gm_level(ctx: &mut ScriptCtx) -> Result<u8, ScriptError> {
    ctx.with(|w, h| h.sid.and_then(|s| w.session(s).ok()).and_then(|s| s.account.as_ref()).map_or(0, |a| a.gm_level))
}

/// Whether the PC wears a Mystery Group mask on the head.
fn wears_mystery_mask(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| pc.inventory.equipment(EquipSlot::Head).is_some_and(|i| MYSTERY_MASKS.contains(&i.id)))
}

// ---- Moomoo Grassland: Pastel Bulletin Board (12001055) -----------------------------------------------------------

/// Pastel Bulletin Board (12001055), Moomoo Grassland (map 10056000): opens board 7.
pub const PASTEL_BULLETIN_BOARD: EventDef =
    event_def(12001055, "Script.M10056000.S12001055", EventKind::Npc, pastel_bulletin_board);

fn pastel_bulletin_board(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.open_bbs(7, 0).await })
}

// ---- Moomoo Grassland: Pet Keeper (11000747) ----------------------------------------------------------------------

const NAME_TAG: u32 = 10037400;
const NAME_TAG_PRICE: i64 = 1000;
const KEEPER_ABOUT: &str = "I'm a pet caretaker$R;$RTogether with grandpa$R;in the great nature of Faist$R;we breed and raise pets$R;$PThe grandpa at home$R;may seem a bit strange$R;but he's a very capable pet caretaker$R;";
const KEEPER_NAME_TAG: &str = "It's a board for writing pet names$R;Just write the name on it$R;and you can change your pet's name$R;$RYou can buy name tags from me$R;";

/// Pet Keeper (11000747), Moomoo Grassland (map 10056000): sells name tags and, from 10 fame on, heals the partner's
/// mood once a day.
pub const PET_KEEPER: EventDef = event_def(11000747, "Script.M10056000.S11000747", EventKind::Npc, pet_keeper);

fn pet_keeper(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Oh! Hello!$R;This is the home prepared for pets$R;$RIt's called 'Pet Cottage'$R;")?;
        if ctx.pc_mut(|pc| pc.fame())? < 10 {
            let opts = ["Tell me about yourself", "What is a name tag?", "I want a name tag", "Nothing"];
            match ctx.select("What would you like to do?", "", &opts).await? {
                1 => ctx.say(131, KEEPER_ABOUT)?,
                2 => ctx.say(131, KEEPER_NAME_TAG)?,
                3 => buy_name_tag(ctx).await?,
                _ => {}
            }
            return Ok(());
        }
        let opts =
            ["Tell me about yourself", "Heal pet", "What is a name tag?", "I want a name tag", "Find pet owner", "Nothing"];
        match ctx.select("What would you like to do?", "", &opts).await? {
            1 => ctx.say(131, KEEPER_ABOUT),
            // the Pet Keeper restores partner mood +1, once per day
            2 => ctx.restore_partner_mood_via_script(11000747, 1),
            3 => ctx.say(131, KEEPER_NAME_TAG),
            4 => buy_name_tag(ctx).await,
            5 => ctx.say(131, "......$R;"),
            _ => Ok(()),
        }
    })
}

/// Sells one name tag for 1000 gold.
async fn buy_name_tag(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say(131, "1000 gold each$R;")?;
    if ctx.select("Pay 1000 gold?", "", &["Pay", "Don't pay"]).await? != 1 {
        return Ok(());
    }
    if ctx.pc_mut(|pc| pc.gold())? < NAME_TAG_PRICE {
        return ctx.say(131, "Not enough money?$R;");
    }
    if !ctx.check_inventory(NAME_TAG, 1)? {
        return ctx.say(131, "Your inventory is too full$R;");
    }
    // security: the gold is checked again and taken before the tag is given, in the same step
    let paid = ctx.pc_mut(|pc| {
        let ok = pc.gold() >= NAME_TAG_PRICE;
        if ok {
            pc.set_gold(pc.gold() - NAME_TAG_PRICE);
        }
        ok
    })?;
    if !paid {
        return ctx.say(131, "Not enough money?$R;");
    }
    // gift: the tag is paid for with the gold taken just above.
    ctx.give_item(NAME_TAG, 1, 0, 0)?;
    ctx.say(131, "Give it a cute name~$R;")
}

// ---- Partner House: Pet Deity (11000669) --------------------------------------------------------------------------

const PET_DEITY_ID: u32 = 11000669;
const TAKE_CARE: &str = "Take good care of it$R;";
const BAG_FULL: &str = "Reduce your inventory and come back$R;";

/// The small transport crawling bugs for every job but merchant, in roll order 1..=8.
const SMALL_BUGS: [(u32, &str); 8] = [
    (10007589, "Got a Small Transport Crawling Bug (Green)!$R;"),
    (10007590, "Got a Small Transport Crawling Bug (Red)!$R;"),
    (10007591, "Got a Small Transport Crawling Bug (Purple)!$R;"),
    (10007592, "Got a Small Transport Crawling Bug (Blue)!$R;"),
    (10007593, "Got a Small Transport Crawling Bug (Yellow)!$R;"),
    (10007594, "Got a Small Transport Crawling Bug (Rock)!$R;"),
    (10007595, "Got a Small Transport Crawling Bug (White)!$R;"),
    (10007596, "Got a Small Transport Crawling Bug (Furry)!$R;"),
];

/// The transport crawling bugs for merchants, in roll order 1..=8.
const BUGS: [(u32, &str); 8] = [
    (10007581, "Got a Transport Crawling Bug (Green)!$R;"),
    (10007582, "Got a Transport Crawling Bug (Red)!$R;"),
    (10007583, "Got a Transport Crawling Bug (Purple)!$R;"),
    (10007584, "Got a Transport Crawling Bug (Blue)!$R;"),
    (10007585, "Got a Transport Crawling Bug (Yellow)!$R;"),
    (10007586, "Got a Transport Crawling Bug (Rock)!$R;"),
    (10007587, "Got a Transport Crawling Bug (White)!$R;"),
    (10007588, "Got a Transport Crawling Bug (Furry)!$R;"),
];

/// Pet Deity (11000669), Partner House (map 30090000): ends the crawling bug request with a transport bug, then heals
/// the partner's mood once a day.
pub const PET_DEITY: EventDef = event_def(PET_DEITY_ID, "Script.M30090000.S11000669", EventKind::Npc, pet_deity);

fn pet_deity(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (got_pet, talked, done) = ctx.pc_mut(|pc| {
            (
                pc.a_mask.test_flag(mogenmogen::GotPet),
                pc.c_mask.test_flag(mogenmogen::TalkedToPetSage),
                pc.c_mask.test_flag(mogenmogen::RequestDone),
            )
        })?;
        ctx.say(131, "Go back$R;")?;
        if !got_pet {
            if talked {
                return give_pet(ctx);
            }
            if done {
                ctx.pc_mut(|pc| pc.c_mask.set_flag(mogenmogen::TalkedToPetSage, true))?;
                ctx.show_effect_on(PET_DEITY_ID, 4124)?;
                ctx.say(131, "Ah, I hear it$R;$RThe joyful cheers$R;of the crawling bugs of the world$R;")?;
                ctx.play_sound(2643, false, 100, 50)?;
                ctx.say_t(131, "He's a good person!$R;Grandpa, please believe me!$R;", "Hana (Telepathy)")?;
                ctx.play_sound(2642, false, 100, 50)?;
                ctx.say_t(131, "He gave me 'Cabbage'$R;", "Mopo (Telepathy)")?;
                ctx.play_sound(2643, false, 100, 50)?;
                ctx.say_t(
                    131,
                    "He came after taking a look at my children$R;Please believe me...$R;",
                    "Mogomogo (Telepathy)",
                )?;
                ctx.say(131, "Is that so? I see now$R;$RThe crawling bugs$R;are like my own grandchildren$R;$PIt seems we have been a bother to you$R;As thanks, I will give you$R;a transport crawling bug$R;")?;
                return give_pet(ctx);
            }
            return ctx.say(131, "Go back$R;");
        }
        ctx.say(131, "Hehehe...$R;")?;
        match ctx.select("What would you like to do?", "", &["Heal pet", "Pet's past life", "Nothing"]).await? {
            // the Pet Deity restores partner mood +3, once per day
            1 => ctx.restore_partner_mood_via_script(PET_DEITY_ID, 3),
            2 => ctx.say(131, "......$R;"),
            _ => Ok(()),
        }
    })
}

/// Gives one random transport crawling bug, small for every job but merchant, and records it on the account.
fn give_pet(ctx: &mut ScriptCtx) -> ScriptResult {
    let merchant = ctx.pc_mut(|pc| pc.job_basic() == PcJob::MERCHANT)?;
    let table = if merchant { &BUGS } else { &SMALL_BUGS };
    let roll = ctx.random(1, 8)?;
    let Some(&(item, msg)) = usize::try_from(roll - 1).ok().and_then(|i| table.get(i)) else { return Ok(()) };
    if !ctx.check_inventory(item, 1)? {
        return ctx.say(131, BAG_FULL);
    }
    // gift: the bug is the request's reward, given once and guarded by `mogenmogen::GotPet`, set right after.
    ctx.give_item(item, 1, 0, 0)?;
    ctx.pc_mut(|pc| pc.a_mask.set_flag(mogenmogen::GotPet, true))?;
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.say(131, msg)?;
    ctx.say(131, TAKE_CARE)
}

// ---- Moosg Cliff: Signpost (12002020) -----------------------------------------------------------------------------

/// Signpost (12002020), Moosg Cliff (map 10028000): points south to Battleship Island.
pub const MOOSG_SIGNPOST: EventDef = event_def(12002020, "Script.M10028000.S12002020", EventKind::Npc, moosg_signpost);

fn moosg_signpost(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "To the south is Battleship Island$R;") })
}

// ---- Fushigi Gang Fortress (10054001): signs and gate guards ------------------------------------------------------

const FORTRESS_MAP: u32 = 10054000;
const MYSTERY_PASS: u32 = 10048001;

/// Moo Moo Plains Entrance (12002062), Fushigi Gang Fortress (map 10054001): a sign toward Moo Moo Plains.
pub const MOO_MOO_PLAINS_ENTRANCE: EventDef =
    event_def(12002062, "Script.M10054001.S12002062", EventKind::Npc, moo_moo_plains_entrance);

fn moo_moo_plains_entrance(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "Ahead is Moo Moo Plains$R;") })
}

/// Mystery Group Member (11000906), Fushigi Gang Fortress (map 10054001): lets GMs, masked members and pass holders
/// into the fortress.
pub const FORTRESS_GUARD_1: EventDef =
    event_def(11000906, "Script.M10054001.S11000906", EventKind::Npc, fortress_guard);

/// Mystery Group Member (11000907), Fushigi Gang Fortress (map 10054001): lets GMs, masked members and pass holders
/// into the fortress.
pub const FORTRESS_GUARD_2: EventDef =
    event_def(11000907, "Script.M10054001.S11000907", EventKind::Npc, fortress_guard);

fn fortress_guard(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let x = ctx.random(153, 154)? as u8;
        let y = ctx.random(159, 160)? as u8;
        if gm_level(ctx)? >= 100 {
            return ctx.warp(FORTRESS_MAP, x, y);
        }
        if wears_mystery_mask(ctx)? {
            ctx.say(131, "Comrade, welcome$R;hurry on in!$R;")?;
            return ctx.warp(FORTRESS_MAP, x, y);
        }
        if ctx.count_item(MYSTERY_PASS)? > 0 {
            ctx.say(131, "That's a 'Mystery Group Pass'!$R;Alright, head on in......$R;")?;
            if ctx.select("What to do?", "", &["Enter the fortress", "Don't enter"]).await? == 1 {
                // security: the pass is taken before the warp; a pass dropped during the menu ends the talk here
                ctx.take_item(MYSTERY_PASS, 1)?;
                ctx.warp(FORTRESS_MAP, x, y)?;
            }
            return Ok(());
        }
        ctx.say(131, "From here on, no entry for outsiders$R;$RTo enter, please show your permit$R;")
    })
}

/// Pastel City Entrance (12002059), Fushigi Gang Fortress (map 10054001): the Faist Council's city limit sign.
pub const PASTEL_CITY_ENTRANCE: EventDef =
    event_def(12002059, "Script.M10054001.S12002059", EventKind::Npc, pastel_city_entrance);

fn pastel_city_entrance(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "Faist City begins here$R;                     Faist Council$R;") })
}

/// Staff Only! (12002061), Fushigi Gang Fortress (map 10054001): a no-entry sign.
pub const STAFF_ONLY: EventDef = event_def(12002061, "Script.M10054001.S12002061", EventKind::Npc, staff_only);

fn staff_only(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "No entry except for managers!$R;") })
}

// ---- Yoko's House: Aijia (11000767) -------------------------------------------------------------------------------

const AIJIA_ID: u32 = 11000767;
const BRU_HAT: u32 = 50025080;
const BRU_MEDICINE: u32 = 10000306;
const FUSION_CONFIRM: &str = "Is this price okay?";
const ASK_DELIVER_HAT: &str = "Adventurer, I have something to ask you.$R;$RCan you take this hat$R;and give it to Bru?$R;";
const ASK_DELIVER_MASK: &str = "Adventurer, I have something to ask you.$R;$RCan you take this mask$R;and give it to Bru?$R;";
const HAT_DELIVERED: &str = "Have you delivered the hat to Bru?$R;";
const HAT_GIVEN: &str = "Open your item bag$R;and check the item I gave you.$R;$PSee the 'Amy Helmet' with a star?$R;That's the item I just gave you.$R;$RWhen you change appearance like this,$R;a star icon will be attached.$R;$PItems with the star icon$R;have an appearance that doesn't match their actual stats.$R;Be sure to remember that.$R;Oh dear, I've talked too much.$R;Be sure to deliver$R;'Bru's Hat' to him!$R;";
const CARRYING_TOO_MUCH: &str = "You're carrying too much.$R;What should we do?$R;";
const GM_FUSION_NOTES: &str = "If you want to fuse weapons,$R;$Ryou need two items: one to keep the appearance$R;and one to keep the abilities.$R;$RBoth are required.$R;$PAfter weapon fusion,$R;two items will become one.$R;$RThe weapon 'cannot be restored', take note.$R;$PEvery item has attributes.$R;If the two items' attributes don't match,$R;weapon fusion cannot proceed.$R;$RThere are many attribute conditions.$R;$PThe most important is that they must be the same kind of equipment.$R;$RFor example, putting an armor's attributes$R;on the appearance of a helmet$R;is obviously impossible.$R;$PBesides that,$R there are gender, race,$R;class, faction, level and many other conditions.$R;Find some items with matching attributes$R;and try it yourself.$R;$PIf weapon fusion succeeds,$R;a star icon will appear.$R;$RIf you want to know an item's appearance$R;or more detailed info,$R;right-click and check the appearance info.$R;$PIf possible,$R;use cheaper items first to try various fusions.$R;Weapon fusion can be tried repeatedly.$R;$RA weapon that has been fused$R;if its appearance looks worn out$R;can be fused again with another item.$R;$PCherish the things you love!$R;$P......$R;$PRight! It's just hearsay, but it makes sense.$R;$RThere seems to be something called 'Perfect Silk'$R;that can increase the success rate.$R;$RHow can we find it?$R;";
const FUSION_NOTES: &str = "If you want to fuse weapons,$R;$Ryou need two items: one to keep the appearance$R;and one to keep the abilities.$R;$RBoth are required.$R;$PAfter weapon fusion,$R;two items will become one.$R;$RThe weapon 'cannot be restored', take note.$R;$PEvery item has attributes.$R;If the two items' attributes don't match,$R;weapon fusion cannot proceed.$R;$RThere are many attribute conditions.$R;$PThe most important is that they must be the same kind of equipment.$R;$RFor example, putting an armor's attributes$R;on the appearance of a helmet$R;is obviously impossible.$R;$PBesides that,$R there are gender, race,$R;class, faction, level and many other conditions.$R;Find some items with matching attributes$R;and try it yourself.$R;$PIf weapon fusion succeeds,$R;a star icon will appear.$R;$RIf you want to know an item's appearance$R;or more detailed info,$R;right-click and check in the appearance info room.$R;$PIf possible,$R;use cheaper items first to try various fusions.$R;Weapon fusion can be tried repeatedly.$R;$RA weapon that has been fused$R;if its appearance looks worn out$R;can be fused again with another item.$R;$PCherish the things you love!$R;$P......$R;$PRight! It's just hearsay, but it makes sense.$R;$RThere seems to be something here called 'Perfect Silk'$R;that can increase the success rate.$R;$RHow can we find it?$R;";

/// Aijia (11000767), Yoko's House (map 30090001): the Mystery Group mask errand for Bru, then weapon fusion.
pub const AIJIA: EventDef = event_def(AIJIA_ID, "Script.M30090001.S11000767", EventKind::Npc, aijia);

fn aijia(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if lumeris_scripts_quests::main_story::hook(ctx).await? {
            return Ok(());
        }
        if gm_level(ctx)? >= 100 {
            let opts = [
                "Weapon Fusion",
                "Equipment Style Restoration",
                "Listen to weapon fusion notes",
                "Do nothing",
                "Normal conversation",
            ];
            match ctx.select("Manager Mode", "", &opts).await? {
                1 | 2 => return ctx.item_fusion(FUSION_CONFIRM).await,
                3 => return ctx.say(131, GM_FUSION_NOTES),
                4 => return Ok(()),
                _ => {}
            }
        }
        let m = ctx.pc_mut(|pc| pc.c_mask.clone())?;
        if !m.test_flag(MZTYSFlags::RiddleMaskHandedOver) {
            if m.test_flag(MZTYSFlags::DeliveringRiddleMask) {
                if ctx.count_item(BRU_HAT)? >= 1 {
                    return ctx.say(131, HAT_DELIVERED);
                }
                // security: the medicine is taken before the step is recorded; without it the talk ends here
                ctx.take_item(BRU_MEDICINE, 1)?;
                ctx.pc_mut(|pc| pc.c_mask.set_flag(MZTYSFlags::RiddleMaskHandedOver, true))?;
                return ctx.say(131, "Hello, adventurer!$R;$ROh! Did Bru ask you to bring me medicine?$R;$PYou brought the medicine back,$R;so you must have delivered the mask to Bru.$R;$RReally, thank you.$R;$POh, by the way, if any of your equipment$R;is about to break,$R;tell me now.$R;$RJust like Bru's mask,$R;I can refurbish your equipment's appearance.$R;$PThis technique of fusing two items into one$R;was called 'weapon fusion' from the very beginning.$R;$PIf you do weapon fusion,$R;the items will become one$R;$Rand can never go back to their original state.$R;$RSo be careful.$R;$PPeople like me are called 'fusion craftsmen'.$R;$RA long time ago,$R;there were many like me.$R;But people nowadays,$R if their equipment breaks, just throw it away.$R;Then they buy new equipment.$R;$PSo craftsmen like me$R;are few and far between now.$R;$RPerhaps the times have changed too much, sigh.$R;");
            }
            if m.test_flag(MZTYSFlags::GotRiddleMask) {
                return ctx.say(131, HAT_DELIVERED);
            }
            if m.test_flag(MZTYSFlags::AskedRiddleMask) {
                ctx.say(131, ASK_DELIVER_HAT)?;
                if ctx.select("What to do?", "", &["Give it to him", "Don't give it"]).await? == 1 {
                    give_bru_hat(ctx, Some(""))?;
                }
                return Ok(());
            }
            if m.test_flag(MZTYSFlags::MedicineHandedOver) {
                ctx.say(131, "Isn't this the adventurer?$R;What's the matter?$R;")?;
                if ctx.select("Anything?", "", &["What did Bru ask of me?", "Nothing."]).await? == 1 {
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(MZTYSFlags::AskedRiddleMask, true))?;
                    ctx.say(131, "Please put the appearance of the 'Mystery Group Mask'$R;that Bru damaged onto an 'Amy Helmet'.$R;$PIn the Mystery Group, if you damage the mask$R;you'll be kicked out.$R;$RSo by doing this,$R;we just need to apply the mask's original appearance$R;to other equipment to fool them.$R;$PIt'll look just like a 'Mystery Group Mask'.$R;$RMembers of the Mystery Group$R;always use the same mask.$R;$PWhile we were chatting,$R;Bru's mask is already done.$R;")?;
                    ctx.say(131, ASK_DELIVER_MASK)?;
                    if ctx.select("What to do?", "", &["Give it to him", "Don't give it"]).await? == 1 {
                        give_bru_hat(ctx, None)?;
                    }
                }
                return Ok(());
            }
            if ctx.count_item(BRU_MEDICINE)? == 0 {
                return ctx.say(131, "Cough cough!$R;$RA visitor? What a surprise.$R;Such a lovely adventurer.$R;$PBut I'm sorry, I'm not feeling well today.$R;Please go back, cough cough!$R;");
            }
            ctx.take_item(BRU_MEDICINE, 1)?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(MZTYSFlags::MedicineHandedOver, true))?;
            ctx.say(131, "Cough cough!$R;$RSomeone came......$R Probably here for something else!$R;Such a lovely adventurer.$R;$PIsn't this medicine from Bru?$R;")?;
            ctx.show_effect_on(AIJIA_ID, 4118)?;
            ctx.wait(3000)?;
            return ctx.say(131, "That medicine seems quite effective.$R;Thank you for bringing it.$R;$RReally, thank you.$R;$PAlso please tell Bru thanks from me... hehe...$R;$RHe's a strange one!$R;I don't even know him$R;yet he sent someone to bring me medicine.$R;$PFeels great, my body is much better.$R;Even though it's just what Bru asked,$R;let me give it a try......$R;");
        }
        ctx.say(131, "Oh!$R Adventurer, please come in.$R;What would you like to do today?$R;")?;
        let opts = ["Weapon Fusion", "Listen to weapon fusion notes", "Do nothing"];
        match ctx.select("What would you like to do today?", "", &opts).await? {
            1 => ctx.item_fusion(FUSION_CONFIRM).await,
            2 => ctx.say(131, FUSION_NOTES),
            _ => Ok(()),
        }
    })
}

/// Gives Bru's Hat once. `title` is the title of the "Received" line; `None` uses the NPC's own name.
fn give_bru_hat(ctx: &mut ScriptCtx, title: Option<&str>) -> ScriptResult {
    // security: the record is read again after the menu, so the hat is given once
    let m = ctx.pc_mut(|pc| pc.c_mask.clone())?;
    if m.test_flag(MZTYSFlags::GotRiddleMask)
        || m.test_flag(MZTYSFlags::RiddleMaskHandedOver)
        || m.test_flag(MZTYSFlags::DeliveringRiddleMask)
    {
        return Ok(());
    }
    if !ctx.check_inventory(BRU_HAT, 1)? {
        return ctx.say(131, CARRYING_TOO_MUCH);
    }
    // gift: the hat is the errand item, given once and guarded by `MZTYSFlags::GotRiddleMask`, set right after.
    ctx.give_item(BRU_HAT, 1, 0, 0)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(MZTYSFlags::GotRiddleMask, true))?;
    match title {
        Some(t) => ctx.say_t(131, "Received 'Bru's Hat'$R;", t)?,
        None => ctx.say(131, "Received 'Bru's Hat'$R;")?,
    }
    ctx.say(131, HAT_GIVEN)
}

// ---- Pirate's Mansion (30131002) ----------------------------------------------------------------------------------

const PIRATE_CAPTAIN_ID: u32 = 11000769;
const IMPATIENT_PIRATE_ID: u32 = 11000805;
const DOLL_SCRAP: u32 = 10042701;
const GO_AWAY: &str = "I'll give you this$R;now go away!$R;";
const TOO_MUCH_LUGGAGE: &str = "Too much luggage, can't give it to you......$R;";
const CROWN_HINT: &str = "My most precious thing$R;is currently being guarded by my comrades.$R;$PThe hint is......$R;$R'A huge warship'...... waah waah...$R;";

/// Belligerent Pirate (11000804), Pirate's Mansion (map 30131002): jeers at the gang or hurls a rock at a mate.
pub const BELLIGERENT_PIRATE: EventDef =
    event_def(11000804, "Script.M30131002.S11000804", EventKind::Npc, belligerent_pirate);

fn belligerent_pirate(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if wears_mystery_mask(ctx)? {
            return ctx.say(331, "Ah, the Mystery Group!$R;What an annoying bunch!$R;$RBaa~$R;");
        }
        ctx.say(341, "Throwing that lightly won't do.$R;Here, watch me throw a hard one!$R;")?;
        ctx.wait(0)?;
        ctx.say_npc(IMPATIENT_PIRATE_ID, 362, "I've been ambushed!!$R;")
    })
}

/// Hired Mercenary (11000806), Pirate's Mansion (map 30131002): warns off the Mystery Group, else small talk.
pub const HIRED_MERCENARY: EventDef = event_def(11000806, "Script.M30131002.S11000806", EventKind::Npc, hired_mercenary);

fn hired_mercenary(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if wears_mystery_mask(ctx)? {
            return ctx.say(131, "You bastard, you're from the Mystery Group!$R;What did you come here for?$R;$PI'm hired,$R;$Rif Teddy gives the order$R;I'll have to kill you.$R;$PHurry back before you're discovered!$R;");
        }
        if ctx.random(1, 2)? == 1 {
            return ctx.say(131, "I'm a mercenary hired by Teddy.$R;The pay is pretty good.$R;I'll be staying here for a while.$R;");
        }
        ctx.say(131, "These guys are all stuffed dolls,$R;$Rapparently the Teddies made them all in one night.$R;")
    })
}

/// Impatient Pirate (11000805), Pirate's Mansion (map 30131002): shouts at the Mystery Group.
pub const IMPATIENT_PIRATE: EventDef =
    event_def(IMPATIENT_PIRATE_ID, "Script.M30131002.S11000805", EventKind::Npc, impatient_pirate);

fn impatient_pirate(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if wears_mystery_mask(ctx)? {
            return ctx.say(255, "Mystery Group, go back!$R;This is our turf!$R;");
        }
        if ctx.random(1, 2)? == 1 {
            return ctx.say(255, "Crush the Mystery Group!$R;They're villains plotting against our island!$R;");
        }
        ctx.say(255, "In the war with the Mystery Group$R;we can only win, not lose!$R;")
    })
}

/// Pirate Captain (11000769), Pirate's Mansion (map 30131002): trades doll scraps for ingots and, at 100, gives the
/// Teddy crown hint.
pub const PIRATE_CAPTAIN: EventDef =
    event_def(PIRATE_CAPTAIN_ID, "Script.M30131002.S11000769", EventKind::Npc, pirate_captain);

fn pirate_captain(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if wears_mystery_mask(ctx)? {
            return ctx.say(131, "You bastard, my arch-enemy Mystery Group!$R;Get out!$R;");
        }
        let m = ctx.pc_mut(|pc| pc.c_mask.clone())?;
        let hinted = m.test_flag(MZTYSFlags::TeddyCrownHinted);
        let crowned = m.test_flag(MZTYSFlags::GotTeddyCrown);
        let scraps = ctx.count_item(DOLL_SCRAP)?;
        if scraps >= 1 && !hinted && !crowned {
            ctx.show_effect_on(PIRATE_CAPTAIN_ID, 4520)?;
            ctx.say(361, "Ow! Bloody board!!$R;$PWaah waah$R;How dare you break my doll!!$R;$RWaah waah... waah waah...$R;")?;
            if scraps >= 5 && !m.test_flag(MZTYSFlags::GotCobblestone) {
                ctx.say(342, "I'll give you this,$R;now go away!$R;")?;
                return scrap_trade(ctx, 5, 10014600, MZTYSFlags::GotCobblestone, "Got hit by a 'Stone'!$R;");
            }
            if scraps >= 10 && !m.test_flag(MZTYSFlags::GotIronIngot) {
                ctx.say(342, GO_AWAY)?;
                return scrap_trade(ctx, 10, 10015600, MZTYSFlags::GotIronIngot, "Got hit by an 'Iron Block'!$R;");
            }
            if scraps >= 25 && !m.test_flag(MZTYSFlags::GotSilverIngot) {
                ctx.say(342, GO_AWAY)?;
                return scrap_trade(ctx, 25, 10015710, MZTYSFlags::GotSilverIngot, "Got hit by a 'Silver Block'!$R;");
            }
            if scraps >= 50 && !m.test_flag(MZTYSFlags::GotGoldIngot) {
                ctx.say(342, GO_AWAY)?;
                return scrap_trade(ctx, 50, 10015300, MZTYSFlags::GotGoldIngot, "Got hit by a 'Gold Block'!$R;");
            }
            if scraps >= 100 {
                ctx.take_item(DOLL_SCRAP, 100)?;
                ctx.pc_mut(|pc| pc.c_mask.set_flag(MZTYSFlags::TeddyCrownHinted, true))?;
                return ctx.say(131, "I've got nothing left to throw.$R;Alright, I get it.$R;I admit defeat......$R;$RTo prove I lost,$R;you can take my most precious thing!$R;$PMy most precious thing$R;is currently being guarded by my comrades.$R;$PThe hint is......$R;$R'A huge warship'...... waah waah...$R;");
            }
            return ctx.say(131, "If you lose,$R;you must give your opponent your most precious thing.$R;That's the pirate rule,$R;$Rbut I haven't lost yet!$R;$PListen up,$R;if you can't gather more,$R;I won't admit defeat!$R;$RNow you know, leave!$R;");
        }
        if !crowned && hinted {
            return ctx.say(131, CROWN_HINT);
        }
        if crowned && hinted {
            return ctx.say(131, "You're back again$R;Enough, knock it off!$R;");
        }
        ctx.say(131, "Hahaha$R;I'm the pirate boss.$R;What, is there something here?$R;It's a secret.$R;There's no secret entrance to Teddy Island here.$R;$RNow you know, leave!$R;")
    })
}

/// Trades `n` doll scraps for one `item` once, recorded by `got`.
fn scrap_trade(ctx: &mut ScriptCtx, n: u16, item: u32, got: MZTYSFlags, msg: &str) -> ScriptResult {
    if !ctx.check_inventory(item, 1)? {
        ctx.play_sound(2041, false, 100, 50)?;
        return ctx.say(131, TOO_MUCH_LUGGAGE);
    }
    // security: the scraps and the reward change hands in one step; a short bag ends the talk without a trade
    if !ctx.exchange(&[(DOLL_SCRAP, n)], &[(item, 1)])? {
        return Ok(());
    }
    ctx.pc_mut(|pc| pc.c_mask.set_flag(got, true))?;
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.say(131, msg)
}

/// Resting Pirate (11000808), Pirate's Mansion (map 30131002): chases off the Mystery Group, else claims the sky.
pub const RESTING_PIRATE: EventDef = event_def(11000808, "Script.M30131002.S11000808", EventKind::Npc, resting_pirate);

fn resting_pirate(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if wears_mystery_mask(ctx)? {
            return ctx.say(255, "Mystery Group, what are you doing here?$R;$RGet out! Get out!$R;Get out! Get out! Get out!$R;");
        }
        ctx.say(255, "The islands around here are ours!$R;In other words, the sky is ours too,$R you need permission to use the flying garden!$R;")
    })
}

pub static EVENTS: &[EventDef] = &[
    PASTEL_BULLETIN_BOARD,
    PET_KEEPER,
    PET_DEITY,
    MOOSG_SIGNPOST,
    MOO_MOO_PLAINS_ENTRANCE,
    FORTRESS_GUARD_1,
    FORTRESS_GUARD_2,
    PASTEL_CITY_ENTRANCE,
    STAFF_ONLY,
    AIJIA,
    BELLIGERENT_PIRATE,
    HIRED_MERCENARY,
    IMPATIENT_PIRATE,
    PIRATE_CAPTAIN,
    RESTING_PIRATE,
];
