//! Beginner East Cape (maps 10018101 and 10018102): Emil's tutorial with the Emil Badge, the food vendor's trade
//! tutorial, the item box and ticket machine, and the townsfolk who explain the client to new players.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{event_def, EventKind};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::Beginner01;

const MR_RIKI: u32 = 11001408;
const RESEARCHER_1: u32 = 11000923;
const RESEARCHER_2: u32 = 11001403;
const RESEARCHER: &str = "Pet Breeding Researcher";

/// True once the PC has had the first talk with Emil.
fn talked_to_emil(ctx: &mut ScriptCtx) -> Result<bool, lumeris_map_core::script::ScriptError> {
    ctx.pc_mut(|pc| pc.c_mask.test_flag(Beginner01::TalkedToEmil))
}

/// Lucky: a short growl, then Mr. Riki explains him.
async fn lucky(ctx: &mut ScriptCtx, npc: u32) -> ScriptResult {
    if !talked_to_emil(ctx)? {
        return ctx.say_npc_t(npc, 0, "Hmm...$R;", "Lucky");
    }
    ctx.say_npc_t(npc, 500, "Hmm...$R;", "Lucky")?;
    ctx.say_npc_t(MR_RIKI, 131, "Ah, sorry, he might be a little scared$R;seeing an unfamiliar face$R;$RThis little guy is called Lucky, my partner$R;$PFor merchants, this little guy is the best,$R;if you see someone with this fellow,$R;talk to them$R;$RThey might give you a tip or two$R;", "Mr. Riki")
}

/// Rurie: explains the mini-map, the view, screenshots and settings until the player says no.
async fn rurie(ctx: &mut ScriptCtx, npc: u32) -> ScriptResult {
    const R: &str = "Rurie";
    if !talked_to_emil(ctx)? {
        return ctx.say_npc_t(
            npc,
            131,
            "Have you heard Emir's words?$R;Best to listen to Emir's info first!",
            R,
        );
    }
    ctx.say_npc_t(
        npc,
        131,
        "Hello!$R;$RLet me teach you a few handy tools$R;for playing ECO comfortably!$R;",
        R,
    )?;
    loop {
        let opts = [
            "About the Mini-Map",
            "About the View",
            "About Screenshots",
            "About Settings",
            "No thanks",
        ];
        match ctx.select("Which explanation would you like?", "", &opts).await? {
            1 => ctx.say_npc_t(npc, 131, "The mini-map$R;is a small screen showing your current position$R;and the location of warp points,$R;a very convenient feature!$R;$PClick the 'Map' button on the main window.$R;$RYou can toggle the mini-map on/off.$R;$PUsing the buttons on the mini-map window,$R;you can also change the size of the mini-map!$R;$RThere's a 1/4 area or full area view,$R;and the 'World Map' can be displayed in the full window.$R;$PNow let me explain the 'dots' you see on the map.$R;$RArrows show your own position,$R;'Red dots' show NPC positions,$R;'Blue dots' show warp point positions.$R;$PIf there are party members in the same area,$R;their positions will also be shown.$R;", R)?,
            2 => ctx.say_npc_t(npc, 131, "Now let me explain about the in-game view...$R;and camera operation!$R;$PJust right-click anywhere on screen$R;and drag while moving the cursor!$R;$P...$R;$PThe view changed, right?$R;$RPick a view you like and play.$R;$PA bit more,$R;let me teach you another handy trick!$R;$PAim at the ground and double right-click,$R;the screen will face north.$R;$RUseful when$R;you've lost track of which direction you're facing.$R;$PIn 'Settings',$R;besides north,$R;you can set the screen to face other directions too!$R;$RYou can configure it however you like.$R;", R)?,
            3 => ctx.say_npc_t(npc, 131, "When you want to capture the game screen,$R;press the 'PrintScreen' key on your keyboard.$R;$RPressing this saves the screen!$R;$PWhere 'PrintScreen' saves the image$R;depends on each computer's settings.$R;$RJust check the designated location and you'll find it!$R;", R)?,
            4 => ctx.say_npc_t(npc, 131, "In the 'Settings' window$R;you can adjust the game's display or sound.$R;$PThere are buttons in the upper-right of the screen,$R;click the third button from the right,$R;and the 'System' window will appear.$R;$P...Can you see the window?$R;$PYou can operate it while talking to me too,$R;you can change settings now too.$R;$PUsing 'Low' 'Normal' 'High' in the upper-right$R;of the 'System' window,$R;you can adjust general screen settings.$R;$RIf you find the screen rendering too slow during gameplay,$R;try adjusting these!$R;$PI'll tell you about detailed settings$R;after you're more familiar with the game!$R;", R)?,
            _ => return Ok(()),
        }
    }
}

