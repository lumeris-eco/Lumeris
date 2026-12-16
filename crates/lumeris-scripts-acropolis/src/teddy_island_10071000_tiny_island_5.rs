//! Tiny Island shower and rainbow teddies, and Tonka Island townsfolk: the appraiser, the Dolus Army trainees, the
//! dye shop, the flower girl's room on the Neko quest, the food shop and the furniture craftsman.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::{AYEFlags, FGarden, JJJRFlags, Neko_06, Tinyis_Land_01, World_01};

const TONKA_MAP: u32 = 10062000;

fn nothing(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

fn gm_level(ctx: &mut ScriptCtx) -> Result<u8, ScriptError> {
    ctx.with(|w, h| h.sid.and_then(|s| w.session(s).ok()).and_then(|s| s.account.as_ref()).map_or(0, |a| a.gm_level))
}

// ---- Tiny Island: Wind Manager (13000122) ---------------------------------------------------------------------------

/// Wind Manager (13000122), Tiny Island (map 10071000): the marionette sisters' shower, warm air and wind show.
pub const WIND_MANAGER: EventDef = event_def(13000122, "Script.M10071000.S13000122", EventKind::Npc, wind_manager);

fn wind_manager(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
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

        ctx.say_npc_t(13000120, 65535, "Let's warm up that wet body.$R;", "Hot Wind Manager")?;
        ctx.show_effect(5101)?;
        ctx.wait(2640)?;

        ctx.say_t(65535, "I'll blow off the moisture with wind!$R;Heeere we go!$R;", "Wind Sender")?;
        ctx.show_effect(4029)?;
        ctx.wait(3300)?;

        ctx.say_npc_t(13000123, 65535, "All done!$R;", "Marionette Three Sisters")
    })
}

// ---- Tiny Island: Working Teddy (11000726) --------------------------------------------------------------------------

const WORKING_TEDDY_ID: u32 = 11000726;
/// ECO City, where the rainbow crossing leads.
pub const ECO_CITY_MAP: u32 = 11027000;

/// Working Teddy (11000726), Tiny Island (map 10071000): with more than 6 fame the teddies spin the PC over the
/// rainbow crossing to ECO City; GMs go straight there.
pub const WORKING_TEDDY: EventDef =
    event_def(WORKING_TEDDY_ID, "Script.M10071000.S11000726", EventKind::Npc, working_teddy);

/// The teddies spin round and the PC lands in ECO City.
fn rainbow_warp(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.npc_move(WORKING_TEDDY_ID, 62, 210, 0, 0, 7, 111, 200, 0)?;
    ctx.show_effect_on(WORKING_TEDDY_ID, 5314)?;
    ctx.npc_move(11000717, 62, 210, 100, 0, 7, 111, 65535, 0)?;
    ctx.npc_move(11000718, 62, 210, 100, 0, 7, 111, 65535, 0)?;
    ctx.npc_move(11000738, 62, 210, 100, 0, 7, 111, 65535, 0)?;
    ctx.wait(990)?;
    ctx.show_effect(4011)?;
    ctx.show_effect_on(WORKING_TEDDY_ID, 5314)?;
    ctx.wait(990)?;
    ctx.warp(ECO_CITY_MAP, 252, 7)?;
    ctx.npc_show(11001833, 0)
}

const WANT_TO_GO: &str = "Heh heh!$R;Hey, want to go?$R;To that place where the rainbows cross!$R;";
const OF_COURSE: &str = "Of course!$R;Right!?$R;";

