//! Downtown (map 10024000) NPCs: travelling merchants, cellar boards, the Dark Magus and Merchant job-change helpers,
//! Dr. Everything, the Famous Old Lady and the DEM daily EP claim.

use futures::future::BoxFuture;
use lumeris_db::global::{PcJob, PcRace};
use lumeris_db::item::EquipSlot;
use lumeris_map_core::pc::today;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, QuestTexts, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::{
    Acropolisut_01, Acropolisut_Pass_02, Halloween_00, Hearts_Gift, JobBasic_08, JobBasic_12, Knights, LV35_Clothes_02,
    LV35_Clothes_03, LV35_Clothes_04, Lv35Clothes01, Neko_03, Neko_05, TutorialStep,
};

/// The body of an NPC without dialog: the click only ends the event.
fn silent(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

// ---- Backpack Merchants (Traveling) -------------------------------------------------------------------------------

/// Backpack Merchant (Traveling) (11000622), Downtown (map 10024000): no dialog.
pub const BACKPACK_MERCHANT_622: EventDef =
    event_def(11000622, "Script.M10024000.S11000622", EventKind::Npc, silent);

/// Backpack Merchant (Traveling) (11000623), Downtown (map 10024000): no dialog.
pub const BACKPACK_MERCHANT_623: EventDef =
    event_def(11000623, "Script.M10024000.S11000623", EventKind::Npc, silent);

// ---- Bear Alma (18001600) -----------------------------------------------------------------------------------------

/// Bear Alma (18001600), Downtown (map 10024000): sends tutorial players to Pepen at the Weapon Shop.
pub const BEAR_ALMA: EventDef = event_def(18001600, "Script.M10024000.S18001600", EventKind::Npc, bear_alma);

fn bear_alma(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(TutorialStep::Step7Done))? {
            return ctx.say_t(131, "Hello again!$R;$RI hope you like your new outfit!$R;", "Bear");
        }
        ctx.say_t(131, "Oh, you're here to see Pepen?$R;$RShe's at the Weapon Shop.$R;$PGo talk to her!$R;", "Bear")?;
        ctx.navigate(0, 0)
    })
}

// ---- Bernio (18000160) --------------------------------------------------------------------------------------------

/// Bernio (18000160), Downtown (map 10024000): no dialog.
pub const BERNIO: EventDef = event_def(18000160, "Script.M10024000.S18000160", EventKind::Npc, silent);

// ---- Black (11000079) ---------------------------------------------------------------------------------------------

const BLACK: u32 = 11000079;
const BLACK_TOPICS: [&str; 5] = [
    "About 'Dark Magic'",
    "About 'Elements'",
    "What are the benefits of becoming a Dark Magus?",
    "What kinds of magic are there?",
    "No thanks",
];

/// Black (11000079), Downtown (map 10024000): explains Dark Magic during the Dark Magus job-change quest.
pub const BLACK_NPC: EventDef = event_def(BLACK, "Script.M10024000.S11000079", EventKind::Npc, black);

fn black(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (chose, titania, darkened) = ctx.pc_mut(|pc| {
            (
                pc.c_mask.test_flag(JobBasic_08::ChoseMagicStriker),
                pc.race == PcRace::Titania,
                pc.c_mask.test_flag(JobBasic_08::HeartDarkenedBySpirit),
            )
        })?;
        if chose && (!titania || darkened) {
            return dark_magus_quest(ctx).await;
        }
        ctx.say_npc_t(BLACK, 131, "...$R;$RGo away! Go away!$R;", "Black")
    })
}

/// Black's Dark Magic lessons.
async fn dark_magus_quest(ctx: &mut ScriptCtx) -> ScriptResult {
    let (heard, name) =
        ctx.pc_mut(|pc| (pc.c_mask.test_flag(JobBasic_08::HeardDarkMagicLesson), pc.name.clone()))?;
    let intro = format!(
        "{name}, right?$R;$RI heard from the 'Black Sanctuary Priest',$R;you want to learn more about 'Dark Magic'.$R;$RPay attention and listen well!$R;"
    );
    if !heard {
        ctx.say_npc_t(BLACK, 131, &intro, "Black")?;
        match ctx.select("Do you want to learn about 'Dark Magic'?", "", &["I'd like to know", "Not really..."]).await? {
            1 => ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic_08::HeardDarkMagicLesson, true))?,
            2 => return Ok(()),
            _ => {}
        }
    } else {
        ctx.say_npc_t(BLACK, 131, "You again?$R;What an annoying fellow...$R;", "Black")?;
        ctx.say_npc_t(BLACK, 131, &intro, "Black")?;
    }
    let mut selection = ctx.select("What would you like to know?", "", &BLACK_TOPICS).await?;
    while selection != 5 {
        match selection {
            1 => ctx.say_npc_t(BLACK, 131, "'Dark Magic' is one type of 'Elemental Magic'.$R;$P'Elemental Magic' is magic that draws upon$R;the power of one of the spirits, like Fire, Water, Light, or Dark.$R;$PIn our magic,$R;we use the power of the 'Dark' spirit.$R;$P'Dark Element' magic generally exists$R;to harm enemies.$R;$RHehehe...$R;", "Black")?,
            2 => ctx.say_npc_t(BLACK, 131, "There are six elements in total: 'Fire/Water/Wind/Earth/Light'$R;and the 'Dark' that we use.$R;$PThere are also strength relationships between elements.$R;An old saying goes...$R;$P'Light' devours 'Dark',$R;'Dark' devours 'Everything'.$R;$P'Everything' in turn devours 'Light'.$R;$PThe 'Everything' mentioned here refers to$R;the four elements: Fire, Water, Wind, and Earth.$R;$PWhat's important is that$R;almost all monsters$R;belong to one of these four elements.$R;$PYou know what I'm saying, right?$R;Which means, 'Dark' stands above all monsters...$R;$RHehehe...$R;", "Black")?,
            3 => ctx.say_npc_t(BLACK, 131, "A 'Dark Magus' can wield simple weapons$R;like daggers and short swords.$R;$PIf you enjoy close combat,$R;skill in handling weapons isn't bad either.$R;$PIt's a bit different from other mages who$R;are weak in close combat!$R;$RHehehe...$R;", "Black")?,
            4 => ctx.say_npc_t(BLACK, 131, "Hehe...$R;$RI'll tell you a little, then!$R;$PFirst is$R;the 'Dark Element' attack spell 'Power of Dark Spirit'!$R;$RThis spell$R;has no effect on 'Light Element' monsters,$R;so be careful!$R;$PNext is 'One-Hit Strike'!$R;$RThis is a method of attacking with blunt weapons,$R;an exclusive close-combat skill.$R;$PThen 'Silence Curse'!$R;$RThis spell is effective against monsters$R;that use troublesome skills.$R;$PFinally, 'Evil Spirit Knowledge'!$R;$RFor those of the 'Undead' who cling to this world even after death,$R;learning this increases related knowledge,$R;and you might even pick up rare items...$R;", "Black")?,
            _ => {}
        }
        selection = ctx.select("What would you like to know?", "", &BLACK_TOPICS).await?;
    }
    ctx.say_npc_t(BLACK, 131, "Are you really sure about this?$R;", "Black")
}

