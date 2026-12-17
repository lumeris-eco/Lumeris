//! Beginner quest prologue: Teeta in the three race dreams, the Acropolis City Command Room, the burning walkway
//! and the ruins where the prologue ends.

use futures::future::BoxFuture;
use lumeris_map_core::packets::quest as quest_packets;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::Beginner01;

const TEETA: &str = "Teeta";
const TITA: &str = "Tita";
/// Where every race's first dream wakes up: Amis' airship, next to Amis.
const AMIS_AIRSHIP: (u32, u8, u8) = (20081002, 13, 20);

/// The body of an NPC without dialog: the click only ends the event.
fn silent(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

/// The three chimes and flashes of the dream.
fn dream_chimes(ctx: &mut ScriptCtx) -> ScriptResult {
    for ms in [2000, 1000, 2000] {
        ctx.play_sound(2122, false, 100, 50)?;
        ctx.show_effect(5607)?;
        ctx.wait(ms)?;
    }
    Ok(())
}

/// Opens a private Command Room instance (exit: map 10023100 at 250,132) and warps the PC to a random tile in it.
fn warp_to_command_room(ctx: &mut ScriptCtx) -> ScriptResult {
    let map =
        lumeris_scripts::bases::renew_instance(ctx, "Beginner_Map", 50030000, 10023100, 250, 132)?;
    let x = ctx.random(2, 9)? as u8;
    let y = ctx.random(2, 4)? as u8;
    ctx.warp(map as u32, x, y)
}

/// The short dream: Teeta's greeting, the chimes, then the Command Room instance (or `warp_to` when given).
fn short_dream(
    ctx: &mut ScriptCtx,
    npc: u32,
    about: &str,
    calm: &str,
    waves: &str,
    warp_to: Option<(u32, u8, u8)>,
) -> ScriptResult {
    ctx.say_npc_t(
        npc,
        131,
        "You seem... a bit confused?$R;$RIs this your first time here?$R;",
        TEETA,
    )?;
    ctx.say_npc_t(npc, 132, about, TEETA)?;
    ctx.say_npc_t(npc, 131, calm, TEETA)?;
    dream_chimes(ctx)?;
    ctx.say_npc_t(npc, 131, waves, TEETA)?;
    ctx.show_effect(4023)?;
    ctx.wait(2000)?;
    match warp_to {
        Some((map, x, y)) => ctx.warp(map, x, y),
        None => warp_to_command_room(ctx),
    }
}

/// The long dream: Teeta's tutorial lines, then a choice to go on to the Command Room or to wake up at `wake`.
async fn long_dream(
    ctx: &mut ScriptCtx,
    lines: [&str; 4],
    options: [&str; 3],
    waves: &str,
    bye: &str,
    wake: (u32, u8, u8),
) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_int["Country"] = 1)?;
    ctx.say_t(131, lines[0], TEETA)?;
    ctx.say_t(132, lines[1], TEETA)?;
    ctx.say_t(131, lines[2], TEETA)?;
    ctx.say_npc_t(0, 131, lines[3], TEETA)?;
    match ctx.select("What will you do?", "", &options).await? {
        1 => {
            ctx.wait(1980)?;
            for (effect, ms) in [(5607, 1980), (5606, 990), (5607, 1980)] {
                ctx.play_sound(2122, false, 100, 50)?;
                ctx.show_effect(effect)?;
                ctx.wait(ms)?;
            }
            ctx.say_npc_t(0, 131, waves, TEETA)?;
            ctx.show_effect(4023)?;
            ctx.wait(1980)?;
            warp_to_command_room(ctx)
        }
        2 => {
            ctx.say_npc_t(0, 131, bye, TEETA)?;
            ctx.show_effect(4023)?;
            ctx.wait(1980)?;
            ctx.warp(wake.0, wake.1, wake.2)
        }
        _ => Ok(()),
    }
}

// ---- The first dream: the Picture Showhouse (2016-2017 tutorial) ------------------------------------------------
// Lines, motions, stage effects and EXP follow the 2017 recordings of the dream scene for an Emil, a Titania and a
// Dominion PC (the same scene with each race's own pages and stat lesson); the client's own data has no NPC lines.

const SHOWHOUSE: &str = "Picture Showhouse";
const UNKNOWN: &str = "???";
const ONE_POINT: &str = "One Point";
/// Progress through the dream: 0 = not met, 1 = hammer given, 2 = growth explained, 3 = woken up.
const DREAM_STEP: &str = "Dream_Step";
/// The Picture Showhouse's face picture (the client's npc_face_pict.csv 40 "kamisibai1").
const SHOWHOUSE_FACE: u32 = 40;
/// The shelf that appears beside her while she reads the PC's talent: one of the client's spare NPCs (map 0 in its
/// npc.csv) placed at tile (14, 20) and shown as the brown shelf of memories (wood with gold).
const SHELF_NPC: u32 = 11002962;
const SHELF_PICT: u32 = 18000950;
/// EXP of the first talk (paid at the click, with the hammer) and of the second (paid at the click once the hammer is
/// equipped); the third talk pays nothing.
const FIRST_EXP: u32 = 600;
const SECOND_EXP: u32 = 1400;
/// The sparkle as the shelf appears and goes.
const SHELF_EFFECT: u32 = 5601;
const STURDY_HAMMER: u32 = 60044200;
/// UI type of the status window (the client's show-UI list).
const UI_STATUS: u32 = 1;
/// Her tile in the Dominion dream; the Dominion PC hears its own race pages and the VIT lesson.
const DOMINION_SHOWHOUSE: u32 = 18001638;
const TITANIA_SHOWHOUSE: u32 = 18001635;
/// The client's tutorial pictures (under `data/sprite/`): equipping, and the status lesson for STR (Emil, Titania)
/// and for VIT (Dominion). The window title is the picture's own heading.
const EQUIP_PICTURE: (&str, &str) = ("interface/event/tutorial01.bmp", "Let's learn how to equip!");
const STR_PICTURE: (&str, &str) = ("interface/event/tutorial02a.bmp", "Let's assign stats!");
const VIT_PICTURE: (&str, &str) = ("interface/event/tutorial02b.bmp", "Let's assign stats!");
/// The tips already shown: bit 1 = the dream map's camera and move tips, bit 2 = the airship One Point.
const DREAM_TIPS: &str = "Dream_Tips";
/// The airship One Point, run once on the map load after waking up.
const AIRSHIP_TIP_EVENT: u32 = 0xF000_2008;

