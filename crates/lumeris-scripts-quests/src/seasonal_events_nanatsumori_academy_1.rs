//! Nanatsumori Academy, Mansion Entrance (map 30091007): Krim, who walks the PC through the academy's mystery up to
//! the "Fragment of Calamity" quest and the uniform reward, and the exit.

use futures::future::BoxFuture;
use lumeris_db::data::gd;
use lumeris_db::global::PcGender;
use lumeris_db::quest::QUEST_STATUS_COMPLETED;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::Nanatumori;

const KRIM: &str = "Krim";
const CALLED_BEYOND: &str = "……$R;$PIt seems we're being called$R;from even further beyond$R;the attic where the nest of$R;the \"Fragment of Calamity\" was……$R;$PA side path along the passage, huh.$R;Come to think of it, there was a$R;place where wind seemed to flow.$R;Maybe around there?$R;Anyway, let's try going to the area above the ceiling.$R;";
const DEFEAT_FRAGMENT: &str = "Now then, let's defeat the$R;\"Fragment of Calamity\" that$R;is capturing the souls of$R;this school and the students.$R;The nest is probably at the$R;back of the hallway.$R;$PAs befits an adventurer,$R;let me give you a quest.$R;$PAre you ready?$R;";
const CHECK_BASEMENT: &str = "Did you check the basement?$R;$PFirst, I want to confirm$R;Mishia is safe.$R;$PSolving this school's mystery$R;comes after that……$R;";
const RECEIVED_UNIFORM: &str = "Received the uniform of$R;\"Nanatsumori Academy\"!$R;";
const REPAY_DEBT: &str = "I think this school will$R;eventually disappear too,$R;but until then, I'll be$R;removing the remnants of the$R;\"Fragment of Calamity\".$R;$PIf you have time,$R;please help again.$R;$PYou really helped this time.$R;Someday I'll repay this debt.$R;";
const SEE_MISHIA: &str = "Right, Mishia also said$R;she wanted to give$R;you something,$R;so please go see her.$R;";
const STRANGE_INVITATION: &str = "But, it's strange that we$R;received an alumni reunion invitation.$R;$PBecause……$R;$PBesides Mishia and me,$R;no one else……$R;";

/// Uniforms by menu choice: (male, other).
const SAME_TYPE: (u32, u32) = (60114100, 60114200);
const COLOR_VARIANT: (u32, u32) = (60114150, 60114250);
/// The "Fragment of Calamity" quest group.
const FRAGMENT_QUEST: u32 = 62;

fn test(ctx: &mut ScriptCtx, f: Nanatumori) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| pc.c_mask.test_flag(f))
}

fn set(ctx: &mut ScriptCtx, f: Nanatumori) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(f, true))
}

// ---- Mansion Entrance: Krim (18000201) ------------------------------------------------------------------------------

/// Krim (18000201), Nanatsumori Academy Mansion Entrance (map 30091007): story guide of the academy mystery, the
/// "Fragment of Calamity" quest and the one-time academy uniform.
pub const CRIM: EventDef = event_def(18000201, "Script.M30091007.S18000201", EventKind::Npc, crim);

