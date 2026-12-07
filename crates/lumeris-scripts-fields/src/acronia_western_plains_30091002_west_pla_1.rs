//! West Plains Beginner School teacher, the Iron South Highway warning sign, and the Gunkan Island NPCs: the assault
//! corps, the airport border guard, the furniture craftsman, the dark merchant and the signposts.

use futures::future::BoxFuture;
use lumeris_db::global::{PcGender, PcJob};
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::{Beginner02, FGarden, JJDFlags, JJJRFlags, Knights};

// ---- West Plains Beginner School: Teacher (11000979) ---------------------------------------------------------------

const TEACHER: u32 = 11000979;
const ASK: &str = "What would you like to ask?";
const MAIN_PAGE: [&str; 9] = [
    "What should I do at the very beginning?",
    "How to get to the Upper City",
    "What are the benefits of joining the army?",
    "Which class is better?",
    "How can I make a lot of money...",
    "How do I open a 'Wooden Box'?",
    "Skip to question page",
    "It's so hard...",
    "Never mind",
];
const QUESTION_PAGE: [&str; 8] = [
    "I want to make friends...",
    "How do I form a party??",
    "What is the Knights Drill?",
    "I want to keep a pet!",
    "I want to own an Action Doll",
    "Back to main page",
    "About the difficult parts...",
    "Never mind",
];
const HARD_PAGE: [&str; 8] = [
    "Can't use skills",
    "Can't walk because of statues and bulletin boards...",
    "Equipment is broken",
    "Pet entered sleep state",
    "Too much luggage to carry",
    "Back to main page",
    "Question page",
    "Never mind",
];

/// Teacher (11000979), West Plains Beginner School (map 30091002): greets beginners once, then answers questions.
pub const TEACHER_WEST: EventDef = event_def(
    TEACHER,
    "Script.M30091002.S11000979",
    EventKind::Npc,
    teacher,
);

fn teacher_say(ctx: &mut ScriptCtx, msg: &str) -> ScriptResult {
    ctx.say_npc_t(TEACHER, 131, msg, "Teacher")
}

fn teacher(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(Beginner02::TalkedToTeacher))? {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Beginner02::TalkedToTeacher, true))?;
            return teacher_say(
                ctx,
                "Hello!$R;$RThis is your first time here, right?$R;$PThis is the 'Beginner School'$R;set up to help beginners$R;who come to 'Acropolis'!$R;$PIf you ever need help,$R;please come here!$R;",
            );
        }
        teacher_say(ctx, "Hello!$R;$RIs there anything you'd like to ask?$R;")?;
        let mut sel = ctx.select(ASK, "", &MAIN_PAGE).await?;
        while sel != 9 {
            match sel {
                1 => teacher_say(
                    ctx,
                    "Mm! When you're starting out,$R;doing about 3 'Quests' is a good idea!$R;$RBecause you can earn experience and gold!$R;$PAlso, talk to the people in the city,$R;and visit all the places you can go...$R;$RThese two points are also very important!$R;$POn the minimap, the 'red dots' are NPC locations,$R;and the 'blue dots' are warp point locations.$R;$RUse them as a reference!$R;",
                )?,
                2 => teacher_say(
                    ctx,
                    "Were you stopped by the guard$R;at the entrance to the 'Upper City'?$R;$RYou must find it strange.$R;'Acropolis' is a free trade city,$R;yet you can't move around freely...$R;$P...Go ask the$R;'Know-it-all' in the 'Lower City'.$R;$RHe'll tell you$R;how to get an 'Acropolis Pass'.$R;",
                )?,
                3 => teacher_say(
                    ctx,
                    "You mean the 'Acronia Mixed Knights Order'?$R;Were you recruited at the 'Knights Palace'?$R;$RHmm... as for the benefits,$R;I'd say...$R;you can freely enter and leave the country your army belongs to?$R;$PBesides that,$R;you can also take on special army 'Quests'.$R;In your home country,$R;there are also army-only special shops!$R;$PAnd even at the 'Knights Drill',$R;your army and other armies aren't restricted from participating,$R;and you won't be locked out of other countries,$R;so don't worry!$R;$PAs for downsides... well...$R;$RSome residents in the city$R;don't really like the 'Acronia Mixed Knights Order'!$R;",
                )?,
                4 => teacher_say(
                    ctx,
                    "If you haven't decided on a class yet...$R;$RAt the start,$R;I recommend a warrior-type class like$R;'Swordsman' or 'Knight'!$R;It's easier to get used to the environment.$R;",
                )?,
                5 => teacher_say(
                    ctx,
                    "You finished 3 'Quests' already?$R;Hehe!$R;$RFirst, smash the 'Wooden Boxes' in the$R;east, south, west, and north plains of 'Acropolis'!$R;$PAfter smashing the boxes, you'll get a 'Wooden Box'!$R;If you can sell it to a merchant for a good price,$R;it must be a good item!$R;",
                )?,
                6 => teacher_say(
                    ctx,
                    "Maybe you haven't seen a 'Wooden Box' yet?$R;$RBut 'Treasure Chests' and 'Containers'$R;also hold all kinds of items inside!$R;$PIf you ask the 'Item Refiner' for help,$R;he'll open the box for you.$R;$RIf you walk a bit toward the city,$R;you should see a person wearing glasses$R;who looks like a craftsman.$R;$PInside 'Wooden Boxes', 'Treasure Chests',$R;and 'Containers',$R;sometimes there are very rare items!$R;$PEven though you don't know the value of the items inside yet,$R;$Rwhen you find out what valuable items might be in there,$R;don't sell the 'Wooden Box' off,$R;having the refiner open it for you might be better!$R;",
                )?,
                7 => return question_page(ctx).await,
                8 => return hard_page(ctx).await,
                _ => {}
            }
            sel = ctx.select(ASK, "", &MAIN_PAGE).await?;
        }
        Ok(())
    })
}

