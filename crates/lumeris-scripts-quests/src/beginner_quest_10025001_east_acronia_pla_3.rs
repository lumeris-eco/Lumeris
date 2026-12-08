//! Beginner quest: the West Army Knights Officer and the Mage Senior on the East Acronia Plains (map 10025001), the
//! Beginner School (map 30091005), the Adventurer Senior's tent (map 30200000), Martha's Airship Garden (map 30201000)
//! and Death in the tutorial's last step (map 31302001).

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::{Beginner01, Beginner02, TutorialStep};

/// Reads one `Beginner_02` flag.
fn has2(ctx: &mut ScriptCtx, f: Beginner02) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| pc.c_mask.test_flag(f))
}

/// Sets one `Beginner_02` flag.
fn set2(ctx: &mut ScriptCtx, f: Beginner02) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(f, true))
}

// ---- East Acronia Plains: West Army Knights Officer (11000968) --------------------------------------------------

const WEST_OFFICER: &str = "West Army Knights Officer";

/// West Army Knights Officer (11000968), East Acronia Plains (map 10025001): the four officers' first pitch, then
/// questions about Mogo Island.
pub const WEST_ARMY_OFFICER: EventDef =
    event_def(11000968, "Script.M10025001.S11000968", EventKind::Npc, west_army_officer);

fn west_army_officer(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !has2(ctx, Beginner02::TalkedToKnightOfficers)? {
            return officers_first_talk(ctx);
        }
        ctx.say_npc_t(11000968, 131, "Interested in our West Army?$R;", WEST_OFFICER)?;
        match ctx.select("Want to ask?", "", &["What's Mogo Island?", "... No thanks"]).await? {
            1 => ctx.say_npc_t(11000968, 131, "It's a mountainous region in the southwest of Acronia continent,$R;rich in Mogo coal!$R;$RThe regularly scheduled Airship Garden$R;can be boarded on 'Warship Island'$R;to the west of Acronia continent,$R;and you can cross the sea on the Airship Garden!$R;$PRiding the Airship Garden on Mogo Island,$R;going further southwest,$R;you can reach the mechanical-era ruins$R;called the 'Tower of Light'!$R;$RI hear adventurers are exploring there now!$R;", WEST_OFFICER),
            2 => ctx.say_npc_t(11000968, 131, "I see...$R;$RIf you want to join the West Army,$R;come to the West Army Knights Officer's Office$R;on the west side of the city anytime!$R;$ROn the west side of the city,$R;the gorgeous yellow building is it.$R;", WEST_OFFICER),
            _ => Ok(()),
        }
    })
}

/// The four knight officers argue over which army the newcomer should join.
fn officers_first_talk(ctx: &mut ScriptCtx) -> ScriptResult {
    set2(ctx, Beginner02::TalkedToKnightOfficers)?;
    ctx.say_npc_t(11000970, 131, "Welcome to Acropolis!$R;", WEST_OFFICER)?;
    ctx.say_npc_t(11000967, 131, "Oh ho! Did you come from the eastern cape??$R;$RIf you join our East Army,$R;you can immediately enter Faist! How about it!?$R;", "East Army Knights Officer")?;
    ctx.say_npc_t(11000970, 131, "Hey, you say Faist,$R;but it's a country with only trees and hills!$R;$PIf you join our North Army,$R;you can freely come and go to Norsen!$R;How about it? Our North Army...$R;", "North Army Knights Officer")?;
    ctx.say_npc_t(11000969, 131, "Isn't Norsen just cold wilderness!?$R;$RCome join our South Army!$R;Einsaus is the warriors' paradise!$R;There are lots of strong enemies,$R;it's a great place to show your strength!$R;", "South Army Knights Officer")?;
    ctx.say_npc_t(11000968, 131, "Einsaus is just hot like a steamer!$R;$RAnd reports of accidents in the dungeons$R;never stop coming!$R;$P...How about it?$R;$RIf you join our West Army,$R;you can freely enter Mogo Island in the west!$R;You can earn money in the coal mine.$R;In the Tower of Light, you can also find$R;ruins of mechanical civilization!$R;", WEST_OFFICER)?;
    ctx.say_npc_t(11000967, 131, "Mogo Island, in one phrase,$R;isn't it just dirt everywhere!$R;", "East Army Knights Officer")?;
    ctx.say_npc_t(11000968, 131, "Ugh...$R;", WEST_OFFICER)?;
    ctx.say_npc_t(0, 0, "Even though I know they don't get along...$R;$Rdo I really have to ask each one separately$R;about the army info?$R;", " ")
}

// ---- East Acronia Plains: Mage Senior (11000950) ----------------------------------------------------------------

const MAGE_MENU: [&str; 6] = [
    "Magic-type features",
    "What's a 'Mage'?",
    "What's an 'Elementalist'?",
    "What's a 'Priest'?",
    "What's a 'Dark Arts User'?",
    "No thanks",
];

/// Mage Senior (11000950), East Acronia Plains (map 10025001): explains the magic-type jobs.
pub const MAGE_SENIOR: EventDef = event_def(11000950, "Script.M10025001.S11000950", EventKind::Npc, mage_senior);