/// The storyteller's pages for an Emil PC, as recorded in 2016.
const EMIL_PAGES: [&str; 4] = [
    "Yes, this is the world where$R;you of the Emil race have$R;always lived~$R;$PBut the white-winged Titania$R;and the Dominion with their dark$R;wings and tails come here too,$R;so a little review never hurts!$R;",
    "And you are training to make$R;your way as an adventurer...$R;$PBy the way, why did you$R;become an adventurer?$R;For fame? For great treasure?$R;$PTo grow stronger? To see a$R;world no one has seen yet?$R;",
    "...Hmm hmm, I see, I see.$R;No, no, hold your head high.$R;$PWhatever your reason, even if$R;it is like someone else's,$R;it is yours alone.$R;",
    "So enjoy your adventure to$R;the fullest, without holding$R;back. This world is a$R;good place~$R;",
];
/// Her stage pose: arm out, one hand on the story cabinet (the cabinet comes with the motion).
const STAGE: u16 = 400;
/// Her stage pose with a raised finger and a wink, the cabinet closed beside her.
const STAGE_FINGER: u16 = 560;
/// Her deep stage bow.
const BOW: u16 = 159;

/// The Titania PC's race pages.
const TITANIA_PAGES: [&str; 4] = [
    "They say young people of your$R;Titania race come to train in$R;the Emil World to remember$R;their mission...$R;",
    "The wings on your back and the$R;ring shining over your head are$R;proof that you're a Titania~$R;$PTitanians are rather secretive,$R;so even I don't know what your$R;world is like~$R;",
    "You probably came here with$R;those memories sealed away,$R;so it's only natural you don't$R;know~$R;$PI wonder what mission brought$R;you to this world?$R;",
    "Well, you might remember it as$R;you adventure in the Emil World,$R;and some do just fine without$R;remembering.$R;$PSo let's just relax and enjoy$R;the adventuring life~$R;",
];

/// The stat the status lesson asks for: VIT 5 in the Dominion dream, STR 10 elsewhere.
fn lesson_target(npc: u32) -> (&'static str, u16) {
    if npc == DOMINION_SHOWHOUSE { ("VIT", 5) } else { ("STR", 10) }
}

fn lesson_stat(ctx: &mut ScriptCtx, npc: u32) -> Result<bool, ScriptError> {
    let dominion = npc == DOMINION_SHOWHOUSE;
    let v = ctx.pc_mut(|pc| if dominion { pc.vit } else { pc.str })?;
    Ok(v >= lesson_target(npc).1)
}

/// The masked NPC (named with three question marks) of every race's first dream (`npc` on its dream map): the Picture Showhouse's talk, the Sturdy Hammer,
/// the camera and status lessons, then waking up on Amis' airship. Each talk carries on from `Dream_Step`.
/// A line in the bottom message box: the box wraps by itself and drops `$R;`, so line breaks become spaces.
fn say_gal(ctx: &mut ScriptCtx, npc: u32, motion: u16, line: &str, title: &str) -> ScriptResult {
    // she speaks as her own NPC so the client plays the page's motion on her model as the page shows (a separate
    // motion packet plays at once, before the page); her small face icon goes along. System lines (npc 0) have
    // neither. Motion 0 keeps her current motion.
    let face = if npc == 0 { 0 } else { SHOWHOUSE_FACE };
    ctx.say_npc_face(npc, motion, &line.replace("$R;", " "), title, face)
}

async fn picture_showhouse(ctx: &mut ScriptCtx, npc: u32) -> ScriptResult {
    let step = ctx.pc_mut(|pc| pc.c_int[DREAM_STEP])?;
    // the first talk opens in the normal window and switches to the bottom box itself; the later talks use the
    // bottom box with the player's own camera
    if step != 0 {
        ctx.message_box(true)?;
    }
    let r = match step {
        0 => showhouse_meet(ctx, npc).await,
        1 => showhouse_hammer(ctx, npc).await,
        // the explanation asks for STR 10 (VIT 5 in the Dominion dream) before she goes on
        2 if !lesson_stat(ctx, npc)? => {
            ctx.show_ui(UI_STATUS)?;
            let (stat, n) = lesson_target(npc);
            let line = format!("Not done yet? Raise [{stat}]$R;to [{n}], press [OK], then$R;talk to me again~$R;");
            say_gal(ctx, npc, 131, &line, SHOWHOUSE)
        }
        _ => showhouse_wake(ctx, npc),
    };
    ctx.message_box(false)?;
    r
}

