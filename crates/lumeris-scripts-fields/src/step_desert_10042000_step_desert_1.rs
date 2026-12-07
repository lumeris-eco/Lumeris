//! Step Desert, Tower of Light, Undead Imperial Castle and Undead Island: Master D's Infinite Corridor counter, the
//! homesick boy's skill points, the lost earrings of the fallen princess, the crest paper crossing, the Dark Spirit
//! and the trash cans.

use futures::future::BoxFuture;
use lumeris_db::actor::MaskVars;
use lumeris_db::global::{PcJob, PcRace};
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, QuestTexts, ScriptCtx, ScriptResult, npc_name};
use lumeris_scripts::flags::{
    BSDFlags, BSHCFlags, Crystal, JLFlags, JobBasic_08, LightTower, Neko_01, Neko_06, World_01,
};

// ---- Step Desert: Master D (11000539) ---------------------------------------------------------------------------

const MASTER_D_MENU: [&str; 4] = ["Enter the Infinite Corridor", "Quest counter", "What is this building?", "Go back"];
const NO_QUEST: &str = "If you don't accept any quest,$R;there's no point in entering this building$R;$RDo you still want to enter?$R;";
const NOT_ENOUGH_GOLD: &str = "Looks like you don't have enough gold$R;$PThis is for the building's maintenance$R;Please help us out$R;";

/// Master D (11000539), Step Desert (map 10042000): party quest counter and paid entry to the deeper floors of the
/// Infinite Corridor.
pub const MASTER_D: EventDef = EventDef {
    texts: QuestTexts {
        least_quest_point: 1,
        quest_failed: "Quest failed$R;Try again next time$R;",
        not_enough_quest_point: "There's nothing I need help with right now$R;$RCome back next time$R;",
        got_normal_quest: "The quests received here$R;are 'Party' style extermination quests$R;$RIf party members accept the same quest$R;you can share the kill counts of the monsters$R;$PWorking together$R;makes the quest easier$R;",
        quest_completed: "Good work$R;$RQuest successful$R;Please pick up your reward.$R;$PHand the ring you have$R;to the elder in the upper city$R;and something good will surely happen$R;",
        quest_canceled: "I'll be waiting for your next attempt.$R;",
        ..QuestTexts::DEFAULT
    },
    ..event_def(11000539, "Script.M10042000.S11000539", EventKind::Npc, master_d)
};

fn master_d(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(JLFlags::TalkedToMasterD))? {
            ctx.say(131, "The quests received here$R;are 'Party' style extermination quests$R;$RIf party members accept the same quest$R;you can share the kill counts of the monsters$R;$PWorking together$R;makes the quest easier$R;")?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(JLFlags::TalkedToMasterD, true))?;
        } else {
            ctx.say(255, "So! Going to the Corridor Pet Breeding Farm?$R;")?;
        }
        loop {
            match ctx.select("What can I do for you?", "", &MASTER_D_MENU).await? {
                1 => {
                    ctx.say(131, NO_QUEST)?;
                    return enter_corridor(ctx).await;
                }
                2 => return ctx.handle_quest(18).await,
                3 => ctx.say(131, "This building was built imitating a certain structure.$R;Now it serves as a training ground$Ralso open to the general public.$R;$PIf you want to use it, accept my quest.$R;$RThe quest is to$Robtain the key items needed for each tier of advancement$R;$RFor a successful quest, work hard!$R;$POf course, on success$R;you'll receive an appropriate reward$R;")?,
                _ => return Ok(()),
            }
        }
    })
}

