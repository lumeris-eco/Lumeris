//! The South Plains Beginner School (map 30091003), West Acronia Plains (map 10022000) and the West Plains Beginner
//! School (map 30091002).

use futures::future::BoxFuture;
use lumeris_db::ids::ActorKey;
use lumeris_map_core::combat::MobCallbackKind;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, QuestTexts, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::{Beginner02, EmilLetter};

// ---- South Plains Beginner School: Teacher (11000980) -------------------------------------------------------------

const TEACHER: &str = "Teacher";
const ASK: &str = "What would you like to ask?";
const HOME_OPTS: [&str; 9] = [
    "What should I do at the beginning?",
    "How to get to Upper City",
    "What are the benefits of joining the army?",
    "Which job is better?",
    "How can I make a lot of money?",
    "How do I open a 'Wooden Box'?",
    "Jump to question page",
    "It's hard...",
    "Never mind",
];
const QUESTION_OPTS: [&str; 8] = [
    "I want to make friends...",
    "How do I form a party?",
    "What are Knights' Drills?",
    "I want to raise pets!",
    "I want a moving doll",
    "Back to main page",
    "About difficult parts...",
    "Never mind",
];
const HARD_OPTS: [&str; 8] = [
    "Can't use skills",
    "Can't walk because of statues and bulletin boards",
    "Equipment is broken",
    "Pet entered sleep mode",
    "Inventory too full to carry",
    "Back to main page",
    "Go to question page",
    "Never mind",
];

/// Teacher (11000980), South Plains Beginner School (map 30091003): the beginner help pages.
pub const TEACHER_EVENT: EventDef = event_def(11000980, "Script.M30091003.S11000980", EventKind::Npc, teacher);

fn teacher(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(Beginner02::TalkedToTeacher))? {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Beginner02::TalkedToTeacher, true))?;
            return ctx.say_t(131, "Hello!$R;$RIs this your first time here?$R;$PThis is the 'Beginner School',$R;set up to help newcomers$R;to 'Acropolis'!$R;$PIf you ever need help,$R;please come here!$R;", TEACHER);
        }
        ctx.say_t(131, "Hello!$R;$RIs there anything you'd like to ask?$R;", TEACHER)?;
        let mut n = ctx.select(ASK, "", &HOME_OPTS).await?;
        while n != 9 {
            match n {
                1 => ctx.say_t(131, "Yes! In the beginning,$R;it's good to do about 3 'quests'!$R;$RBecause you can earn experience and gold!$R;$PAlso, chat with the people in the city,$R;and visit any places you can go to...$R;$RThese two points are very important!$R;$POn the mini-map, 'red dots' are NPCs,$R;'blue dots' are warp points.$R;$RUse them as reference!$R;", TEACHER)?,
                2 => ctx.say_t(131, "At the entrance to the 'Upper City'$R;you got stopped by the guard?$R;$RYou must find it strange?$R;'Acropolis' is a free trade city,$R;but why can't you enter and leave freely...$R;$P...Go ask the 'Know-It-All' in the 'Lower City'$R;$RHe will tell you$R;how to get an 'Acropolis Pass'.$R;", TEACHER)?,
                3 => ctx.say_t(131, "You mean the 'Acrunia Mixed Knights'?$R;Were you recruited at the 'Knights' Palace'?$R;$RHmm... as for the benefits,$R;I'd say...$R;you can freely enter and leave the army's home country?$R;$PBesides that,$R;you can take on special army 'quests'.$R;In your home country,$R;there are also army-only special shops!$R;$PEven during 'Knights' Drills',$R;members and non-members can both participate,$R;and you can still enter other countries,$R;so don't worry!$R;$PAs for the downsides... well...$R;$RSome city residents$R;don't really like the 'Acrunia Mixed Knights'!$R;", TEACHER)?,
                4 => ctx.say_t(131, "If you haven't decided on a job yet...$R;$RAt the start,$R;go with a warrior class$R;like 'Swordsman' or 'Knight'!$R;It's easier to get used to the environment.$R;", TEACHER)?,
                5 => ctx.say_t(131, "Already finished 3 'quests'?$R;Hehe!$R;$RFirst go break the 'Wooden Boxes'$R;in the East, South, West, and North plains of 'Acropolis'!$R;$PWhen you break a box, you'll get a 'Wooden Box'!$R;Anything you can sell to merchants for a high price$R;must be a good item!$R;", TEACHER)?,
                6 => ctx.say_t(131, "Maybe you haven't seen a 'Wooden Box' yet?$R;$RBut 'Treasure Boxes' and 'Containers'$R;also contain various items!$R;$PIf you ask the 'Item Refiner' for help,$R;they will open the box for you.$R;$RWalk towards the city,$R;you should see someone wearing glasses.$R;Looks like a craftsman?$R;$P'Wooden Boxes', 'Treasure Boxes',$R;and 'Containers'$R;occasionally contain very rare items!$R;$PThough you may not know the value of the items inside yet?$R;$ROnce you know the value of the items you might get,$R;don't sell off the 'Wooden Boxes',$R;having the refiner open them might be better!$R;", TEACHER)?,
                7 => return question_page(ctx).await,
                8 => return hard_page(ctx).await,
                _ => {}
            }
            n = ctx.select(ASK, "", &HOME_OPTS).await?;
        }
        Ok(())
    })
}

