//! Abandoned Coal Mine third basement, East Acronia Coast and East Acronia Plains: Reinhardt, the coast NPCs (caravan
//! merchant, Light Spirit, Miss Pamela and her pets, the thief guild member) and the plains bulletin boards and Cafe
//! Clerk.

use futures::future::BoxFuture;
use lumeris_db::global::PcJob;
use lumeris_db::quest::QUEST_STATUS_COMPLETED;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, QuestTexts, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::{
    Crystal, DHAFlags, EmilLetter, Job2X_03, Job2X_04, JobBasic03, LLHPFlags, Neko_01,
};

// ---- Abandoned Coal Mine third basement: Reinhardt (11000104) ----------------------------------------------------

/// Reinhardt (11000104), Abandoned Coal Mine third basement (map 20032000): a short remark.
pub const REINHARDT: EventDef = event_def(11000104, "Script.M20032000.S11000104", EventKind::Npc, reinhardt);

fn reinhardt(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // intentional: the roll is always 1, so the second remark never shows
        match ctx.random(1, 1)? {
            1 => {
                ctx.say(131, "……$R;")?;
                ctx.say(131, "Seems to be thinking about something$R;")
            }
            2 => ctx.say(131, "To have come this far, you're quite strong$R;Though you look a bit weak…$R;"),
            _ => Ok(()),
        }
    })
}

// ---- East Acronia Coast: Caravan Merchant (11000343) -------------------------------------------------------------

const MOISTURE_BARRIER: u32 = 10021302;

const PRODUCER_JOBS: [PcJob; 12] = [
    PcJob::TATARABE,
    PcJob::BLACKSMITH,
    PcJob::MACHINERY,
    PcJob::FARMASIST,
    PcJob::ALCHEMIST,
    PcJob::MARIONEST,
    PcJob::RANGER,
    PcJob::EXPLORER,
    PcJob::TREASUREHUNTER,
    PcJob::MERCHANT,
    PcJob::TRADER,
    PcJob::GAMBLER,
];

/// Caravan Merchant (11000343), East Acronia Coast (map 10034000): talks about gardens and tents and gives a
/// producer of level 15 or more one Moisture Barrier.
pub const CARAVAN_MERCHANT: EventDef =
    event_def(11000343, "Script.M10034000.S11000343", EventKind::Npc, caravan_merchant);

fn caravan_merchant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (talked, got_seat, producer, level) = ctx.pc_mut(|pc| {
            (
                pc.c_mask.test_flag(LLHPFlags::TalkedToCaravanMerchant),
                pc.c_mask.test_flag(LLHPFlags::GotDeluxeSeat),
                PRODUCER_JOBS.contains(&pc.job),
                pc.level(),
            )
        })?;
        if talked {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(LLHPFlags::TalkedToCaravanMerchant, false))?;
            return ctx.say(131, "Can you see that thing floating back there?$R That's called a 'Sky Garden'$R, meaning a 'garden' in the sky$R;$PWe merchants mainly use it for hauling goods$R;$RBut you can also grow crops there or$R fit it with a big sail and fly between cities$R;$PYou should hurry up and get one of your own$R;");
        }
        if producer {
            if level < 15 {
                ctx.pc_mut(|pc| pc.c_mask.set_flag(LLHPFlags::TalkedToCaravanMerchant, true))?;
                return ctx.say(131, "Owning your own 'Tent' is$R;proof that you've become a proper producer$R;$RYou should aim to become like me!$R;");
            }
            if !got_seat {
                ctx.say(131, "Now you've become a proper producer$R;$RHere's a small gift from me$R;")?;
                if ctx.check_inventory(MOISTURE_BARRIER, 1)? {
                    // gift: once per character, guarded by `GotDeluxeSeat` set right after it
                    ctx.give_item(MOISTURE_BARRIER, 1, 0, 0)?;
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(LLHPFlags::GotDeluxeSeat, true))?;
                    ctx.say(131, "This is a synthesis material for making a tent$R;'Moisture Barrier'$R;$RPut this on the bottom, then use$R;'Waterproof Cloth', 'Sturdy Rope', 'Iron Pole'$R;to make the roof, and the tent is done$R;$PIt's a slightly tricky operation$R;but the satisfaction of finishing your own tent$R;is truly the best!$R;$RGood luck making your tent!$R;")?;
                    ctx.play_sound(2040, false, 100, 50)?;
                    return ctx.say(131, "Obtained 'Moisture Barrier'!$R;");
                }
                return ctx.say(131, "Your luggage is too full$R;Drop or reduce some items, then come back$R;");
            }
            ctx.pc_mut(|pc| pc.c_mask.set_flag(LLHPFlags::TalkedToCaravanMerchant, true))?;
            return ctx.say(131, "When 'camping', you need a 'tent'!$R;$RYou know that already, right?$R;");
        }
        ctx.pc_mut(|pc| pc.c_mask.set_flag(LLHPFlags::TalkedToCaravanMerchant, true))?;
        ctx.say(131, "Phew, the monsters around here are vicious$R;")
    })
}

// ---- East Acronia Coast: Kurak (11000099) ------------------------------------------------------------------------

/// Kurak (11000099), East Acronia Coast (map 10034000): talks about the Continent's Cave.
pub const KURAK: EventDef = event_def(11000099, "Script.M10034000.S11000099", EventKind::Npc, kurak);