/// The floor menu; a PC with exactly 706 skills learned or reserved pays the lower fees.
async fn enter_corridor(ctx: &mut ScriptCtx) -> ScriptResult {
    let (name, honored) = ctx.pc_mut(|pc| (pc.name.clone(), pc.skills2.len() == 706 || pc.skills_reserve.len() == 706))?;
    if honored {
        ctx.say(131, &format!("Oh oh!$R;{name}, is that you?$R;Want to enter the Infinite Corridor?$R;It's truly an honor to have you here$R;Whatever the case, let me show you proper hospitality!$R;$PYou probably already know$R;but without accepting a quest, there's no meaning in entering$R;$RDo you still want to enter?$R;"))?;
        let menu = ["Infinite Corridor B1F", "Infinite Corridor B11F (4000 gold fee)", "Infinite Corridor B21F (8000 gold fee)", "Infinite Corridor B31F (12000 gold fee)", "Forget it"];
        return match ctx.select("Which floor would you like?", "", &menu).await? {
            1 => ctx.warp(20070000, 23, 84),
            2 => paid_floor(ctx, "You can skip the middle floors and start from floor 11$R;but it costs a 4000 gold fee$R;$RIs that alright?$R;", "Pay 4000 gold?", "Pay and enter floor 11", 4000, 20070010).await,
            3 => paid_floor(ctx, "You can skip the middle floors and start from floor 21$R;but it costs an 8000 gold fee$R;$RIs that alright?$R;", "Pay 8000 gold?", "Pay and enter floor 21", 8000, 20070020).await,
            4 => paid_floor(ctx, "You can skip the middle floors and start from floor 31$R;but it costs a 12000 gold fee$R;$RIs that alright?$R;", "Pay 12000 gold?", "Pay and enter floor 31", 12000, 20070030).await,
            _ => Ok(()),
        };
    }
    ctx.say(131, NO_QUEST)?;
    let menu = ["Infinite Corridor B1F", "Infinite Corridor B11F (5000 gold fee)", "Infinite Corridor B21F (10000 gold fee)", "Infinite Corridor 31F (15000 gold fee)", "Forget it"];
    match ctx.select("Which floor would you like?", "", &menu).await? {
        1 => ctx.warp(20070000, 23, 84),
        2 => paid_floor(ctx, "You can skip the middle floors and start from floor 11$R;but it costs a 5000 gold fee$R;$RIs that alright?$R;", "Pay 5000 gold?", "Pay and enter floor 11", 5000, 20070010).await,
        3 => paid_floor(ctx, "You can skip the middle floors and start from floor 21$R;but it costs a 10000 gold fee$R;$RIs that alright?$R;", "Pay 10000 gold?", "Pay and enter floor 21", 10000, 20070020).await,
        4 => paid_floor(ctx, "You can skip the middle floors and start from floor 31$R;but it costs a 15000 gold fee$R;$RIs that alright?$R;", "Pay 15000 gold?", "Pay and enter floor 31", 15000, 20070030).await,
        _ => Ok(()),
    }
}

/// Asks for the fee, then takes it and warps to `map`.
async fn paid_floor(ctx: &mut ScriptCtx, ask: &str, title: &str, pay: &str, fee: i64, map: u32) -> ScriptResult {
    ctx.say(131, ask)?;
    if ctx.select(title, "", &["Forget it", pay]).await? != 2 {
        return Ok(());
    }
    // the gold is read and taken in one step, after the menu
    let paid = ctx.pc_mut(|pc| {
        let ok = pc.gold() >= fee;
        if ok {
            pc.set_gold(pc.gold() - fee);
        }
        ok
    })?;
    if paid {
        return ctx.warp(map, 23, 84);
    }
    ctx.say(131, NOT_ENOUGH_GOLD)
}

// ---- Tower of Light Surroundings: Homesick Boy (11000874) -------------------------------------------------------

const POCKET_WATCH: u32 = 10024680;

const FIRST_JOBS: [PcJob; 13] = [
    PcJob::NOVICE,
    PcJob::SWORDMAN,
    PcJob::FENCER,
    PcJob::SCOUT,
    PcJob::ARCHER,
    PcJob::WIZARD,
    PcJob::SHAMAN,
    PcJob::VATES,
    PcJob::WARLOCK,
    PcJob::TATARABE,
    PcJob::FARMASIST,
    PcJob::RANGER,
    PcJob::MERCHANT,
];

/// Homesick Boy (11000874), Tower of Light Surroundings (map 10070000): hands out the pocket watch and, once it is
/// delivered, one skill point for a job tier of the PC's choice.
pub const HOMESICK_BOY: EventDef = event_def(11000874, "Script.M10070000.S11000874", EventKind::Npc, homesick_boy);

fn skill_point_taken(m: &MaskVars) -> bool {
    m.test_flag(LightTower::ChoseBasicJob)
        || m.test_flag(LightTower::ChoseExpertJob)
        || m.test_flag(LightTower::ChoseTechnicalJob)
}

