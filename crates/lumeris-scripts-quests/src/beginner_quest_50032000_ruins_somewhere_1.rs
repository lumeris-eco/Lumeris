//! Teeta at the end of the beginner prologue, the Luna cosplayer in Downtown, the DEM beginner quest (Acropolis City
//! Core, Training Room, Step Canyon, Hell Desert, DEM Customize Room) and the dual job quest givers in Uptown and the
//! Endless Corridor B41F.

use futures::future::BoxFuture;
use lumeris_db::global::{DemForm, PcRace};
use lumeris_db::item::types::EquipSlot;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, QuestTexts, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::bases::owns_instance;
use lumeris_scripts::flags::{Beginner01, DEMNewbie, DJQuest};

const TEETA: &str = "Teeta";
const DEM_NS4410: &str = "DEM-NS4410";
const QUARK: &str = "Quark";
const FRAISE: &str = "Fraise";

/// The beginner instance exit: map 10023100 at 250,132.
const EXIT_MAP: u32 = 10023100;

/// Whether the PC stands on its own `Beginner_Map` instance.
fn on_own_instance(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    let (map, inst) = ctx.pc_mut(|pc| (pc.map_id, pc.c_int["Beginner_Map"]))?;
    Ok(map == inst as u32 && owns_instance(ctx, inst)?)
}

/// Deletes the previous beginner instance `old`.
fn delete_old_instance(ctx: &mut ScriptCtx, old: i32) -> ScriptResult {
    // security: only an instance the PC created is deleted; a stale id never removes another player's map
    if owns_instance(ctx, old)? {
        ctx.delete_map_instance(old)?;
    }
    Ok(())
}

/// Opens a new beginner instance of `template` (with its spawn file when `spawns` is set), stores it as
/// `Beginner_Map`, warps the PC to `(x, y)` in it and returns the previous instance id.
fn next_instance(
    ctx: &mut ScriptCtx,
    template: i32,
    spawns: Option<&str>,
    x: u8,
    y: u8,
) -> Result<i32, ScriptError> {
    let old = ctx.pc_mut(|pc| pc.c_int["Beginner_Map"])?;
    let map = ctx.create_map_instance_basic(template, EXIT_MAP, 250, 132, false)?;
    ctx.pc_mut(|pc| pc.c_int["Beginner_Map"] = map)?;
    if let Some(file) = spawns {
        ctx.load_spawn_file(map, file)?;
    }
    ctx.warp(map as u32, x, y)?;
    Ok(old)
}

// ---- Ruins of Acronia Continent (50032000) -------------------------------------------------------------------------

/// Teeta (13000165), Ruins of Acronia Continent (map 50032000): ends the prologue and sends the PC to its era.
pub const TEETA_RUINS: EventDef = event_def(
    13000165,
    "Script.M50032000.S13000165",
    EventKind::Npc,
    teeta_ruins,
);

fn teeta_ruins(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx.pc_mut(|pc| pc.c_int["Country"])? {
            0 => taiwan_beginner(ctx).await,
            1 => japan_beginner(ctx),
            _ => Ok(()),
        }
    })
}

async fn taiwan_beginner(ctx: &mut ScriptCtx) -> ScriptResult {
    let (hack, left) = ctx.pc_mut(|pc| {
        (
            pc.c_int["NewQuestHack"],
            pc.c_mask.test_flag(Beginner01::LeftAcropolis),
        )
    })?;
    if hack == 1 {
        return ctx.say(131, "Why are you still here??$R;");
    }
    if !left {
        return Ok(());
    }
    ctx.say_npc_t(
        13000165,
        132,
        "Are you hurt anywhere?$R;$RGood, thank goodness...$R;$RThis place is...$R;the Acronia Continent of several centuries ago,$R;$Rin that final battle$R;that destroyed the Emir world...$R;",
        TEETA,
    )?;
    ctx.say_npc_t(
        13000165,
        131,
        "After the war,$R;the Emir world endured$R;a long era of chaos and stagnation.$R;$PDon't worry,$R;$Rthe Acropolis you are about to visit$R;in 'our era'$R;will once again find peace and prosperity.$R;",
        TEETA,
    )?;
    ctx.say_npc_t(
        13000165,
        132,
        "But... the danger has not entirely vanished.$R;$R'They'...$R;the invaders' assault still continues!$R;$POvercome the threat of 'them'...$R;$RDon't worry, you can definitely do it!!$R;",
        TEETA,
    )?;
    ctx.say_npc_t(
        13000165,
        132,
        "Before long...$R;a peril full of danger will descend here.$R;$RCome... I will send you back$R;to our original era.$R;$RUntil we meet again!!$R;$PSince the event is ongoing,$R;if you choose 'Continue listening to the story'$R;$PI'll give you an unexpected surprise!$R;",
        TEETA,
    )?;
    let choice = ctx
        .select(
            "What to do?",
            "",
            &[
                "Continue listening to the story",
                "Go directly to Acropolis",
            ],
        )
        .await?;
    // security: the once-flag is read again after the menu, so two runs cannot both take the gift
    if ctx.pc_mut(|pc| pc.c_int["NewQuestHack"])? == 1 {
        return Ok(());
    }
    match choice {
        1 => {
            ctx.play_sound(2040, false, 100, 50)?;
            // gift: the prologue present, once; NewQuestHack is set in the same step
            ctx.give_item(10066307, 1, 0, 0)?;
            finish_prologue(ctx)?;
            ctx.say_npc_t(
                13000165,
                131,
                "The gift I'm giving you now$R;is a small present specially prepared$R;to help you stand against the invaders of the world ahead.$R;$PWhatever you do, don't drop it on the ground!$R;$RIf you feel you no longer need it,$R;please toss it into a nearby trash can.$R;",
                TEETA,
            )?;
            let x = ctx.random(199, 204)? as u8;
            let y = ctx.random(64, 68)? as u8;
            ctx.warp(10018102, x, y)
        }
        2 => {
            finish_prologue(ctx)?;
            let x = ctx.random(245, 250)? as u8;
            let y = ctx.random(126, 131)? as u8;
            ctx.warp(10023100, x, y)
        }
        _ => Ok(()),
    }
}

/// Marks the prologue as done.
fn finish_prologue(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| {
        pc.c_int["NewQuestHack"] = 1;
    })
}

fn japan_beginner(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(
        132,
        "Are you hurt anywhere?$R;$RYes, thank goodness...$R;$PThis place is...$RThe Acronia Continent of several centuries ago.$R;$RDuring that war which utterly destroyed$Rthe Emir world... in the final battle...$R;",
        TEETA,
    )?;
    ctx.say_t(
        131,
        "After the war, the Emir world endured$Ra long era of chaos and stagnation.$R;$PDon't worry,$R;$Rthe Acropolis of 'our era' that you are headed to$Rhas regained peace and prosperity.$R;",
        TEETA,
    )?;
    ctx.say_t(
        132,
        "However... the threat$Rhas not completely passed.$R;$R'They'... the dimensional invaders' assault$Rstill quietly progresses to this day.$R;$PIlluminate the true threat with a clear mind.$R;$RDon't worry,$Ryou can certainly do it.$R;",
        TEETA,
    )?;
    ctx.say_t(
        132,
        "Soon, terrible miasma$Rwill descend here as well.$R;$RCome... Teeta will send you back$Rto our original era.$R;$RWe shall meet again soon.$R;",
        TEETA,
    )?;
    ctx.show_effect(4023)?;
    ctx.wait(1980)?;
    let race = ctx.pc_mut(|pc| pc.race)?;
    let home = match race {
        PcRace::Emil => (30090002, 2, 2),
        PcRace::Titania => (30140000, 12, 15),
        PcRace::Dominion => (30141000, 11, 17),
        _ => return Ok(()),
    };
    ctx.warp(home.0, home.1, home.2)
}

// ---- Downtown (10024000) -------------------------------------------------------------------------------------------

const LUNA_GIRL: &str = "Girl Cosplaying as Luna";

/// Girl Cosplaying as Luna (18000242), Downtown (map 10024000): talks about the Luna collaboration video.
pub const LUNA_COSPLAYER: EventDef = event_def(
    18000242,
    "Script.M10024000.S18000242",
    EventKind::Npc,
    luna_cosplayer,
);

fn luna_cosplayer(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "\"Hehe... Ares,$R;you're late again today, huh?\"$R;",
            LUNA_GIRL,
        )?;
        ctx.say_t(111, "............$R;", LUNA_GIRL)?;
        ctx.say_t(
            134,
            "Th-that's not quite right...$R;Luna's voice is a little more$R;refined, like this...$R;$PAh... waaa~$R;did you see me$R;doing something embarrassing??$R;$PThis outfit, you see...$R;$RIt's from a game called$R;\"Luna ~Harmony$R;       of Silverstar~\"$R;$R...and it's the costume of$R;the heroine \"Luna\"!$R;$PI worked hard to make it~ ♪$R;I want to become$R;just like Luna!$R;$PRight now, at Theater 3,$R;you can watch the$R;promotional video! ♪$R;$PIf you go and see what$R;kind of girl Luna is,$R;I'd be so happy~$R;$P...Oh!$R;At the end of the promotional video$R;there's some special info too!$R;$PIf you watch all the way$R;to the end, I'd be thrilled~$R;",
            LUNA_GIRL,
        )
    })
}