/// Mandragora Carrot: silent, then the map's pet researcher explains it.
async fn mandragora(ctx: &mut ScriptCtx, npc: u32, researcher: u32) -> ScriptResult {
    const M: &str = "Mandragora Carrot";
    if !talked_to_emil(ctx)? {
        return ctx.say_npc_t(npc, 131, "...$R;", M);
    }
    ctx.say_npc_t(npc, 131, "...$R;", M)?;
    ctx.say_npc_t(researcher, 131, "This pet is called the 'Mandragora Carrot'.$R;$RIt's quite a handful to raise,$R;but for plant-related jobs,$R;it's very helpful!$R;", RESEARCHER)
}

// ---- East Cape (10018101) ----------------------------------------------------------------------------------------

/// Lucky (11000929), East Cape (map 10018101): Mr. Riki's partner pet.
pub const LUCKY_1: EventDef = event_def(
    11000929,
    "Script.M10018101.S11000929",
    EventKind::Npc,
    lucky_1,
);

fn lucky_1(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(lucky(ctx, 11000929))
}

/// Rurie (11000921), East Cape (map 10018101): explains the client tools.
pub const RURIE_1: EventDef = event_def(
    11000921,
    "Script.M10018101.S11000921",
    EventKind::Npc,
    rurie_1,
);

fn rurie_1(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(rurie(ctx, 11000921))
}

/// Mandragora Carrot (11000925), East Cape (map 10018101): a pet the researcher explains.
pub const MANDRAGORA_1: EventDef = event_def(
    11000925,
    "Script.M10018101.S11000925",
    EventKind::Npc,
    mandragora_1,
);

fn mandragora_1(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(mandragora(ctx, 11000925, RESEARCHER_1))
}

/// Mr. Riki (11000928), East Cape (map 10018101): explains shop signboards.
pub const MR_RIKI_1: EventDef = event_def(
    11000928,
    "Script.M10018101.S11000928",
    EventKind::Npc,
    mr_riki_1,
);

fn mr_riki_1(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !talked_to_emil(ctx)? {
            return ctx.say_t(
                131,
                "Haven't said hi to Emir yet?$R;Go to Emir first!$R;",
                "Mr. Riki",
            );
        }
        ctx.say_t(131, "Hey, going well so far?$R;$RThis is my father's shop,$R;next time you come to East Cape, be sure to drop by!$R;$PSee the shop signboard?$R;$RMost merchant shops have this kind of signboard.$R;$PSo when you visit a city for the first time,$R;you can quickly tell what each shop sells.$R;$PSee, the shop on the right has a sign too!$R;$RThat's the sign for 'Item Refiner'$R;and 'Appraiser'.$R;$P'Weapon Shop' and 'Antique Shop'$R;also have specific signs!$R;$RCheck them out at Acropolis,$R;it'll help you on your journey.$R;", "Mr. Riki")
    })
}

/// Faist Border Guard (11000922), East Cape (map 10018101): explains the continent and its islands.
pub const BORDER_GUARD_1: EventDef = event_def(
    11000922,
    "Script.M10018101.S11000922",
    EventKind::Npc,
    border_guard_1,
);

