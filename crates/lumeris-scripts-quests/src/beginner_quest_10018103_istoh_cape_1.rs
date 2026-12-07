//! Beginner quest: the East Cape pets (map 10018103), Emir's tutorial and the rope to the airship garden
//! (map 10018104), and the beginner helpers of the East Acronia Plains (map 10025001).

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::{Beginner01, Beginner02};

/// True once the PC had the first talk with Emir.
fn talked_to_emil(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| pc.c_mask.test_flag(Beginner01::TalkedToEmil))
}

// ---- East Cape (10018103) ------------------------------------------------------------------------------------------

const DOG_GIRL_ID: u32 = 11001421;
const DOG_GIRL: &str = "Dog-Loving Girl";

/// Dog-Loving Girl (11001421), East Cape (map 10018103): explains the emote window.
pub const DOG_GIRL_03: EventDef = event_def(DOG_GIRL_ID, "Script.M10018103.S11001421", EventKind::Npc, dog_girl);

fn dog_girl(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !talked_to_emil(ctx)? {
            return ctx.say_npc_t(DOG_GIRL_ID, 0, "So cute!!$R;$R(...She seems totally oblivious to her surroundings.)$R;", DOG_GIRL);
        }
        ctx.say_npc_t(DOG_GIRL_ID, 0, "So cute!$R;$RDid you need something from me?$R;", DOG_GIRL)?;
        if ctx.select("What are you looking at?", "", &["What's that 'note'?", "Nothing"]).await? == 1 {
            ctx.say_npc_t(DOG_GIRL_ID, 0, "These are 'Emotes'!$R;$ROpen the 'Emote' window$R;and you can use them easily.$R;$PSee that big chat window$R;next to it?$R;$RTo open the 'Emote' window,$R;click the smiley face icon$R;on the right side of the chat window.$R;$PIn the 'Emote' and 'Action' windows,$R;double-click the icon you want to use.$R;$PEasy, right?$R;$RWhen chatting with friends,$R;using various emotes$R;makes it more fun!$R;", DOG_GIRL)?;
        }
        Ok(())
    })
}

const WANWAN_ID: u32 = 11001418;

/// Wanwan (11001418), East Cape (map 10018103): the researcher's dog-like pet.
pub const WANWAN_03: EventDef = event_def(WANWAN_ID, "Script.M10018103.S11001418", EventKind::Npc, wanwan);

fn wanwan(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let talked = talked_to_emil(ctx)?;
        ctx.say_npc_t(WANWAN_ID, 0, "Woof woof!$R;", "Wanwan")?;
        if talked {
            ctx.say_npc_t(11001417, 131, "This dog-like pet is called 'Wanwan',$R;and there are other types besides this one.$R;$RDepending on your job,$R;pets can also help in battle!!$R;", "Pet Breeding Researcher")?;
        }
        Ok(())
    })
}

// ---- East Cape (10018104): Emir's tutorial ---------------------------------------------------------------------

const EMIR_ID: u32 = 18000179;
const EMIR: &str = "Emir";
const APPLE: u32 = 10002800;
const HEAVY_ZERICO: u32 = 10032810;
const SALAMANDER: u32 = 10013852;
const CAIT_SITH: u32 = 10017920;
const EMIR_MEDAL: u32 = 10043081;
const ITEM_10009550: u32 = 10009550;
const ITEM_50053600: u32 = 50053600;
const GARDEN_MAP: u32 = 30201003;
const TOPICS: [&str; 6] = [
    "About how to move",
    "How to talk to others",
    "How to move between maps",
    "How to attack monsters",
    "How to quit the game",
    "I know everything!",
];

/// Emir (18000179), East Cape (map 10018104): the beginner tutorial, one step per talk, ending with his gifts.
pub const EMIR_TUTORIAL: EventDef = event_def(EMIR_ID, "Script.M10018104.S18000179", EventKind::Npc, emir);

fn emir(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        use Beginner01::*;
        let (badge, letter, peach, knife, puppet, heavy, apple) = ctx.pc_mut(|pc| {
            let m = &pc.c_mask;
            (
                m.test_flag(GotEmilBadge),
                m.test_flag(GotEmilLetter),
                m.test_flag(EmilPeach),
                m.test_flag(EmilKnife),
                m.test_flag(EmilPuppet),
                m.test_flag(EmilHeavyItem),
                m.test_flag(EmilApple),
            )
        })?;
        if badge {
            return ctx.say_t(131, "W-well then, good luck on your adventure!$R;I think we'll meet again somewhere,$R;so take care until then!$R;", EMIR);
        }
        if letter {
            return emir_end(ctx);
        }
        if peach {
            return emir_peach(ctx);
        }
        if knife {
            return emir_knife(ctx);
        }
        if puppet {
            return emir_puppet(ctx);
        }
        if heavy {
            return emir_heavy(ctx);
        }
        if !apple {
            return emir_first_talk(ctx).await;
        }
        if ctx.count_item(APPLE)? >= 1 {
            return ctx.say_t(131, "Double-click the 'Apple'$R;in the item window!$R;After using it, talk to me again!$R;", EMIR);
        }
        ctx.say_t(131, "Looks like you used the item$R;properly!$R;$PWell then, since you've$R;managed to use an item,$R;next I'll teach you what you$R;have to be careful about$R;when obtaining items!$R;$PFirst, take this and$R;try to move.$R;$PYou'll become unable to move,$R;so in that state,$R;talk to me again.$R;", EMIR)?;
        ctx.say_npc_t(0, 65535, "Obtained 'Heavy Zerico'!$R;", " ")?;
        // gift: the tutorial step is given once, its flag is set right after
        ctx.give_item(HEAVY_ZERICO, 1, 0, 0)?;
        ctx.pc_mut(|pc| pc.c_mask.set_flag(EmilHeavyItem, true))
    })
}

