//! Agopolis Uptown: the clothes makers Sapane and Solo, Senhime's clan armor trial, the tutorial alma Seahorse,
//! Teddy's island warp and the silent NPCs of the south square.

use futures::future::BoxFuture;
use lumeris_db::global::PcJob;
use lumeris_db::quest::{QUEST_STATUS_COMPLETED, QUEST_STATUS_FAILED, QUEST_STATUS_OPEN};
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::{Acropolisut_01, DFHJFlags, LV35_Clothes_02, LV35_Clothes_03, LV75_Clothes, TutorialStep};

/// An event whose NPC has nothing to say: the click only ends the dialog.
fn nothing(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

// ---- Uptown: Sapane (11000508) -------------------------------------------------------------------------------------

const SAPANE_ID: u32 = 11000508;
const SAPANE: &str = "Sapane";
/// The Eastern Cape record is stored under this key, not under the enum name.
const DFHJ: &str = "DFHJ";
const SAPANE_VAR: &str = "LV35_Clothes_03";
const SAPANE_INTRO: &str = "Ahh... so... so beautiful!!$R;$REveryone walking through these streets is gorgeous...$R;Acropolis really is something different!$R;$RI love dressing up.$R;$RI came today to find materials$R;for making new clothes,$R;but they're so hard to find!$R;";
const SAPANE_THANKS: &str = "Ahh... I'm so very grateful!$R;I don't know what to say...$R;$PIf you ever come to 'Faist',$R;be sure to look me up!$R;I'll make you something nice.$R;$RIt's a promise!!$R;";
/// The material requests 1..=8: what she asks for, then the item, amount and hand-over line she checks.
const SAPANE_ASKS: [&str; 8] = [
    "This one's tough?!$R;$RIf you have 60 'Cloth',$R;could you let me have them?$R;",
    "This one's tough?!$R;$RIf you have 3 'Blue Powder',$R;could you let me have them?$R;",
    "This one's tough?!$R;$RIf you have 3 'Light Green Powder',$R;could you let me have them?$R;",
    "This one's tough?!$R;$RIf you have 3 'Orange Powder',$R;could you let me have them?$R;",
    "This one's tough?!$R;$RIf you have 60 'Flowers',$R;could you let me have them?$R;",
    "This one's tough?!$R;$RIf you have 12 'Needles',$R;could you let me have them?$R;",
    "This one's tough?!$R;$RIf you have 12 'Bouquets',$R;could you let me have them?$R;",
    "This one's tough?!$R;$RIf you have 15 'Leather',$R;could you let me have them?$R;",
];
/// intentional: request 7 asks for 12 bouquets but checks and takes 10.
const SAPANE_GOODS: [(u32, u16, &str); 8] = [
    (10021300, 60, "Handed over the 'Cloth'.$R;"),
    (10001103, 3, "Handed over the 'Blue Powder'.$R;"),
    (10001106, 3, "Handed over the 'Light Green Powder'.$R;"),
    (10001108, 3, "Handed over the 'Orange Powder'.$R;"),
    (10005300, 60, "Handed over the 'Flowers'.$R;"),
    (10019700, 12, "Handed over the 'Needles'.$R;"),
    (10005400, 10, "Handed over the 'Bouquets'.$R;"),
    (10020300, 15, "Handed over the 'Leather'.$R;"),
];

/// Sapane (11000508), Uptown (map 10023000): the Eastern Cape search hint, her material request and her cloth armor
/// shop.
pub const SAPANE_NPC: EventDef = event_def(SAPANE_ID, "Script.M10023000.S11000508", EventKind::Npc, sapane);

fn sapane(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (searching, done) = ctx.pc_mut(|pc| {
            let m = &pc.c_mask;
            (
                m.test(DFHJ, DFHJFlags::SapaneSearchStarted as i32) && !m.test(DFHJ, DFHJFlags::FoundSapane as i32),
                m.test_flag(LV35_Clothes_03::SapaneRequestDone),
            )
        })?;
        if searching {
            ctx.pc_mut(|pc| pc.c_mask.set_value(DFHJ, DFHJFlags::FoundSapane as i32, true))?;
            ctx.say(131, "What?$R;")?;
            ctx.show_effect_on(SAPANE_ID, 4501)?;
            ctx.say(131, "Hmm?!$R;You're saying Yanagi is waiting for me in the Eastern Country?$R;")?;
            ctx.show_effect_on(SAPANE_ID, 4508)?;
            ctx.say(131, "Ahh, I asked my brother to wait for me!!$R;$RI completely forgot$R;Wandering all over the city was just too much fun...$R;$POh? Got it!$R;Tell my brother I'm coming right away~$R;")?;
        }
        if !done {
            return sapane_request(ctx);
        }

        ctx.say_npc_t(SAPANE_ID, 131, "How about some handmade clothing?$R;I made these myself with great care!$R;", SAPANE)?;
        if ctx.select("What would you like to buy?", "", &["Cloth Armor", "Nothing"]).await? == 1 {
            ctx.open_shop_buy(57).await?;
        }
        Ok(())
    })
}