fn border_guard_1(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        const G: &str = "Faist Border Guard";
        if !talked_to_emil(ctx)? {
            return ctx.say_t(131, "That fast? Haven't talked to Emir yet?$R;", G);
        }
        ctx.say_t(131, "Hello!$R;$RThis bridge connects to Faist Island,$R;but you can't pass through yet!$R;$PThe view of Faist Island when it's open!$R;$RThe vast scenery is spectacular!!$R;If you want to go, build up your strength first!$R;$POh!$R;Are you not too familiar with this world?$R;$RThis world consists of one big continent called$R;the 'Acronia Continent' and$R;the many islands around it!$R;$PIn the center of the Acronia Continent is 'Acropolis',$R;$Rgo there first to build up strength!$R;$PThis place is the eastern side of the Acronia Continent,$R;called 'East Cape'.$R;$RView the entire continent map$R;in the mini-map window,$R;and you can quickly find your current position!$R;$PKnow how to use the mini-map?$R;Go find that Domini Girl over there,$R;she'll explain it carefully.$R;$PWhile looking at the entire continent map,$R;listen to her explanation!$R;$RThe big bridge next to us$R;connects the Acronia Continent$R;to 'Faist Island'.$R;$PNorth of the Acronia Continent$R;is 'Norson Island',$R;$Rsouth is 'Einsaus Volcano Island',$R;$Rsouthwest is 'Mogo Island'.$R;$POnce you've grown strong, go visit each one!$R;", G)
    })
}

/// Pet Breeding Researcher (11000923), East Cape (map 10018101): explains pets and pet care.
pub const RESEARCHER_EVENT_1: EventDef = event_def(
    RESEARCHER_1,
    "Script.M10018101.S11000923",
    EventKind::Npc,
    researcher_1,
);

fn researcher_1(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !talked_to_emil(ctx)? {
            return ctx.say_t(131, "What? Heard Emir's explanation?$R;", RESEARCHER);
        }
        ctx.say_t(
            131,
            "Hello,$R;interested in these little ones?$R;",
            RESEARCHER,
        )?;
        loop {
            let opts = ["Hear about pets", "Hear about pet care tips", "Not now"];
            match ctx.select("Want to hear about pets?", "", &opts).await? {
                1 => ctx.say_t(131, "In ECO, you can also raise pets$R;$PBesides these, there are many other types of pets$R;$RHow about adventuring with your favorite pet?$R;$PBeing with pets$R;can boost certain abilities$R;$Ror they can help you in battle$R;$PThere are also rideable 'Mount Pets'$R;$RThe 'Flame Drago' and$R;'Riding Crawler' next to me are 'Mount Pets'$R;Lastly there's a pet called 'Cait Sith'$R;$PYou must've seen it when talking to Emir, right?$R;It's the little one floating next to Emir$R;It's called a 'Cait Sith'$R;There are other pets too, find them yourself$R;", RESEARCHER)?,
                2 => ctx.say_t(131, "Raising pets is also related to your job$R;$RYou can have it attack$R;but you can't use the pet's 'skills'$R;$R...there are situations like that too$R;$PBut to have it stay with you,$R;building affection is most important$R;'A pet you love' is the best one$R;$RRaise it with affection$R;$PA pet raised with affection$R;is stronger in 'battle'$R;$PThere are also those situations$R;$RPets also have suitable places to be raised$R;Refer to the instructions when raising them$R;", RESEARCHER)?,
                _ => return Ok(()),
            }
        }
    })
}

/// Dog-Loving Girl (11000927), East Cape (map 10018101): explains emotes.
pub const DOG_GIRL_1: EventDef = event_def(
    11000927,
    "Script.M10018101.S11000927",
    EventKind::Npc,
    dog_girl_1,
);

