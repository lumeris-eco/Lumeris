//! Agopolis Downtown: the four theaters (ticket ladies, managers and ushers), the Weapon Shop and the Weapon Smithy;
//! the Eastern Army commander's office and Dark Feather on the Uptown East Drawbridge.

use futures::future::BoxFuture;
use lumeris_db::item::EquipSlot;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::{Halloween_00, Knights, TutorialStep};

/// An event whose NPC has nothing to say: the click only ends the dialog.
fn nothing(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

// ---- Theaters: ticket ladies, managers and ushers -----------------------------------------------------------------

const MOVIE_TICKET: u32 = 10047700;

/// Greets, then shows the schedule of the screen room `hall` or sells movie tickets.
async fn theater_lady(ctx: &mut ScriptCtx, hall: u32) -> ScriptResult {
    ctx.say(131, "Welcome$R;")?;
    match ctx.select("What can I do for you?", "", &["View movie schedule", "Buy a movie ticket"]).await? {
        1 => ctx.show_theater_schedule(hall),
        2 => ctx.open_shop_buy_event().await,
        _ => Ok(()),
    }
}

/// Tells a late PC the showing has started and offers the way back to the lobby `lobby`.
async fn theater_usher(ctx: &mut ScriptCtx, lobby: u32) -> ScriptResult {
    ctx.say(131, "Sorry, the entry time has passed,$R;you'll have to wait for the next showing.$R;$RReturn to the lobby?$R;")?;
    match ctx.select("Return to the lobby?", "", &["Stay", "Return"]).await? {
        2 => ctx.warp(lobby, 9, 2),
        _ => Ok(()),
    }
}

/// Theater Lady (11000160), Theater Lobby 1 (map 30180000): schedule of screen room 30190000 and the ticket shop.
pub const THEATER_LADY_1: EventDef = EventDef {
    goods: &[MOVIE_TICKET],
    ..event_def(11000160, "Script.M30180000.S11000160", EventKind::Npc, theater_lady_1)
};

fn theater_lady_1(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(theater_lady(ctx, 30190000))
}

/// Theater Manager (11000191), Theater Lobby 1 (map 30180000): no dialog.
pub const THEATER_MANAGER_1: EventDef = event_def(11000191, "Script.M30180000.S11000191", EventKind::Npc, nothing);

/// Theater Lady (11000161), Theater Lobby 2 (map 30181000): schedule of screen room 30191000 and the ticket shop.
pub const THEATER_LADY_2: EventDef = EventDef {
    goods: &[MOVIE_TICKET],
    ..event_def(11000161, "Script.M30181000.S11000161", EventKind::Npc, theater_lady_2)
};

fn theater_lady_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(theater_lady(ctx, 30191000))
}

/// Theater Manager (11000261), Theater Lobby 2 (map 30181000): no dialog.
pub const THEATER_MANAGER_2: EventDef = event_def(11000261, "Script.M30181000.S11000261", EventKind::Npc, nothing);

/// Theater Usher (11000192), Theater Hall 2 (map 30191000): warps a late PC back to Theater Lobby 1.
pub const THEATER_USHER_1: EventDef = event_def(11000192, "Script.M30191000.S11000192", EventKind::Npc, usher_1);

fn usher_1(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(theater_usher(ctx, 30180000))
}

/// Theater Usher (11000194), Theater Hall (map 30195000): warps a late PC back to Theater Lobby 3.
pub const THEATER_USHER_3: EventDef = event_def(11000194, "Script.M30195000.S11000194", EventKind::Npc, usher_3);

fn usher_3(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(theater_usher(ctx, 30182000))
}

/// Cocola (11000634), Theater Lobby 3 (map 30182000): no dialog.
pub const COCOLA: EventDef = event_def(11000634, "Script.M30182000.S11000634", EventKind::Npc, nothing);

/// Theater Lady (11000162), Theater Lobby 3 (map 30182000): no dialog.
pub const THEATER_LADY_3: EventDef = event_def(11000162, "Script.M30182000.S11000162", EventKind::Npc, nothing);