fn crim(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if test(ctx, Nanatumori::GotItem)? {
            ctx.say_t(131, "It's you.$R;School is$R;a wonderful thing.$R;$PI feel an incredibly$R;nostalgic feeling……$R;", KRIM)?;
            ctx.say_t(131, "Right, if you don't mind,$R;would you help me$R;exterminate the remnants$R;of the \"Fragment of Calamity\"$R;for a bit?$R;$PIt doesn't have much meaning anymore,$R;but I want to clean up$R;this school to the very end.$R;$PYou'll get some experience$R;as an adventurer too,$R;I think.$R;……Hehehe.$R;", KRIM)?;
            if ctx.select("What to do?", "", &["Help", "Don't"]).await? == 1 {
                return Ok(());
            }
            return ctx.say_t(131, "I see……$R;If you ever feel like$R;helping again,$R;tell me anytime.$R;", KRIM);
        }
        if test(ctx, Nanatumori::Finished)? {
            return uniform(ctx).await;
        }
        if test(ctx, Nanatumori::TaskCompleted)? {
            ctx.say_t(131, "Saya seems to be$R;calling for us.$R;$PLet's go.$R;$RGo on ahead$R;without me.$R;$RI'll bring$R;Mishia along.$R;", KRIM)?;
            return ctx.say_npc_t(0, 131, CALLED_BEYOND, " ");
        }
        if test(ctx, Nanatumori::TaskAccepted)? {
            return fragment_quest(ctx).await;
        }
        if test(ctx, Nanatumori::GhostTalk4)? {
            return fragment_story(ctx);
        }
        if test(ctx, Nanatumori::GhostTalk3)? {
            ctx.say_t(131, "About this school's$R;dead-end hallway……$R;$PI've actually heard talk that$R;it connects to another room.$R;$PMaybe there's something$R;there……$R;", KRIM)?;
            return ctx.say_npc_t(0, 131, "……$R;$PKrim's complexion is bad……$R;Let's do something quickly.$R;", " ");
        }
        if test(ctx, Nanatumori::TalkedToCrim2)? {
            return Ok(());
        }
        if test(ctx, Nanatumori::GhostAppeared)? {
            return ghost_appeared(ctx).await;
        }
        if test(ctx, Nanatumori::TalkedToMessia2)? {
            ctx.say_t(131, "Things seem to be getting$R;rather strange.$R;$P……All we can do is$R;gather information.$R;$PI feel like there was$R;something at the back of$R;the hallway too,$R;but I can't recall……$R;", KRIM)?;
            return set(ctx, Nanatumori::Corridor3);
        }
        if test(ctx, Nanatumori::Corridor2)? {
            ctx.say_t(131, "What is this phenomenon$R;anyway……$R;$PNo matter how much I think,$R;I can't find an answer.$R;$PThat's right.$R;Would you like to$R;hear that story$R;from earlier again?$R;$PIt might serve as$R;some sort of reference.$R;", KRIM)?;
            if ctx.select("What to do?", "", &["Listen", "Don't"]).await? == 1 {
                return sister_story(ctx);
            }
            return ctx.say_t(131, "I see……$R;If you find anything out,$R;please tell me.$R;", KRIM);
        }
        if test(ctx, Nanatumori::TalkedToCrim1)? {
            return Ok(());
        }
        if test(ctx, Nanatumori::TalkedToMessia1)? {
            return found_mishia(ctx);
        }
        if test(ctx, Nanatumori::BasementVisited)? {
            return ctx.say_t(131, CHECK_BASEMENT, KRIM);
        }
        if test(ctx, Nanatumori::Aquarium1)? {
            return basement_hint(ctx);
        }
        first_meeting(ctx).await
    })
}

/// The uniform reward: one academy uniform per PC, the cut chosen from the menu.
async fn uniform(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "You really helped this time.$R;The presence of the$R;students has completely$R;vanished from this school.$R;$PThough remnants of the$R;\"Fragment of Calamity\"$R;still appear a bit,$R;I think we can say$R;this school has been protected.$R;$RAnd I got to meet Saya too.$R;", KRIM)?;
    ctx.say_npc_t(0, 131, "Krim showed a slightly$R;lonely smile.$R;", " ")?;
    ctx.say_t(131, "Right……$R;$PLet me give you this.$R;It's the uniform of \"Nanatsumori Academy\".$R;$PAh, don't worry.$R;It's brand new.$R;Take good care of it.$R;", KRIM)?;
    ctx.say_t(131, "Same type as Saya was wearing,$R;or the variant in male/female colors,$R;which would you prefer?$R;", KRIM)?;
    let (male, other) = match ctx.select("Which one?", "", &["Same type", "Color variant"]).await? {
        1 => SAME_TYPE,
        2 => COLOR_VARIANT,
        _ => return Ok(()),
    };
    // security: the reward flag is read again after the menu; a uniform already taken ends the dialog
    if test(ctx, Nanatumori::GotItem)? {
        return Ok(());
    }
    ctx.play_sound(4004, false, 100, 50)?;
    ctx.say_npc_t(0, 131, RECEIVED_UNIFORM, " ")?;
    ctx.say_t(131, REPAY_DEBT, KRIM)?;
    let item = if ctx.pc_mut(|pc| pc.gender)? == PcGender::Male { male } else { other };
    // gift: one uniform per PC; `Nanatumori::GotItem` set in the same segment blocks a second one
    ctx.give_item(item, 1, 0, 0)?;
    ctx.say_t(131, SEE_MISHIA, KRIM)?;
    set(ctx, Nanatumori::GotItem)
}