fn homesick_boy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (taken, watch_given, second_job) = ctx.pc_mut(|pc| {
            (
                skill_point_taken(&pc.c_mask),
                pc.c_mask.test_flag(LightTower::PocketWatchGiven),
                !FIRST_JOBS.contains(&pc.job),
            )
        })?;
        if taken {
            return ctx.say(255, "There are still those guys at the top of that tower$R;Be careful...$R;");
        }
        ctx.say(255, "......$R;")?;
        if watch_given {
            ctx.say(255, "Thank you......$R;As thanks, I'll give you power...$R;")?;
            if second_job {
                let menu = ["Think about it later", "Basic Job", "Advanced Job", "Specialized Job"];
                return match ctx.select("Which type of skill points would you like?", "", &menu).await? {
                    2 => skill_point(ctx, LightTower::ChoseBasicJob, 0, "Basic Job's$R;skill points increased by 1$R;"),
                    3 => skill_point(ctx, LightTower::ChoseExpertJob, 1, "Advanced Job's$R;skill points increased by 1$R;"),
                    4 => skill_point(ctx, LightTower::ChoseTechnicalJob, 2, "Specialized Job's$R;skill points increased by 1$R;"),
                    _ => Ok(()),
                };
            }
            return match ctx.select("Accept skill points?", "", &["Think about it later", "Accept"]).await? {
                2 => skill_point(ctx, LightTower::ChoseBasicJob, 0, "Basic Job's$R;skill points increased by 1$R;"),
                _ => Ok(()),
            };
        }
        if ctx.count_item(POCKET_WATCH)? > 0 {
            return ctx.say(255, "Give it to......$R;that......woman in Morgo......$R;");
        }
        // gift: the quest item, handed out only while the PC holds none
        ctx.give_item(POCKET_WATCH, 1, 0, 0)?;
        ctx.say(255, "Give this...to her...$R;")?;
        ctx.say(255, "Th...thanks$R;")
    })
}

/// Records the choice and adds one skill point to `pool` (0 basic, 1 advanced, 2 specialized).
fn skill_point(ctx: &mut ScriptCtx, choice: LightTower, pool: u8, text: &str) -> ScriptResult {
    // security: a skill point already taken while the menu was open grants nothing more
    if ctx.pc_mut(|pc| skill_point_taken(&pc.c_mask))? {
        return Ok(());
    }
    ctx.pc_mut(|pc| pc.c_mask.set_flag(choice, true))?;
    ctx.wait(1000)?;
    ctx.play_sound(3087, false, 100, 50)?;
    ctx.show_effect(4131)?;
    ctx.wait(1000)?;
    ctx.skill_point_bonus(pool, 1)?;
    ctx.say(131, text)
}

// ---- Tower of Light Lower Level: Flying Garden Manager (11000876), Suspicious Man (11000863) --------------------

/// Flying Garden Manager (11000876), Tower of Light Lower Level (map 20146000): talks about the flight back to Morgo.
pub const FLYING_GARDEN_MANAGER: EventDef =
    event_def(11000876, "Script.M20146000.S11000876", EventKind::Npc, flying_garden_manager);

fn flying_garden_manager(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Returning to Morgo City?$R;")?;
        if ctx.select("What to do?", "", &["Go back", "Don't go back"]).await? == 1 {
            ctx.say(131, "Look at the sky$R;Wind isn't strong, right?$R;$RYou can depart now$R;Come on, hop on the floating garden$R;")?;
        }
        Ok(())
    })
}

/// Suspicious Man (11000863), Tower of Light Lower Level (map 20146000): chases the PC away.
pub const SUSPICIOUS_MAN: EventDef = event_def(11000863, "Script.M20146000.S11000863", EventKind::Npc, suspicious_man);

fn suspicious_man(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "What are you looking at?!$R;Go go go, get out of here!$R;") })
}

// ---- Trash Cans (12000152, 12000153, 12000066) ------------------------------------------------------------------

/// Trash Can (12000152), Tower of Light Lower Level (map 20146000): discards items through a trade window; part of
/// the Nekomata Momo quest.
pub const TRASH_CAN_LOWER: EventDef = event_def(12000152, "Script.M20146000.S12000152", EventKind::Npc, trash_can);

fn trash_can(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (used, momo_heart, momo_start, momo_open) = ctx.pc_mut(|pc| {
            let (a, c) = (&pc.a_mask, &pc.c_mask);
            let big = pc.fame() > 9 && pc.level() > 19;
            (
                c.test_flag(World_01::UsedTrashCan),
                a.test_flag(Neko_06::AnzuQuestStarted)
                    && !a.test_flag(Neko_06::GotAnzu)
                    && a.test_flag(Neko_01::MomokoQuestDone)
                    && c.test_flag(Neko_06::LearnedRecoveryMethod)
                    && !c.test_flag(Neko_06::GotMomokoShard),
                !a.test_flag(Neko_01::MomokoQuestStarted) && !a.test_flag(Neko_01::MomokoQuestDone) && big,
                !a.test_flag(Neko_01::MomokoQuestDone) && !a.test_flag(Neko_01::GotUnknownWhiskers) && big,
            )
        })?;
        if !used {
            return first_trash_can_use(ctx).await;
        }
        if momo_heart {
            return momo_heart_recovered(ctx);
        }
        if momo_start {
            ctx.pc_mut(|pc| pc.a_mask.set_flag(Neko_01::MomokoQuestStarted, true))?;
            ctx.say_npc_t(0, 65535, "Meow!$R;", " ")?;
            ctx.say_npc_t(0, 65535, "...?!$R;", " ")?;
            return ctx.say_npc_t(0, 65535, "Where is that crying coming from...?$R;", " ");
        }
        if momo_open {
            unknown_whiskers(ctx)?;
        }
        ctx.pc_mut(|pc| pc.c_int["Disposition"] += 1)?;
        trash_trade(ctx).await
    })
}