/// The question page; "Back to main page" ends the talk.
fn question_page(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let mut sel = ctx.select(ASK, "", &QUESTION_PAGE).await?;
        while sel != 6 {
            match sel {
                1 => teacher_say(
                    ctx,
                    "Don't be shy, just speak up!$R;$PThat said, it does take a bit of courage, doesn't it?$R;$PIf you're afraid to talk to people,$R;let me introduce a feature!$R;$RTry using the$R;'Bulletin Board' and 'Advertisement Directory'!$R;$PThe 'Bulletin Board' can be found$R;in the 'Upper City' and many other places.$R;$RPost on the bulletin board to recruit friends or$R;ask questions, and$R;others will kindly answer you!$R;$PAs for the 'Advertisement Directory',$R;right-click on yourself to bring up the menu,$R;and select 'Advertisement Directory' from the menu.$R;$PA window for the advertisement directory will appear,$R;then choose 'Register Recruitment Ad',$R;and type whatever you want to say.$R;",
                )?,
                2 => teacher_say(
                    ctx,
                    "If you want to invite someone to your party,$R;right-click on them$R;and select 'Invite to Party'!$R;$RA party invite window will appear for them.$R;If you suddenly invite someone, you might startle them.$R;So before inviting,$R;it's better to talk to them first and get permission,$R;then send the invite!$R;$POnce they accept the invitation,$R;the two of you have formed a party!$R;$RThe one who sent the invite$R;becomes the 'Party Leader'.$R;So you'd be the leader, right?$R;$PThe leader can$R;'Change Party Name' and 'Disband Party'!$R;$PIf you receive an invitation instead,$R;you'll become a 'Party Member'.$R;$PWhen you don't want to be in the party anymore,$R;you can 'Leave Party'!$R;$REither way,$R;to manage your party, just click on yourself$R;and select from the menu.$R;",
                )?,
                3 => teacher_say(
                    ctx,
                    "Did you hear the broadcast?$R;$RThe 'Knights Drill',$R;simply put,$R;is when players are divided into east, south, west, and north armies$R;for a mock battle.$R;$PWhether or not you've joined the Knights Order,$R;you can choose any of the four groups$R;(east, south, west, north) to participate!$R;$PEquipment durability won't decrease,$R;and there's no penalty for dying,$R;so don't worry, just go and have fun!$R;$PIn the 'Lower City' of 'Acropolis',$R;to the north there's a 'Fortune Telling Shop'!$R;$RIn front of the warp point to the right of that shop,$R;they're accepting registrations!$R;$RNext time you hear the broadcast, go check it out!$R;",
                )?,
                4 => teacher_say(
                    ctx,
                    "Hmm, there are many kinds of pets...$R;$RBut going to the 'Player Shop' to buy one$R;is the simplest way.$R;$PIf you want to buy from a shop,$R;you can go to the 'Pet Shop' in 'East Cape'.$R;$PThey sell puppies there!$R;Some pets are also very rare.$R;$RIf you see someone on the road$R;with the type of pet you like,$R;go ask them how to get one!$R;",
                )?,
                5 => teacher_say(
                    ctx,
                    "I heard that in the 'Upper City' of 'Acropolis'$R;there's a girl who hands out Action Dolls...$R;$PI think her name is... Elena?$R;I heard she's a cute Tedanian girl.$R;$RGo see her sometime!$R;",
                )?,
                7 => return hard_page(ctx).await,
                8 => return Ok(()),
                _ => {}
            }
            sel = ctx.select(ASK, "", &QUESTION_PAGE).await?;
        }
        Ok(())
    })
}

