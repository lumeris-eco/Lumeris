//! Beginner quest, East Cape (maps 10018102 and 10018103): the tutorial NPCs around Emir.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::Beginner01;

/// True once the PC had the first talk with Emir.
fn talked_to_emil(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| pc.c_mask.test_flag(Beginner01::TalkedToEmil))
}

// ---- Shared East Cape dialogs (both maps) ------------------------------------------------------------------------

const RIKI: &str = "Mr. Riki";
const BORDER_GUARD: &str = "Faist Border Guard";
const RESEARCHER: &str = "Pet Breeding Researcher";

/// Mr. Riki: the shop signboard tips.
fn riki(ctx: &mut ScriptCtx, npc: u32) -> ScriptResult {
    if !talked_to_emil(ctx)? {
        return ctx.say_npc_t(npc, 131, "Haven't said hi to Emir yet?$R;Go to Emir first!$R;", RIKI);
    }
    ctx.say_npc_t(npc, 131, "Hey, going well so far?$R;$RThis is my father's shop,$R;next time you come to East Cape, be sure to drop by!$R;$PSee the shop signboard?$R;$RMost merchant shops have this kind of signboard.$R;$PSo when you visit a city for the first time,$R;you can quickly tell what each shop sells.$R;$PSee, the shop on the right has a sign too!$R;$RThat's the sign for 'Item Refiner'$R;and 'Appraiser'.$R;$P'Weapon Shop' and 'Antique Shop'$R;also have specific signs!$R;$RCheck them out at Acropolis,$R;it'll help you on your journey.$R;", RIKI)
}

/// The border guard of the bridge: the world geography talk.
fn border_guard(ctx: &mut ScriptCtx, npc: u32) -> ScriptResult {
    if !talked_to_emil(ctx)? {
        return ctx.say_npc_t(npc, 131, "That fast? Haven't talked to Emir yet?$R;", BORDER_GUARD);
    }
    ctx.say_npc_t(npc, 131, "Hello!$R;$RThis bridge connects to Faist Island,$R;but you can't pass through yet!$R;$PThe view of Faist Island when it's open!$R;$RThe vast scenery is spectacular!!$R;If you want to go, build up your strength first!$R;$POh!$R;Are you not too familiar with this world?$R;$RThis world consists of one big continent called$R;the 'Acronia Continent' and$R;the many islands around it!$R;$PIn the center of the Acronia Continent is 'Acropolis',$R;$Rgo there first to build up strength!$R;$PThis place is the eastern side of the Acronia Continent,$R;called 'East Cape'.$R;$RView the entire continent map$R;in the mini-map window,$R;and you can quickly find your current position!$R;$PKnow how to use the mini-map?$R;Go find that Domini Girl over there,$R;she'll explain it carefully.$R;$PWhile looking at the entire continent map,$R;listen to her explanation!$R;$RThe big bridge next to us$R;connects the Acronia Continent$R;to 'Faist Island'.$R;$PNorth of the Acronia Continent$R;is 'Norson Island',$R;$Rsouth is 'Einsaus Volcano Island',$R;$Rsouthwest is 'Mogo Island'.$R;$POnce you've grown strong, go visit each one!$R;", BORDER_GUARD)
}

/// Pet Breeding Researcher: the pet talks, repeated until "Not now".
async fn researcher(ctx: &mut ScriptCtx, npc: u32) -> ScriptResult {
    if !talked_to_emil(ctx)? {
        return ctx.say_npc_t(npc, 131, "What? Heard Emir's explanation?$R;", RESEARCHER);
    }
    ctx.say_npc_t(npc, 131, "Hello,$R;interested in these little ones?$R;", RESEARCHER)?;
    loop {
        match ctx.select("Want to hear about pets?", "", &["Hear about pets", "Hear about pet care tips", "Not now"]).await? {
            1 => ctx.say_npc_t(npc, 131, "In ECO, you can also raise pets$R;$PBesides these, there are many other types of pets$R;$RHow about adventuring with your favorite pet?$R;$PBeing with pets$R;can boost certain abilities$R;$Ror they can help you in battle$R;$PThere are also rideable 'Mount Pets'$R;$RThe 'Flame Drago' and$R;'Riding Crawler' next to me are 'Mount Pets'$R;Lastly there's a pet called 'Cait Sith'$R;$PYou must've seen it when talking to Emir, right?$R;It's the little one floating next to Emir$R;It's called a 'Cait Sith'$R;There are other pets too, find them yourself$R;", RESEARCHER)?,
            2 => ctx.say_npc_t(npc, 131, "Raising pets is also related to your job$R;$RYou can have it attack$R;but you can't use the pet's 'skills'$R;$R...there are situations like that too$R;$PBut to have it stay with you,$R;building affection is most important$R;'A pet you love' is the best one$R;$RRaise it with affection$R;$PA pet raised with affection$R;is stronger in 'battle'$R;$PThere are also those situations$R;$RPets also have suitable places to be raised$R;Refer to the instructions when raising them$R;", RESEARCHER)?,
            _ => return Ok(()),
        }
    }
}

