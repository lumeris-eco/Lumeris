//! Far East City (Pastel): tourism staff, the Village Spring and Water Watcher rewards, the guards, the city shops,
//! the school, the stables (lost chicks, Hanako the Mongmoo) and a few Tiny Island events.

use futures::future::BoxFuture;
use lumeris_db::global::{pos_x8to16, pos_y8to16};
use lumeris_db::quest::QUEST_STATUS_COMPLETED;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::{Hanabi1, PSTFlags};

/// An event whose NPC has nothing to say: the click only ends the dialog.
fn nothing(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

/// Opens shop `shop` for buying or selling after the usual welcome menu.
async fn shop_menu(ctx: &mut ScriptCtx, shop: u32) -> ScriptResult {
    match ctx.select("Welcome!", "", &["Buy", "Sell", "Do Nothing"]).await? {
        1 => ctx.open_shop_buy(shop).await,
        2 => ctx.open_shop_sell(shop).await,
        _ => Ok(()),
    }
}

/// The skill point reward: two waits around the sound and effect, then one base skill point.
fn skill_point_reward(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.wait(2000)?;
    ctx.play_sound(3087, false, 100, 50)?;
    ctx.show_effect(4131)?;
    ctx.wait(2000)?;
    ctx.skill_point_bonus(0, 1)
}

// ---- Far East City: Tourism Bureau Staff (11000673, 11000683) -------------------------------------------------------

const CITY_OVERVIEW: &str = "Let me give you a quick rundown of this place!$R;$PThis is the very center of Pasut Island$R;$RIt's convenient for getting anywhere$R;If you use this as your base for adventuring$R;things will be much easier$R;$PTo the south are the residences and the school$R;the home of Pasut's citizens$R;$RTo the north is the Green Shield Army headquarters and the warehouse$R;and a road leading to the commercial district$R;$PThere are also pastures and orchards$R;so it's a great place for a stroll!$R;";
const FARMER_GUILD_TEXT: &str = "This is the Farmer Guild HQ$R;Not just farmers though$R;$RThere are also branches of other production guilds$R;Make good use of it!$R;";
const GREEN_SHIELD_TEXT: &str = "The Green Shield Army HQ is that building$R;$RAs the name says, the Green Shield Army$R;is responsible for the country's defense and$R;the city's safety!$R;$PThey even handle gatherings of dog lovers!$R;";
const SCHOOL_TEXT: &str = "The building with the big bell is the school$R;Anyone can attend$R;Go take a look!$R;";

/// Tourism Bureau Staff (11000673), Far East City (map 10057000): explains the city once, then points the way.
pub const TOURISM_STAFF_CENTER: EventDef =
    event_def(11000673, "Script.M10057000.S11000673", EventKind::Npc, tourism_staff_center);

fn tourism_staff_center(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Welcome to Pasut City!$R;")?;
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(PSTFlags::TalkedToTourismClerk))? {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(PSTFlags::TalkedToTourismClerk, true))?;
            return ctx.say(131, CITY_OVERVIEW);
        }
        let sel = ctx
            .select(
                "Need directions?",
                "",
                &[
                    "No thanks",
                    "Administration Bureau",
                    "Farmer Guild HQ",
                    "Green Shield Army HQ",
                    "Shop District",
                    "School",
                    "Overview of the city",
                ],
            )
            .await?;
        match sel {
            2 => {
                ctx.say(
                    131,
                    "The Pasut Administration Bureau is$R;where various paperwork gets handled$R;$RAnd they hand out simple jobs$R;to young adventurers$R;",
                )?;
                ctx.navigate(174, 84)
            }
            3 => {
                ctx.say(131, FARMER_GUILD_TEXT)?;
                ctx.navigate(174, 100)
            }
            4 => {
                ctx.say(131, GREEN_SHIELD_TEXT)?;
                ctx.navigate(28, 100)
            }
            5 => {
                ctx.say(
                    131,
                    "This is where the tavern and weapons shops cluster$R;Very lively$R;I'll take you to the entrance of the shop district$R;Just follow the arrows$R;",
                )?;
                ctx.navigate(114, 103)
            }
            6 => {
                ctx.say(131, SCHOOL_TEXT)?;
                ctx.navigate(147, 119)
            }
            7 => ctx.say(131, CITY_OVERVIEW),
            _ => Ok(()),
        }
    })
}

/// Tourism Bureau Staff (11000683), Far East City (map 10057000): points the way to the city's landmarks.
pub const TOURISM_STAFF_BUREAU: EventDef =
    event_def(11000683, "Script.M10057000.S11000683", EventKind::Npc, tourism_staff_bureau);