// ---- Emil Tribe's Dream (30203003) ---------------------------------------------------------------------------------

const TITA: &str = "Tita";
const PRIMULA: &str = "Fairy Primula";

/// First step of the event navi "DEM Tutorial"; step `n` is `DEM_NAVI + 10 * n`, 13 steps.
const DEM_NAVI: u32 = 10201200;

/// Finishes the DEM tutorial navi step `done` and shows the next one.
fn navi_next(ctx: &mut ScriptCtx, done: u32) -> ScriptResult {
    ctx.navi_quest_completed_up(DEM_NAVI + 10 * done)?;
    if done < 13 {
        ctx.navi_quest_mark_up(DEM_NAVI + 10 * (done + 1))?;
    }
    Ok(())
}

/// Tita (11002162), Emil Tribe's Dream (map 30203003): meets a new DEM, starts the event navi "DEM Tutorial" with
/// Primula and wakes the PC into the DEM tutorial (map 50080000).
pub const TEETA_DEM_DREAM: EventDef = event_def(
    11002162,
    "Script.M30203003.S11002162",
    EventKind::Npc,
    teeta_dem_dream,
);

fn teeta_dem_dream(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let name = ctx.pc_mut(|pc| pc.name.clone())?;
        ctx.say_t(
            131,
            &format!("Nice to meet you, I believe.$R;Your name is...$R;{name}, it seems.$R;$P...Though it seems you don't$R;have that name yet.$R;I just have a feeling you will.$R;$P...Oh, I'm late in$R;introducing myself.$R;"),
            "???",
        )?;
        ctx.say_t(
            131,
            "I am Tita,$R;archangel of Titania's third clan.$R;$R;I'm honoured to meet you.$R;$PNormally a DEM like you$R;never comes here...$R;$R;After all, machines without a heart$R;do not dream.$R;$PYou are a newborn doll...$R;$R;but a special doll with a heart...$R;...because this is$R;inside your dream.$R;$PIt seems the world has begun$R;to change toward hope.$R;$PSince we've finally met, before$R;you set out let me briefly explain$R;the \"Event Navigation\"$R;so you won't lose your way.$R;",
            TITA,
        )?;
        ctx.say_t(
            131,
            "I will now open the$R;\"Event Navigation Window\"$R;for you.$R;$PIn the navigation window, choose$R;\"DEM Tutorial\" and click$R;the \"Start Navi\" button.$R;",
            TITA,
        )?;
        ctx.open_navi(DEM_NAVI + 10, 1)?;
        ctx.navi_quest_mark_up(DEM_NAVI + 10)?;
        ctx.say_t(
            131,
            "Can you see the pink fairy?$R;$R;That's the fairy \"Primula.\"$R;",
            TITA,
        )?;
        ctx.say_t(
            0,
            "Tita! Is this my partner?$R;Yeah, looks pretty promising!$R;$R;Nice to meet you!$R;",
            "???",
        )?;
        ctx.say_t(
            0,
            "My name's Primula!$R;Primula the fairy.$R;$PTita can't go where you're going,$R;so I'll guide and support you$R;in her place.$R;$PWhy me as your guide? Well, we$R;fairies are really curious, so we$R;know all kinds of rumours$R;from all over the world.$R;$PSo whenever someone's in trouble,$R;or we hear some strange story,$R;we fairies share$R;those rumours with each other.$R;$PMy hobby is writing them down$R;like a diary, and I update them$R;in the \"Event Navigation.\"$R;",
            PRIMULA,
        )?;
        ctx.say_t(
            131,
            "When you start the navi like now,$R;Primula appears$R;at your side.$R;$PRight now Primula is facing me;$R;that's her telling you$R;\"go this way.\"$R;$PBut Primula slips through walls,$R;so think of it as only$R;a rough direction, all right?$R;",
            TITA,
        )?;
        ctx.say_t(
            0,
            "Geez, just go through the walls.$R;I've met lots of people, but you're$R;the only one who ever walked into$R;a wall doing what I said, Tita!$R;",
            PRIMULA,
        )?;
        ctx.say_t(131, "Ah, I asked you to keep$R;that a secret...$R;", TITA)?;
        ctx.say_t(
            131,
            "Like this, Primula will teach you$R;all sorts of things.$R;$PThe world is wide. If you ever$R;wonder \"what should I do now?\",$R;please ask Primula.$R;$PEven if you close the event$R;navigation by mistake,$R;don't panic.$R;$PPress \"Event Navi\" under$R;Quest Navi Info in the menu$R;and the navigation window$R;will open again.$R;",
            TITA,
        )?;
        ctx.say_t(
            131,
            "It's already time to wake up.$R;$PDon't worry.$R;The world is on your side...$R;",
            TITA,
        )?;
        // 2017: the dream fades to white before the loading screen; the warp clears the fade
        ctx.fade(1, 1)?;
        ctx.wait(990)?;
        navi_next(ctx, 1)?;
        // a new DEM wakes into the DEM tutorial; the Amis lessons come later
        let old = next_instance(ctx, DEM_CORE, None, DEM_CORE_ENTRY.0, DEM_CORE_ENTRY.1)?;
        delete_old_instance(ctx, old)
    })
}

/// Dominion World - Acropolis City Core, the first map of the DEM tutorial.
const DEM_CORE: i32 = 50080000;
/// Entry cell in front of DEM-NS4410 (26,20).
const DEM_CORE_ENTRY: (u8, u8) = (26, 24);

/// Tutorial progress after the City Core, in `c_int[DEM_STAGE]`.
const DEM_STAGE: &str = "DEM_Tutorial";
/// Dr. Quark's EP: marked due with his gifts, paid on his last page.
const QUARK_EP: &str = "DEM_QuarkEp";
const EP_DUE: i32 = 1;
const EP_PAID: i32 = 2;
/// Once-only reminders on a talk again (bits): the unset chips in the Training Room, then the gear pages of the Gun
/// Hand and the Axe Hand stops. Once each, so a PC that keeps a chip or the old hand is never held back.
/// The DEMIC how-to pages (2017 #23-27), read with the panel open.
const DEMIC_HOW: &str = "First press the \"Swap\" button at$R;the lower left.$R;$R;Then you can swap chips$R;on the panel.$R;$PNormally this costs 5 EP, but$R;not while DEMIC Customize$R;is active.$R;$PNext pick the chip type at the top$R;right, and drag and drop a chip$R;icon from the list onto the panel.$R;$PWhen you've placed them,$R;press \"Confirm\" and you're done.$R;$PWhen the chips are placed,$R;report to me again.$R;";

const REMINDED: &str = "DEM_Reminded";
const REMIND_CHIPS: i32 = 1;
const REMIND_GUN: i32 = 2;
const REMIND_AXE: i32 = 4;

/// Marks reminder `bit` shown; true when it was not shown before.
fn remind_once(ctx: &mut ScriptCtx, bit: i32) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| {
        let first = pc.c_int[REMINDED] & bit == 0;
        pc.c_int[REMINDED] |= bit;
        first
    })
}
/// Training Room: the 30 EP top-up was given.
const T_EP: i32 = 1;
/// Training Room: the Melee Chip BOX and the DEMIC Customize were given.
const T_BOX: i32 = 2;
/// Training Room: the DEMIC lesson was heard.
const T_DEMIC: i32 = 3;
/// Training Room: Cost Limit Add alpha and beta were given.
const T_COST: i32 = 4;
/// Step Canyon: sent to the ambush.
const C_AMBUSH: i32 = 5;
/// Step Canyon: the ambush is over; the first escape.
const C_ESCAPE1: i32 = 6;
/// Step Canyon: back with DEM-NS4410 for the Gun Hand.
const C_GUN_TALK: i32 = 7;
/// Step Canyon: the Gun Hand and the Ranged Chip BOX were given.
const C_GUN: i32 = 8;
/// Step Canyon: the second escape.
const C_ESCAPE2: i32 = 9;
/// Step Canyon: back with DEM-NS4410 for the Axe Hand.
const C_AXE_TALK: i32 = 10;
/// Step Canyon: the Axe Hand and the Magic Chip BOX were given.
const C_AXE: i32 = 11;
/// Step Canyon: the last run to the exit.
const C_EXIT: i32 = 12;
/// Dr. Quark: the starter gifts and the EP were given.
const DONE: i32 = 13;

fn stage(ctx: &mut ScriptCtx) -> Result<i32, ScriptError> {
    ctx.pc_mut(|pc| pc.c_int[DEM_STAGE])
}

fn set_stage(ctx: &mut ScriptCtx, v: i32) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_int[DEM_STAGE] = v)
}

/// A get-message window without a speaker.
fn got(ctx: &mut ScriptCtx, text: &str) -> ScriptResult {
    ctx.say_npc_t(0, 65535, text, " ")
}