/// The page about the difficult parts; "Back to main page" ends the talk.
fn hard_page(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let mut sel = ctx.select(ASK, "", &HARD_PAGE).await?;
        while sel != 6 {
            match sel {
                1 => teacher_say(
                    ctx,
                    "Can't use skills?$R;$RThere could be three reasons.$R;$PFirst,$R;you don't have enough MP or SP to use the skill.$R;$PSecond,$R;you don't meet the skill's 'Requirements'.$R;$RFor example, without even a weapon,$R;you can't use a skill like 'Whirlwind Sword',$R;of course not!$R;$PFinally, the third reason,$R;you're missing the 'Catalyst Item' required to use the skill.$R;$RFor some skills, every time you use them,$R;you need a 'Catalyst Item'.$R;Among 'Catalyst Items',$R;there are things like 'Poison' and 'Time Bomb'.$R;$PRegarding 'Requirements' or 'Catalyst Items',$R;right-click on the skill icon$R;and the 'Skill Window' will explain it.$R;Have a look when you have time!$R;",
                )?,
                2 => teacher_say(
                    ctx,
                    "Ah...!$R;'Acronia Eastern Plains' has a lot$R;of statues and bulletin boards,$R;so it's really hard to walk through.$R;$PIn that case, just go to the third item in the system window$R;and set 'Statue Display' to 'Hide'.$R;$PYou can also set bulletin boards to be hidden,$R;or use the mouse to set whether other people's bulletin boards$R;or ads are displayed.$R;$POr set pet speech$R;to not display in the chat log, etc.$R;$RJust set it according to your preference!$R;",
                )?,
                3 => teacher_say(
                    ctx,
                    "When equipment durability drops to 0,$R;the icon turns semi-transparent and you can't equip it.$R;$RThat means the item is 'Broken'.$R;$PBut it doesn't mean$R;you can never use that item again.$R;If the item is 'Broken',$R;just use a 'Repair Tool' to fix it.$R;$PDepending on the equipment,$R;there are several different 'Repair Tools'.$R;$RAlso, based on the 'Equipment Grade',$R;they're divided into 'Gold', 'Silver', and 'Bronze',$R;be careful not to mix them up!$R;$PIn the equipment's 'Item Info' window,$R;the 'Details' explain$R;the name of the repair tool that can fix the item.$R;Please check it out!$R;",
                )?,
                4 => teacher_say(
                    ctx,
                    "What... if your pet's icon$R;becomes semi-transparent,$R;you can't take it out anymore?$R;$RDon't worry, that doesn't mean the pet died.$R;$RIts 'Affection' just dropped to 0!$R;$PWhen affection drops to 0,$R;the pet enters a 'Sleep' state!$R;$RJust restore its affection,$R;and you can adventure together as before.$R;$PTo restore affection,$R;feed the pet 'Four-Leaf Clover Candy' or$R;'Four-Leaf Clover Bean'!$R;$RDouble-click the item,$R;then select the pet.$R;$POr you can take it to the$R;'Pet Doctor' to be treated.$R;",
                )?,
                5 => teacher_say(
                    ctx,
                    "'Weight' and 'Volume'$R;always feel like they're not enough.$R;$R'Weight' and 'Volume'$R;are determined by class and race!$R;$PWhen you have more items to carry$R;than the limit allows,$R;$Requip a 'Backpack'$R;or bring along a 'Pet' that can carry things.$R;$PSome classes can also use 'Skills'$R;to carry large amounts of luggage!$R;$PAlso, are you using the 'Warehouse'?$R;$RWhen talking to merchants,$R;you can ask them to use a personal warehouse$R;to store your items!$R;",
                )?,
                7 => return question_page(ctx).await,
                8 => return Ok(()),
                _ => {}
            }
            sel = ctx.select(ASK, "", &HARD_PAGE).await?;
        }
        Ok(())
    })
}