/// The first talk: skip the tutorial for the parting gifts, or hear the basics and get the apple.
async fn emir_first_talk(ctx: &mut ScriptCtx) -> ScriptResult {
    use Beginner01::*;
    ctx.say_t(131, "Hey! Hello!$R;I'm Emir!$R;$RI heard you're setting off on an adventure today,$R;so I rushed over!$R;$PFrom now on, you too$R;will be adventuring with us$R;in the vast vast world of ECO!$R;$PSo! As your senior adventurer$R;I came to give you advice!$R;$ROr maybe$R;you're already eager to go$R;out adventuring?$R;", EMIR)?;
    match ctx.select("How will you answer?", "", &["I want to go adventuring right now!", "I want to hear Emir's advice!", "Let me think a bit."]).await? {
        1 => {
            ctx.say_t(131, "You won't be able to$R;hear my explanation,$R;are you really okay with that?$R;", EMIR)?;
            if ctx.select("How will you answer?", "", &["Actually I'll listen!", "I'll go adventuring right now!", "Let me think"]).await? != 2 {
                return Ok(());
            }
            // security: the step is re-checked after the menu, and the gifts set GotEmilBadge so they are given once
            if ctx.pc_mut(|pc| pc.c_mask.test_flag(GotEmilBadge) || pc.c_mask.test_flag(EmilApple))? {
                return Ok(());
            }
            ctx.say_t(131, "Alright, well then!$R;As a celebration of your departure,$R;I'll give you something$R;useful for your adventure!$R;", EMIR)?;
            ctx.say_t(131, "This is a parting gift from me!$R;", EMIR)?;
            ctx.say_npc_t(0, 131, "Received 'Emir's Medal'!$R;", " ")?;
            // gift: the parting gifts of the skipped tutorial, guarded by GotEmilBadge
            ctx.give_item(EMIR_MEDAL, 1, 0, 0)?;
            ctx.say_t(131, "If you use this medal at the pink-colored$R;machine called the 'Item BOX',$R;you can exchange it for$R;various fun items!$R;", EMIR)?;
            // gift: the parting gifts of the skipped tutorial, guarded by GotEmilBadge
            ctx.give_item(ITEM_10009550, 1, 0, 0)?;
            ctx.say_t(131, "If you keep adventuring,$R;we'll probably meet again somewhere,$R;so take care until then!$R;$PWell then, climb the$R;'Airship Garden Rope' over there$R;and head to the airship garden!$R;There's a girl named Martha there,$R;so go talk to her.$R;She'll take you$R;to the city!$R;", EMIR)?;
            // gift: the parting gifts of the skipped tutorial, guarded by GotEmilBadge
            ctx.give_item(ITEM_50053600, 1, 0, 0)?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(GotEmilBadge, true))?;
            ctx.warp(GARDEN_MAP, 7, 12)
        }
        2 => {
            ctx.say_t(131, "Alright, then I'll teach you$R;all the knowledge you'll need$R;for your adventure!$R;$RFirst let's start with basics$R;like simple movement!$R;", EMIR)?;
            loop {
                match ctx.select("What would you like to ask about?", "", &TOPICS).await? {
                    6 => break,
                    1 => ctx.say_t(131, "Basically, just left-click$R;with the mouse where you want to move.$R;If you click and hold,$R;you'll move in the direction of the cursor.$R;$PWhen there are lots of people, mouse operation$R;can be difficult.$R;In that case, use the keyboard arrow keys$R;to move.$R;", EMIR)?,
                    2 => ctx.say_t(131, "When you want to talk to an NPC, place the cursor$R;on them and left-click!$R;$P...Well, since you're talking to me right now,$R;I guess you've got that covered?$R;$PWhen other people are overlapping,$R;try right-clicking with the mouse.$R;A list of names of overlapping people appears.$R;From there you can choose$R;who to talk to.$R;", EMIR)?,
                    3 => ctx.say_t(131, "When you want to go to the next map...$R;you might have seen them before,$R;do you know about the blue rings of light$R;at entrances and exits?$R;These are called 'warps'.$R;$RTo be precise,$R;they're called 'Warp Portals'.$R;$PIf you step into this warp,$R;you can advance to the next map.$R;$PWhen you want to enter a shop too,$R;you can move by entering the warp.$R;$PEven without the ring of light,$R;there can be hidden warps,$R;so it might be good to walk around$R;and check places that catch your interest.$R;", EMIR)?,
                    4 => ctx.say_t(131, "Attacking monsters$R;is the same as talking to NPCs,$R;just place the cursor on the monster$R;and left-click!$R;When the cursor is on a monster,$R;it changes to a sword mark$R;so you'll know right away!$R;", EMIR)?,
                    5 => ctx.say_t(131, "Here's how to quit the game.$R;The 'Esc' button at the upper-left$R;corner of the keyboard.$R;$PIf you press this...$R;Hey, don't press it now!$R;$PUm...$R;'Return to game'$R;'Logout'$R;These two options will appear,$R;so choose to continue or end.$R;$PIf you end during a conversation,$R;you might not be able to hear the rest,$R;so be careful.$R;$PLogout takes 5 seconds.$R;If you do something else during that time$R;or get attacked by a monster,$R;the logout will$R;be canceled.$R;$PAlso, in cold or hot places$R;or underwater where life (HP) gradually$R;decreases,$R;you can't log out.$R;", EMIR)?,
                    _ => {}
                }
            }
            // security: the step is re-checked after the menu, so the apple is given once
            if ctx.pc_mut(|pc| pc.c_mask.test_flag(GotEmilBadge) || pc.c_mask.test_flag(EmilApple))? {
                return Ok(());
            }
            ctx.say_t(131, "Alright, on to the next step!$R;But before that...$R;$PA bite to eat!$R;$RHere, take this.$R;Let's eat together!$R;", EMIR)?;
            ctx.say_npc_t(0, 65535, "Obtained 'Apple'!$R;", " ")?;
            // gift: the tutorial step is given once, its flag is set in the same segment
            ctx.give_item(APPLE, 1, 0, 0)?;
            ctx.say_t(131, "Alright, um, let's see.$R;", EMIR)?;
            ctx.say_t(131, "Did the item window open?$R;I think the 'Apple' I just gave you$R;should be in that list.$R;$PPlace the mouse cursor on the apple$R;and double-click!$R;Then you can$R;use the item!$R;$PFirst, give it a try!$R;Use it right away!$R;", EMIR)?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(EmilApple, true))
        }
        _ => Ok(()),
    }
}