// ---- Caroline (11000108) ------------------------------------------------------------------------------------------

/// Carolyne (11000108), Downtown (map 10024000): transport quest source and destination texts.
pub const CAROLINE: EventDef = EventDef {
    texts: QuestTexts {
        transport_source: "Are you the one I asked to help?$R;These old bones can't carry it any further... please...;",
        transport_dest: "Hope it didn't go past its time!$R;Thanks for your hard work;",
        transport_complete_src: "Thank you for handling something so important for me...$R;I really appreciate it...$R;Your reward has been sent to the tavern...;",
        transport_complete_dest: "Thanks for your hard work;",
        ..QuestTexts::DEFAULT
    },
    ..event_def(11000108, "Script.M10024000.S11000108", EventKind::Npc, silent)
};

// ---- Cellar boards ------------------------------------------------------------------------------------------------

/// East Underground Bulletin Board 1 (12001157), Downtown (map 10024000): no dialog.
pub const CELLAR_EAST_BOARD_1: EventDef =
    event_def(12001157, "Script.M10024000.S12001157", EventKind::Npc, silent);

/// East Underground Bulletin Board 2 (12001153), Downtown (map 10024000): no dialog.
pub const CELLAR_EAST_BOARD_2: EventDef =
    event_def(12001153, "Script.M10024000.S12001153", EventKind::Npc, silent);

/// North Underground Bulletin Board 1 (12001160), Downtown (map 10024000): no dialog.
pub const CELLAR_NORTH_BOARD_1: EventDef =
    event_def(12001160, "Script.M10024000.S12001160", EventKind::Npc, silent);

/// North Underground Bulletin Board 2 (12001156), Downtown (map 10024000): no dialog.
pub const CELLAR_NORTH_BOARD_2: EventDef =
    event_def(12001156, "Script.M10024000.S12001156", EventKind::Npc, silent);

/// South Underground Bulletin Board 1 (12001159), Downtown (map 10024000): no dialog.
pub const CELLAR_SOUTH_BOARD_1: EventDef =
    event_def(12001159, "Script.M10024000.S12001159", EventKind::Npc, silent);

/// South Underground Bulletin Board 2 (12001155), Downtown (map 10024000): no dialog.
pub const CELLAR_SOUTH_BOARD_2: EventDef =
    event_def(12001155, "Script.M10024000.S12001155", EventKind::Npc, silent);

/// West Underground Bulletin Board 1 (12001158), Downtown (map 10024000): no dialog.
pub const CELLAR_WEST_BOARD_1: EventDef =
    event_def(12001158, "Script.M10024000.S12001158", EventKind::Npc, silent);

/// West Underground Bulletin Board 2 (12001154), Downtown (map 10024000): no dialog.
pub const CELLAR_WEST_BOARD_2: EventDef =
    event_def(12001154, "Script.M10024000.S12001154", EventKind::Npc, silent);

// ---- Joker's Big Brother (18000394) -------------------------------------------------------------------------------

const JOKER: u32 = 18000394;

/// Unemployed Book: Free Travel, the book of the "Free Travel" tutorial (event 90000450 in item_engine_23.rs).
const FREE_TRAVEL_BOOK: u32 = 10048018;
/// Character variable shared with item_engine_23.rs: bits 0-2 are the three NPCs the book was opened near; bit 3 marks
/// the tutorial finished.
const FREE_TRAVEL: &str = "FreeTravelBook";
const FREE_TRAVEL_DONE: i32 = 0b1000;
/// Navi steps of the tutorial (naviinfo.csv): use the book before him, report to him.
const NAVI_USE_BOOK: u32 = 10000650;
const NAVI_REPORT: u32 = 10000670;