fn mage_senior(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        const MAGE: &str = "Mage Senior";
        ctx.say_npc_t(11000950, 131, "Ah! A beginner?$R;Want to ask us anything?$R;", MAGE)?;
        if ctx.select("Want to ask about magic-type classes?", "", &["Sure", "No thanks"]).await? != 1 {
            return Ok(());
        }
        let mut selection = ctx.select("Which one would you like to hear about?", "", &MAGE_MENU).await?;
        while selection != 6 {
            match selection {
                1 => ctx.say_npc_t(11000950, 131, "Then I'll begin the explanation!$R;$PMagic-type classes use magic skills.$R;$RAttack/Support/Recovery/Revival...$R;different classes use different magic.$R;$PThough some classes$R;can obtain valuable 'Knowledge Skills',$R;their gathering ability is not so high!$R;$RThe amount of luggage they can carry is also small,$R;so it's better to act with companions.$R;", MAGE)?,
                2 => ctx.say_npc_t(11000950, 131, "Let me introduce the 'Mage'!$R;$PThe 'Mage' can use$R;non-elemental magic called 'Newborn Magic'!$R;$PSince it's not affected by elements,$R;it can demonstrate stable power anywhere.$R;$PThere are also many skills that$R;use status ailments to mess with enemies,$R;or support companions.$R;$RThe 'Mage Afterimage' that creates a small clone$R;is not only fun to look at,$R;but also a very convenient skill to use!$R;", MAGE)?,
                3 => ctx.say_npc_t(11000951, 0, "Let me introduce the 'Elementalist'!$R;$PThe 'Elementalist' uses$R;$Rfour types of elemental magic: fire/water/wind/earth!$R;$RLight elemental magic is exclusive to the 'Priest',$R;and dark elemental magic is exclusive to the 'Dark Arts User'.$R;$PElementalists can learn support skills that grant elements,$R;which can power up our team members!$R;$PCasting four types of elemental area magic$R;is really exhilarating!$R;", "Elementalist Senior")?,
                4 => ctx.say_npc_t(11000952, 0, "Let me introduce the 'Priest'!$R;$PThe 'Priest' is a unique light elemental class!$R;$PIt mainly learns recovery/support-type skills!$R;$PFighting alone would be a bit difficult,$R;so it mainly takes on the role of healing companions.$R;$RHaving many spells that can cure status ailments,$R;even one Priest in the party is fine.$R;", "Priest Senior")?,
                5 => ctx.say_npc_t(11000953, 131, "Let me introduce the 'Dark Arts User'!$R;$PThe 'Dark Arts User' is a unique dark elemental class.$R;$RAmong magic types, it's the only one that can use defense skills.$R;Dark Arts Users skillfully use short swords and maces,$R;and they're magic users that can cast advanced magic$R;even at close range.$R;", "Dark Arts User Senior")?,
                _ => {}
            }
            selection = ctx.select("Which one would you like to hear about?", "", &MAGE_MENU).await?;
        }
        Ok(())
    })
}

// ---- Beginner School (30091005): Beginner Guide, Novice Adventurers, Teacher ------------------------------------

const NOVICE: &str = "Novice Adventurer";

/// Beginner Guide (11001013), Beginner School (map 30091005): has nothing to say.
pub const BEGINNER_GUIDE: EventDef = event_def(11001013, "Script.M30091005.S11001013", EventKind::Npc, beginner_guide);

fn beginner_guide(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { Ok(()) })
}

/// Novice Adventurer (11001014), Beginner School (map 30091005): chats about the dye shop and the hair salon.
pub const NOVICE_ADVENTURER_F: EventDef =
    event_def(11001014, "Script.M30091005.S11001014", EventKind::Npc, novice_adventurer_f);

