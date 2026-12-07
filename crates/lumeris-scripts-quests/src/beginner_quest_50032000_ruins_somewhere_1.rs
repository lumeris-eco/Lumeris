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
const MYSTERIOUS_GIRL: &str = "Mysterious Girl";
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
            let x = ctx.random(199, 203)? as u8;
            let y = ctx.random(64, 67)? as u8;
            ctx.warp(10018102, x, y)
        }
        2 => {
            finish_prologue(ctx)?;
            let x = ctx.random(245, 249)? as u8;
            let y = ctx.random(126, 130)? as u8;
            ctx.warp(10023100, x, y)
        }
        _ => Ok(()),
    }
}

/// Marks the prologue as done and adds 5 quest points.
fn finish_prologue(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| {
        pc.c_int["NewQuestHack"] = 1;
        pc.set_quest_remaining(pc.quest_remaining().wrapping_add(5));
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
    ctx.warp(home.0, home.1, home.2)?;
    ctx.pc_mut(|pc| pc.set_quest_remaining(pc.quest_remaining().wrapping_add(5)))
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

/// Teeta (11002162), Emil Tribe's Dream (map 30203003): wakes a new DEM and warps it to map 20081002.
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
            &format!("{name}…?$R;Is this our first meeting?;Hello!$R;"),
            TEETA,
        )?;
        ctx.say_t(
            132,
            "Hello, I am Teeta.$R;Archangel of the Third Clan of Titania.$R;$RIt's an honor to meet you.$R;$PAs the one in your dream... I must tell you$R;you've already awakened!$R;$PDon't worry too much...$R;$PFor the world still has...$R;friends for you......$R;",
            TEETA,
        )?;
        ctx.wait(990)?;
        ctx.warp(20081002, 13, 20)
    })
}

// ---- DEM beginner quest: Acropolis City Core (50080000) and Training Room (50081000) --------------------------------

/// DEM-NS4410 (11002163), Dominion World - Acropolis City Core (map 50080000): DEM introduction, one EP and the
/// cost limit lesson, then the Training Room instance.
pub const DEM_NS4410_CORE: EventDef = event_def(
    11002163,
    "Script.M50080000.S11002163",
    EventKind::Npc,
    dem_ns4410_core,
);

fn dem_ns4410_core(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(DEMNewbie::GotEp))? {
            loop {
                ctx.say_t(
                    131,
                    "Are you awake?$R;MS-67$R;$PTo help you better understand yourself$R;you need education.$R;$PYour education has been entrusted$R;to a comrade of model \"DEM-NS4410.\"$R;$RFirst, an introduction to our race.$R;Listen carefully.$R;",
                    DEM_NS4410,
                )?;
                ctx.say_t(
                    131,
                    "The inhabitants of this place$R;are humanoid weapons known as \"DEM.\"$R;$POur will is unified by the \"Leader,\"$R;ordering us to attack this place.$R;$PThe Dominion and other living races$R;are all enemies to us.$R;$PBesides them,$R;there are the Emir race and the Titania race,$R;races that recognize the Dominion.$R;$RDo you understand so far?$R;",
                    DEM_NS4410,
                )?;
                if ctx
                    .select("What now?", "", &["Hear it again", "Continue"])
                    .await?
                    == 2
                {
                    break;
                }
            }
            // security: the flag is read again after the menu, so the EP is granted once
            ctx.pc_mut(|pc| {
                if !pc.c_mask.test_flag(DEMNewbie::GotEp) {
                    pc.ep = pc.ep.wrapping_add(1);
                    pc.c_mask.set_flag(DEMNewbie::GotEp, true);
                }
            })?;
        }
        if ctx.pc_mut(|pc| pc.cl < 10 && pc.dominion_cl < 10)? {
            ctx.say_t(
                131,
                "Good.$R;$PThen take some simple training right away$R;and head to the battlefield.$R;$RThat is the reason you were made,$R;the reason to live.$R;$P...Before that,$R;let me explain growth status.$R;$PThe window now open$R;is the \"Cost Limit Window.\"$R;$PWe are not living beings.$R;$RTherefore, even as we grow, there are limits.$R;We use something called \"EP\"$R;$Pto make ourselves grow.$R;Spending \"EP\"$R;$Pwill raise your abilities.$R;$RWhen the \"Cost Limit\" reaches a certain point$R;$Ryou will level up.$R;$PThere's also the \"DEMIC\" slot$R;but I'll explain that later.$R;$PThe \"EP\" you've spent$R;will raise your \"Growth Limit.\"$R;$PPress the \"Spend EP\" button,$R;input the amount of EP you wish to spend.$R;$RConfirm, then press OK$R;and your abilities will rise.$R;",
                DEM_NS4410,
            )?;
            return ctx.dem_cl().await;
        }
        ctx.say_t(
            131,
            "Looks like the cost limit$R;has risen.$R;$PNow let's prepare the next lesson.$R;$RLet's move on to the next place.$R;",
            DEM_NS4410,
        )?;
        let old = next_instance(ctx, 50081000, Some("DB/Spawns/50081000.xml"), 10, 14)?;
        delete_old_instance(ctx, old)
    })
}