async fn showhouse_meet(ctx: &mut ScriptCtx, npc: u32) -> ScriptResult {
    if ctx.item_free_slot_count()? < 1 {
        return say_gal(
            ctx,
            npc,
            131,
            "Your bag is full...$R;Make some room, then talk$R;to me again.$R;",
            UNKNOWN,
        );
    }
    // gift: the hammer and the first EXP at the click, before her first page; the step leaves 0 in the same segment
    ctx.give_item(STURDY_HAMMER, 1, 0, 0)?;
    // gift: the first EXP, in the same step as the hammer
    ctx.give_exp(FIRST_EXP, FIRST_EXP)?;
    ctx.pc_mut(|pc| {
        pc.c_int[DREAM_STEP] = 1;
        pc.c_int["Country"] = 0;
    })?;
    for line in [
        "Welcome!$R;",
        "...Maybe the conversation box$R;is right in front of you, covering$R;me so you can't see me?$R;",
        "Then let's do this.$R;Hup!$R;",
    ] {
        say_gal(ctx, npc, 131, line, UNKNOWN)?;
    }
    // "Hup!": the bottom box and the low close shot behind the PC, facing her; her tile is (15, 20) in the Emil and
    // Titania dreams and (17, 19) in the Dominion one
    ctx.message_box(true)?;
    let (dx, dy) = if npc == DOMINION_SHOWHOUSE { (200, 100) } else { (0, 0) };
    ctx.lock_view_angle(-140 + dx, 220 + dy, 120, -10, -20, 1000, 1)?;
    say_gal(
        ctx,
        npc,
        131,
        "You can actually move the$R;conversation box by dragging$R;its top edge...$R;but for now, let's use this one~$R;",
        UNKNOWN,
    )?;
    // a deep stage bow with the box closed before she goes on
    ctx.npc_motion(npc, BOW)?;
    ctx.wait(2500)?;
    for line in [
        "It feels like ages since a guest$R;came here... and yet like one$R;came just recently...$R;$PWell, that hardly matters$R;to you, does it.$R;$PIt's odd for me to be your guide,$R;but strictly speaking, this is$R;your [dream]... or something$R;like it.$R;",
        "Eh, you don't know me yet?$R;It seems this is our first$R;meeting. I haven't told you$R;my name either.$R;",
    ] {
        say_gal(ctx, npc, 131, line, UNKNOWN)?;
    }
    let race_pages: &[&str] = if npc == DOMINION_SHOWHOUSE {
        &[
            "I heard that young people of$R;your Dominion race flee the wars$R;covering their homeland and$R;spend the years until they grow$R;strong here in the Emil World.$R;$P...I don't know how much of that$R;is true, but the invaders seem$R;to be real.$R;",
            "But you can worry about that$R;after you've grown much stronger!$R;The Emil World isn't perfect,$R;but it's fairly stable for now.$R;$P...So don't force yourself to grow$R;up. First, take your time and$R;enjoy the world, I think~$R;",
            "Well, coming from me, of a$R;different race than you, it may$R;not sound very convincing...$R;",
            "Haven't you ever felt that getting$R;to know the world and finding$R;friends must be important?$R;Hold on to that feeling~$R;",
        ]
    } else if npc == TITANIA_SHOWHOUSE {
        &TITANIA_PAGES
    } else {
        &EMIL_PAGES
    };
    let pages = [
        (131, "Well then... for now you$R;can call me the$R;[Picture Showhouse]~$R;$PWhile you dream, I'd like you$R;to learn a little about this world...$R;"),
        (STAGE, "First of all, there are the$R;[Emil World], the [Titania World]$R;and the [Dominion World].$R;$PThough I don't know exactly$R;where they are or how far.$R;$PLong ago there was a time when$R;people could travel between$R;the three worlds.$R;$PI say \"was\" because now it$R;rarely happens. People from there$R;may come to the Emil World, but$R;hardly ever the other way round.$R;"),
        (STAGE, "Why did it come to that...?$R;The reason is [the war of the past].$R;$PLong ago, the three worlds met$R;by chance and began to fight.$R;There were many lovely meetings,$R;but sad things as well.$R;$PThen another incident: a$R;different invader, unlike any$R;of the worlds.$R;$PIt was very strong, and the$R;three worlds, never quite in$R;step, had a very hard time.$R;$PBut the Emil World somehow$R;drove it away... though no one$R;knows yet if it is truly over.$R;"),
        (131, "...Ah, enough!$R;No more gloomy stories!$R;It just makes everything damp.$R;"),
        (STAGE, "The Emil World, where you will$R;wake up and adventure, is$R;peaceful now~ That is why young$R;people of every race come$R;here.$R;"),
    ];
    for (motion, line) in pages.into_iter().chain(race_pages.iter().map(|l| (STAGE, *l))) {
        say_gal(ctx, npc, motion, line, SHOWHOUSE)?;
    }
    say_gal(
        ctx,
        npc,
        131,
        "I got quite off track there.$R;Now, let me take a little look$R;at this ambitious young$R;adventurer's talent~ Hup!$R;",
        SHOWHOUSE,
    )?;
    // the shelf of memories appears beside her in a sparkle while she reaches for it, the box closed
    ctx.send_raw(quest_packets::showpict_location(SHELF_NPC, 14, 20, 4))?;
    ctx.npc_change_view(SHELF_NPC, SHELF_PICT)?;
    ctx.show_effect_at(14, 20, SHELF_EFFECT)?;
    ctx.play_sound(2122, false, 100, 50)?;
    ctx.npc_motion(npc, 326)?;
    ctx.wait(4000)?;
    for (motion, line) in [
        (0, "Oh~ how lovely.$R;Your heart is such a big vessel...$R;you will become someone great~$R;"),
        (131, "Eh, what is this, you ask?$R;It looks different to each person,$R;so I can't tell what you're$R;seeing...$R;"),
        (131, "The size of your heart...$R;or how big a vessel you have$R;for taking in other people's$R;feelings, perhaps?$R;"),
        (131, "You have more than enough$R;talent as an adventurer. You$R;will surely have a grand adventure!$R;"),
    ] {
        say_gal(ctx, npc, motion, line, SHOWHOUSE)?;
    }
    // the shelf goes in the same sparkle before the gift
    ctx.show_effect_at(14, 20, SHELF_EFFECT)?;
    ctx.npc_hide(SHELF_NPC)?;
    say_gal(
        ctx,
        npc,
        STAGE_FINGER,
        "For the adventure you are$R;about to begin, a gift from me~$R;$PA heavy weapon to drive off$R;monsters, the [Sturdy Hammer]!$R;It's a bit heavy, but it will$R;surely help you right now.$R;$PTry equipping it, then talk$R;to me again, okay?$R;",
        SHOWHOUSE,
    )?;
    // the hammer itself was given at the click
    ctx.play_sound(2040, false, 100, 50)?;
    say_gal(
        ctx,
        0,
        131,
        "(Received the [Sturdy Hammer]$R;from the Picture Showhouse!)$R;",
        "",
    )?;
    say_gal(
        ctx,
        0,
        131,
        "Items you receive go into your$R;[Inventory].$R;The [Sturdy Hammer] can only be$R;obtained once per character,$R;so don't throw it away.$R;$PEquipment such as weapons and$R;armor is worn by double-clicking$R;the item. After equipping the$R;[Sturdy Hammer], talk to the$R;Picture Showhouse again.$R;",
        ONE_POINT,
    )?;
    ctx.select("", "", &["Let's try equipping the item!"]).await?;
    ctx.show_picture(EQUIP_PICTURE.0, EQUIP_PICTURE.1)
}