fn novice_adventurer_f(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if has2(ctx, Beginner02::TalkedToFemaleNovice)? {
            return ctx.say_npc_t(11001014, 0, "Oh, hello!$R;$RAre you familiar with 'Acropolis' now?$R;", NOVICE);
        }
        set2(ctx, Beginner02::TalkedToFemaleNovice)?;
        ctx.say_npc_t(11001014, 0, "Oh, hello!$R;$RIs this your first time at 'Acropolis'?$R;$PI just arrived at 'Acropolis'$R;a little before you.$R;$RThough we may not have met as beginners.$R;$PBut here, you can easily find$R;people at similar levels to form parties with.$R;So I ended up coming here without realizing it.$R;", NOVICE)?;
        let mut selection = ctx
            .select("Want to keep chatting?", "", &["Your clothes are cute!", "How did you do your hair?", "No thanks"])
            .await?;
        while selection != 3 {
            match selection {
                1 => ctx.say_npc_t(11001014, 0, "Really? Thank you!$R;$PThis T-shirt was dyed for me by the$R;'Dye Shop Auntie' in 'Lower Town' of 'Acropolis'.$R;$RIf you bring a 'Smock (Male)' or 'Smock (Female)',$R;she'll dye it for you for free.$R;$PSeems like she's... a bit... fickle!$R;What color she dyes depends on her mood at the time.$R;$RIf you have time in 'Lower Town', go check it out!$R;$PIf you don't know where the auntie is,$R;check the mini-map. The red dots are NPC locations,$R;use it as reference!$R;", NOVICE)?,
                2 => ctx.say_npc_t(11001014, 0, "I got this hairdo at 'Nibelungen Hair Salon'$R;in 'Upper Town' of 'Acropolis'!$R;$PThere's a stylist there with a strange way of speaking,$R;and he cuts hair and designs styles!$R;$PAh! This hairstyle is special!$R;It uses a 'Hair Salon Introduction Letter'!$R;$ROnly with the introduction letter$R;will he design a special hairstyle for you.$R;$PHmm? How do you get a 'Hair Salon Introduction Letter'?$R;$PI broke wooden boxes in the plains to get a 'Wooden Box',$R;then asked the 'Item Refiner' to open it.$R;Then I found the introduction letter inside.$R;$RThere should be other ways too!$R;", NOVICE)?,
                _ => {}
            }
            // intentional: the repeated menu drops the "!" of the first option
            selection = ctx
                .select("Want to keep chatting?", "", &["Your clothes are cute", "How did you do your hair?", "No thanks"])
                .await?;
        }
        Ok(())
    })
}

/// Novice Adventurer (11001015), Beginner School (map 30091005): chats about Teddy Island.
pub const NOVICE_ADVENTURER_M: EventDef =
    event_def(11001015, "Script.M30091005.S11001015", EventKind::Npc, novice_adventurer_m);

fn novice_adventurer_m(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if has2(ctx, Beginner02::TalkedToMaleNovice)? {
            return ctx.say_npc_t(11001015, 0, "Ah, hello!$R;", NOVICE);
        }
        set2(ctx, Beginner02::TalkedToMaleNovice)?;
        ctx.say_npc_t(11001015, 0, "Ah, hello!$R;$RIs this also your first time at 'Acropolis'?$R;$PI also just arrived not long ago,$R;so I'm listening to the teacher's explanation!$R;$RJust as the teacher said,$R;we beginners who just came$R;to 'Acropolis',$R;should ask senior adventurers$R;for some adventuring tips.$R;$PIf you have any questions,$R;just ask the teacher, okay?$R;", NOVICE)?;
        if ctx.select("Want to keep chatting?", "", &["Your clothes look great!", "...Alright"]).await? == 1 {
            ctx.say_npc_t(11001015, 0, "Ah, really?$R;Thanks for the compliment!$R;$PI bought this on 'Teddy Island'.$R;$RHmm? ...What's 'Teddy Island'?$R;$PActually... it's hard to believe$R;but in 'Upper Town'$R;a teddy doll spoke to me.$R;$RAfter answering, I went into a daze,$R;and when I woke up I was on a southern island.$R;$PIt's true! Not a dream!$R;$RThese clothes were bought from a merchant on that island!$R;$PI didn't have much money at the time.$R;$RBut I followed the merchant's advice,$R;and from the rocks and grass scattered around the island,$R;I sold the items I obtained to merchants$R;and earned some money.$R;$PI took that money back to the city,$R;and could buy various items.$R;", NOVICE)?;
        }
        Ok(())
    })
}

const TEACHER_ID: u32 = 11001012;
const TEACHER: &str = "Teacher";
const MAIN_PAGE: [&str; 9] = [
    "What should I do at the start?",
    "How to go to Upper Town",
    "Benefits of joining the army?",
    "Which job is better?",
    "How to make lots of money...",
    "How to open a 'Wooden Box'",
    "Jump to questions page",
    "It's hard...go to...",
    "No need",
];
const QUESTIONS_PAGE: [&str; 8] = [
    "I want to make friends...",
    "How to form a party?",
    "What is Knight Order Drill?",
    "I want to raise pets!",
    "I want a marionette",
    "Back to main page",
    "About difficulties...",
    "No need",
];
const TROUBLE_PAGE: [&str; 8] = [
    "Can't use skills",
    "Can't walk because of statues and bulletin boards...",
    "Equipment broke",
    "Pet entered sleep state",
    "Too much luggage to carry",
    "Back to main page",
    "Go to questions page",
    "No need",
];

/// Teacher (11001012), Beginner School (map 30091005): answers beginner questions over three menu pages.
pub const TEACHER_EVENT: EventDef = event_def(TEACHER_ID, "Script.M30091005.S11001012", EventKind::Npc, teacher);