fn tourism_staff_bureau(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Welcome to the agricultural nation of Pasut$R;Need any help?$R;")?;
        let sel = ctx
            .select(
                "Need directions?",
                "",
                &["No thanks", "Administration Bureau", "Farmer Guild HQ", "Green Shield Army HQ", "Shop District", "School"],
            )
            .await?;
        match sel {
            2 => ctx.say(
                131,
                "The Pasut Administration Bureau is here$R;$RThey hand out simple jobs$R;to young adventurers$R;",
            ),
            3 => {
                ctx.say(131, FARMER_GUILD_TEXT)?;
                ctx.navigate(174, 100)
            }
            4 => {
                ctx.say(131, GREEN_SHIELD_TEXT)?;
                ctx.navigate(28, 100)
            }
            5 => {
                ctx.say(
                    131,
                    "It's where the tavern and weapons shops cluster$R;Very lively$R;I'll take you to the entrance of the shop district$R;Just follow the arrows$R;",
                )?;
                ctx.navigate(141, 103)
            }
            6 => {
                ctx.say(131, SCHOOL_TEXT)?;
                ctx.navigate(147, 119)
            }
            _ => Ok(()),
        }
    })
}

// ---- Far East City: townsfolk with one line -------------------------------------------------------------------------

/// Troubled Adventurer (11000431), Far East City (map 10057000): argues about the forest monsters.
pub const TROUBLED_ADVENTURER: EventDef =
    event_def(11000431, "Script.M10057000.S11000431", EventKind::Npc, troubled_adventurer);

fn troubled_adventurer(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(
            190,
            "I want to enter this forest, but the monsters are too strong...$R;$PThat's because you're too weak!$R;",
        )?;
        ctx.say_npc(11000432, 190, "Are you any stronger then?$R;")
    })
}

/// Village Chief (11000755), Far East City (map 10057000): complains about the trash.
pub const VILLAGE_CHIEF: EventDef = event_def(11000755, "Script.M10057000.S11000755", EventKind::Npc, village_chief);

fn village_chief(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(
            131,
            "They didn't sort the trash again!$R;$RHonestly! The folks in this building are unbelievable!$R;",
        )
    })
}

// ---- Far East City: Village Spring (11000701) -----------------------------------------------------------------------

/// The weed cutting quest whose completion earns the skill point.
const WEED_QUEST: u32 = 10031200;

/// Village Spring (11000701), Far East City (map 10057000): offers the weed cutting job and rewards a skill point
/// once it is completed.
pub const VILLAGE_SPRING: EventDef = event_def(11000701, "Script.M10057000.S11000701", EventKind::Npc, village_spring);

fn village_spring(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (quest, rewarded, talked) = ctx.pc_mut(|pc| {
            (
                pc.quest.as_ref().map(|q| (q.id, q.status)),
                pc.c_mask.test_flag(PSTFlags::GotSkillPoint),
                pc.c_mask.test_flag(PSTFlags::TalkedToVillageSpring),
            )
        })?;
        if quest == Some((WEED_QUEST, QUEST_STATUS_COMPLETED)) {
            if !rewarded {
                ctx.pc_mut(|pc| pc.c_mask.set_flag(PSTFlags::GotSkillPoint, true))?;
                ctx.say(131, "Ah! This is a special reward for you!$R;$RBecause you put your heart into helping me$R;")?;
                skill_point_reward(ctx)?;
                return ctx.say(131, "Skill points increased by 1!$R;");
            }
            return ctx.say(131, "Going smoothly?$R;Pick up the reward at the tavern!$R;");
        }
        if !talked {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(PSTFlags::TalkedToVillageSpring, true))?;
            ctx.say(
                131,
                "Want to take a 'Weed Cutting' part-time job?$R;$RWe're short-handed. It would be great if you could$R;bring friends along to help out$R;",
            )?;
        } else {
            ctx.say(131, "Want to take a 'Weed Cutting' part-time job?$R;")?;
        }
        if ctx.select("What to do?", "", &["Do it", "Do nothing"]).await? != 1 {
            return Ok(());
        }
        if ctx.pc_mut(|pc| pc.quest.is_none())? {
            ctx.say(131, "No quest points needed, you can still do this job$R;")?;
            ctx.say(
                131,
                "Listen up! Within the time limit$R;Cut and bring back 50 'Weeds' to succeed!$R;$RThe time is shorter than you think, so get serious!$R;",
            )?;
            if ctx.select("Do it?", "", &["Of course!", "How tiresome!"]).await? == 1 {
                ctx.say(131, "Then I'm counting on you!$R;Pick up the reward at the tavern!$R;")?;
                ctx.handle_quest(25).await?;
            }
            return Ok(());
        }
        ctx.say(131, "After your other tasks are done$R;come back to me$R;")
    })
}

// ---- Far East City: Water Watcher (11000684) ------------------------------------------------------------------------