fn working_teddy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if gm_level(ctx)? >= 100 {
            if ctx.select("Go to ECO City?", "", &["Go", "Don't go"]).await? == 1 {
                rainbow_warp(ctx)?;
            }
            return Ok(());
        }

        let (fame, visited) = ctx.pc_mut(|pc| (pc.fame(), pc.c_mask.test_flag(Tinyis_Land_01::VisitedEcoTown)))?;
        if fame > 6 {
            if !visited {
                ctx.say_npc_t(0, 65535, "Hey, did you know?$R;", "Teddy No. 1")?;
                let n = ctx.select("Did you know?", "", &["I don't know", "Know what?"]).await?;
                if n == 1 || n == 2 {
                    ctx.say_npc_t(0, 65535, "Rainbows, you see, are actually roads.$R;", "Teddy No. 2")?;
                    ctx.say_npc_t(
                        0,
                        65535,
                        "Roads leading to the corner store.$R;$RRoads leading to countries on the other side of the world.$R;$RRoads leading to your future.$R;",
                        "Teddy No. 3",
                    )?;
                    ctx.say_npc_t(0, 65535, "If you wish for it,$R;you really can go anywhere.$R;", "Teddy No. 4")?;
                    ctx.say_npc_t(
                        0,
                        65535,
                        "Actually, this sky is$R;fuull of rainbows!$R;$R...You just can't see them, though.$R;",
                        "Teddy No. 1",
                    )?;
                    ctx.say_npc_t(
                        0,
                        65535,
                        "Hee hee!$R;$RSo then!$R;Do you know about the rainbow crossing?$R;",
                        "Teddy No. 2",
                    )?;
                }

                match ctx.select("Did you know?", "", &["I don't know", "I know"]).await? {
                    1 => {
                        ctx.say_npc_t(
                            0,
                            65535,
                            "The place where rainbows cross.$R;A place that isn't here, that isn't anywhere.$R;",
                            "Teddy No. 3",
                        )?;
                        ctx.say_npc_t(0, 65535, "Like a transit point, maybe?$R;", "Teddy No. 4")?;
                        ctx.say_npc_t(0, 65535, "Huh, that's not it!$R;", "Teddy No. 1")?;
                        ctx.say_npc_t(0, 65535, WANT_TO_GO, "Teddy No. 2")?;
                        ctx.say_npc_t(0, 65535, OF_COURSE, "Teddy No. 3")?;
                    }
                    2 => {
                        ctx.say_npc_t(0, 65535, WANT_TO_GO, "Teddy No. 2")?;
                        ctx.say_npc_t(0, 65535, OF_COURSE, "Teddy No. 3")?;
                    }
                    _ => {}
                }
            } else {
                ctx.say_npc_t(0, 65535, WANT_TO_GO, "Teddy No. 2")?;
                ctx.say_npc_t(0, 65535, OF_COURSE, "Teddy No. 3")?;
            }

            match ctx.select("What will you do?", "", &["Don't go", "Of course, I want to go!"]).await? {
                1 => ctx.say_npc_t(0, 65535, "Aww?$R;", "Teddy No. 4")?,
                2 => {
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(Tinyis_Land_01::VisitedEcoTown, true))?;
                    ctx.say_npc_t(0, 65535, "All right!$R;Then everyone, let's go~!$R;", "Teddy No. 1")?;
                    ctx.wait(660)?;
                    ctx.say_npc_t(
                        0,
                        65535,
                        "Heaarts uniteed,$R;poweers togeetheer!$R;$RSpin spin spin spin~~~!$R;",
                        "Teddy No. 1",
                    )?;
                    rainbow_warp(ctx)?;
                }
                _ => {}
            }
        }
        ctx.say_npc_t(0, 0, "Hmm... hmm...$R;$RHmm... hmm...$R;", "Teddy at Work")
    })
}

// ---- Tonka Island: Aion Saus Guide (11001055) -----------------------------------------------------------------------

/// Aion Saus Guide (11001055), Tonka Island (map 10062000): no dialog.
pub const AION_SAUS_GUIDE: EventDef = event_def(11001055, "Script.M10062000.S11001055", EventKind::Npc, nothing);

// ---- Tonka Island: Appraiser (11001036) -----------------------------------------------------------------------------