fn kurak(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // intentional: the roll is always 1, so the warning about the cave monsters never shows
        match ctx.random(1, 1)? {
            1 => ctx.say(131, "This is where brave, fearless adventurers$R;gather - 'The Continent's Cave'!$R;"),
            2 => ctx.say(131, "Near the entrance you'll likely find$R;'Will-o'-the-Wisps' and 'Vampire Bats'$R;$PThough they have cute faces and harmless smiles,$R;they're actually quite vicious and cruel monsters$R;Be careful!$R;"),
            _ => Ok(()),
        }
    })
}

// ---- East Acronia Coast: Light Spirit (11000113) -----------------------------------------------------------------

const CRYSTAL: u32 = 10014300;
const LIGHT_STONE: u32 = 10011210;
const WOODEN_ARROW: u32 = 10026400;
const LIGHT_ARROW: u32 = 10026510;
const MIMAS_HELLO: &str = "Hello$R;$RMy name is Mimas! I'm the Light Spirit$R;$RWhat can I do for you?$R;";

/// Light Spirit (11000113), East Acronia Coast (map 10034000): imbues the Crystal, tries to drive off the cat spirit
/// for a Light Summoning Stone and turns Wooden Arrows into Arrows of Light for one stone.
pub const LIGHT_SPIRIT: EventDef = event_def(11000113, "Script.M10034000.S11000113", EventKind::Npc, light_spirit);

fn light_spirit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (crystal, neko_c, neko_done, talked) = ctx.pc_mut(|pc| {
            let c = |f| pc.c_mask.test_flag(f);
            (
                [
                    c(Crystal::StartedCollecting),
                    c(Crystal::MetLightSpirit),
                    c(Crystal::MetDarkSpirit),
                    c(Crystal::MetFireSpirit),
                    c(Crystal::MetWaterSpirit),
                    c(Crystal::MetEarthSpirit),
                    c(Crystal::MetWindSpirit),
                ],
                [
                    pc.c_mask.test_flag(Neko_01::TalkedToLightSpirit),
                    pc.c_mask.test_flag(Neko_01::TalkedToPriest),
                    pc.c_mask.test_flag(Neko_01::TalkedToPriestAgain),
                ],
                pc.a_mask.test_flag(Neko_01::MomokoQuestDone),
                pc.c_mask.test_flag(DHAFlags::TalkedToLightSpirit),
            )
        })?;
        let [started, met_light, met_dark, met_fire, met_water, met_earth, met_wind] = crystal;
        let [neko_light, neko_priest, neko_priest_again] = neko_c;

        if started && !met_light && ctx.count_item(CRYSTAL)? >= 1 {
            if !met_dark && !met_fire && !met_water && !met_earth && !met_wind && ctx.count_item(CRYSTAL)? >= 1 {
                // the Light Spirit records its own crystal flag
                ctx.pc_mut(|pc| pc.c_mask.set_flag(Crystal::MetLightSpirit, true))?;
                ctx.say(131, "Hello$R;$RMy name is Mimas! I'm the Light Spirit$R;$RWhat can I do for you?$R;$P...$R;$RYou want to imbue power into the 'Crystal'?$R;$RThat's an easy task for me$R;$PHere we go then$R;")?;
                ctx.play_sound(3120, false, 100, 50)?;
                ctx.show_effect(4037)?;
                return ctx.say(131, "Power has been imbued into the 'Crystal'$R;...?$R;Can't add any more power to it$R;");
            }
            return ctx.say(131, "Hello$R;$RMy name is Mimas! I'm the Light Spirit$R;$RWhat can I do for you?$R;$P...$R;$RYou want to imbue power into the 'Crystal'?$R;Oh dear!$R;It seems another spirit's power is already in there$R;$PI can't imbue mine on top of that$R;");
        }

        if !neko_done && neko_light && !neko_priest_again {
            return ctx.say(131, "I'm sorry I couldn't help$R;");
        }

        if !neko_done && neko_priest && !neko_light {
            ctx.say(131, "Hello, my name is Mimas! I'm the Light Spirit$R;$POh dear! There's a cat spirit clinging to you?$R;")?;
            if ctx.count_item(LIGHT_STONE)? >= 1 {
                ctx.say(131, "...?$R You want to drive the cat spirit away?$R;$PIn the world of Emil and Tetania,$R summoning a life that has ended$R or excessively chasing souls is forbidden.$R;")?;
                ctx.say(131, "I'll do everything I can$R;$PBut I'll have to charge an appropriate fee$R;$RGive me one of your$R 'Light Summoning Stones', alright?$R;")?;
                match ctx.select("What to do?", "", &["Drive it away for me", "Forget it"]).await? {
                    1 => {
                        // security: the stone is taken (or the talk ends) before the quest moves on
                        ctx.take_item(LIGHT_STONE, 1)?;
                        ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_01::TalkedToLightSpirit, true))?;
                        ctx.say(131, "Understood$R;$RI'll drive the cat spirit away and purify your body$R;$PClose your eyes and calm your mind.$R;$P...$R;")?;
                        ctx.say_npc_t(0, 131, "Meow~~aow$R;", " ")?;
                        ctx.say(131, "...?$R;$POh dear, I can't drive it away...$R I don't know why?$R;$PWhat's going on?$R;")?;
                        ctx.say_npc_t(0, 131, "Meow$R;", " ")?;
                        ctx.say(131, "Argh! How could I fail!!$R Why can't my power drive it away!$R;$RUnbelievable...!!$R;$P...I'm sorry...$R I failed$R;$RThe cat spirit seems to like you a lot$R;$PWith my power, I can't force it away$R;")?;
                    }
                    2 => ctx.say(131, "Understood. I won't push you$R;")?,
                    _ => {}
                }
                return Ok(());
            }
            return ctx.say(131, "I know what you need? But you...$R;$Pdidn't bring a Light Summoning Stone$R;");
        }

        if !talked {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(DHAFlags::TalkedToLightSpirit, true))?;
            ctx.say(131, MIMAS_HELLO)?;
        } else {
            ctx.say(131, "Hello$R;What can I do for you?$R;")?;
        }
        if ctx.count_item(LIGHT_STONE)? >= 1 && ctx.count_item(WOODEN_ARROW)? >= 1 {
            ctx.say(131, "A 'Light Summoning Stone'$R;$RYou want to use the summoning stone$R;to imbue light power into 'Wooden Arrows'?$R;")?;
            match ctx.select("What to do?", "", &["Imbue with light power", "Forget it"]).await? {
                1 => {
                    // security: the stone and the arrows are counted again after the menu, and the whole first stack of
                    // Wooden Arrows converts in one exchange
                    let arrows = u16::try_from(ctx.count_item(WOODEN_ARROW)?).unwrap_or(0);
                    if ctx.count_item(LIGHT_STONE)? < 1 || arrows < 1 {
                        return Ok(());
                    }
                    ctx.play_sound(3088, false, 100, 50)?;
                    ctx.wait(2000)?;
                    ctx.say(131, "'Wooden Arrows' became 'Arrows of Light'$R;")?;
                    if !ctx.exchange(&[(LIGHT_STONE, 1), (WOODEN_ARROW, arrows)], &[(LIGHT_ARROW, arrows)])? {
                        return Ok(());
                    }
                    ctx.say(131, "Thanks for the 'Light Summoning Stone'$R;Come visit again!$R;")?;
                }
                2 => ctx.say(131, "Ah! I misunderstood you$R;")?,
                _ => {}
            }
            return Ok(());
        }
        ctx.say(131, "...?$R;Without a Light Summoning Stone$RI can't do anything$R;")
    })
}

