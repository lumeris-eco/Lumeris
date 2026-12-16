//! Upper Town (map 10023000): the tavern stamp counter, the Legion Registry and its boards, the Dark Merchant, plus
//! the Domain shop of map 30069005.

use futures::future::BoxFuture;
use lumeris_db::actor::StampGenre;
use lumeris_db::global::PcGender;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_map_core::social::ring::{ELECTION_DAYS, OFFER_MINUTES, RingRefusal};
use lumeris_scripts::flags::Acropolisut_01;

/// The body of an NPC without dialog: the click only ends the event.
fn silent(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

// ---- Upper Town: Cafe Clerk Stamp Manager (11001258) ----------------------------------------------------------------

const STAMP_BOOK: u32 = 10029387;
const OLD_STAMP_BOOK: u32 = 10029388;
/// The item whose room in the bag stands for "a prize fits".
const ROOM_PROBE: u32 = 10000000;
const LIGHTER_BAG: &str = "I'd like to hand you the prize, so$R;please come back with a lighter bag.$R;...Hehe!$R;";
const ERASE_ALL: &str = "All the stamps recorded$R;in your stamp book will be erased.$R;Is that alright?$R;";
const ERASE_SPECIAL: &str = "The Special stamps recorded$R;in your stamp book will be erased.$R;Is that alright?$R;";
const HERE_SPECIAL: &str = "Here is the Special Complete$R;prize.$R;$RPlease accept it.$R;";
const GOT_SPECIAL: &str = "Got the Special Complete$R;prize!$R;";
const HERE_REGULAR: &str = "Here is the Regular Complete$R;prize.$R;$RPlease accept it.$R;";
const GOT_REGULAR: &str = "Got the Regular Complete$R;prize!$R;";
const HERE_HUNDRED: &str = "Here is the 100 Stamps Complete$R;prize.$R;$RPlease accept it.$R;";
const GOT_HUNDRED: &str = "Got the 100 Stamps Complete$R;prize!$R;";
const NOT_COLLECTED: &str = "Hmm?$R;It looks like that color stamp$R;isn't all collected yet.$R;";
const WHAT: &str = "What would you like?";
const CONFIRM: [&str; 2] = ["Don't exchange", "Exchange"];
const COLOR: &str = "Which color stamp do you want to exchange?";

/// The ten regular genres, in the order the counter checks and clears them.
const REGULAR: [StampGenre; 10] = [
    StampGenre::Pururu,
    StampGenre::Field,
    StampGenre::Coast,
    StampGenre::Wild,
    StampGenre::Cave,
    StampGenre::Snow,
    StampGenre::Colliery,
    StampGenre::Northan,
    StampGenre::IronSouth,
    StampGenre::SouthDungeon,
];
/// Every genre of the card: the regular ten, then Special.
const ALL: [StampGenre; 11] = [
    StampGenre::Pururu,
    StampGenre::Field,
    StampGenre::Coast,
    StampGenre::Wild,
    StampGenre::Cave,
    StampGenre::Snow,
    StampGenre::Colliery,
    StampGenre::Northan,
    StampGenre::IronSouth,
    StampGenre::SouthDungeon,
    StampGenre::Special,
];
/// The first colour page: options 3..=7 and the erase warning of each genre.
const PAGE_ONE: [(StampGenre, &str); 5] = [
    (StampGenre::Pururu, "The Red Pururu stamps recorded$R;in your stamp book will be erased.$R;Is that alright?$R;"),
    (StampGenre::Field, "The Purple Plains stamps recorded$R;in your stamp book will be erased.$R;Is that alright?$R;"),
    (StampGenre::Coast, "The Blue Coast stamps recorded$R;in your stamp book will be erased.$R;Is that alright?$R;"),
    (
        StampGenre::Wild,
        "The Light Blue Wilderness stamps recorded$R;in your stamp book will be erased.$R;Is that alright?$R;",
    ),
    (
        StampGenre::Cave,
        "The Green Continental Dungeon stamps recorded$R;in your stamp book will be erased.$R;Is that alright?$R;",
    ),
];
/// The second colour page: options 3..=7 and the erase warning of each genre.
const PAGE_TWO: [(StampGenre, &str); 5] = [
    (StampGenre::Snow, "The Yellow Snowland stamps recorded$R;in your stamp book will be erased.$R;Is that alright?$R;"),
    (
        StampGenre::Colliery,
        "The Orange Abandoned Coal Mine Dungeon stamps recorded$R;in your stamp book will be erased.$R;Is that alright?$R;",
    ),
    (
        StampGenre::Northan,
        "The Brown Northan Dungeon stamps recorded$R;in your stamp book will be erased.$R;Is that alright?$R;",
    ),
    (
        StampGenre::IronSouth,
        "The White Iron South stamps recorded$R;in your stamp book will be erased.$R;Is that alright?$R;",
    ),
    (
        StampGenre::SouthDungeon,
        "The Gray South Dungeon stamps recorded$R;in your stamp book will be erased.$R;Is that alright?$R;",
    ),
];

/// Cafe Clerk Stamp Manager (11001258), Upper Town (map 10023000): hands out the stamp book, trades the old Pururu
/// book and completed stamp genres for prizes, and reissues a lost stamp book.
pub const CAFE_CLERK_STAMP_MANAGER: EventDef =
    event_def(11001258, "Script.M10023000.S11001258", EventKind::Npc, cafe_clerk_stamp_manager);

fn cafe_clerk_stamp_manager(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(Acropolisut_01::GotHandbook))? {
            ctx.say_npc(0, 131, "...Oh?$R;Something that looks like a card has fallen here.$R;")?;
            if ctx.select("Pick it up?", "", &["No", "Yes"]).await? == 2 {
                // security: the once-flag is read again after the menu, so a second run cannot pick up another book
                let first = ctx.pc_mut(|pc| !pc.c_mask.test_flag(Acropolisut_01::GotHandbook))?;
                if first && ctx.check_inventory(STAMP_BOOK, 1)? {
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(Acropolisut_01::GotHandbook, true))?;
                    // gift: the stamp book is handed out once, guarded by the flag set on the line above
                    ctx.give_item(STAMP_BOOK, 1, 0, 0)?;
                    return ctx.say(131, "Ah, sorry about that.$R;Thank you for picking it up.$R;$RI was going to grab it later$R;but it fell outside the counter$R;and I just couldn't be bothered... Hehe!$R;$POh, that's right, if you'd like$R;please take this \"Monster Stamp Book\".$R;$RIt's a handy card for the$R;\"Monster Stamp Collection\"$R;we recently started at the tavern.$R;$PThere's a board over there with the$R;full details written on it,$R;so feel free to read it if you like.$R;");
                }
                if first {
                    ctx.play_sound(2041, false, 100, 50)?;
                    ctx.say_npc(0, 131, "Your bag is too full to carry it!$R;")?;
                }
            }
        }

        if ctx.count_item(OLD_STAMP_BOOK)? >= 1 {
            ctx.say(159, "Welcome.$R;What can I do for you today?$R;$R...Oh?$R;What a tattered$R;Monster Stamp Book this is.$R;$PUm... ah, this seems to be$R;a stamp book from 10 years ago.$R;$RThe stamp types and prizes$R;are a bit different from now.$R;Could it be your father's?$R;$PHehe, no problem.$R;I can still exchange it for prizes.$R;$ROf course, since these are prizes from back then,$R;they'll differ a bit from the current ones.$R;Please keep that in mind.$R;$PWell now, it looks like the Pururu stamps$R;are all collected.$R;$RShall I exchange them for a prize?$R;")?;
            if ctx.select(WHAT, "", &["No", "Yes"]).await? == 2 {
                if !ctx.check_inventory(ROOM_PROBE, 1)? {
                    return ctx.say(131, LIGHTER_BAG);
                }
                ctx.take_item(OLD_STAMP_BOOK, 1)?;
                ctx.give_random_treasure("STAMP_G")?;
                ctx.play_sound(4006, false, 100, 50)?;
                ctx.say_npc(0, 131, "Got the prize for the$R;10-year-old Pururu stamps!$R;")?;
                stamp_exit(ctx)?;
            }
        }

        ctx.say(159, "Welcome.$R;What can I do for you today?$R;")?;
        match ctx
            .select(WHAT, "", &["Nothing", "Exchange for a prize", "Get a new stamp book", "Just chat for a bit"])
            .await?
        {
            2 => stamp_prizes(ctx).await,
            3 => {
                // security: a new book is issued only to a PC that holds none, so the counter is no free item source
                if ctx.count_item(STAMP_BOOK)? >= 1 {
                    return Ok(());
                }
                if ctx.check_inventory(STAMP_BOOK, 1)? {
                    // gift: a replacement for a lost book, given only while the PC holds none (checked above)
                    ctx.give_item(STAMP_BOOK, 1, 0, 0)?;
                    ctx.say(131, "Oh my, did you lose it?$R;I'll issue a new stamp book right now.$R;")?;
                    ctx.show_effect(8013)?;
                    ctx.play_sound(3277, false, 100, 50)?;
                    return ctx.say(131, "Here, your new stamp book.$R;I've already stamped in all the$R;stamps you've collected so far.$R;$RDon't lose it again, okay?$R;...Hehehe!$R;");
                }
                ctx.play_sound(2041, false, 100, 50)?;
                ctx.say_npc(11001200, 131, "Your bag is too full to carry it!$R;")
            }
            4 => ctx.say(131, "These stamps,$R;the tavern master is the one$R;going around handing them out$R;to the monsters all by himself.$R;$R...Hehe!$R;"),
            _ => Ok(()),
        }
    })
}