/// Opens the trade window; whatever is handed over is gone.
async fn trash_trade(ctx: &mut ScriptCtx) -> ScriptResult {
    let name = npc_name(ctx.here().event_id);
    ctx.npc_trade(&name).await?;
    Ok(())
}

/// The first use: the rules of the trash bin, then the trade window.
async fn first_trash_can_use(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(World_01::UsedTrashCan, true))?;
    ctx.say_npc_t(0, 65535, "This is the 'trash bin'.$R;To keep this world clean,$R;please throw trash into the bin.$R;$RGod is watching over you anytime, anywhere.$R;", " ")?;
    match ctx.select("Would you like to see the instructions?", "", &["View", "Skip"]).await? {
        1 => {
            ctx.say_npc_t(0, 65535, "You can throw anything into the trash bin.$R;$REven special items that normally cannot be discarded$R;can be thrown into the trash bin.$R;$PDiscarded items$R;can NEVER be recovered.$R;$RBe careful when discarding items!$R;$PIf you consider it trash,$R;even if it was originally expensive,$R;it's just trash.$R;$PTrash can be thrown away through the trade window.$R;$PDrag the items you want to discard to the trade window,$R;press 'Confirm' and 'Trade'.$R;", " ")?;
            trash_trade(ctx).await
        }
        2 => trash_trade(ctx).await,
        _ => Ok(()),
    }
}

/// Momo's heart is found in the trash bin during the Anzu quest.
fn momo_heart_recovered(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.wait(990)?;
    ctx.show_effect(5058)?;
    ctx.wait(990)?;
    ctx.show_effect(5179)?;
    ctx.wait(1980)?;
    ctx.say_npc_t(0, 131, "(...Ah!$R;$RSomehow there's a nostalgic feeling...?!$R;$RThis presence... is Momo!!)$R;", " ")?;
    ctx.say_npc_t(0, 131, "Nyaaa~~~n!$R;", " ")?;
    ctx.wait(990)?;
    ctx.play_sound(4012, false, 100, 50)?;
    ctx.show_effect(4131)?;
    ctx.wait(5940)?;
    ctx.say_npc_t(0, 131, "Recovered the heart of$R'Burdened Demon - Nekomata (Momo)'!$R;", " ")?;
    ctx.say_npc_t(0, 131, "Big sister!$R;", "Nekomata (Anzu)")?;
    ctx.say_npc_t(0, 131, "Anzu!?$R;$RHuh? ...What was I doing...?$R;$RWhy am I in a trash bin...$R;", "Nekomata (Momo)")?;
    ctx.say_npc_t(0, 131, "(...Thank goodness.)$R;", " ")?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_06::GotMomokoShard, true))
}

/// A 9% chance per visit to find the whiskers of the unknown object, once per account.
fn unknown_whiskers(ctx: &mut ScriptCtx) -> ScriptResult {
    const WHISKERS: u32 = 10035610;
    if ctx.random(1, 99)? >= 10 || !ctx.check_inventory(WHISKERS, 1)? {
        return Ok(());
    }
    ctx.pc_mut(|pc| pc.a_mask.set_flag(Neko_01::GotUnknownWhiskers, true))?;
    ctx.say_npc_t(0, 65535, "...?$R;", " ")?;
    ctx.say_npc_t(0, 65535, "What was that flash...?$R;", " ")?;
    ctx.play_sound(2040, false, 100, 50)?;
    // gift: once per account, guarded by `GotUnknownWhiskers` set above in this segment
    ctx.give_item(WHISKERS, 1, 0, 0)?;
    ctx.say_npc_t(0, 65535, "Obtained 'Whiskers of Unknown Object'!$R;", " ")
}

// ---- Tower of Light Upper Level: Immobile Merchant (11000875), Tania Researcher (11001257) ----------------------

/// Immobile Merchant (11000875), Tower of Light Upper Level (map 20163000): shop 177.
pub const IMMOBILE_MERCHANT: EventDef =
    event_def(11000875, "Script.M20163000.S11000875", EventKind::Npc, immobile_merchant);