/// The quest report, then the quest offer.
async fn fragment_quest(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.pc_mut(|pc| pc.quest.is_some())? {
        ctx.say_t(131, DEFEAT_FRAGMENT, KRIM)?;
        if ctx.select("Report the quest?", "", &["Report", "Don't report"]).await? == 1
            // security: only the fragment quest's completion counts as the report
            && ctx.pc_mut(|pc| {
                pc.quest.as_ref().is_some_and(|q| {
                    q.status == QUEST_STATUS_COMPLETED
                        && gd().quests.get(q.id).is_some_and(|i| i.group_id == FRAGMENT_QUEST)
                })
            })?
        {
            ctx.play_sound(4004, false, 100, 50)?;
            ctx.say_t(131, "Thank you!$R;With this, we should have$R;almost completely succeeded$R;in extermination.$R;$PThe \"Fragment of Calamity\"$R;may still appear after this,$R;but it shouldn't devour$R;the space anymore.$R;", KRIM)?;
            ctx.play_sound(3503, false, 100, 50)?;
            ctx.say_t(131, "……Hm?$R;", KRIM)?;
            ctx.say_npc_t(0, 131, "From somewhere,$R;a calling voice can be heard……$R;", " ")?;
            ctx.say_t(131, "This is……$R;Saya……?$R;$PIt seems she's calling$R;for us.$R;", KRIM)?;
            ctx.say_t(131, "From above the ceiling, you can reach the attic.$R;It might be a bit hard to find,$R;but in the passage above the ceiling,$R;there should be a side path leading$R;to the attic. The entrance is at$R;the dead end of the side path.$R;", KRIM)?;
            ctx.say_npc_t(0, 131, CALLED_BEYOND, " ")?;
            set(ctx, Nanatumori::TaskCompleted)?;
        }
    }
    ctx.say_t(131, DEFEAT_FRAGMENT, KRIM)?;
    if ctx.select("Take the quest?", "", &["Accept", "Don't"]).await? == 1 {
        ctx.handle_quest(FRAGMENT_QUEST).await?;
    }
    Ok(())
}

/// Krim recalls Saya and names the "Fragment of Calamity"; the quest step opens.
fn fragment_story(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "I see……$R;$P……$R;$PI remember Saya.$R;", KRIM)?;
    ctx.say_t(131, "At first I thought she was a strange one.$R;She always seemed to be worrying$R;about me, who skipped class.$R;$PThat sketchbook in the$R;art room……$R;$PWas indeed something$R;I drew myself.$R;$PThat may have been the first time$R;I felt like doing something$R;of my own accord.$R;$PWhen the art$R;assignment came out,$R;I asked Saya to be$R;my model.$R;$PShe had a strange expression,$R;as if surprised, or angry,$R;as if mysterious……$R;$PEventually she smiled brightly$R;and accepted.$R;", KRIM)?;
    ctx.say_t(131, "However, before I could$R;finish drawing it,$R;that incident happened.$R;$P……$R;$PSo $DH\"Calamity\"$CD$R;was the cause.$R;", KRIM)?;
    ctx.say_t(131, "……$R;Red, with a dangerous presence……$R;$PAnd the school's soul said$R;it would seal them in space, right?$R;", KRIM)?;
    ctx.say_t(131, "Red, dangerous,$R;and seals them in space……$R;$P……$R;I've also looked into that$R;disaster quite a bit……$R;", KRIM)?;
    ctx.say_t(131, "Now that I think about it,$R;it might be the$R;$DH\"Fragment of Calamity\"$CD,$R;which is observed only$R;once every few decades.$R;", KRIM)?;
    ctx.play_sound(2554, false, 100, 50)?;
    ctx.say_npc_t(0, 131, "Fragment of Calamity?$R;", " ")?;
    ctx.say_t(131, "It's said to be a kind of life form.$R;Wherever it appears, it destroys$R;a wide area completely.$R;The main body disappears$R;somewhere again,$R;but its \"fragment\" lingers there$R;forever, slowly devouring the$R;space along with everything in it.$R;", KRIM)?;
    ctx.say_t(131, "At the time, I was so desperate$R;I didn't notice,$R;but as far as I can tell from the$R;\"school's soul\" story, there are$R;many points of agreement.$R;$PThere's probably no mistake.$R;", KRIM)?;
    ctx.say_npc_t(0, 131, "Is there a way to defeat it?$R;", " ")?;
    ctx.say_t(131, "It was after they were destroyed$R;in the past, but there are examples$R;in the literature of successfully$R;exterminating the \"Fragment of$R;Calamity\" left at the destruction sites.$R;$PAnyway, in a short time,$R;we must defeat all the$R;\"Fragments of Calamity\" in$R;their \"nest\" at once.$R;$PEven after that,$R;the remnants of the$R;\"Fragment of Calamity\"$R;will appear bit by bit,$R;but they should no longer$R;be able to devour the$R;space.$R;", KRIM)?;
    ctx.say_t(131, "After a few months,$R;the \"Fragment of Calamity\"$R;itself will stop appearing,$R;and extermination will$R;completely succeed.$R;$PWith this, I think we can$R;at least stop this school$R;from collapsing further.$R;", KRIM)?;
    ctx.say_npc_t(0, 131, "So in short, we just need to$R;defeat them all in a short time, right?$R;", " ")?;
    ctx.say_t(132, "Exactly.$R;To make it easier for adventurers,$R;let me give you a quest.$R;$P……$R;$PI'd love to help out too,$R;but, well……$R;$POnce you're ready,$R;talk to me.$R;Let's defeat$R;the \"Calamity\".$R;", KRIM)?;
    set(ctx, Nanatumori::TaskAccepted)
}