const SALAMANDER_HINT: &str = "Look at the item window!$R;There should be$R;'Emir's Salamander'.$R;That's a marionette!$R;Just like you ate the apple earlier,$R;double-click the$R;marionette!$R;$PAlso, be careful!$R;You can only stay possessed in a marionette$R;for 3 minutes,$R;and once you possess it,$R;you can't possess again for 5 minutes!$R;$POnce you possess the salamander,$R;talk to me again.$R;";

/// The heavy-item step: explains the weight limit, then hands out the salamander once the stone is dropped.
fn emir_heavy(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.count_item(HEAVY_ZERICO)? >= 1 {
        ctx.say_t(131, "You couldn't move, right?$R;That's because your 'weight (PAYL)'$R;reached its limit, so you couldn't move.$R;", EMIR)?;
        return ctx.say_t(131, "In the item window$R;'weight (PAYL)' and 'capacity (CAPA)'$R;are displayed, so take a look.$R;When this is shown in red,$R;you become unable to move.$R;$CL*You can also confirm with$CD$R;$CL  'Payload Over' or$CD$R;$CL  'Capacity Over' messages$CD$R;$CL  in the log window.$CD$R;$PIn that case, drop items to$R;lighten your weight (PAYL)$R;and capacity (CAPA),$R;and you'll be able to move again.$R;$PBy the way, like 'charcoal'$R;which has high capacity$R;but low weight,$R;or 'gold nugget' which has$R;low capacity but$R;high weight,$R;there are various items.$R;$PThis kind of thing happens occasionally$R;during adventures, so be careful!$R;$PWhat I just gave you is$R;commonly called a 'pickling stone'.$R;It's not very useful,$R;so feel free to throw it away.$R;$PThere are various ways to drop items,$R;but for now, select the item,$R;and try dragging it outside$R;the item window.$R;It can be dropped easily.$R;$PWell then, after you've lightened your load,$R;talk to me again!$R;", EMIR);
    }
    ctx.say_t(131, "Looks like you were able to$R;drop the item properly!$R;$PBy the way, there are$R;other ways to drop items.$R;Do you see the trash can button$R;in the upper right of the item window?$R;If you press it,$R;you can open the portable trash can.$R;$PAh!$R;Don't press it now!$R;$PThe trash can,$R;of course handles regular items,$R;but can also dispose of$R;special items that$R;normally can't be dropped.$R;$PBut be careful.$R;Items thrown in the trash can$R;will 'never'$R;come back.$R;Be really careful when$R;throwing things away!$R;$PFor instructions,$R;press the trash can button$R;and it'll explain,$R;so be sure to check it later.$R;$PWell then, on to the next!$R;There!$R;", EMIR)?;
    ctx.show_effect_on(EMIR_ID, 8015)?;
    ctx.wait(1980)?;
    ctx.say_t(131, "How? Surprised?$R;This is a 'Marionette'.$R;The marionette I possessed is called$R;'Tiny'.$R;When I possess this one,$R;it greatly boosts$R;magic power!$R;", EMIR)?;
    ctx.show_effect_on(EMIR_ID, 8015)?;
    ctx.wait(1980)?;
    ctx.say_t(131, "By the way, possessing means$R;simply put, temporarily$R;controlling the marionette's body.$R;$PThe way to possess$R;a marionette...$R;yeah, let's start by trying it!$R;", EMIR)?;
    ctx.say_t(131, SALAMANDER_HINT, EMIR)?;
    // gift: the tutorial step is given once, its flag is set right after
    ctx.give_item(SALAMANDER, 1, 0, 0)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Beginner01::EmilPuppet, true))
}