const LUNCH_BOX: u32 = 10043304;
/// Input box kind for a pet name.
const INPUT_PET_NAME: i32 = 4;
const GUESS_RIGHT: &str = "Oh oh! Correct answer!$R;You got it right away!$R;Was it too easy?$R;$RAs thanks, I'll tell you the password$R;$P'The Mystery Group and Friends'$R;$PAlright... that's all$R;$RWhat password?$R;Well...$R;I can't tell you$R;";
const GUESS_WRONG: &str = "Hmm! Too bad!$R;$RThe dog is around here, take a look!$R;";

/// Water Watcher (11000684), Far East City (map 10057000): trades his lunch box for a skill point, otherwise asks
/// the names of the guard dogs.
pub const WATER_WATCHER: EventDef = event_def(11000684, "Script.M10057000.S11000684", EventKind::Npc, water_watcher);

fn water_watcher(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let handed = ctx.pc_mut(|pc| pc.c_mask.test_flag(PSTFlags::LunchBoxHandedOver))?;
        if !handed && ctx.count_item(LUNCH_BOX)? >= 1 {
            ctx.take_item(LUNCH_BOX, 1)?;
            ctx.say(
                131,
                "Ah! Sent by my wife?$R;Thanks for bringing it over$R;$RForgetting my lunch box is a chronic habit$R;Hahaha!$R;$PTo show my thanks$R;I can sing you a song,$R;or give you skill points?$R;",
            )?;
            match ctx.select("Which one?", "", &["Skill points", "Sing a song"]).await? {
                1 => {
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(PSTFlags::LunchBoxHandedOver, true))?;
                    skill_point_reward(ctx)?;
                    ctx.say(131, "Skill points increased by 1$R;")?;
                    ctx.say(131, "So that means...$R;My song isn't as good as skill points$R;")?;
                }
                2 => {
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(PSTFlags::LunchBoxHandedOver, true))?;
                    ctx.say(
                        131,
                        "Want to hear my song?$R;Alright, here we go!$R;$PMornings in Pasut are so peaceful!$R;How wonderful$R;$RNights in Pasut are also peaceful!$R;How wonderful$R;$PWarm weather, let's go for a stroll$R;$RThe children play happily$R;Today is another fine day$R;$PHaha!$R;I'm so glad you came to listen to my song!$R;$RTo show my gratitude$R;Here are some skill points!$R;",
                    )?;
                    skill_point_reward(ctx)?;
                    ctx.say(131, "Skill points increased by 1$R;")?;
                }
                _ => {}
            }
            return Ok(());
        }
        ctx.say(131, "Hey! Little buddy!$R;Want to play a guessing game with me?$R;")?;
        if ctx
            .select("What to do?", "", &["Take on the guessing game!", " ...That's childish, no thanks... "])
            .await?
            != 1
        {
            return Ok(());
        }
        // the draw is 1 or 2, so the spotted dog is never asked
        let (question, title, answer) = match ctx.random(1, 2)? {
            1 => ("What's the name of the red dog?$R;", "Please enter the name of the red dog", "Ganluo"),
            2 => ("What's the name of the black dog?$R;", "Please enter the name of the black dog", "Rainbow"),
            3 => ("What's the name of the spotted dog?$R;", "Please enter the name of the spotted dog", "Paddy III"),
            _ => return Ok(()),
        };
        ctx.say(131, question)?;
        let a = ctx.input_box(title, INPUT_PET_NAME).await?;
        ctx.wait(1000)?;
        if a == answer {
            return ctx.say(131, GUESS_RIGHT);
        }
        ctx.say(131, GUESS_WRONG)
    })
}

// ---- Far East City: West Guard (11000645) and his dog (11000644) ----------------------------------------------------

const WEST_GUARD_ID: u32 = 11000645;
const WEST_GUARD_DOG_ID: u32 = 11000644;

/// West Guard (11000645), Far East City (map 10057000): praises the clean air while his dog barks.
pub const WEST_GUARD: EventDef = event_def(WEST_GUARD_ID, "Script.M10057000.S11000645", EventKind::Npc, west_guard);

fn west_guard(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc(
            WEST_GUARD_ID,
            131,
            "Welcome to Pasut City!$R;There's nothing much to see$R;but the air is clean,$Rand it's a great place to live!$R;$RWahahahaha!$R;",
        )?;
        ctx.say_npc(WEST_GUARD_DOG_ID, 500, "Woof woof!! Woof woof woof!$R;")
    })
}

/// West Guard Dog (11000644), Far East City (map 10057000): barks while the guard brags.
pub const WEST_GUARD_DOG: EventDef =
    event_def(WEST_GUARD_DOG_ID, "Script.M10057000.S11000644", EventKind::Npc, west_guard_dog);