fn dog_girl_1(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        const D: &str = "Dog-Loving Girl";
        if !talked_to_emil(ctx)? {
            return ctx.say_t(
                0,
                "So cute!!$R;$R(...She seems totally oblivious to her surroundings.)$R;",
                D,
            );
        }
        ctx.say_t(0, "So cute!$R;$RDid you need something from me?$R;", D)?;
        if ctx
            .select(
                "What are you looking at?",
                "",
                &["What's that 'note'?", "Nothing"],
            )
            .await?
            == 1
        {
            ctx.say_t(0, "These are 'Emotes'!$R;$ROpen the 'Emote' window$R;and you can use them easily.$R;$PSee that big chat window$R;next to it?$R;$RTo open the 'Emote' window,$R;click the smiley face icon$R;on the right side of the chat window.$R;$PIn the 'Emote' and 'Action' windows,$R;double-click the icon you want to use.$R;$PEasy, right?$R;$RWhen chatting with friends,$R;using various emotes$R;makes it more fun!$R;", D)?;
        }
        Ok(())
    })
}

/// Wanwan (11000924), East Cape (map 10018101): a pet the researcher explains.
pub const WANWAN_1: EventDef = event_def(
    11000924,
    "Script.M10018101.S11000924",
    EventKind::Npc,
    wanwan_1,
);

fn wanwan_1(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !talked_to_emil(ctx)? {
            return ctx.say_t(0, "Woof woof!$R;", "Wanwan");
        }
        ctx.say_t(0, "Woof woof!$R;", "Wanwan")?;
        ctx.say_npc_t(RESEARCHER_1, 131, "This dog-like pet is called 'Wanwan',$R;and there are other types as well.$R;$RDepending on your job,$R;pets can also help out in battle!!$R;", RESEARCHER)
    })
}

// ---- East Cape (10018102) ----------------------------------------------------------------------------------------

const VENDOR: &str = "East Cape Food Vendor";
const VENDOR_SHOP: u32 = 188;
const CHOCOLATE: u32 = 10009200;
const APPLE: u32 = 10002800;

/// East Cape Food Vendor (11001410), East Cape (map 10018102): the sell-then-buy trade tutorial.
pub const FOOD_VENDOR_2: EventDef = event_def(
    11001410,
    "Script.M10018102.S11001410",
    EventKind::Npc,
    food_vendor_2,
);

fn food_vendor_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !talked_to_emil(ctx)? {
            return ctx.say_t(131, "Haven't heard Emir's explanation yet?$R;$RCome back after you've finished listening!$R;", VENDOR);
        }
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(Beginner01::ShopTutorialDone))? {
            return trade_tutorial(ctx).await;
        }
        if ctx
            .select(
                "Want to hear it again?",
                "",
                &["Hear it again", "No thanks"],
            )
            .await?
            == 1
        {
            ctx.say_t(131, "I'll explain briefly this time.$R;$PWhen you want to sell items, choose 'Sell'.$R;$RThe trade window will open,$R;move the items you want to sell to the right side,$R;and click 'Sell'.$R;$RThat's all there is to it!$R;$PWhen you want to buy something, choose 'Buy'!$R;$RThe trade window appears,$R;move the items you want to buy to the left side,$R;and click 'Buy.'$R;$RThis way you can buy what you want!$R;$PSell off the items you obtain,$R;and use that money to buy equipment.$R;$RNow good luck out there!$R;", VENDOR)?;
        }
        Ok(())
    })
}

/// Runs the next open step: sell the chocolate, buy an apple, then mark the tutorial done.
async fn trade_tutorial(ctx: &mut ScriptCtx) -> ScriptResult {
    use Beginner01::*;
    let (sold, bought) = ctx.pc_mut(|pc| {
        (
            pc.c_mask.test_flag(SoldChocolate),
            pc.c_mask.test_flag(BoughtApple),
        )
    })?;
    if !sold {
        return sell_tutorial(ctx).await;
    }
    if !bought {
        return buy_tutorial(ctx).await;
    }
    ctx.pc_mut(|pc| pc.c_mask.set_flag(ShopTutorialDone, true))?;
    ctx.say_t(131, "Buying isn't hard either, right?$R;$PThat's how trading works, you can do it, right?$R;$PSell off the items you get and you'll have money,$R;then you can buy other equipment.$R;$RNow give it your best!$R;", VENDOR)
}