/// The question page; "Back to main page" ends the talk.
fn question_page(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let mut n = ctx.select(ASK, "", &QUESTION_OPTS).await?;
        while n != 6 {
            match n {
                1 => ctx.say_t(131, "Don't be shy, just speak up!$R;$PThough that does take courage, doesn't it?$R;$PIf you're afraid to talk to people,$R;I can introduce a feature to you!$R;$RTry using the$R;'Bulletin Board' and 'Advertisement Catalog'!$R;$P'Bulletin Boards' are in the 'Upper City'$R;and various other locations.$R;$RPost recruitment notes for friends or$R;questions on the bulletin board,$R;and others will kindly answer you!$R;$PFor the 'Advertisement Catalog',$R;right-click on yourself, the menu will appear,$R;select 'Advertisement Catalog' from the menu.$R;$PThen the advertisement catalog window will appear,$R;select 'Register Recruitment Ad'$R;and type what you want to say.$R;", TEACHER)?,
                2 => ctx.say_t(131, "To invite someone to your party,$R;right-click on them$R;and select 'Invite to Party'!$R;$RAn invitation window will appear for them.$R;Inviting suddenly may startle the other person.$R;So before inviting,$R;talk to them first to get permission,$R;then invite!$R;$POnce they accept the invitation,$R;the two of you form a party!$R;$RAt that time, the inviter$R;becomes the 'Leader'.$R;So you'd be the leader, right?$R;$PThe leader can$R;'Change Party Name' and 'Disband Party'!$R;$PIf you receive an invitation,$R;you become a 'Member' of the party.$R;$PWhen you don't want to be in a party,$R;you can 'Leave Party'!$R;$REither way,$R;to manage party options, click on yourself,$R;and select from the menu.$R;", TEACHER)?,
                3 => ctx.say_t(131, "Did you hear the broadcast?$R;$R'Knights' Drills'$R;in simple terms,$R;are simulated battles where players are divided$R;into East, South, West, and North armies.$R;$PRegardless of whether you've joined the knights,$R;you can pick any of the 4 groups$R;(East, South, West, North) to participate!$R;$PEquipment durability won't decrease,$R;and there's no death penalty,$R;so don't worry, go play!$R;$PIn the 'Lower City' of 'Acropolis'$R;to the north there's a 'Fortune Telling Shop'!$R;$RTo the right of that shop, near the warp point,$R;registration is open!$R;$RNext time you hear the broadcast, go check it out!$R;", TEACHER)?,
                4 => ctx.say_t(131, "Well, there are many types of pets...$R;$RBut buying from a 'Player Shop'$R;is the easiest.$R;$PIf you want to buy from a shop,$R;go to the 'Pet Shop' at 'East Cape'.$R;$PThey sell puppies there!$R;Some pets are quite rare.$R;$RIf you see someone$R;with the type of pet you like,$R;ask them how they got it!$R;", TEACHER)?,
                5 => ctx.say_t(131, "I heard that in the 'Upper City' of 'Acropolis'$R;there's a girl handing out moving dolls...$R;$PI think her name is... Elena?$R;I heard she's a cute Tedania girl,$R;$RGo check it out next time!$R;", TEACHER)?,
                7 => return hard_page(ctx).await,
                8 => return Ok(()),
                _ => {}
            }
            n = ctx.select(ASK, "", &QUESTION_OPTS).await?;
        }
        Ok(())
    })
}