/// Joker's Big Brother (18000394), Downtown (map 10024000): the "Free Travel" tutorial for a Novice who keeps no job
/// (http://colorfulacronia.blogspot.com/2012/10/tutorial-guides-entry-4a.html), otherwise small talk.
pub const CLOWN_BRO: EventDef = event_def(JOKER, "Script.M10024000.S18000394", EventKind::Npc, clown_bro);

fn clown_bro(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (novice, state) = ctx.pc_mut(|pc| (pc.job == PcJob::NOVICE, pc.c_int[FREE_TRAVEL]))?;
        let has_book = ctx.count_item(FREE_TRAVEL_BOOK)? > 0;
        let done = state & FREE_TRAVEL_DONE != 0;
        if has_book && done {
            // security: a second book (e.g. kept in the warehouse) is taken back, so the rewards come once
            ctx.take_item(FREE_TRAVEL_BOOK, 1)?;
            ctx.pc_mut(|pc| pc.c_int[FREE_TRAVEL] = FREE_TRAVEL_DONE)?;
            // guess: the text
            return ctx.say_npc_t(JOKER, 131, "You've already seen the town.$R;I'll take that book back.$R;", "Joker's Big Brother");
        }
        if has_book && !novice {
            // the book goes back to him once the player takes a job
            ctx.take_item(FREE_TRAVEL_BOOK, 1)?;
            ctx.pc_mut(|pc| pc.c_int[FREE_TRAVEL] = 0)?;
            // guess: the text
            return ctx.say_npc_t(JOKER, 131, "Oh, you found a job!$R;Then you won't need that book anymore.$R;I'll take it back.$R;", "Joker's Big Brother");
        }
        if has_book && state & 0b111 == 0b111 {
            return free_travel_report(ctx);
        }
        if has_book {
            // guess: the text
            return ctx.say_npc_t(JOKER, 131, "Open that book near me,$R;near the Beginner's Guide on the East Bridge,$R;and near a Guild Merchant here in Downtown.$R;Then come back to me.$R;", "Joker's Big Brother");
        }
        if novice && !done {
            return free_travel_offer(ctx).await;
        }
        ctx.say_npc_t(JOKER, 131, "Yo! Welcome, welcome!$R;$RWelcome to my little corner$R;of Lower Town.$R;$PI'm just hanging around here,$R;watching the world go by.$R;", "Joker's Big Brother")?;
        match ctx.select("What's up?", "", &["Who are you?", "Just passing by", "Goodbye"]).await? {
            1 => ctx.say_npc_t(JOKER, 131, "Me? I'm just a guy$R;who likes a good joke.$R;$RPeople call me$R;Joker's Big Brother.$R;$PMaybe one day I'll have$R;a story worth telling.$R;", "Joker's Big Brother"),
            2 => ctx.say_npc_t(JOKER, 131, "Take it easy out there.$R;", "Joker's Big Brother"),
            3 => ctx.say_npc_t(JOKER, 131, "See you around!$R;", "Joker's Big Brother"),
            _ => Ok(()),
        }
    })
}

/// A Novice who keeps no job gets the Unemployed Book.
async fn free_travel_offer(ctx: &mut ScriptCtx) -> ScriptResult {
    // guess: the texts; the sources only give the choice to stay without a job
    ctx.say_npc_t(JOKER, 131, "Hey, newcomer!$R;Thinking about which job to take?$R;", "Joker's Big Brother")?;
    if ctx.select("Change job?", "", &["I'll look for a job", "I'll stay as I am"]).await? != 2 {
        return ctx.say_npc_t(JOKER, 131, "Good luck finding the right one!$R;", "Joker's Big Brother");
    }
    ctx.say_npc_t(JOKER, 131, "Free as the wind, huh? I like that!$R;$PTake this book and see the town.$R;Open it near me, near the Beginner's Guide$R;on the East Bridge, and near a Guild Merchant$R;here in Downtown.$R;", "Joker's Big Brother")?;
    ctx.pc_mut(|pc| pc.c_int[FREE_TRAVEL] = 0)?;
    // gift: a tutorial item, handed only while none is held; he takes it back at the report or on a job change
    ctx.give_item(FREE_TRAVEL_BOOK, 1, 0, 0)?;
    ctx.open_navi(NAVI_USE_BOOK, 1)?;
    ctx.navi_quest_mark_up(NAVI_USE_BOOK)
}

/// The report: he takes the book back and hands the rewards, once per character.
fn free_travel_report(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.take_item(FREE_TRAVEL_BOOK, 1)?;
    ctx.pc_mut(|pc| pc.c_int[FREE_TRAVEL] = FREE_TRAVEL_DONE)?;
    // Base EXP Enhancer 50 (Beginner)
    ctx.give_item(16000106, 1, 0, 0)?;
    // Tiny's Secret Storage Technique (Beginner)
    ctx.give_item(16001106, 1, 0, 0)?;
    // guess: the navi reward, Item Drop Enhancer (Beginner), is handed here as no navi reward step exists
    ctx.give_item(16000203, 1, 0, 0)?;
    ctx.navi_quest_completed_up(NAVI_REPORT)?;
    // guess: the text
    ctx.say_npc_t(JOKER, 131, "You saw the whole town, huh?$R;Without a job you can go anywhere$R;and talk to anyone. That's freedom!$R;$PHere, a little something for the road.$R;", "Joker's Big Brother")
}

// ---- Crybaby Boy (11000086) ---------------------------------------------------------------------------------------