// ---- East Acronia Coast: Mingming (11000915) ---------------------------------------------------------------------

/// Mingming (11000915), East Acronia Coast (map 10034000): a Moo Moo stretching its neck.
pub const MINGMING: EventDef = event_def(11000915, "Script.M10034000.S11000915", EventKind::Npc, mingming);

fn mingming(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(255, "Moo~?$R;$R(stretching its neck...)$R;") })
}

// ---- East Acronia Coast: Miss Pamela (11000346) ------------------------------------------------------------------

const PAMELA: u32 = 11000346;
const ROC_EGG: u32 = 10050800;
const WHITE_WOLF_PUP: u32 = 10049900;
const HUNTER_PROOF: u32 = 10020751;
const FLAME_ARROW: u32 = 10026500;
const HUNTER_QUEST: u32 = 10031100;
const ROSE_HUNTER: &str = "Oh ho ho ho ho!!$R;I'm the Rose Hunter, Miss Pamela$R;";
const PET_OWNER: &str = "......$R;$PThe little one must be happy$R;If anything happens, you can come back anytime...$R;$PUnderstood??$R;$RIf you cause it to be unhappy$R;I will not forgive you!$R;";
const COUNT_HUNDRED: &str = "You brought 100?$R;Then let me count!$R;$POne, two, three, four,$R five, six, seven, eight$R;nine, ten, eleven, twelve,$R thirteen, fourteen,$R fifteen, sixteen$R;$PSeventeen, eighteen,$R nineteen, twenty$R;twenty-one, twenty-two,$R twenty-three, twenty-four$R;$PTwenty-five, twenty-six,$R twenty-seven, twenty-eight$R;twenty-nine, thirty,$R thirty-one, thirty-two$R;$PThirty-three, thirty-four,$R thirty-five, thirty-six$R;thirty-seven, thirty-eight,$R thirty-nine, forty$R;$PForty-one, forty-two,$R forty-three, forty-four$R;forty-five, forty-six,$R forty-seven, forty-eight$R;$PForty-nine, fifty,$R fifty-one, fifty-two$R;fifty-three, fifty-four,$R fifty-five, fifty-six$R;$PFifty-seven, fifty-eight,$R fifty-nine, sixty$R;sixty-one, sixty-two,$R sixty-three, sixty-four$R;$PSixty-five, sixty-six,$R sixty-seven, sixty-eight$R;sixty-nine, seventy,$R seventy-one, seventy-two$R;$PSeventy-three, seventy-four,$R seventy-five, seventy-six$R;seventy-seven, seventy-eight,$R seventy-nine, eighty$R;$PEighty-one, eighty-two,$R eighty-three, eighty-four$R;eighty-five, eighty-six,$R eighty-seven, eighty-eight$R;$PEighty-nine, ninety,$R ninety-one, ninety-two$R;ninety-three, ninety-four,$R ninety-five, ninety-six$R;$PNinety-seven$R;ninety-eight$R;ninety-nine...$R;$POne hundred...$R;Yep... a hundred, no mistake$R;$RHeh... I don't slack off$R;";
const NEXT_TRAINING: &str = "The next thing needed is 'Healing Potion'$R;but counting is a hassle$R;Try preparing it yourself this time$R;$PYou don't know what to do?$R;Really... why did you collect flame arrows$R;if you don't even know that?$R;$RYou collected them to drive monsters away with the bow!$R;$PNext, you'll receive training in attacking$R;with attribute arrows!$R;$RAttacking a monster's elemental weakness$R;deals more damage than usual$R;$PCarry arrows of all attributes$R;and switch attributes based on the monster$R;the hunter is the best at this!$R;$RHahahaha!$R;$PTo undergo training, prepare and come back$R;$RI'll be waiting here!$R;";
const COLLECT_ARROWS: &str = "First, start with the basics$R;of an archer - collecting arrows!$R;$RCollect 100 'Flame Arrows'!$R;";
const ARROWS_HOW: &str = "Oh hahaha!! Then let me explain!$R;$RFor flame arrows,$R go to the desert's 'Flame Spirit'$R;with a 'Flame Summoning Stone' and 'Arrows'$R;and he'll help make them$R;";