// ---- Iron South Highway: Beware Volcanic Coal! (12002055) -----------------------------------------------------------

/// Beware Volcanic Coal! (12002055), Iron South Highway (map 10063000): warns about volcanic ash.
pub const BEWARE_VOLCANIC_COAL: EventDef = event_def(
    12002055,
    "Script.M10063000.S12002055",
    EventKind::Npc,
    beware_volcanic_coal,
);

fn beware_volcanic_coal(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "From here on, watch out for volcanic ash!$R;") })
}

// ---- Gunkan Island: Agnes (11000126) ---------------------------------------------------------------------------------

/// Agnes (11000126), Gunkan Island (map 10035000): talks about the Wind of Morgo.
pub const AGNES: EventDef = event_def(
    11000126,
    "Script.M10035000.S11000126",
    EventKind::Npc,
    agnes,
);

fn agnes(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // intentional: the draw is always 1, so only the first line is ever said
        if ctx.random(1, 1)? == 1 {
            return ctx.say(131, "This area used to be famous for its constant winds$R;$REspecially the strong south wind that blows in early spring$R;is called the 'Wind of Morgo'$R;");
        }
        ctx.say(
            131,
            "Phil the Wind Spirit should be around here$R;He's my friend, a really nice kid$R;",
        )
    })
}

// ---- Gunkan Island: the assault corps (11000391-11000395) -----------------------------------------------------------

const RED: u32 = 11000391;
const BLUE: u32 = 11000392;
const YELLOW: u32 = 11000393;
const GREEN: u32 = 11000394;
const BLACK: u32 = 11000395;

/// The five assault corps members introduce themselves.
fn corps_roll_call(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_npc(
        RED,
        131,
        "We are the assault corps members$R;who flaunt vibrant colors$R;",
    )?;
    ctx.say_npc(RED, 140, "Hot-blooded leader, Red Whitey$R;")?;
    ctx.say_npc(BLUE, 141, "A touch of red, Blue Bu$R;")?;
    ctx.say_npc(YELLOW, 140, "Funny Yellow Yelao$R;")?;
    ctx.say_npc(GREEN, 140, "World's strongest, Green Jay$R;")?;
    ctx.say_npc(BLACK, 140, "Lone wolf Black Better!$R;")?;
    ctx.say_npc(
        RED,
        131,
        "Five colorful assault members gathered together!$R;",
    )
}

fn roll_call(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { corps_roll_call(ctx) })
}

/// Careless Yellow (11000393), Gunkan Island (map 10035000): the assault corps roll call.
pub const CARELESS_YELLOW: EventDef = event_def(
    YELLOW,
    "Script.M10035000.S11000393",
    EventKind::Npc,
    roll_call,
);

// ---- Gunkan Island: Dark Merchant (11000867) -------------------------------------------------------------------------

/// Dark Merchant (11000867), Gunkan Island (map 10035000): shop 185.
pub const DARK_MERCHANT: EventDef = event_def(
    11000867,
    "Script.M10035000.S11000867",
    EventKind::Npc,
    dark_merchant,
);

fn dark_merchant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(
            135,
            "Heh heh heh...$R;$RCan't enter Morgo's borders, isn't that tough?$R;",
        )?;
        if ctx
            .select("\"Want to buy that?\"", "", &["Buy", "Don't buy"])
            .await?
            == 1
        {
            ctx.open_shop_buy(185).await?;
            ctx.say(135, "Oh my! Thank you!$R;")?;
        }
        Ok(())
    })
}

// ---- Gunkan Island: Fiery Dragu (11000801) ---------------------------------------------------------------------------

/// Fiery Dragu (11000801), Gunkan Island (map 10035000): stays silent.
pub const FIERY_DRAGU: EventDef = event_def(
    11000801,
    "Script.M10035000.S11000801",
    EventKind::Npc,
    fiery_dragu,
);

fn fiery_dragu(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "......$R;") })
}

// ---- Gunkan Island: Friedrich (11000100) -----------------------------------------------------------------------------

/// Friedrich (11000100), Gunkan Island (map 10035000): talks about the Abandoned Coal Mine.
pub const FRIEDRICH: EventDef = event_def(
    11000100,
    "Script.M10035000.S11000100",
    EventKind::Npc,
    friedrich,
);