/// The marionette step: once the PC is possessing, Emir shows more marionettes and talks about the sword.
fn emir_puppet(ctx: &mut ScriptCtx) -> ScriptResult {
    if !ctx.pc_mut(|pc| pc.marionette.is_some())? {
        return ctx.say_t(131, SALAMANDER_HINT, EMIR);
    }
    ctx.say_t(131, "Did you understand$R;marionettes too now?$R;Marionettes,$R;besides the salamander I gave you earlier,$R;come in many varieties.$R;For example, the one that can use fire skills,$R;'Homura'!$R;", EMIR)?;
    ctx.show_effect_on(EMIR_ID, 8015)?;
    ctx.wait(1980)?;
    ctx.say_t(131, "And one that boosts movement speed,$R;'Innsmouth'!$R;", EMIR)?;
    ctx.show_effect_on(EMIR_ID, 8015)?;
    ctx.wait(1980)?;
    ctx.say_t(131, "There are many$R;varieties like this.$R;", EMIR)?;
    ctx.show_effect_on(EMIR_ID, 8015)?;
    ctx.wait(1980)?;
    // intentional: the partner and battle lines repeat, and the sword is only announced, never given
    for _ in 0..2 {
        ctx.say_t(131, "Marionettes can be possessed$R;to fight monsters,$R;or in golem form they can$R;watch shops or gather materials,$R;as our partners$R;they help us out!$R;", EMIR)?;
        ctx.say_t(131, "Speaking of battle,$R;to fight monsters$R;you'll need a weapon, right?$R;Well then, let me$R;give you this!$R;", EMIR)?;
    }
    ctx.say_npc_t(0, 65535, "Obtained 'Replica Sword'!$R;", " ")?;
    ctx.say_t(131, "I'd like to see you equipped right away!$R;", EMIR)?;
    ctx.say_t(131, "Is the equipment window$R;open?$R;$PThe Replica Sword I just gave you$R;should be$R;in the item window.$R;Place the mouse cursor on it$R;and double-click$R;to equip it!$R;$PWell then, after equipping the Replica Sword,$R;talk to me again!$R;", EMIR)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Beginner01::EmilKnife, true))
}