/// Theater Manager (11000262), Theater Lobby 3 (map 30182000): no dialog.
pub const THEATER_MANAGER_3: EventDef = event_def(11000262, "Script.M30182000.S11000262", EventKind::Npc, nothing);

/// Yaika's Supporter (11000633), Theater Lobby 3 (map 30182000): no dialog.
pub const YAIKA_SUPPORTER: EventDef = event_def(11000633, "Script.M30182000.S11000633", EventKind::Npc, nothing);

/// Theater Lady (11000163), Theater Lobby 4 (map 30183000): no dialog.
pub const THEATER_LADY_4: EventDef = event_def(11000163, "Script.M30183000.S11000163", EventKind::Npc, nothing);

/// Theater Manager (11000263), Theater Lobby 4 (map 30183000): no dialog.
pub const THEATER_MANAGER_4: EventDef = event_def(11000263, "Script.M30183000.S11000263", EventKind::Npc, nothing);

/// Theater Usher (11000193), Theater Hall (map 30193000): warps a late PC back to Theater Lobby 2.
pub const THEATER_USHER_2: EventDef = event_def(11000193, "Script.M30193000.S11000193", EventKind::Npc, usher_2);

fn usher_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(theater_usher(ctx, 30181000))
}

/// Theater Usher (11000195), Theater Hall 4 (map 30197000): warps a late PC back to Theater Lobby 4.
pub const THEATER_USHER_4: EventDef = event_def(11000195, "Script.M30197000.S11000195", EventKind::Npc, usher_4);

fn usher_4(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(theater_usher(ctx, 30183000))
}

// ---- Weapon Shop: Weapon Shop Clerk (11000004) --------------------------------------------------------------------

const WEAPON_CLERK: u32 = 11000004;
const WEAPON_CLERK_NAME: &str = "Weapon Shop Clerk";
/// Head gear that makes the clerk take the PC for a ghost during Halloween.
const GHOST_HATS: [u32; 14] = [
    50025800, 50024350, 50024351, 50024352, 50024353, 50024354, 50024355, 50024356, 50024357, 50024358, 50022500,
    50022600, 50022700, 50022800,
];

/// Weapon Shop Clerk (11000004), Weapon Shop (map 30012000): buys and sells weapons (shop 8).
pub const WEAPON_SHOP_CLERK: EventDef =
    event_def(WEAPON_CLERK, "Script.M30012000.S11000004", EventKind::Npc, weapon_shop_clerk);

fn weapon_shop_clerk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // intentional: the event flag is switched off right before the test, so the Halloween line stays silent
        let halloween = ctx.pc_mut(|pc| {
            pc.c_mask.set_flag(Halloween_00::EventActive, false);
            pc.c_mask.test_flag(Halloween_00::EventActive)
        })?;
        if halloween {
            let ghost = ctx
                .pc_mut(|pc| pc.inventory.equipment(EquipSlot::Head).is_some_and(|i| GHOST_HATS.contains(&i.id)))?;
            if ghost {
                ctx.say_npc_t(WEAPON_CLERK, 131, "Wait...?$R;$PAh... so you're a person!$R;I thought you were a ghost.$R;", WEAPON_CLERK_NAME)?;
            }
        }
        match ctx.select("Welcome!!", "", &["Buy items", "Sell items", "Do nothing"]).await? {
            1 => ctx.open_shop_buy(8).await?,
            2 => ctx.open_shop_sell(8).await?,
            _ => {}
        }
        ctx.say_npc_t(WEAPON_CLERK, 131, "Come back often!$R;", WEAPON_CLERK_NAME)
    })
}

// ---- Weapon Smithy: Weapon Smithy Clerk (11000159) ----------------------------------------------------------------