/// Picks a material request on the first talk, otherwise takes the requested materials when the PC has them.
fn sapane_request(ctx: &mut ScriptCtx) -> ScriptResult {
    let (req, level) = ctx.pc_mut(|pc| (pc.c_int[SAPANE_VAR], pc.level()))?;
    if req == 0 {
        ctx.say_npc_t(SAPANE_ID, 131, SAPANE_INTRO, SAPANE)?;
        let pick = if level < 20 { ctx.random(1, 5)? } else { ctx.random(7, 7)? };
        ctx.pc_mut(|pc| pc.c_int[SAPANE_VAR] = pick)?;
        return ctx.say_npc_t(SAPANE_ID, 131, SAPANE_ASKS[pick as usize - 1], SAPANE);
    }
    let Some(i) = usize::try_from(req - 1).ok().filter(|i| *i < SAPANE_GOODS.len()) else {
        return Ok(());
    };
    let (item, n, handed) = SAPANE_GOODS[i];
    if ctx.count_item(item)? < i32::from(n) {
        return ctx.say_npc_t(SAPANE_ID, 131, SAPANE_ASKS[i], SAPANE);
    }
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.take_item(item, n)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(LV35_Clothes_03::SapaneRequestDone, true))?;
    ctx.say_npc_t(0, 0, handed, " ")?;
    ctx.say_npc_t(SAPANE_ID, 131, SAPANE_THANKS, SAPANE)
}

// ---- Uptown: Seahorse (18000716) -----------------------------------------------------------------------------------

const SEAHORSE: &str = "Seahorse";
const SUB_STEP: &str = "Tutorial_SubStep";

/// Seahorse (18000716), Uptown (map 10023000): the tutorial Card Lab visit and its trident reward.
pub const SEAHORSE_ALMA: EventDef = event_def(18000716, "Script.M10023000.S18000716", EventKind::Npc, seahorse_alma);

fn seahorse_alma(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (done, sub) = ctx.pc_mut(|pc| (pc.c_mask.test_flag(TutorialStep::Step6Done), pc.c_int[SUB_STEP]))?;
        if done {
            return ctx.say_t(131, "Hello again!$R;$RI hope you're enjoying the$R;Card Lab system!$R;", SEAHORSE);
        }
        if sub >= 2 {
            ctx.say_t(131, "You visited the Card Lab?$R;$RWonderful!$R;$PHere, take this as a reward!$R;", SEAHORSE)?;
            // gift: once per character, guarded by Step6Done set in the same step
            ctx.give_item(10063704, 1, 0, 0)?;
            ctx.say_npc_t(0, 0, "Received Seahorse's Trident!$R;", " ")?;
            ctx.say_t(131, "Now go report to Teacher Amis$R;at the Sky Garden!$R;", SEAHORSE)?;
            ctx.pc_mut(|pc| {
                pc.c_mask.set_flag(TutorialStep::Step6Done, true);
                pc.c_int[SUB_STEP] = 0;
            })?;
            return ctx.navigate(0, 0);
        }
        ctx.say_t(131, "Hello there!$R;$RI'm Seahorse.$R;$PTeacher Amis sent you?$R;$RWelcome!$R;", SEAHORSE)?;
        ctx.say_t(131, "I want to teach you about$R;the Card Lab system.$R;$PCards are special items that$R;can be attached to weapons$R;to give them extra abilities!$R;", SEAHORSE)?;
        ctx.say_t(131, "Visit the Card Lab in Downtown$R;to learn more about cards.$R;$PTalk to Tarantula there - she's$R;the card expert!$R;", SEAHORSE)?;
        if ctx.select("Understood?", "", &["Got it!", "Where is the Card Lab?"]).await? == 2 {
            ctx.say_t(131, "The Card Lab is in Downtown.$R;$PI'll mark it on your map!$R;", SEAHORSE)?;
        }
        ctx.pc_mut(|pc| pc.c_int[SUB_STEP] = 2)?;
        ctx.navigate(0, 0)
    })
}