fn west_guard_dog(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(500, "Woof woof!$R;")?;
        ctx.say_npc(
            WEST_GUARD_ID,
            131,
            "That guy's still a proud soldier!$R;Even without a paycheck!$R;$RAhahahaha!$R;",
        )
    })
}

// ---- Far East shops -------------------------------------------------------------------------------------------------

/// Gem Merchant (11000694), Far East Jewelry Store (map 30021003): shop 141.
pub const GEM_MERCHANT: EventDef = event_def(11000694, "Script.M30021003.S11000694", EventKind::Npc, gem_merchant);

fn gem_merchant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(shop_menu(ctx, 141))
}

/// Magic Shop Clerk (11000690), Far East Magic Shop (map 30001002): shop 137.
pub const MAGIC_SHOP_CLERK: EventDef =
    event_def(11000690, "Script.M30001002.S11000690", EventKind::Npc, magic_shop_clerk);

fn magic_shop_clerk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(shop_menu(ctx, 137))
}

/// Tailor Shop Clerk (11000691), Far East Tailor Shop (map 30020005): shop 142.
pub const TAILOR_SHOP_CLERK: EventDef =
    event_def(11000691, "Script.M30020005.S11000691", EventKind::Npc, tailor_shop_clerk);

fn tailor_shop_clerk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(shop_menu(ctx, 142))
}

/// Weapon Shop Clerk (11000695), Far East Weapon Shop (map 30012003): shop 134.
pub const WEAPON_SHOP_CLERK: EventDef =
    event_def(11000695, "Script.M30012003.S11000695", EventKind::Npc, weapon_shop_clerk);

fn weapon_shop_clerk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(shop_menu(ctx, 134))
}

// ---- School (map 30091000) ------------------------------------------------------------------------------------------

const SIR_ID: u32 = 11000698;
const KAMEYU_ID: u32 = 11000741;
const RUDEIN_ID: u32 = 11000742;

/// Detention Student (11000699), School (map 30091000): despairs while the teacher scolds.
pub const DETENTION_STUDENT: EventDef =
    event_def(11000699, "Script.M30091000.S11000699", EventKind::Npc, detention_student);

fn detention_student(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(160, "It's impossible, I have no talent!$R;I'm not as smart as Senior Xianpike either!$R;")?;
        ctx.say_npc(SIR_ID, 131, "You! What are you saying!$R;Don't you want to go back to Norton Headquarters?$R;")?;
        ctx.say(160, "But!! I really don't know any of it!$R;")
    })
}

/// Kameyu (11000741), School (map 30091000): tells Rudein about a fairy in the Eastern Dungeon.
pub const KAMEYU: EventDef = event_def(KAMEYU_ID, "Script.M30091000.S11000741", EventKind::Npc, kameyu);

fn kameyu(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "You know what? I... I saw a fairy!!!$R;")?;
        ctx.say_npc(RUDEIN_ID, 131, "Really?$R;")?;
        ctx.say(131, "It had tiny little wings!$R;")?;
        ctx.say_npc(RUDEIN_ID, 131, "Wow! Where did you see it?$R;")?;
        ctx.say(131, "The Eastern Dungeon!$R;")?;
        ctx.say_npc(RUDEIN_ID, 131, "What? You can't go in there!$R;Didn't the teacher tell us that?!$R;")?;
        ctx.say(131, "I just went in to pick up a ball that fell in$R;")?;
        ctx.say_npc(RUDEIN_ID, 131, "You're lying, right?$R;")
    })
}

/// Rudein (11000742), School (map 30091000): tells Kameyu about the sacred place in the jungle.
pub const RUDEIN: EventDef = event_def(RUDEIN_ID, "Script.M30091000.S11000742", EventKind::Npc, rudein);

fn rudein(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Did you know?$R;$RThere's a sacred place in the jungle!$R;The old man said so$R;")?;
        ctx.say_npc(KAMEYU_ID, 131, "Wow!$R;But what is a sacred place?$R;")?;
        ctx.say(131, "That... it's a holy place!$R;Which means... an important place in the jungle!$R;")?;
        ctx.say_npc(KAMEYU_ID, 131, "Ohhh!!$R;But how do you get there?$R;")?;
        ctx.say(131, "That... $R;Green stone! That's right!$R;I heard a green stone shows the way?$R;")?;
        ctx.say_npc(KAMEYU_ID, 131, "Wow!$R;But what is the green stone?$R;")?;
        ctx.say(131, "That... I don't know!$R;Don't ask me anything!$R;")?;
        ctx.say_npc(KAMEYU_ID, 131, "Eek!$R;Sorry, sorry!$R;")
    })
}

/// Sir (11000698), School (map 30091000): asks if the player came to attend school.
pub const SIR: EventDef = event_def(SIR_ID, "Script.M30091000.S11000698", EventKind::Npc, sir);