/// Weapon Smithy Clerk (11000159), Weapon Workshop (map 30013000): weapon, wand, bow, armor and smelting synthesis.
pub const WEAPON_SMITHY_CLERK: EventDef =
    event_def(11000159, "Script.M30013000.S11000159", EventKind::Npc, weapon_smithy_clerk);

fn weapon_smithy_clerk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Oh! This is the blacksmith shop$R;$RHere you can use the materials you've collected$Rto smelt iron and craft weapons$R;$RIs there a weapon you need?$R;")?;
        let opts = [
            "Commission a weapon",
            "Commission armor",
            "Commission metal smelting",
            "Commission a 'Bow'",
            "Nothing",
        ];
        match ctx.select("What would you like to do?", "", &opts).await? {
            1 => {
                let opts = ["Craft a weapon", "Craft a magic wand", "Craft a bow", "Cancel"];
                match ctx.select("What do you want to make?", "", &opts).await? {
                    1 => ctx.synthese(2010, 10, false).await,
                    2 => ctx.synthese(2021, 5, false).await,
                    3 => ctx.synthese(2034, 5, false).await,
                    _ => Ok(()),
                }
            }
            2 => ctx.synthese(2017, 5, false).await,
            3 => ctx.synthese(2051, 3, false).await,
            4 => ctx.synthese(2035, 5, false).await,
            _ => Ok(()),
        }
    })
}

// ---- Eastern Army Mansion: Commander's Office (map 30100000) ------------------------------------------------------

/// Commander Office Guard (11000033), Eastern Army Mansion Commander's Office (map 30100000): no dialog.
pub const COMMANDER_OFFICE_GUARD: EventDef =
    event_def(11000033, "Script.M30100000.S11000033", EventKind::Npc, nothing);

const COMMANDER: &str = "Eastern Knight Order Commander";
const LEATHER_ARMOR: u32 = 60300000;
const ORDER_CARD: u32 = 10041300;
const UPTOWN_PASS: u32 = 10042800;
const STRONG_ARMY: &str = "Is that so?... Our army is very strong,$Rcome back when you change your mind.$R;";
const WAITING: &str = "Is that so? Then I'll be waiting$R;Come find me anytime$R;";
const ACTION: &str = "Soon our army will receive missions.$RTrain hard for now$R;$RI look forward to seeing you in action$R;";
const ACTION_DOT: &str =
    "Soon our army will receive missions.$RTrain hard for now$R;$RI look forward to seeing you in action.$R;";

/// East Army Knight Commander (11000037), Eastern Army Mansion Commander's Office (map 30100000): Eastern Army
/// enlistment with the order card and the Acropolis pass, then the leather armor reward at 30 fame.
pub const EAST_ARMY_KNIGHT_COMMANDER: EventDef =
    event_def(11000037, "Script.M30100000.S11000037", EventKind::Npc, east_army_knight_commander);