// ---- East Cape (10018102) ------------------------------------------------------------------------------------------

/// Mr. Riki (11001408), East Cape (map 10018102): shop signboard tips after the talk with Emir.
pub const RIKI_02: EventDef = event_def(11001408, "Script.M10018102.S11001408", EventKind::Npc, riki_02);

fn riki_02(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { riki(ctx, 11001408) })
}

/// Faist Border Guard (11001402), East Cape (map 10018102): explains the continent and its islands.
pub const BORDER_GUARD_02: EventDef =
    event_def(11001402, "Script.M10018102.S11001402", EventKind::Npc, border_guard_02);

fn border_guard_02(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { border_guard(ctx, 11001402) })
}

/// Pet Breeding Researcher (11001403), East Cape (map 10018102): explains pets and pet care.
pub const RESEARCHER_02: EventDef =
    event_def(11001403, "Script.M10018102.S11001403", EventKind::Npc, researcher_02);

fn researcher_02(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(researcher(ctx, 11001403))
}

/// Portal (12002069), East Cape (map 10018102): the closed bridge to Faist Island.
pub const BRIDGE_PORTAL: EventDef = event_def(12002069, "Script.M10018102.S12002069", EventKind::Npc, bridge_portal);

fn bridge_portal(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_npc_t(0, 0, "Can't enter yet.$R;$RYou need a Pass Permit!$R;", BORDER_GUARD) })
}

const DOG_GIRL_ID: u32 = 11001407;
const DOG_GIRL: &str = "Dog-Loving Girl";

/// Dog-Loving Girl (11001407), East Cape (map 10018102): explains the emote window.
pub const DOG_GIRL_02: EventDef = event_def(DOG_GIRL_ID, "Script.M10018102.S11001407", EventKind::Npc, dog_girl);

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

const WANWAN_ID: u32 = 11001404;

/// Wanwan (11001404), East Cape (map 10018102): the researcher's dog-like pet.
pub const WANWAN_02: EventDef = event_def(WANWAN_ID, "Script.M10018102.S11001404", EventKind::Npc, wanwan);

fn wanwan(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let talked = talked_to_emil(ctx)?;
        ctx.say_npc_t(WANWAN_ID, 0, "Woof woof!$R;", "Wanwan")?;
        if talked {
            ctx.say_npc_t(11001403, 131, "This dog-like pet is called 'Wanwan',$R;and there are other types as well.$R;$RDepending on your job,$R;pets can also help out in battle!!$R;", RESEARCHER)?;
        }
        Ok(())
    })
}

// ---- East Cape (10018103) ------------------------------------------------------------------------------------------

const VENDOR_ID: u32 = 11001424;
const VENDOR: &str = "East Cape Food Vendor";
const CHOCOLATE: u32 = 10009200;
const APPLE: u32 = 10002800;
const VENDOR_SHOP: u32 = 188;

/// East Cape Food Vendor (11001424), East Cape (map 10018103): the sell-and-buy tutorial, then its recap.
pub const FOOD_VENDOR_03: EventDef = event_def(VENDOR_ID, "Script.M10018103.S11001424", EventKind::Npc, food_vendor);