async fn showhouse_hammer(ctx: &mut ScriptCtx, npc: u32) -> ScriptResult {
    if !ctx.is_equipped(STURDY_HAMMER)? {
        return say_gal(
            ctx,
            npc,
            131,
            "Equip the [Sturdy Hammer] first, okay?$R;Double-click it in your [Inventory],$R;then talk to me again~$R;",
            SHOWHOUSE,
        );
    }
    // gift: the second EXP at the click, before her first page; the step moves in the same segment
    ctx.give_exp(SECOND_EXP, SECOND_EXP)?;
    ctx.pc_mut(|pc| pc.c_int[DREAM_STEP] = 2)?;
    say_gal(
        ctx,
        npc,
        131,
        "Oh, it suits you!$R;Not quite a veteran adventurer yet,$R;but it looks good.$R;$PStill, you're a beginner, so$R;don't let your guard down, okay?$R;",
        SHOWHOUSE,
    )?;
    say_gal(
        ctx,
        npc,
        131,
        "Oh, unlike before, you can$R;adjust the view now. Move the$R;mouse while holding the right$R;button... I don't really get it,$R;but it changes how things look,$R;so give it a try~$R;",
        SHOWHOUSE,
    )?;
    say_gal(ctx, npc, 131, "And one more little gift~$R;", SHOWHOUSE)?;
    // text only: the EXP was paid at the click
    say_gal(
        ctx,
        0,
        131,
        "(Received EXP from the$R;Picture Showhouse!)$R;",
        "",
    )?;
    for line in [
        "Hehe~ You just learned to equip$R;a weapon, an adventurer's basic$R;move. From a mere talented$R;rookie, you took your first step!$R;",
        "So, having taken your first step,$R;you must have grown! Let's check!$R;$P...Oh, that's right. What kind$R;of adventurer are you aiming$R;to be?$R;",
        "Do you want to beat monsters$R;with weapons like swords or bows?$R;Or attack with magic using$R;staves and books, and heal$R;your friends?$R;$PFirst of all, there's no need to$R;worry yet about how you'll grow!$R;Try all sorts of things first,$R;you can always start over~$R;",
        "Let's start by feeling your$R;growth. If you don't want$R;the explanation, choose$R;\"Let's finish quickly!\" after this~$R;",
    ] {
        say_gal(ctx, npc, 131, line, SHOWHOUSE)?;
    }
    ctx.show_ui(UI_STATUS)?;
    let (stat, n) = lesson_target(npc);
    let raise = format!(
        "Bonus points for your stats$R;are given automatically each$R;time your character levels up.$R;$PTry raising [{stat}] to [{n}].$R;Press [Auto-assign] to assign$R;your stats automatically.$R;$PTo assign your stats yourself,$R;press the \"+\" to the right of$R;the item marked [{stat}] in the$R;status window to raise it to$R;[{stat} {n}], then press the [OK]$R;button to confirm the stats$R;you raised.$R;"
    );
    for line in [
        "The status window is now open.$R;Characters grow stronger by$R;raising their stats. Press \"+\"$R;and \"-\" beside a stat to$R;assign points.$R;",
        raise.as_str(),
        "Until you are used to the game,$R;press [Auto-assign] each time$R;you level up.$R;",
    ] {
        say_gal(ctx, 0, 131, line, ONE_POINT)?;
    }
    // both choices still need the stat and another talk before she goes on
    if ctx
        .select("", "", &["Let's finish quickly!", "Let's assign my stats!"])
        .await?
        == 1
    {
        say_gal(
            ctx,
            npc,
            131,
            "If you want to be quick, press$R;[Auto-assign] in the status$R;window, then just tap the [OK]$R;that shows up twice, tap, tap~$R;",
            SHOWHOUSE,
        )?;
    }
    let (path, title) = if npc == DOMINION_SHOWHOUSE { VIT_PICTURE } else { STR_PICTURE };
    ctx.show_picture(path, title)
}

fn showhouse_wake(ctx: &mut ScriptCtx, npc: u32) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_int[DREAM_STEP] = 3)?;
    for (motion, line) in [
        (131, "Yes, I can feel$R;your growth. You look$R;a little tougher now~$R;"),
        (131, "Now, it's time to wake up.$R;Eh, this is a dream? Didn't I$R;tell you earlier that this$R;seems to be inside your dream?$R;$PWhen you wake, a great teacher$R;named [Amis] will be near you$R;to guide you. Go and talk$R;to her~$R;"),
        (131, "Aww, I thought we'd finish on a$R;nice, touching note. Things never$R;go the way you want, do they.$R;$PThen once more, as the Picture$R;Showhouse, my opening words.$R;"),
        (STAGE, "Come, everyone, those leaving,$R;those arriving, those with time$R;to spare, stop for a moment$R;and listen.$R;"),
        (STAGE, "The story that begins now...$R;is a story without an end, and$R;you are its main character...$R;that's how it goes~$R;"),
        (STAGE, "Have a wonderful adventure~~$R;I hope you enjoy and$R;love this world, together with$R;everyone who lives in it...$R;"),
    ] {
        say_gal(ctx, npc, motion, line, SHOWHOUSE)?;
    }
    ctx.fade(1, 1)?;
    ctx.wait(1500)?;
    ctx.pc_mut(|pc| pc.t_int["NextMapEvent"] = AIRSHIP_TIP_EVENT as i32)?;
    ctx.warp(AMIS_AIRSHIP.0, AMIS_AIRSHIP.1, AMIS_AIRSHIP.2)
}