/// DEM-NS4410 (11002164), Training Room (map 50081000): form change, hand parts, DEMIC and target practice lessons,
/// then the Step Canyon instance.
pub const DEM_NS4410_TRAINING: EventDef = event_def(
    11002164,
    "Script.M50081000.S11002164",
    EventKind::Npc,
    dem_ns4410_training,
);

fn dem_ns4410_training(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (intro, parts, demic, target) = ctx.pc_mut(|pc| {
            let m = &pc.c_mask;
            (
                m.test_flag(DEMNewbie::HeardFormChangeIntro),
                m.test_flag(DEMNewbie::GotModParts),
                m.test_flag(DEMNewbie::DemicModDone),
                m.test_flag(DEMNewbie::AskedToHitTarget),
            )
        })?;
        if !intro {
            ctx.say_t(
                131,
                "Now then...$R;Move around a bit and$R;test your performance.$R;$PTo fight for our DEM race,$R;you must change your \"Form.\"$R;$PIn \"Human Form,\"$R;we can equip weapons and clothing,$R;but our true power is suppressed.$R;$PIn \"Battle Form,\" however,$R;we can unleash our full might.$R;$PTo change \"Form,\"$R;right-click yourself$R;and select \"Change Form.\"$R;$PThat will turn you into$R;\"Battle Form.\"$R;",
                DEM_NS4410,
            )?;
            return ctx.pc_mut(|pc| pc.c_mask.set_flag(DEMNewbie::HeardFormChangeIntro, true));
        }
        if !parts {
            if ctx.pc_mut(|pc| pc.form)? != DemForm::Machina {
                return ctx.say_t(
                    131,
                    "That's not Battle Form.$R;$PTo change \"Form,\"$R;right-click yourself$R;and select \"Change Form.\"$R;",
                    DEM_NS4410,
                );
            }
            ctx.say_t(
                131,
                "Hmm.. no need to change form if there's no problem.$R;Now let me explain weapon switching.$R;$PAh! Some armaments haven't arrived yet......$R;$RWhich do you prefer,$R;close-combat type$R;or long-range attack type?$R;",
                DEM_NS4410,
            )?;
            let choice = ctx
                .select(
                    "Which type do you prefer?",
                    "",
                    &["Close-combat type", "Long-range attack type"],
                )
                .await?;
            // security: the flag is read again after the menu and set with the parts, before the parts window wait
            if ctx.pc_mut(|pc| pc.c_mask.test_flag(DEMNewbie::GotModParts))? {
                return Ok(());
            }
            ctx.say_t(164, "Is that so?$R;Then take this.$R;", DEM_NS4410)?;
            // gift: the starter parts, once; GotModParts is set in the same step
            ctx.give_item(85302500, 1, 0, 0)?;
            if choice == 1 {
                // gift: same step as above
                ctx.give_item(81600300, 1, 0, 0)?;
                ctx.pc_mut(|pc| pc.c_mask.set_flag(DEMNewbie::GotModParts, true))?;
                ctx.say_npc_t(
                    0,
                    65535,
                    "Spear Hand$R;■SK-[Rookie Bullet]$R;obtained.$R;",
                    " ",
                )?;
            } else {
                // gift: same step as above
                ctx.give_item(81700000, 1, 0, 0)?;
                ctx.pc_mut(|pc| pc.c_mask.set_flag(DEMNewbie::GotModParts, true))?;
                ctx.say_npc_t(
                    0,
                    65535,
                    "Gun Hand$R;■SK-[Rookie Bullet]$R;obtained.$R;",
                    " ",
                )?;
            }
            ctx.say_t(
                131,
                "What I just gave you$R;is called a \"Hand Part,\"$R;Machina Form equipment.$R;$PAnd the window now open$R;is called the \"Equipment Window.\"$R;$PIn Machina Form,$R;head, body, arms, legs, back$R;can each be fitted with different parts.$R;$PNow then, equip the part right away.$R;$RArm part installed.$R;$PDouble-click the part you want to swap to equip it.$R;",
                DEM_NS4410,
            )?;
            return ctx.dem_parts().await;
        }
        if ctx.pc_mut(|pc| pc.inventory.parts()[EquipSlot::RightHand as usize].is_none())? {
            ctx.say_t(
                131,
                "What I just gave you$R;is called a \"Hand Part,\"$R;Machina Form equipment.$R;$PAnd the window now open$R;is called the \"Equipment Window.\"$R;$PIn Machina Form,$R;head, body, arms, legs, back$R;can each be fitted with different parts.$R;$PNow then, equip the part right away.$R;$RDouble-click the part you want to swap to equip it.$R;",
                DEM_NS4410,
            )?;
            return ctx.dem_parts().await;
        }
        if !demic {
            ctx.say_t(
                131,
                "Looks like the part was equipped successfully.$R;$PWith part swaps,$R;if installed incorrectly$R;they cannot be used.$R;$PNow then, on to the next lesson.$R;$PThe window now open$R;is called \"DEMIC.\"$R;$PWhat I just gave you is a capacity-boosting chip,$R;but it won't make you stronger on its own.$R;$PTo actually improve performance,$R;you must use \"Chips.\"$R;$PIn \"DEMIC\" you can install enhancement chips$R;to raise your performance.$R;",
                DEM_NS4410,
            )?;
            ctx.say_t(
                131,
                "As for chips,$R;there are \"Status Chips\" that boost basic stats,$R;\"Skill Chips\" for learning skills,$R;$Pand \"Limit Chips\" that combine all techniques together.$R;$PThese three kinds of \"Chips\"$R;can be installed freely$R;in the DEMIC panel,$R;$Rallowing tactics tailored to the user's preference.$R;$PIf you exceed the enhancement limit,$R;your DEMIC slots are too few.$R;If chips take up too much space,$R;$Ryou'll need smaller chips or to upgrade,$R;roughly speaking.$R;$PAlso,$R;using DEMIC chip functions costs 1 EP as a resource fee.$R;Put that way$R;it should be easier to understand.$R;$PTake the \"Enhancement Chip\" I just gave you$R;and install it in your DEMIC.$R;First, press the \"Swap\" button at the lower left.$R;$PThe chip panel will open$R;and you can swap in the chip you need.$R;$PThen place it in the position you like.$R;$RBut watch the slot count.$R;When you've decided,$R;$Ppress \"Confirm\" to complete the DEMIC enhancement.$R;",
                DEM_NS4410,
            )?;
            // security: the EP and its flag are set together, before the DEMIC window wait
            ctx.pc_mut(|pc| {
                pc.ep = pc.ep.wrapping_add(1);
                pc.c_mask.set_flag(DEMNewbie::DemicModDone, true);
            })?;
            return ctx.dem_ic().await;
        }
        if !target {
            ctx.say_t(
                131,
                "Over there is a test dummy.$R;Try attacking it.$R;$PLeft-click the target$R;you wish to attack$R;and the attack will be processed.$R;$PYour character will attack automatically.$R;Also, in the DEMIC section earlier,$R;if you installed a \"Skill Chip,\" you can use skills.$R;When you want to use a skill,$R;open the skill window and double-click,$R;$Ptest dummies are set up in the corner of the room.$R;Designate the target to use it.$R;Test targets are ready.$R;$PAttack them,$R;$Pand when you feel ready,$R;",
                DEM_NS4410,
            )?;
            return ctx.pc_mut(|pc| pc.c_mask.set_flag(DEMNewbie::AskedToHitTarget, true));
        }
        ctx.say_t(131, "Are you ready now?$R;", DEM_NS4410)?;
        if ctx
            .select(
                "Are you ready now?",
                "",
                &["Want to try a bit more", "No problem"],
            )
            .await?
            == 2
        {
            ctx.say_t(
                131,
                "Then it's time$R;for real combat on the battlefield.$R;$PFortunately, our forces are$R;currently engaging the Dominion.$R;$RGo there and join the fight against the Dominion.$R;$PCome along.$R;",
                DEM_NS4410,
            )?;
            let old = next_instance(ctx, 50082000, None, 58, 47)?;
            delete_old_instance(ctx, old)?;
        }
        Ok(())
    })
}