/// The troubleshooting page; "Back to main page" ends the talk.
fn hard_page(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let mut n = ctx.select(ASK, "", &HARD_OPTS).await?;
        while n != 6 {
            match n {
                1 => ctx.say_t(131, "Can't use skills?$R;$RThere may be three reasons.$R;$PFirst,$R;you don't have enough MP or SP to use the skill.$R;$PSecond,$R;you don't meet the skill's 'Use Conditions'.$R;$RFor example, without a weapon,$R;you obviously can't use a skill$R;like 'Whirlwind Sword'!$R;$PFinally, third,$R;you're missing the 'Catalyst' required by the skill.$R;$RAmong skills, some require a 'Catalyst'$R;every time they're used.$R;'Catalysts' include items like$R;'Poison' and 'Time Bombs'.$R;$PFor 'Use Conditions' or 'Catalysts',$R;right-click on the skill icon,$R;and the 'Skill Window' will explain.$R;Take a look when you have time!$R;", TEACHER)?,
                2 => ctx.say_t(131, "Ah...!$R;There are especially many statues and bulletin boards in$R;'Acrunia East Plain',$R;so it's hard to walk through.$R;$PIn that case, in the third item of the system window,$R;set 'Statue Display' to 'Hide'.$R;$PYou can also set bulletin boards to hide,$R;or use the mouse to set whether$R;other people's bulletin boards or ads display.$R;$POr set pet speech$R;to not show in the log, etc.$R;$RJust set it however you like!$R;", TEACHER)?,
                3 => ctx.say_t(131, "When equipment durability drops to 0,$R;the icon becomes semi-transparent and you can't equip it.$R;$RThat means the item is 'Damaged'.$R;$PBut that doesn't mean$R;you can never use the item again.$R;Since the item is 'Damaged',$R;just use a 'Repair Tool' to fix it.$R;$PDifferent equipment uses$R;different 'Repair Tools'.$R;$RAnd by 'Equipment Tier',$R;they're divided into 'Gold', 'Silver', and 'Bronze',$R;be careful not to mix them up!$R;$PIn the equipment's 'Item Info' window,$R;the 'Details' explain$R;the name of the repair tool that can fix it,$R;please check it out!$R;", TEACHER)?,
                4 => ctx.say_t(131, "What... if your pet's icon$R;becomes semi-transparent,$R;you can't take it out anymore?$R;$RDon't worry, that doesn't mean the pet died.$R;$RIt's just that 'Intimacy' has dropped to 0!$R;$PWhen intimacy reaches 0,$R;the pet enters 'Sleep' mode!$R;$RJust restore intimacy,$R;and you can adventure together again.$R;$PTo restore intimacy,$R;feed the pet 'Four-Leaf Clover Candy' or$R;'Four-Leaf Clover Beans'!$R;$RDouble-click the item,$R;then select the pet.$R;$POr you can also have the$R;'Pet Doctor' restore the pet's intimacy.$R;", TEACHER)?,
                5 => ctx.say_t(131, "'Weight' and 'Volume'$R;always feel insufficient.$R;$R'Weight' and 'Volume'$R;are determined by class and race!$R;$PWhen you need to carry more items$R;than the limit allows,$R;$Requip a 'Backpack'$R;or bring a 'Pet' that can carry items.$R;$PSome classes have 'Skills'$R;to carry large amounts of luggage!$R;$PAlso, are you using the 'Storage'?$R;$RWhen talking to a merchant,$R;you can ask them to use a personal storage$R;to keep your items!$R;", TEACHER)?,
                7 => return question_page(ctx).await,
                8 => return Ok(()),
                _ => {}
            }
            n = ctx.select(ASK, "", &HARD_OPTS).await?;
        }
        Ok(())
    })
}

// ---- West Acronia Plains: Cafe Clerk (11000436) --------------------------------------------------------------------

const CLERK: &str = "Cafe Clerk";
const EMIL_LETTER: u32 = 10043081;
const JAM: u32 = 10033900;
const QUEST_OPTS: [&str; 3] = ["What kinds of quests are there?", "Take on a quest", "Decline"];
const HEAR_OPTS: [&str; 5] = [
    "Quest precautions",
    "About 'Defeat Quests'",
    "About 'Collection Quests'",
    "About 'Delivery Quests'",
    "Nothing",
];

/// Cafe Clerk (11000436), West Acronia Plains (map 10022000): quest counter; trades Emil's letter for jam and
/// explains quests to beginners.
pub const CAFE_CLERK: EventDef = EventDef {
    texts: QuestTexts {
        not_enough_quest_point: "Oh, you have 0 quest points remaining.$R;Come back next time.$R;",
        least_quest_point: 1,
        quest_failed: "You failed?$R;$RWhat a shame.$R;Be sure to succeed next time.$R;",
        already_has_quest: "How is the quest going?$R;",
        got_normal_quest: "Then I'll leave it to you.$R;$RCome find me when the quest is done.;",
        got_transport_quest: "Yeah, the items are heavy,$R;so if you can't deliver everything in one trip,$R;you can split it into several runs!;",
        quest_completed: "Great work.$R;$RThe quest succeeded. Here, take your reward!;",
        transport: "Oh... did you bring everything?;",
        quest_canceled: "Hmm... I trust you can do it.$R;I'm looking forward to it......;",
        quest_too_easy: "Hmm... but for someone like you,$R;this might be too simple.$R;$RIs that all right with you?$R;",
        ..QuestTexts::DEFAULT
    },
    ..event_def(11000436, "Script.M10022000.S11000436", EventKind::Npc, cafe_clerk)
};

fn cafe_clerk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(EmilLetter::QuestDone))? && ctx.count_item(EMIL_LETTER)? > 0 {
            return emil_letter(ctx).await;
        }
        if ctx.select("Welcome to the tavern!", "", &["Quest Counter", "Nothing"]).await? == 1 {
            ctx.handle_quest(6).await?;
        }
        Ok(())
    })
}

/// Takes Emil's letter, gives jam, then the beginner quest menu until "Decline".
async fn emil_letter(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.take_item(EMIL_LETTER, 1)?;
    ctx.say_t(131, "Oh!!$R;$RIsn't that an 'Emil's Letter of Introduction'?$R;$PSince you're carrying this letter, you must be a beginner, right?$R;$RThis is a branch of the 'Tavern' from the$R;'Acropolis Lower City'.$R;$PStarting out as an adventurer can be tough.$R;$RThis is jam I made.$R;If you don't mind, use it during your adventures.$R;", CLERK)?;
    ctx.play_sound(2042, false, 100, 50)?;
    ctx.give_item(JAM, 1, 0, 0)?;
    ctx.say_npc_t(0, 0, "Received 'Jam'!$R;", " ")?;
    ctx.say_t(131, "Now then, would you like to take on a quest?$R;", CLERK)?;
    let mut n = ctx.select("Would you like to take on a quest?", "", &QUEST_OPTS).await?;
    while n != 3 {
        match n {
            1 => quest_kinds(ctx).await?,
            2 => defeat_pirurus(ctx).await?,
            _ => {}
        }
        n = ctx.select("Would you like to take on a quest?", "", &QUEST_OPTS).await?;
    }
    Ok(())
}