/// Whether every genre of `genres` is complete.
fn complete(ctx: &mut ScriptCtx, genres: &[StampGenre]) -> Result<bool, ScriptError> {
    for &g in genres {
        if !ctx.check_stamp_genre(g)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Whether any genre of `genres` is complete.
fn any_complete(ctx: &mut ScriptCtx, genres: &[StampGenre]) -> Result<bool, ScriptError> {
    for &g in genres {
        if ctx.check_stamp_genre(g)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Clears every genre of `genres`.
fn clear(ctx: &mut ScriptCtx, genres: &[StampGenre]) -> ScriptResult {
    for &g in genres {
        ctx.clear_stamp_genre(g)?;
    }
    Ok(())
}

/// security: run after the last menu, right before a prize. True when `genres` (the price) are still complete and a
/// prize still fits the bag; a full bag gets the lighter-bag line, a card changed meanwhile ends the dialog.
fn still_paid(ctx: &mut ScriptCtx, genres: &[StampGenre]) -> Result<bool, ScriptError> {
    if !complete(ctx, genres)? {
        return Ok(false);
    }
    if !ctx.check_inventory(ROOM_PROBE, 1)? {
        ctx.say(131, LIGHTER_BAG)?;
        return Ok(false);
    }
    Ok(true)
}

/// The closing line after every prize.
fn stamp_exit(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say(131, "You can challenge Monster Stamp Collection$R;as many times as you like.$R;$RI'll be looking forward to$R;your next challenge!$R;...Hehe.$R;")
}

/// The completion fanfare: sound 2449, then `flashes` effects 9911 with a 333 ms client wait between them.
fn fanfare(ctx: &mut ScriptCtx, flashes: u32) -> ScriptResult {
    ctx.play_sound(2449, false, 100, 50)?;
    for i in 0..flashes {
        if i > 0 {
            ctx.wait(333)?;
        }
        ctx.show_effect(9911)?;
    }
    Ok(())
}

/// The prize exchange: opens the best prize menu that the card earns.
async fn stamp_prizes(ctx: &mut ScriptCtx) -> ScriptResult {
    if !ctx.check_inventory(ROOM_PROBE, 1)? {
        return ctx.say(131, LIGHTER_BAG);
    }
    if complete(ctx, &ALL)? {
        fanfare(ctx, 5)?;
        ctx.say(131, "All Complete!$R;$PCongratulations.$R;Would you like to exchange for the$R;All Complete prize?$R;")?;
        let options = [
            "Don't exchange",
            "All Complete prize",
            "Special Complete prize",
            "100 Stamps Complete prize",
            "Regular Complete prize",
        ];
        return match ctx.select("Which prize would you like?", "", &options).await? {
            2 => all_complete_prize(ctx).await,
            3 => special_prize(ctx).await,
            4 => hundred_prize(ctx).await,
            5 => regular_prize(ctx).await,
            _ => Ok(()),
        };
    }
    if ctx.check_stamp_genre(StampGenre::Special)? {
        fanfare(ctx, 3)?;
        ctx.say(131, "Special Complete!$R;$PCongratulations.$R;Would you like to exchange for the$R;Special Complete prize?$R;")?;
        let options = ["Don't exchange", "Special Complete prize", "Regular Complete prize"];
        return match ctx.select("Which prize would you like?", "", &options).await? {
            2 => special_prize(ctx).await,
            3 => regular_prize(ctx).await,
            _ => Ok(()),
        };
    }
    if complete(ctx, &REGULAR)? {
        fanfare(ctx, 3)?;
        ctx.say(131, "100 Stamps Complete!$R;$PCongratulations.$R;Would you like to exchange for the$R;100 Stamps Complete prize?$R;")?;
        let options = ["Don't exchange", "100 Stamps Complete prize", "Regular Complete prize"];
        return match ctx.select("Which prize would you like?", "", &options).await? {
            2 => hundred_prize(ctx).await,
            3 => regular_prize(ctx).await,
            _ => Ok(()),
        };
    }
    if any_complete(ctx, &REGULAR)? {
        fanfare(ctx, 1)?;
        ctx.say(131, "Regular Complete!$R;$PCongratulations.$R;Would you like to exchange for the$R;Regular Complete prize?$R;")?;
        if ctx.select(WHAT, "", &CONFIRM).await? == 2 {
            return regular_prize(ctx).await;
        }
        return Ok(());
    }
    ctx.say(131, "Aww, too bad.$R;Looks like the stamps aren't all collected yet...$R;")
}

/// The All Complete prize: one of three Boost Papa carry pets for the whole card.
async fn all_complete_prize(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say(131, ERASE_ALL)?;
    if ctx.select(WHAT, "", &CONFIRM).await? != 2 {
        return Ok(());
    }
    ctx.say(131, "Here is the All Complete$R;prize.$R;$RPlease accept it.$R;")?;
    let options =
        ["Cancel", "Carry Pet - Boost Papa", "Carry Pet - Boost Papa (Light)", "Carry Pet - Boost Papa (Dark)"];
    let pet = match ctx.select(WHAT, "", &options).await? {
        2 => 10057600,
        3 => 10057650,
        4 => 10057651,
        _ => return Ok(()),
    };
    if !still_paid(ctx, &ALL)? {
        return Ok(());
    }
    ctx.play_sound(4006, false, 100, 50)?;
    ctx.say_npc(0, 131, "Got the All Complete$R;prize!$R;")?;
    // gift: paid with the whole stamp card, checked above and cleared right after in the same step
    ctx.give_item(pet, 1, 0, 0)?;
    clear(ctx, &ALL)?;
    stamp_exit(ctx)
}

/// The Special Complete prize: one STAMP_A draw for the Special genre.
async fn special_prize(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say(131, ERASE_SPECIAL)?;
    if ctx.select(WHAT, "", &CONFIRM).await? != 2 || !still_paid(ctx, &[StampGenre::Special])? {
        return Ok(());
    }
    ctx.say(131, HERE_SPECIAL)?;
    ctx.play_sound(4006, false, 100, 50)?;
    ctx.say_npc(0, 131, GOT_SPECIAL)?;
    // gift: paid with the Special genre, checked above and cleared right after in the same step
    ctx.give_random_treasure("STAMP_A")?;
    ctx.clear_stamp_genre(StampGenre::Special)?;
    stamp_exit(ctx)
}

/// The 100 Stamps Complete prize: a STAMP_C/D/E draw or the hit-or-miss STAMP_F draw for the ten regular genres.
async fn hundred_prize(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say(131, "All stamps recorded in your stamp book$R;except the Special stamps$R;will be erased. Is that alright?$R;")?;
    if ctx.select(WHAT, "", &CONFIRM).await? != 2 {
        return Ok(());
    }
    let options = [
        "Cancel after all",
        "Weapon prizes",
        "Armor prizes",
        "Furniture prizes",
        "Try a hit-or-miss challenge",
    ];
    let group = loop {
        match ctx.select("What kind of item do you want?", "", &options).await? {
            2 => break "STAMP_C",
            3 => break "STAMP_D",
            4 => break "STAMP_E",
            5 => {
                ctx.say(131, "The hit-or-miss challenge is$R;heaven if you win, hell if you lose.$R;$RIt's an extremely high-stakes$R;lineup of prizes.$R;$RPlease choose with that in mind.$R;")?;
                // security: "Pick a different prize" shows the prize menu again; it never erases the card without a
                // prize
                if ctx.select(WHAT, "", &["Pick a different prize", "Try the hit-or-miss challenge"]).await? == 2 {
                    break "STAMP_F";
                }
            }
            _ => return Ok(()),
        }
    };
    if !still_paid(ctx, &REGULAR)? {
        return Ok(());
    }
    ctx.say(131, HERE_HUNDRED)?;
    // gift: paid with the ten regular genres, checked above and cleared below in the same step
    ctx.give_random_treasure(group)?;
    ctx.play_sound(4006, false, 100, 50)?;
    ctx.say_npc(0, 131, GOT_HUNDRED)?;
    clear(ctx, &REGULAR)?;
    stamp_exit(ctx)
}

/// The Regular Complete prize: one STAMP_B draw for one completed colour, picked over two pages.
async fn regular_prize(ctx: &mut ScriptCtx) -> ScriptResult {
    let page_one = [
        "Don't exchange",
        "Next page",
        "Red Pururu Stamp",
        "Purple Plains Stamp",
        "Blue Coast Stamp",
        "Light Blue Wilderness Stamp",
        "Green Continental Dungeon Stamp",
    ];
    let page_two = [
        "Don't exchange",
        "Previous page",
        "Yellow Snowland Stamp",
        "Orange Abandoned Coal Mine Dungeon Stamp",
        "Brown Northan Dungeon Stamp",
        "White Iron South Stamp",
        "Gray South Dungeon Stamp",
    ];
    loop {
        let (genre, erase) = match ctx.select(COLOR, "", &page_one).await? {
            2 => match ctx.select(COLOR, "", &page_two).await? {
                2 => continue,
                n @ 3..=7 => PAGE_TWO[usize::from(n - 3)],
                _ => return Ok(()),
            },
            n @ 3..=7 => PAGE_ONE[usize::from(n - 3)],
            _ => return Ok(()),
        };
        if !ctx.check_stamp_genre(genre)? {
            ctx.say(131, NOT_COLLECTED)?;
            continue;
        }
        ctx.say(131, erase)?;
        if ctx.select(WHAT, "", &CONFIRM).await? != 2 || !still_paid(ctx, &[genre])? {
            return Ok(());
        }
        ctx.say(131, HERE_REGULAR)?;
        ctx.play_sound(4006, false, 100, 50)?;
        ctx.say_npc(0, 131, GOT_REGULAR)?;
        // gift: paid with the chosen genre, checked above and cleared right after in the same step
        ctx.give_random_treasure("STAMP_B")?;
        ctx.clear_stamp_genre(genre)?;
        return stamp_exit(ctx);
    }
}

/// Celebration Teddy (13000134), Upper Town (map 10023000): no dialog.
pub const CELEBRATION_TEDDY: EventDef = event_def(13000134, "Script.M10023000.S13000134", EventKind::Npc, silent);

// ---- Upper Town: Legion Registry (11000250, 12001053, 12001054) -----------------------------------------------------

const LEGION_MANAGER: &str = "Legion Manager";
const LEGION_FEE: i64 = 10000;
/// The input box type that the client shows as a name entry.
const INPUT_NAME: i32 = 4;
const REGISTRY_WELCOME: &str = "Welcome to the Legion Registry. What can I do for you?";
const INFO_OPTIONS: [&str; 5] =
    ["Create a Legion (paid)", "Disband Legion", "Change Legion Leader", "Set Legion Emblem", "Nothing"];

/// Legion Manager (11000250), Upper Town (map 10023000): introduces legions, creates one for 10,000 gold and
/// explains the registry; leader and member menus for PCs in a legion.
pub const CORPS_ADMINISTRATOR: EventDef =
    event_def(11000250, "Script.M10023000.S11000250", EventKind::Npc, corps_administrator);

fn corps_administrator(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let talked = ctx.pc_mut(|pc| {
            let t = pc.c_mask.test_flag(Acropolisut_01::TalkedToLegionManager);
            pc.c_mask.set_flag(Acropolisut_01::TalkedToLegionManager, true);
            t
        })?;
        if !talked {
            ctx.say_t(111, "Welcome to the Legion Registry!$R;$RDo you know what a 'Legion' is?$R;$PA 'Legion' is like a semi-permanent party,$R;starting with up to 16 members.$R;$PIn the near future,$R;legions will be able to ally with each other,$R;potentially forming massive groups,$R;something to look forward to!$R;$POh right!$R;$RMembers of the same legion can$R;chat together through the legion chat system!$R;$PYou can talk to your legion members anytime,$R;so be sure to give it a try!!$R;", LEGION_MANAGER)?;
        }

        // `None` = no legion; `Some(true)` = the PC leads its legion.
        let leads = ctx.with(|w, h| {
            let pc = w.pc(h.pc).map_err(|_| ScriptError::PcGone)?;
            Ok(pc.ring_id.map(|id| w.social.rings.get(&id).is_some_and(|r| r.leader == pc.char_id)))
        })??;
        match leads {
            None => {
                let options = ["Create a Legion (10,000 gold)", "How to use the Legion Registry", "Nothing"];
                match ctx.select(REGISTRY_WELCOME, "", &options).await? {
                    1 => create_legion(ctx).await,
                    2 => legion_info(ctx).await,
                    _ => Ok(()),
                }
            }
            Some(true) => legion_leader(ctx).await,
            Some(false) => legion_member(ctx).await,
        }
    })
}

/// The leader menu: disband, hand the leader role to a member standing near, or the registry help.
async fn legion_leader(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(111, "Welcome, Legion Leader!!$R;$PI've been waiting for you!$R;", LEGION_MANAGER)?;
    election_notice(ctx)?;
    let options = ["Disband Legion", "Change Legion Leader", "How to use the Legion Registry", "Nothing"];
    match ctx.select(REGISTRY_WELCOME, "", &options).await? {
        1 => {
            let sure = ["Yes, I'm sure I want to disband", "Cancel"];
            if ctx.select("Are you sure you want to disband the legion?", "", &sure).await? != 1 {
                return Ok(());
            }
            match ctx.ring_disband()? {
                Ok(()) => ctx.say_t(131, "The legion has been disbanded.$R;$RThank you for everything!$R;", LEGION_MANAGER),
                Err(RingRefusal::Election) => ctx.say_t(131, ELECTION_RUNNING, LEGION_MANAGER),
                Err(_) => Ok(()),
            }
        }
        2 => hand_over(ctx).await,
        3 => legion_info(ctx).await,
        _ => Ok(()),
    }
}

const ELECTION_RUNNING: &str = "A leader election is under way!$R;$RNothing can be changed$R;until the vote is over.$R;";

/// Tells a member about the running leader election.
fn election_notice(ctx: &mut ScriptCtx) -> ScriptResult {
    let Some(e) = ctx.ring_election()? else { return Ok(()) };
    let ends = e.ends.format("%Y/%m/%d %H:%M");
    ctx.say_t(111, &format!("A leader election is under way!$R;$RCandidate: {}$R;Voting ends: {ends}$R;", e.candidate), LEGION_MANAGER)
}

/// The leader names a member standing near; that member accepts here.
async fn hand_over(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.ring_election()?.is_some() {
        return ctx.say_t(131, ELECTION_RUNNING, LEGION_MANAGER);
    }
    // known gap: at most 9 names fit the select window, in ring order; a paged list if rings this close get larger
    let members: Vec<_> = ctx.ring_nearby_members()?.into_iter().take(9).collect();
    if members.is_empty() {
        return ctx.say_t(131, "The member who will take over$R;must be standing right here with you!$R;", LEGION_MANAGER);
    }
    let mut names: Vec<&str> = members.iter().map(|(_, n)| n.as_str()).collect();
    names.push("Cancel");
    let pick = usize::from(ctx.select("Who will be the new Legion Leader?", "", &names).await?);
    let Some((target, name)) = members.get(pick.wrapping_sub(1)) else { return Ok(()) };
    match ctx.ring_offer_master(*target)? {
        Ok(()) => ctx.say_t(
            111,
            &format!("Understood!$R;$R{name} only has to talk to me$R;within {OFFER_MINUTES} minutes and accept,$R;and the role is theirs!$R;"),
            LEGION_MANAGER,
        ),
        Err(_) => ctx.say_t(131, "The member who will take over$R;must be standing right here with you!$R;", LEGION_MANAGER),
    }
}

/// The member menu: accept a handover, stand in or vote in the leader election, or the registry help.
async fn legion_member(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.ring_has_offer()? {
        ctx.say_t(111, "Your Legion Leader wants to hand$R;the leader role over to you!$R;", LEGION_MANAGER)?;
        if ctx.select("Become the new Legion Leader?", "", &["Accept", "Decline"]).await? == 1 {
            return match ctx.ring_accept_master()? {
                Ok(()) => ctx.say_t(131, "Congratulations!$R;$RYou are the new Legion Leader!!$R;", LEGION_MANAGER),
                Err(_) => ctx.say_t(131, "The offer is no longer valid.$R;", LEGION_MANAGER),
            };
        }
    }
    election_notice(ctx)?;
    let options = ["Change Legion Leader", "How to use the Legion Registry", "Nothing"];
    match ctx.select(REGISTRY_WELCOME, "", &options).await? {
        1 => match ctx.ring_election()? {
            Some(e) if e.mine => ctx.say_t(131, "You are the candidate!$R;$RPlease wait for the vote to end.$R;", LEGION_MANAGER),
            Some(e) if e.voted => ctx.say_t(131, "You have already voted.$R;$RPlease wait for the vote to end.$R;", LEGION_MANAGER),
            Some(e) => {
                let q = format!("Agree that {} becomes the Legion Leader?", e.candidate);
                if ctx.select(&q, "", &["Agree", "Cancel"]).await? != 1 {
                    return Ok(());
                }
                match ctx.ring_vote()? {
                    Ok(()) => ctx.say_t(131, "Your vote has been counted!$R;", LEGION_MANAGER),
                    Err(_) => ctx.say_t(131, "The vote is already over.$R;", LEGION_MANAGER),
                }
            }
            None => {
                ctx.say_t(111, "When a regular member applies to change the Legion Leader,$R;members must participate in the leader election!!$R;$RWill you participate in the leader election?$R;", LEGION_MANAGER)?;
                let options = ["Participate", "Cancel"];
                if ctx.select("Will you participate in the leader election?", "", &options).await? != 1 {
                    return Ok(());
                }
                match ctx.ring_stand()? {
                    Ok(()) => ctx.say_t(
                        131,
                        &format!("You are now the candidate!$R;$RThe vote lasts {ELECTION_DAYS} days.$R;If more than half of the members agree,$R;you become the new Legion Leader!$R;"),
                        LEGION_MANAGER,
                    ),
                    Err(_) => ctx.say_t(131, ELECTION_RUNNING, LEGION_MANAGER),
                }
            }
        },
        2 => legion_info(ctx).await,
        _ => Ok(()),
    }
}

/// Asks for a legion name and creates the legion for 10,000 gold; a name too long or taken asks again.
fn create_legion(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.gold())? < LEGION_FEE {
            return ctx.say_t(131, "You need 10,000 gold to form a legion!$R;", LEGION_MANAGER);
        }
        let name = ctx.input_box("Please enter a legion name", INPUT_NAME).await?;
        if name.is_empty() {
            return Ok(());
        }
        if name.chars().count() > 24 {
            ctx.say_t(131, "You can't use this name!$R;$RPlease check the character count and try again!$R;(Max 12 Chinese chars / 24 English chars)$R;", LEGION_MANAGER)?;
            // a name over the limit is never registered; only the new entry counts
            return create_legion(ctx).await;
        }
        // security: the fee is taken before the legion is created, checked after the name entry, and only from a PC
        // still outside a legion; a taken name refunds it
        let paid = ctx.pc_mut(|pc| {
            let ok = pc.ring_id.is_none() && pc.gold() >= LEGION_FEE;
            if ok {
                pc.set_gold(pc.gold() - LEGION_FEE);
            }
            ok
        })?;
        if !paid {
            return Ok(());
        }
        if ctx.create_ring(&name).await?.is_some() {
            ctx.play_sound(4006, false, 100, 50)?;
            return ctx.say_t(111, "Successfully created a new legion!!$R;$PFrom now on,$R;you are this legion's 'Legion Leader'!$R;$RBe sure to make it a great legion,$R;good luck!!$R;", LEGION_MANAGER);
        }
        ctx.pc_mut(|pc| pc.set_gold(pc.gold() + LEGION_FEE))?;
        ctx.say_t(131, "Sorry, a legion with this name already exists.$R;", LEGION_MANAGER)?;
        create_legion(ctx).await
    })
}