fn food_vendor(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !talked_to_emil(ctx)? {
            return ctx.say_npc_t(VENDOR_ID, 131, "Haven't heard Emir's explanation yet?$R;$RCome back after you've finished listening!$R;", VENDOR);
        }
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(Beginner01::ShopTutorialDone))? {
            return shop_tutorial(ctx).await;
        }
        if ctx.select("Want to hear it again?", "", &["Hear it again", "No thanks"]).await? == 1 {
            ctx.say_npc_t(VENDOR_ID, 131, "I'll explain briefly this time.$R;$PWhen you want to sell items, choose 'Sell'.$R;$RThe trade window will open,$R;move the items you want to sell to the right side,$R;and click 'Sell'.$R;$RThat's all there is to it!$R;$PWhen you want to buy something, choose 'Buy'!$R;$RThe trade window appears,$R;move the items you want to buy to the left side,$R;and click 'Buy.'$R;$RThis way you can buy what you want!$R;$PSell off the items you obtain,$R;and use that money to buy equipment.$R;$RNow good luck out there!$R;", VENDOR)?;
        }
        Ok(())
    })
}

/// Runs the next open step of the trade tutorial: sell the chocolate, buy an apple, then the closing words.
async fn shop_tutorial(ctx: &mut ScriptCtx) -> ScriptResult {
    use Beginner01::*;
    let (sold, bought) = ctx.pc_mut(|pc| (pc.c_mask.test_flag(SoldChocolate), pc.c_mask.test_flag(BoughtApple)))?;
    if !sold {
        return sell_tutorial(ctx).await;
    }
    if !bought {
        return buy_tutorial(ctx).await;
    }
    ctx.pc_mut(|pc| pc.c_mask.set_flag(ShopTutorialDone, true))?;
    ctx.say_npc_t(VENDOR_ID, 131, "Buying isn't hard either, right?$R;$PThat's how trading works, you can do it, right?$R;$PSell off the items you get and you'll have money,$R;then you can buy other equipment.$R;$RNow give it your best!$R;", VENDOR)
}

/// The sell step: hands out one chocolate on the first visit, then opens the sell window.
async fn sell_tutorial(ctx: &mut ScriptCtx) -> ScriptResult {
    use Beginner01::*;
    let fresh = ctx.pc_mut(|pc| !pc.c_mask.test_flag(ShopTutorialStarted) && !pc.c_mask.test_flag(SoldChocolate))?;
    if fresh {
        ctx.say_npc_t(VENDOR_ID, 131, "Hello!$R;$RThis is a food shop.$R;Want to know how to buy and sell items?$R;", VENDOR)?;
        match ctx.select("How about hearing the way to trade items?", "", &["I want to hear! I want to hear!", "No thanks"]).await? {
            1 => {
                // security: the start flag is re-read after the select, so the chocolate is handed out once
                if !ctx.pc_mut(|pc| pc.c_mask.test_flag(ShopTutorialStarted))? {
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(ShopTutorialStarted, true))?;
                    // gift: tutorial item, once per character under ShopTutorialStarted set in this same step
                    ctx.give_item(CHOCOLATE, 1, 0, 0)?;
                    ctx.say_npc_t(0, 0, "Obtained 'Chocolate'!$R;", " ")?;
                }
                ctx.say_npc_t(VENDOR_ID, 131, "First, let me teach you how to sell items!$R;$RTry selling the 'Chocolate' I just gave you!$R;$PMove the items you want to sell to the right window,$R;and click the 'Sell' button.$R;$REasy, right?$R;", VENDOR)?;
            }
            2 => return Ok(()),
            _ => {}
        }
    }
    ctx.open_shop_sell(VENDOR_SHOP).await?;
    if ctx.count_item(CHOCOLATE)? == 0 {
        ctx.pc_mut(|pc| pc.c_mask.set_flag(SoldChocolate, true))?;
    }
    Ok(())
}