/// The quest-type explanations until "Nothing".
async fn quest_kinds(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "The quests are mostly simple!$R;$RBesides selling provisions, the 'Cafe'$R;also offers jobs to adventurers.$R;$POver time, our reputation has grown,$R;so branches have opened all around 'Acropolis City'.$R;$RThere have been a lot of monsters lately, it's a bit scary...$R;$PJobs include 'Defeating Monsters',$R;'Collecting/Transporting Items', and so on.$R;$ROf course, we provide rewards based on the$R;content of each quest.$R;$PDifferent jobs are$R;carried out in different ways.$R;$RWould you like a detailed explanation?$R;", CLERK)?;
    let mut n = ctx.select("What would you like to hear about?", "", &HEAR_OPTS).await?;
    while n != 5 {
        match n {
            1 => ctx.say_t(131, "When you complete a quest successfully,$R;you'll receive corresponding experience and rewards.$R;$RBut there aren't many quests to go around,$R;and sometimes there's an oversupply, throwing things off balance!$R;$PSo there's a limit on how many jobs you can take.$R;$RI'm really sorry, but since other adventurers need them too,$R;we have no choice. Please understand.$R;$PIn addition,$R;to prevent people from accepting quests but never delivering,$R;every quest has a time limit!$R;$RIf you don't finish within the allotted time,$R;the quest will count as a failure.$R;And it'll be passed on to another adventurer.$R;$PYou can check your remaining quest points and time$R;in the 'Quest Window'.$R;$RDo your best$R;to avoid failing!$R;", CLERK)?,
            2 => ctx.say_t(131, "A 'Defeat Quest' tasks you with hunting a$R;specified number of monsters in a designated area.$R;$PFor example:$R;Defeat 5 'Pirurus' in the$R;'Acronia East Plains'.$R;$RWhen you accept this kind of quest,$R;all you need to do is defeat 5 'Pirurus' in the designated area$R;and the quest will be a success!$R;$P'Pirurus' from other areas$R;will not count. Please keep that in mind.$R;$PYou can check your quest content and progress$R;anytime in the 'Quest Window'!$R;$RWhile on a quest, just open this window$R;to confirm your progress at any time. Convenient, right?$R;$PRemember to report back after a successful quest$R;to receive your reward.$R;$RAs for the 'Reward',$R;you can collect it at any nearby 'Quest Counter',$R;so just visit the closest 'Counter'.$R;", CLERK)?,
            3 => ctx.say_t(131, "A 'Collection Quest' is a quest to gather specified items!$R;$PIf you take on a quest to collect 3 'Jellicos',$R;$Rjust gather 3 'Jellicos' by any means available,$R;and the quest will be complete.$R;$POnce you've collected them,$R;bring the items to the 'Quest Counter'.$R;$RWhen accepting a 'Collection Quest',$R;selecting 'Quest Counter'$R;will open a trade window!$R;$PMove the collected items$R;from your inventory to the left side of the trade window,$R;$Rclick 'Confirm', then click 'Trade',$R;and the items will be delivered to the 'Counter'.$R;$POnce the specified amount has been delivered,$R;the quest will be a success.$R;$RIf the items are too heavy and$R;can't be delivered in one go, you can submit them in batches.$R;$PI'll count the delivered items.$R;$RDon't worry, I won't miscount!$R;", CLERK)?,
            4 => ctx.say_t(131, "A 'Delivery Quest' is when you receive items from a client$R;and bring them to the recipient!$R;$PFor example:$R;Pick up 4 'Jellicos' from the$R;'Cafe Clerk' in the$R;'Acronia East Plains'.$R;$RThen take them to the$R;'Appraiser' in the 'Acronia East Plains'.$R;$PWhen you accept this kind of quest,$R;all you need to do is get 4 'Jellicos' from me$R;and bring them to the 'Appraiser' in the$R;'Acronia East Plains' to succeed.$R;$PTo hand over the delivery,$R;just talk to the relevant person.$R;$RAfter completing the quest,$R;just like a 'Defeat Quest',$R;head to the 'Quest Counter' to claim your reward.$R;", CLERK)?,
            _ => {}
        }
        n = ctx.select("What would you like to hear about?", "", &HEAR_OPTS).await?;
    }
    Ok(())
}

/// The Pirurus quest offer; taking it closes the letter quest and opens quest group 1.
fn defeat_pirurus(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "Lots of 'Pirurus' have been$R;appearing around 'Acropolis' lately.$R;Could you defeat some?$R;$R'Pirurus' are sky-blue, pudding-like monsters.$R;$PSelect a quest from the list,$R;click 'Confirm' and you can accept the quest.$R;$RWell, would you like to take it on?$R;", CLERK)?;
        match ctx
            .select("What would you like to do?", "", &["Take on the quest", "Hear the explanation again", "Decline"])
            .await?
        {
            1 => {
                ctx.pc_mut(|pc| pc.c_mask.set_flag(EmilLetter::QuestDone, true))?;
                ctx.handle_quest(1).await
            }
            2 => defeat_pirurus(ctx).await,
            _ => Ok(()),
        }
    })
}