const CRYBABY: u32 = 11000086;
const DENTURES: u32 = 80022000;

/// Crybaby Boy (11000086), Downtown (map 10024000): hands over the Old Man's Dentures in the Merchant job-change quest.
pub const CRYBABY_BOY: EventDef = event_def(CRYBABY, "Script.M10024000.S11000086", EventKind::Npc, crybaby_boy);

fn crybaby_boy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let on_quest = ctx.pc_mut(|pc| {
            pc.c_mask.test_flag(JobBasic_12::GaveOldManPants) && !pc.c_mask.test_flag(JobBasic_12::GaveOldManDentures)
        })?;
        if on_quest {
            return merchant_quest(ctx);
        }
        ctx.say_npc_t(CRYBABY, 181, "I really love tea!$R;Glug~ Glug~...$R;Ah~ so good!!$R;", "Crybaby Boy")
    })
}

/// The dentures step of the Merchant job-change quest.
fn merchant_quest(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.count_item(DENTURES)? == 0 {
        ctx.say_npc_t(CRYBABY, 181, "You're looking for dentures?$R;$RYou mean the old man's dentures?$R;Please beg the old man not to put his dentures in my cup again,$R;and make sure to deliver these to him.$R;", "Crybaby Boy")?;
        ctx.play_sound(2030, false, 100, 50)?;
        // gift: a quest item, only while the dentures are neither held nor delivered
        ctx.give_item(DENTURES, 1, 0, 0)?;
        ctx.say_npc_t(0, 0, "Obtained 'Old Man's Dentures'!$R;", " ")
    } else {
        ctx.say_npc_t(CRYBABY, 181, "Hurry back to the old man!$R;", "Crybaby Boy")
    }
}

// ---- DEM Daily EP Claim (11111111) --------------------------------------------------------------------------------

/// DEM Daily EP Claim (11111111), Downtown (map 10024000): DEM players claim up to 10 EP a day.
pub const DEM_DAILY_EP: EventDef = event_def(11111111, "Script.S11111111", EventKind::Npc, dem_daily_ep);

fn dem_daily_ep(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.race)? != PcRace::Dem {
            return ctx.say(131, "Only DEM can claim EP here$R;");
        }
        let day = today("%Y-%m-%d");
        let (last, left) = ctx.pc_mut(|pc| (pc.c_str["EPLQ"].clone(), pc.c_int["EPMT"]))?;
        if last == day && left == 0 {
            return ctx.say(131, "You've already claimed everything for today$R;");
        }
        let (full, left) = ctx.pc_mut(|pc| {
            if pc.c_str["EPLQ"] != day {
                pc.c_str["EPLQ"] = day.clone();
                pc.c_int["EPMT"] = 10;
            }
            (pc.ep == pc.max_ep, pc.c_int["EPMT"])
        })?;
        if full {
            return ctx.say(131, "Master,$P you don't need any recovery$R;");
        }
        let title = format!("How much would you like to claim? (You can still claim {left} today)");
        let lp = ctx.input_box(&title, 3).await?;
        if lp.is_empty() {
            return Ok(());
        }
        let Ok(temp) = lp.trim().parse::<u16>() else {
            return ctx.say(131, "Don't joke around$R;");
        };
        // the allowance and the EP are read after the input wait, in the same step that adds the EP
        let outcome = ctx.pc_mut(|pc| {
            if i32::from(temp) > pc.c_int["EPMT"] {
                return Err("There's not that much left$R;");
            }
            if u64::from(pc.ep) + u64::from(temp) > u64::from(pc.max_ep) {
                return Err("That would exceed the upper limit$R;");
            }
            pc.ep += u32::from(temp);
            pc.c_int["EPMT"] -= i32::from(temp);
            Ok(())
        })?;
        match outcome {
            Ok(()) => ctx.say(131, &format!("Here, take {temp} EP")),
            Err(msg) => ctx.say(131, msg),
        }
    })
}

// ---- Dr. Everything (11000071) ------------------------------------------------------------------------------------

const DOCTOR: u32 = 11000071;
const DOCTOR_TOPICS: [&str; 5] = [
    "How to enter the 'Upper City'",
    "The Guild Palace",
    "What is the Sanctuary?",
    "An airport? And what is the Skyship?",
    "Nothing to ask",
];

/// Dr. Everything (11000071), Downtown (map 10024000): explains the Upper City, the Guild Palace, the Sanctuaries and
/// the Skyship.
pub const DOCTOR_KNOW_IT_ALL: EventDef =
    event_def(DOCTOR, "Script.M10024000.S11000071", EventKind::Npc, doctor_know_it_all);