/// The buy step: opens the buy window and marks the step done once the PC holds an apple.
async fn buy_tutorial(ctx: &mut ScriptCtx) -> ScriptResult {
    use Beginner01::*;
    if ctx.pc_mut(|pc| !pc.c_mask.test_flag(BoughtApple) && !pc.c_mask.test_flag(ShopTutorialDone))? {
        ctx.say_npc_t(VENDOR_ID, 131, "Selling isn't hard, right?$R;$RWhen you have many of something, a window pops up$R;asking how many you want to sell!$R;$PHmm... now let's try buying items?$R;$RWith the money you just earned, buy$R;an 'Apple' from me to try it out.$R;$PMove the items you want to buy to the left window,$R;and click the 'Buy' button.$R;$REasy, right?$R;", VENDOR)?;
    }
    ctx.open_shop_buy(VENDOR_SHOP).await?;
    if ctx.count_item(APPLE)? > 0 {
        ctx.pc_mut(|pc| pc.c_mask.set_flag(BoughtApple, true))?;
    }
    Ok(())
}

const EMIR_ID: u32 = 11001414;
const EMIR: &str = "Emir";
const EMIR_MENU_TITLE: &str = "Which kind of operation do you want to ask about?";
const EMIR_MENU: [&str; 5] = ["Talk/Attack", "Movement", "How to quit", "How to change maps", "Other"];
const EMIR_WELCOME: &str = "First, welcome to the world of ECO!$R;$RA magical new world is about to unfold before your eyes.$R;$PNow let me teach you some basic operations!$R;";
const EMIR_LETTER: u32 = 10043081;
const EMIR_BADGE: u32 = 10009550;

/// Emir (11001414), East Cape (map 10018103): the controls tutorial, the Emir Badge or the letter and a warp.
pub const EMIR_03: EventDef = event_def(EMIR_ID, "Script.M10018103.S11001414", EventKind::Npc, emir);

fn emir(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !talked_to_emil(ctx)? {
            emir_first_talk(ctx).await?;
        } else {
            ctx.say_npc_t(EMIR_ID, 131, "What, want me to explain again?$R;", EMIR)?;
        }
        loop {
            match ctx.select(EMIR_MENU_TITLE, "", &EMIR_MENU).await? {
                1 => ctx.say_npc_t(EMIR_ID, 131, "When you want to greet villagers,$R;or attack enemies,$R;just left-click on the target.$R;$P...You greeted me already,$R;so you must already know!$R;$PWhen the target overlaps with others,$R;right-click instead.$R;$RA window with the overlapping names appears,$R;and you can choose who to greet from there!$R;", EMIR)?,
                2 => ctx.say_npc_t(EMIR_ID, 131, "To move, just left-click on your destination.$R;$RIf you keep clicking continuously,$R;you'll automatically follow the mouse direction.$R;$PIt's tricky when there are many people around.$R;$RAt those times, use the keyboard arrow keys to move,$R;it'll be more convenient!$R;", EMIR)?,
                3 => ctx.say_npc_t(EMIR_ID, 131, "To quit the game,$R;press the ESC key in the upper-left of the keyboard...$R;$PIf you press this key...$R;Hey! Don't click it now!$R;$PThen...$R;$Rchoose between 'Return to Game' or 'Logout'$R;$Rfrom the two options.$R;$POne thing to note,$R;if you quit during a conversation,$R;you'll miss the rest of the dialogue!$R;$PLogout takes 5 seconds,$R;$Rand if you move or get attacked during it,$R;the logout will be cancelled automatically!$R;$PIn cold, hot, or underwater zones$R;where your HP gradually decreases,$R;you can't logout!$R;", EMIR)?,
                4 => ctx.say_npc_t(EMIR_ID, 131, "To move to the next map,$R;see those blue light pillars?$R;Those are 'Warp Points',$R;step on them to enter the next map!$R;$PSimilarly, step on warp points to enter shops.$R;$PIf there's no light pillar,$R;the warp point may be hidden.$R;$RIf you think there might be one,$R;try stepping around to find it,$R;you might discover something new!$R;", EMIR)?,
                _ => break,
            }
        }
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(Beginner01::GotEmilBadge))? {
            return emir_badge(ctx);
        }
        ctx.say_npc_t(EMIR_ID, 131, "Now let me explain about warp points!$R;$RJust click on that warp point,$R;and you'll proceed to the next stage!$R;$PFollow the road and you'll reach Acropolis!$R;$RDon't worry,$R;as long as you check the mini-map, you won't get lost.$R;", EMIR)
    })
}