fn immobile_merchant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "I came to the Mechanical Civilization Ruins$Rlooking for treasures$R;But there's too much luggage!$R;It's so heavy I can't move at all$R;$RAs a favor to me$R;would you mind buying something?$R;")?;
        if ctx.select("Buy something?", "", &["Buy", "Don't buy"]).await? == 1 {
            ctx.open_shop_buy(177).await?;
            ctx.say(131, "Oh dear~ Still can't move it!$R;")?;
        }
        Ok(())
    })
}

/// Tania Researcher (11001257), Tower of Light Upper Level (map 20163000): tells the legend of the tower.
pub const TANIA_RESEARCHER: EventDef =
    event_def(11001257, "Script.M20163000.S11001257", EventKind::Npc, tania_researcher);

fn tania_researcher(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // intentional: the roll is always 1, so the Titania lines are never shown
        if ctx.random(1, 1)? == 1 {
            return ctx.say(131, "Long, long ago, there was a legend...$R;$RIn a place very, very far away$R;there was a tower created by the gods,$R;a tower leading to the heavens...$R;$PAnd this Tower of Light$R;is what Emir built modeled after that tower...$R;$PIn the end, as you can see,$R;it doesn't reach the heavens...$R;");
        }
        ctx.say(131, "Above is the sky...$R;Near the world of Titania...$R;$RThe monsters around here$R;originally lived in the world of Titania...$R;$PWhy did they come to this world?$R;")?;
        if ctx.pc_mut(|pc| pc.race)? == PcRace::Titania {
            ctx.say(131, "Hmm, you actually understand,$R;it's just that your memories were sealed...$R;$RIt would be great if your memories returned soon.$R;")?;
        }
        Ok(())
    })
}

/// Trash Can (12000153), Tower of Light Upper Level (map 20163000): discards items through a trade window; part of
/// the Nekomata Momo quest.
pub const TRASH_CAN_UPPER: EventDef = event_def(12000153, "Script.M20163000.S12000153", EventKind::Npc, trash_can);

// ---- Undead Castle: Bard (11000777) -----------------------------------------------------------------------------

/// Bard (11000777), Undead Castle (map 10069000): warns the PC about the dark city.
pub const BARD: EventDef = event_def(11000777, "Script.M10069000.S11000777", EventKind::Npc, bard);

fn bard(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "This is the dark city where the Undead dwell$R;$RBecause the spirits hinder the way$R;there is no map to follow$R;Even if you enter, you will only get lost!$R;$RHurry back…$R;")
    })
}

// ---- King's Bedroom: Fallen Kingdom Princess (11000749) and the six earring spots (12001091..12001096) ----------

const RIGHT_EARRING: u32 = 10013600;
const LEFT_EARRING: u32 = 10013650;

/// Every earring-search flag, cleared when the search ends.
const EARRING_FLAGS: [BSHCFlags; 9] = [
    BSHCFlags::EarringSearchStarted,
    BSHCFlags::FoundRightEarring,
    BSHCFlags::FoundLeftEarring,
    BSHCFlags::RightEarringSpot1,
    BSHCFlags::RightEarringSpot2,
    BSHCFlags::RightEarringSpot3,
    BSHCFlags::LeftEarringSpot1,
    BSHCFlags::LeftEarringSpot2,
    BSHCFlags::LeftEarringSpot3,
];

fn clear_earring_search(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| {
        for f in EARRING_FLAGS {
            pc.c_mask.set_flag(f, false);
        }
    })
}

/// Fallen Kingdom Princess (11000749), King's Bedroom (map 20112000): starts the search for her mother's earrings and
/// opens a treasure shop when both are brought back.
pub const FALLEN_PRINCESS: EventDef =
    event_def(11000749, "Script.M20112000.S11000749", EventKind::Npc, fallen_princess);