// ---- DEM beginner quest: Acropolis City Core (50080000) and Training Room (50081000) --------------------------------

/// DEM-NS4410 (11002163), Dominion World - Acropolis City Core (map 50080000): DEM introduction, form change, the
/// Blade Hand and the parts window, 6 EP and the cost limit lesson, then the Training Room instance.
pub const DEM_NS4410_CORE: EventDef = event_def(
    11002163,
    "Script.M50080000.S11002163",
    EventKind::Npc,
    dem_ns4410_core,
);

const FORM_CHANGE_HOW: &str = "To change form, right-click$R;yourself and choose$R;\"Form Change.\"$R;$PNow try it for real.$R;Switch to \"Machina Form.\"$R;";
const PARTS_HOW: &str = "Now, let's fit the part. I'll open$R;the \"Customize Window\"; equip$R;the part I just gave you.$R;$PPick \"Arm Parts\" from the types$R;at the top right, then double-click$R;the part icon you want in the list.$R;$PReport to me when done.$R;";

fn dem_ns4410_core(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (intro, parts) = ctx.pc_mut(|pc| {
            let m = &pc.c_mask;
            (
                m.test_flag(DEMNewbie::HeardFormChangeIntro),
                m.test_flag(DEMNewbie::GotModParts),
            )
        })?;
        if !intro {
            ctx.say_t(
                0,
                "You're awake.$R;$PYou took quite a while$R;to boot up.$R;$PI am model \"DEM-NS4410,\"$R;in charge of your education.$R;$R;First, take in some input$R;about ourselves.$R;$PThe natives of this land$R;call us \"DEM.\"$R;$PWe are weapons, an army.$R;By the will of \"Mother,\" who unites$R;us, we are invading this land.$R;$PThe lifeforms living here, the$R;Dominion, are a human race$R;hostile to us.$R;$PThere are other humans too, the$R;Emil and Titania races, but you may$R;regard them all as enemies.$R;$R;Has all that been input?$R;",
                DEM_NS4410,
            )?;
            ctx.say_t(
                0,
                "Good.$R;$PNow, you'll undergo some simple$R;training, then go straight$R;to the battlefield.$R;$PThat is why you were made,$R;your reason to exist.$R;$P...What you can do should already$R;be input, but let's recheck it,$R;as a calibration too.$R;",
                DEM_NS4410,
            )?;
            ctx.say_t(
                0,
                "First, form change.$R;$PAll new-model DEMs like you$R;have this function as standard...$R;a human look close to the Emil$R;race is your normal appearance.$R;$PThis is called Normal Form.$R;$PThis form's main trait$R;is its low combat power.$R;$PIt was added so you new DEMs$R;can infiltrate and hide in the$R;human world without$R;drawing suspicion.$R;$PAnd to fight,$R;we must change \"Form.\"$R;$PIn \"Normal Form\" you can equip$R;weapons and clothes, but you$R;can't use our true power.$R;$PIn \"Machina Form,\" however,$R;you can use your full power.$R;",
                DEM_NS4410,
            )?;
            ctx.say_t(0, FORM_CHANGE_HOW, DEM_NS4410)?;
            return ctx.pc_mut(|pc| pc.c_mask.set_flag(DEMNewbie::HeardFormChangeIntro, true));
        }
        if !parts {
            if ctx.pc_mut(|pc| pc.form)? != DemForm::Machina {
                return ctx.say_t(0, FORM_CHANGE_HOW, DEM_NS4410);
            }
            ctx.say_t(
                0,
                "Good, you changed$R;form without trouble.$R;$POn to the next lesson.$R;$R;...Hm, you have no armament.$R;$PYou new models are flexible, so you$R;carry no fixed weapons; that should$R;already be input.$R;$R;For now, I'll give you a weapon.$R;",
                DEM_NS4410,
            )?;
            // gift: the Blade Hand, once; GotModParts is set in the same step
            ctx.give_item(BLADE_HAND, 1, 0, 0)?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(DEMNewbie::GotModParts, true))?;
            got(ctx, "(Got \"Blade Hand\"!)$R;")?;
            ctx.say_t(
                0,
                "What I gave you is Machina Form$R;equipment called$R;an \"Arm Part.\"$R;$PIn Machina Form you can swap the$R;head, body, arms, legs and back$R;part by part.$R;$PSome come as one piece, called$R;Set Form... but never mind that.$R;",
                DEM_NS4410,
            )?;
            ctx.say_t(0, PARTS_HOW, DEM_NS4410)?;
            return ctx.dem_parts().await;
        }
        if ctx.pc_mut(|pc| pc.inventory.parts()[EquipSlot::RightHand as usize].is_none())? {
            ctx.say_t(0, PARTS_HOW, DEM_NS4410)?;
            return ctx.dem_parts().await;
        }
        ctx.say_t(
            0,
            "Looks like the arm part$R;is equipped.$R;$PNext, chips...$R;Hm, your cost limit$R;hasn't grown enough.$R;$PI'll open the$R;\"Cost Limit Window.\"$R;",
            DEM_NS4410,
        )?;
        // security: the EP and its flag are set together, before the cost limit window wait
        ctx.pc_mut(|pc| {
            if !pc.c_mask.test_flag(DEMNewbie::GotEp) {
                pc.ep = pc.ep.saturating_add(6);
                pc.c_mask.set_flag(DEMNewbie::GotEp, true);
            }
        })?;
        // 2017: the window opens on 「コストリミットウィンドウを開くぞ」 and the next pages are read with it open
        ctx.dem_cl_open()?;
        ctx.say_t(
            0,
            "We are not living beings.$R;$R;So \"growth,\" for us, means$R;customizing ourselves.$R;$PWe store points$R;called \"EP.\"$R;$PIt stands for Engage Points: battle$R;experience updates our database$R;and slowly increases$R;expandability.$R;$PThink of the cost limit I mentioned$R;as that expandability.$R;$PI hear those who travel to many$R;lands or do infiltration work store$R;EP faster than by fighting...$R;but that is only a rumour.$R;",
            DEM_NS4410,
        )?;
        ctx.say_t(
            0,
            "Spending this stored EP$R;raises your \"Cost Limit.\"$R;$PWhen the \"Cost Limit\" rises far$R;enough, your own level rises too.$R;$PThe panel called \"DEMIC\"$R;also expands...$R;I'll explain that later.$R;$PFor now, use all your EP$R;to raise the \"Cost Limit.\"$R;$PPress \"Spend EP\" and enter$R;the amount to spend.$R;$R;Close the Cost Limit Window$R;when done.$R;",
            DEM_NS4410,
        )?;
        ctx.dem_cl_wait().await?;
        ctx.say_t(
            0,
            "On to the next lesson.$R;...There isn't enough equipment here.$R;$R;We're moving.$R;",
            DEM_NS4410,
        )?;
        // 2017: a white fade before the move to the Training Room
        ctx.fade(1, 1)?;
        ctx.wait(990)?;
        navi_next(ctx, 2)?;
        let old = next_instance(ctx, 50081000, None, 10, 14)?;
        delete_old_instance(ctx, old)
    })
}

/// Blade Hand, the first arm part.
const BLADE_HAND: u32 = 81500300;
/// Melee Chip BOX.
const MELEE_CHIP_BOX: u32 = 20050536;
/// DEMIC Customize (LV30 and below).
const DEMIC_CUSTOMIZE: u32 = 16006432;
/// Cost Limit Add alpha (LV30 and below).
const COST_LIMIT_ALPHA: u32 = 16006102;
/// Cost Limit Add beta (LV30 and below).
const COST_LIMIT_BETA: u32 = 16006112;

const ECO_SHOP_HOW: &str = "At the edge of your view, probably$R;the right, there's an icon marked$R;\"ECO SHOP.\" Click it.$R;";

/// DEM-NS4410 (11002164), Training Room (map 50081000): 30 EP, the DEMIC and chip lessons with the Melee Chip BOX,
/// DEMIC Customize and Cost Limit Add alpha and beta, then the Step Canyon instance.
pub const DEM_NS4410_TRAINING: EventDef = event_def(
    11002164,
    "Script.M50081000.S11002164",
    EventKind::Npc,
    dem_ns4410_training,
);