fn sir(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "Hoho$R;Have you come to attend school?$R;") })
}

// ---- Stable (map 30134000): Charlie (11000750) and Chick No.7 (12001103) --------------------------------------------

/// Charlie (11000750), Stable (map 30134000): starts the hunt for the 7 lost chicks and rewards a skill point once
/// all are found.
pub const CHARLIE: EventDef = event_def(11000750, "Script.M30134000.S11000750", EventKind::Npc, charlie);

fn charlie(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (done, all_found) = ctx.pc_mut(|pc| {
            let m = &pc.c_mask;
            (
                m.test_flag(PSTFlags::ChickSearchDone),
                [
                    PSTFlags::ChickSearchStarted,
                    PSTFlags::FoundChick1,
                    PSTFlags::FoundChick2,
                    PSTFlags::FoundChick3,
                    PSTFlags::FoundChick4,
                    PSTFlags::FoundChick5,
                    PSTFlags::FoundChick6,
                    PSTFlags::FoundChick7,
                ]
                .into_iter()
                .all(|f| m.test_flag(f)),
            )
        })?;
        if done {
            return ctx.say(131, "Alright, time to start cleaning...$R;");
        }
        if all_found {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(PSTFlags::ChickSearchDone, true))?;
            ctx.say(
                131,
                "Found the chicks?$R;$PHmm? They don't want to come back?$R;$RCan't be helped!$R;We'll just wait until they fall asleep$R;$PThis is a small token from me$R;Will you accept it?$R;",
            )?;
            skill_point_reward(ctx)?;
            return ctx.say(131, "Skill points increased by 1$R;");
        }
        ctx.pc_mut(|pc| pc.c_mask.set_flag(PSTFlags::ChickSearchStarted, true))?;
        ctx.say(
            131,
            "Ah! Chicks?$R;Where are the chicks?$R;$RHey! Do you know where the chicks are?$R;Newborn coo-coo chicks!$R;$PThey're still very small$R;If you find them, can you bring them back?$R;$RThere are 7 missing chicks in total!$R;",
        )
    })
}

/// Chick No.7 (12001103), Stable (map 30134000): the last lost chick, caught during Charlie's hunt.
pub const CHICK_7: EventDef = event_def(12001103, "Script.M30134000.S12001103", EventKind::Npc, chick_7);

fn chick_7(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Cheep! Cheep! Cheep cheep!$R;")?;
        let (started, found) = ctx.pc_mut(|pc| {
            (pc.c_mask.test_flag(PSTFlags::ChickSearchStarted), pc.c_mask.test_flag(PSTFlags::FoundChick7))
        })?;
        if started
            && !found
            && ctx.select("What to do?", "", &["Catch the chick!", "Do Nothing"]).await? == 1
        {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(PSTFlags::FoundChick7, true))?;
            ctx.say(131, "Cheep! Cheep! Cheep cheep!$R;")?;
            ctx.say(131, "It's throwing a fit and won't let you touch it$R;")?;
        }
        Ok(())
    })
}

// ---- Stable (map 30134001): Dull Old Man (11000762), Hanako (11000763), Muscle Moomoo (11001892) --------------------

const DULL_OLD_MAN_ID: u32 = 11000762;
const HANAKO_ID: u32 = 11000763;
const MONGMOO: u32 = 10052100;
const CHECK_BAG_ITEM: u32 = 10013002;
const CURLYLEAF_GRASS: u32 = 10004906;
const MYSTIC_GRASS: u32 = 10004902;
const HEALTH_DRINK: u32 = 10000305;

/// Dull Old Man (11000762), Stable (map 30134001): asks for food for the pregnant Hanako and, once her calf is
/// born, gives the player a Mongmoo.
pub const DULL_OLD_MAN: EventDef =
    event_def(DULL_OLD_MAN_ID, "Script.M30134001.S11000762", EventKind::Npc, dull_old_man);