/// Appraiser (11001036), Tonka Island (map 10062000): first-talk introduction, then item appraisal.
pub const APPRAISER: EventDef = event_def(11001036, "Script.M10062000.S11001036", EventKind::Npc, appraiser);

fn appraiser(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let talked = ctx.pc_mut(|pc| pc.c_mask.test_flag(World_01::TalkedToAppraiser))?;
        if !talked {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(World_01::TalkedToAppraiser, true))?;
            return ctx.say_t(131, "Hello! I am the 'Appraiser'.$R;$RThere's a saying: an old horse knows the way.$R;$PI use my long life experience$R;to 'Appraise' unidentified items.$R;$PWhen you find unidentified items,$R;bring them to me.$R;", "Appraiser");
        }
        ctx.identify().await
    })
}

// ---- Tonka Island: Assistant Hallelujah (11001027, 11001139, 11001256) ----------------------------------------------

/// Assistant Hallelujah (11001027), Tonka Island (map 10062000): points to the flying garden works.
pub const ASSISTANT_HALLELUJAH_FACTORY: EventDef =
    event_def(11001027, "Script.M10062000.S11001027", EventKind::Npc, assistant_hallelujah_factory);

fn assistant_hallelujah_factory(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.marionette.is_some())? {
            return ctx.say(131, "The people in this city$R;are very kind even to a marionette like me.$R;");
        }
        ctx.say(131, "This is the Flying Garden Factory.$R;If you have any questions,$R go ask the$R pretty lady standing in front of that building.$R;")
    })
}

/// Assistant Hallelujah (11001139), Tonka Island (map 10062000): asks the master where to put a delivery.
pub const ASSISTANT_HALLELUJAH_DELIVERY: EventDef =
    event_def(11001139, "Script.M10062000.S11001139", EventKind::Npc, assistant_hallelujah_delivery);

fn assistant_hallelujah_delivery(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.marionette.is_some())? {
            return ctx.say(131, "Hmm? Do you want to work here too?$R;");
        }
        ctx.say(131, "Master!!!$R;Can I put this here?$R;")?;
        ctx.say_npc(11001025, 131, "Ah, I see$R;Thanks!!$R;")
    })
}

/// Assistant Hallelujah (11001256), Tonka Island (map 10062000): works on flying sail parts.
pub const ASSISTANT_HALLELUJAH_SAILS: EventDef =
    event_def(11001256, "Script.M10062000.S11001256", EventKind::Npc, assistant_hallelujah_sails);

fn assistant_hallelujah_sails(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "I'm working on flying sail parts here.$R;") })
}

// ---- Tonka Island: Backache Grandpa (11001080) ----------------------------------------------------------------------

/// Backache Grandpa (11001080), Tonka Island (map 10062000): complains about the hills.
pub const BACKACHE_GRANDPA: EventDef =
    event_def(11001080, "Script.M10062000.S11001080", EventKind::Npc, backache_grandpa);

fn backache_grandpa(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Whew~~$R;$RTonka is a beautiful place,...$R;but there are too many hills, I'm exhausted$R;")?;
        ctx.say_npc(11001021, 131, "We're already at the building, just one more push.$R;")
    })
}

// ---- Tonka Island: Broken Gigant (12001126) -------------------------------------------------------------------------

/// Broken Gigant (12001126), Tonka Island (map 10062000): no dialog.
pub const BROKEN_GIGANT: EventDef = event_def(12001126, "Script.M10062000.S12001126", EventKind::Npc, nothing);

// ---- Tonka Island: Dolus Army Hallelujah (11001125, 11001126) -------------------------------------------------------

/// Dolus Army Hallelujah (11001125), Tonka Island (map 10062000): a trainee who does not want to talk.
pub const DOLUS_HALLELUJAH_SILENT: EventDef =
    event_def(11001125, "Script.M10062000.S11001125", EventKind::Npc, dolus_hallelujah_silent);

fn dolus_hallelujah_silent(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.marionette.is_some())? {
            return ctx.say(255, "Becoming a human is no easy thing.$R;");
        }
        ctx.say(255, "Don't talk$R;")
    })
}