fn dem_ns4410_training(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if stage(ctx)? < T_EP {
            ctx.say_t(
                0,
                "Once more, chips next...$R;Hm, your cost limit still$R;hasn't grown enough.$R;$PI've just topped up your EP.$R;Use all of it to$R;raise your cost limit.$R;",
                DEM_NS4410,
            )?;
            // security: the EP and the stage are set together, before the cost limit window wait
            ctx.pc_mut(|pc| {
                if pc.c_int[DEM_STAGE] < T_EP {
                    pc.ep = pc.ep.saturating_add(30);
                    pc.c_int[DEM_STAGE] = T_EP;
                }
            })?;
            ctx.dem_cl().await?;
        }
        let at = stage(ctx)?;
        if at < T_BOX {
            ctx.say_t(
                0,
                "...Good, that should do for now.$R;$PNow, the next explanation.$R;$R;You raised your cost limit, but$R;that alone won't make you stronger.$R;$PTo actually raise performance,$R;you must use \"Chips.\"$R;$PBy setting chips in a panel called$R;\"DEMIC,\" you raise$R;your performance.$R;$PSo we gain \"strength\" by raising$R;the cost limit, expanding$R;the panel and$R;embedding chips.$R;",
                DEM_NS4410,
            )?;
            ctx.say_t(
                0,
                "Chips come as \"Status Chips\"$R;that raise base stats,$R;$P\"Skill Chips\"$R;that grant skills,$R;$Pand \"Limitation Chips\" that raise$R;all base stats at once.$R;$R;Three kinds in all.$R;$PPlace these chips freely on the$R;DEMIC panel to shape$R;the stats you want.$R;$P...Rather than lecture, you'll$R;learn faster by trying it.$R;$PHere are some chips;$R;try setting them in your DEMIC.$R;",
                DEM_NS4410,
            )?;
            // gift: the chip box and the DEMIC Customize, once; the stage is set in the same step
            ctx.give_item(MELEE_CHIP_BOX, 1, 0, 0)?;
            // gift: same step as the chip box
            ctx.give_item(DEMIC_CUSTOMIZE, 1, 0, 0)?;
            set_stage(ctx, T_BOX)?;
            got(ctx, "(Got \"Melee Chip BOX\"!)$R;")?;
            ctx.say_t(
                0,
                "I'll only give it once,$R;so don't lose it.$R;$R;Double-click the \"Melee Chip BOX\"$R;to take out its contents.$R;",
                DEM_NS4410,
            )?;
            got(ctx, "(Got \"DEMIC Customize\"!)$R;")?;
            return ctx.say_t(
                0,
                "DEMIC normally costs 5 EP,$R;but with \"DEMIC Customize\"$R;it costs no EP.$R;Use it.$R;$PCall me once you've$R;taken out the chips.$R;",
                DEM_NS4410,
            );
        }
        if at < T_DEMIC {
            ctx.say_t(0, "Set the chips$R;in your DEMIC.$R;", DEM_NS4410)?;
            // 2017: the panel opens on this page and the how-to pages are read with it open
            ctx.dem_ic_open()?;
            ctx.say_t(
                0,
                DEMIC_HOW,
                DEM_NS4410,
            )?;
            set_stage(ctx, T_DEMIC)?;
            return ctx.dem_ic_wait().await;
        }
        if at < T_COST {
            ctx.say_t(
                0,
                "Set the chips$R;in your DEMIC.$R;$PCan't place all the chips...?$R;Strange, that shouldn't be.$R;$PAh, I see. Your setup$R;isn't finished yet.$R;$PWith Mother's support we can go to$R;battle with an expanded$R;cost limit from the start.$R;",
                DEM_NS4410,
            )?;
            ctx.say_t(
                0,
                &format!("{ECO_SHOP_HOW}$PUnder \"Free support items for$R;LV30 and below\" there are$R;\"Cost Limit Add α\" and$R;\"Cost Limit Add β.\"$R;$PThanks to Mother's support you$R;can get these unconditionally.$R;"),
                DEM_NS4410,
            )?;
            // gift: alpha and beta, once; the stage is set in the same step
            ctx.give_item(COST_LIMIT_ALPHA, 1, 0, 0)?;
            // gift: same step as alpha
            ctx.give_item(COST_LIMIT_BETA, 1, 0, 0)?;
            set_stage(ctx, T_COST)?;
            got(ctx, "(Got \"Cost Limit Add α\" and$R;\"Cost Limit Add β\"!)$R;")?;
            ctx.say_t(
                0,
                "I'm issuing them this time; if you$R;need more, get them$R;from the ECO SHOP.$R;$PThey have a time limit; when it$R;runs out, just get them again.$R;$PReport to me when all$R;the chips are placed.$R;",
                DEM_NS4410,
            )?;
            return ctx.say_t(
                0,
                "Right, I must explain a phenomenon$R;unique to you new models.$R;$PAt the top right of the DEMIC$R;there's a yellow, round,$R;chip-like thing.$R;$PIt's called an$R;\"Engage Task.\"$R;$PMuch about Engage Tasks is still$R;unknown, but they seem to boost$R;the output of adjacent chips.$R;$R;Use them well when$R;placing chips.$R;$POnce you're ready,$R;next comes real combat.$R;",
                DEM_NS4410,
            );
        }
        ctx.say_t(0, "Are you ready?$R;", DEM_NS4410)?;
        // security: only a PC still at this step moves on, so a later stage never goes back to the canyon gifts
        if at != T_COST {
            return Ok(());
        }
        if !ctx.is_cost_limit_active(false)? {
            return ctx.say_t(
                0,
                &format!("Cost Limit Add α$R;doesn't seem to be active.$R;$P{ECO_SHOP_HOW}$PFrom \"Free support items for$R;LV30 and below,\" buy$R;\"Cost Limit Add α.\"$R;$POnce bought, double-click$R;the item to use it.$R;"),
                DEM_NS4410,
            );
        }
        // 2017 #50: a first "are you ready" with chips still in the bag reopens the panel with the how-to pages
        if ctx.has_unset_chips()? && remind_once(ctx, REMIND_CHIPS)? {
            ctx.say_t(
                0,
                "Some chips aren't set$R;yet. Is your DEMIC$R;adjustment done?$R;",
                DEM_NS4410,
            )?;
            ctx.dem_ic_open()?;
            ctx.say_t(0, DEMIC_HOW, DEM_NS4410)?;
            return ctx.dem_ic_wait().await;
        }
        ctx.say_t(
            0,
            "Good, the chips are placed.$R;$PNow you go into real combat. Our$R;forces have gone ahead; your mission$R;is to destroy a small$R;Dominion village.$R;$P...They have a few warriors, the rest$R;are non-combatants. It won't be$R;hard. Eliminate every enemy$R;you see.$R;$P...Is that truly what we$R;should be doing...$R;No, never mind.$R;One must not question orders.$R;",
            DEM_NS4410,
        )?;
        set_stage(ctx, C_AMBUSH)?;
        navi_next(ctx, 3)?;
        let old = next_instance(ctx, 50082000, None, 58, 47)?;
        delete_old_instance(ctx, old)
    })
}

// ---- DEM beginner quest: Step Canyon (50082000, 50083000) -----------------------------------------------------------

/// Step Canyon (50083000) with its attackers.
const CANYON_ESCAPE: i32 = 50083000;
const CANYON_SPAWNS: &str = "DB/Spawns/50083000.xml";

/// Dominion Warrior (11002199), Step Canyon (map 50082000): the ambush scene; the new model strikes its ally and
/// the next Step Canyon instance opens.
pub const STEP_CANYON_AMBUSH: EventDef = event_def(
    11002199,
    "Script.M50082000.S11002199",
    EventKind::Npc,
    step_canyon_ambush,
);

const DEM_AT121: &str = "DEM-AT121";
const DEM_KN82: &str = "DEM-KN82";
const DEM_NG62: &str = "DEM-NG62";
const DOMINION_GIRL: &str = "Dominion Girl";
const DOMINION_WARRIOR: &str = "Dominion Warrior";

fn step_canyon_ambush(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // security: the scene runs only on the PC's own Step Canyon instance, so another player's canyon never opens
        // the next instance; the canyons DEM-NS4410 opens later skip it
        if !on_own_instance(ctx)? || stage(ctx)? > C_AMBUSH {
            return Ok(());
        }
        ctx.say_npc_t(
            0,
            0,
            "Please!$R;Do what you want with me!$R;Just spare her!$R;",
            "",
        )?;
        ctx.say_npc_t(0, 0, "Dominion... target acquired...$R;attacking...$R;", DEM_AT121)?;
        ctx.npc_motion_ex(11002168, 331, true, 10)?;
        ctx.npc_move(11002171, 27, 28, 380, 0, 7, 331, 1, 0)?;
        ctx.wait(495)?;
        ctx.npc_motion_ex(11002168, 341, false, 10)?;
        // 2017: the DEM attack is a white flash (394.5-396.5 s)
        ctx.fade(1, 1)?;
        ctx.wait(165)?;
        ctx.wait(660)?;
        ctx.fade(0, 1)?;
        ctx.npc_motion_ex(11002171, 363, true, 10)?;
        ctx.play_sound(2143, false, 100, 50)?;
        ctx.wait(660)?;
        ctx.wait(660)?;
        ctx.npc_motion_ex(11002168, 111, true, 10)?;
        ctx.wait(990)?;
        ctx.say_npc_t(0, 0, "!!$R;", DOMINION_GIRL)?;
        ctx.say_npc_t(
            0,
            0,
            "R-run...!$R;You at least... must live...!$R;",
            DOMINION_WARRIOR,
        )?;
        ctx.say_npc_t(0, 0, "......$R;", DOMINION_WARRIOR)?;
        ctx.say_npc_t(
            0,
            0,
            "(The Dominion warrior was struck$R;down by your allies' attack...)$R;",
            "",
        )?;
        ctx.wait(1980)?;
        ctx.say_npc_t(
            0,
            0,
            "...Reinforcement. Good timing.$R;New model, erase that girl.$R;",
            DEM_KN82,
        )?;
        // no choice: the new model strikes its ally on its own, hidden by a white fade
        ctx.fade(1, 1)?;
        ctx.wait(990)?;
        ctx.npc_move_actor(11002168, -9850, 9950, 270, 0)?;
        ctx.npc_motion_ex(11002169, 363, true, 10)?;
        ctx.npc_move_actor(11002169, -9750, 9850, 225, 0)?;
        ctx.npc_move_actor(11002170, -9850, 10050, 315, 0)?;
        ctx.play_sound(2169, false, 100, 50)?;
        ctx.wait(990)?;
        ctx.wait(990)?;
        // 2017: the screen stays white through the narration and both "irregular" pages; the warp clears it
        ctx.say_npc_t(
            0,
            0,
            "(Before you knew it, you had$R;attacked the \"ally\"$R;in front of you...)$R;",
            "",
        )?;
        ctx.say_npc_t(
            0,
            0,
            "...New unit malfunction confirmed.$R;Judged an \"irregular.\"$R;Changing target and priority.$R;",
            DEM_NG62,
        )?;
        ctx.npc_move(11002172, 26, 0, 380, 0, 7, 122, 10, 0)?;
        ctx.say_npc_t(
            0,
            0,
            "...Eliminate the \"irregular\"$R;with top priority!$R;",
            "",
        )?;
        set_stage(ctx, C_ESCAPE1)?;
        navi_next(ctx, 4)?;
        let old = next_instance(ctx, CANYON_ESCAPE, Some(CANYON_SPAWNS), 30, 34)?;
        delete_old_instance(ctx, old)
    })
}