// ---- DEM beginner quest: Step Canyon (50082000, 50083000) -----------------------------------------------------------

const DOMINION_WARRIOR: &str = "Dominion Warrior";
const DOMINION_GIRL: &str = "Dominion Girl";

/// Dominion Warrior (11002199), Step Canyon (map 50082000): the ambush scene; striking the ally opens the next
/// Step Canyon instance.
pub const STEP_CANYON_AMBUSH: EventDef = event_def(
    11002199,
    "Script.M50082000.S11002199",
    EventKind::Npc,
    step_canyon_ambush,
);

fn step_canyon_ambush(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // security: the scene runs only on the PC's own Step Canyon instance, so another player's canyon never opens
        // the next instance
        if !on_own_instance(ctx)? {
            return Ok(());
        }
        ctx.say_npc_t(
            0,
            0,
            "I beg you!$R;Whatever happens to me!$R;Just spare this one!$R;",
            DOMINION_WARRIOR,
        )?;
        ctx.say_npc_t(
            0,
            0,
            "Dominion... target acquired... attack the Dominion warrior.$R;",
            "DEM",
        )?;
        ctx.npc_motion_ex(11002168, 331, true, 10)?;
        ctx.say_npc_t(0, 0, "...!!$R;", DOMINION_WARRIOR)?;
        ctx.npc_move(11002171, 27, 28, 380, 0, 7, 331, 1, 0)?;
        ctx.wait(495)?;
        ctx.npc_motion_ex(11002168, 341, false, 10)?;
        ctx.wait(165)?;
        ctx.wait(660)?;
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
            "Just like that, escape...!$R;You alone... must survive...!$R;",
            DOMINION_WARRIOR,
        )?;
        ctx.say_npc_t(0, 0, "Father……?$R;", DOMINION_GIRL)?;
        ctx.say_npc_t(0, 0, "……。$R;", DOMINION_WARRIOR)?;
        ctx.say_npc_t(
            0,
            0,
            "The Dominion warrior$R;was struck down by a comrade's attack....$R;",
            "",
        )?;
        ctx.wait(1980)?;
        ctx.say_npc_t(0, 0, "Just right.$R;New one, kill that woman.$R;", "DEM")?;
        let choice = ctx
            .select(
                "Strike down the foe before you who slew an ally",
                "",
                &["Attack the ally", "Strike down the foe before you"],
            )
            .await?;
        if choice != 1 {
            return Ok(());
        }
        ctx.wait(990)?;
        ctx.npc_move_actor(11002168, -9850, 9950, 270, 0)?;
        ctx.npc_motion_ex(11002169, 363, true, 10)?;
        ctx.npc_move_actor(11002169, -9750, 9850, 225, 0)?;
        ctx.npc_move_actor(11002170, -9850, 10050, 315, 0)?;
        ctx.play_sound(2169, false, 100, 50)?;
        ctx.wait(990)?;
        ctx.wait(990)?;
        ctx.say_npc_t(0, 0, "Attacked the ally before you....$R;", "")?;
        ctx.say_npc_t(
            0,
            0,
            "...ally's back-strike confirmed.$R;Changing attack target....$R;Eliminating as \"irregular.\"$R;",
            "DEM",
        )?;
        ctx.say_npc_t(0, 0, "!$R;", DOMINION_GIRL)?;
        ctx.npc_move(11002172, 26, 0, 380, 0, 7, 122, 10, 0)?;
        ctx.say_npc_t(
            0,
            0,
            "Irregular....$R;Irregular....$R;Eliminate....$R;",
            "DEM",
        )?;
        let old = next_instance(ctx, 50083000, Some("DB/Spawns/50083000.xml"), 30, 34)?;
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