fn fallen_princess(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let m = ctx.pc_mut(|pc| pc.c_mask.clone())?;
        if m.test_flag(BSHCFlags::FoundRightEarring) && m.test_flag(BSHCFlags::FoundLeftEarring) {
            if ctx.select("What to do?", "", &["Give her the earrings", "Do nothing"]).await? != 1 {
                return Ok(());
            }
            if ctx.count_item(RIGHT_EARRING)? >= 1 && ctx.count_item(LEFT_EARRING)? >= 1 {
                ctx.take_item(RIGHT_EARRING, 1)?;
                ctx.take_item(LEFT_EARRING, 1)?;
                clear_earring_search(ctx)?;
                ctx.say(131, "Ah! Found them!$R;Thank you for your hard work!$R;$PHere! Mama!$R;$RBoo hoo…$R;That dress matches that earring best$R;$POh right! As a token of thanks$R;let me give you our treasure$R;$RAccept this honor!$R;")?;
                // intentional: the roll is 1..=2, so shop 145 never opens
                return match ctx.random(1, 2)? {
                    1 => ctx.open_shop_buy(143).await,
                    2 => ctx.open_shop_buy(144).await,
                    _ => ctx.open_shop_buy(145).await,
                };
            }
            ctx.say(131, "Nothing here!$R;Did you lose them?$R;")?;
            match ctx.select("What to do?", "", &["Didn't lose them!", "Lost them!"]).await? {
                1 => ctx.say(131, "Then bring them quickly!$R;")?,
                2 => {
                    // security: an earring that left the inventory stays found, so the spots never hand it out twice
                    for (id, found) in
                        [(RIGHT_EARRING, BSHCFlags::FoundRightEarring), (LEFT_EARRING, BSHCFlags::FoundLeftEarring)]
                    {
                        if ctx.count_item(id)? >= 1 {
                            ctx.take_item(id, 1)?;
                            ctx.pc_mut(|pc| pc.c_mask.set_flag(found, false))?;
                        }
                    }
                    ctx.say(131, "Can't be helped$R;It's OK! They can be found again$R;")?;
                }
                _ => {}
            }
            return Ok(());
        }
        if m.test_flag(BSHCFlags::EarringSearchStarted) {
            return ctx.say(131, "Boo hoo! Boo hoo…$R;$RFind Mama's earrings!$R;Help me find the earrings!$R;Help find them! Help find them! Help…$R;");
        }
        ctx.pc_mut(|pc| pc.c_mask.set_flag(BSHCFlags::EarringSearchStarted, true))?;
        ctx.say(131, "Papa and Mama are both here!$R;Today… is… really nice weather$R;$PWhat? Mama lost her earrings?!!$R;$RHelp find them…$R;")?;
        // intentional: each roll is 1..=2, so spot 3 is never chosen
        let right = match ctx.random(1, 2)? {
            1 => BSHCFlags::RightEarringSpot1,
            2 => BSHCFlags::RightEarringSpot2,
            _ => BSHCFlags::RightEarringSpot3,
        };
        let left = match ctx.random(1, 2)? {
            1 => BSHCFlags::LeftEarringSpot1,
            2 => BSHCFlags::LeftEarringSpot2,
            _ => BSHCFlags::LeftEarringSpot3,
        };
        ctx.pc_mut(|pc| {
            pc.c_mask.set_flag(right, true);
            pc.c_mask.set_flag(left, true);
        })
    })
}

/// Searches an earring spot: the earring is there when the princess hid it at `spot` and it is not found yet.
fn earring_spot(ctx: &mut ScriptCtx, spot: BSHCFlags, found: BSHCFlags, item: u32, text: &str) -> ScriptResult {
    let (started, here) = ctx.pc_mut(|pc| {
        let m = &pc.c_mask;
        (m.test_flag(BSHCFlags::EarringSearchStarted), m.test_flag(spot) && !m.test_flag(found))
    })?;
    if !started {
        return Ok(());
    }
    ctx.say(131, "Something has fallen…$R;")?;
    if here && ctx.check_inventory(item, 1)? {
        // gift: once per search, guarded by `found` set right after in this segment
        ctx.give_item(item, 1, 0, 0)?;
        ctx.pc_mut(|pc| pc.c_mask.set_flag(found, true))?;
        ctx.play_sound(2040, false, 100, 50)?;
        return ctx.say(131, text);
    }
    ctx.play_sound(2041, false, 100, 50)?;
    ctx.say(131, "It's a glass shard$R;")
}

const RIGHT_FOUND: &str = "Picked up the 'Queen's Earring (Right)'!$R;";
const LEFT_FOUND: &str = "Picked up the 'Queen's Earring (Left)'!$R;";

/// Earring Spot 1 (12001091), King's Bedroom (map 20112000): may hold the right earring.
pub const EARRING_SPOT_1: EventDef = event_def(12001091, "Script.M20112000.S12001091", EventKind::Npc, earring_spot_1);

fn earring_spot_1(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        earring_spot(ctx, BSHCFlags::RightEarringSpot1, BSHCFlags::FoundRightEarring, RIGHT_EARRING, RIGHT_FOUND)
    })
}

/// Earring Spot 2 (12001092), King's Bedroom (map 20112000): may hold the right earring.
pub const EARRING_SPOT_2: EventDef = event_def(12001092, "Script.M20112000.S12001092", EventKind::Npc, earring_spot_2);

fn earring_spot_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        earring_spot(ctx, BSHCFlags::RightEarringSpot2, BSHCFlags::FoundRightEarring, RIGHT_EARRING, RIGHT_FOUND)
    })
}

/// Earring Spot 3 (12001093), King's Bedroom (map 20112000): may hold the right earring.
pub const EARRING_SPOT_3: EventDef = event_def(12001093, "Script.M20112000.S12001093", EventKind::Npc, earring_spot_3);