/// Hands out one Chocolate on the first try, then opens the sell window; an empty bag of it marks the step done.
async fn sell_tutorial(ctx: &mut ScriptCtx) -> ScriptResult {
    use Beginner01::*;
    let (started, sold) = ctx.pc_mut(|pc| {
        (
            pc.c_mask.test_flag(ShopTutorialStarted),
            pc.c_mask.test_flag(SoldChocolate),
        )
    })?;
    if !started && !sold {
        ctx.say_t(
            131,
            "Hello!$R;$RThis is a food shop.$R;Want to know how to buy and sell items?$R;",
            VENDOR,
        )?;
        match ctx
            .select(
                "How about hearing the way to trade items?",
                "",
                &["I want to hear! I want to hear!", "No thanks"],
            )
            .await?
        {
            1 => {
                // security: the start flag is read again after the menu, so the Chocolate is handed out once
                if !ctx.pc_mut(|pc| pc.c_mask.test_flag(ShopTutorialStarted))? {
                    // gift: once per character, guarded by ShopTutorialStarted
                    ctx.give_item(CHOCOLATE, 1, 0, 0)?;
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(ShopTutorialStarted, true))?;
                }
                ctx.say_npc_t(0, 0, "Obtained 'Chocolate'!$R;", " ")?;
                ctx.say_t(131, "First, let me teach you how to sell items!$R;$RTry selling the 'Chocolate' I just gave you!$R;$PMove the items you want to sell to the right window,$R;and click the 'Sell' button.$R;$REasy, right?$R;", VENDOR)?;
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

/// Opens the buy window; an Apple in the bag afterwards marks the step done.
async fn buy_tutorial(ctx: &mut ScriptCtx) -> ScriptResult {
    use Beginner01::*;
    let (bought, done) = ctx.pc_mut(|pc| {
        (
            pc.c_mask.test_flag(BoughtApple),
            pc.c_mask.test_flag(ShopTutorialDone),
        )
    })?;
    if !bought && !done {
        ctx.say_t(131, "Selling isn't hard, right?$R;$RWhen you have many of something, a window pops up$R;asking how many you want to sell!$R;$PHmm... now let's try buying items?$R;$RWith the money you just earned, buy$R;an 'Apple' from me to try it out.$R;$PMove the items you want to buy to the left window,$R;and click the 'Buy' button.$R;$REasy, right?$R;", VENDOR)?;
    }
    ctx.open_shop_buy(VENDOR_SHOP).await?;
    if ctx.count_item(APPLE)? > 0 {
        ctx.pc_mut(|pc| pc.c_mask.set_flag(BoughtApple, true))?;
    }
    Ok(())
}

const EMIL_ID: u32 = 11001400;
const EMIL_GUIDEBOOK: u32 = 10043081;
const EMIL_BADGE: u32 = 10009550;
const WELCOME: &str = "First, welcome to the world of ECO!$R;$RA magical new world is about to unfold before your eyes.$R;$PNow let me teach you some basic operations!$R;";

/// Emir (11001400), East Cape (map 10018102): the first-talk tutorial, the controls help and the Emil Badge gift.
pub const EMIL_2: EventDef = event_def(
    EMIL_ID,
    "Script.M10018102.S11001400",
    EventKind::Npc,
    emil_2,
);

fn emil_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !talked_to_emil(ctx)? {
            first_talk(ctx).await?;
        } else {
            ctx.say_t(131, "What, want me to explain again?$R;", "Emir")?;
        }
        loop {
            let opts = [
                "Talk/Attack",
                "Movement",
                "How to quit",
                "How to change maps",
                "Other",
            ];
            match ctx.select("Which kind of operation do you want to ask about?", "", &opts).await? {
                1 => ctx.say_t(131, "When you want to greet villagers,$R;or attack enemies,$R;just left-click on the target.$R;$P...You greeted me already,$R;so you must already know!$R;$PWhen the target overlaps with others,$R;right-click instead.$R;$RA window with the overlapping names appears,$R;and you can choose who to greet from there!$R;", "Emir")?,
                2 => ctx.say_t(131, "To move, just left-click on your destination.$R;$RIf you keep clicking continuously,$R;you'll automatically follow the mouse direction.$R;$PIt's tricky when there are many people around.$R;$RAt those times, use the keyboard arrow keys to move,$R;it'll be more convenient!$R;", "Emir")?,
                3 => ctx.say_t(131, "To quit the game,$R;press the ESC key in the upper-left of the keyboard...$R;$PIf you press this key...$R;Hey! Don't click it now!$R;$PThen...$R;$Rchoose between 'Return to Game' or 'Logout'$R;$Rfrom the two options.$R;$POne thing to note,$R;if you quit during a conversation,$R;you'll miss the rest of the dialogue!$R;$PLogout takes 5 seconds,$R;$Rand if you move or get attacked during it,$R;the logout will be cancelled automatically!$R;$PIn cold, hot, or underwater zones$R;where your HP gradually decreases,$R;you can't logout!$R;", "Emir")?,
                4 => ctx.say_t(131, "To move to the next map,$R;see those blue light pillars?$R;Those are 'Warp Points',$R;step on them to enter the next map!$R;$PSimilarly, step on warp points to enter shops.$R;$PIf there's no light pillar,$R;the warp point may be hidden.$R;$RIf you think there might be one,$R;try stepping around to find it,$R;you might discover something new!$R;", "Emir")?,
                _ => break,
            }
        }
        // the flag is read after the last menu, and no wait follows before the gift
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(Beginner01::GotEmilBadge))? {
            return give_badge(ctx);
        }
        ctx.say_t(131, "Now let me explain about warp points!$R;$RJust click on that warp point,$R;and you'll proceed to the next stage!$R;$PFollow the road and you'll reach Acropolis!$R;$RDon't worry,$R;as long as you check the mini-map, you won't get lost.$R;", "Emir")
    })
}