/// Dolus Army Hallelujah (11001126), Tonka Island (map 10062000): a trainee annoyed by Pino's bell.
pub const DOLUS_HALLELUJAH_BELL: EventDef =
    event_def(11001126, "Script.M10062000.S11001126", EventKind::Npc, dolus_hallelujah_bell);

fn dolus_hallelujah_bell(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.marionette.is_some())? {
            ctx.say(255, "Pino!!$R;The bell sound is so annoying, can you stop it?$R;")?;
            ctx.say_npc(11001123, 255, "Yeah yeah......$R;When the bell stops, I'll stop too.$R;")?;
            return ctx.say(255, "Really?!$R;");
        }
        ctx.say(255, "Training in progress$R;")
    })
}

// ---- Tonka Island: Dolus Army Pino (11001061, 11001122, 11001123) ---------------------------------------------------

/// Dolus Army Pino (11001061), Tonka Island (map 10062000): guards the Dolus Army HQ.
pub const DOLUS_PINO_HQ: EventDef = event_def(11001061, "Script.M10062000.S11001061", EventKind::Npc, dolus_pino_hq);

fn dolus_pino_hq(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.marionette.is_some())? {
            return ctx.say(131, "Oh, good work!$R;");
        }
        ctx.say(131, "This is the Dolus Army HQ!$R;")
    })
}

/// Dolus Army Pino (11001122), Tonka Island (map 10062000): a bored trainee.
pub const DOLUS_PINO_BORED: EventDef =
    event_def(11001122, "Script.M10062000.S11001122", EventKind::Npc, dolus_pino_bored);

fn dolus_pino_bored(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.marionette.is_some())? {
            return ctx.say(255, "Sigh, training is so tedious.$R;");
        }
        ctx.say(255, "Don't bother me$R;")
    })
}

/// Dolus Army Pino (11001123), Tonka Island (map 10062000): a trainee afraid of capture.
pub const DOLUS_PINO_SCARED: EventDef =
    event_def(11001123, "Script.M10062000.S11001123", EventKind::Npc, dolus_pino_scared);

fn dolus_pino_scared(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.marionette.is_some())? {
            return ctx.say(255, "What happened to the marionette$R;captured by the enemy?$R;$RWaaah... just thinking about it is scary.$R;");
        }
        ctx.say(255, "Training in progress$R;")
    })
}

// ---- Tonka Island: Dreaming Craftsman (11001069) --------------------------------------------------------------------

/// Dreaming Craftsman (11001069), Tonka Island (map 10062000): dreams of his own workshop and gets teased.
pub const DREAMING_CRAFTSMAN: EventDef =
    event_def(11001069, "Script.M10062000.S11001069", EventKind::Npc, dreaming_craftsman);

fn dreaming_craftsman(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if lumeris_scripts_quests::main_story::hook(ctx).await? {
            return Ok(());
        }
        ctx.say(131, "Someday I'll open my own workshop$R on this street$R;$Rand become a great craftsman.$R;")?;
        ctx.say_npc(11001120, 131, "You're kidding, right?$R;$RHow could you possibly become a great craftsman?$R;Don't get the wrong idea, there's no way you...$R;$RYou'll definitely give up halfway.$R;")?;
        ctx.say(131, "That's... that's so harsh.$R;")
    })
}

// ---- Tonka Island: Dye Shop Auntie (11000871) -----------------------------------------------------------------------

/// The undyed Dragonfly Ball.
pub const DRAGONFLY_BALL: u32 = 50030000;
const DYE_COST: i64 = 2000;

/// Dye Shop Auntie (11000871), Tonka Island (map 10062000): dyes a Dragonfly Ball in one of six colors for 2000
/// gold.
pub const DYE_SHOP_AUNTIE: EventDef =
    event_def(11000871, "Script.M10062000.S11000871", EventKind::Npc, dye_shop_auntie);