/// Miss Pamela (11000346), East Acronia Coast (map 10034000): gives an archer a Roc Egg or a Little White Wolf once
/// and runs the Hunter class change trial (quest group 24).
pub const MISS_PAMELA: EventDef = EventDef {
    texts: QuestTexts {
        least_quest_point: 1,
        not_enough_quest_point: "If you want to take the test, finish other quests first$R;You need '1' more quest point$R;",
        got_normal_quest: "The 'Wooden Fish' that lives on B5 of that cave$R;is a water-attribute monster$R;so flame arrows are the most effective!$R;Now! Make it back safely!$R;",
        quest_failed: "You failed?! What a shame...$R;Try again next time!$R;",
        quest_completed: "Yahoo~ hahahaha!!$R;Awesome!$R;You passed the trial in style!$R;$RNow for the reward$R;Show the reward to the Archer Master and you'll become a 'Hunter'$R;",
        ..QuestTexts::DEFAULT
    },
    ..event_def(PAMELA, "Script.M10034000.S11000346", EventKind::Npc, miss_pamela)
};

fn miss_pamela(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (talked, got_pet, archer, started, done) = ctx.pc_mut(|pc| {
            (
                pc.c_mask.test_flag(DHAFlags::TalkedToMissPamela),
                pc.c_mask.test_flag(DHAFlags::GotPet),
                pc.job_basic() == PcJob::ARCHER,
                pc.c_mask.test_flag(Job2X_04::JobChangeStarted),
                pc.c_mask.test_flag(Job2X_04::JobChangeDone),
            )
        })?;
        if !talked {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(DHAFlags::TalkedToMissPamela, true))?;
            return ctx.say(131, ROSE_HUNTER);
        }
        if !got_pet && archer {
            return get_pet(ctx).await;
        }
        if started && !done {
            return hunter_change(ctx).await;
        }
        ctx.say(131, ROSE_HUNTER)
    })
}

/// The hidden pets: an archer who keeps asking may take the Roc Egg or the Little White Wolf.
async fn get_pet(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say(131, "Something feels different from usual$R;")?;
    match ctx.select("What to do?", "", &["Observe for a bit", "Talk as usual"]).await? {
        1 => {
            ctx.say(131, "Heh heh, you get lonely easily, don't you?$R;There, there$R;$RHurry up and grow into a big one~?$R;Aww~ so cute!!$R;")?;
            if ctx.select("What to do?", "", &["Ignore it", "What are you doing?"]).await? != 2 {
                return Ok(());
            }
            ctx.show_effect_on(PAMELA, 4501)?;
            ctx.say(376, "Ah!$R;$RYou kids! Go off to the side!$R;")?;
            ctx.say(131, "......$R;$PAh... haha...$R;What do you need?$R;")?;
            match ctx.select("What to do?", "", &["What are you hiding?", "Your secret's safe with me"]).await? {
                1 => ctx.say(131, "It's nothing$R;If you don't have anything else, go somewhere else$R;"),
                2 => {
                    ctx.say(131, "W-wait! Hold on!$R;$RYou seem to have misunderstood something... it's nothing$R;")?;
                    ctx.select("What to do?", "", &["Just smile", "I saw another side of you"]).await?;
                    ctx.say(131, "T-that... let me explain!$R;$RI'm just looking for someone to become$R;the owner of these pets$R;$PThey got separated from their mothers, the poor things$R;$RI saw them crying in the grass so I'm protecting them$R;Isn't that what an adventurer should do$R;$PAh! Right!$R;$RDo you want to be the owner of these little ones?$R;")?;
                    let choice = ctx
                        .select("What to do?", "", &["Become owner of the Roc Egg", "Become owner of the Little White Wolf"])
                        .await?;
                    let (pet, line) = match choice {
                        1 => (ROC_EGG, "Became the owner of a 'Roc Bird'!$R;"),
                        2 => (WHITE_WOLF_PUP, "Became the owner of a 'Little White Wolf'!$R;"),
                        _ => return Ok(()),
                    };
                    // security: the pet flag is read again after the menus, so one character gets one pet
                    if ctx.pc_mut(|pc| pc.c_mask.test_flag(DHAFlags::GotPet))? {
                        return Ok(());
                    }
                    // gift: once per character, guarded by `GotPet` set right after it
                    ctx.give_item(pet, 1, 0, 0)?;
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(DHAFlags::GotPet, true))?;
                    ctx.say(131, PET_OWNER)?;
                    ctx.say(131, line)
                }
                _ => Ok(()),
            }
        }
        2 => ctx.say(131, ROSE_HUNTER),
        _ => Ok(()),
    }
}