fn doctor_know_it_all(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (met, guards, asked) = ctx.pc_mut(|pc| {
            (
                pc.c_mask.test_flag(Acropolisut_01::TalkedToDoctor),
                pc.c_mask.test_flag(Acropolisut_01::TalkedToUptownGuards),
                pc.c_mask.test_flag(Acropolisut_01::AskedDoctorHowToEnterUptown),
            )
        })?;
        if !met {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Acropolisut_01::TalkedToDoctor, true))?;
            return ctx.say_npc_t(DOCTOR, 131, "Oh? Is this your first time here?$R;$RHmm? How do I know?$R;$PHahaha!!$R;$RThe way you're looking around so anxiously,$R;anyone could tell.$R;$PAh... sorry, sorry,$R;I didn't mean to laugh at you.$R;$RWhen I first came to this place,$R;I was just like you!$R;$PMy name is 'Peyton'.$R;$RIf there's anything you don't understand, ask me.$R;Anything is fine.$R;$PI'll tell you anything I know.$R;$RIncluding things the grown-ups won't tell you.$R;", "Dr. Everything");
        }
        if guards && !asked {
            ctx.say_npc_t(DOCTOR, 131, "When you tried to go to the 'Upper City',$R;the gatekeeper stopped you?$R;$POf course they did!!$R;$R'Acropolis'$R;doesn't belong to any country.$R;$PYou know what a 'Free City' is, right?$R;$PAnyone is free to come and go from this place,$R;but there's one rule.$R;$RThe 'Upper City', which has all the major facilities,$R;can only be entered by those holding a 'pass'.$R;$PInside the 'Upper City',$R;there are the 'Guild Palace' and 'Sanctuary' that manage each class,$R;and also the 'Skyship Airport'.$R;$PIf you want to obtain a class here,$R;you'll have to enter the 'Upper City' no matter what.$R;", "Dr. Everything")?;
        }
        ctx.say_npc_t(DOCTOR, 131, "Got something to ask?$R;", "Dr. Everything")?;
        let mut selection = ctx.select("What would you like to ask?", "", &DOCTOR_TOPICS).await?;
        while selection != 5 {
            match selection {
                1 => {
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(Acropolisut_01::AskedDoctorHowToEnterUptown, true))?;
                    ctx.say_npc_t(DOCTOR, 131, "Hehe...$R;Ways to enter the Upper City...$R;$RThere are three.$R;$PFirst, join one of the four armies of$R;the 'Acropolis Combined Knights' — East, South, West, or North.$R;$RThis way you can simultaneously obtain$R;the 'citizenship' of 'that country' and$R;the 'pass' to enter the 'Upper City'.$R;$PSecond, you can get a pass from$R;the 'Guild Council Chairman' of this city.$R;$RActually, you could say$R;the 'Guild Council Chairman' is$R;the one who controls this city...$R;$PHere's a hint: go to the central area of the 'Lower City',$R;and try to find a very elegant-looking person!$R;$RShe might know something...$R;$PThe last method$R;is that somewhere in the 'Lower City',$R;there's a 'Solution Uncle'$R;who can be commissioned to forge a pass.$R;$ROh dear! For a beginner like you,$R;I might've said something I shouldn't have...$R;I hope nothing bad comes of it.$R;$PThe best way is to get a 'pass' from$R;the 'Guild Council Chairman'.$R;$RIf you want to obtain a class in this city,$R;relying on the 'Guild Council Chairman'$R;is the fastest method.$R;", "Dr. Everything")?;
                }
                2 => ctx.say_npc_t(DOCTOR, 131, "Here in 'Acropolis',$R;if you want to obtain a class,$R;you must join the guild for that class.$R;$RYou should know that already, right?$R;$PThe 'Guild Palace' is to the north of the 'Upper City'.$R;It's the big round white building you can see.$R;$RThe headquarters of every guild gather there.$R;$PTo join a guild,$R;you must pass the trial given by each guild's steward.$R;$RIf you can pass those trials,$R;you can officially become a member of the guild,$R;which means you'll have a class.$R;$POne thing to remember:$R;you must choose your class carefully.$R;Different races and personalities$R;have classes that suit them or don't.$R;$PListen carefully to the guild stewards.$R;$RGoing to the 'Fortune Telling Shop' on the north stairs$R;and asking which class suits you$R;would help you out.$R;$PIt's very accurate there,$R;so it's quite famous.$R;", "Dr. Everything")?,
                3 => ctx.say_npc_t(DOCTOR, 131, "The Sanctuary is a relic where Titania and Dominion$R;are worshipped as messengers of the gods.$R;$PThere are two: the 'White Sanctuary' and the 'Black Sanctuary'.$R;$RThey now serve as the headquarters of the$R;'Priest' and 'Dark Magus' guilds.$R;$POf course, weddings are held there too.$R;$RDo you have someone you like?$R;", "Dr. Everything")?,
                4 => ctx.say_npc_t(DOCTOR, 131, "You haven't ridden the 'Skyship' yet?$R;$RIn today's society where Firestone is no longer available,$R;the 'Skyship' is an extremely important means of transport.$R;$PWhen the Breadfruit Tree turns 300 years old,$R;it begins to generate buoyancy.$R;$RBy attaching a Mechanical Era engine to its trunk,$R;it becomes a 'Skyship'.$R;$PThe 'Skyship' connects cities all around the world,$R;and the place where the 'Skyship' lands$R;is this 'Skyship Airport'.$R;$PThe war ended not long ago.$R;$RNow the 'Skyship' is only used to transport goods between cities,$R;and serves no other purpose.$R;", "Dr. Everything")?,
                _ => {}
            }
            selection = ctx.select("What would you like to ask?", "", &DOCTOR_TOPICS).await?;
        }
        ctx.say_npc_t(DOCTOR, 131, "Whenever you have any questions, feel free to come by.$R;", "Dr. Everything")
    })
}

// ---- Famous Old Lady (11000001) -----------------------------------------------------------------------------------