/// The sword step: Cait Sith, Martha's radio call, and Emir lends his Cait Sith.
fn emir_knife(ctx: &mut ScriptCtx) -> ScriptResult {
    let cait = "Cait Sith";
    let martha = "Martha's voice";
    ctx.say_t(131, "Oh!$R;Looks like you equipped it!$R;Yeah, it suits you quite well!$R;$PBut still, somehow$R;even without much teaching,$R;you already$R;seem really knowledgeable.$R;$PYour readiness for adventure$R;is fully prepared!$R;Well then, with this...$R;", EMIR)?;
    ctx.say_t(111, "Mya!$R;", cait)?;
    ctx.say_t(111, "Ah, that's right.$R;I forgot to introduce you.$R;", EMIR)?;
    ctx.say_t(111, "Mya, myaaown!$R;", cait)?;
    ctx.say_t(131, "S-sorry sorry!$R;$PThe one on my shoulder$R;is called a 'Carry Demon'.$R;$RDuring adventures,$R;they talk to you$R;and provide support.$R;$PThis kid$R;is one type of carry demon$R;called 'Carry Demon Cait Sith'.$R;$RCute, isn't she?$R;$PFor certain reasons,$R;she's traveling with me.$R;She's quite a cute kid.$R;Besides this one, there are many$R;types of Cait Siths$R;out there.$R;$PHehehe, maybe$R;in the future you too will$R;encounter a Cait Sith.$R;If you do meet one,$R;treasure it.$R;", EMIR)?;
    ctx.say_t(111, "Myaa--myamyamya--n!$R;", cait)?;
    ctx.say_t(131, "Wh-what's wrong?$R;Eh?$R;You want to possess her?$R;", EMIR)?;
    ctx.say_t(111, "Myan!$R;", cait)?;
    ctx.say_t(131, "Eh, but...$R;What should we do?$R;", EMIR)?;
    ctx.say_npc_t(0, 111, "Beep beep beep beep...$R;(Some sound is coming$R;from Emir)$R;", " ")?;
    ctx.say_npc_t(0, 111, "'EMIRRR!!'$R;", "????")?;
    ctx.say_t(111, "Whoa!?$R;Huh, what?$R;This is the radio Martha gave me...$R;Ah, hello?$R;", EMIR)?;
    ctx.say_npc_t(0, 111, "'Emir!$R;  How long are you going to keep them!!'$R;", martha)?;
    ctx.say_t(111, "N-no, I'm not really$R;keeping them or anything,$R;I'm just teaching them the$R;necessary things for adventuring...$R;", EMIR)?;
    ctx.say_npc_t(0, 111, "'And then?$R;  What are you teaching next?'$R;", martha)?;
    ctx.say_t(111, "Um,$R;now about Cait Sith...$R;", EMIR)?;
    ctx.say_npc_t(0, 111, "'Then why don't you lend them$R;  your Cait Sith?$R;  'Better to get used to it than learn'$R;  is what Emir always$R;  says, right!?'$R;", martha)?;
    ctx.say_t(111, "Mya mya!$R;", cait)?;
    ctx.say_npc_t(0, 111, "'See, even kitty$R;  agrees!$R;  So with that!$R;  I'll be waiting at the airship garden,$R;  so don't$R;  drag them around too much!'$R;", martha)?;
    ctx.say_t(131, "Y-yeah.$R;$PAh, that just now was$R;a girl named Martha.$R;When I got badly injured$R;a while back,$R;she was the one who nursed me.$R;She's a really good kid,$R;but scary when angry...$R;$P-w-well, putting that aside,$R;with that said,$R;let's experience Cait Sith for real!$R;", EMIR)?;
    ctx.show_effect_on(EMIR_ID, 5146)?;
    ctx.say_t(131, "Cait Sith works the same as equipment,$R;in the item window$R;double-click on$R;'Emir's Cait Sith'$R;and it'll appear on your shoulder!$R;You learned how to equip earlier, right?$R;Well then, give it a try!$R;", EMIR)?;
    // gift: the tutorial step is given once, its flag is set right after
    ctx.give_item(CAIT_SITH, 1, 0, 0)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Beginner01::EmilPeach, true))
}

/// The Cait Sith step: once a pet is out, Emir explains emotions and motions.
fn emir_peach(ctx: &mut ScriptCtx) -> ScriptResult {
    if !ctx.pc_mut(|pc| pc.pet.is_some())? {
        return ctx.say_t(131, "Equip the Cait Sith", EMIR);
    }
    ctx.say_t(131, "The Cait Sith appeared$R;on your shoulder!$R;Well then, finally$R;let me teach you the basics$R;of being an adventurer:$R;emotions and motions!$R;$PThese are so-called emotional expressions.$R;They're often used$R;for greetings$R;with other adventurers!$R;", EMIR)?;
    ctx.say_t(131, "There should be a text input screen$R;below the log window$R;in the lower-left of the screen.$R;That's the chat input window.$R;Do you see the purple face-like$R;mark on the right end?$R;Try pressing it!$R;$PThen the emotion$R;window will appear!$R;$PThen, just double-click an icon$R;there$R;to make an emotion!$R;$PAh, that's right!$R;Since the Cait Sith is here now,$R;perfect timing!$R;In the emotion window$R;I think there's also$R;something called motion,$R;try various ones!$R;$PBy the way, with 'Yahoo' or$R;'Disappointed',$R;the Cait Sith sometimes speaks!$R;It's so cute~.$R;With other motions too$R;the Cait Sith might speak,$R;so definitely try them out!$R;$PWell, after you've tried them all,$R;talk to me again!$R;", EMIR)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Beginner01::GotEmilLetter, true))
}