/// The 100 Flame Arrows count: the trial is granted when the PC holds 100.
fn count_flame_arrows(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_04::GotHunterTrial, true))?;
    ctx.say(131, COUNT_HUNDRED)?;
    ctx.say(131, NEXT_TRAINING)
}

/// The Hunter class change: collect 100 Flame Arrows, then take the trial quest of group 24.
async fn hunter_change(ctx: &mut ScriptCtx) -> ScriptResult {
    let (started, archer, trial_started, got_trial, collecting) = ctx.pc_mut(|pc| {
        (
            pc.c_mask.test_flag(Job2X_04::JobChangeStarted),
            pc.job == PcJob::ARCHER,
            pc.c_mask.test_flag(Job2X_04::TrialStarted),
            pc.c_mask.test_flag(Job2X_04::GotHunterTrial),
            pc.c_mask.test_flag(Job2X_04::CollectingFireArrows),
        )
    })?;
    if !(started && archer) {
        return ctx.say(131, ROSE_HUNTER);
    }
    if ctx.count_item(HUNTER_PROOF)? >= 1 {
        return ctx.say(131, "Please go see the Archer Master.$R;");
    }
    if trial_started {
        if ctx.pc_mut(|pc| pc.quest.as_ref().is_some_and(|q| q.status == QUEST_STATUS_COMPLETED))? {
            return ctx.handle_quest(24).await;
        }
        if ctx.select("Want to take the test?", "", &["Hold on!", "Yes! I want to take it"]).await? == 2 {
            ctx.handle_quest(24).await?;
        }
        return Ok(());
    }
    if got_trial {
        ctx.say(131, "Got the Hunter's Trial?$R;")?;
        if ctx.select("Ready to start?", "", &["Hold on!", "Yes! Please begin!"]).await? == 2 {
            if ctx.pc_mut(|pc| pc.quest.is_some())? {
                return ctx.say(131, "If you want to take the test, finish other quests$R;and come back$R;");
            }
            ctx.handle_quest(24).await?;
            if ctx.pc_mut(|pc| pc.quest.as_ref().is_some_and(|q| q.id == HUNTER_QUEST))? {
                ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_04::TrialStarted, true))?;
            }
        }
        return Ok(());
    }
    if collecting {
        if ctx.count_item(FLAME_ARROW)? >= 100 {
            return count_flame_arrows(ctx);
        }
        ctx.say(131, COLLECT_ARROWS)?;
        if ctx.select("Know how to get them?", "", &["Of course", "I don't know"]).await? == 2 {
            ctx.say(131, ARROWS_HOW)?;
        }
        return Ok(());
    }
    let name = ctx.pc_mut(|pc| pc.name.clone())?;
    ctx.say(131, &format!("Oh hahaha!!$R;I'm the Rose Hunter, Miss Pamela$R;You're the one who wants to be a hunter?$R;{name}, right?!$R;$PI'm in charge of the Hunter class change$R;Now then, let's start the class change test!$R;Are you mentally prepared?$R;"))?;
    if ctx.select("Are you mentally prepared?", "", &["Hold on!", "Yes! Please begin"]).await? == 2 {
        let collecting = ctx.pc_mut(|pc| pc.c_mask.test_flag(Job2X_04::CollectingFireArrows))?;
        if collecting && ctx.count_item(FLAME_ARROW)? >= 100 {
            return count_flame_arrows(ctx);
        }
        ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_04::CollectingFireArrows, true))?;
        ctx.say(131, COLLECT_ARROWS)?;
        if ctx.select("Know how to get them?", "", &["Of course", "I don't know"]).await? == 2 {
            ctx.say(131, ARROWS_HOW)?;
        }
    }
    Ok(())
}

// ---- East Acronia Coast: Pet Breeding Researcher (11000910) ------------------------------------------------------

/// Pet Breeding Researcher (11000910), East Acronia Coast (map 10034000): explains the pet farm.
pub const PET_BREEDING_RESEARCHER: EventDef =
    event_def(11000910, "Script.M10034000.S11000910", EventKind::Npc, pet_breeding_researcher);

fn pet_breeding_researcher(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let talked = ctx.pc_mut(|pc| pc.c_mask.test_flag(DHAFlags::TalkedToPetBreedingResearcher))?;
        if !talked {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(DHAFlags::TalkedToPetBreedingResearcher, true))?;
            ctx.say(255, "Hello$R;$RGoing to the pet farm?$R;")?;
        } else {
            ctx.say(255, "Hello$R, what a lovely day$R;$RI came here to raise Moo Moos$R but there's quite a crowd~$R;$PActually, there's a great spot nearby$R;$RWe researchers call it the pet farm$R;$RShall we go take a look together?$R;")?;
        }
        let opts = ["Go", "Don't go", "What's a pet farm?"];
        // intentional: only the explanation repeats the menu; "Go" and "Don't go" both end the talk
        while ctx.select("Going to the pet farm?", "", &opts).await? == 3 {
            ctx.say(255, "A pet farm$R as the name suggests$R is a place to raise your own pets$R;$RIt's a place where you can$R raise pets to your heart's content$R;$POne was found in the north too, you should check it out$R;$RAnd I hear there's a great spot$R in the desert area too......$R;")?;
        }
        Ok(())
    })
}