const AUNT: u32 = 11000001;
const AUNT_NAME: &str = "Famous Old Lady";
/// Heartfelt Thanks Voucher.
pub const HEART_VOUCHER: u32 = 10048011;
/// Gift from the Guild Council.
pub const GUILD_GIFT: u32 = 10049055;
/// Acropolis Pass.
pub const ACROPOLIS_PASS: u32 = 10042800;
/// Bronze Badge.
pub const BRONZE_BADGE: u32 = 10009500;
/// Head gear the Halloween greeting reacts to.
const HALLOWEEN_HATS: [u32; 14] = [
    50025800, 50024350, 50024351, 50024352, 50024353, 50024354, 50024355, 50024356, 50024357, 50024358, 50022500,
    50022600, 50022700, 50022800,
];

/// Excellent Aunt of Lower Town (11000001), Downtown (map 10024000): Upper Town pass, rewards by fame, the Heartfelt
/// Thanks Voucher gift, the Katy quests and the Cleanup Plan quest counter.
pub const DOWNTOWN_AUNT: EventDef = EventDef {
    texts: QuestTexts {
        least_quest_point: 2,
        got_normal_quest: "If you throw the trash into the trash can, $R;the count will be calculated automatically. $R;$RIf you can't carry it all, just toss it in batches!$R;I'm counting on you!!$R;",
        quest_completed: "You've worked hard,$R;$Rcome and pick up your reward!$R;",
        quest_canceled: "Honestly, I'm really disappointed!$R;",
        quest_failed: "The quest failed?$R;",
        not_enough_quest_point: "Looks like you can't accept the quest right now,$R;$Rcome back next time!$R;",
        ..QuestTexts::DEFAULT
    },
    ..event_def(AUNT, "Script.M10024000.S11000001", EventKind::Npc, downtown_aunt)
};

fn downtown_aunt(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // intentional: the Halloween period switch is cleared on every talk, so the greeting below stays off
        let halloween = ctx.pc_mut(|pc| {
            pc.c_mask.set_flag(Halloween_00::EventActive, false);
            pc.c_mask.test_flag(Halloween_00::EventActive)
        })?;
        if halloween {
            halloween_greeting(ctx)?;
        }
        let (met, asked_doctor, joined, has_pass) = ctx.pc_mut(|pc| {
            (
                pc.c_mask.test_flag(Acropolisut_01::TalkedToDowntownAunt),
                pc.c_mask.test_flag(Acropolisut_01::AskedDoctorHowToEnterUptown),
                pc.c_mask.test_flag(Knights::JoinedOrder),
                pc.c_mask.test_flag(Knights::GotUptownPass),
            )
        })?;
        if !met {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Acropolisut_01::TalkedToDowntownAunt, true))?;
            return ctx.say_npc_t(AUNT, 131, "What a brave child,$R;be careful on your way!$R;", AUNT_NAME);
        }
        if asked_doctor && !joined && !has_pass {
            return uptown_pass(ctx);
        }
        if ctx.count_item(HEART_VOUCHER)? > 0 {
            return guild_council_gift(ctx);
        }
        let (sumireko, akaneko, fame) = ctx.pc_mut(|pc| {
            let sumireko = !pc.a_mask.test_flag(Neko_03::SumirekoQuestStarted)
                && !pc.a_mask.test_flag(Neko_03::SumirekoQuestDone)
                && !pc.c_mask.test_flag(Neko_03::AcceptedDowntownAuntTask)
                && pc.level() >= 30
                && pc.fame() >= 20;
            let akaneko = pc.a_mask.test_flag(Neko_05::AkanekoQuestStarted)
                && pc.c_mask.test_flag(Neko_05::SearchMarshaTrail)
                && !pc.c_mask.test_flag(Neko_05::AskedMarshaAboutEngine);
            (sumireko, akaneko, pc.fame())
        })?;
        if sumireko {
            return sumireko_quest(ctx).await;
        }
        if akaneko {
            return akaneko_quest(ctx);
        }
        if fame > 0 {
            special_reward(ctx)?;
        }
        ctx.say_npc_t(AUNT, 131, "It's you again?$R;$RWhat do you need from me?$R;", AUNT_NAME)?;
        let mut selection = ctx.select("What would you like to do?", "", &["Cleanup Plan", "Do Nothing"]).await?;
        while selection != 2 {
            if !ctx.pc_mut(|pc| pc.c_mask.test_flag(Acropolisut_01::AcceptedCleaningQuest))? {
                ctx.pc_mut(|pc| pc.c_mask.set_flag(Acropolisut_01::AcceptedCleaningQuest, true))?;
                ctx.say_npc_t(AUNT, 131, "You want to join the \"Cleanup Plan\"?$R;Thank you so much!!$R;$PThis plan is to pick up trash from the street$R;and toss it into the trash can.$R;$RThe goal is to keep the world clean.$R;$PWell then, let's start picking up trash!!$R;", AUNT_NAME)?;
            } else {
                ctx.say_npc_t(AUNT, 131, "This quest requires 2 quest points.$R;", AUNT_NAME)?;
                return ctx.handle_quest(50).await;
            }
            selection = ctx.select("What would you like to do?", "", &["Cleanup Plan", "Do Nothing"]).await?;
        }
        Ok(())
    })
}

/// The Halloween greeting for a PC wearing one of the Halloween hats.
fn halloween_greeting(ctx: &mut ScriptCtx) -> ScriptResult {
    let hat = ctx.pc_mut(|pc| pc.inventory.equipment(EquipSlot::Head).map(|i| i.id))?;
    if hat.is_some_and(|id| HALLOWEEN_HATS.contains(&id)) {
        ctx.say_npc_t(AUNT, 131, "Oh my! You scared me!!$R;Turns out it's not a ghost.$R;", AUNT_NAME)?;
    }
    Ok(())
}