// ---- Uptown: Senhime (11000260) ------------------------------------------------------------------------------------

const SENHIME_KEY: u32 = 10022780;
const KILL_QUEST: u32 = 10031700;
const PHOENIX_QUEST: u32 = 10031701;
const SENHIME_WAIT: &str = "I think so too, please wait a bit!$R;$PReally, right? But challenging the Grass Member,$R;is not just long but also tough$R;$RYou must persist to the end,$R;complete the quest you've taken on now$R;";

/// Senhime (11000260), Uptown (map 10023000): the clan secret-technique trial (999 kills, then the Phoenix in the
/// Grass Member's sky garden) and the clan armor shops by job.
pub const SENHIME: EventDef = event_def(11000260, "Script.M10023000.S11000260", EventKind::Npc, senhime);

fn senhime(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (job_level, talked, got_key, done) = ctx.pc_mut(|pc| {
            let m = &pc.c_mask;
            (
                pc.job_level2t(),
                m.test_flag(LV75_Clothes::TalkedToSenhime),
                m.test_flag(LV75_Clothes::GotKey),
                m.test_flag(LV75_Clothes::QuestDone),
            )
        })?;
        if job_level <= 29 {
            return ctx.say(131, "Hehehehe...$R;");
        }

        if !talked {
            ctx.say(131, "These are the secret techniques passed down to our clan$R;$RI am looking for someone suitable to inherit them$R;$RThe lack of an adventurer who can match Grass-Eye$R;is really suspicious$R;")?;
            ctx.select(
                "What now?",
                "",
                &["Me! Me! I'm the most suitable!", "Me! Me! I'm the most suitable!", "Not interested"],
            )
            .await?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(LV75_Clothes::TalkedToSenhime, true))?;
            ctx.say(131, "...$R;Then accept the Grass Member's challenge!$R;")?;
            if ctx.count_item(SENHIME_KEY)? > 0 {
                // security: the key is taken when it proves the challenge, so one tradeable key cannot clear it for many characters
                ctx.take_item(SENHIME_KEY, 1)?;
                ctx.pc_mut(|pc| {
                    pc.c_mask.set_flag(LV75_Clothes::GotKey, true);
                    pc.c_mask.set_flag(LV75_Clothes::GaveKey, true);
                })?;
                return ctx.say(131, "Then$R;owning that key$R;is proof of completing the Grass Member's challenge!$R;$RIn that case, accept the next challenge!$R;");
            }
            return ctx.say(131, SENHIME_WAIT);
        }

        let quest = ctx.pc_mut(|pc| pc.quest.as_ref().map(|q| (q.id, q.status)))?;

        if !got_key {
            match quest {
                None => {
                    ctx.say(131, "Any monster will do$R;First defeat 999 monsters!$R;$RFirst defeat 1 in Pulu!$R;Then defeat 1 in Nanao too!$R;$PIt's hard to defeat 999 monsters alone, isn't it!$R;$RGrass Member's language can be understood by humans too$R;Can you complete this quest with your party?$R;$RYes, even completing it with your party,$Rthe requirement is the same!$R;Once you take the quest, the kill count$R;can be shared!$R;")?;
                    if ctx.select("What would you like to do?", "", &["Sounds annoying", "Yes! I'll take the challenge!"]).await? == 2 {
                        ctx.handle_quest(30).await?;
                    }
                    return Ok(());
                }
                Some((KILL_QUEST, status)) => {
                    if status == QUEST_STATUS_COMPLETED {
                        ctx.pc_mut(|pc| pc.c_mask.set_flag(LV75_Clothes::GotKey, true))?;
                        ctx.say(131, "When you defeat 999 monsters,$Rremember to come tell me!$R;Don't slack off on this!$R;")?;
                    }
                    if status == QUEST_STATUS_FAILED {
                        ctx.say(131, "Just like that!$R;")?;
                    }
                    return ctx.handle_quest(30).await;
                }
                Some(_) => return ctx.say(131, SENHIME_WAIT),
            }
        }

        if !done {
            match quest {
                Some((PHOENIX_QUEST, QUEST_STATUS_OPEN)) => {
                    ctx.say(131, "Alright! Going now?$R;")?;
                    if ctx.select("What would you like to do?", "", &["Wait a bit", "Yes! I'll take the challenge!"]).await? == 2 {
                        return phoenix_trial(ctx);
                    }
                }
                Some(_) => {
                    ctx.say(131, "I think so too, wait a bit longer!$R;$PNot regretting at all$R;Taking on another quest?$R;$RHurry up and finish your current quest!$R;")?;
                }
                None => {
                    if ctx.pc_mut(|pc| pc.quest_remaining())? < 1 {
                        return ctx.say(131, "You can't take the challenge now, come back later$R;");
                    }
                    ctx.say(131, "I'll have you duel$R;the magic bird Phoenix that guards the Grass Members!$R;$PIt may sound like a big quest$R;but it's just a formality$R;$RWe just want to test you?$R;$PThis time it's a colleague's request$R;$RAs long as you beat the magic bird$R;I can pass on the secret techniques to you!$R;$PThe magic bird will be waiting at the Grass Member's sky garden!$R;$RWhen you're ready$R;go talk to the Grass Crocodile!$R;")?;
                    if ctx.select("What would you like to do?", "", &["Sounds annoying!", "Alright, let's challenge!"]).await? == 2 {
                        ctx.handle_quest(31).await?;
                    }
                }
            }
            return Ok(());
        }

        ctx.say(131, "I've been waiting for you!$R;These are armor used by our clan!$R;")?;
        let shop = match ctx.pc_mut(|pc| pc.job_basic())? {
            PcJob::RANGER | PcJob::MERCHANT => 206,
            PcJob::TATARABE | PcJob::FARMASIST => 205,
            PcJob::VATES | PcJob::WARLOCK => 204,
            PcJob::WIZARD | PcJob::SHAMAN => 203,
            PcJob::SCOUT | PcJob::ARCHER => 202,
            PcJob::FENCER | PcJob::SWORDMAN => 201,
            _ => return Ok(()),
        };
        ctx.open_shop_buy(shop).await
    })
}