/// The last step: the parting talk and gifts.
fn emir_end(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "Hmm?$R;Are you all set?$R;", EMIR)?;
    ctx.say_t(131, "Yeah!$R;Well then, with this$R;your preparations are complete!$R;There's still so much$R;more to find in the world of ECO.$R;Searching for that$R;is the joy of adventure!$R;Of course,$R;I'm one of those adventurers too!$R;$PBe sure to explore$R;many places!$R;$PAlso,$R;lastly, as an adventurer,$R;let me teach you what to do first!$R;", EMIR)?;
    ctx.say_t(131, "There are two main things to do!$R;Complete quests,$R;gain experience and fame!$R;And level up!$R;$PQuests are$R;monster hunting, item gathering,$R;item delivery and other$R;kinds of jobs.$R;$PBy completing each of these$R;quests,$R;you gain experience to grow stronger$R;and fame to expand your$R;adventures!$R;$PTo level up,$R;you need to accumulate$R;a certain amount of experience,$R;and with fame, you might be able$R;to do special adventures$R;you wouldn't normally encounter!$R;$PSo at first,$R;complete quests$R;and raise your level and fame!$R;$RBut be careful.$R;You can only accept 3 quests$R;per day.$R;$PWell then, that's all$R;I have to teach you!$R;$PIt may have been a bit hard,$R;but would you like to hear about$R;what to do as an adventurer again?$R;", EMIR)?;
    ctx.say_t(131, "This is my parting gift!$R;", EMIR)?;
    ctx.say_npc_t(0, 65535, "Obtained 'Beginner's Ribbon'$R;and 'Emir's Letter of Introduction'!$R;", " ")?;
    ctx.say_t(131, "The 'Beginner's Ribbon' is$R;a chest accessory.$R;It'll definitely look good,$R;so be sure to equip it!$R;$PAlso, 'Emir's Letter of Introduction'$R;if you show it to the tavern keeper,$R;they'll let you take a special quest!$R;If you're starting quests,$R;doing this first is a good idea!$R;", EMIR)?;
    ctx.say_t(131, "And...$R;", EMIR)?;
    ctx.say_npc_t(0, 131, "Received 'Emir's Medal'!$R;", " ")?;
    ctx.say_t(131, "If you use this medal at the pink-colored$R;machine called the 'Item BOX',$R;you can exchange it for$R;various fun items!$R;", EMIR)?;
    ctx.say_t(131, "After this, Martha will$R;take you from the airship garden$R;to Acropolis City,$R;so use the 'Airship Garden Rope'$R;over there to climb up!$R;$PAh, by the way Martha's piloting is$R;really rough,$R;so be careful not to$R;get thrown off...$R;", EMIR)?;
    ctx.say_npc_t(0, 65535, "'I can hear you...'$R;", "Martha's voice")?;
    // gift: the parting gifts are given once, GotEmilBadge is set right after
    ctx.give_item(ITEM_50053600, 1, 0, 0)?;
    // gift: the parting gifts are given once, GotEmilBadge is set right after
    ctx.give_item(ITEM_10009550, 1, 0, 0)?;
    // gift: the parting gifts are given once, GotEmilBadge is set right after
    ctx.give_item(EMIR_MEDAL, 1, 0, 0)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Beginner01::GotEmilBadge, true))
}

/// Flying Garden Rope (18000180), East Cape (map 10018104): after Emir's gifts, takes back his salamander and Cait
/// Sith and climbs to the airship garden.
pub const GARDEN_ROPE: EventDef = event_def(18000180, "Script.M10018104.S18000180", EventKind::Npc, garden_rope);

fn garden_rope(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(Beginner01::GotEmilBadge))? {
            return ctx.say_npc_t(EMIR_ID, 131, "Ah!$R;My explanation isn't finished yet!$R;", EMIR);
        }
        ctx.show_effect_on(EMIR_ID, 4501)?;
        if ctx.pc_mut(|pc| pc.pet.is_some())? {
            ctx.say_npc_t(EMIR_ID, 361, "Aaah!!$R;I-I'm taking back the Cait Sith and Marionette!$R;", EMIR)?;
            return ctx.show_effect_on(EMIR_ID, 5146);
        }
        // intentional: a lent item already gone is skipped, the climb still happens
        for id in [SALAMANDER, CAIT_SITH] {
            if ctx.count_item(id)? >= 1 {
                ctx.take_item(id, 1)?;
            }
        }
        ctx.say_npc_t(EMIR_ID, 131, "After all, my shoulder doesn't feel right$R;without you here.$R;", EMIR)?;
        ctx.warp(GARDEN_MAP, 7, 12)
    })
}

/// Signpost (18000186): no dialog.
pub const SIGNPOST: EventDef = event_def(18000186, "Script.路标.S18000186", EventKind::Npc, signpost);

fn signpost(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { Ok(()) })
}

// ---- East Acronia Plains (10025001) -------------------------------------------------------------------------------

/// Appraiser (11000966), East Acronia Plains (map 10025001): explains appraisal and turning in place.
pub const APPRAISER: EventDef = event_def(11000966, "Script.M10025001.S11000966", EventKind::Npc, appraiser);