// ---- West Acronia Plains: Farm Fairy (11003062) --------------------------------------------------------------------

const FAIRY: &str = "Farm Fairy";
pub const SEED_GLOSSY: u32 = 10064402;
pub const SEED_THORNY: u32 = 10064401;
pub const SEED_STRIPED: u32 = 10064400;
const SEED_REQ: u16 = 10;
pub const MOB_UMEBOA: u32 = 10651200;
const UMEBOA_REQ: i32 = 3;
/// The Farm attraction unit for the flying castle.
pub const ITEM_FARM: u32 = 30260000;
/// Quest state in `c_int`: 0 none, 1 seeds handed over (defeat the Umeboa), 2 done.
pub const FARM_STATE: &str = "FarmFairyQuestState";
pub const FARM_KILLS: &str = "FarmFairyUmeboaKills";

/// Farm Fairy (11003062), West Acronia Plains (map 10022000): the castle farm quest; 10 of each cross-bred seed,
/// then 3 Umeboa, for the Farm unit.
pub const FARM_FAIRY: EventDef = event_def(11003062, "Script.M10022000.S11003062", EventKind::Npc, farm_fairy);

fn farm_fairy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let state = ctx.pc_mut(|pc| pc.c_int[FARM_STATE])?;
        if state >= 2 {
            return ctx.say_t(131, "The farm is already yours. Tend it well on your Sky Castle!$R", FAIRY);
        }
        let ring = ctx.with(|w, h| {
            let ring = w.pc(h.pc).ok()?.ring_id?;
            w.social.rings.get(&ring).is_some_and(|r| r.ff_id != 0).then_some(ring)
        })?;
        let Some(ring) = ring else {
            return ctx.say_t(131, "You need a Sky Castle (and a ring) before I can entrust a farm to you.$R", FAIRY);
        };
        if state == 1 {
            let kills = ctx.pc_mut(|pc| pc.c_int[FARM_KILLS])?;
            if kills < UMEBOA_REQ {
                ctx.say_t(131, &format!("You still need to defeat {} more Umeboa behind me.$R", UMEBOA_REQ - kills), FAIRY)?;
                if ctx.select("Spawn the Umeboa now?", "", &["Yes, bring them on", "Not yet"]).await? == 1 {
                    spawn_umeboa(ctx)?;
                }
                return Ok(());
            }
            if ctx.item_free_slot_count()? < 1 {
                return ctx.say_t(131, "Make some space in your bag first, then talk to me again.$R", FAIRY);
            }
            // gift: the seeds are paid and the kills done; state 2 is set in this segment and closes the quest
            ctx.give_item(ITEM_FARM, 1, 0, 0)?;
            ctx.with(|w, _| {
                if let Some(st) = w.housing.ff.get_mut(&ring) {
                    st.ff.set_farm_level(1);
                    st.ff.recalc_farm_level();
                }
            })?;
            ctx.save_ff(ring)?;
            ctx.pc_mut(|pc| pc.c_int[FARM_STATE] = 2)?;
            return ctx.say_t(131, "Splendid! You defeated them all.$P;Here is your Farm. Place it on your Sky Castle deck and start sowing!$R", FAIRY);
        }
        ctx.say_t(131, "Oh, a budding farmer?$P;If you want a farm of your own, bring me cross-bred seeds:$R10 Glossy, 10 Thorny, and 10 Striped seeds.$R", FAIRY)?;
        let (g, t, s) = (ctx.count_item(SEED_GLOSSY)?, ctx.count_item(SEED_THORNY)?, ctx.count_item(SEED_STRIPED)?);
        ctx.say_t(131, &format!("You have: Glossy {g}/{SEED_REQ}, Thorny {t}/{SEED_REQ}, Striped {s}/{SEED_REQ}.$R"), FAIRY)?;
        let req = i32::from(SEED_REQ);
        if g < req || t < req || s < req {
            return ctx.say_t(131, "Come back when you have them all. (Make them with the Gardener's crossbreeding skill.)$R", FAIRY);
        }
        if ctx.select("Hand over 10 each of Glossy/Thorny/Striped seeds?", "", &["Yes", "No"]).await? != 1 {
            return Ok(());
        }
        if ctx.count_item(SEED_GLOSSY)? < req || ctx.count_item(SEED_THORNY)? < req || ctx.count_item(SEED_STRIPED)? < req {
            return ctx.say_t(131, "Hmm, the seeds aren't all there anymore.$R", FAIRY);
        }
        // security: the state is read again after the menu, so a quest finished meanwhile takes no second payment
        if ctx.pc_mut(|pc| pc.c_int[FARM_STATE])? != 0 {
            return Ok(());
        }
        ctx.take_item(SEED_GLOSSY, SEED_REQ)?;
        ctx.take_item(SEED_THORNY, SEED_REQ)?;
        ctx.take_item(SEED_STRIPED, SEED_REQ)?;
        ctx.pc_mut(|pc| {
            pc.c_int[FARM_STATE] = 1;
            pc.c_int[FARM_KILLS] = 0;
        })?;
        ctx.say_t(131, "Perfect! Now, prove your resolve: defeat 3 Umeboa in the fairy's field behind me.$R", FAIRY)?;
        if ctx.select("Spawn the Umeboa now?", "", &["Yes, bring them on", "Not yet"]).await? == 1 {
            spawn_umeboa(ctx)?;
        }
        Ok(())
    })
}