/// Gives the Acropolis Pass to a PC with fame.
fn uptown_pass(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_npc_t(AUNT, 131, "......$R;$PSomewhere you must have heard about me.$R;$RMy name is \"Lulan\".$R;$PRight now I serve as the chairperson of the$R;\"Guild Council\" governing \"Acropolis\".$R;$RAs you'd expect, you need a \"Pass\"$R;to enter the \"Upper Town\", right?$R;", AUNT_NAME)?;
    if ctx.pc_mut(|pc| pc.fame())? > 0 {
        ctx.pc_mut(|pc| {
            pc.c_mask.set_flag(Acropolisut_Pass_02::AuntGaveUptownPass, true);
            pc.c_mask.set_flag(Knights::GotUptownPass, true);
        })?;
        ctx.say_npc_t(AUNT, 131, "......$R;$PI've heard about you$R;from the tavern owner$R;\"Philip\".$R;$PReliable and full of energy.$R;$RHe says you're the most promising$R;of all the new adventurers!$R;$PEarning the trust of the city's people is important.$R;$P\"Acropolis\"$R;could not exist$R;without adventurers like you.$R;$RGiving you the \"Pass\" is no problem...$R;$PBut on one condition,$R;you absolutely must not pick fights up there.$R;$RKeep that in mind, understood?$R;$RTake good care of the \"Acropolis Pass\"!$R;", AUNT_NAME)?;
        ctx.play_sound(4006, false, 100, 50)?;
        // gift: once per character, guarded by GotUptownPass set in this same step
        ctx.give_item(ACROPOLIS_PASS, 1, 0, 0)?;
        ctx.say_npc_t(0, 65535, "Obtained \"Acropolis Pass\"!$R;", " ")
    } else {
        ctx.say_npc_t(AUNT, 131, "......$R;$PIs this your first time in this city?$R;$R\"Acropolis\" needs adventurers$R;like you to survive.$R;$P...But I don't know you well enough yet,$R;so I can't trust you yet!!$R;", AUNT_NAME)
    }
}

/// The greeting, Bronze Badge and skill point rewards by fame and finished requests.
fn special_reward(ctx: &mut ScriptCtx) -> ScriptResult {
    let (greeted, badge, point, requests, fame) = ctx.pc_mut(|pc| {
        let m = &pc.c_mask;
        (
            m.test_flag(Acropolisut_01::GreetedAuntAgain),
            m.test_flag(Acropolisut_01::AuntGaveBronzeBadge),
            m.test_flag(Acropolisut_01::AuntGaveSkillPoint),
            m.test_flag(Lv35Clothes01::ArusRequestDone)
                && m.test_flag(LV35_Clothes_02::SoloRequestDone)
                && m.test_flag(LV35_Clothes_03::SapaneRequestDone)
                && m.test_flag(LV35_Clothes_04::KumataroRequestDone),
            pc.fame(),
        )
    })?;
    if !greeted && fame > 3 {
        ctx.pc_mut(|pc| pc.c_mask.set_flag(Acropolisut_01::GreetedAuntAgain, true))?;
        return ctx.say_npc_t(AUNT, 131, "Oh oh! A new adventurer!$R;Are you getting used to this place?$R;$RDrop by my place once in a while!!$R;", AUNT_NAME);
    }
    if !badge && fame >= 10 {
        ctx.pc_mut(|pc| pc.c_mask.set_flag(Acropolisut_01::AuntGaveBronzeBadge, true))?;
        ctx.say_npc_t(AUNT, 131, "Wow... you've grown so dignified!$R;$RYou must be completely used to this place by now?$R;$PThis is a gift from me.$R;", AUNT_NAME)?;
        ctx.play_sound(4006, false, 100, 50)?;
        // gift: once per character, guarded by AuntGaveBronzeBadge set in this same step
        ctx.give_item(BRONZE_BADGE, 1, 0, 0)?;
        ctx.say_npc_t(0, 65535, "Obtained \"Bronze Badge\"!$R;", " ")?;
        return ctx.say_npc_t(AUNT, 131, "This is a gift from me to thank you$R;for your contributions to the city.$R;$RPlease come by often!$R;", AUNT_NAME);
    }
    if requests && !point {
        ctx.pc_mut(|pc| pc.c_mask.set_flag(Acropolisut_01::AuntGaveSkillPoint, true))?;
        ctx.say_npc_t(AUNT, 131, "I heard that when people were in trouble,$R;you helped them?$R;$RThank you so much!!$R;$PThis is a gift from me.$R;", AUNT_NAME)?;
        ctx.wait(1000)?;
        ctx.play_sound(3087, false, 100, 50)?;
        ctx.show_effect(4131)?;
        ctx.wait(1000)?;
        ctx.skill_point_bonus(0, 1)?;
        ctx.say_npc_t(0, 65535, "Skill points increased by 1!$R;", " ")?;
    }
    Ok(())
}