fn teacher(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !has2(ctx, Beginner02::TalkedToTeacher)? {
            set2(ctx, Beginner02::TalkedToTeacher)?;
            return ctx.say_npc_t(TEACHER_ID, 131, "Hello!$R;$RIs this your first time here?$R;$PThis is the 'Beginner School'$R;established to help beginners$R;who arrive in 'Acropolis City'!$R;$PIf you also need help,$R;please come here!$R;", TEACHER);
        }
        ctx.say_npc_t(TEACHER_ID, 131, "Hello!$R;$RIs there something you want to ask?$R;", TEACHER)?;
        let mut selection = ctx.select("What would you like to ask?", "", &MAIN_PAGE).await?;
        while selection != 9 {
            match selection {
                1 => ctx.say_npc_t(TEACHER_ID, 131, "Mm! At the start,$R;doing about 3 'Quests' is good!$R;$RYou can gain experience points and gold!$R;$PAlso chat with people in the city,$R;and visit places you can go...$R;$RThese two points are also very important!$R;$POn the mini-map, 'red dots' are NPC locations,$R;'blue dots' are warp point locations.$R;$RUse them as reference!$R;", TEACHER)?,
                2 => ctx.say_npc_t(TEACHER_ID, 131, "Were you stopped by guards$R;at the entrance to 'Upper Town'?$R;$RYou must find it strange, right?$R;'Acropolis' is a free trade city,$R;but why can't you freely come and go...$R;$P...Go ask the 'Know-it-all'$R;in 'Lower Town'>$R;$RHe'll tell you$R;how to get the 'Acropolis Pass'.$R;", TEACHER)?,
                3 => ctx.say_npc_t(TEACHER_ID, 131, "You mean the 'Acronia Mixed Knight Order'?$R;Were you recruited at the 'Knight Order Palace'?$R;$RHmm... about the benefits,$R;I should say...$R;you can freely enter and exit the country your army belongs to?$R;$PBesides that,$R;you can also do special army 'Quests'.$R;In your home country,$R;there are also army-only special shops!$R;$PEven for 'Knight Order Drills',$R;your home army and other armies aren't barred from joining,$R;and you won't be unable to enter other countries,$R;so don't worry!$R;$PAs for drawbacks... hmm...$R;$RSome city residents$R;don't really like the 'Acronia Mixed Knight Order'!$R;", TEACHER)?,
                4 => ctx.say_npc_t(TEACHER_ID, 131, "If you haven't decided on a job yet...$R;$RAt the start,$R;choose the warrior-class$R;'Swordsman' or 'Knight'!$R;It's easier to adapt to the environment.$R;", TEACHER)?,
                5 => ctx.say_npc_t(TEACHER_ID, 131, "You finished 3 'Quests' so quickly?$R;Hehe!$R;$RFirst break the 'Wooden Boxes' on$R;the East, South, West, North plains of 'Acropolis'!$R;$PWhen you break the boxes, you'll get 'Wooden Boxes'!$R;Anything you can sell to merchants for high prices$R;must be a good thing!$R;", TEACHER)?,
                6 => ctx.say_npc_t(TEACHER_ID, 131, "Maybe you haven't seen a 'Wooden Box' yet?$R;$RBut 'Treasure Box' and 'Container'$R;also contain various items!$R;$PIf you ask the 'Item Refiner' for help,$R;he'll open the box for you.$R;$RWalk a bit toward the city,$R;and you should see someone wearing glasses,$R;looking like a craftsman.$R;$PIn 'Wooden Boxes', 'Treasure Boxes',$R;and 'Containers',$R;occasionally there are very precious items!$R;$PThough you don't know the value of the items inside yet?$R;$ROnce you know the value of items you might get,$R;don't sell the 'Wooden Box',$R;asking the refiner to open it might be better!$R;", TEACHER)?,
                7 => return questions_page(ctx).await,
                8 => return trouble_page(ctx).await,
                _ => {}
            }
            selection = ctx.select("What would you like to ask?", "", &MAIN_PAGE).await?;
        }
        Ok(())
    })
}