fn dull_old_man(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let has = |ctx: &mut ScriptCtx, f| ctx.pc_mut(|pc| pc.c_mask.test_flag(f));
        if has(ctx, PSTFlags::GotCow)? {
            return ctx.say(131, "Oh oh! You're here!$R;How's Hanako's child? Healthy?$R;");
        }
        if has(ctx, PSTFlags::CowOffered)? {
            if ctx.check_inventory(CHECK_BAG_ITEM, 1)? {
                // gift: the calf is given once; CowOffered is cleared in the same step
                ctx.give_item(MONGMOO, 1, 0, 0)?;
                ctx.pc_mut(|pc| {
                    pc.c_mask.set_flag(PSTFlags::GotCow, true);
                    pc.c_mask.set_flag(PSTFlags::CowOffered, false);
                })?;
                ctx.play_sound(2040, false, 100, 50)?;
                ctx.say_t(131, "Received 'Mongmoo'!$R;", "")?;
                ctx.say(131, "Take good care of it!$R;Drop by sometime!$R;$RUnderstood?$R;")?;
                return ctx.say_npc(HANAKO_ID, 364, "Moo!$R;");
            }
            return ctx.say(131, "Too much in your bag$R;");
        }
        if has(ctx, PSTFlags::SweetGrassGiven)? {
            // the draw is 1 to 4, so the birth below never happens
            let c = ctx.random(1, 4)?;
            if c <= 2 {
                return ctx.say(131, "Hasn't given birth yet?$R;...I'm tired now too$R;");
            }
            if c <= 4 {
                return ctx.say(131, "Looking at Hanako lately$R;It seems like she'll give birth soon!$R;");
            }
            return hanako_gives_birth(ctx).await;
        }
        if has(ctx, PSTFlags::SearchingSweetGrass)? {
            if ctx.count_item(CURLYLEAF_GRASS)? >= 1 {
                ctx.take_item(CURLYLEAF_GRASS, 1)?;
                ctx.pc_mut(|pc| {
                    pc.c_mask.set_flag(PSTFlags::SweetGrassGiven, true);
                    pc.c_mask.set_flag(PSTFlags::SearchingSweetGrass, false);
                })?;
                ctx.say(131, "But I can't leave Hanako right now!$R;")?;
                return ctx.say(
                    131,
                    "Thanks so much for this!$R;I should have gone to gather it myself$R;But I can't leave Hanako right now!$R;",
                );
            }
            ctx.say(131, "'Curlyleaf Grass' not ready yet?$R;Hanako is waiting too!$R;")?;
            return ctx.say_npc(HANAKO_ID, 131, "Moo!$R;");
        }
        if has(ctx, PSTFlags::HerbGiven)? {
            let b = ctx.random(1, 9)?;
            if b == 1 {
                ctx.pc_mut(|pc| {
                    pc.c_mask.set_flag(PSTFlags::SearchingSweetGrass, true);
                    pc.c_mask.set_flag(PSTFlags::HerbGiven, false);
                })?;
                return ctx.say(
                    131,
                    "Are you bored?$R;I'm working here...$R;$PIf you're bored, go gather$R;some feed for Hanako, how about it?$R;Right! 'Curlyleaf Grass' would be good this time!$R;'Curlyleaf Grass' is really nice!$R;$RHurry, go and come back!$R;",
                );
            }
            if b <= 5 {
                return ctx.say(131, "Hanako has been very quiet lately!$R;Looks like the time is approaching$R;");
            }
            return ctx.say(131, "I'll say it again!$RHanako absolutely... will not... be given to anyone$R;");
        }
        if has(ctx, PSTFlags::SearchingHerb)? {
            if ctx.count_item(MYSTIC_GRASS)? >= 1 {
                ctx.take_item(MYSTIC_GRASS, 1)?;
                ctx.pc_mut(|pc| {
                    pc.c_mask.set_flag(PSTFlags::HerbGiven, true);
                    pc.c_mask.set_flag(PSTFlags::SearchingHerb, false);
                })?;
                ctx.say_t(131, "Gave him the mystic grass$R;", "")?;
                return ctx.say(
                    131,
                    "Thank you so much$R;I should have gone to gather it$R;But I'm so worried about Hanako$RI can't leave her side$R;$RThank you so much$R;",
                );
            }
            ctx.say(131, "Haven't found 'Mystic Grass' yet?$R;Hanako is waiting~$R;")?;
            return ctx.say_npc(HANAKO_ID, 131, "Moo$R;");
        }
        if has(ctx, PSTFlags::HealthDrinkGiven)? {
            let a = ctx.random(1, 9)?;
            if a == 1 {
                ctx.pc_mut(|pc| {
                    pc.c_mask.set_flag(PSTFlags::SearchingHerb, true);
                    pc.c_mask.set_flag(PSTFlags::HealthDrinkGiven, false);
                })?;
                return ctx.say(
                    131,
                    "It's fine! Don't panic!$R;$RShe won't give birth that quickly...$R;$PIf you're bored, go gather$R;some food for Hanako, how about it?$R;$RRight! Nutritious$R;'Mystic Grass' would be great!$R;$RHurry up and go!$R;",
                );
            }
            if a <= 6 {
                return ctx.say(
                    131,
                    "Hmm?$R;You like Hanako that much?$R;$RBut don't be too greedy$R;I won't give Hanako to anyone!$R;",
                );
            }
            return ctx.say(131, "How earnest!$R;Just wait patiently and see...$R;");
        }
        if ctx.pc_mut(|pc| pc.fame())? > 10 {
            ctx.say(
                131,
                "How is it?$R;I've been raising this Mongmoo since I was little!$R;Her name's Hanako!$R;$RBeautiful, isn't she?$R;$PShe'll give birth in a little while!$R;Have to get busy preparing!$R;$RNeed to absorb plenty of nutrients~$R;Got anything good?$R;",
            )?;
            if ctx.count_item(HEALTH_DRINK)? >= 1 {
                ctx.say(131, "What is it?$R;")?;
                match ctx.select("What to do?", "", &["Use this!", "Looks like a tasty cow"]).await? {
                    1 => {
                        // security: the drink is checked again after the menu; one dropped meanwhile ends the event
                        if ctx.count_item(HEALTH_DRINK)? < 1 {
                            return Ok(());
                        }
                        ctx.say_t(131, "Gave him the health nutrition drink$R;", "")?;
                        ctx.say(
                            131,
                            "What's this?$R;You're worried about Hanako too?$R;$RAnyway, thank you so much!$R;Sorry to put you to trouble alone, thanks!$R;$PBut! Is this okay for animals to drink?$R;...should be fine...$R;$PThis might be some kind of fate$R;Come visit often from now on$R;$RHanako should be very happy too!$R;Right? Hanako?$R;",
                        )?;
                        ctx.say_npc(HANAKO_ID, 364, "Moo!!$R;")?;
                        ctx.take_item(HEALTH_DRINK, 1)?;
                        ctx.pc_mut(|pc| pc.c_mask.set_flag(PSTFlags::HealthDrinkGiven, true))?;
                    }
                    2 => {
                        ctx.say(131, "What?$R;What are you saying!$R;$RWell...$Rshe should be quite tasty, but...$R;")?;
                        ctx.say_npc(HANAKO_ID, 331, "Moo!!$R;")?;
                        ctx.say(131, "What!?$R;Get out of here quickly!!$R;")?;
                    }
                    _ => {}
                }
            }
            return Ok(());
        }
        ctx.say(
            131,
            "How is it?$R;I've been raising this Mongmoo since I was little!$R;Her name's Hanako!$R;$RBeautiful, isn't she?$R;$PShe's now pregnant$R;Hoping the baby comes soon...$R;",
        )
    })
}