/// Five grip sounds a second apart, the last without a wait.
fn grip(ctx: &mut ScriptCtx) -> ScriptResult {
    for _ in 0..4 {
        ctx.play_sound(2104, false, 100, 50)?;
        ctx.wait(990)?;
    }
    ctx.play_sound(2104, false, 100, 50)
}

/// The white hand tightens after the hallway talk.
async fn ghost_appeared(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "What did you say?$R;From the back of the hallway……$R;$P……Hmm.$R;", KRIM)?;
    ctx.say_t(131, "……$R;Come to think of it……$R;$PThe dead-end hallway$R;of this school……$R;$PI've actually heard talk that$R;it connects to another room.$R;", KRIM)?;
    ctx.play_sound(2236, false, 100, 50)?;
    ctx.say_t(131, "Maybe there's something$R;there.$R;", KRIM)?;
    ctx.say_t(361, "Ugh!$R;", KRIM)?;
    ctx.say_npc_t(0, 131, "What's wrong?$R;", " ")?;
    ctx.say_t(112, "……$R;", KRIM)?;
    ctx.say_npc_t(0, 131, "Krim's face is pale.$R;He has a pained$R;expression……$R;", " ")?;
    ctx.say_t(160, "The pressure of this hand$R;gripping my ankle$R;seems to have grown stronger……$R;", KRIM)?;
    grip(ctx)?;
    ctx.say_t(160, "Until now, it felt like$R;it was just holding on$R;and not letting go……$R;", KRIM)?;
    grip(ctx)?;
    ctx.say_t(160, "Hehehe……$R;Now it seems to be tightening$R;with tremendous force……$R;$PWhy suddenly……?$R;", KRIM)?;
    ctx.select("How to answer?", "", &["I don't know……"]).await?;
    ctx.say_t(135, "……$R;Maybe it's because I$R;talked about the hallway.$R;$PIt seems there really is$R;something beyond$R;that hallway.$R;$P……$R;Sorry, but please$R;investigate a little more$R;in my place……$R;$PIt seems we're getting$R;closer to the truth……$R;", KRIM)?;
    ctx.say_t(131, "I don't know what's there.$R;If you ever find$R;yourself in a hopeless situation,$R;abandon us and$R;escape.$R;$PYou should be able to$R;leave this school.$R;", KRIM)?;
    ctx.say_npc_t(0, 131, "Krim smiled weakly.$R;$PSomehow, I want to$R;save Krim and Mishia.$R;$PFor that, let's investigate$R;the school a little more……$R;", " ")?;
    set(ctx, Nanatumori::TalkedToCrim2)
}