/// Allied DEM (11002214), Step Canyon (map 50082000): turns the PC away.
pub const STEP_CANYON_ALLIES: EventDef = event_def(
    11002214,
    "Script.M50082000.S11002214",
    EventKind::Npc,
    step_canyon_allies,
);

fn step_canyon_allies(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(
            0,
            0,
            "There are allies here.$R;This is not your place.$R;",
            "",
        )
    })
}

/// Gun Hand.
const GUN_HAND: u32 = 81700000;
/// Ranged Chip BOX.
const RANGED_CHIP_BOX: u32 = 20050537;
/// Axe Hand.
const AXE_HAND: u32 = 81400000;
/// Magic Chip BOX.
const MAGIC_CHIP_BOX: u32 = 20050538;

const DONT_DIE: &str = "Don't you die.$R;";
/// DEM-NS4410's gear pages after the Gun Hand (2017 #18-20), repeated once on a talk again.
const GEAR_PAGES: &str = "There's not enough equipment here,$R;so only \"DEMIC\" and$R;\"Parts Customize\"...$R;$PDo your utmost$R;to survive.$R;$PReport when you're ready.$R;";

/// DEM-NS4410 (11002165), Step Canyon (map 50082000): points the PC to its comrades; after the ambush it hides the
/// PC, hands the Gun Hand and the Axe Hand with their chip boxes and sends it back out.
pub const DEM_NS4410_CANYON: EventDef = event_def(
    11002165,
    "Script.M50082000.S11002165",
    EventKind::Npc,
    dem_ns4410_canyon,
);

fn dem_ns4410_canyon(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let at = stage(ctx)?;
        // security: the gifts and the next canyon only on the PC's own instance
        if !(C_GUN_TALK..=C_AXE).contains(&at) || !on_own_instance(ctx)? {
            return ctx.say_t(
                0,
                "Go on ahead and you should meet$R;our comrades.$R;$R;I hear they've cornered the enemy...$R;go back them up, just in case.$R;",
                DEM_NS4410,
            );
        }
        match at {
            C_GUN_TALK => {
                ctx.say_t(
                    0,
                    "Here we can buy$R;a little time.$R;What on earth did you do?$R;$P...What?$R;I... see...$R;$PI won't ask why.$R;First, think about$R;surviving this.$R;",
                    DEM_NS4410,
                )?;
                // gift: the Gun Hand and its chip box, once; the stage is set in the same step
                ctx.give_item(GUN_HAND, 1, 0, 0)?;
                // gift: same step as the Gun Hand
                ctx.give_item(RANGED_CHIP_BOX, 1, 0, 0)?;
                set_stage(ctx, C_GUN)?;
                navi_next(ctx, 6)?;
                got(ctx, "(Got \"Gun Hand\" and$R;\"Ranged Chip BOX\"!)$R;")?;
                ctx.say_t(
                    0,
                    &format!("That's gear for efficient$R;ranged attacks.$R;Give it a try.$R;$P{GEAR_PAGES}"),
                    DEM_NS4410,
                )
            }
            // 2017 (444.5 s, 486.3 s): the first talk again repeats the gear pages #18-20
            C_GUN | C_AXE if remind_once(ctx, if at == C_GUN { REMIND_GUN } else { REMIND_AXE })? => {
                ctx.say_t(0, GEAR_PAGES, DEM_NS4410)
            }
            C_GUN => {
                ctx.say_t(
                    0,
                    &format!("Ready?$R;I'll secure an escape route.$R;$P{DONT_DIE}"),
                    DEM_NS4410,
                )?;
                set_stage(ctx, C_ESCAPE2)?;
                navi_next(ctx, 7)?;
                let old = next_instance(ctx, CANYON_ESCAPE, Some(CANYON_SPAWNS), 30, 34)?;
                delete_old_instance(ctx, old)
            }
            C_AXE_TALK => {
                ctx.say_t(
                    0,
                    "They haven't sensed I'm here yet,$R;but you should get away$R;as soon as you can.$R;$PI don't know this world well enough$R;to tell you where to go...$R;but there's a way out to the north.$R;$PBeyond that, you'll have to$R;carve your own path.$R;$PFrom here on I can do$R;nothing for you.$R;A parting gift, at least:$R;take this.$R;",
                    DEM_NS4410,
                )?;
                // gift: the Axe Hand and its chip box, once; the stage is set in the same step
                ctx.give_item(AXE_HAND, 1, 0, 0)?;
                // gift: same step as the Axe Hand
                ctx.give_item(MAGIC_CHIP_BOX, 1, 0, 0)?;
                set_stage(ctx, C_AXE)?;
                navi_next(ctx, 9)?;
                got(ctx, "(Got \"Axe Hand\" and$R;\"Magic Chip BOX\"!)$R;")?;
                ctx.say_t(
                    0,
                    "Melee, ranged and magic each have$R;their traits; none is best.$R;Find the one that suits you.$R;$PDEMIC and parts customizing really$R;need a properly equipped place.$R;$PWhen you'll next get maintenance$R;is down to luck.$R;$PReport when you're ready.$R;",
                    DEM_NS4410,
                )
            }
            _ => {
                ctx.say_t(
                    0,
                    &format!("If you reach the exit at the far end$R;that leads to another area, you can$R;throw their main force$R;into confusion.$R;$P{DONT_DIE}"),
                    DEM_NS4410,
                )?;
                set_stage(ctx, C_EXIT)?;
                let old = next_instance(ctx, CANYON_ESCAPE, Some(CANYON_SPAWNS), 30, 34)?;
                delete_old_instance(ctx, old)
            }
        }
    })
}

/// Cell beside DEM-NS4410 (53,44) in Step Canyon (50082000), where the radio calls bring the PC back.
const CANYON_HIDEOUT: (u8, u8) = (52, 45);

/// DEM-NS4410 (11002166), Step Canyon (map 50083000): on the first two escapes its radio call brings the PC back to
/// DEM-NS4410 in the hideout.
pub const DEM_NS4410_RADIO: EventDef = event_def(
    11002166,
    "Script.M50083000.S11002166",
    EventKind::Npc,
    dem_ns4410_radio,
);

/// Step Canyon recall area (18001049), map 50083000: the client fires it while the PC walks toward the far end of the
/// canyon (it has no NPC placement). On an escape stage DEM-NS4410's radio calls the PC back, as a 2014 guide describes
/// (docs/trace/race-start-2026-12/dem-tutorial-2017.md, round 3); otherwise nothing happens.
pub const STEP_CANYON_RECALL: EventDef = event_def(
    18001049,
    "Script.M50083000.S18001049",
    EventKind::Npc,
    dem_ns4410_radio,
);

fn dem_ns4410_radio(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let at = stage(ctx)?;
        // security: the radio opens a new canyon only on an escape stage and from the PC's own instance
        if (at != C_ESCAPE1 && at != C_ESCAPE2) || !on_own_instance(ctx)? {
            return Ok(());
        }
        let call = if at == C_ESCAPE1 {
            "Kssh...$R;(...What happened?$R; A malfunction?)...$R;Kssh... kssh...$R;(Come back here$R; for now!)$R;"
        } else {
            "Kssh...$R;(...Still alive?$R; We're ready here)...$R;Kssh... kssh...$R;(Come back here$R; for now!)$R;"
        };
        ctx.say_npc_t(0, 0, call, "")?;
        set_stage(ctx, at + 1)?;
        navi_next(ctx, if at == C_ESCAPE1 { 5 } else { 8 })?;
        let old = next_instance(ctx, 50082000, None, CANYON_HIDEOUT.0, CANYON_HIDEOUT.1)?;
        delete_old_instance(ctx, old)
    })
}