/// The first talk: offers the tutorial; skipping it gives the letter of introduction and warps to Acropolis.
async fn emir_first_talk(ctx: &mut ScriptCtx) -> ScriptResult {
    use Beginner01::*;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(TalkedToEmil, true))?;
    ctx.say_npc_t(EMIR_ID, 131, "Hello!$R;Is this your first time here?$R;$RMy name is Emir,$R;I'm here to help beginners$R;who come to the world of ECO.$R;$PIf you're ready, let's begin the personal tutorial...$R;", EMIR)?;
    match ctx.select("Take the tutorial?", "", &["Take the tutorial", "Return to game directly"]).await? {
        1 => ctx.say_npc_t(EMIR_ID, 131, EMIR_WELCOME, EMIR)?,
        2 => {
            ctx.say_npc_t(EMIR_ID, 131, "Really, you won't hear my explanations again!$R;", EMIR)?;
            match ctx.select("Really not going to listen?", "", &["Listen first then go", "No need to listen!"]).await? {
                1 => {
                    ctx.say_npc_t(EMIR_ID, 131, "Then let's begin!$R;", EMIR)?;
                    ctx.say_npc_t(EMIR_ID, 131, EMIR_WELCOME, EMIR)?;
                }
                2 => {
                    // security: the letter flag is re-read after the last select, so the letter is handed out once
                    let first = !ctx.pc_mut(|pc| pc.c_mask.test_flag(GotEmilLetter))?;
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(GotEmilLetter, true))?;
                    ctx.play_sound(2040, false, 100, 50)?;
                    if first {
                        // gift: once per character, guarded by GotEmilLetter set in this same step
                        ctx.give_item(EMIR_LETTER, 1, 0, 0)?;
                        ctx.say_npc_t(0, 0, "Obtained 'Emir's Letter of Introduction'!$R;", " ")?;
                    }
                    ctx.say_npc_t(EMIR_ID, 131, "Got it, one last thing.$R;$PWhen you arrive at Acropolis,$R;be sure to visit the 'Tavern' or 'Tavern Branch'.$R;$PThe 'Tavern' is in the eastern part of$R;the 'Lower Town' of 'Acropolis'!$R;$RThe 'Tavern Branches' are in the central area$R;of the East, South, West, and North plains around 'Acropolis'!$R;$PI gave you a guidebook,$R;check your item window for it.$R;$P'Acropolis' is a very large city!$R;If you get lost, use the 'Guide Robot'.$R;$RThe 'Guide Robot' is a slightly strange robot,$R;and they're easy to find all over 'Acropolis'.$R;", EMIR)?;
                    ctx.say_npc_t(EMIR_ID, 131, "Now let me send you to 'Acropolis'!$R;", EMIR)?;
                    // the upper bounds are exclusive draws: x in 245..250, y in 126..131
                    let x = ctx.random(245, 249)? as u8;
                    let y = ctx.random(126, 130)? as u8;
                    ctx.warp(10023100, x, y)?;
                }
                _ => {}
            }
        }
        _ => {}
    }
    Ok(())
}

/// Hands out the Emir Badge once and points to the Item Box.
fn emir_badge(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_npc_t(EMIR_ID, 131, "Also...$R;$RGoing through the warp point ahead$R;will take you to the next map,$R;and following the road,$R;you'll reach a 'Checkpoint'!$R;$RMy companion is a Domini Boy.$R;$PHe'll teach you a lot about combat!$R;$RNow good luck!$R;", EMIR)?;
    ctx.say_npc_t(EMIR_ID, 131, "Here's a parting gift for you!$R;", EMIR)?;
    ctx.play_sound(2040, false, 100, 50)?;
    // gift: once per character, guarded by GotEmilBadge read after the last select and set in this same step
    ctx.give_item(EMIR_BADGE, 1, 0, 0)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Beginner01::GotEmilBadge, true))?;
    ctx.say_npc_t(0, 0, "Obtained 'Emir Badge'!$R;", " ")?;
    ctx.say_npc_t(EMIR_ID, 131, "Place this badge in the pink machine called$R;the 'Item Box' and you can exchange it for$R;all kinds of useful items!$R;$PTry placing the badge$R;in the 'Item Box' in front of me!$R;", EMIR)?;
    ctx.say_npc_t(EMIR_ID, 131, "Oh right!$R;$RBefore leaving, take a stroll around the village!$;You'll hear lots of useful info!$R;", EMIR)
}