/// Sets `bit` of `Dream_Tips` and returns true when it was not set yet.
fn first_tip(ctx: &mut ScriptCtx, bit: i32) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| {
        let first = pc.c_int[DREAM_TIPS] & bit == 0;
        pc.c_int[DREAM_TIPS] |= bit;
        first
    })
}

/// The first load of a first-dream map: the camera and move tips, once per character.
fn dream_tips(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !first_tip(ctx, 1)? {
            return Ok(());
        }
        ctx.wait(2000)?;
        ctx.say_npc_t(0, 131, "Hold the right mouse button$R;and move the mouse up, down,$R;left or right to change the$R;camera's view.$R;$PCtrl + cursor keys work$R;the same way.$R;", "")?;
        ctx.say_npc_t(0, 131, "Left-click to move.$R;Click an NPC to talk to it.$R;$PFirst, click the NPC [???]$R;in front of you and talk to it.$R;", "")
    })
}

/// The first map load after waking on Amis' airship: the One Point pointing to Amis, once per character.
fn airship_tip(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !first_tip(ctx, 2)? {
            return Ok(());
        }
        ctx.say_npc_t(0, 131, "Leave the airship and you can$R;go to Uptown.$R;First, talk to [Amis]$R;in front of you.$R;", ONE_POINT)
    })
}

/// Emir Tribe Dream (map 30203000), on load: the camera and move tips.
pub const EMIR_DREAM_TIPS: EventDef = event_def(30203000, "Script.M30203000.Enter", EventKind::Npc, dream_tips);
/// Tania World Phantom (map 30204000), on load: the camera and move tips.
pub const TANIA_DREAM_TIPS: EventDef = event_def(30204000, "Script.M30204000.Enter", EventKind::Npc, dream_tips);
/// Dominion World Phantom (map 30205000), on load: the camera and move tips.
pub const DOMINION_DREAM_TIPS: EventDef = event_def(30205000, "Script.M30205000.Enter", EventKind::Npc, dream_tips);
/// Amis' Airship (map 20081002), after waking from the first dream: the One Point pointing to Amis.
pub const AIRSHIP_TIP: EventDef = event_def(AIRSHIP_TIP_EVENT, "Script.M20081002.Arrival", EventKind::Npc, airship_tip);

// ---- Emir Tribe Dream (30203000-30203002) --------------------------------------------------------------------------

const EMIR_ABOUT: &str = "I am Teeta,$R;the Archangel of the Third Tribe of Tedanya.$R;$PThis is your dreamscape!$R;$RThe world of Emir is$R;a brilliantly shining star,$R;such a beautiful place.$R;";
const CALM: &str = "You don't need to worry,$R;$Rlet me guide you to the world of ECO!$R;";
const WAVES: &str = "Ah!!$R;$R...This is...$R;These are 'their' electromagnetic waves...!?$R;";

/// Teeta (18001632), Emir Tribe Dream (map 30203000): greets an Emil PC and wakes it on Amis' airship.
pub const TEETA_EMIR_DREAM: EventDef = event_def(
    18001632,
    "Script.M30203000.S18001632",
    EventKind::Npc,
    teeta_emir_dream,
);

fn teeta_emir_dream(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { picture_showhouse(ctx, 18001632).await })
}

/// Teeta (18001633), Emir Tribe Dream (map 30203001): tutorial greeting, then the Command Room or waking up.
pub const TEETA_EMIR_DREAM_LONG: EventDef = event_def(
    18001633,
    "Script.M30203001.S18001633",
    EventKind::Npc,
    teeta_emir_dream_long,
);

fn teeta_emir_dream_long(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        long_dream(
            ctx,
            [
                "Oh my, are you a little lost?$R;It's nice to meet you.$R;$CL$R$R*Welcome to the world of ECO!$CD$R;$CL  Along with the prologue,$CD$R;$CL  we'll introduce how to play ECO.$CD$R;",
                "I am Teeta.$R;$RThe Archangel of the Third Tribe of Titania.$R;$PThis is within your dream...$R;The world of Emir is$Rsuch a clear and beautiful starry sky.$R;$CL$R[One Point]$CD$R;$CL  In the world of ECO,$CD$R;$CL  there are three races:$CD$R;$CL  Emir, Titania,$CD$R;$CL  and Dominion.$CD$R;",
                "There's nothing to worry about...$R;$R...Teeta will$Rguide you to the world of ECO.$R;",
                "Would you like to continue talking with Teeta?$R;$ROr would you like to wake up immediately$Rand head for Acropolis City?$R;",
            ],
            ["Continue talking", "Wake up immediately and head to Acropolis", "Think a little"],
            "Ah...!$R;$R...This is... 'their' wavelength...!?$R;",
            "Understood.$R;$RWe shall meet again soon.$R;",
            (30090002, 2, 2),
        )
        .await
    })
}

/// Signpost (18000183), Emir Tribe Dream (map 30203001): no dialog.
pub const SIGNPOST_EMIR_DREAM: EventDef = event_def(
    18000183,
    "Script.M30203001.S18000183",
    EventKind::Npc,
    silent,
);

/// Teeta (18001634), Emir Tribe Dream (map 30203002): greets the PC and sends it to the Command Room instance.
pub const TEETA_EMIR_DREAM_2: EventDef = event_def(
    18001634,
    "Script.M30203002.S18001634",
    EventKind::Npc,
    teeta_emir_dream_2,
);

fn teeta_emir_dream_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { short_dream(ctx, 18001634, EMIR_ABOUT, CALM, WAVES, None) })
}