/// Canyon exit (10001790), Step Canyon (map 50083000): after the last escape it deletes the beginner instance and
/// warps to Hell Desert; on the first two escapes it stays shut.
pub const STEP_CANYON_EXIT: EventDef = event_def(
    10001790,
    "Script.M50083000.S10001790",
    EventKind::Npc,
    step_canyon_exit,
);

fn step_canyon_exit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let at = stage(ctx)?;
        // the first two escapes end at DEM-NS4410's radio, not here
        if at == C_ESCAPE1 || at == C_ESCAPE2 {
            return Ok(());
        }
        let old = ctx.pc_mut(|pc| pc.c_int["Beginner_Map"])?;
        delete_old_instance(ctx, old)?;
        // security: the deleted id is cleared, so a later reuse of that id is never taken for this PC's instance
        ctx.pc_mut(|pc| pc.c_int["Beginner_Map"] = 0)?;
        navi_next(ctx, 10)?;
        ctx.warp(50084000, 41, 252)
    })
}

// ---- DEM beginner quest: Hell Desert (50084000) and DEM Customize Room (50085000) -----------------------------------

const HELL_DESERT: u32 = 50084000;
const WOMAN: &str = "Mysterious Woman";

/// Dimensional rift (11002201), Hell Desert (map 50084000): leaping in opens the DEM Customize Room instance.
pub const DIMENSIONAL_RIFT: EventDef = event_def(
    11002201,
    "Script.M50084000.S11002201",
    EventKind::Npc,
    dimensional_rift,
);

fn dimensional_rift(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // security: the rift works only in Hell Desert, so no other map leads into the customization room
        if ctx.pc_mut(|pc| pc.map_id)? != HELL_DESERT {
            return Ok(());
        }
        ctx.say_npc_t(0, 0, "Leap into the dimensional rift?$R;", "")?;
        if ctx
            .select("Leap in?", "", &["Don't leap in", "Leap in"])
            .await?
            == 2
        {
            ctx.play_sound(3161, false, 100, 50)?;
            // 2017: a white fade as the PC leaps in (559-561 s); the warp clears it
            ctx.fade(1, 1)?;
            ctx.wait(990)?;
            ctx.wait(990)?;
            navi_next(ctx, 12)?;
            // the previous instance is already gone: the canyon exit deletes it
            next_instance(ctx, 50085000, None, 5, 5)?;
        }
        Ok(())
    })
}

/// Mysterious Woman (11002173), Hell Desert (map 50084000): tells the PC about the dimensional rift.
pub const MYSTERIOUS_WOMAN: EventDef = event_def(
    11002173,
    "Script.M50084000.S11002173",
    EventKind::Npc,
    mysterious_woman,
);

const WOMAN_GAZE: &str = "The woman's sharp gaze is fixed$R;on a vast vortex of power...$R;";

fn mysterious_woman(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // intentional: nothing sets this flag, so the first branch always runs
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(DEMNewbie::TalkedToMysteriousWoman))? {
            ctx.say_t(111, "……。$R;", WOMAN)?;
            return ctx.say_npc_t(0, 65535, WOMAN_GAZE, " ");
        }
        ctx.npc_move_actor(11002173, -10050, -10550, 315, 0)?;
        ctx.say_t(
            131,
            "...Hmm, a rare one indeed.$R;$PA DEM, yet hunted by DEM.$R;$PI hear such \"exceptions\" have$R;grown common lately.$R;$R;...Not that it matters to me.$R;",
            WOMAN,
        )?;
        if ctx
            .select(
                "",
                "",
                &["Ask who she is", "Ask about the Dominion girl"],
            )
            .await?
            == 2
        {
            ctx.say_t(
                131,
                "The Dominion girl?$R;$P...Ah, I did see a girl$R;with a broken heart earlier...$R;$PI saw Dominion, her people$R;no doubt, taking her$R;under protection.$R;",
                WOMAN,
            )?;
            ctx.say_t(
                131,
                "Still, to think a dimensional rift$R;formed in a place like this...$R;$PThat pillar of light is the rift.$R;A warp in the world that$R;appears now and then.$R;$PIt leads somewhere,$R;but where, no one knows.$R;$PEither way, you are lucky.$R;$PIf you want to live as a DEM, stay$R;here and die as a traitor$R;within the ranks.$R;$PNo, not \"die.\"$R;A doll is merely destroyed.$R;$P...But if you want to walk this$R;\"path of your own,\" leaping into$R;the rift is one way.$R;$R;...Where it leads, who knows.$R;$PThe choice is yours.$R;$R;Do as you please.$R;",
                WOMAN,
            )?;
            ctx.npc_move_actor(11002173, -10050, -10550, 135, 0)?;
            ctx.say_npc_t(0, 65535, WOMAN_GAZE, " ")?;
            navi_next(ctx, 11)?;
        }
        Ok(())
    })
}

/// Dr. Quark (11002174), DEM Customize Room (map 50085000): gives the DEManual and the beginner support items, names
/// the PC, adds 30 EP and sends the PC to the DEM Customize Room (50072000).
pub const DR_QUARK: EventDef = event_def(
    11002174,
    "Script.M50085000.S11002174",
    EventKind::Npc,
    dr_quark,
);

/// Where the PC lands after Quark: the DEM Customize Room, at the Lab Guide's entry cell.
const DEM_CUSTOMIZE_ROOM: (u32, u8, u8) = (50072000, 13, 11);
/// DEManual.
const DEMANUAL: u32 = 10063701;
/// Tiny's Secret Storage Technique (LV30 and below).
const TINY_STORAGE: u32 = 16001107;
/// Quark's gifts: the DEManual, Item Drop Booster (Beginner), EXP Booster 50 (LV30 and below), Job EXP Booster 50
/// (LV30 and below) and Tiny's Secret Storage Technique (LV30 and below).
const QUARK_GIFTS: [u32; 5] = [DEMANUAL, 16000203, 16000105, 16001008, TINY_STORAGE];