/// Sends the PC into a fresh Grass Member's sky garden with the Phoenix, returning Senhime's key first.
fn phoenix_trial(ctx: &mut ScriptCtx) -> ScriptResult {
    // security: the quest and the summons are read again after the menu; a quest dropped meanwhile ends the dialog
    let (quest, summons) = (
        ctx.pc_mut(|pc| pc.quest.as_ref().map(|q| (q.id, q.status)))?,
        ctx.possessioned_count()?,
    );
    if quest != Some((PHOENIX_QUEST, QUEST_STATUS_OPEN)) {
        return Ok(());
    }
    if summons != 0 {
        return ctx.say(131, "Relying on a Grass Member colleague is not allowed$R;$RUnsummon them and go!$R;");
    }
    if !ctx.pc_mut(|pc| pc.c_mask.test_flag(LV75_Clothes::GaveKey))? {
        ctx.say(131, "Return the key to the Grass Crocodile$R;")?;
        if ctx.count_item(SENHIME_KEY)? == 0 {
            ctx.say(131, "...?$R;$PCotton and the key are missing?$R;$RHelpless adventurer's tale$R;Whatever$R;This is the spare key prepared for this very moment!$R;")?;
        } else {
            ctx.take_item(SENHIME_KEY, 1)?;
            ctx.say(131, "Returned the \"Senhime's Sky Garden Key\"!$R;")?;
        }
    }
    ctx.say(131, "Go on through!$R;")?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(LV75_Clothes::GaveKey, true))?;
    let map = lumeris_scripts::bases::renew_instance(ctx, "LV75_Clothes_Map_01", 50011000, 10023000, 95, 165)?;
    ctx.load_spawn_file(map, "DB/Spawns/50011000.xml")?;
    ctx.warp(map as u32, 7, 11)
}