fn appraiser(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(11000966, 131, "I'm the Appraiser.$R;$RAs the saying goes, an old horse knows the way,$R;and with my life experience,$R;I'll appraise unidentified items for you!$R;$PUnidentified items$R;cannot be used until they're appraised.$R;$PTo appraise items,$R;you can either learn the related skill$R;or ask me to help. Just those two ways.$R;$PI'll always be near the center of the plains!$R;If you find any unidentified items,$R;bring them to me for appraisal!$R;$PLet me share a tip with you!$R;$RHold the 'Shift' key$R;and click around your character.$R;$PYou can easily change your character's direction!$R;$REven while lying down or sitting,$R;you can change direction!$R;", "Appraiser")
    })
}

const ARCHER_TOPICS: [&str; 6] = [
    "Warrior-type features",
    "What's a 'Swordsman'?",
    "What's a 'Knight'?",
    "What's a 'Thief'?",
    "What's an 'Archer'?",
    "No thanks",
];

/// Archer Senior (11000949), East Acronia Plains (map 10025001): the warrior-type class talks with the other seniors.
pub const ARCHER_SENIOR: EventDef = event_def(11000949, "Script.M10025001.S11000949", EventKind::Npc, archer_senior);

fn archer_senior(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(11000949, 0, "Hello! Nice to meet you!$R;$RAnything you want to know about warrior-type classes?$R;", "Archer Senior")?;
        if ctx.select("Want to ask about warrior-type classes?", "", &["Sure", "No thanks"]).await? != 1 {
            return Ok(());
        }
        loop {
            match ctx.select("Which one would you like to hear about?", "", &ARCHER_TOPICS).await? {
                6 => return Ok(()),
                1 => ctx.say_npc_t(11000946, 131, "Let me first explain the features of warrior-type!$R;$PThe warrior-type has comprehensively superb attack power!$R;$REach person's method may be different,$R;but they can act alone too!$R;$PHowever, they can't learn 'Knowledge Skills',$R;and can't carry much luggage,$R;so... they're not suited for gathering or transport.$R;$RWhen training,$R;you might need a companion to help carry luggage.$R;", "Swordsman Senior")?,
                2 => ctx.say_npc_t(11000946, 131, "Let me introduce the 'Swordsman'!$R;$PThe 'Swordsman' is on the front lines,$R;attacking enemies with swords or axes!!$R;$ROnly Swordsmen can use two-handed swords!$R;$PThey can have high attack power and reinforcement skills.$R;$RIf you want to use them continuously,$R;I'd recommend$R;the 'Iaiwa' series skills that pack tremendous power!$R;", "Swordsman Senior")?,
                3 => ctx.say_npc_t(11000947, 0, "Let me introduce the 'Knight'!$R;$PThe 'Knight' is on the front lines,$R;fighting with sharp swords or long spears!$R;$RIt's the only class that can equip spear-type weapons!$R;$PThey can learn many skills with high defense$R;and skills related to boosting defense.$R;$PLearning 'Heavy Armor Reinforcement' that boosts defense$R;is also nice!$R;$RWith this skill,$R;even getting attacked won't hurt!$R;", "Knight Senior")?,
                4 => ctx.say_npc_t(11000948, 0, "Let me introduce the 'Thief'!$R;$PThe 'Thief' is a class specialized in attack power$R;and quick movement!$R;$RGood at using throwing weapons and short swords,$R;and there are reinforcement skills to learn!$R;$PJust by learning 'Stealth' that hides the body,$R;you can easily avoid combat.$R;", "Thief Senior")?,
                5 => ctx.say_npc_t(11000949, 0, "Sure, sure~!$R;Let me introduce the 'Archer'!$R;$PThe 'Archer' is characterized by attacking$R;long-range targets with bow and arrow!$R;$RBut because defense is a bit low,$R;when there are many monsters,$R;it might get a bit tricky.$R;$PThere are many skills to enhance bow attack power,$R;so it won't lose to other classes!$R;$RThe 'Impact Arrow' that can knock opponents away$R;is really amazing!$R;", "Archer Senior")?,
                _ => {}
            }
        }
    })
}

/// Sufi's notice board talk, shared by the board and the fairy.
async fn notice_board_talk(ctx: &mut ScriptCtx) -> ScriptResult {
    let fairy = "Notice Board Fairy";
    ctx.say_npc_t(11001118, 131, "... Ahem$R;$RHello! I'm Sufi.$R;I'm the fairy of this notice board!$R;$RLet me explain about the notice board!$R;", fairy)?;
    if ctx.select("Explanation...", "", &["I'll listen", "Don't listen"]).await? == 1 {
        ctx.say_npc_t(11001118, 131, "The notice board is...$R;$Ra place where you can freely exchange info, recruit party members,$R;guild members, and post all sorts of things.$R;$PIn some places, posting messages costs money!$R;But mostly it's free.$R;$RThere are notice boards everywhere!$R;When you find one, take a good look.$R;$PUnlike recruitment ads that you can only see$R;by right-clicking on yourself,$R;notices remain even after you log out.$R;$RWhen you want to advertise for a long time,$R;the notice board is very convenient!$R;$PEspecially the notice board set up in front of$R;the school in 'Acronia East Plains',$R;called the 'Beginner Notice Board'.$R;It was set up by veteran party members and adventurer seniors,$R;to help beginners solve their questions.$R;$PIf there's something you don't know,$R;you can ask on this notice board.$R;$RMy explanation ends here,$R;for detailed usage,$R;I'll tell you when you actually need to leave a message!$R;$RSee you next time!!$R;", fairy)?;
    }
    Ok(())
}