fn dr_quark(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "Um, this goes like this, so...$R;Um, this repair method$R;should be right, but...$R;$P......$R;",
            "???",
        )?;
        // security: the gifts and the EP are handed out only on the PC's own customization room instance, which the
        // run deletes at its end
        if !on_own_instance(ctx)? {
            return Ok(());
        }
        // security: the gifts come once, after the canyon; the stage is moved on in the same step, and the EP is marked
        // due here and paid on the last page (2017 logs it at the end), so a talk cut short still pays it later
        let first = ctx.pc_mut(|pc| {
            let first = pc.c_int[DEM_STAGE] == C_EXIT;
            if first {
                pc.c_int[DEM_STAGE] = DONE;
                pc.c_int[QUARK_EP] = EP_DUE;
            }
            first
        })?;
        if first {
            for id in QUARK_GIFTS {
                // gift: Quark's five items, once; `first` is true only at the canyon exit stage
                ctx.give_item(id, 1, 0, 0)?;
            }
        }
        ctx.show_effect_on(11002174, 4501)?;
        ctx.wait(495)?;
        ctx.say_t(131, "Whoa!?$R;", "???")?;
        ctx.npc_move_actor(11002174, 350, 650, 45, 0)?;
        ctx.say_t(
            131,
            "Y-you're awake!?$R;$R;You startled me,$R;calling out so suddenly...$R;$PHuh? Where is this, you ask?$R;$PThis is the \"Elekiter Laboratory.\"$R;$R;A lab studying the \"Machine$R;Civilization\" that once flourished$R;on Acronia. ...Does that help?$R;$PWell, this room was built$R;recently for another purpose.$R;$PSimply put, this is the \"Elekiter$R;Laboratory\" in \"Acropolis$R;Downtown\" in the \"Emil World.\"$R;$PThe lab has another official name,$R;but everyone calls it that,$R;so you can too.$R;$P\"Acropolis\" is the biggest$R;city in this world.$R;",
            "???",
        )?;
        ctx.say_t(
            131,
            "Under this city there are ruins from$R;the machine age. Probably from$R;the Resource War, I think...$R;$PWe dive into those ruins and dig up$R;and study old technology$R;and relics.$R;$PAnd while surveying the ruins as$R;usual, I happened to find you$R;in sleep mode.$R;$PToo new for a dig find, which$R;intrigued me. So I brought you$R;back and repaired you.$R;$PI took the liberty of examining$R;you; you're built strangely$R;for a DEM.$R;",
            "???",
        )?;
        ctx.say_t(
            131,
            "First, your metabolism is really$R;close to ours.$R;$R;Your body is a machine, but you can$R;eat and drink and turn it to energy.$R;$PBut that alone can't sustain you;$R;you need air as well.$R;$PIn short, like humans, you need$R;food and air to live.$R;$PBut your body is still a machine,$R;so you can't \"Possess\"$R;or use \"Marionettes.\"$R;$PDo you know possession or$R;marionettes? ...Well, you won't$R;use them, so I'll skip it.$R;$P...Huh, me?$R;$R;Oh dear, I forgot$R;to introduce myself.$R;",
            "???",
        )?;
        ctx.say_t(
            131,
            "I'm Quark.$R;$PChief researcher and head of$R;this Elekiter Laboratory.$R;$PWhy I helped you...$R;I was simply curious, I suppose.$R;$PNot many know it, but you DEMs$R;are supposedly hostile to us.$R;$PSo DEMs are frightening to us,$R;yet somehow you didn't feel$R;that way at all.$R;$PThat's about all the reason there is.$R;Call it a researcher's hunch?$R;$PThat you're probably$R;not a bad kid...$R;",
            QUARK,
        )?;
        ctx.say_t(
            131,
            "Anyway, you'll be living in this$R;world now, so you'll need to$R;see and learn a lot.$R;$PI'm always here, so come whenever$R;you want maintenance$R;or customizing.$R;$POr questions about yourself...$R;that is, about DEM as a race.$R;$PIf you get stuck out there,$R;use the \"DEManual.\"$R;$PUse it and a curious girl$R;will explain all sorts of things.$R;",
            QUARK,
        )?;
        if first {
            got(ctx, "(Got the \"DEManual\"!)$R;")?;
        }
        let name = ctx.pc_mut(|pc| pc.name.clone())?;
        ctx.say_t(
            131,
            &format!("...Oh, right.$R;What's your name?$R;$P...A model number!?$R;How dreary...$R;$PYou need a real name.$R;$R;I'll think of one for you!$R;$PLet's see... got it!$R;\"{name}.\"$R;...How about that?$R;$PThat'll do, yes.$R;Nice to meet you,$R;{name}.$R;"),
            QUARK,
        )?;
        ctx.say_t(
            131,
            "By the way, you seem to carry$R;lots of chips. Aren't they$R;in the way?$R;$PSpare chips that don't fit$R;your DEMIC, I can$R;keep for you.$R;$PTalk to me when you want$R;to use the chip storage.$R;$PNow then, to celebrate your$R;lovely new name, a present$R;from me♪$R;$PIt'll surely help, so use it freely!$R;...This room has no space$R;left anyway.$R;",
            QUARK,
        )?;
        if first {
            got(ctx, "(Got \"Tiny's Secret Storage$R;Technique\"!)$R;")?;
        }
        ctx.say_t(
            131,
            "\"EXP Booster 50,\" \"Job EXP$R;Booster 50\" and \"Tiny's Secret$R;Storage Technique\" can be bought$R;in the ECO SHOP under \"Free$R;support items for LV30 and below.\"$R;$PBut... the \"Item Drop Booster\"$R;alone can't be bought,$R;so be careful.$R;",
            QUARK,
        )?;
        ctx.say_t(
            131,
            "Now, about what's next.$R;I think you should first$R;get used to the town.$R;$PLately another DEM besides you came$R;to this world... Know her?$R;She's a bit of an exception,$R;I think...?$R;$PWell, you're both stray DEMs and$R;both seem able to get along with$R;us humans; go and meet her$R;if you like.$R;$PAlso, that girl... her name is$R;Lavietta. Ask her, then go greet$R;\"the refined lady of Downtown.\"$R;$PSay Quark sent you and it$R;shouldn't go too badly.$R;",
            QUARK,
        )?;
        ctx.say_t(
            131,
            "The place is... um, rather than$R;explain it in words, it's faster$R;to have \"Primula\"$R;show you the way.$R;",
            QUARK,
        )?;
        // 2013: an untitled menu; only "Got it" was seen, so both go on
        ctx.select("", "", &["Primula?", "Got it"]).await?;
        ctx.say_t(131, "Well then,$R;start$R;\"DEM Tutorial 2.\"$R;", QUARK)?;
        // only once DEM tutorial 1 is done (the stage moved on with the gifts above)
        if stage(ctx)? == DONE {
            crate::dem_tutorial_2::start(ctx)?;
        }
        ctx.say_t(
            131,
            "If you end the navigation$R;by mistake, press the \"navi\"$R;button in the menu at the right$R;edge of the screen and you can$R;resume anytime.$R;",
            QUARK,
        )?;
        ctx.select("", "", &["How do I get back here?"]).await?;
        ctx.say_t(
            131,
            "Right outside there's an Elekiter$R;called the \"Lab Guide\";$R;talk to it and you can$R;come back here.$R;",
            QUARK,
        )?;
        ctx.select("", "", &["Got it"]).await?;
        ctx.say_t(
            131,
            "Well, just try going$R;outside for now.$R;Getting lost is good experience too!$R;Now, off you go!$R;",
            QUARK,
        )?;
        // security: paid once, only while marked due
        ctx.pc_mut(|pc| {
            if pc.c_int[QUARK_EP] == EP_DUE {
                pc.c_int[QUARK_EP] = EP_PAID;
                pc.ep = pc.ep.saturating_add(30);
            }
        })?;
        navi_next(ctx, 13)?;
        let old = ctx.pc_mut(|pc| pc.c_int["Beginner_Map"])?;
        ctx.warp(DEM_CUSTOMIZE_ROOM.0, DEM_CUSTOMIZE_ROOM.1, DEM_CUSTOMIZE_ROOM.2)?;
        delete_old_instance(ctx, old)?;
        // security: the deleted id is cleared, so a later reuse of that id is never taken for this PC's instance
        ctx.pc_mut(|pc| pc.c_int["Beginner_Map"] = 0)
    })
}

// ---- Dual job quest: Uptown (10023000) -----------------------------------------------------------------------------

const FRAISE_UPTOWN_ID: u32 = 11004412;

/// Fraise (11004412), Uptown (map 10023000): dual job skill reselection and the dual job switch quest.
pub const FRAISE_UPTOWN: EventDef = event_def(
    FRAISE_UPTOWN_ID,
    "Script.DualJobQuest.S11004412",
    EventKind::Npc,
    fraise_uptown,
);

fn fraise_uptown(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(DJQuest::UptownUnlocked))? {
            return ctx.say_npc_t(
                FRAISE_UPTOWN_ID,
                131,
                "Hello there. If you've awakened a dual job and$R;brought my supplies to the corridor, I can help$R;you here in Uptown.$R;",
                FRAISE,
            );
        }
        loop {
            let sel = ctx
                .select(
                    "How can I help you?",
                    "",
                    &[
                        "Rearrange my dual job skills",
                        "Try a different dual job",
                        "Nothing for now",
                    ],
                )
                .await?;
            match sel {
                1 => {
                    if ctx.pc_mut(|pc| pc.dual_job_id)? == 0 {
                        ctx.say_npc_t(
                            FRAISE_UPTOWN_ID,
                            131,
                            "You haven't awakened a dual job yet.$R;",
                            FRAISE,
                        )?;
                        continue;
                    }
                    ctx.open_dual_job_ui(true).await?;
                }
                2 => return start_switch(ctx).await,
                _ => return Ok(()),
            }
        }
    })
}

async fn start_switch(ctx: &mut ScriptCtx) -> ScriptResult {
    let (dual, boss_done) =
        ctx.pc_mut(|pc| (pc.dual_job_id, pc.c_mask.test_flag(DJQuest::SwitchBossDone)))?;
    if dual == 0 {
        return ctx.say_npc_t(
            FRAISE_UPTOWN_ID,
            131,
            "You need a dual job before you can change it.$R;",
            FRAISE,
        );
    }
    if boss_done {
        ctx.say_npc_t(
            FRAISE_UPTOWN_ID,
            131,
            "You've already proven yourself in the Abyss.$R;Choose your new dual job whenever you're ready.$R;",
            FRAISE,
        )?;
        if ctx
            .select("Choose a different dual job now?", "", &["Yes", "No"])
            .await?
            == 1
        {
            // security: the boss flag is read again after the menu, and the switch chain resets before the window
            // opens, so a dropped window never keeps the unlock
            let still = ctx.pc_mut(|pc| {
                if !pc.c_mask.test_flag(DJQuest::SwitchBossDone) {
                    return false;
                }
                // resets the switch chain so it can be repeated
                pc.c_mask.set_flag(DJQuest::SwitchBossDone, false);
                pc.c_mask.set_flag(DJQuest::SwitchStarted, false);
                for k in [
                    "DJ_abyss_red",
                    "DJ_abyss_blue",
                    "DJ_abyss_green",
                    "DJ_abyss_yellow",
                ] {
                    pc.c_int[k] = 0;
                }
                true
            })?;
            if still {
                ctx.open_dual_job_ui(true).await?;
            }
        }
        return Ok(());
    }
    ctx.pc_mut(|pc| pc.c_mask.set_flag(DJQuest::SwitchStarted, true))?;
    ctx.say_npc_t(
        FRAISE_UPTOWN_ID,
        131,
        "So you wish to walk a new path.$R;Travel to B41F and gather the four Abyss Orbs:$R;- Red from Abyss Investigator Dustin$R;- Blue from the Force Master Woman$R;- Yellow from the Clumsy Merchant$R;- Green from Gildarts (opened by the Box Girl)$R;$RThen speak to Romell to face Old Scratch.$R;",
        FRAISE,
    )?;
    if ctx
        .select("Travel to B41F now?", "", &["Yes", "Not yet"])
        .await?
        == 1
    {
        ctx.warp(20070050, 25, 3)?;
    }
    Ok(())
}