/// The Teacher's questions page; "Back to main page" ends the talk.
fn questions_page(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let mut selection = ctx.select("What would you like to ask?", "", &QUESTIONS_PAGE).await?;
        while selection != 6 {
            match selection {
                1 => ctx.say_npc_t(TEACHER_ID, 131, "Don't be shy, speak with peace of mind!$R;$PThat said, it does take courage, doesn't it?$R;$PIf you're afraid to talk to people,$R;I can introduce you to a function!$R;$RYou can try using the$R;'Bulletin Board' and 'Advertisement Directory'!$R;$P'Bulletin Boards' are in 'Upper Town'$R;and various places.$R;$RIf you write friend recruitment$R;or post questions on the bulletin board,$R;others will kindly answer you!$R;$PAs for the 'Advertisement Directory',$R;right-click yourself with the mouse to display the menu,$R;select 'Advertisement Directory' from the menu.$R;$PThe advertisement directory window will appear,$R;select 'Recruitment Ad Login',$R;and input what you want to say.$R;", TEACHER)?,
                2 => ctx.say_npc_t(TEACHER_ID, 131, "If you want to invite someone to your party,$R;right-click them with the mouse,$R;and select 'Invite to Party'!$R;$RThe other person will see an invitation window,$R;and if you suddenly invite them, you'll startle them.$R;So before inviting,$R;first chat with them and get permission,$R;then invite!$R;$PAs long as they accept the invitation,$R;you two form a party!$R;$RAt this time, the one who sent the invitation$R;becomes the 'Party Leader'.$R;So, you'll probably be the leader, right?$R;$PThe leader can$R;'Change Party Name' and 'Disband Party'!$R;$PIf you receive an invitation,$R;you become a 'Party Member'.$R;$PWhen you don't want to party,$R;you can 'Leave Party'!$R;$RNo matter which side,$R;if you want to join a party, just click yourself,$R;and select from the menu.$R;", TEACHER)?,
                3 => ctx.say_npc_t(TEACHER_ID, 131, "Did you hear the broadcast?$R;$RThe 'Knight Order Drill'$R;simply put,$R;is when players are divided into East, South, West, North armies,$R;for a simulated battle.$R;$PWhether you joined a knight order or not,$R;you can choose any of the East, South, West, North 4 groups$R;to participate!$R;$PEquipment durability won't decrease,$R;death isn't punished,$R;so don't worry, go play!$R;$PIn 'Lower Town' of 'Acropolis'$R;to the north there's a 'Fortune Telling Shop'!$R;$RIn front of the warp point on the right of the 'Fortune Telling Shop',$R;they're accepting registrations!$R;$RNext time you hear the broadcast, go check it out!$R;", TEACHER)?,
                4 => ctx.say_npc_t(TEACHER_ID, 131, "Hmm, there are many kinds of pets...$R;$RBut buying from a 'Player Shop'$R;is the easiest.$R;$PIf you want to buy at a shop,$R;go to the 'Pet Shop' in 'East Cape'.$R;$PThey sell little dogs there!$R;Some pets are also very rare.$R;$RIf you see someone on the road$R;with the type of pet you like,$R;go ask them how to get the pet!$R;", TEACHER)?,
                5 => ctx.say_npc_t(TEACHER_ID, 131, "I heard in 'Upper Town' of 'Acropolis'$R;there's a girl distributing marionettes...$R;$PSeems she's called... Elena?$R;I heard she's a cute Taitania girl,$R;$Rgo check her out next time!$R;", TEACHER)?,
                7 => return trouble_page(ctx).await,
                8 => return Ok(()),
                _ => {}
            }
            selection = ctx.select("What would you like to ask?", "", &QUESTIONS_PAGE).await?;
        }
        Ok(())
    })
}

/// The Teacher's difficulties page; "Back to main page" ends the talk.
fn trouble_page(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let mut selection = ctx.select("What would you like to ask?", "", &TROUBLE_PAGE).await?;
        while selection != 6 {
            match selection {
                1 => ctx.say_npc_t(TEACHER_ID, 131, "Can't use skills?$R;$RThere are three possible reasons.$R;$PFirst,$R;the MP or SP needed to use the skill is insufficient.$R;$PSecond,$R;you don't meet the skill's 'usage requirements'.$R;$RFor example, without even a weapon,$R;trying to use a skill like 'Whirlwind Sword',$R;is of course impossible!$R;$PFinally, third,$R;you don't have the 'catalyst item' required for using the skill.$R;$RAmong skills, some require$R;a 'catalyst item' each time they're used.$R;Among 'catalyst items',$R;there are several kinds like 'poison' and 'time bomb'.$R;$PRegarding 'usage requirements' or 'catalyst items',$R;if you right-click the skill icon,$R;the 'Skill Window' has explanations,$R;if you have time, take a look!$R;", TEACHER)?,
                2 => ctx.say_npc_t(TEACHER_ID, 131, "Ah...!$R;There are especially many statues and bulletin boards$R;in 'Acronia East Plains',$R;so it's very hard to walk.$R;$PAt this time, in the third item of system settings,$R;set 'Statue Display' to 'Don't Show'.$R;$PAlso set bulletin boards to don't show,$R;or use the mouse to set other people's bulletin boards,$R;or whether to display ads.$R;$POr if you set pet talking to$R;not display in records, etc.$R;$RSet according to your preferences!$R;", TEACHER)?,
                3 => ctx.say_npc_t(TEACHER_ID, 131, "When equipment durability drops to 0,$R;the icon becomes semi-transparent and can't be equipped.$R;$RThat means the item is 'broken'.$R;$PBut it doesn't mean$R;you can never use that item again.$R;Because the item is 'broken',$R;just repair it with a 'Repair Tool'.$R;$PDifferent equipment$R;uses different 'Repair Tools'.$R;$RAnd based on 'Equipment Grade',$R;they're divided into 'Gold', 'Silver', 'Bronze',$R;be careful not to make mistakes!$R;$PIn the equipment's 'Item Info' window,$R;the 'Details' explains$R;the name of the repair tool that can fix the item,$R;please confirm!$R;", TEACHER)?,
                4 => ctx.say_npc_t(TEACHER_ID, 131, "What... if the pet's icon$R;becomes semi-transparent,$R;you can't take it out?$R;$RDon't worry, that doesn't mean the pet died.$R;$RIt's just that 'Affection' dropped to 0!$R;$PWhen affection drops to 0,$R;the pet enters 'Hibernation' state!$R;$RAs long as you restore affection,$R;you can adventure together as before.$R;$PTo restore affection,$R;feed the pet 'Four Leaf Clover Candy' or$R;'Four Leaf Clover Bean'!$R;$RAfter double-clicking the item,$R;select the pet.$R;$POr you can restore pet affection$R;by getting it examined at the 'Pet Doctor'.$R;", TEACHER)?,
                5 => ctx.say_npc_t(TEACHER_ID, 131, "'Weight' and 'Volume'$R;always feel insufficient.$R;$R'Weight' and 'Volume'$R;are determined by job and race!$R;$PWhen items to carry$R;exceed the limit,$R;$Requip a 'Backpack'$R;or bring a 'Pet' that can carry cargo,$R;and you'll be fine.$R;$PAmong jobs there are also those that can use 'Skills'$R;to carry large amounts of luggage!$R;$PAlso, are you using the 'Warehouse'?$R;$RWhen talking to merchants,$R;you can ask them to help you use a personal warehouse$R;to store items!$R;", TEACHER)?,
                7 => return questions_page(ctx).await,
                8 => return Ok(()),
                _ => {}
            }
            selection = ctx.select("What would you like to ask?", "", &TROUBLE_PAGE).await?;
        }
        Ok(())
    })
}