/// DEM-NS4410 (11002165), Step Canyon (map 50082000): points the PC onward to its comrades.
pub const DEM_NS4410_CANYON: EventDef = event_def(
    11002165,
    "Script.M50082000.S11002165",
    EventKind::Npc,
    dem_ns4410_canyon,
);

fn dem_ns4410_canyon(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "If you press onward from here$R;you should meet our comrades.$R;$RWord is they've caught up with the enemy...$R;Go and lend them aid.$R;",
            DEM_NS4410,
        )
    })
}

/// Canyon exit (10001790), Step Canyon (map 50083000): deletes the beginner instance and warps to Hell Desert.
pub const STEP_CANYON_EXIT: EventDef = event_def(
    10001790,
    "Script.M50083000.S10001790",
    EventKind::Npc,
    step_canyon_exit,
);

fn step_canyon_exit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let old = ctx.pc_mut(|pc| pc.c_int["Beginner_Map"])?;
        delete_old_instance(ctx, old)?;
        // security: the deleted id is cleared, so a later reuse of that id is never taken for this PC's instance
        ctx.pc_mut(|pc| pc.c_int["Beginner_Map"] = 0)?;
        ctx.warp(50084000, 41, 252)
    })
}

// ---- DEM beginner quest: Hell Desert (50084000) and DEM Customize Room (50085000) -----------------------------------