fn earring_spot_3(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        earring_spot(ctx, BSHCFlags::RightEarringSpot3, BSHCFlags::FoundRightEarring, RIGHT_EARRING, RIGHT_FOUND)
    })
}

/// Earring Spot 4 (12001094), King's Bedroom (map 20112000): may hold the left earring.
pub const EARRING_SPOT_4: EventDef = event_def(12001094, "Script.M20112000.S12001094", EventKind::Npc, earring_spot_4);

fn earring_spot_4(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        earring_spot(ctx, BSHCFlags::LeftEarringSpot1, BSHCFlags::FoundLeftEarring, LEFT_EARRING, LEFT_FOUND)
    })
}

/// Earring Spot 5 (12001095), King's Bedroom (map 20112000): may hold the left earring.
pub const EARRING_SPOT_5: EventDef = event_def(12001095, "Script.M20112000.S12001095", EventKind::Npc, earring_spot_5);

fn earring_spot_5(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        earring_spot(ctx, BSHCFlags::LeftEarringSpot2, BSHCFlags::FoundLeftEarring, LEFT_EARRING, LEFT_FOUND)
    })
}

/// Earring Spot 6 (12001096), King's Bedroom (map 20112000): may hold the left earring.
pub const EARRING_SPOT_6: EventDef = event_def(12001096, "Script.M20112000.S12001096", EventKind::Npc, earring_spot_6);

fn earring_spot_6(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        earring_spot(ctx, BSHCFlags::LeftEarringSpot3, BSHCFlags::FoundLeftEarring, LEFT_EARRING, LEFT_FOUND)
    })
}

// ---- Undead Island (Continental Side): Gulielmo (11000094), Signpost (12002014), Trash Can (12000066) -----------

const CREST_PAPER: u32 = 10024900;

/// Gulielmo (11000094), Undead Island Continental Side (map 10019000): burns a Crest Paper to cross to Undead Island
/// and sends Titania novices on the Dark Magician job change across.
pub const GULIELMO: EventDef = event_def(11000094, "Script.M10019000.S11000094", EventKind::Npc, gulielmo);

fn gulielmo(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (job_change, crossed) = ctx.pc_mut(|pc| {
            let m = &pc.c_mask;
            (
                m.test_flag(JobBasic_08::ChoseMagicStriker)
                    && !m.test_flag(JobBasic_08::HeartDarkenedBySpirit)
                    && pc.race == PcRace::Titania
                    && pc.job == PcJob::NOVICE,
                m.test_flag(BSDFlags::UsedCrestPaper),
            )
        })?;
        if job_change {
            ctx.say_npc_t(11000094, 131, "Looking for the 'Dark Spirit' to become a Dark Magician?$R;$PThe 'Dark Spirit' is on the island over there,$R;Originally without the 'Crest Paper'$R;it would be impossible to reach that island,$R;but you have obtained special permission.$R;$RThe monsters on the island are quite strong,$R;so please be very careful!", "Gulielmo")?;
            return ctx.warp(10019100, 93, 104);
        }
        if ctx.count_item(CREST_PAPER)? >= 1 {
            ctx.say(131, "Is this the 'Crest Paper'?$R;$RAs long as you burn this paper$R;the seal of Undead Island will be temporarily lifted$R;this is the only way to enter the island$R;")?;
            if ctx.select("Do you want to go to Undead Island?", "", &["Don't go", "Go"]).await? != 2 {
                return Ok(());
            }
            // security: the paper is checked again after the menu; one dropped meanwhile ends the dialog
            if ctx.count_item(CREST_PAPER)? < 1 {
                return Ok(());
            }
            ctx.take_item(CREST_PAPER, 1)?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(BSDFlags::UsedCrestPaper, true))?;
            ctx.play_sound(2218, false, 100, 50)?;
            ctx.say(131, "The 'Crest Paper' is burning$R;")?;
            return ctx.warp(10019100, 93, 104);
        }
        // intentional: the roll is always 1, so the second line of each pair is never said
        let first = ctx.random(1, 1)? == 1;
        match (crossed, first) {
            (false, true) => ctx.say(131, "The 'Dark Flower' blooming on the island$R;Because it grows on tainted ground$R;it faintly emits a weak dark glow$R;$ROne day, when the white flowers bloom$R;the path to the island will be unsealed?$R;"),
            (false, false) => ctx.say(131, "Do you see that ruined place?$R;Whose grave could that be?$R;$RNo one knows anything about that island$R;"),
            (true, true) => ctx.say(131, "I want to research here, to find out$R;why the Undead appear$R;"),
            (true, false) => ctx.say(131, "From here you can see Undead Island$R;$RBut it cannot be reached because it's sealed!$R;So to go there, you need to obtain the 'Crest Paper'$R;"),
        }
    })
}