/// The registry help: one topic per pick until "Nothing".
async fn legion_info(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(111, "Here you can organize a legion,$R;or handle Legion Leader changes!$R;$PAlso,$R;you can set the legion list in your friends list anytime,$R;take a look when you have time!$R;", LEGION_MANAGER)?;
    let mut selection = ctx.select("What information would you like?", "", &INFO_OPTIONS).await?;
    while selection != 5 {
        match selection {
            1 => ctx.say_t(111, "Anyone outside a legion$R;cannot establish one.$R;$RThe person who forms a legion$R;becomes its leader immediately.$R;$PThe leader is also called the 'Legion Leader'!!$R;$RThey have various rights to manage and configure the legion.$R;$POne more thing to note,$R;forming a legion requires a fee,$R;totaling 10,000 gold!!$R;", LEGION_MANAGER)?,
            2 => ctx.say_t(111, "It means exactly what it sounds like — disbanding the legion!$R;$RHowever, this is the Legion Leader's right,$R;other members cannot do it!$R;", LEGION_MANAGER)?,
            3 => ctx.say_t(111, "If you want to change the leader,$R;the procedure depends on the current leader's settings.$R;$RIf another member applies for the change,$R;the procedure will be different.$R;$PIf the current leader applies,$R;they just need to come here with the candidate,$R;and the position can be transferred.$R;$PIf a member other than the leader applies,$R;they first become a leadership candidate,$R;and all members vote yes or no,$R;if a majority votes yes,$R;the candidate becomes the new leader!!$R;", LEGION_MANAGER)?,
            4 => ctx.say_t(111, "Legions with sufficient prestige$R;can set an emblem to represent themselves.$R;$POnly you, as the Legion Leader,$R;can set the emblem!!$R;$RTo set a legion emblem,$R;the legion's prestige must be 300 or higher,$R;:then you can set it in the$R;data/sprite/emblem folder under the ECO game directory.$R;Use a blank image,$R;create a unique legion emblem,$R;and register it directly.$R;$PSo go and make a beautiful emblem,$R;give it a try!!$R;", LEGION_MANAGER)?,
            _ => {}
        }
        selection = ctx.select("What would you like to ask about?", "", &INFO_OPTIONS).await?;
    }
    Ok(())
}