// ---- Tania World Phantom (30204000-30204002) -----------------------------------------------------------------------

const TANIA_ABOUT: &str = "I am Teeta,$R;the Archangel of the Third Tribe of Tedanya.$R;$PThis is your dreamscape!$R;$RThe world of Tania$R;has such a blue sky,$R;what a beautiful place.$R;";

/// Teeta (18001635), Tania World Phantom (map 30204000): greets the PC and wakes it on Amis' airship.
pub const TEETA_TANIA_DREAM: EventDef = event_def(
    18001635,
    "Script.M30204000.S18001635",
    EventKind::Npc,
    teeta_tania_dream,
);

fn teeta_tania_dream(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { picture_showhouse(ctx, 18001635).await })
}

/// Teeta (18001636), Tania World Phantom (map 30204001): tutorial greeting, then the Command Room or waking up.
pub const TEETA_TANIA_DREAM_LONG: EventDef = event_def(
    18001636,
    "Script.M30204001.S18001636",
    EventKind::Npc,
    teeta_tania_dream_long,
);

fn teeta_tania_dream_long(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        long_dream(
            ctx,
            [
                "Oh my, are you a little lost?$R;It's nice to meet you.$R;$CL$R$R*Welcome to the world of ECO!$CD$R;$CL  Along with the prologue,$CD$R;$CL  we'll introduce how to play ECO.$CD$R;",
                "I am Teeta.$R;$RThe Archangel of the Third Tribe of Titania.$R;$PThis is within your dream...$R;The world of Emir has$Rsuch a clear and beautiful starry sky.$R;$CL$R[One Point]$CD$R;$CL  In the world of ECO,$CD$R;$CL  there are three races:$CD$R;$CL  Emir, Titania,$CD$R;$CL  and Dominion.$CD$R;",
                "There's nothing to worry about...$R;$R...Teeta will$Rguide you to the world of ECO.$R;",
                "Would you like to continue talking with Teeta?$R;$ROr would you like to wake up immediately$Rand head for Acropolis City?$R;",
            ],
            ["Continue talking", "Wake up immediately and head to Acropolis", "Think a little"],
            "Ah...!$R;$R...This is... 'their' wavelength...!?$R;",
            "Understood.$R;$RWe shall meet again soon.$R;",
            (30140000, 12, 15),
        )
        .await
    })
}

/// Signpost (18000184), Tania World Phantom (map 30204000): no dialog.
pub const SIGNPOST_TANIA_DREAM: EventDef = event_def(
    18000184,
    "Script.M30204000.S18000184",
    EventKind::Npc,
    silent,
);

/// Teeta (18001637), Tania World Phantom (map 30204002): greets the PC and sends it to the Command Room instance.
pub const TEETA_TANIA_DREAM_2: EventDef = event_def(
    18001637,
    "Script.M30204002.S18001637",
    EventKind::Npc,
    teeta_tania_dream_2,
);

fn teeta_tania_dream_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { short_dream(ctx, 18001637, TANIA_ABOUT, CALM, WAVES, None) })
}

// ---- Dominion World Phantom (30205000-30205002) --------------------------------------------------------------------

const DOMINION_ABOUT: &str = "I am Teeta,$R;Grand Angel of the Third Tribe of Tania.$R;$PThis is your dream!$R;$RThe world of Dominion is$R;a land of life$R;burning with raging flames.$R;";
const DOMINION_CALM: &str =
    "There's no need to worry,$R;$Rlet me guide you to the world of ECO!$R;";
const DOMINION_WAVES: &str =
    "Ah!!$R;$R...This is...$R;These are the electromagnetic waves of 'those guys'...!?$R;";

/// Teeta (18001638), Dominion World Phantom (map 30205000): greets the PC and wakes it on Amis' airship.
pub const TEETA_DOMINION_DREAM: EventDef = event_def(
    18001638,
    "Script.M30205000.S18001638",
    EventKind::Npc,
    teeta_dominion_dream,
);

fn teeta_dominion_dream(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { picture_showhouse(ctx, 18001638).await })
}

/// Teeta (18001639), Dominion World Phantom (map 30205001): tutorial greeting, then the Command Room or waking up.
pub const TEETA_DOMINION_DREAM_LONG: EventDef = event_def(
    18001639,
    "Script.M30205001.S18001639",
    EventKind::Npc,
    teeta_dominion_dream_long,
);

fn teeta_dominion_dream_long(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        long_dream(
            ctx,
            [
                "Oh my, are you a little lost?$R;Pleased to meet you.$R;$CL$R$R*Welcome to the world of ECO!$CD$R;$CL  Together with the prologue,$CD$R;$CL  let me introduce how to play ECO.$CD$R;",
                "I am Teeta.$R;$RGrand Angel of the Third Tribe of Tania.$R;$PThis is in your dream...$R;The world of Emir has$Ra very clear and beautiful starry sky.$R;$CL$R[One Point]$CD$R;$CL  In the world of ECO,$CD$R;$CL  three races exist:$CD$R;$CL  Emir, Tania,$CD$R;$CL  and Dominion.$CD$R;",
                "There's no need to worry...$R;$R...Teeta will guide you$Rto the world of ECO.$R;",
                "Will you continue talking with Teeta?$R;$ROr will you wake up immediately$Rand head for Acropolis City?$R;",
            ],
            ["Continue talking", "Wake up now and head for Acropolis", "Think a little"],
            "Ah...!$R;$R...This is... 'their' wave...!?$R;",
            "Understood.$R;$RWe shall meet again before long.$R;",
            (30141000, 11, 17),
        )
        .await
    })
}

/// Signpost (18000185), Dominion World Phantom (map 30205000): no dialog.
pub const SIGNPOST_DOMINION_DREAM: EventDef = event_def(
    18000185,
    "Script.M30205000.S18000185",
    EventKind::Npc,
    silent,
);