/// Krim's story of Mishia's younger sister.
fn sister_story(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "……$R;$PMishia had a$R;younger sister.$R;$PShe attended$R;this school with us.$R;", KRIM)?;
    ctx.say_t(131, "She was my classmate,$R;one year below$R;Mishia.$R;$P……That's why even now$R;I might still feel I can't$R;match up to Mishia.$R;$PShe was an excellent person.$R;Back then, I wasn't$R;a particularly good student.$R;$PAlready while in school,$R;Mishia and her had been$R;scouted by the$R;Mystery Squad it seems.$R;$PShe joined the Mystery Squad,$R;rather than working in the$R;shadow world,$R;she would have had a place$R;where she could do$R;much better.$R;$PEven so, smiling all the while,$R;she said pursuing freedom and mystery$R;is wonderful.$R;$PI was planning to leave$R;$DMNanatsumori Academy$CD as$R;soon as I gained the skills$R;of an adventurer.$R;$PSo I barely did any$R;of the assignments.$R;$PBut, just one thing……$R;No, that doesn't matter.$R;", KRIM)?;
    ctx.say_t(131, "However, in the disaster after that,$R;the school was destroyed entirely.$R;$PThe ones who survived were$R;only me and Mishia.$R;$PThe other students were$R;at least found later.$R;$P……Except for$R;$DH\"her\"$CD.$R;", KRIM)?;
    ctx.say_t(131, "Only she was$R;never found,$R;not a single trace.$R;$PAt that time……$R;Mishia and I,$R;and her too, were almost$R;out the door.$R;", KRIM)?;
    ctx.say_t(134, "I still don't know$R;why she turned back$R;at that moment.$R;$PMaybe there was$R;someone she wanted to save……$R;$PSo, the appearance of$R;this school in our world$R;this time, may have$R;actually come to fetch$R;me and Mishia,$R;I even think.$R;", KRIM)?;
    ctx.say_t(131, "But, if that's the case,$R;they should just take us$R;directly.$R;$PYet that's not what's happening.$R;Why does it have to be this way?$R;$PI'll think about it$R;a bit more here too.$R;", KRIM)
}

/// The PC reports that Mishia is held too; Krim tells the sister's story.
fn found_mishia(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "What's wrong?$R;$PYour complexion seems$R;to be off.$R;", KRIM)?;
    ctx.say_npc_t(0, 131, "I told Krim that I$R;had found Mishia……$R;", " ")?;
    ctx.say_t(131, "……I see.$R;$RSo Mishia is also$R;in a state where she$R;can't move……$R;", KRIM)?;
    ctx.say_t(131, "Even so,$R;this school is full of$R;strange things.$R;$PIn the first place,$R;why is a school that$R;shouldn't exist here.$R;$PWhy are Mishia$R;and I held here,$R;unable to$R;move.$R;$PAnd, we're just$R;unable to move,$R;we're not being$R;harmed.$R;$PIs there malice$R;or not……$R;$PI just don't understand.$R;", KRIM)?;
    ctx.say_t(131, "There seems to be$R;something behind this.$R;$PSorry, but in our place,$R;could you solve$R;this mystery?$R;$PWhy is this happening.$R;And how can we$R;get out.$R;$PI'm counting on you.$R;$PHehe……$R;$RThough, staying with this$R;school like this isn't$R;such a bad option either.$R;$PThis is a place full of$R;memories for us.$R;", KRIM)?;
    ctx.say_npc_t(0, 131, "Come to think of it,$R;Mishia also said$R;$DH\"that child\"$CD.$R;$PMaybe she has$R;some idea?$R;$PKrim too earlier said$R;$DH\"her\"$CD……$R;", " ")?;
    ctx.say_npc_t(0, 131, "Krim made$R;a pained expression……$R;", " ")?;
    sister_story(ctx)?;
    set(ctx, Nanatumori::TalkedToCrim1)
}