const HELL_DESERT: u32 = 50084000;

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
            ctx.wait(990)?;
            ctx.wait(990)?;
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

fn mysterious_woman(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // intentional: nothing sets this flag, so the first branch always runs
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(DEMNewbie::TalkedToMysteriousWoman))? {
            ctx.say_t(111, "……。$R;", MYSTERIOUS_GIRL)?;
            return ctx.say_npc_t(
                0,
                65535,
                "The girl's piercing gaze...$R;is fixed upon this mighty whirlwind of fate....$R;",
                " ",
            );
        }
        ctx.npc_move_actor(11002173, -10050, -10550, 315, 0)?;
        ctx.say_t(
            131,
            "Hm..? That one has found something new....$R;$PA DEM, yet hunted by DEM...$R;$PLately....,$R;I've heard of many such \"exceptions.\"$R;$RWell... it's all good news to me...$R;",
            MYSTERIOUS_GIRL,
        )?;
        if ctx
            .select("……", "", &["Mysterious Girl", "Dominion Girl"])
            .await?
            == 2
        {
            ctx.say_t(
                131,
                "About the Dominion girl?$R;$PIf so,$R;her heart must be malfunctioning.$R;$PIf it's you,$R;as an ally of the Dominion$R;protect her....$R;",
                MYSTERIOUS_GIRL,
            )?;
            ctx.npc_move_actor(11002173, -10050, -10550, 135, 0)?;
            ctx.say_t(
                111,
                "But.. this dimensional rift... isn't quite normal...$R;$PThat glowing area ahead is the dimensional rift.$R;Time distortions occur there often.$R;$PThe distortion can take you anywhere...$R;but where you end up is unknown.$R;$PIn this world...$R;$PYou are very fortunate....$R;$PIf you wish to live as a DEM,$R;leap in,$R;$Por stay here and die.$R;If you wish to forge your own path...$R;leap into the dimensional rift...$R;$Reven if you don't know where it leads....$R;$PThe choice is yours.$R;$RFreedom is precious....$R;",
                MYSTERIOUS_GIRL,
            )?;
        }
        Ok(())
    })
}