/// Teeta (18001640), Dominion World Phantom (map 30205002): greets the PC and sends it to the Command Room instance.
pub const TEETA_DOMINION_DREAM_2: EventDef = event_def(
    18001640,
    "Script.M30205002.S18001640",
    EventKind::Npc,
    teeta_dominion_dream_2,
);

fn teeta_dominion_dream_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        short_dream(
            ctx,
            18001640,
            DOMINION_ABOUT,
            DOMINION_CALM,
            DOMINION_WAVES,
            None,
        )
    })
}

// ---- Acropolis City Command Room (50030000) ------------------------------------------------------------------------

const COMMANDER: u32 = 13000162;
const OPERATOR_A: u32 = 13000163;
const OPERATOR_B: u32 = 13000164;
const EVACUATE: &str = "...!!What...!!$R;$RWhat are those civilians doing here?$R;$PMartial law has been declared!$R;Have them evacuate immediately!$R;";

/// The first click on anyone in the Command Room plays the main cannon order once; returns whether it played.
fn main_cannon_scene(ctx: &mut ScriptCtx) -> Result<bool, lumeris_map_core::script::ScriptError> {
    let first = ctx.pc_mut(|pc| {
        let first = !pc.c_mask.test_flag(Beginner01::CommanderFiredMainCannon);
        if first {
            pc.c_mask
                .set_flag(Beginner01::CommanderFiredMainCannon, true);
        }
        first
    })?;
    if !first {
        return Ok(false);
    }
    ctx.say_npc_t(
        COMMANDER,
        131,
        "Port side!$R;What are you doing! The barrage is too thin!$R;",
        "Commander",
    )?;
    ctx.say_npc_t(OPERATOR_A, 135, "Enemy mecha fortress is closing in rapidly!$R;$RAttack output power has dropped thirty percent!$R;We can't hold out anymore!$R;", "Operator")?;
    ctx.say_npc_t(OPERATOR_B, 135, "The enemy has landed in the right Upper Town district!$R;Looks like the defense line has been breached!$R;", "Operator")?;
    ctx.say_npc_t(COMMANDER, 131, "Reserve units assemble!!$R;No matter what...$R;we absolutely cannot let the enemy invade the central district.$R;$P......Alright, disengage mobile mode!$R;$RGather all the energy in the city,$R;fire the most powerful main cannon!$R;Target is the enemy mecha fortress 'Maimai'.$R;", "Commander")?;
    ctx.say_npc_t(
        OPERATOR_A,
        135,
        "C-commander... if...$R;$R...if we lose power,$R;what about Acropolis...$R;",
        "Operator",
    )?;
    ctx.say_npc_t(COMMANDER, 131, "We can't keep this up much longer anyway,$R;$Rthis time we'll fight them to the death!$R;Wipe out those bastards in one go!$R;", "Commander")?;
    ctx.say_npc_t(
        OPERATOR_B,
        135,
        "U-understood!$R;Initiating main cannon firing sequence!$R;",
        "Operator",
    )?;
    ctx.say_npc_t(COMMANDER, 131, EVACUATE, "Commander")?;
    Ok(true)
}

/// Commander (13000162), Acropolis City Command Room (map 50030000): plays the main cannon order once, then orders the
/// civilians out.
pub const COMMANDER_EVENT: EventDef = event_def(
    COMMANDER,
    "Script.M50030000.S13000162",
    EventKind::Npc,
    commander,
);

fn commander(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if main_cannon_scene(ctx)? {
            return Ok(());
        }
        ctx.say_npc_t(COMMANDER, 131, EVACUATE, "Commander")
    })
}

/// Signpost (18000192), Acropolis City Command Room (map 50030000): no dialog.
pub const SIGNPOST_COMMAND_ROOM: EventDef =
    event_def(18000192, "Script.路标2.S18000192", EventKind::Npc, silent);

/// Operator (13000163), Acropolis City Command Room (map 50030000): plays the main cannon order once, then tells the
/// PC to hide.
pub const OPERATOR_A_EVENT: EventDef = event_def(
    OPERATOR_A,
    "Script.M50030000.S13000163",
    EventKind::Npc,
    operator_a,
);

fn operator_a(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if main_cannon_scene(ctx)? {
            return Ok(());
        }
        ctx.say_npc_t(
            OPERATOR_A,
            135,
            "Why are you in a place like this!$R;Hurry and hide!$R;",
            "Operator",
        )
    })
}

/// Operator (13000164), Acropolis City Command Room (map 50030000): plays the main cannon order once, then points to
/// the exit.
pub const OPERATOR_B_EVENT: EventDef = event_def(
    OPERATOR_B,
    "Script.M50030000.S13000164",
    EventKind::Npc,
    operator_b,
);

fn operator_b(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if main_cannon_scene(ctx)? {
            return Ok(());
        }
        ctx.say_npc_t(
            OPERATOR_B,
            135,
            "The exit is in front of the room!$R;Hurry and escape from here! Quickly!$R;",
            "Operator",
        )
    })
}

// ---- Acropolis City Walkway (50031000) -----------------------------------------------------------------------------

/// DEM-00 (13000160), Acropolis City Walkway (map 50031000): no dialog.
pub const DEM_00_WALKWAY: EventDef = event_def(
    13000160,
    "Script.M50031000.S13000160",
    EventKind::Npc,
    silent,
);

/// Mech Hound (13000161), Acropolis City Walkway (map 50031000): no dialog.
pub const MECH_HOUND_WALKWAY_1: EventDef = event_def(
    13000161,
    "Script.M50031000.S13000161",
    EventKind::Npc,
    silent,
);

/// Mech Hound (13000166), Acropolis City Walkway (map 50031000): no dialog.
pub const MECH_HOUND_WALKWAY_2: EventDef = event_def(
    13000166,
    "Script.M50031000.S13000166",
    EventKind::Npc,
    silent,
);