fn east_army_knight_commander(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (east, armor, fame, name) = ctx.pc_mut(|pc| {
            let k = &pc.c_mask;
            (k.test_flag(Knights::JoinedEastArmy), k.test_flag(Knights::GotOrderLeatherArmor), pc.fame(), pc.name.clone())
        })?;
        if east {
            if !armor && fame > 29 {
                return leather_armor(ctx);
            }
            ctx.say_t(131, &format!("{name}?$R;Good timing!$R;"), COMMANDER)?;
            if ctx.select("What would you like to do?", "", &["Quest counter", "Nothing"]).await? == 2 {
                ctx.say_t(131, "I'll be ready whenever you need me!$R;", COMMANDER)?;
            }
            return Ok(());
        }
        if fame < 1 {
            ctx.say_t(131, "I am$Rthe Eastern Army Commander of the Acronia Mixed Knights Order$R;Our army is...$R;$P...??$R;$PYou haven't been in this city long, have you?$R;$RAm I right?$RYou can't fool my eyes$R;$RWe do recruit mercenaries.$RBut we don't need anyone of unknown origin$R;Build up your reputation in this city first, then come back$R;", COMMANDER)?;
            return ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::ToldCannotJoinOrder, true));
        }
        let (heard, joined) = ctx.pc_mut(|pc| {
            (pc.c_mask.test_flag(Knights::HeardEastArmyExplanation), pc.c_mask.test_flag(Knights::JoinedOrder))
        })?;
        if !heard && !joined {
            ctx.say_t(131, "Young one!$RI am Bruno, the Eastern Army Commander$R;of the Acronia Mixed Knights Order$R;Our order needs young people like you!$R;", COMMANDER)?;
            let opts = ["Join the Eastern Army", "Listen to a story about the Knights Order", "Don't listen"];
            return match ctx.select("What would you like to do?", "", &opts).await? {
                1 => confirm_join(ctx, ACTION, true).await,
                2 => {
                    ctx.say_t(131, "The Acronia Mixed Knights Order$Rwas formed to protect the city of freedom: Acropolis$R;$RIt's a coalition force sent by the world's four great nations$R;$PThe East Gate is managed by us,$Rthe Faiste Republic$R;$RBesides us, the Mixed Knights Order has$Rthe Western, Southern, and Northern Armies, four in total$R;Of course, we Eastern Army are the strongest.$R;$PAnd there's a perk to joining!$RMembers receive Faiste citizenship$R;With citizenship, you can travel freely in Paste,$Rand Paste's food is delicious!$R;So! How about joining our Eastern Army?$R;", COMMANDER)?;
                    ctx.pc_mut(|pc| {
                        pc.c_mask.set_flag(Knights::HeardOrderExplanation, true);
                        pc.c_mask.set_flag(Knights::HeardEastArmyExplanation, true);
                    })?;
                    want_to_join(ctx, ACTION_DOT, true).await
                }
                3 => ctx.say_t(131, STRONG_ARMY, COMMANDER),
                _ => Ok(()),
            };
        }
        if !joined && heard {
            ctx.say_t(131, "Oh, it's you$R;How about it?$RReady to join our Knights Order?$R;", COMMANDER)?;
            return want_to_join(ctx, ACTION, false).await;
        }
        ctx.say_t(131, "I am$Rthe Eastern Army Commander of the Acronia Mixed Knights Order$R;We are the strongest among the armies.$R;", COMMANDER)
    })
}

/// The leather armor reward for an Eastern Army member with more than 29 fame.
fn leather_armor(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "You've been working diligently lately$R;I've heard about it$R;$RHere, take this as a reward$R;$PThis is a military armor$R;I think you'll like it$R;Pretty cool!$R;", COMMANDER)?;
    // security: the armor is given only when it fits the bag, and the once-flag is set with it
    if ctx.check_inventory(LEATHER_ARMOR, 1)? {
        // gift: once per character, guarded by GotOrderLeatherArmor set in the same step
        ctx.give_item(LEATHER_ARMOR, 1, 0, 0)?;
        ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::GotOrderLeatherArmor, true))?;
        return ctx.say_t(131, "Got 'Eastern Army Leather Armor'$R;", COMMANDER);
    }
    ctx.say_t(131, "...$R;$PYour bag is too full, I can't give it to you$R;$RPlease drop some items or make space, then come back$R;", COMMANDER)
}

/// "Want to join?": join, decline or think it over.
async fn want_to_join(ctx: &mut ScriptCtx, action: &str, refuse_after_sign: bool) -> ScriptResult {
    match ctx.select("Want to join?", "", &["Join", "Don't join", "Think about it first"]).await? {
        1 => {
            ctx.say_t(131, "Oh! You're really joining!?$R;", COMMANDER)?;
            confirm_join(ctx, action, refuse_after_sign).await
        }
        2 => ctx.say_t(131, STRONG_ARMY, COMMANDER),
        3 => {
            ctx.say_t(131, WAITING, COMMANDER)?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::ConsideringJoiningOrder, true))
        }
        _ => Ok(()),
    }
}