/// Krim points to the basement door and warns about the seven mysteries.
fn basement_hint(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "Hey, how's it going?$R;", KRIM)?;
    ctx.say_npc_t(0, 131, "I told Krim about$R;the situation……$R;", " ")?;
    ctx.say_t(131, "……$R;Art room, biology room, hallway,$R;you've been to all of them?$R;$P……Is that all?$R;", KRIM)?;
    ctx.say_npc_t(0, 131, "Eh?$R;", " ")?;
    ctx.say_t(131, "Actually,$R;this school has a basement.$R;$PSorry, it's in a slightly$R;hard-to-find place.$R;$PBy the entrance over there,$R;there should be a door$R;set in the floor that$R;leads to the basement.$R;$PSorry, but could you$R;go take a look there too?$R;", KRIM)?;
    ctx.say_npc_t(0, 131, "Krim is looking at me$R;with pleading eyes……$R;", " ")?;
    ctx.say_npc_t(0, 131, "Got it.$R;I'll search there$R;for now.$R;", " ")?;
    ctx.say_t(131, "Right, there's just$R;one thing I want you to$R;be careful about.$R;$P……$R;$PThis school has$R;seven mysteries.$R;$P……Don't make$R;such a face.$R;$REvery school has$R;these so-called legends.$R;$RHowever,$R;this white hand that's$R;holding me down……$R;$PThis was one of the$R;seven mysteries that have$R;existed in school rumors$R;for a long time.$R;$PMaybe what was$R;just a rumor in the past$R;is now becoming$R;manifest……$R;$PBe careful.$R;", KRIM)?;
    ctx.say_t(131, CHECK_BASEMENT, KRIM)?;
    set(ctx, Nanatumori::BasementVisited)
}