/// Sets `flag` and returns true when it was not set yet.
fn first_time(
    ctx: &mut ScriptCtx,
    flag: Beginner01,
) -> Result<bool, lumeris_map_core::script::ScriptError> {
    ctx.pc_mut(|pc| {
        let first = !pc.c_mask.test_flag(flag);
        if first {
            pc.c_mask.set_flag(flag, true);
        }
        first
    })
}

/// Tita (13000167), Acropolis City Walkway (map 50031000): meets the PC again and points to the exit, once.
pub const TITA_WALKWAY_MEET: EventDef = event_def(
    13000167,
    "Script.M50031000.S13000167",
    EventKind::Npc,
    tita_walkway_meet,
);

fn tita_walkway_meet(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if first_time(ctx, Beginner01::MetWeiweiAgain)? {
            ctx.say_npc_t(0, 0, "Hey! So you're here!$R;$RI'm sorry...$R;they escaped from me again.$R;$PIt seems you fell through$R;a dimensional rift made by 'them'$R;into 'this era'.$R;$PI'll explain the details later!$R;Hurry and escape!$R;The exit is at the end of the walkway!$R;$RAcropolis of 'this era'...$R;is about to be destroyed...!$R;", TITA)?;
        }
        Ok(())
    })
}

/// Tita (13000168), Acropolis City Walkway (map 50031000): turns the PC into Tita's Salamander marionette and heals it,
/// once.
pub const TITA_WALKWAY_SALAMANDER: EventDef = event_def(
    13000168,
    "Script.M50031000.S13000168",
    EventKind::Npc,
    tita_walkway_salamander,
);

fn tita_walkway_salamander(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !first_time(ctx, Beginner01::TransformedIntoSalamander)? {
            return Ok(());
        }
        ctx.say_npc_t(0, 0, "Ah... wait!!$R;$RThere's flames ahead... going on like this is dangerous...$R;$PThis is a 'Skill Stone',$R;using its power,$R;you can use flames to protect your body.$R;", TITA)?;
        ctx.say_npc_t(0, 0, "Tita threw a strangely-shaped stone into the air,$R;and started chanting.$R;What is this......??$R;Flickering light......?!$R;", " ")?;
        ctx.marionette_activate(20040301, false, true)?;
        ctx.heal()?;
        ctx.show_effect(8015)?;
        ctx.say_npc_t(0, 0, "Transformed into 'Tita's Salamander'!$R;", " ")?;
        ctx.say_npc_t(0, 0, "The marionette salamander's body$R;can withstand heat and flames.$R;$RHurry! Pass through the walkway quickly!$R;", TITA)
    })
}

/// Tita (13000169), Acropolis City Walkway (map 50031000): warns of the enemies ahead, once.
pub const TITA_WALKWAY_ENEMY: EventDef = event_def(
    13000169,
    "Script.M50031000.S13000169",
    EventKind::Npc,
    tita_walkway_enemy,
);

fn tita_walkway_enemy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if first_time(ctx, Beginner01::MetEnemy)? {
            ctx.say_npc_t(0, 0, "Are these enemies?!$R;How could they invade this far!$R;$RStay calm...$R;you've already transformed into a marionette,$R;you can defeat them!$R;", TITA)?;
        }
        Ok(())
    })
}

// ---- Ocrunia Continent Ruins (50032000) ----------------------------------------------------------------------------

/// DEM-00 (13000174), Ocrunia Continent Ruins (map 50032000): no dialog.
pub const DEM_00_RUINS_1: EventDef = event_def(
    13000174,
    "Script.M50032000.S13000174",
    EventKind::Npc,
    silent,
);

/// DEM-00 (13000175), Ocrunia Continent Ruins (map 50032000): no dialog.
pub const DEM_00_RUINS_2: EventDef = event_def(
    13000175,
    "Script.M50032000.S13000175",
    EventKind::Npc,
    silent,
);

/// Mecha Hound (13000172), Ocrunia Continent Ruins (map 50032000): no dialog.
pub const MECH_HOUND_RUINS_1: EventDef = event_def(
    13000172,
    "Script.M50032000.S13000172",
    EventKind::Npc,
    silent,
);

/// Mecha Hound (13000173), Ocrunia Continent Ruins (map 50032000): no dialog.
pub const MECH_HOUND_RUINS_2: EventDef = event_def(
    13000173,
    "Script.M50032000.S13000173",
    EventKind::Npc,
    silent,
);

/// Signpost (18000188), Ocrunia Continent Ruins (map 50032000): no dialog.
pub const SIGNPOST_RUINS: EventDef = event_def(
    18000188,
    "Script.M50032000.S18000188",
    EventKind::Npc,
    silent,
);

pub static EVENTS: &[EventDef] = &[
    TEETA_EMIR_DREAM,
    EMIR_DREAM_TIPS,
    TANIA_DREAM_TIPS,
    DOMINION_DREAM_TIPS,
    AIRSHIP_TIP,
    TEETA_EMIR_DREAM_LONG,
    SIGNPOST_EMIR_DREAM,
    TEETA_EMIR_DREAM_2,
    TEETA_TANIA_DREAM,
    TEETA_TANIA_DREAM_LONG,
    SIGNPOST_TANIA_DREAM,
    TEETA_TANIA_DREAM_2,
    TEETA_DOMINION_DREAM,
    TEETA_DOMINION_DREAM_LONG,
    SIGNPOST_DOMINION_DREAM,
    TEETA_DOMINION_DREAM_2,
    COMMANDER_EVENT,
    SIGNPOST_COMMAND_ROOM,
    OPERATOR_A_EVENT,
    OPERATOR_B_EVENT,
    DEM_00_WALKWAY,
    MECH_HOUND_WALKWAY_1,
    MECH_HOUND_WALKWAY_2,
    TITA_WALKWAY_MEET,
    TITA_WALKWAY_SALAMANDER,
    TITA_WALKWAY_ENEMY,
    DEM_00_RUINS_1,
    DEM_00_RUINS_2,
    MECH_HOUND_RUINS_1,
    MECH_HOUND_RUINS_2,
    SIGNPOST_RUINS,
];