// ---- East Acronia Coast: Roc Bird (11001200) ---------------------------------------------------------------------

/// Roc Bird (11001200), East Acronia Coast (map 10034000): Miss Pamela's groomed pet.
pub const ROC_BIRD: EventDef = event_def(11001200, "Script.M10034000.S11001200", EventKind::Npc, roc_bird);

fn roc_bird(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc(PAMELA, 131, "I groom this little one often$R;$RHow's it look? Pretty fur, right?$R;")?;
        ctx.say(131, "Squawk!$R;")
    })
}

// ---- East Acronia Coast: Thief Guild Member (11000517) -----------------------------------------------------------

const ASSASSIN_MEDICINE_2: u32 = 10000350;
const BEST_SHOT: &str = "Friends! Give it your best shot!$R;$PThe hint I can give is 'Yeah, just like that'$R;";

/// Thief Guild Member (11000517), East Acronia Coast (map 10034000): the curry question of the Assassin class change
/// (Assassin's Secret Medicine 2) and the way out of the thief test.
pub const THIEF_GUILD_MEMBER: EventDef =
    event_def(11000517, "Script.M10034000.S11000517", EventKind::Npc, thief_guild_member);

/// Gives Assassin's Secret Medicine 2 when it fits and marks the second question answered; otherwise marks it as
/// still owed.
fn give_medicine(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.check_inventory(ASSASSIN_MEDICINE_2, 1)? {
        // gift: the quest medicine; callers hand it out only for the first right answer or while it is still owed
        ctx.give_item(ASSASSIN_MEDICINE_2, 1, 0, 0)?;
        ctx.say(131, "Got 1 'Assassin's Secret Medicine 2'!$R;")?;
        ctx.pc_mut(|pc| {
            pc.c_mask.set_flag(Job2X_03::MissedMedicine2, false);
            pc.c_mask.set_flag(Job2X_03::Question2Correct, true);
            pc.c_mask.set_flag(Job2X_03::Question3Wrong, false);
        })?;
        return ctx.say(131, BEST_SHOT);
    }
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_03::MissedMedicine2, true))?;
    ctx.say(131, "Your luggage is too full$R;Can't give it to you$R;")
}

fn thief_guild_member(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (q3_wrong, q2_right, missed, q2_wrong, q1_right, started, chose_thief) = ctx.pc_mut(|pc| {
            let m = &pc.c_mask;
            (
                m.test_flag(Job2X_03::Question3Wrong),
                m.test_flag(Job2X_03::Question2Correct),
                m.test_flag(Job2X_03::MissedMedicine2),
                m.test_flag(Job2X_03::Question2Wrong),
                m.test_flag(Job2X_03::Question1Correct),
                m.test_flag(Job2X_03::JobChangeStarted),
                m.test_flag(JobBasic03::ChoseThief),
            )
        })?;
        if q3_wrong || q2_right {
            // security: the medicine is given once; a lost or traded one is not replaced, only one never received for a full bag
            if missed {
                return give_medicine(ctx);
            }
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_03::Question3Wrong, false))?;
            return ctx.say(131, BEST_SHOT);
        }
        if missed {
            return give_medicine(ctx);
        }
        if q2_wrong {
            return ctx.say(131, "Listen to the hint again$R;and come back$R;");
        }
        if q1_right {
            ctx.say(131, "This is the thieves' testing ground$R;$RYou shouldn't help those taking the test$R;$P......$R;$PBut on another topic,$R;what do you think of curry?$R;")?;
            let opts = ["I'm not really into curry", "Something to eat!", "Something to drink!"];
            match ctx.select("What to do?", "", &opts).await? {
                1 => {
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_03::Question2Wrong, true))?;
                    ctx.say(131, "Get out of here$R;")?;
                }
                2 => {
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_03::Question2Wrong, true))?;
                    ctx.say(131, "Far from it...$R;")?;
                }
                3 => {
                    ctx.say(131, "Right?!$R;I love curry so much!!$R;$REating curry every day never gets old!$R;I'd rather just drink it down......$R;$RYeah...$R;$PThen let me give you a hint$R;$RThe hint is 'Yeah, just like that'$R;You can guess it, right?$R;$PHere, take this with you$R;")?;
                    // security: the answer is read again after the menu, so the medicine is not handed out twice
                    if ctx.pc_mut(|pc| pc.c_mask.test_flag(Job2X_03::Question2Correct))? {
                        return Ok(());
                    }
                    return give_medicine(ctx);
                }
                _ => {}
            }
            return Ok(());
        }
        if started {
            return ctx.say(131, "What? A code phrase?$R;$RWhat are you talking about?$R;");
        }
        if chose_thief {
            ctx.say(131, "Giving up on becoming a thief?$R;$RHmm... You can quit now if you want$R;and try again later...$R;")?;
            if ctx.select("What to do?", "", &["Don't quit!", "Quit..."]).await? == 2 {
                ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic03::ChoseThief, false))?;
                ctx.set_home_point(10023400, 124, 3)?;
                ctx.warp(10023400, 124, 3)?;
            }
            return Ok(());
        }
        ctx.say(131, "This is the thieves' testing ground$R;$RYou shouldn't help$R;those taking the test$R;")
    })
}