/// The first talk: sets the talked flag, then either starts the tutorial or, when skipped twice, gives the
/// guidebook and warps to Acropolis. The controls menu still follows the warp.
async fn first_talk(ctx: &mut ScriptCtx) -> ScriptResult {
    use Beginner01::*;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(TalkedToEmil, true))?;
    ctx.say_t(131, "Hello!$R;Is this your first time here?$R;$RMy name is Emir,$R;I'm here to help beginners$R;who come to the world of ECO.$R;$PIf you're ready, let's begin the personal tutorial...$R;", "Emir")?;
    match ctx
        .select(
            "Take the tutorial?",
            "",
            &["Take the tutorial", "Return to game directly"],
        )
        .await?
    {
        1 => return ctx.say_t(131, WELCOME, "Emir"),
        2 => {}
        _ => return Ok(()),
    }
    ctx.say_t(
        131,
        "Really, you won't hear my explanations again!$R;",
        "Emir",
    )?;
    match ctx
        .select(
            "Really not going to listen?",
            "",
            &["Listen first then go", "No need to listen!"],
        )
        .await?
    {
        1 => {
            ctx.say_t(131, "Then let's begin!$R;", "Emir")?;
            return ctx.say_t(131, WELCOME, "Emir");
        }
        2 => {}
        _ => return Ok(()),
    }
    ctx.play_sound(2040, false, 100, 50)?;
    // security: the guidebook flag is read after the last menu, so the guidebook is handed out once
    if !ctx.pc_mut(|pc| pc.c_mask.test_flag(GotEmilLetter))? {
        // gift: once per character, guarded by GotEmilLetter
        ctx.give_item(EMIL_GUIDEBOOK, 1, 0, 0)?;
        ctx.pc_mut(|pc| pc.c_mask.set_flag(GotEmilLetter, true))?;
    }
    ctx.say_npc_t(0, 0, "Obtained 'Emir's Guidebook'!$R;", " ")?;
    ctx.say_t(131, "Got it, one last thing.$R;$PWhen you arrive at Acropolis,$R;be sure to visit the 'Tavern' or 'Tavern Branch'.$R;$PThe 'Tavern' is in the eastern part of$R;the 'Lower Town' of 'Acropolis'!$R;$RThe 'Tavern Branches' are in the central area$R;of the East, South, West, and North plains around 'Acropolis'!$R;$PI gave you a guidebook,$R;check your item window for it.$R;$P'Acropolis' is a very large city!$R;If you get lost, use the 'Guide Robot'.$R;$RThe 'Guide Robot' is a slightly strange robot,$R;and they're easy to find all over 'Acropolis'.$R;", "Emir")?;
    ctx.say_t(131, "Now let me send you to 'Acropolis'!$R;", "Emir")?;
    let x = ctx.random(245, 249)? as u8;
    let y = ctx.random(126, 130)? as u8;
    ctx.warp(10023100, x, y)
}