const TECH_ID: u32 = 11001425;
const TECH: &str = "Equipment Technician";

/// Equipment Technician (11001425), East Cape (map 10018103): explains the Item Box and the ticket machine.
pub const TECHNICIAN_03: EventDef = event_def(TECH_ID, "Script.M10018103.S11001425", EventKind::Npc, technician);

fn technician(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !talked_to_emil(ctx)? {
            return ctx.say_npc_t(TECH_ID, 131, "Have you already greeted Emir? $R;It's best to talk to him first!$R;", TECH);
        }
        ctx.say_npc_t(TECH_ID, 131, "Alright...$R;$ROh? Hello, you're a beginner, right?$R;$PI belong to the Mechanic Guild.$R;$RI came here to check the machine status.$R;$POh? You have something to ask me?$R;", TECH)?;
        loop {
            match ctx.select("What would you like to ask?", "", &["How to use the Item Box", "How to use the Item Voucher Exchange", "Nothing to ask"]).await? {
                1 => ctx.say_npc_t(TECH_ID, 131, "The Item Box$R;$Rcan be used as long as you have an 'Emir Badge'$R;or 'Bronze Badge'!$R;$PAfter clicking the machine,$R;select the badge you want to use.$R;$PThe badge you want to use must be decided before exchanging.$R;$PAfter exchange, an item will appear!$R;$RAs for what will appear, you don't know until after exchange!$R;", TECH)?,
                2 => ctx.say_npc_t(TECH_ID, 131, "As for the Item Voucher Exchange,$R;first click on this machine,$R;then select 'Item Voucher Exchange'.$R;$PWhen you need to enter a number,$R;input the correct 'item number' in the input window.$R;$RPlease remember to confirm, otherwise you can't get the item.$R;$PYou can take your time to input,$R;but it must be correct!$R;$PAfter inputting, click 'Confirm',$R;and you can obtain the item.$R;$RThe item you got$R;can be checked in the 'Item Window'!!$R;", TECH)?,
                _ => return Ok(()),
            }
        }
    })
}

const DRAGO_ID: u32 = 11001420;
const DRAGO: &str = "Flame Drago";

/// Flame Drago (11001420), East Cape (map 10018103): the researcher's mount pet.
pub const FLAME_DRAGO_03: EventDef = event_def(DRAGO_ID, "Script.M10018103.S11001420", EventKind::Npc, flame_drago);

fn flame_drago(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let talked = talked_to_emil(ctx)?;
        ctx.say_npc_t(DRAGO_ID, 0, "...$R;", DRAGO)?;
        if talked {
            ctx.say_npc_t(11001417, 131, "This pet is called 'Flame Drago',$R;and it's a kind of 'Mount Pet'!$R;$RIts movement speed is very fast,$R;so it's convenient for traveling far!$R;$PI hear its egg was discovered$R;on Norson Island in the north of the Acronia Continent!!$R;", RESEARCHER)?;
        }
        Ok(())
    })
}

/// Item Box (11001426), East Cape (map 10018103): offers the Emil and Bronze Badge slots; neither gives anything.
pub const ITEM_BOX_03: EventDef = event_def(11001426, "Script.M10018103.S11001426", EventKind::Npc, item_box);

fn item_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.play_sound(2559, false, 100, 50)?;
        ctx.say_npc_t(0, 65535, "What amazing item could it be?$R;What an exciting item box!$R;", " ")?;
        match ctx.select("Which badge to insert?", "", &["Emil Badge", "Bronze Badge", "Not interested"]).await? {
            1 => {
                ctx.say_npc_t(0, 65535, "Not yet implemented$R;", " ")?;
                ctx.say_npc_t(0, 65535, "No Bronze Badge!$R;", " ")
            }
            2 => {
                ctx.say_npc_t(0, 65535, "Not yet implemented$R;", " ")?;
                ctx.say_npc_t(0, 65535, "No Emil Badge!$R;", " ")
            }
            _ => Ok(()),
        }
    })
}