/// "Do you really want to join the Eastern Army?" and the signing. With `refuse_after_sign` the commander's
/// refusal line follows the signing menu whatever was chosen.
async fn confirm_join(ctx: &mut ScriptCtx, action: &str, refuse_after_sign: bool) -> ScriptResult {
    let opts = ["Join", "Don't join", "Think about it"];
    match ctx.select("Do you really want to join the Eastern Army?", "", &opts).await? {
        1 => {
            ctx.say_t(131, "Good!$RThat's the spirit!$RNow sign this document!$R;", COMMANDER)?;
            ctx.play_sound(2030, false, 100, 50)?;
            ctx.say_t(131, "Received the document$R;", COMMANDER)?;
            match ctx.select("Will you sign?", "", &["Sign", "Give up after all"]).await? {
                1 => enlist(ctx, action)?,
                2 => ctx.say_t(131, STRONG_ARMY, COMMANDER)?,
                _ => {}
            }
            if refuse_after_sign {
                ctx.say_t(131, STRONG_ARMY, COMMANDER)?;
            }
            Ok(())
        }
        2 => ctx.say_t(131, STRONG_ARMY, COMMANDER),
        3 => {
            ctx.say_t(131, WAITING, COMMANDER)?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::ConsideringJoiningOrder, true))
        }
        _ => Ok(()),
    }
}

/// Signs the PC up: the order card, the Acropolis pass and the membership flags.
fn enlist(ctx: &mut ScriptCtx, action: &str) -> ScriptResult {
    // security: membership is checked again after the signing menu, so the card and pass are handed out once
    if ctx.pc_mut(|pc| pc.c_mask.test_flag(Knights::JoinedOrder) || pc.c_mask.test_flag(Knights::JoinedEastArmy))? {
        return Ok(());
    }
    ctx.say_t(131, "Hmm... excellent!$R;$RFrom now on,$Ryou are an apprentice corps member of$Rthe Acronia Mixed Knights Order Eastern Army$R;$PFirst, take this$R;", COMMANDER)?;
    // gift: once per character, guarded by JoinedEastArmy and JoinedOrder set in the same step
    ctx.give_item(ORDER_CARD, 1, 0, 0)?;
    ctx.play_sound(4006, false, 100, 50)?;
    ctx.say_npc_t(0, 131, "Got$R'Faiste Knights Order Card'$R;", COMMANDER)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::JoinedEastArmy, true))?;
    ctx.say_t(131, "This is your proof of$Rmembership in the Mixed Knights Order Eastern Army$R;$RIt's also Faiste citizenship,$Rkeep it safe$R;$PAnd here's your Acropolis pass$R;", COMMANDER)?;
    // gift: once per character, guarded by JoinedEastArmy and JoinedOrder set in the same step
    ctx.give_item(UPTOWN_PASS, 1, 0, 0)?;
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.say_npc_t(0, 131, "Got$R'Acropolis Pass'$R;", COMMANDER)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::GotUptownPass, true))?;
    ctx.say_t(131, action, COMMANDER)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::JoinedOrder, true))
}

/// Green Shield Priest (11000766), Eastern Army Mansion Commander's Office (map 30100000): explains legion and
/// party quests and offers the quest service desk.
pub const GREEN_SHIELD_PRIEST: EventDef =
    event_def(11000766, "Script.M30100000.S11000766", EventKind::Npc, green_shield_priest);

fn green_shield_priest(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Joining the operation?$R;$R\"Legion\" quests$R;can only be undertaken by legion members$R;Note that being in the same legion is enough$R;even if you're not in the same party$R;$P\"Party\" quests$R;can only be undertaken by party members$R;Please keep that in mind$R;")?;
        ctx.select("What will you do?", "", &["Quest Service Desk", "Do Nothing"]).await?;
        Ok(())
    })
}

// ---- Uptown East Drawbridge: Dark Feather (18001641) --------------------------------------------------------------