/// Beginner Bulletin Board (12001065), East Acronia Plains (map 10025001): Sufi explains notice boards.
pub const BEGINNER_BOARD: EventDef = event_def(12001065, "Script.M10025001.S12001065", EventKind::Npc, beginner_board);

fn beginner_board(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(notice_board_talk(ctx))
}

const GUIDE_ID: u32 = 11000976;
const THANK_YOU_LETTER: u32 = 10043190;

/// Beginner Guide (11000976), East Acronia Plains (map 10025001): beginner tips, and takes the Letter of Thanks.
pub const BEGINNER_GUIDE: EventDef = event_def(GUIDE_ID, "Script.M10025001.S11000976", EventKind::Npc, beginner_guide);

fn beginner_guide(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        use Beginner02::*;
        let (started, given) =
            ctx.pc_mut(|pc| (pc.c_mask.test_flag(ThankYouLetterStarted), pc.c_mask.test_flag(LetterGivenToGuide)))?;
        let title = "Beginner Guide";
        if started && !given && ctx.count_item(THANK_YOU_LETTER)? > 0 {
            ctx.say_npc_t(GUIDE_ID, 131, "Hm? What can I help you with?$R;", title)?;
            ctx.take_item(THANK_YOU_LETTER, 1)?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(LetterGivenToGuide, true))?;
            ctx.say_npc_t(0, 0, "Handed over the 'Letter of Thanks'!$R;", " ")?;
            return ctx.say_npc_t(GUIDE_ID, 131, "This is...$R;$RFor something like this... thank you so much!$R;$PShould I pass a message to the child who wrote this letter?$R;'Thank you!! Please keep up the good work!'$R;How does that sound?$R;", title);
        }
        ctx.say_npc_t(GUIDE_ID, 131, "I'm the Beginner Guide!$R;$RWhen you don't know what to do,$R;come find me!$R;$PI'm always on the east, south, west, and north$R;drawbridges of 'Acropolis'.$R;$PIf you go to the school, you can learn all sorts of knowledge!$R;$RIf there's something you don't know, definitely go take a look!$R;$POh, by the way!$R;Only those at level 15 or below can enter the school!$R;$RIf you're above that level,$R;you probably don't need an explanation, right?$R;$PAlso, going a bit further toward the city,$R;you'll find the 'Party Recruitment Plaza'!$R;$RInside that plaza,$R;just like in the city,$R;your stamina will naturally recover.$R;$PIt's nice to use it for resting!$R;$RIt recovers faster than$R;sitting in other places.$R;", title)
    })
}

/// Bulletin Board Fairy (11001118), East Acronia Plains (map 10025001): Sufi explains notice boards.
pub const BOARD_FAIRY: EventDef = event_def(11001118, "Script.M10025001.S11001118", EventKind::Npc, board_fairy);

fn board_fairy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(notice_board_talk(ctx))
}

/// Cafe Clerk (11000965), East Acronia Plains (map 10025001): promotes the Acropolis tavern.
pub const CAFE_CLERK: EventDef = event_def(11000965, "Script.M10025001.S11000965", EventKind::Npc, cafe_clerk);

fn cafe_clerk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(11000965, 131, "Hello!$R;$RI'm the clerk of the 'Tavern'$R;in the 'Lower City' of 'Acropolis'!$R;$PI'm here to promote it!$R;$RNow let the promotion begin!!!$R;$PWelcome!$R;Welcome!!$R;$RThe most beginner-friendly tavern in the world,$R;located at the bottom of the eastern stairs of 'Lower City' in 'Acropolis'!$R;$PIn the tavern, besides selling drinks,$R;we also offer job introductions (Quest Service Counter)!!$R;$PThough the Quest Service Counter$R;only provides quest introduction services,$R;we have branches in all four plains$R;(east, south, west, north) around 'Acropolis'!$R;Please visit us often!!!$R;", "Tavern Clerk")
    })
}

pub static EVENTS: &[EventDef] = &[
    DOG_GIRL_03,
    WANWAN_03,
    EMIR_TUTORIAL,
    SIGNPOST,
    GARDEN_ROPE,
    APPRAISER,
    ARCHER_SENIOR,
    BEGINNER_BOARD,
    BEGINNER_GUIDE,
    BOARD_FAIRY,
    CAFE_CLERK,
];