/// Spawns the 3 Umeboa at the PC; each death counts for the last hitter.
fn spawn_umeboa(ctx: &mut ScriptCtx) -> ScriptResult {
    // intentional: the raw coordinate is cut to its low byte and used as the tile position
    let (map, x, y) = ctx.pc_mut(|pc| (pc.map_id, pc.x as u8, pc.y as u8))?;
    // security: one set of Umeboa on the map at a time, so the menu cannot spawn mobs without limit
    let alive = ctx.with(|w, _| {
        w.maps.get(&map).is_some_and(|m| {
            m.actors_by_id.values().any(|&k| {
                w.resolve(k).is_some_and(|a| a.actor.hp > 0 && a.actor.as_mob().is_some_and(|b| b.mob_id() == MOB_UMEBOA))
            })
        })
    })?;
    if alive {
        return ctx.say_t(131, "There they are! Defeat them, then speak to me again.$R", FAIRY);
    }
    ctx.spawn_mob(map, x, y, MOB_UMEBOA, UMEBOA_REQ, Some((on_umeboa_die, MobCallbackKind::Dying)))?;
    ctx.say_t(131, "There they are! Defeat them, then speak to me again.$R", FAIRY)
}

/// An Umeboa's dying callback; the run's PC is the last hitter. A PC with no quest state still counts.
fn on_umeboa_die(ctx: &mut ScriptCtx, _mob: ActorKey, last_hit: Option<ActorKey>) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if last_hit.is_none() {
            return Ok(());
        }
        ctx.pc_mut(|pc| {
            if pc.c_int.contains_key(FARM_STATE) && pc.c_int[FARM_STATE] != 1 {
                return;
            }
            pc.c_int[FARM_KILLS] += 1;
        })
    })
}

// ---- West Acronia Plains: Food Shop Granny (11000123) --------------------------------------------------------------

/// Food Shop Granny (11000123), West Acronia Plains (map 10022000): food shop and cooking synthesis.
pub const FOOD_SHOP_GRANNY: EventDef =
    event_def(11000123, "Script.M10022000.S11000123", EventKind::Npc, food_shop_granny);

fn food_shop_granny(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx.select("Ah, you're just in time!", "", &["Buy", "Sell", "Order Cuisine", "Chat", "Nothing"]).await? {
            1 => ctx.open_shop_buy(17).await,
            2 => ctx.open_shop_sell(17).await,
            3 => ctx.synthese(2040, 5, false).await,
            4 => ctx.say_t(131, "Foods like eggs...$R;If you cook them properly, the flavor gets even better.$R;$RI'll prepare them with care! Drop by anytime.$R;", "Food Shop Granny"),
            _ => Ok(()),
        }
    })
}

// ---- Girl (11000095) -----------------------------------------------------------------------------------------------

/// Girl (11000095), map 10031854: says nothing and ends the dialog.
pub const GIRL: EventDef = event_def(11000095, "Script.M10031854.S11000095", EventKind::Npc, girl);

fn girl(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { Ok(()) })
}

// ---- West Acronia Plains: Maloney (11000136) -----------------------------------------------------------------------

/// Maloney (11000136), West Acronia Plains (map 10022000): the Guild Merchant speaks for his friend.
pub const MALONEY: EventDef = event_def(11000136, "Script.M10022000.S11000136", EventKind::Npc, maloney);

fn maloney(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(11000051, 131, "'Maroney' is no ordinary monster.$R;He's my dearest friend.$R;", "Guild Merchant")
    })
}

// ---- West Acronia Plains: Party Recruitment Plaza (12002032, 12002033) ---------------------------------------------

const PLAZA_SIGN: &str = "This is the plaza where warriors$R;recruit party members.$R;$RForge a tight-knit group......$R;$R                              'Guild Council'$R;";

/// Party Recruitment Plaza (12002032), West Acronia Plains (map 10022000): a sign about recruiting party members.
pub const PARTY_PLAZA_FIRST: EventDef =
    event_def(12002032, "Script.M10022000.S12002032", EventKind::Npc, party_plaza);

/// Party Recruitment Plaza (12002033), West Acronia Plains (map 10022000): a sign about recruiting party members.
pub const PARTY_PLAZA_SECOND: EventDef =
    event_def(12002033, "Script.M10022000.S12002033", EventKind::Npc, party_plaza);

fn party_plaza(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_npc_t(0, 0, PLAZA_SIGN, " ") })
}

// ---- West Acronia Plains: Signposts (12002017, 12002018) -----------------------------------------------------------