fn friedrich(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // intentional: the draw is always 1, so only the first line is ever said
        if ctx.random(1, 1)? == 1 {
            return ctx.say(131, "This is the 'Abandoned Coal Mine'$R;Although there are monsters everywhere here$R;that drop valuable items!$R;");
        }
        ctx.say(
            131,
            "But if you're not confident in your strength$R;you'd better head back early$R;",
        )
    })
}

// ---- Gunkan Island: Furniture Craftsman (11000796) -------------------------------------------------------------------

const GARDEN_KEY: u32 = 10022700;
const COTTAGE: u32 = 30001200;

/// Furniture Craftsman (11000796), Gunkan Island (map 10035000): gives one Cottage to a flying garden owner, otherwise
/// furniture shop 156.
pub const FURNITURE_CRAFTSMAN: EventDef = event_def(
    11000796,
    "Script.M10035000.S11000796",
    EventKind::Npc,
    furniture_craftsman,
);

/// Whether the PC may get the Cottage: has the garden key flag and the key item, and has not had the Cottage yet.
fn cottage_due(ctx: &mut ScriptCtx) -> Result<bool, lumeris_map_core::script::ScriptError> {
    let flags = ctx.pc_mut(|pc| {
        pc.a_mask.test_flag(FGarden::GotGardenKey) && !pc.a_mask.test_flag(JJJRFlags::GotSmallHouse)
    })?;
    Ok(flags && ctx.count_item(GARDEN_KEY)? >= 1)
}

fn furniture_craftsman(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if cottage_due(ctx)? {
            ctx.say(131, "Wow, that's an 'Airship Key'.$R;$RSo that means you own an airship$R;Still so young and already so capable!$R;When I was your age,$R;I was still wandering aimlessly$R;Today's youngsters are really impressive$R;$PSo this big brother$R;will give a gift to a capable junior$R;$RAlthough it's a gift,$R;it's not just any small trinket$R;$PHaha, the gift I'm giving you$R;is one 'Cottage'!!$R;")?;
            if ctx.check_inventory(COTTAGE, 1)? {
                ctx.say(131, "A 'Cottage' is quite heavy, can you carry it?$R;")?;
                if ctx
                    .select(
                        "What do you want to do?",
                        "",
                        &["Sort my things first", "Receive the cottage"],
                    )
                    .await?
                    == 2
                {
                    // security: the key, the once-flag and the bag room are checked again after the menu
                    if !cottage_due(ctx)? || !ctx.check_inventory(COTTAGE, 1)? {
                        return Ok(());
                    }
                    // gift: once per account, guarded by `JJJRFlags::GotSmallHouse` set right after
                    ctx.give_item(COTTAGE, 1, 0, 0)?;
                    ctx.pc_mut(|pc| pc.a_mask.set_flag(JJJRFlags::GotSmallHouse, true))?;
                    ctx.say(131, "For remodeling, demolishing houses, or buying furniture$R;you're welcome at our shop!$R;")?;
                    ctx.play_sound(2040, false, 100, 50)?;
                    ctx.say(131, "Received 'Cottage'$R;")?;
                }
                return Ok(());
            }
            return ctx.say(131, "Go reduce your luggage, then come back.$R;");
        }
        ctx.say(
            131,
            "Furniture, won't you take a look?$R;Prices are the same as 20 years ago!$R;",
        )?;
        if ctx
            .select("What do you want to do?", "", &["Buy furniture", "Nothing"])
            .await?
            == 1
        {
            ctx.open_shop_buy(156).await?;
        }
        Ok(())
    })
}

// ---- Gunkan Island: Gentle Blue (11000392), Handsome Black (11000395) ------------------------------------------------

/// Gentle Blue (11000392), Gunkan Island (map 10035000): the assault corps roll call.
pub const GENTLE_BLUE: EventDef = event_def(
    BLUE,
    "Script.M10035000.S11000392",
    EventKind::Npc,
    roll_call,
);

/// Handsome Black (11000395), Gunkan Island (map 10035000): the assault corps roll call.
pub const HANDSOME_BLACK: EventDef = event_def(
    BLACK,
    "Script.M10035000.S11000395",
    EventKind::Npc,
    roll_call,
);

// ---- Gunkan Island: Morgan Border Guard (11000433) -------------------------------------------------------------------