fn dye_shop_auntie(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(DRAGONFLY_BALL)? < 1 {
            return ctx.say(131, "Lalala~$R;I'm the dyeing auntie.$R;I dye anything, the wonderful auntie.$R;$RDon't you have a 'Dragonfly Ball'?$R;");
        }
        ctx.say(131, "Lalala~$R;I'm the dyeing auntie.$R;I dye anything, the wonderful auntie.$R;$RShall I dye your 'Dragonfly Ball'$R;for 2000 gold?$R;")?;
        if ctx.select("Dye it for 2000 gold?", "", &["Dye it, dye it!", "Don't dye"]).await? != 1 {
            return Ok(());
        }
        // security: the bag-full message shows when the dyed ball does not fit, not when it does
        if !ctx.check_inventory(50030001, 1)? {
            return ctx.say(131, "Your luggage is too full$R;");
        }
        if ctx.pc_mut(|pc| pc.gold())? <= 1999 {
            return ctx.say(131, "You don't have enough money~$R;");
        }
        ctx.say(131, "What color shall I dye it?$R;")?;
        let n = ctx
            .select(
                "What color shall I dye it?",
                "",
                &[
                    "Dye it red!",
                    "Dye it purple!",
                    "Dye it blue!",
                    "Dye it green!",
                    "Dye it orange!",
                    "Dye it mocha!",
                    "Don't dye",
                ],
            )
            .await?;
        let dyed = match n {
            1 => 50030001,
            2 => 50030002,
            3 => 50030003,
            4 => 50030005,
            5 => 50030008,
            6 => 50030012,
            _ => return Ok(()),
        };
        // security: gold and ball are checked again after the menu, and the ball is swapped for the dyed one in
        // one step, so a PC who spent the gold or dropped the ball meanwhile gets nothing
        if ctx.pc_mut(|pc| pc.gold())? < DYE_COST {
            return ctx.say(131, "You don't have enough money~$R;");
        }
        if !ctx.exchange(&[(DRAGONFLY_BALL, 1)], &[(dyed, 1)])? {
            return Ok(());
        }
        ctx.pc_mut(|pc| pc.set_gold(pc.gold() - DYE_COST))?;
        ctx.play_sound(2215, false, 100, 50)?;
        ctx.fade(1, 0)?;
        ctx.wait(2000)?;
        ctx.fade(0, 0)?;
        ctx.say(131, "Easy, simple, dyeing is fun!$R;")
    })
}

// ---- Tonka Island: Education Manager (11001024) ---------------------------------------------------------------------

/// Education Manager (11001024), Tonka Island (map 10062000): busy with the possession training.
pub const EDUCATION_MANAGER: EventDef =
    event_def(11001024, "Script.M10062000.S11001024", EventKind::Npc, education_manager);

fn education_manager(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.random(1, 2)? == 1 {
            ctx.say(131, "It's training time now,$R;please don't disturb us.$R;")
        } else {
            ctx.say(131, "If enemy soldiers possess you,$R;you must concentrate hard,$R;$Potherwise you won't even know they're there$R;Even if possessed, don't give up,$R;$Rkeep resisting to the end,$R;and the enemy won't be able to control you$R;Got it?$R;$PNow on to the next training,$R;the next is...$R;")
        }
    })
}

// ---- Tonka Island: Event Puppet Researcher (11001030, 11001031) -----------------------------------------------------

/// Event Puppet Researcher (11001030), Tonka Island (map 10062000): teaches a marionette to greet.
pub const PUPPET_RESEARCHER_GREETING: EventDef =
    event_def(11001030, "Script.M10062000.S11001030", EventKind::Npc, puppet_researcher_greeting);

fn puppet_researcher_greeting(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Listen carefully.$R;When greeting someone, say 'Good day'$R;$RNow, repeat after me.$R;")?;
        ctx.say_npc(11001063, 131, "Good... day?$R;")?;
        ctx.say(131, "Hmm... I want to train you all into$R the image of elegant ladies,$R;but it's harder than I imagined...$R;")
    })
}