/// Signpost (12002014), Undead Island Continental Side (map 10019000): points to West Undead Island.
pub const SIGNPOST: EventDef = event_def(12002014, "Script.M10001000.S12002014", EventKind::Npc, signpost);

fn signpost(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "West Undead Island$R;") })
}

/// Trash Can (12000066), Undead Island Continental Side (map 10019000): discards items through a trade window; part
/// of the Nekomata Momo quest.
pub const TRASH_CAN_UNDEAD_ISLAND: EventDef =
    event_def(12000066, "Script.M10019000.S12000066", EventKind::Npc, trash_can);

// ---- Undead Island: Dark Spirit (11000114) ----------------------------------------------------------------------

const CRYSTAL: u32 = 10014300;

/// Dark Spirit (11000114), Undead Island (map 10019100): infuses darkness into an empty Crystal and darkens the heart
/// of a Titania on the Dark Magician job change.
pub const DARK_SPIRIT: EventDef = event_def(11000114, "Script.M10019100.S11000114", EventKind::Npc, dark_spirit);

fn dark_spirit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let has_crystal = ctx.count_item(CRYSTAL)? >= 1;
        let (crystal_open, crystal_empty, job_change) = ctx.pc_mut(|pc| {
            let m = &pc.c_mask;
            (
                m.test_flag(Crystal::StartedCollecting) && !m.test_flag(Crystal::MetDarkSpirit),
                !m.test_flag(Crystal::MetLightSpirit)
                    && !m.test_flag(Crystal::MetFireSpirit)
                    && !m.test_flag(Crystal::MetWaterSpirit)
                    && !m.test_flag(Crystal::MetEarthSpirit)
                    && !m.test_flag(Crystal::MetWindSpirit),
                m.test_flag(JobBasic_08::ChoseMagicStriker)
                    && !m.test_flag(JobBasic_08::HeartDarkenedBySpirit)
                    && pc.race == PcRace::Titania,
            )
        })?;
        if crystal_open && has_crystal {
            if crystal_empty {
                ctx.pc_mut(|pc| pc.c_mask.set_flag(Crystal::MetDarkSpirit, true))?;
                ctx.say(131, "…?$R;$RMy name is Leda! I am the Dark Spirit!$R;$RWhat is it?$R;$P…$R;You want to infuse power into the 'Crystal'?$R;$R…$R;$ROK! It's a small matter for me,$Rlet me do it for you!$R;Don't move!$R;$P…?$R;$RHere we go, starting now!$R;")?;
                ctx.play_sound(3120, false, 100, 50)?;
                ctx.show_effect(4036)?;
                return ctx.say(131, "Power has been infused into the 'Crystal'$R;…?$R;No more power can be infused$R;");
            }
            return ctx.say(131, "…?$R;$RMy name is Leda! I am the Dark Spirit!$R;$RWhat is it?$R;$P…$R;You want to infuse power into the 'Crystal'?$R;$R…$R;Oh dear!$R;There's already another spirit's power in it$R;$PI cannot infuse my power right now$R;");
        }
        if job_change {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic_08::HeartDarkenedBySpirit, true))?;
            ctx.say_npc_t(11000114, 131, "…?$R;$RWhat is it?$R;$P…You wish to dye your heart in darkness?$R;Making new friends should be a joyful thing!$R;", "Dark Spirit")?;
            return ctx.say_npc_t(11000114, 131, "Now your heart has been dyed in darkness.$R;", "Dark Spirit");
        }
        ctx.say_npc_t(11000114, 131, "…?$R;$RMy name is 'Leda', I am the 'Dark Spirit'.$R;$RWhat brings you to me?$R;", "Dark Spirit")
    })
}

pub static EVENTS: &[EventDef] = &[
    MASTER_D,
    HOMESICK_BOY,
    FLYING_GARDEN_MANAGER,
    SUSPICIOUS_MAN,
    TRASH_CAN_LOWER,
    IMMOBILE_MERCHANT,
    TANIA_RESEARCHER,
    TRASH_CAN_UPPER,
    BARD,
    FALLEN_PRINCESS,
    EARRING_SPOT_1,
    EARRING_SPOT_2,
    EARRING_SPOT_3,
    EARRING_SPOT_4,
    EARRING_SPOT_5,
    EARRING_SPOT_6,
    GULIELMO,
    SIGNPOST,
    TRASH_CAN_UNDEAD_ISLAND,
    DARK_SPIRIT,
];