const DARK_FEATHER: &str = "Dark Feather";
const SUB_STEP: &str = "Tutorial_SubStep";
const CHITIN: u32 = 10001350;
const WILLY_DO_PLUSHIE: u32 = 10063700;

/// Dark Feather Alma (18001641), Uptown East Drawbridge (map 10023100): first tutorial step; trades a Chitin for a
/// Willy Do plushie after the Crawler hunt.
pub const DARK_FEATHER_ALMA: EventDef =
    event_def(18001641, "Script.M10023100.S18001641", EventKind::Npc, dark_feather_alma);

fn dark_feather_alma(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (done, sub) = ctx.pc_mut(|pc| (pc.c_mask.test_flag(TutorialStep::Step1Done), pc.c_int[SUB_STEP]))?;
        if done {
            return ctx.say_t(131, "Thanks for your help earlier!$R;$RYou did a great job!$R;", DARK_FEATHER);
        }
        if sub >= 2 {
            if ctx.count_item(CHITIN)? >= 1 {
                ctx.say_t(131, "Oh, you got the Chitin!$R;$RAnd you defeated the Crawlers too?$R;$PGreat work!$R;$PHere, take this as a reward!$R;", DARK_FEATHER)?;
                // security: the Chitin and the plushie change hands in one step; a full bag changes nothing
                if !ctx.exchange(&[(CHITIN, 1)], &[(WILLY_DO_PLUSHIE, 1)])? {
                    return Ok(());
                }
                ctx.say_npc_t(0, 0, "Received Willy Do Plushie!$R;", " ")?;
                ctx.say_t(131, "Now go report to Teacher Amis$R;at the Sky Garden!$R;", DARK_FEATHER)?;
                ctx.pc_mut(|pc| {
                    pc.c_mask.set_flag(TutorialStep::Step1Done, true);
                    pc.c_int[SUB_STEP] = 0;
                })?;
                return ctx.navigate(0, 0);
            }
            return ctx.say_t(131, "You still need to:$R;$P- Defeat Crawlers x5$R;$P- Gather Chitin x1$R;$RCome back when you're done!$R;", DARK_FEATHER);
        }
        ctx.say_t(131, "Hello there!$R;$RI'm Dark Feather.$R;$PTeacher Amis sent you?$R;$RThen you must be the new adventurer!$R;", DARK_FEATHER)?;
        ctx.say_t(131, "I have a small favor to ask.$R;$RThe Crawlers in East Akronia Plains$R;have been causing trouble.$R;$PCan you defeat 5 of them$R;and bring me 1 Chitin?$R;", DARK_FEATHER)?;
        if ctx.select("Accept the request?", "", &["Sure!", "Not right now"]).await? == 1 {
            ctx.say_t(131, "Thank you!$R;$RYou can find Crawlers in$R;East Akronia Plains.$R;$PDefeat 5 of them and gather$R;1 Chitin, then come back!$R;", DARK_FEATHER)?;
            ctx.pc_mut(|pc| pc.c_int[SUB_STEP] = 2)?;
            ctx.navigate(0, 0)
        } else {
            ctx.say_t(131, "No problem!$R;$RCome back when you're ready!$R;", DARK_FEATHER)
        }
    })
}

pub static EVENTS: &[EventDef] = &[
    THEATER_LADY_1,
    THEATER_MANAGER_1,
    THEATER_LADY_2,
    THEATER_MANAGER_2,
    THEATER_USHER_1,
    THEATER_USHER_3,
    COCOLA,
    THEATER_LADY_3,
    THEATER_MANAGER_3,
    YAIKA_SUPPORTER,
    THEATER_LADY_4,
    THEATER_MANAGER_4,
    THEATER_USHER_2,
    THEATER_USHER_4,
    WEAPON_SHOP_CLERK,
    WEAPON_SMITHY_CLERK,
    COMMANDER_OFFICE_GUARD,
    EAST_ARMY_KNIGHT_COMMANDER,
    GREEN_SHIELD_PRIEST,
    DARK_FEATHER_ALMA,
];