/// The first meeting: Krim explains the academy, the trouble and Mishia's absence.
async fn first_meeting(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_npc_t(0, 131, "A Tytania boy is$R;standing there……$R;$PHe somehow feels$R;similar to Krim……$R;", " ")?;
    let name = ctx.pc_mut(|pc| pc.name.clone())?;
    ctx.say_t(131, &format!("Hm……?$R;$PAh,$R;{name}$R;isn't it……$R;$RWhy are you$R;in a place like this?$R;$P……Could it be$R;another hallucination……?$R;"), KRIM)?;
    ctx.say_npc_t(0, 131, "Could it be,$R;Krim?$R;Member of the Mystery Squad.$R;", " ")?;
    ctx.say_t(131, "……Have you forgotten$R;my face?$R;$P……$R;$PAh, I see.$R;It's because I've taken off my mask.$R;I had originally planned to come$R;to the alumni reunion on vacation,$R;so I have my mask off.$R;", KRIM)?;
    ctx.say_npc_t(0, 131, "His complexion is also bad.$R;His features are well-formed,$R;but I can see dark circles$R;around his eyes……$R;$PSomething concerned me a bit, but for now,$R;I told him I was sent by$R;Greedy to look for him……$R;", " ")?;
    ctx.say_t(131, "I see……$R;He really is worried.$R;However, there's a reason$R;we can't move right now.$R;", KRIM)?;
    ctx.say_npc_t(0, 131, "Reason?$R;Greedy seems to be$R;very worried though.$R;", " ")?;
    ctx.say_npc_t(0, 131, "Krim smiled with$R;a strange expression.$R;", " ")?;
    ctx.say_t(131, "It seems we've gotten caught up$R;in something rather$R;troublesome.$R;", KRIM)?;
    ctx.play_sound(2236, false, 100, 50)?;
    ctx.say_t(131, "And,$R;Mishia is currently$R;missing.$R;", KRIM)?;
    ctx.say_npc_t(0, 131, "Could you tell me more about it?$R;", " ")?;
    match ctx
        .select("Which to ask?", "", &["What is Nanatsumori Academy?", "What's the trouble?", "Where is Mishia?", "I'm fine now"])
        .await?
    {
        1 => {
            ctx.say_t(131, "$DMNanatsumori Academy$CD$R;was a school in the$R;Acronia Plains.$R;On the surface, it was an$R;adventurer training school.$R;", KRIM)?;
            ctx.say_t(131, "In reality,$R;the Mystery Squad was$R;managing it from behind.$R;To recruit excellent students$R;to the Mystery Squad.$R;", KRIM)?;
            ctx.say_t(131, "Both Mishia and I were$R;students there.$R;Of course, she was too.$R;", KRIM)?;
            ctx.play_sound(2554, false, 100, 50)?;
            ctx.say_npc_t(0, 131, "(She?$R;  Who is he talking about……?)$R;", " ")?;
            ctx.say_t(131, "However……$R;$DMNanatsumori Academy$CD one day$R;was destroyed by a disaster.$R;$P……There were many$R;casualties.$R;$PBut, don't you think it's strange?$R;The reason Mishia and I came$R;to this school this time.$R;I'm sure Greedy$R;explained it to you, right?$R;", KRIM)?;
            let intro = match ctx.select("How to answer?", "", &["An alumni reunion, was it?", "I forgot"]).await? {
                1 => "Exactly.$R;We received an invitation$R;to an alumni reunion$R;from this school.$R;So we came.$R;",
                2 => "Did Greedy not explain$R;it then……$R;Mumble mumble……$R;$PWe received an invitation$R;to an alumni reunion from$R;this school. So we came.$R;",
                _ => return Ok(()),
            };
            ctx.say_t(131, intro, KRIM)?;
            ctx.say_t(131, STRANGE_INVITATION, KRIM)?;
            ctx.play_sound(2236, false, 100, 50)?;
            ctx.say_t(131, "Should be alive.$R;", KRIM)
        }
        2 => {
            ctx.say_t(131, "……$R;Sorry, I can't properly$R;explain right now.$R;$P……It's very hard to explain.$R;", KRIM)?;
            ctx.say_t(131, "Honestly, I also don't$R;know what's happening.$R;Why is it like this……$R;$PIs it because of $DHher$CD?$R;", KRIM)
        }
        3 => {
            ctx.say_t(131, "Mishia went to$R;explore the school.$R;And she hasn't come back.$R;$P……And,$R;I can't move from here either.$R;I'm trying, but$R;I can't.$R;", KRIM)?;
            ctx.say_npc_t(0, 131, "(……Can't move?$R;  I don't really get it.$R;  For now,$R;  let me try to find Mishia……)$R;", " ")
        }
        4 => {
            ctx.say_t(131, "Have I told you$R;everything?$R;", KRIM)?;
            if ctx.select("How to answer?", "", &["Heard everything", "Want to hear more"]).await? != 1 {
                return Ok(());
            }
            ctx.say_npc_t(0, 131, "I'll go look for Mishia.$R;", " ")?;
            ctx.say_t(131, "I'd be happy if you could.$R;Please.$R;", KRIM)?;
            ctx.say_npc_t(0, 131, "By the way,$R;why can't you move?$R;", " ")?;
            ctx.say_npc_t(0, 131, "Krim made a strange expression.$R;$RIs he laughing,$R;is he crying,$R;is he afraid?$R;$PA hard-to-read$R;expression……$R;", " ")?;
            ctx.say_t(131, "……Look at$R;my feet.$R;", KRIM)?;
            if ctx.select("What to do?", "", &["Look at Krim's feet."]).await? != 1 {
                return Ok(());
            }
            ctx.say_npc_t(0, 131, "I slowly let my eyes$R;drop to Krim's feet.$R;$PAnd then.$R;$PI saw it.$R;$PKrim's feet.$R;$PSomething was holding them.$R;$PA white……$R;$PA white hand.$R;$PAs if growing from the floor,$R;a white hand, firmly.$R;$PWas tightly gripping$R;Krim's ankle……$R;", " ")?;
            ctx.play_sound(2448, false, 100, 50)?;
            ctx.say_npc_t(0, 131, "……!!$R;", " ")?;
            ctx.say_t(131, "This is the reason$R;I can't$R;move.$R;$PMaybe this hand,$R;is holding a grudge against me,$R;I think.$R;$PAgainst us, who survived$R;that disaster……$R;", KRIM)?;
            ctx.say_t(131, "This school is currently$R;in an abnormal state.$R;$RI'm worried about Mishia.$R;$PFirst, please find Mishia.$R;$RIt's embarrassing to admit,$R;but you're the only one$R;we can rely on.$R;$P……I'm counting on you.$R;", KRIM)
        }
        _ => Ok(()),
    }
}

// ---- Mansion Entrance: Exit (10001703) ------------------------------------------------------------------------------

/// Exit (10001703), Nanatsumori Academy Mansion Entrance (map 30091007): leaves the academy for map 10023000.
pub const EXIT: EventDef = event_def(10001703, "Script.M30091007.S10001703", EventKind::Npc, exit);

fn exit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.warp(10023000, 181, 101) })
}

pub static EVENTS: &[EventDef] = &[CRIM, EXIT];