// ---- Tent (30200000): Adventurer Senior (11000958) --------------------------------------------------------------

const SENIOR_ID: u32 = 11000958;
const SENIOR: &str = "Adventurer Senior";
const SENIOR_MENU: [&str; 3] = ["What's wrong?", "What is this place?", "Go outside"];

/// Adventurer Senior (11000958), Tent (map 30200000): explains tents and durability, and hands out three potions
/// once.
pub const ADVENTURER_SENIOR_TENT: EventDef =
    event_def(SENIOR_ID, "Script.M30200000.S11000958", EventKind::Npc, adventurer_senior_tent);

fn adventurer_senior_tent(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !has2(ctx, Beginner02::TalkedToSeniorAdventurer)? {
            set2(ctx, Beginner02::TalkedToSeniorAdventurer)?;
            ctx.say_npc_t(SENIOR_ID, 131, "Phew... shall I go out and take a look?$R;$RAhh, the durability is very low...$R;Squeak...$R;", SENIOR)?;
            ctx.say_npc_t(SENIOR_ID, 131, "...Ah!!$R;", SENIOR)?;
            ctx.say_npc_t(SENIOR_ID, 131, "Beginner!?$R;$RAnything you want to ask me?$R;", SENIOR)?;
        } else {
            ctx.say_npc_t(SENIOR_ID, 131, "...Ah!!$R;", SENIOR)?;
            ctx.say_npc_t(SENIOR_ID, 131, "Beginner!?$R;$RWant to hear it again?$R;", SENIOR)?;
        }

        let mut selection = ctx.select("What do you want to ask?", "", &SENIOR_MENU).await?;
        while selection != 3 {
            match selection {
                1 => ctx.say_npc_t(SENIOR_ID, 131, "Ah... that?$R;To show beginners the 'Tent',$R;I happily set up the 'Tent'.$R;$RBut I didn't expect 'Durability'...$R;$PAh, sorry, sorry!!$R;$RYou probably don't know$R;what 'Tent' or 'Durability' is, right?$R;$PA so-called 'Tent'.$R;$RIf you have a 'Tent' and$R;the 'Camp' skill,$R;you can create a safe space!$R;$RWhen entering a dungeon,$R;it's a temporary shelter...$R;you could say.$R;$P'Durability' refers to the lifespan of an item.$R;$RWhen an item's 'Durability' drops to 0,$R;it becomes 'Junk' and can no longer be used.$R;$PSome items, once they break,$R;cannot be repaired.$R;$RIt should be noted$R;in the item description.$R;Better check before using!$R;$PThe 'Tent' is also an item that can't be repaired.$R;$RBecause the 'Camp' skill needs it,$R;but tents are quite rare,$R;getting one... is a bit difficult!$R;$PIf I go out, I have to put away the 'Tent',$R;and just packing it up may reduce 'Durability'!$R;$REvery time you use a 'Tent',$R;the 'Durability' may drop.$R;$PSo I'm worried about whether to go out...$R;$RLeaving me alone here would work.$R;", SENIOR)?,
                2 => ctx.say_npc_t(SENIOR_ID, 131, "This is the inside of the 'Tent'$R;you saw outside just now.$PInside the 'Tent',$R;just like in a village,$R;stamina recovers naturally!$R;$RWhen traveling and wanting a rest,$R;it's really great!$R;$PAlthough you need the 'Camp' skill,$R;as long as you're production-type,$R;anyone can learn it!$R;", SENIOR)?,
                _ => {}
            }
            selection = ctx.select("What do you want to ask?", "", &SENIOR_MENU).await?;
        }

        // The potion flag is read after the last menu, in the same segment as the gift.
        if has2(ctx, Beginner02::GotPotions)? {
            return ctx.say_npc_t(SENIOR_ID, 131, "Is... is that so?$R;$RSorry for bothering you!$R;", SENIOR);
        }
        ctx.say_npc_t(SENIOR_ID, 131, "Is... is that so?$R;$RSorry for bothering you!$R;If you don't mind, here, take this?", SENIOR)?;
        ctx.play_sound(2040, false, 100, 50)?;
        for item in [10000103, 10000102, 10000108] {
            // gift: Life, Magic and Stamina Potion, once, guarded by GotPotions set right after
            ctx.give_item(item, 1, 0, 0)?;
        }
        set2(ctx, Beginner02::GotPotions)?;
        ctx.say_npc_t(0, 0, "Obtained 'Life Potion',$R;'Magic Potion',$R;'Stamina Potion'!$R;", " ")?;
        ctx.say_npc_t(SENIOR_ID, 131, "The potions I just gave you$R;all have different recovery effects!$R;'Life Potion' is for restoring HP,$R;'Magic Potion' is for restoring MP,$R;'Stamina Potion' is for restoring SP.$R;$PIf you want to check what effects they have,$R;right-click the icon$R;to see the related description.", SENIOR)
    })
}