/// Gives the Emil Badge once and points to the item box.
fn give_badge(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "Also...$R;$RGoing through the warp point ahead$R;will take you to the next map,$R;and following the road,$R;you'll reach a 'Checkpoint'!$R;$RMy companion is a Domini Boy.$R;$PHe'll teach you a lot about combat!$R;$RNow good luck!$R;", "Emir")?;
    ctx.say_t(131, "Here's a parting gift for you!$R;", "Emir")?;
    ctx.play_sound(2040, false, 100, 50)?;
    // gift: once per character, guarded by GotEmilBadge
    ctx.give_item(EMIL_BADGE, 1, 0, 0)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Beginner01::GotEmilBadge, true))?;
    ctx.say_npc_t(0, 0, "Obtained 'Emir Badge'!$R;", " ")?;
    ctx.say_t(131, "Place this badge in the pink machine called$R;the 'Item Box' and you can exchange it for$R;all kinds of useful items!$R;$PTry placing the badge$R;in the 'Item Box' in front of me!$R;", "Emir")?;
    ctx.say_t(131, "Oh right!$R;$RBefore leaving, take a stroll around the village!$;You'll hear lots of useful info!$R;", "Emir")
}

/// Equipment Technician (11001411), East Cape (map 10018102): explains the item box and ticket machine.
pub const TECHNICIAN_2: EventDef = event_def(
    11001411,
    "Script.M10018102.S11001411",
    EventKind::Npc,
    technician_2,
);

fn technician_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        const T: &str = "Equipment Technician";
        if !talked_to_emil(ctx)? {
            return ctx.say_t(
                131,
                "Have you greeted Emir yet?$R;Best to talk to him first!$R;",
                T,
            );
        }
        ctx.say_t(131, "Alright...$R;$ROh? Hello, you're a beginner, right?$R;$PI belong to the Mechanics Guild.$R;$RCame here to check on machine status.$R;$POh? You needed something?$R;", T)?;
        loop {
            let opts = [
                "How to use the Item Box",
                "How to use the Item Voucher Exchange",
                "Nothing to ask",
            ];
            match ctx.select("What would you like to ask?", "", &opts).await? {
                1 => ctx.say_t(131, "The Item Box$R;$Rcan be used as long as you have an 'Emir Badge' or$R;'Bronze Badge'!$R;$PAfter clicking the machine,$R;choose which badge you want to use.$R;$PYou must decide which badge to use before exchanging.$R;$PAfter exchanging, items will appear!$R;$RBut what items will appear is unknown until you exchange!$R;", T)?,
                2 => ctx.say_t(131, "As for the Item Voucher Exchange,$R;first click the machine,$R;then select 'Item Voucher Exchange'.$R;$PWhen prompted to enter a number,$R;input the correct 'Item Number' in the input window.$R;$RPlease double-check, otherwise you won't get the item.$R;$PYou can take your time entering it,$R;but it must be correct!$R;$PAfter entering, click 'Confirm',$R;and you'll receive the item.$R;$RThe items you receive$R;can be checked in the 'Item Window'!!$R;", T)?,
                _ => return Ok(()),
            }
        }
    })
}