/// Event Puppet Researcher (11001031), Tonka Island (map 10062000): explains marionette research.
pub const PUPPET_RESEARCHER_TRAITS: EventDef =
    event_def(11001031, "Script.M10062000.S11001031", EventKind::Npc, puppet_researcher_traits);

fn puppet_researcher_traits(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Before transforming into a marionette,$R;it's very important to grasp the characteristics of that marionette.$R;$RWhat we research here is exactly those characteristics,$R if you're interested, feel free to listen.$R;")
    })
}

// ---- Tonka Island: Fickle Dark Merchant (11001143) ------------------------------------------------------------------

/// Fickle Dark Merchant (11001143), Tonka Island (map 10062000): hints at a hidden shop, worded by gender.
pub const FICKLE_DARK_MERCHANT: EventDef =
    event_def(11001143, "Script.M10062000.S11001143", EventKind::Npc, fickle_dark_merchant);

fn fickle_dark_merchant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.gender)? == lumeris_db::global::PcGender::Female {
            return ctx.say(131, "Hey!!$R;Miss over there! You're really quite cute!!$R;$RSeeing how cute you are, let me let you in on something special,$R;$PThere's a hidden shop on this street,$R;where you won't be spotted,$R;$Rthere's no signboard, but if you look around,$R once you find it, come on a date with me.$R;");
        }
        ctx.say(131, "Hey, handsome guy heading off!$R;Want me to introduce you to a cute girl?$R;$RJust introduce me to one,$R;and I'll tell you about something good...$R;")
    })
}

// ---- Tonka Island: Flower-Loving Miranda (11001129) -----------------------------------------------------------------

/// The flower room where the jar waits.
pub const JAR_ROOM_TEMPLATE: i32 = 50035000;
/// The flower room where the PC's empty body waits.
pub const BODY_ROOM_TEMPLATE: i32 = 50036000;
const MIRANDA_TITLE: &str = "Miranda who loves flowers";
const NO_STRANGERS: &str = "Ah... who's possessing you?$R;$RYou can't bring strangers in here!$R;";

/// Flower-Loving Miranda (11001129), Tonka Island (map 10062000): on the Neko jar quest she lets the PC into her
/// flower room, a private map instance; nobody may be possessing the PC.
pub const FLOWER_LOVING_MIRANDA: EventDef =
    event_def(11001129, "Script.M10062000.S11001129", EventKind::Npc, flower_loving_miranda);

/// Creates the room instance, stores its id under `key` and warps the PC inside.
fn enter_flower_room(ctx: &mut ScriptCtx, template: i32, key: &str) -> ScriptResult {
    let map = lumeris_scripts::bases::renew_instance(ctx, key, template, TONKA_MAP, 130, 180)?;
    ctx.warp(map as u32, 4, 7)
}