// ---- Airship Garden (30201000): Helm and Martha -----------------------------------------------------------------

const MARTHA_ID: u32 = 11000938;
const MARTHA: &str = "Martha";
const GARDEN_TEXT: &str = "$RGathering parts is a bit difficult...$R;$POh right!$R;$RThere's a craftsman in a village, try to find him,$R;he's a really nice person,$R;and gives out parts for free every week!$R;$PI heard he's somewhere in the south...$R;$PThe Airship Garden!$R;$RIn the world of ECO,$R;is a very important means of transportation!$R;$PTo go to 'Mogo Island'$R;you must ride an Airship Garden!$R;$RThe airways are managed by armies and guilds.$R;$POrdinary people's Airship Gardens$R;can only be used as houses and gardens!$R;$ROnce the house is built, you can decorate it however you like!$R;You can let friends in,$R;or specify certain people to enter,$R;or choose not to open it.$R;$PEveryone according to their preferences,$R;can show a unique style!$R;$RAlso,$R;the Airship Garden can only land at designated locations!$R;$RIt can only land at airship-only 'Airports'!$R;$PActually, landing here isn't allowed.$R;$RWe made an exception just to show you!$R;$PWant to go inside the house?$R;$RWhen you want to go to the next stage,$R;just let me know!$R;";

/// Helm (11000975), Airship Garden (map 30201000): Martha explains the helm.
pub const HELM: EventDef = event_def(11000975, "Script.M30201000.S11000975", EventKind::Npc, helm);

fn helm(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(MARTHA_ID, 131, "That's the Airship Garden's 'Helm'!$R;$RUsed for landing the Airship Garden,$R;or modifying it.$R;$RDon't worry,$R;no one besides me will operate it.$R;", MARTHA)
    })
}

/// Martha (11000938), Airship Garden (map 30201000): introduces the Airship Garden, hands out a cookie and juice
/// once, and flies the beginner to the East Acronia Plains.
pub const MARTHA_GARDEN: EventDef = event_def(MARTHA_ID, "Script.M30201000.S11000938", EventKind::Npc, martha);

fn martha(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (talked, found) = ctx.pc_mut(|pc| {
            (pc.c_mask.test_flag(Beginner01::TalkedToMarsha), pc.c_mask.test_flag(Beginner01::FoundItemsUnderBed))
        })?;
        if !talked {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Beginner01::TalkedToMarsha, true))?;
            return ctx.say_npc_t(MARTHA_ID, 131, &format!("Welcome to the Airship Garden!$R;$PThe Airship Garden is a flying home and garden!$R;$RIn the world of ECO,$R;you can have your own house and garden.$R;$PThe Airship Garden is built by craftsmen of 'Tonka'.$R;{GARDEN_TEXT}"), MARTHA);
        }

        if !has2(ctx, Beginner02::GotCookiesAndJuice)? {
            ctx.say_npc_t(MARTHA_ID, 131, "Cookies are ready here!$R;Eat and rest a bit!$R;", MARTHA)?;
            ctx.play_sound(2040, false, 100, 50)?;
            for item in [10009450, 10001600] {
                // gift: a cookie and a juice, once, guarded by GotCookiesAndJuice set right after
                ctx.give_item(item, 1, 0, 0)?;
            }
            set2(ctx, Beginner02::GotCookiesAndJuice)?;
            ctx.say_npc_t(0, 131, "Obtained 'Chipped Chocolate Cookie' and 'Juice'!$R;", " ")?;
        }
        if found {
            ctx.show_effect_on(MARTHA_ID, 4520)?;
            ctx.wait(990)?;
            ctx.say_npc_t(MARTHA_ID, 131, "Aaah!!$R;$RIs this a 'Failed Synthesis Item'??$R;Where did this come from?$R;$RWhat? Flying Mouse found it?$R;$PSigh...$R;$PSince it was found, can't be helped.$R;$RCooking or synthesis sometimes fails!$R;What's produced then... is a 'Failed Synthesis Item'!$R;", MARTHA)?;
            ctx.show_effect_on(MARTHA_ID, 4507)?;
            ctx.wait(990)?;
            ctx.say_npc_t(MARTHA_ID, 131, "It doesn't fail often,$R;just very~~~ rarely!!$R;", MARTHA)?;
            ctx.say_npc_t(MARTHA_ID, 134, "Sob...$R;$RI was going to take it to the antique shop later.$R;$PSo, going to the next stage now?$R;", MARTHA)?;
        }

        match ctx
            .select(
                "Go to the next stage?",
                "",
                &["Go to the next stage", "Tell me about the Airship Garden again", "Rest a bit more"],
            )
            .await?
        {
            1 => {
                ctx.say_npc_t(MARTHA_ID, 131, "Then let's go now!$R;$PHowever......$R;$RFrom that place earlier to the city,$R;it takes some time!$R;$PSo I'll use the Airship Garden$R;to take you there!$R;$PUsing the Airship Garden isn't really allowed.$R;$RBut helping a beginner should be fine!$R;$PNow let's depart!$R;", MARTHA)?;
                ctx.play_sound(2438, false, 100, 50)?;
                ctx.wait(1980)?;
                let x = ctx.random(171, 174)? as u8;
                let y = ctx.random(100, 103)? as u8;
                ctx.warp(10025001, x, y)
            }
            2 => ctx.say_npc_t(MARTHA_ID, 131, &format!("The Airship Garden is built by craftsmen of 'Tonka'!$R;{GARDEN_TEXT}"), MARTHA),
            _ => Ok(()),
        }
    })
}