/// Legion Recruitment Bulletin Board 1 (12001053), Upper Town (map 10023000): no dialog.
pub const CORPS_RECRUITMENT_BOARD_1: EventDef =
    event_def(12001053, "Script.M10023000.S12001053", EventKind::Npc, silent);

/// Legion Recruitment Bulletin Board 2 (12001054), Upper Town (map 10023000): no dialog.
pub const CORPS_RECRUITMENT_BOARD_2: EventDef =
    event_def(12001054, "Script.M10023000.S12001054", EventKind::Npc, silent);

// ---- Upper Town: Dark Merchant (11001692) ---------------------------------------------------------------------------

/// Dark Merchant (11001692), Upper Town (map 10023000): opens shop 414.
pub const DARK_MERCHANT: EventDef = event_def(11001692, "Script.M10023000.S11001692", EventKind::Npc, dark_merchant);

fn dark_merchant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.select("What do you want?", "", &["Buy", "Cancel"]).await? == 1 {
            ctx.open_shop_buy(414).await?;
        }
        Ok(())
    })
}

// ---- Domain (20010025) -----------------------------------------------------------------------------------------------

/// Domain (20010025), map 30069005: the coal miner's pitch and shop 2013, then Aluma's line to a male PC.
pub const DOMAIN: EventDef = event_def(20010025, "Script.M30069005.S20010025", EventKind::Npc, domain);

fn domain(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(11002282, 131, "As an excellent coal miner,$R;I have to recommend you some daily essentials!$R;\"Clay\"$R;Mine is high quality and cheap, don't miss it!", "Domain")?;
        ctx.say_npc_t(11002282, 131, "Of course$R;there are also some artifacts dug up from the Tower of Light$R;", "Domain")?;
        ctx.say_npc_t(20010014, 131, ".....", "Destruction RX1 - Aluma")?;
        ctx.open_shop_buy(2013).await?;
        if ctx.pc_mut(|pc| pc.gender)? == PcGender::Male {
            ctx.say_npc_t(20010014, 131, "Hey, Yarana Yikar?", "Domain")?;
        }
        Ok(())
    })
}

pub static EVENTS: &[EventDef] = &[
    CAFE_CLERK_STAMP_MANAGER,
    CELEBRATION_TEDDY,
    CORPS_ADMINISTRATOR,
    CORPS_RECRUITMENT_BOARD_1,
    CORPS_RECRUITMENT_BOARD_2,
    DARK_MERCHANT,
    DOMAIN,
];