const KNIGHTS_PASS: u32 = 10041400;
const ENTRY_PERMIT: u32 = 10041900;

/// Morgan Border Guard (11000433), Gunkan Island (map 10035000): checks the knights' pass or takes the entry permit
/// before boarding the Morgo airship.
pub const MORGAN_BORDER_GUARD: EventDef = event_def(
    11000433,
    "Script.M10035000.S11000433",
    EventKind::Npc,
    morgan_border_guard,
);

fn morgan_border_guard(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(Knights::WestBorderCheckDone))? {
            return ctx.say(131, "Thanks for your hard work!$R;You may pass$R;");
        }
        ctx.say(131, "Welcome to the Battleship Island airport$R;This is where you board the Morgo Airship$R;")?;
        let opts = ["Boarding procedures", "Nothing"];
        if ctx
            .select("Welcome to the Battleship Island airport", "", &opts)
            .await?
            != 1
        {
            return Ok(());
        }
        let (skilled, name, west) = ctx.pc_mut(|pc| {
            (
                pc.skills2.contains_key(&706) || pc.skills_reserve.contains_key(&706),
                pc.name.clone(),
                pc.c_mask.test_flag(Knights::JoinedWestArmy),
            )
        })?;
        if skilled {
            return ctx.say(131, &format!("Oh oh!$R;Is that {name}?!$R;$RNo boarding procedures needed for you$R;Then please enjoy the airship$R;We've prepared a first-class seat$R;"));
        }
        if west {
            ctx.say(131, "You're a member of the Acronia Combined Knights' Order,$R;the 'Western Army', huh?$R;$RPlease show your 'Morgo Knights' Pass'$R;")?;
            if ctx
                .select("Show your knights' pass?", "", &["Show", "Don't show"])
                .await?
                == 1
            {
                if ctx.count_item(KNIGHTS_PASS)? >= 1 {
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::WestBorderCheckDone, true))?;
                    ctx.play_sound(2040, false, 100, 50)?;
                    return ctx.say(
                        131,
                        "Alright, no problem$R;$RYou won't need to show it from now on$R;",
                    );
                }
                ctx.play_sound(2041, false, 100, 50)?;
                ctx.say(131, "Looks like you don't have a knights' pass$R;")?;
            }
        }
        ctx.say(131, "Then please show your 'Morgo Entry Permit'$R;")?;
        if ctx
            .select("Show entry permit?", "", &["Show", "Don't show"])
            .await?
            == 1
            && ctx.count_item(ENTRY_PERMIT)? >= 1
        {
            ctx.play_sound(2040, false, 100, 50)?;
            ctx.take_item(ENTRY_PERMIT, 1)?;
            ctx.pc_mut(|pc| {
                pc.c_mask.set_flag(Knights::ShowedWestPermit, true);
                pc.c_mask.set_flag(Knights::WestBorderCheckDone, true);
            })?;
            return ctx.say(131, "Alright, no problem$R;$RThe permit will be collected here$R;You won't need to show it from now on$R;");
        }
        ctx.play_sound(2041, false, 100, 50)?;
        ctx.say(131, "Without an entry permit$R;you cannot board the airship$R;$RPlease show your entry permit$R;")
    })
}

// ---- Gunkan Island: Morgan Morgan (11000428) -------------------------------------------------------------------------

const HONEY: u32 = 10035400;

/// Morgan Morgan (11000428), Gunkan Island (map 10035000): eats one Honey when fed.
pub const MORGAN_MORGAN: EventDef = event_def(
    11000428,
    "Script.M10035000.S11000428",
    EventKind::Npc,
    morgan_morgan,
);

fn morgan_morgan(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(HONEY)? < 1 {
            return ctx.say(111, "......$R;");
        }
        ctx.say(361, "Coo~ Coo~!$R;")?;
        match ctx
            .select(
                "Give it some honey?",
                "",
                &["It's too cute, give it some!", "Don't give"],
            )
            .await?
        {
            1 => {
                // security: the honey is checked again after the menu; without it the talk ends
                if ctx.count_item(HONEY)? < 1 {
                    return Ok(());
                }
                ctx.say(361, "Coo coo coo coo!$R;")?;
                ctx.take_item(HONEY, 1)?;
                ctx.say(131, "It's eating the 'Honey' so happily!$R;")
            }
            2 => ctx.say(111, "Whimper whimper......$R;"),
            _ => Ok(()),
        }
    })
}