// ---- Tutorial: Death (18002081) ---------------------------------------------------------------------------------

const DEATH: &str = "Death";

/// Death (18002081), tutorial (map 31302001): the last tutorial step; sends the beginner to level Tiny Zero, then
/// hands out Death's Scythe once and marks the tutorial finished.
pub const DEATH_ALMA: EventDef = event_def(18002081, "Script.M31302001.S18002081", EventKind::Npc, death_alma);

fn death_alma(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (done, sub_step) =
            ctx.pc_mut(|pc| (pc.c_mask.test_flag(TutorialStep::Step12Done), pc.c_int["Tutorial_SubStep"]))?;
        if done {
            return ctx.say_t(131, "You've completed your training!$R;$RThe world awaits you, adventurer!$R;", DEATH);
        }

        if sub_step >= 2 {
            ctx.say_t(131, "Your Tiny Zero has reached$R;Level 50!$R;$RImpressive!$R;$PNow it's time for it to evolve...$R;", DEATH)?;
            ctx.say_t(131, "Your Tiny Zero is transforming$R;into Tiny Zero Alma!$R;", DEATH)?;
            ctx.fade(0, 0)?;
            ctx.fade(1, 0)?;
            ctx.say_npc_t(0, 0, "Tiny Zero has evolved into$R;Tiny Zero Alma!$R;", " ")?;
            // gift: Death's Scythe, once, guarded by Step12Done set in this segment
            ctx.give_item(10063709, 1, 0, 0)?;
            ctx.say_npc_t(0, 0, "Received Death's Scythe!$R;", " ")?;
            ctx.say_t(131, "This scythe is a symbol of$R;your growth as an adventurer.$R;$PYou've completed all 12 steps$R;of the tutorial!$R;", DEATH)?;
            ctx.say_t(131, "Teacher Amis is very proud of you.$R;$PGo speak with her one last time$R;at the Sky Garden.$R;$RThen... go forth and explore$R;the world!$R;", DEATH)?;
            ctx.pc_mut(|pc| {
                pc.c_mask.set_flag(TutorialStep::Step12Done, true);
                pc.c_int["Tutorial_SubStep"] = 0;
            })?;
            return ctx.navigate(0, 0);
        }

        ctx.say_t(131, "Hello, adventurer.$R;$RI am Death.$R;$PTeacher Amis sent you for$R;the final step of your training.$R;", DEATH)?;
        ctx.say_t(131, "Your Tiny Zero has grown$R;alongside you throughout$R;your journey.$R;$PNow it's time for it to$R;reach its full potential.$R;", DEATH)?;
        ctx.say_t(131, "Level your Tiny Zero to$R;Level 50 or higher.$R;$PThen come back to me.$R;$PIt will be a momentous occasion.$R;", DEATH)?;
        if ctx.select("Understood?", "", &["I'll do it!", "How do I level my Tiny Zero?"]).await? == 2 {
            ctx.say_t(131, "Your Tiny Zero gains experience$R;as you battle monsters.$R;$PJust keep fighting and$R;it will grow stronger!$R;", DEATH)?;
        }
        ctx.pc_mut(|pc| pc.c_int["Tutorial_SubStep"] = 2)?;
        ctx.navigate(0, 0)
    })
}

pub static EVENTS: &[EventDef] = &[
    WEST_ARMY_OFFICER,
    MAGE_SENIOR,
    BEGINNER_GUIDE,
    NOVICE_ADVENTURER_F,
    NOVICE_ADVENTURER_M,
    TEACHER_EVENT,
    ADVENTURER_SENIOR_TENT,
    HELM,
    MARTHA_GARDEN,
    DEATH_ALMA,
];