/// Hanako's calf is born; the old man then offers it to the player.
async fn hanako_gives_birth(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say(131, "Since that's the case, it'd be best$R;if she gave birth while you're here$R;")?;
    ctx.say_npc(HANAKO_ID, 331, "Moo! Moo~!$R;")?;
    ctx.say(131, "Oh!$R;Are you alright? Hanako!!$R;")?;
    ctx.say_npc(HANAKO_ID, 331, "Moo~! Moo~!!$R;")?;
    ctx.say(131, "Hang in there!$R;Hang in there! Hanako!!$R;Hanako!!$R;")?;
    ctx.say_npc(HANAKO_ID, 331, "Moooo~~!!$R;")?;
    ctx.play_sound(4001, false, 100, 50)?;
    ctx.wait(6000)?;
    ctx.say_npc(HANAKO_ID, 331, "Moo! Moo!$R;")?;
    ctx.say(
        131,
        "Ohhhh! Look over there! It's been born!$R;$P...$R;$PStand up! Have to stand up!$R;$P...It stood up!$R;What? Standing on two legs?$R;",
    )?;
    ctx.play_sound(4009, false, 100, 50)?;
    ctx.say(131, "Are Mongmoos animals that walk on two legs$R;right after birth...?$R;")?;
    ctx.say_npc(HANAKO_ID, 131, "Moo!$R;")?;
    ctx.pc_mut(|pc| {
        pc.c_mask.set_flag(PSTFlags::CowOffered, true);
        pc.c_mask.set_flag(PSTFlags::SweetGrassGiven, false);
    })?;
    ctx.say(
        131,
        "It's so lucky the birth went smoothly~$R;I'm tired, you've already worked very hard$R;$PJust saying thanks doesn't seem enough$R;How about you take care of this child?$R;$RHonestly... Hanako alone is already a handful for me$R;It'd be nice if you could raise it$R;No no... if it's you$R I can entrust it with peace of mind$R;$RRight? Hanako~?$R;",
    )?;
    ctx.say_npc(HANAKO_ID, 131, "Moo~!$R;")
}

/// Hanako (11000763), Stable (map 30134001): the pregnant Mongmoo, whose mood follows the old man's request.
pub const HANAKO: EventDef = event_def(HANAKO_ID, "Script.M30134001.S11000763", EventKind::Npc, hanako);