fn flower_loving_miranda(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (a, c) = ctx.pc_mut(|pc| (pc.a_mask.clone(), pc.c_mask.clone()))?;
        let started = a.test_flag(Neko_06::AnzuQuestStarted) && !a.test_flag(Neko_06::GotAnzu);
        if a.test_flag(Neko_06::GotAnzu) && !a.test_flag(Neko_06::EndedTalk) {
            ctx.say_t(131, "Oh, you.$R Are you conscious now?$R;$RThank goodness, for a moment I wondered what would happen...$R;", MIRANDA_TITLE)?;
            return ctx.pc_mut(|pc| pc.a_mask.set_flag(Neko_06::EndedTalk, true));
        }
        if started && c.test_flag(Neko_06::BodyRestored) {
            if ctx.possessioned_count()? == 0 {
                return enter_flower_room(ctx, JAR_ROOM_TEMPLATE, "Neko_06_Map_01");
            }
            return ctx.say(131, NO_STRANGERS);
        }
        if started && c.test_flag(Neko_06::LearnedRecoveryMethod) {
            ctx.say_t(131, "......I-i-i-inside, inside!$R;$RA-a-a person rolled their eyes!!$R;", MIRANDA_TITLE)?;
            ctx.say_npc_t(0, 131, "(O-oh no. The empty body's been noticed.$R;$RI need to hurry back...!)$R;", " ")?;
            if ctx.possessioned_count()? == 0 {
                return enter_flower_room(ctx, BODY_ROOM_TEMPLATE, "Neko_06_Map_02");
            }
            return ctx.say(131, NO_STRANGERS);
        }
        if started && !c.test_flag(Neko_06::TalkedToAnzu) {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_06::TalkedToMiranda, true))?;
            ctx.say_t(131, "I'm really troubled... mutter mutter$R;$P......Oh?$R;$ROh!? Are you here to pick up the jar?$R;$P...Yes, sealing it inside the jar was fine$R but it's still scary you know.$R;$RThank goodness,$R please take it away quickly.$R;", MIRANDA_TITLE)?;
            if ctx.select("Enter the room?", "", &["Enter", "Not yet"]).await? == 1 {
                if ctx.possessioned_count()? == 0 {
                    return enter_flower_room(ctx, JAR_ROOM_TEMPLATE, "Neko_06_Map_01");
                }
                return ctx.say(131, NO_STRANGERS);
            }
            return Ok(());
        }
        ctx.say(131, "I planted these flowers myself$R;")
    })
}

// ---- Tonka Island: Flying-Garden-Admiring Boy (11001057) ------------------------------------------------------------

/// Flying-Garden-Admiring Boy (11001057), Tonka Island (map 10062000): wants to be a flying garden pilot.
pub const GARDEN_ADMIRING_BOY: EventDef =
    event_def(11001057, "Script.M10062000.S11001057", EventKind::Npc, garden_admiring_boy);

fn garden_admiring_boy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "The flying garden is so beautiful!$R;I'm definitely going to become$R a flying garden pilot!$R;")
    })
}

// ---- Tonka Island: Food Shop (11001037) -----------------------------------------------------------------------------

/// Food Shop (11001037), Tonka Island (map 10062000): buys and sells food (shop 17) and cooks on commission.
pub const FOOD_SHOP: EventDef = event_def(11001037, "Script.M10062000.S11001037", EventKind::Npc, food_shop);

fn food_shop(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx
            .select("What brings you here?", "", &["Buy items", "Sell items", "Commission cooking", "Do Nothing"])
            .await?
        {
            1 => ctx.open_shop_buy(17).await,
            2 => ctx.open_shop_sell(17).await,
            3 => ctx.synthese(2040, 5, false).await,
            _ => Ok(()),
        }
    })
}

// ---- Tonka Island: Furniture Craftsman (11000870) -------------------------------------------------------------------

/// The Flying Garden Key.
pub const GARDEN_KEY: u32 = 10022700;
/// The Cabin furniture given once to flying garden owners.
pub const CABIN: u32 = 30001200;

/// Furniture Craftsman (11000870), Tonka Island (map 10062000): sells furniture (shop 154) and gives a Cabin once to
/// a PC holding the Flying Garden Key.
pub const FURNITURE_CRAFTSMAN: EventDef =
    event_def(11000870, "Script.M10062000.S11000870", EventKind::Npc, furniture_craftsman);

/// Whether the PC qualifies for the Cabin: garden key flag and item held, Cabin not yet given.
fn cabin_due(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    let (key_flag, got) =
        ctx.pc_mut(|pc| (pc.a_mask.test_flag(FGarden::GotGardenKey), pc.a_mask.test_flag(JJJRFlags::GotSmallHouse)))?;
    Ok(key_flag && !got && ctx.count_item(GARDEN_KEY)? >= 1)
}