// ---- Gunkan Island: Ordinary Green (11000394) ------------------------------------------------------------------------

/// Ordinary Green (11000394), Gunkan Island (map 10035000): the assault corps roll call.
pub const ORDINARY_GREEN: EventDef = event_def(
    GREEN,
    "Script.M10035000.S11000394",
    EventKind::Npc,
    roll_call,
);

// ---- Gunkan Island: Passionate Red (11000391) ------------------------------------------------------------------------

const JELLICOS: [u32; 12] = [
    10032800, 10032801, 10032802, 10032803, 10032804, 10032805, 10032806, 10032807, 10032808,
    10032809, 10032810, 10032811,
];
const SHOES_FEMALE: u32 = 50062850;
const SHOES_MALE: u32 = 50013350;

/// Passionate Red (11000391), Gunkan Island (map 10035000): the Jellico collection quest for level 45+ rangers,
/// explorers and treasure hunters (12 Jellicos for leather shoes), otherwise the assault corps roll call.
pub const PASSIONATE_RED: EventDef = event_def(
    RED,
    "Script.M10035000.S11000391",
    EventKind::Npc,
    passionate_red,
);

/// The leather shoes for the handed-over Jellicos, once, when they fit the bag.
fn jellico_reward(ctx: &mut ScriptCtx) -> ScriptResult {
    let female = ctx.pc_mut(|pc| pc.gender == PcGender::Female)?;
    let shoes = if female { SHOES_FEMALE } else { SHOES_MALE };
    if !ctx.check_inventory(shoes, 1)? {
        return ctx.say(
            131,
            "To express my gratitude,$R;go reduce your inventory and come back$R;",
        );
    }
    // gift: paid by the 12 Jellicos (`JJDFlags::GaveJellico`), once, guarded by `JJDFlags::JellicoQuestDone`
    ctx.give_item(shoes, 1, 0, 0)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(JJDFlags::JellicoQuestDone, true))?;
    ctx.say(
        131,
        "Here! This is a gift to express my thanks$R;Some really nice leather shoes!!$R;",
    )
}

fn passionate_red(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (eligible, done, started, gave) = ctx.pc_mut(|pc| {
            (
                pc.level() > 44
                    && matches!(
                        pc.job,
                        PcJob::RANGER | PcJob::EXPLORER | PcJob::TREASUREHUNTER
                    ),
                pc.c_mask.test_flag(JJDFlags::JellicoQuestDone),
                pc.c_mask.test_flag(JJDFlags::JellicoQuestStarted),
                pc.c_mask.test_flag(JJDFlags::GaveJellico),
            )
        })?;
        if !eligible {
            return corps_roll_call(ctx);
        }
        if done {
            return ctx.say(
                112,
                "......$R;$RHmm......$R;What color should we use......$R;",
            );
        }
        if started && gave {
            return jellico_reward(ctx);
        }
        if started {
            let mut all = true;
            for id in JELLICOS {
                all &= ctx.count_item(id)? >= 1;
            }
            if !all {
                return ctx.say(131, "Though it's just a rumor for now,$R;they say there are 12 kinds of Jellico in this world$R;$RTry harder and look for more$R;");
            }
            for id in JELLICOS {
                ctx.take_item(id, 1)?;
            }
            ctx.pc_mut(|pc| pc.c_mask.set_flag(JJDFlags::GaveJellico, true))?;
            ctx.say(
                131,
                "Oh oh!!$R;You really got all 12 kinds of Jellico!$R;$RThanks a lot for this!$R;",
            )?;
            ctx.say(131, "Handed over the collected Jellicos$R;")?;
            return jellico_reward(ctx);
        }
        ctx.say_npc(
            RED,
            112,
            "......$R;$RHmm......is this color really okay?$R;",
        )?;
        ctx.say_npc(
            BLUE,
            132,
            "I think blue suits girls better than sky blue?$R;",
        )?;
        ctx.say_npc(
            YELLOW,
            131,
            "I'm tired of yellow already...$R;How about grass green?$R;",
        )?;
        ctx.say_npc(GREEN, 131, "Isn't that pretty much the same as green?$R;")?;
        ctx.say_npc(
            YELLOW,
            112,
            "True, but$R;the image of yellow is a bit...$R;",
        )?;
        ctx.say_npc(
            BLACK,
            132,
            "Ah, right, right! Yellow is kind of...$R;$RThough people who like it, like it$R;",
        )?;
        ctx.say_npc(
            RED,
            131,
            "Hold on$R;$RDo you even know$R;what colors there are?$R;",
        )?;
        ctx.say_npc(GREEN, 131, "Right, the materials for Jellico, huh?$R;$RI've seen yellow and blue,$R;but I don't know all of them$R;")?;
        ctx.say_npc(
            BLUE,
            131,
            "Hmm... if we don't know what colors exist,$R;it'll be hard to choose a good one$R;",
        )?;
        ctx.say_npc(BLACK, 132, "Hmm... that's true$R;")?;
        ctx.say_npc(RED, 131, "Alright... first,$R;let's start by collecting Jellicos$R;$REveryone collect the Jellicos they know!$R;")?;
        ctx.say_npc(YELLOW, 131, "Yes!!$R;")?;
        ctx.say_npc(
            RED,
            131,
            "Will you help us too? It's not mandatory...$R;$ROf course we'll thank you$R;",
        )?;
        if ctx
            .select("What do you want to do?", "", &["Refuse!", "Okay"])
            .await?
            == 2
        {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(JJDFlags::JellicoQuestStarted, true))?;
            ctx.say(
                131,
                "Great! Then it's up to you!$R;Collect all the Jellicos in the world!$R;",
            )?;
        }
        Ok(())
    })
}