// ---- Uptown: Solo (11000509) ---------------------------------------------------------------------------------------

const SOLO_ID: u32 = 11000509;
const SOLO: &str = "Solo";
const SOLO_VAR: &str = "LV35_Clothes_02";
const SOLO_INTRO: &str = "It's been a while since I've been to \"Acropolis\",$R;still so many people!$R;";
/// The material requests 1..=6: what he asks for, then the item, amount and hand-over line he checks.
const SOLO_ASKS: [&str; 6] = [
    "......$R;$PDo you have 60 bottles of \"Murky Water\"?$R;",
    "......$R;$PDo you have 60 \"Plant Thorns\"?$R;",
    "......$R;$PDo you have 20 \"Charcoal\"?$R;",
    "......$R;$PDo you have 170 \"Throwing Sea Urchins\"?$R;",
    "......$R;$PDo you have 60 bottles of \"Magic Water\"?$R;",
    "......$R;$PDo you have 10 portions of \"Phosphorus Powder\"?$R;",
];
const SOLO_GOODS: [(u32, u16, &str); 6] = [
    (10000210, 60, "Handed over the \"Murky Water\".$R;"),
    (10025205, 60, "Handed over the \"Plant Thorns\".$R;"),
    (10016800, 20, "Handed over the \"Charcoal\".$R;"),
    (61010300, 170, "Handed over the \"Throwing Sea Urchins\".$R;"),
    (10002202, 60, "Handed over the \"Magic Water\".$R;"),
    (10001150, 10, "Handed over the \"Phosphorus Powder\".$R;"),
];

/// Solo (11000509), Uptown (map 10023000): his material request and his leather shoes shop.
pub const SOLO_NPC: EventDef = event_def(SOLO_ID, "Script.M10023000.S11000509", EventKind::Npc, solo);

fn solo(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(LV35_Clothes_02::SoloRequestDone))? {
            return solo_request(ctx);
        }
        ctx.say_npc_t(SOLO_ID, 131, "Hi! Have a look before you go?$R;", SOLO)?;
        if ctx.select("What do you want to buy?", "", &["Leather Shoes", "Nothing"]).await? == 1 {
            ctx.open_shop_buy(59).await?;
        }
        Ok(())
    })
}

/// Picks a material request on the first talk, otherwise takes the requested materials when the PC has them.
fn solo_request(ctx: &mut ScriptCtx) -> ScriptResult {
    let (req, level) = ctx.pc_mut(|pc| (pc.c_int[SOLO_VAR], pc.level()))?;
    if req == 0 {
        ctx.say_npc_t(SOLO_ID, 131, SOLO_INTRO, SOLO)?;
        let pick = if level < 20 { ctx.random(1, 3)? } else { ctx.random(5, 5)? };
        ctx.pc_mut(|pc| pc.c_int[SOLO_VAR] = pick)?;
        return ctx.say_npc_t(SOLO_ID, 131, SOLO_ASKS[pick as usize - 1], SOLO);
    }
    let Some(i) = usize::try_from(req - 1).ok().filter(|i| *i < SOLO_GOODS.len()) else {
        return Ok(());
    };
    let (item, n, handed) = SOLO_GOODS[i];
    if ctx.count_item(item)? < i32::from(n) {
        return ctx.say_npc_t(SOLO_ID, 131, SOLO_ASKS[i], SOLO);
    }
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.take_item(item, n)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(LV35_Clothes_02::SoloRequestDone, true))?;
    ctx.say_npc_t(0, 0, handed, " ")?;
    ctx.say_npc_t(SOLO_ID, 131, "...Thanks a lot!$R;", SOLO)
}