/// Item Voucher Exchange (11001427), East Cape (map 10018103): instructions only; no exchange.
pub const TICKET_EXCHANGER_03: EventDef =
    event_def(11001427, "Script.M10018103.S11001427", EventKind::Npc, ticket_exchanger);

fn ticket_exchanger(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.play_sound(2559, false, 100, 50)?;
        match ctx.select("Welcome", "", &["Exchange Item Ticket", "View Instructions", "Nothing"]).await? {
            1 => {
                ctx.say_npc_t(0, 65535, "Wait a moment!$R;Before exchanging, please confirm$R;weight/volume/quantity carried,$R;exchange in the lightest state possible.$R;$RItems that cannot be received because$R;weight/volume/quantity exceeds the limit$R;will NOT have their item tickets restored,$R;please be careful!$R;", " ")?;
                ctx.say_npc_t(0, 65535, "Not yet implemented$R;", " ")?;
                ctx.say_npc_t(0, 65535, "Incorrect number entered!$R;$RPlease enter the number again.$R;", " ")
            }
            2 => ctx.say_npc_t(0, 65535, "The 'Item Ticket Exchange Machine' uses 'Item Tickets'$R;to exchange for the items written on them.$R;$PInsert the item ticket you have$R;into the red arrow slot above,$R;being careful not to bend it.$R;$PThen enter the 'number' printed on the ticket,$R;and finally collect your item$R;from the glass box inside the machine.$R;", " "),
            _ => Ok(()),
        }
    })
}

const LUCKY_ID: u32 = 11001423;

/// Lucky (11001423), East Cape (map 10018103): Mr. Riki's partner pet.
pub const LUCKY_03: EventDef = event_def(LUCKY_ID, "Script.M10018103.S11001423", EventKind::Npc, lucky);

fn lucky(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !talked_to_emil(ctx)? {
            return ctx.say_npc_t(LUCKY_ID, 0, "Hmm...$R;", "Lucky");
        }
        ctx.say_npc_t(LUCKY_ID, 500, "Hmm...$R;", "Lucky")?;
        ctx.say_npc_t(11001422, 131, "Ah, sorry, he might be a bit scared$R;seeing an unfamiliar face$R;$RThis little guy is named Lucky, my partner$R;$PFor a merchant, this little guy is the best,$R;if you see someone with one of these,$R;go talk to them$R;$RThey might give you a tip$R;", RIKI)
    })
}

const RURIE_ID: u32 = 11001415;
const RURIE: &str = "Rurie";

/// Rurie (11001415), East Cape (map 10018103): explains the mini-map, the camera, screenshots and settings.
pub const RURIE_03: EventDef = event_def(RURIE_ID, "Script.M10018103.S11001415", EventKind::Npc, rurie);