// ---- Gunkan Island: Signposts (12002024, 12002025, 12002026) ---------------------------------------------------------

const WRITTEN_ON_BACK: &str = "Something is written on the back...";

/// Signpost (12002024), Gunkan Island (map 10035000): the Abandoned Coal Mine sign with a salad recipe on the back.
pub const SIGNPOST_COAL_MINE: EventDef = event_def(
    12002024,
    "Script.M10035000.S12002024",
    EventKind::Npc,
    signpost_coal_mine,
);

fn signpost_coal_mine(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "'Abandoned Coal Mine'$R;")?;
        if ctx
            .select(WRITTEN_ON_BACK, "", &["Take a look!", "Don't look!"])
            .await?
            == 1
        {
            ctx.say(131, "Boil 'Potato' into a paste$R;$PAdd a slice of 'Apple' and 'Salt'$R;then add 'Lettuce'$R;$PAnd it becomes a delicious 'Salad'!$R;")?;
        }
        Ok(())
    })
}

/// Signpost (12002025), Gunkan Island (map 10035000): "Look down below!".
pub const SIGNPOST_LOOK_DOWN: EventDef = event_def(
    12002025,
    "Script.M10035000.S12002025",
    EventKind::Npc,
    signpost_look_down,
);

fn signpost_look_down(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "Look down below!$R;") })
}

/// Signpost (12002026), Gunkan Island (map 10035000): the Western Abandoned Coal Mine sign with a recipe on the back.
pub const SIGNPOST_WEST_COAL_MINE: EventDef = event_def(
    12002026,
    "Script.M10035000.S12002026",
    EventKind::Npc,
    signpost_west_coal_mine,
);

fn signpost_west_coal_mine(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Western Abandoned Coal Mine$R;")?;
        if ctx
            .select(WRITTEN_ON_BACK, "", &["Take a look!", "Don't look!"])
            .await?
            == 1
        {
            ctx.say(131, "Mix yellow corn flour, salt, and sugar$R;$PAdd water to the mixture and stir until smooth$R;$POnce it becomes silky, let it sit at room temperature for 20 minutes$R;$PFry it in a pan until it smells fragrant and it's done$R;$RVery sweet and tasty$R;")?;
        }
        Ok(())
    })
}

pub static EVENTS: &[EventDef] = &[
    TEACHER_WEST,
    BEWARE_VOLCANIC_COAL,
    AGNES,
    CARELESS_YELLOW,
    DARK_MERCHANT,
    FIERY_DRAGU,
    FRIEDRICH,
    FURNITURE_CRAFTSMAN,
    GENTLE_BLUE,
    HANDSOME_BLACK,
    MORGAN_BORDER_GUARD,
    MORGAN_MORGAN,
    ORDINARY_GREEN,
    PASSIONATE_RED,
    SIGNPOST_COAL_MINE,
    SIGNPOST_LOOK_DOWN,
    SIGNPOST_WEST_COAL_MINE,
];