fn furniture_craftsman(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(AYEFlags::TalkedToFurnitureCrafter))? {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(AYEFlags::TalkedToFurnitureCrafter, true))?;
            ctx.say(131, "Oh, a customer.$R;I haven't seen your face before.$R;$RI'm a furniture craftsman dealing in items$R;to decorate flying gardens.$R;If you'd like, become a regular customer!$R;")?;
        } else {
            if cabin_due(ctx)? {
                ctx.say(131, "Oh, that's a 'Flying Garden Key'.$R;$RThat means you own a flying garden$R;And so young too, really capable!$R;When I was your age$R;I was wandering aimlessly$R;Young people these days are so impressive$R;$PThen as your big brother$R;let me give some gifts to a capable younger sibling$R;$RAlthough it's a gift$R;it's not just some random little thing$R;$PHaha, here's a gift for you$R;1 'Cabin'!!$R;")?;
                if ctx.check_inventory(CABIN, 1)? {
                    ctx.say(131, "The 'Cabin' is quite heavy, can you carry it?$R;")?;
                    if ctx.select("What would you like to do?", "", &["Sort items first", "Receive the cabin"]).await?
                        == 2
                    {
                        // security: the key, the not-yet-given flag and the bag room are checked again after the
                        // menu, so a second dialog or a dropped key cannot get another Cabin
                        if !cabin_due(ctx)? || !ctx.check_inventory(CABIN, 1)? {
                            return Ok(());
                        }
                        ctx.pc_mut(|pc| pc.a_mask.set_flag(JJJRFlags::GotSmallHouse, true))?;
                        // gift: one Cabin per character, guarded by `JJJRFlags::GotSmallHouse` set just above
                        ctx.give_item(CABIN, 1, 0, 0)?;
                        ctx.say(131, "For renovating, dismantling, or buying furniture$R;welcome to our shop!$R;")?;
                        ctx.play_sound(2040, false, 100, 50)?;
                        ctx.say(131, "Got 'Cabin'$R;")?;
                    }
                    return Ok(());
                }
                return ctx.say(131, "Lighten your luggage and come back.$R;");
            }
            ctx.say(131, "Furniture~ how about some furniture?$R;Same prices as 20 years ago!$R;")?;
        }

        if ctx.select("What to do?", "", &["Buy furniture", "Do Nothing"]).await? == 1 {
            ctx.open_shop_buy(154).await?;
        }
        Ok(())
    })
}

// ---- Tonka Island: Giant Guard Robot (11001138) ---------------------------------------------------------------------

/// Giant Guard Robot (11001138), Tonka Island (map 10062000): rings.
pub const GIANT_GUARD_ROBOT: EventDef =
    event_def(11001138, "Script.M10062000.S11001138", EventKind::Npc, giant_guard_robot);

fn giant_guard_robot(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "Ring ring... ring......$R;") })
}

pub static EVENTS: &[EventDef] = &[
    WIND_MANAGER,
    WORKING_TEDDY,
    AION_SAUS_GUIDE,
    APPRAISER,
    ASSISTANT_HALLELUJAH_FACTORY,
    ASSISTANT_HALLELUJAH_DELIVERY,
    ASSISTANT_HALLELUJAH_SAILS,
    BACKACHE_GRANDPA,
    BROKEN_GIGANT,
    DOLUS_HALLELUJAH_SILENT,
    DOLUS_HALLELUJAH_BELL,
    DOLUS_PINO_HQ,
    DOLUS_PINO_BORED,
    DOLUS_PINO_SCARED,
    DREAMING_CRAFTSMAN,
    DYE_SHOP_AUNTIE,
    EDUCATION_MANAGER,
    PUPPET_RESEARCHER_GREETING,
    PUPPET_RESEARCHER_TRAITS,
    FICKLE_DARK_MERCHANT,
    FLOWER_LOVING_MIRANDA,
    GARDEN_ADMIRING_BOY,
    FOOD_SHOP,
    FURNITURE_CRAFTSMAN,
    GIANT_GUARD_ROBOT,
];