/// Signpost (12002017), West Acronia Plains (map 10022000): warns of the dangerous area ahead.
pub const SIGNPOST_DANGER: EventDef =
    event_def(12002017, "Script.M10022000.S12002017", EventKind::Npc, signpost_danger);

fn signpost_danger(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_npc_t(0, 0, "Dangerous area ahead!!$R;Hurry back!!$R;", " ") })
}

/// Signpost (12002018), West Acronia Plains (map 10022000): points to the Fruit Forest and offers a tip.
pub const SIGNPOST_SOUTH: EventDef =
    event_def(12002018, "Script.M10022000.S12002018", EventKind::Npc, signpost_south);

fn signpost_south(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc(0, 0, "South: 'Fruit Forest'.$R;")?;
        if ctx.select("Listen to tips on buying and selling?", "", &["Take a look", "Skip"]).await? == 1 {
            ctx.say_npc_t(0, 0, "Meat roasted over fire is delicious!$R;", " ")?;
        }
        Ok(())
    })
}

// ---- West Acronia Plains: Suspicious Latent Equipment Enhancer (11002460) ------------------------------------------

/// Suspicious Latent Equipment Enhancer (11002460), West Acronia Plains (map 10022000): opens the master enhance list.
pub const LATENT_ENHANCER: EventDef =
    event_def(11002460, "Script.M10022000.S11002460", EventKind::Npc, latent_enhancer);

fn latent_enhancer(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx.select("Want to draw out the latent ability of your equipment?", "", &["Enhance latent ability", "What is latent enhancement?", "Do nothing"]).await? {
            1 => ctx.item_master_enhance(),
            2 => ctx.say_t(131, "Heh... I can awaken the hidden power$R;sleeping inside your weapons and armor.$R;$PBring a 'Potent Stone' that matches the$R;stat you wish to draw out. You'll also$R;need to carry at least 5000 gold$R;before I'll take a look.$R;$PBe warned: once a piece of equipment$R;has its latent ability awakened,$R;it cannot be enhanced this way again.$R;", "Suspicious Latent Equipment Enhancer"),
            _ => Ok(()),
        }
    })
}

// ---- West Acronia Plains: Traveling Cafe Clerk (11000987) ----------------------------------------------------------

const SKY_CAFE_FEE: i64 = 500;

/// Traveling Cafe Clerk (11000987), West Acronia Plains (map 10022000): warps to the Sky Cafe for 500 gold.
pub const TRAVELING_CAFE_CLERK: EventDef =
    event_def(11000987, "Script.M10022000.S11000987", EventKind::Npc, traveling_cafe_clerk);

fn traveling_cafe_clerk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(302, "Welcome~~~ ~ ~ ~ ~ ~ ~~$R;", CLERK)?;
        ctx.say_t(302, "Our shop is the 'Sky Cafe' floating 1000m above Acronia.$R;Entry fee 500G;", CLERK)?;
        if ctx.select("Want to come in?", "", &["Enter", "Don't enter"]).await? != 1 {
            return Ok(());
        }
        let paid = ctx.pc_mut(|pc| {
            let ok = pc.gold() >= SKY_CAFE_FEE;
            if ok {
                pc.set_gold(pc.gold() - SKY_CAFE_FEE);
            }
            ok
        })?;
        if !paid {
            return ctx.say_t(302, "Sorry, you don't have enough money~~~~$R;", CLERK);
        }
        ctx.say_npc_t(0, 131, "Paid 500G.$R;", " ")?;
        ctx.say_t(302, "Mm.$R;One customer!$R;", CLERK)?;
        ctx.warp(20081000, 11, 21)
    })
}

// ---- West Acronia Plains: West Gate Guards (11000129, 11000130) ----------------------------------------------------

/// West Gate Guard (11000129), West Acronia Plains (map 10022000): warns of the mountain region to the west.
pub const WEST_GATE_GUARD_MOUNTAIN: EventDef =
    event_def(11000129, "Script.M10022000.S11000129", EventKind::Npc, west_gate_guard_mountain);

fn west_gate_guard_mountain(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "If you keep heading west along this path,$R;you'll reach a treacherous mountain region.$R;The monsters there are extremely fierce,$R;so don't push your luck!$R;", "West Gate Guard")
    })
}

/// West Gate Guard (11000130), West Acronia Plains (map 10022000): advises waiting before heading west.
pub const WEST_GATE_GUARD_CONTINENT: EventDef =
    event_def(11000130, "Script.M10022000.S11000130", EventKind::Npc, west_gate_guard_continent);

fn west_gate_guard_continent(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "Heading into the 'West of Acronia Continent'?$R;It'd be safer to come back once your strength has grown.$R;", "West Gate Guard")
    })
}

// ---- West Plains Beginner School: Novice Adventurers (11000992, 11000993) ------------------------------------------

const NOVICE: &str = "Beginner Adventurer";

/// Beginner Adventurer (11000992), West Plains Beginner School (map 30091002): tips about dyeing and hair styles.
pub const NOVICE_ADVENTURER_GIRL: EventDef =
    event_def(11000992, "Script.M30091002.S11000992", EventKind::Npc, novice_adventurer_girl);