/// The Heartfelt Thanks Voucher talk; five vouchers buy the Guild Council's gift.
fn guild_council_gift(ctx: &mut ScriptCtx) -> ScriptResult {
    if !ctx.pc_mut(|pc| pc.c_mask.test_flag(Hearts_Gift::AskedDowntownAuntAboutHeartTicket))? {
        ctx.pc_mut(|pc| pc.c_mask.set_flag(Hearts_Gift::AskedDowntownAuntAboutHeartTicket, true))?;
        ctx.say_npc_t(AUNT, 131, "You have a \"Heartfelt Thanks Voucher\"?$R;$RSince you have one, you must've been kind to a beginner?$R;...That's very kind, isn't it?$R;$PNo need to be modest!$R;Your behavior is truly kind!!$R;$POh by the way......$R;If you collect 5 \"Heartfelt Thanks Vouchers\",$R;and bring them to the \"Guild Council\",$R;they'll send you a gift to thank you.$R;", AUNT_NAME)?;
    }
    if ctx.count_item(HEART_VOUCHER)? < 5 {
        return Ok(());
    }
    // the take and the give run in one step with no wait between; a short take ends the script before the gift
    if ctx.check_inventory(GUILD_GIFT, 1)? {
        ctx.take_item(HEART_VOUCHER, 5)?;
        ctx.say_npc_t(AUNT, 131, "...$R;$PYou already have 5 \"Heartfelt Thanks Vouchers\"?$R;Then take this gift!$R;", AUNT_NAME)?;
        ctx.play_sound(2040, false, 100, 50)?;
        ctx.give_item(GUILD_GIFT, 1, 0, 0)?;
        ctx.say_npc_t(0, 65535, "Obtained \"Gift from the Guild Council\"!$R;", AUNT_NAME)?;
        ctx.say_npc_t(AUNT, 131, "From now on, as a senior adventurer,$R;remember to help the beginners!$R;", AUNT_NAME)
    } else {
        ctx.say_npc_t(AUNT, 131, "...$R;$PYou already have 5 \"Heartfelt Thanks Vouchers\"?$R;$RI'd like to give you the gift right away,$R;but could you lighten your load first?$R;", AUNT_NAME)
    }
}

/// Katy (Sumiko): the request to find the stowaway boy.
async fn sumireko_quest(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_npc_t(AUNT, 131, "You came at just the right time!$R;$RThere's something I want to ask, can you do me a favor?$R;$PIt's actually about finding someone for me.$R;$RHe's a stowaway who came on a cargo ship$R;from \"Mogo Island\" to \"Acropolis\"...$R;$RThe \"Mixed Knight Order\" seems to be hunting him?$R;$POf course, stowing away on a cargo ship is illegal,$R;and you'd have to pay a fine and the fare...$R;$PBut for the regular army to chase so persistently,$R;this is the first time!!$R;$PThe \"Council\" thinks the stowaway saw something$R;in the cargo ship that the \"Mixed Knight Order\" wanted hidden.$R;$POh right, the stowaway is a young boy,$R;they say he fled toward \"East Acronia Plains\".$R;$PBefore the \"Mixed Knight Order\" catches him,$R;could you find him and bring him here?$R;", AUNT_NAME)?;
    match ctx.select("What will you do?", "", &["Look for him", "Don't look"]).await? {
        1 => {
            ctx.pc_mut(|pc| {
                pc.a_mask.set_flag(Neko_03::SumirekoQuestStarted, true);
                pc.c_mask.set_flag(Neko_03::AcceptedDowntownAuntTask, true);
            })?;
            ctx.say_npc_t(AUNT, 131, "Thank you!!$R;$RI'll leave it to you.$R;", AUNT_NAME)
        }
        2 => ctx.say_npc_t(AUNT, 131, "I can't say anything else.$R;$RI'm sorry for asking you$R;to do something like this.$R;", AUNT_NAME),
        _ => Ok(()),
    }
}

/// Katy (Akane): where to find Marsha.
fn akaneko_quest(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_05::AskedDowntownAuntAboutMarsha, true))?;
    ctx.say_npc_t(AUNT, 131, "You're looking for \"Marsha\"?$R;$RHmm...$R;She might be over with the Mixed Knight Order's South Army commander.$R;$PA little while ago there was a small commotion.$R;$RAfter that she made a point of getting close to the South commander,$R;or so it seems...$R;$PToday she probably went over there$R;to listen to the commander's stories again.$R;$RIf you go there and tell some other stories,$R;that child will be happy too.$R;", AUNT_NAME)
}

// ---- Dye Shop Lady ------------------------------------------------------------------------------------------------

/// Dye Shop Lady (11000403), Downtown (map 10024000): no dialog.
pub const DYE_SHOP_LADY_403: EventDef = event_def(11000403, "Script.M10024000.S11000403", EventKind::Npc, silent);

/// Dye Shop Lady (11000765), Downtown (map 10024000): no dialog.
pub const DYE_SHOP_LADY_765: EventDef = event_def(11000765, "Script.M10024000.S11000765", EventKind::Npc, silent);

pub static EVENTS: &[EventDef] = &[
    BACKPACK_MERCHANT_622,
    BACKPACK_MERCHANT_623,
    BEAR_ALMA,
    BERNIO,
    BLACK_NPC,
    CAROLINE,
    CELLAR_EAST_BOARD_1,
    CELLAR_EAST_BOARD_2,
    CELLAR_NORTH_BOARD_1,
    CELLAR_NORTH_BOARD_2,
    CELLAR_SOUTH_BOARD_1,
    CELLAR_SOUTH_BOARD_2,
    CELLAR_WEST_BOARD_1,
    CELLAR_WEST_BOARD_2,
    CLOWN_BRO,
    CRYBABY_BOY,
    DEM_DAILY_EP,
    DOCTOR_KNOW_IT_ALL,
    DOWNTOWN_AUNT,
    DYE_SHOP_LADY_403,
    DYE_SHOP_LADY_765,
];