// ---- East Acronia Coast: White Wolf (11001199) -------------------------------------------------------------------

/// White Wolf (11001199), East Acronia Coast (map 10034000): Miss Pamela's groomed pet.
pub const WHITE_WOLF: EventDef = event_def(11001199, "Script.M10034000.S11001199", EventKind::Npc, white_wolf);

fn white_wolf(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc(PAMELA, 131, "I groom this little one often$R;$RHow's it look? Pretty fur, right?$R;")?;
        ctx.say(131, "Woof woof!!$R;")
    })
}

// ---- East Acronia Plains: bulletin boards (12001064, 11001119) ---------------------------------------------------

/// Beginner Bulletin Board (12001064), East Acronia Plains (map 10025000): ends the dialog.
pub const BEGINNER_BULLETIN_BOARD: EventDef =
    event_def(12001064, "Script.M10025000.S12001064", EventKind::Npc, nothing);

/// Bulletin Board Fairy (11001119), East Acronia Plains (map 10025000): ends the dialog.
pub const BULLETIN_BOARD_FAIRY: EventDef = event_def(11001119, "Script.M10025000.S11001119", EventKind::Npc, nothing);

fn nothing(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { Ok(()) })
}

// ---- East Acronia Plains: Cafe Clerk (11000435) ------------------------------------------------------------------

const CLERK: u32 = 11000435;
const CLERK_NAME: &str = "Cafe Clerk";
const EMIL_LETTER: u32 = 10043081;
const JAM: u32 = 10033900;

/// Cafe Clerk (11000435), East Acronia Plains (map 10025000): quest counter; takes Emil's Letter of Introduction for
/// Jam and explains the quests.
pub const CAFE_CLERK: EventDef = EventDef {
    texts: QuestTexts {
        not_enough_quest_point: "Oh my, your remaining quest points are 0$R;Come back next time$R;",
        least_quest_point: 1,
        quest_failed: "Failed?$R;$RWhat a pity$R;Be sure to succeed next time$R;",
        already_has_quest: "Is the quest going well?$R;",
        got_normal_quest: "Then I'll leave it to you$R;$RAfter the quest is done, come find me again;",
        got_transport_quest: "Yes, the items are too heavy$R;so if you can't deliver them all at once$R;you can deliver them in several trips!;",
        quest_completed: "Thanks for your hard work$R;$RThe quest succeeded$RHere! Take the reward!;",
        transport: "Ohh... did you bring them all?;",
        quest_canceled: "Hmm... if it's you, I believe you can do it$R;I'm looking forward to it......;",
        quest_too_easy: "Hmm... but for you$R;this might be too easy$R;$RIs that okay?$R;",
        ..QuestTexts::DEFAULT
    },
    ..event_def(CLERK, "Script.M30010003.S11000435", EventKind::Npc, cafe_clerk)
};

fn cafe_clerk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let done = ctx.pc_mut(|pc| pc.c_mask.test_flag(EmilLetter::QuestDone))?;
        if !done && ctx.count_item(EMIL_LETTER)? > 0 {
            return emil_letter(ctx).await;
        }
        if ctx.select("Welcome to the Cafe!", "", &["Quest Counter", "Do nothing"]).await? == 1 {
            ctx.handle_quest(6).await?;
        }
        Ok(())
    })
}

/// Emil's Letter of Introduction: the letter is traded for Jam, then the quest menu repeats until "No thanks".
async fn emil_letter(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.take_item(EMIL_LETTER, 1)?;
    ctx.say_npc_t(CLERK, 131, "Oh my!!$R;$RIsn't this 'Emil's Letter of Introduction'?$R;$PSince you have this letter, you must be a beginner?$R;$RThis is a branch of the$R;'Cafe' from 'Acropolis Lower City'.$R;$PWhen you first start adventuring, it can be tough.$R;$RThis is jam I made,$R;if you don't mind, use it on your adventures.$R;", CLERK_NAME)?;
    ctx.play_sound(2042, false, 100, 50)?;
    ctx.give_item(JAM, 1, 0, 0)?;
    ctx.say_npc_t(0, 0, "Got 'Jam'!$R;", " ")?;
    ctx.say_npc_t(CLERK, 131, "So, would you like to take on a quest?$R;", CLERK_NAME)?;
    let opts = ["What kind of quests are there?", "Take on a quest", "No thanks"];
    loop {
        match ctx.select("Want to take on a quest?", "", &opts).await? {
            1 => quest_kinds(ctx).await?,
            2 => pirurus(ctx).await?,
            3 => return Ok(()),
            _ => {}
        }
    }
}