fn novice_adventurer_girl(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(Beginner02::TalkedToFemaleNovice))? {
            return novice_girl_first_talk(ctx).await;
        }
        ctx.say_t(0, "Oh, hello!$R;$RAre you used to 'Acropolis' now?$R;", NOVICE)
    })
}

/// The first talk: a chat menu that repeats until "No thanks".
async fn novice_girl_first_talk(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Beginner02::TalkedToFemaleNovice, true))?;
    ctx.say_t(0, "Oh, hello!$R;$RIs this your first time in 'Acropolis'?$R;$PI only arrived in 'Acropolis'$R;a little earlier than you.$R;$RMaybe we won't always meet beginners.$R;$PBut here, it's easy to find$R;people around your level to form a party with.$R;So I ended up wandering here too.$R;", NOVICE)?;
    let mut n = ctx
        .select("Want to keep chatting?", "", &["Your clothes are cute!", "How did you do your hair?", "No thanks"])
        .await?;
    while n != 3 {
        match n {
            1 => ctx.say_t(0, "Really? Thank you!$R;$PThis T-shirt was dyed for me by the$R;'Dyeing Shop Lady' in the 'Lower City' of 'Acropolis'.$R;$RIf you bring her a 'Smock (Male)' or 'Smock (Female)',$R;she'll dye it for free.$R;$PShe seems... a bit... fickle!$R;What color she dyes depends on her mood at the time?$R;$RIf you have time when you're in the 'Lower City', go check it out!$R;$PNot sure where the lady is?$R;Check the minimap. The red dots are NPC locations,$R;use that as a reference!$R;", NOVICE)?,
            2 => ctx.say_t(0, "I got this hairstyle at the$R;'Nibelungen Hair Salon' in the 'Upper City' of 'Acropolis'!$R;$PThere's a stylist there who talks in a strange tone,$R;and he cuts hair and designs styles!$R;$POh! This hairstyle is special!$R;It was made using a 'Hair Salon Letter of Introduction'!$R;$ROnly with the letter of introduction$R;will he design a special hairstyle for you.$R;$PHmm? How do you get a 'Hair Salon Letter of Introduction'?$R;$PI smashed wooden boxes on the plains to get a 'Wooden Box',$R;then asked the 'Item Refiner' to open it for me,$R;and that's how I found the letter inside.$R;$RBesides this, there are other ways too!$R;", NOVICE)?,
            _ => {}
        }
        n = ctx
            .select("Want to keep chatting?", "", &["Your clothes are cute", "How did you do your hair?", "No thanks"])
            .await?;
    }
    Ok(())
}

/// Beginner Adventurer (11000993), West Plains Beginner School (map 30091002): talks about Teddy Island.
pub const NOVICE_ADVENTURER_BOY: EventDef =
    event_def(11000993, "Script.M30091002.S11000993", EventKind::Npc, novice_adventurer_boy);

fn novice_adventurer_boy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(Beginner02::TalkedToMaleNovice))? {
            return ctx.say_t(0, "Ah, hello!$R;", NOVICE);
        }
        ctx.pc_mut(|pc| pc.c_mask.set_flag(Beginner02::TalkedToMaleNovice, true))?;
        ctx.say_t(0, "Ah, hello!$R;$RIs this your first time in 'Acropolis' too?$R;$PI also arrived not long ago,$R;so I'm listening to the teacher's explanation!$R;$RJust as the teacher said,$R;for newcomers like us who just arrived in 'Acropolis',$R;it's best to ask the senior adventurers$R;about how to go on adventures.$R;$PIf there's anything you don't know,$R;just ask the teacher!$R;", NOVICE)?;
        if ctx.select("Want to keep chatting?", "", &["Your clothes look great!", "...All right"]).await? == 1 {
            ctx.say_t(0, "Ah, really?$R;Thanks for the compliment!$R;$PI bought this in 'Teddy Island'.$R;$RHmm? ...What's 'Teddy Island'?$R;$PWell... it's hard to believe$R;but in the 'Upper City',$R;a teddy bear started talking to me.$R;$RAfter answering, I felt dazed,$R;and when I woke up I was on an island to the south.$R;$PIt's true! It wasn't a dream!$R;$RI bought these clothes from a merchant on that island!$R;$PI didn't have much money at the time.$R;$RBut I followed the merchant's advice,$R;smashing rocks and bushes scattered across the island,$R;and selling the items I got to the merchant.$R;Made some money that way.$R;$PI took that money back to the city,$R;and was able to buy all kinds of items.$R;", NOVICE)?;
        }
        Ok(())
    })
}

pub static EVENTS: &[EventDef] = &[
    TEACHER_EVENT,
    CAFE_CLERK,
    FARM_FAIRY,
    FOOD_SHOP_GRANNY,
    GIRL,
    MALONEY,
    PARTY_PLAZA_FIRST,
    PARTY_PLAZA_SECOND,
    SIGNPOST_DANGER,
    SIGNPOST_SOUTH,
    LATENT_ENHANCER,
    TRAVELING_CAFE_CLERK,
    WEST_GATE_GUARD_MOUNTAIN,
    WEST_GATE_GUARD_CONTINENT,
    NOVICE_ADVENTURER_GIRL,
    NOVICE_ADVENTURER_BOY,
];