fn hanako(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // (flag, Hanako's motion, her line, the old man's line), checked in this order
        const STATES: [(PSTFlags, u16, &str, &str); 7] = [
            (PSTFlags::GotCow, 364, "Moo!$R;", "Hanako looks healthy today too$R;"),
            (PSTFlags::CowOffered, 331, "Moo~ moooo~$R;", "Hanako is restlessly moving around$R;"),
            (PSTFlags::SweetGrassGiven, 331, "Moo!$R;", "Hanako is restlessly moving around$R;"),
            (PSTFlags::SearchingSweetGrass, 131, "...$R;", "Hanako is unusually quiet$R;"),
            (PSTFlags::HerbGiven, 131, "...$R;", "Hanako is staying quiet$R;"),
            (PSTFlags::SearchingHerb, 364, "Moo!$R;", "Hanako looks healthy$R;"),
            (PSTFlags::HealthDrinkGiven, 364, "Moo!$R;", "Hanako looks healthy$R;"),
        ];
        let state = ctx.pc_mut(|pc| STATES.iter().find(|s| pc.c_mask.test_flag(s.0)).copied())?;
        let (motion, line, old_man) = state.map_or((364, "Moo!$R;", "A healthy Mongmoo$R;"), |s| (s.1, s.2, s.3));
        ctx.say(motion, line)?;
        ctx.say_npc(DULL_OLD_MAN_ID, 131, old_man)
    })
}

/// Muscle Moomoo (11001892), Stable (map 30134001): no dialog.
pub const MUSCLE_MOOMOO: EventDef = event_def(11001892, "Script.M30134001.S11001892", EventKind::Npc, nothing);

// ---- Tiny Island (map 10071000) -------------------------------------------------------------------------------------

const TINY_ISLAND: u32 = 10071000;

/// (10001700), Tiny Island (map 10071000): warps to (184, 180) on the island.
pub const TINY_ISLAND_WARP: EventDef =
    event_def(10001700, "Script.M10071000.S10001700", EventKind::Npc, tiny_island_warp);

fn tiny_island_warp(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.warp(TINY_ISLAND, 184, 180) })
}

/// (13000211), Tiny Island (map 10071000): no dialog.
pub const TINY_ISLAND_13000211: EventDef =
    event_def(13000211, "Script.M10071000.S13000211", EventKind::Npc, nothing);

/// Beginner map template entered through the strange wall.
const BEGINNER_MAP: u32 = 50064000;

/// (13000238), Tiny Island (map 10071000): after the first fireworks talk, a strange wall leads into a private
/// beginner map instance.
pub const STRANGE_WALL: EventDef = event_def(13000238, "Script.M10071000.S13000238", EventKind::Npc, strange_wall);

fn strange_wall(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(Hanabi1::FirstTalkDone))? {
            return Ok(());
        }
        ctx.say_npc_t(0, 0, "There's a strange feeling about this wall...$R;It seems you can pass through it.$R;", "")?;
        if ctx.select("Go inside?", "", &["Enter", "Don't enter"]).await? != 1 {
            return Ok(());
        }
        let map = lumeris_scripts::bases::renew_instance(ctx, "Beginner_Map", BEGINNER_MAP as i32, TINY_ISLAND, 184, 180)?;
        let x = ctx.random(21, 22)? as u8;
        let y = ctx.random(34, 35)? as u8;
        // the instance has no entry of its own in the map data, so its tiles convert with the hosted copy's size
        let map = map as u32;
        let pos = ctx.with(|w, _| {
            w.maps.get(&map).map(|m| (pos_x8to16(x, m.info.width), pos_y8to16(y, m.info.height)))
        })?;
        match pos {
            Some((x, y)) => ctx.warp_pos(map, x, y),
            None => Ok(()),
        }
    })
}

/// (18000166), Tiny Island (map 10071000): no dialog.
pub const TINY_ISLAND_18000166: EventDef =
    event_def(18000166, "Script.M10071000.S18000166", EventKind::Npc, nothing);

pub static EVENTS: &[EventDef] = &[
    TOURISM_STAFF_CENTER,
    TOURISM_STAFF_BUREAU,
    TROUBLED_ADVENTURER,
    VILLAGE_CHIEF,
    VILLAGE_SPRING,
    WATER_WATCHER,
    WEST_GUARD,
    WEST_GUARD_DOG,
    GEM_MERCHANT,
    MAGIC_SHOP_CLERK,
    TAILOR_SHOP_CLERK,
    WEAPON_SHOP_CLERK,
    DETENTION_STUDENT,
    KAMEYU,
    RUDEIN,
    SIR,
    CHARLIE,
    CHICK_7,
    DULL_OLD_MAN,
    HANAKO,
    MUSCLE_MOOMOO,
    TINY_ISLAND_WARP,
    TINY_ISLAND_13000211,
    STRANGE_WALL,
    TINY_ISLAND_18000166,
];