/// Dr. Quark (11002174), DEM Customize Room (map 50085000): gives the DEM Guide, sets EP to 30 and sends the PC to
/// Downtown.
pub const DR_QUARK: EventDef = event_def(
    11002174,
    "Script.M50085000.S11002174",
    EventKind::Npc,
    dr_quark,
);

fn dr_quark(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "Because... that's how it is.$R;$P…$R;$P……$R;",
            "Hello...",
        )?;
        ctx.select("Speak……?", "", &["Greet"]).await?;
        // security: the guide and the EP are handed out only on the PC's own customization room instance, which the
        // run deletes at its end
        if !on_own_instance(ctx)? {
            return Ok(());
        }
        ctx.show_effect_on(11002174, 4520)?;
        ctx.wait(495)?;
        ctx.npc_move_actor(11002174, 350, 650, 45, 0)?;
        ctx.say_t(
            131,
            "What!?$R;$PWhere is this place...$R;$RThis is a laboratory.$R;Yes! A lab once used to research \"Mechanical Civilization.\"$R;$PThat's right, this place...$R;Lately I don't know what they're up to... what could their goal be?$R;$PYou probably don't know what I'm talking about,$R;but to put it plainly,$R;this is the laboratory in Emir's world,$R;located in the central city street.$R;",
            "???",
        )?;
        ctx.say_t(
            131,
            "\"Acropolis\"$R;Speaking of it... it's the world's greatest city — a true metropolis.$R;$PWhile investigating the ruins$R;we found you unconscious...$R;$PSo we examined your body$R;and during the investigation found you were a DEM... and discovered a strange structure.$R;First, your metabolism was a startling discovery to us.$R;$PYour body is mechanical,$R;$Ryet you can ingest food and drink and convert them to energy.$R;Sadly, you still need to breathe air...$R;Simply put,$R;$Pfood and air are essential for you, just as for humans.$R;But because the body is mechanical, you cannot rely on it alone...$R;$RForgive me...$R;I haven't introduced myself yet.$R;I am Doctor Quark.$R;$PHello...$R;",
            "???",
        )?;
        ctx.say_t(
            131,
            "This is the Electrical Laboratory.$R;The head of this laboratory will$R;$Phelp you,$R;as his only interest is inventing machines.$R;$PFor a DEM, that may sound frightening,$R;that feeling...$R;doesn't seem like a real reason,$R;but for now please live in this world.$R;$RWhen the time is right,$R;$Pthe Human and Heavenly Realms,$R;these two worlds, will come to favor you again...$R;$RWelcome.$R;",
            QUARK,
        )?;
        ctx.say_t(
            131,
            "I'm always here.$R;If you need to repair your machinery,$R;$Pcome by anytime.$R;Or perhaps...$R;any matter regarding the DEM race, just come.$R;$PIf you ever feel troubled...$R;please use this.$R;",
            QUARK,
        )?;
        // gift: the DEM Guide, once per customization room; the room is deleted at the end of this run
        ctx.give_item(10063701, 1, 0, 0)?;
        ctx.say_npc_t(0, 65535, "Obtained \"DEM Guide.\"$R;", " ")?;
        ctx.say_t(
            131,
            "Use this and...$R;there's much more explanation about it.$R;$PThat's how it is.$R;This needs a few things.$R;$RI'm thinking...$R;$PThat's right... that would be...$R;the mysterious Alice,$R;what kind of being is she......$R;$POkay,$R;$Pmy home is to the southeast...$R;Why not go take a look?$R;$RGive it a try.$R;",
            QUARK,
        )?;
        ctx.set_ep(30)?;
        let old = ctx.pc_mut(|pc| pc.c_int["Beginner_Map"])?;
        ctx.warp(10024000, 157, 157)?;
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
    STEP_CANYON_EXIT,
    DIMENSIONAL_RIFT,
    MYSTERIOUS_WOMAN,
    DR_QUARK,
    FRAISE_UPTOWN,
    FRAISE_CORRIDOR,
    JUNIOR_WARRIOR,
    JUNIOR_WARRIOR_2,
];