// ---- Dual job quest: Endless Corridor B41F (20070050) --------------------------------------------------------------

const FRAISE_CORRIDOR_ID: u32 = 11004402;
/// Yellow Stone Tablet Fragment.
const ITEM_TABLET: u32 = 10056902;
/// Power Cylinder.
const ITEM_CYLINDER: u32 = 10134400;
/// Lunar Stone.
const ITEM_LUNAR: u32 = 10135000;

/// Fraise (11004402), Endless Corridor B41F (map 20070050): starts the dual job unlock trial and takes the supplies
/// that move her to Uptown.
pub const FRAISE_CORRIDOR: EventDef = event_def(
    FRAISE_CORRIDOR_ID,
    "Script.DualJobQuest.S11004402",
    EventKind::Npc,
    fraise_corridor,
);

fn fraise_corridor(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (learned, started, boss) = ctx.pc_mut(|pc| {
            let m = &pc.c_mask;
            (
                m.test_flag(DJQuest::Learned),
                m.test_flag(DJQuest::Started),
                m.test_flag(DJQuest::BossUnlocked),
            )
        })?;
        // a learned dual job gets the supplies turn-in
        if learned {
            return post_learn(ctx).await;
        }
        // mid-trial: back to the back layer
        if started && !boss {
            ctx.say_npc_t(
                FRAISE_CORRIDOR_ID,
                131,
                "Your trial is not finished yet.$R;Return to the back layer and gather the four colored orbs.$R;",
                FRAISE,
            )?;
            if ctx
                .select("Return to the back layer?", "", &["Yes", "Not now"])
                .await?
                == 1
            {
                ctx.warp(20213000, 127, 138)?;
            }
            return Ok(());
        }
        if boss {
            return ctx.say_npc_t(
                FRAISE_CORRIDOR_ID,
                131,
                "You have proven your resolve.$R;Orthos awaits you. Speak to him to face your inner power.$R;",
                FRAISE,
            );
        }
        // the trial needs a reborn (3rd job) character with base level 110 and job level 50
        if !ctx.pc_mut(|pc| pc.rebirth() && pc.level() >= 110 && pc.job_level3() >= 50)? {
            return ctx.say_npc_t(
                FRAISE_CORRIDOR_ID,
                131,
                "So you seek the power of a second calling...$R;$RBut you are not ready.$R;You must be a reborn warrior (3rd job),$R;with Base Level 110 and Job Level 50.$R;",
                FRAISE,
            );
        }
        ctx.say_npc_t(
            FRAISE_CORRIDOR_ID,
            131,
            "Ah, a reborn soul strong enough to walk this corridor.$R;$RThe Dual Job ritual lets you take on a second job's$R;powers and skills. But the path is a trial.$R;",
            FRAISE,
        )?;
        if ctx
            .select(
                "Begin the Dual Job trial?",
                "",
                &["Yes, I'm ready", "Not yet"],
            )
            .await?
            != 1
        {
            return ctx.say_npc_t(
                FRAISE_CORRIDOR_ID,
                131,
                "Come back when your heart is set.$R;",
                FRAISE,
            );
        }
        ctx.pc_mut(|pc| pc.c_mask.set_flag(DJQuest::Started, true))?;
        ctx.say_npc_t(
            FRAISE_CORRIDOR_ID,
            131,
            "Then step into the back layer of the corridor.$R;Defeat the wandering monsters and gather$R;9 orbs of each color: red, blue, green, and yellow.$R;$RI will be waiting near the statue.$R;",
            FRAISE,
        )?;
        ctx.warp(20213000, 127, 138)
    })
}

async fn post_learn(ctx: &mut ScriptCtx) -> ScriptResult {
    let (uptown, given) = ctx.pc_mut(|pc| {
        (
            pc.c_mask.test_flag(DJQuest::UptownUnlocked),
            pc.c_mask.test_flag(DJQuest::FraiseItemsGiven),
        )
    })?;
    if uptown {
        return ctx.say_npc_t(
            FRAISE_CORRIDOR_ID,
            131,
            "My work here is done. Seek me in Uptown$R;to adjust your skills or attempt another dual job.$R;",
            FRAISE,
        );
    }
    if given {
        return finish_to_uptown(ctx);
    }
    ctx.say_npc_t(
        FRAISE_CORRIDOR_ID,
        131,
        "You have awakened your dual job. Splendid.$R;$RIf you bring me proof of your journey, I will$R;set up shop in Uptown for your convenience.$R;Bring me 3 each of:$R;- Yellow Stone Tablet Fragment$R;- Power Cylinder$R;- Lunar Stone$R;",
        FRAISE,
    )?;
    if ctx
        .select("Hand over the items?", "", &["Yes", "Not yet"])
        .await?
        != 1
    {
        return Ok(());
    }
    const MISSING: &str = "You don't have all of them yet.$R;Come back when you do.$R;";
    let enough = ctx.count_item(ITEM_TABLET)? >= 3
        && ctx.count_item(ITEM_CYLINDER)? >= 3
        && ctx.count_item(ITEM_LUNAR)? >= 3;
    if !enough {
        return ctx.say_npc_t(FRAISE_CORRIDOR_ID, 131, MISSING, FRAISE);
    }
    // security: the three takes are one step, so a short stack never takes the others alone; the flag follows it
    if !ctx.exchange(
        &[(ITEM_TABLET, 3), (ITEM_CYLINDER, 3), (ITEM_LUNAR, 3)],
        &[],
    )? {
        return ctx.say_npc_t(FRAISE_CORRIDOR_ID, 131, MISSING, FRAISE);
    }
    ctx.pc_mut(|pc| pc.c_mask.set_flag(DJQuest::FraiseItemsGiven, true))?;
    finish_to_uptown(ctx)
}

fn finish_to_uptown(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(DJQuest::UptownUnlocked, true))?;
    ctx.say_npc_t(
        FRAISE_CORRIDOR_ID,
        131,
        "Thank you. From now on you'll find me in Uptown.$R;There you can freely reselect your dual job skills,$R;or set out to try a different dual job entirely.$R;",
        FRAISE,
    )
}

/// The quest texts of the Junior Warriors.
const WARRIOR_TEXTS: QuestTexts = QuestTexts {
    least_quest_point: 1,
    got_normal_quest: "These are 'Party' style extermination requests.$R;Party members on the same request share kill counts.$R;$PThe target monsters live on the middle floors (B42F-B71F).$R;",
    got_transport_quest: "Bring me the lithograph fragments and I'll reward you.$R;",
    transport: "Let me see what you've gathered.$R;",
    already_has_quest: "You're already carrying out a request.$R;",
    quest_completed: "Well done. You have my respect.$R;",
    quest_canceled: "Come back when you're ready.$R;",
    quest_failed: "A shame. Try again next time.$R;",
    not_enough_quest_point: "I've nothing for you right now.$R;Come back later.$R;",
    ..QuestTexts::DEFAULT
};

/// Junior Warrior (11003466), Endless Corridor B41F (map 20070050): middle layer quest counter and exploration
/// missions.
pub const JUNIOR_WARRIOR: EventDef = EventDef {
    texts: WARRIOR_TEXTS,
    ..event_def(
        11003466,
        "Script.M20070050.S11003466",
        EventKind::Npc,
        junior_warrior,
    )
};

/// Junior Warrior (11003467), Endless Corridor B41F (map 20070050): the same counter as 11003466.
pub const JUNIOR_WARRIOR_2: EventDef = EventDef {
    texts: WARRIOR_TEXTS,
    ..event_def(
        11003467,
        "Script.M20070050.S11003467",
        EventKind::Npc,
        junior_warrior,
    )
};

fn junior_warrior(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx
            .select(
                "What do you need?",
                "",
                &[
                    "Extermination / Gathering requests",
                    "Exploration missions",
                    "Nothing",
                ],
            )
            .await?
        {
            1 => ctx.handle_quest(7283).await,
            // the middle layer missions are keyed on giver 11003468
            2 => ctx.send_mission_list(11003468),
            _ => Ok(()),
        }
    })
}

pub static EVENTS: &[EventDef] = &[
    TEETA_RUINS,
    LUNA_COSPLAYER,
    TEETA_DEM_DREAM,
    DEM_NS4410_CORE,
    DEM_NS4410_TRAINING,
    STEP_CANYON_AMBUSH,
    STEP_CANYON_ALLIES,
    DEM_NS4410_CANYON,
    DEM_NS4410_RADIO,
    STEP_CANYON_RECALL,
    STEP_CANYON_EXIT,
    DIMENSIONAL_RIFT,
    MYSTERIOUS_WOMAN,
    DR_QUARK,
    FRAISE_UPTOWN,
    FRAISE_CORRIDOR,
    JUNIOR_WARRIOR,
    JUNIOR_WARRIOR_2,
];