// ---- Uptown: Teddy (11000776) --------------------------------------------------------------------------------------

const TEDDY_ID: u32 = 11000776;
const TEDDY: &str = "Teddy";

/// Teddy (11000776), Uptown (map 10023000): the first meeting, then the warp to Teddy Island (map 10071000).
pub const TEDDY_NPC: EventDef = event_def(TEDDY_ID, "Script.M10023000.S11000776", EventKind::Npc, teddy);

fn teddy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(Acropolisut_01::TalkedToUptownTeddy))? {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Acropolisut_01::TeddyWarpedToTeddyIsland, true))?;
            ctx.say_npc_t(TEDDY_ID, 131, "Want to go to a mysterious place?$R;", TEDDY)?;
            match ctx.select("Want to go?", "", &["Yes, take me", "No thanks"]).await? {
                1 => {
                    ctx.say_npc_t(TEDDY_ID, 131, "$RThen close your eyes.$R;$PI'll count to three!$R;$POne, two, three!!$R;", TEDDY)?;
                    ctx.say_npc_t(0, 0, "......??$R;Whoa, why am I so sleepy?$R;$P......$R;", " ")?;
                    ctx.wait(990)?;
                    let x = ctx.random(243, 249)? as u8;
                    let y = ctx.random(80, 85)? as u8;
                    ctx.warp(10071000, x, y)?;
                }
                2 => ctx.say_npc_t(TEDDY_ID, 131, "Hm? Not going?$R;What a nosy guy!$R;", TEDDY)?,
                _ => {}
            }
            return Ok(());
        }
        ctx.pc_mut(|pc| pc.c_mask.set_flag(Acropolisut_01::TalkedToUptownTeddy, true))?;
        ctx.say_npc_t(0, 0, "...!!$R;$PA moving Teddy doll?$R;$RNo, it's not a moving Teddy doll,$R;and it's not a stone statue either!$R;$RBut why is Teddy just standing here...?$R;", " ")?;
        ctx.say_npc_t(TEDDY_ID, 131, "Do you like mysterious things?$R;", TEDDY)?;
        ctx.say_npc_t(0, 0, "......!!$R;Did Teddy just speak?$R;", " ")
    })
}

// ---- Uptown: silent NPCs -------------------------------------------------------------------------------------------

/// Sexy Girl (11000075), Uptown (map 10023000): no dialog.
pub const SEXY_GIRL: EventDef = event_def(11000075, "Script.M10023000.S11000075", EventKind::Npc, nothing);

/// Sleigh Manager (13000016), Uptown (map 10023000): no dialog.
pub const SLEIGH_MANAGER: EventDef = event_def(13000016, "Script.M10023000.S13000016", EventKind::Npc, nothing);

/// South Bulletin Board 1 (12001042), Uptown (map 10023000): no dialog.
pub const SOUTH_BOARD_1: EventDef = event_def(12001042, "Script.M10023000.S12001042", EventKind::Npc, nothing);

/// South Bulletin Board 2 (12001043), Uptown (map 10023000): no dialog.
pub const SOUTH_BOARD_2: EventDef = event_def(12001043, "Script.M10023000.S12001043", EventKind::Npc, nothing);

/// Suspicious Debodi (11001164), Uptown (map 10023000): no dialog.
pub const SUSPICIOUS_DEBODHI: EventDef =
    event_def(11001164, "Script.M10023000.S11001164", EventKind::Npc, nothing);

pub static EVENTS: &[EventDef] = &[
    SAPANE_NPC,
    SEAHORSE_ALMA,
    SENHIME,
    SEXY_GIRL,
    SLEIGH_MANAGER,
    SOLO_NPC,
    SOUTH_BOARD_1,
    SOUTH_BOARD_2,
    SUSPICIOUS_DEBODHI,
    TEDDY_NPC,
];