fn rurie(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !talked_to_emil(ctx)? {
            return ctx.say_npc_t(RURIE_ID, 131, "Have you heard everything from Emir?$R;It's best to listen to Emir's information first!", RURIE);
        }
        ctx.say_npc_t(RURIE_ID, 131, "Hello!$R;$RI'll teach you a few programs that$R;make ECO more convenient!$R;", RURIE)?;
        loop {
            match ctx.select("Which explanation would you like to hear?", "", &["About the mini-map", "About the viewpoint", "About screenshots", "About environment settings", "No need"]).await? {
                1 => ctx.say_npc_t(RURIE_ID, 131, "The mini-map is$R;a small screen displaying your position$R;and warp points on the map of your current area,$R;a very convenient feature!$R;$PClick the 'Map' key in the main window.$R;$RYou can set show/hide for the mini-map.$R;$PBy pressing the buttons in the mini-map window,$R;you can also change the size of the mini-map!$R;$RThere's a 1/4 area or whole area,$R;and the 'World Map' can be displayed in the entire window.$R;$PNow let me explain the 'dots' you see on the map.$R;$RThe arrow indicates your own position,$R;'red dots' are NPC positions,$R;'blue dots' indicate warp point positions.$R;$PIf there are party members in the same area,$R;their positions will also be displayed.$R;", RURIE)?,
                2 => ctx.say_npc_t(RURIE_ID, 131, "Now let me explain the viewpoint in the game...$R;and how to operate the camera!$R;$PTry clicking the right mouse button anywhere on the screen$R;and dragging while moving!$R;$P...$R;$PThe viewpoint changed, didn't it?$R;$RChoose your favorite viewpoint to play.$R;$PAs an addition,$R;let me teach you another convenient trick!$R;$PPlace the cursor on the ground and double-click the right mouse button,$R;and the screen will face north.$R;$RIt's good to use$R;when you're not sure which way you're facing.$R;$PIn 'Environment Settings',$R;besides north$R;you can also set the screen to face other directions!$R;$RYou can set it as you like.$R;", RURIE)?,
                3 => ctx.say_npc_t(RURIE_ID, 131, "When you want to capture the game screen,$R;click the 'PrintScreen' key on the keyboard.$R;$RClicking this saves the screen!$R;$PWhere 'PrintScreen' saves the screen,$R;depends on each person's computer settings.$R;$RYou'll know once you check the designated location!$R;", RURIE)?,
                4 => ctx.say_npc_t(RURIE_ID, 131, "In the 'Environment Settings' window$R;you can adjust the game's display or sound.$R;$PThere are buttons in the top right of the screen,$R;click the third button counting from right to left,$R;and the 'System' window will appear.$R;$P...Can you see the window?$R;$PYou can also operate it while talking to me,$R;and change settings now too.$R;$PUsing 'Low', 'Normal', 'High'$R;in the upper right of the 'System' window,$R;you can adjust general screen settings.$R;$RIf you feel the screen processing is too slow during the game,$R;try adjusting here!$R;$PAs for detailed setting methods,$R;I'll tell you when you're more familiar with the game!$R;", RURIE)?,
                _ => return Ok(()),
            }
        }
    })
}

const MANDRAGORA_ID: u32 = 11001419;
const MANDRAGORA: &str = "Mandragora Carrot";

/// Mandragora Carrot (11001419), East Cape (map 10018103): the researcher's plant pet.
pub const MANDRAGORA_03: EventDef =
    event_def(MANDRAGORA_ID, "Script.M10018103.S11001419", EventKind::Npc, mandragora);

fn mandragora(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let talked = talked_to_emil(ctx)?;
        ctx.say_npc_t(MANDRAGORA_ID, 131, "...$R;", MANDRAGORA)?;
        if talked {
            ctx.say_npc_t(11001417, 131, "This pet is called the 'Mandragora Carrot'.$R;$RIt's quite a handful to raise,$R;but for plant-related jobs,$R;it's very helpful!$R;", RESEARCHER)?;
        }
        Ok(())
    })
}

/// Mr. Riki (11001422), East Cape (map 10018103): shop signboard tips after the talk with Emir.
pub const RIKI_03: EventDef = event_def(11001422, "Script.M10018103.S11001422", EventKind::Npc, riki_03);

fn riki_03(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { riki(ctx, 11001422) })
}

/// Faist Border Guard (11001416), East Cape (map 10018103): explains the continent and its islands.
pub const BORDER_GUARD_03: EventDef =
    event_def(11001416, "Script.M10018103.S11001416", EventKind::Npc, border_guard_03);

fn border_guard_03(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { border_guard(ctx, 11001416) })
}

/// Pet Breeding Researcher (11001417), East Cape (map 10018103): explains pets and pet care.
pub const RESEARCHER_03: EventDef =
    event_def(11001417, "Script.M10018103.S11001417", EventKind::Npc, researcher_03);

fn researcher_03(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(researcher(ctx, 11001417))
}

pub static EVENTS: &[EventDef] = &[
    RIKI_02,
    BORDER_GUARD_02,
    RESEARCHER_02,
    BRIDGE_PORTAL,
    DOG_GIRL_02,
    WANWAN_02,
    FOOD_VENDOR_03,
    EMIR_03,
    TECHNICIAN_03,
    FLAME_DRAGO_03,
    ITEM_BOX_03,
    TICKET_EXCHANGER_03,
    LUCKY_03,
    RURIE_03,
    MANDRAGORA_03,
    RIKI_03,
    BORDER_GUARD_03,
    RESEARCHER_03,
];