/// Flame Drago (11001406), East Cape (map 10018102): a mount pet the researcher explains.
pub const FLAME_DRAGO_2: EventDef = event_def(
    11001406,
    "Script.M10018102.S11001406",
    EventKind::Npc,
    flame_drago_2,
);

fn flame_drago_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !talked_to_emil(ctx)? {
            return ctx.say_t(0, "...$R;", "Flame Drago");
        }
        ctx.say_t(0, "...$R;", "Flame Drago")?;
        ctx.say_npc_t(RESEARCHER_2, 131, "This pet is called 'Flame Drago',$R;it's a type of 'Mount Pet'!$R;$RIts movement speed is very fast,$R;very convenient for going far away!$R;$PI heard its eggs were discovered$R;in Norson Island, north of the Acronia Continent!!$R;", RESEARCHER)
    })
}

/// Item Box (11001412), East Cape (map 10018102): badge item box, not in service; neither slot gives anything.
pub const ITEM_BOX_2: EventDef = event_def(
    11001412,
    "Script.M10018102.S11001412",
    EventKind::Npc,
    item_box_2,
);

fn item_box_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.play_sound(2559, false, 100, 50)?;
        ctx.say_npc_t(
            0,
            65535,
            "What amazing item could it be?$R;What an exciting item box!$R;",
            " ",
        )?;
        match ctx
            .select(
                "Which badge to insert?",
                "",
                &["Emil Badge", "Bronze Badge", "Not interested"],
            )
            .await?
        {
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

/// Item Ticket Exchange Machine (11001413), East Cape (map 10018102): instructions only; no exchange.
pub const TICKET_EXCHANGER_2: EventDef = event_def(
    11001413,
    "Script.M10018102.S11001413",
    EventKind::Npc,
    ticket_exchanger_2,
);

fn ticket_exchanger_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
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

/// Lucky (11001409), East Cape (map 10018102): Mr. Riki's partner pet.
pub const LUCKY_2: EventDef = event_def(
    11001409,
    "Script.M10018102.S11001409",
    EventKind::Npc,
    lucky_2,
);

fn lucky_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(lucky(ctx, 11001409))
}

/// Rurie (11001401), East Cape (map 10018102): explains the client tools.
pub const RURIE_2: EventDef = event_def(
    11001401,
    "Script.M10018102.S11001401",
    EventKind::Npc,
    rurie_2,
);

fn rurie_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(rurie(ctx, 11001401))
}

/// Mandragora Carrot (11001405), East Cape (map 10018102): a pet the researcher explains.
pub const MANDRAGORA_2: EventDef = event_def(
    11001405,
    "Script.M10018102.S11001405",
    EventKind::Npc,
    mandragora_2,
);

fn mandragora_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(mandragora(ctx, 11001405, RESEARCHER_2))
}

pub static EVENTS: &[EventDef] = &[
    LUCKY_1,
    RURIE_1,
    MANDRAGORA_1,
    MR_RIKI_1,
    BORDER_GUARD_1,
    RESEARCHER_EVENT_1,
    DOG_GIRL_1,
    WANWAN_1,
    FOOD_VENDOR_2,
    EMIL_2,
    TECHNICIAN_2,
    FLAME_DRAGO_2,
    ITEM_BOX_2,
    TICKET_EXCHANGER_2,
    LUCKY_2,
    RURIE_2,
    MANDRAGORA_2,
];