/// The explanation of the quest kinds, repeated until "Nothing".
async fn quest_kinds(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_npc_t(CLERK, 131, "The quest requirements are mostly very simple!$R;$RThe 'Cafe' not only sells food,$R;but also introduces work to adventurers!$R;$POver time, our reputation has grown,$R;so many branches have opened$R;around 'Acropolis City'.$R;$RRecently there are many monsters, it's a bit scary...$R;$PWork content includes 'monster subjugation',$R;'item collection/transport', etc.$R;$ROf course, we'll give different rewards$R;based on the quest content!$R;$PDifferent work content,$R;different ways of executing quests.$R;$RWant to hear the detailed explanation?$R;", CLERK_NAME)?;
    let opts = [
        "Quest precautions",
        "About 'Subjugation Quests'",
        "About 'Collection Quests'",
        "About 'Transport Quests'",
        "Nothing",
    ];
    loop {
        let msg = match ctx.select("What explanation would you like?", "", &opts).await? {
            1 => "If you successfully complete a quest,$R;you can get the corresponding experience and reward.$R;$RBut there aren't many quests entrusted,$R;sometimes there's an imbalance with too many takers!$R;$PSo work has a limit on how many you can take.$R;$RWe're really sorry, since there are other adventurers,$R;we have to do this, please understand!$R;$PIn addition,$R;to avoid people taking quests without follow-through,$R;all quests have a time limit!$R;$RIf you don't complete the quest within the time limit,$R;it will count as a quest failure!$R;Then this quest will be given to another adventurer.$R;$PRemaining quest points and quest time,$R;can be checked in the 'Quest Window'.$R;$RTry not to fail,$R;please do your best!$R;",
            2 => "'Subjugation Quests' require you to catch$R;a specified number of monsters in a specified area.$R;$PFor example:$R;Subjugate 5 'Pirurus' in$R;'Acrunia East Plain'.$R;$RWhen accepting such a quest,$R;as long as you catch 5 'Pirurus' in the specified area,$R;the quest is considered successful!$R;$P'Pirurus' from other places$R;won't be counted. Please pay attention!$R;$PCommission content and progress,$R;can be checked anytime in the 'Quest Window'!$R;$RWhen executing a quest, just open this window,$R;you can check anytime, very convenient right?$R;$PAfter quest success, remember to report,$R;only then can you receive the reward.$R;$RAbout 'rewards',$R;you can get them at any nearby 'Quest Counter',$R;so just go to the nearest 'Counter'.$R;",
            3 => "'Collection Quests' are quests to collect specified items!$R;$PIf you accept a quest to collect 3 'Jericos'.$R;$RAs long as you collect 3 'Jericos' by any means,$R;the quest is complete.$R;$PAfter collecting,$R;bring the items to the 'Quest Counter'.$R;$RWhen accepting a 'Collection Quest',$R;selecting 'Quest Counter'$R;will display the trade window!$R;$PMove the collected items$R;from the item window to the left side of the trade window,$R;$Rclick 'Confirm' then click 'Trade',$R;the items will be traded to the 'Counter'.$R;$PAfter trading the specified amount,$R;the quest is considered successful.$R;$RIf the items are too heavy,$R;and can't be traded all at once, you can send them in batches.$R;$PI'll count the traded items.$R;$RI won't miscount, don't worry!!$R;",
            4 => "'Transport Quests' require taking items from a client,$R;and delivering them to a recipient!$R;$PFor example:$R;From the 'Cafe Clerk'$R;in 'Acrunia East Plain'$R;obtain 4 'Jericos'.$R;$RThen take them to the 'Appraiser'$R;in 'Acrunia East Plain'.$R;$PIf you accept such a quest,$R;just take 4 'Jericos' from me,$R;deliver them to the 'Appraiser'$R;in 'Acrunia East Plain', and it's successful.$R;$PTo give transport items,$R;just talk to the relevant person.$R;$RAfter quest success,$R;just like 'Subjugation Quests',$R;go to the 'Quest Counter' to receive the reward.$R;",
            5 => return Ok(()),
            _ => continue,
        };
        ctx.say_npc_t(CLERK, 131, msg, CLERK_NAME)?;
    }
}

/// The Pirurus subjugation offer (quest group 1); "Listen to the explanation again" repeats it.
async fn pirurus(ctx: &mut ScriptCtx) -> ScriptResult {
    loop {
        ctx.say_npc_t(CLERK, 131, "Recently around 'Acropolis',$R;many 'Pirurus' have appeared,$R;could you defeat them?$R;$R'Pirurus' are sky-blue monsters that look like pudding.$R;$PAfter selecting a quest from the quest list,$R;click 'Confirm' and you can accept the quest.$R;$RSo, would you like to take on the challenge?$R;", CLERK_NAME)?;
        match ctx
            .select("What would you like to do?", "", &["Take on the quest", "Listen to the explanation again", "No thanks"])
            .await?
        {
            1 => {
                ctx.pc_mut(|pc| pc.c_mask.set_flag(EmilLetter::QuestDone, true))?;
                return ctx.handle_quest(1).await;
            }
            2 => {}
            _ => return Ok(()),
        }
    }
}

pub static EVENTS: &[EventDef] = &[
    REINHARDT,
    CARAVAN_MERCHANT,
    KURAK,
    LIGHT_SPIRIT,
    MINGMING,
    MISS_PAMELA,
    PET_BREEDING_RESEARCHER,
    ROC_BIRD,
    THIEF_GUILD_MEMBER,
    WHITE_WOLF,
    BEGINNER_BULLETIN_BOARD,
    BULLETIN_BOARD_FAIRY,
    CAFE_CLERK,
];
