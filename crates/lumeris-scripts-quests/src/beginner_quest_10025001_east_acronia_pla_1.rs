//! Beginner quest, East Acronia Plains (map 10025001): the guards, job seniors, knight officers and tutorial NPCs
//! along the road to Acropolis.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::Beginner02::{self, *};

fn has(ctx: &mut ScriptCtx, f: Beginner02) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| pc.c_mask.test_flag(f))
}

fn set(ctx: &mut ScriptCtx, f: Beginner02) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(f, true))
}

/// One dialog line: speaker NPC id, motion, text, title.
type Line = (u32, u16, &'static str, &'static str);

fn say(ctx: &mut ScriptCtx, (npc, motion, msg, title): Line) -> ScriptResult {
    ctx.say_npc_t(npc, motion, msg, title)
}

/// A job senior: greeting, a yes/no question, then a five-topic menu that loops until "No thanks" (6), and an
/// optional closing line after the menu.
struct Senior {
    intro: Line,
    ask: &'static str,
    ask_opts: [&'static str; 2],
    menu_title: &'static str,
    menu: [&'static str; 6],
    answers: [Line; 5],
    outro: Option<Line>,
}

async fn senior(ctx: &mut ScriptCtx, s: &Senior) -> ScriptResult {
    say(ctx, s.intro)?;
    if ctx.select(s.ask, "", &s.ask_opts).await? != 1 {
        return Ok(());
    }
    let mut sel = ctx.select(s.menu_title, "", &s.menu).await?;
    while sel != 6 {
        if let Some(&l) = usize::from(sel)
            .checked_sub(1)
            .and_then(|i| s.answers.get(i))
        {
            say(ctx, l)?;
        }
        sel = ctx.select(s.menu_title, "", &s.menu).await?;
    }
    if let Some(l) = s.outro {
        say(ctx, l)?;
    }
    Ok(())
}

/// Doctor of Everything (11000971), East Acronia Plains (map 10025001): talks about the knight corps.
pub const DOCTOR_KNOW_IT_ALL: EventDef = event_def(
    11000971,
    "Script.M10025001.S11000971",
    EventKind::Npc,
    doctor_know_it_all,
);

fn doctor_know_it_all(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(11000971, 131, "Hello!$R;$PThe gentlemen over there... no, no!$R;Did you hear what the officers had to say?$R;$PThough they're called the 'Mixed Knights Corps',$R;their relationships aren't great!$R;$PHmm...$R;$RThose folks may invite you to join the army,$R;but to adventure on the Acronia Continent,$R;you don't necessarily need to enlist...$R;$PHmm...$R;$ROf course, joining the army$R;is more convenient, but...$R;$PIf there's anything you don't understand, come find me anytime!$R;$RI often wander around the$R;central area of 'Lower City' in 'Acropolis'!$R;", "Doctor of Everything")
    })
}

/// East Army Knights Officer (11000967), East Acronia Plains (map 10025001): the four officers' first pitch, then
/// facts about Faist and the East Army.
pub const EAST_KNIGHT_OFFICER: EventDef = event_def(
    11000967,
    "Script.M10025001.S11000967",
    EventKind::Npc,
    east_knight_officer,
);

fn east_knight_officer(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !has(ctx, TalkedToKnightOfficers)? {
            return knight_officers_first_talk(ctx);
        }
        ctx.say_npc_t(
            11000967,
            131,
            "Interested in our East Army?$R;",
            "East Army Knights Officer",
        )?;
        match ctx.select("Want to ask?", "", &["What's Faist?", "... No thanks"]).await? {
            1 => ctx.say_npc_t(11000967, 131, "It's a lush green, leisurely-feeling country$R;in the east of Acronia continent!$R;$PThe production-type guilds are also there.$R;$REspecially where farmers gather!$R;$PThere's also an undead castle inside,$R;so it's packed with people wanting to show off their strength!$R;", "East Army Knights Officer"),
            2 => ctx.say_npc_t(11000967, 131, "I see...$R;$RIf you want to join the East Army,$R;come to the East Army Knights Officer's Office$R;on the east side of the city anytime!$R;$ROn the east side of the city,$R;the gorgeous green building is it.$R;", "East Army Knights Officer"),
            _ => Ok(()),
        }
    })
}

fn knight_officers_first_talk(ctx: &mut ScriptCtx) -> ScriptResult {
    set(ctx, TalkedToKnightOfficers)?;
    ctx.say_npc_t(
        11000970,
        131,
        "Welcome to Acropolis!$R;",
        "East Army Knights Officer",
    )?;
    ctx.say_npc_t(11000967, 131, "Oh ho! Did you come from the eastern cape??$R;$RIf you join our East Army,$R;you can immediately enter Faist! How about it!?$R;", "East Army Knights Officer")?;
    ctx.say_npc_t(11000970, 131, "Hey, you say Faist,$R;but it's a country with only trees and hills!$R;$PIf you join our North Army,$R;you can freely come and go to Norsen!$R;How about it? Our North Army...$R;", "North Army Knights Officer")?;
    ctx.say_npc_t(11000969, 131, "Isn't Norsen just cold wilderness!?$R;$RCome join our South Army!$R;Einsaus is the warriors' paradise!$R;There are lots of strong enemies,$R;it's a great place to show your strength!$R;", "South Army Knights Officer")?;
    ctx.say_npc_t(11000968, 131, "Einsaus is just hot like a steamer!$R;$RAnd reports of accidents in the dungeons$R;never stop coming!$R;$P...How about it?$R;$RIf you join our West Army,$R;you can freely enter Mogo Island in the west!$R;You can earn money in the coal mine.$R;In the Tower of Light, you can also find$R;ruins of mechanical civilization!$R;", "West Army Knights Officer")?;
    ctx.say_npc_t(
        11000967,
        131,
        "Mogo Island, in one phrase,$R;isn't it just dirt everywhere!$R;",
        "East Army Knights Officer",
    )?;
    ctx.say_npc_t(11000968, 131, "Ugh...$R;", "West Army Knights Officer")?;
    ctx.say_npc_t(0, 0, "Even though I know they don't get along...$R;$Rdo I really have to ask each one separately$R;about the army info?$R;", " ")?;
    Ok(())
}

/// East Gate Guard (11000963), East Acronia Plains (map 10025001): points the way to Acropolis.
pub const EAST_GATE_GUARD_SOUTH: EventDef = event_def(
    11000963,
    "Script.M10025001.S11000963",
    EventKind::Npc,
    east_gate_guard_south,
);

fn east_gate_guard_south(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(11000963, 131, "Ah! Good work!$R;$RIf you keep going forward,$R;you'll find the entrance to 'Acropolis',$R;the largest trading city$R;of the Acronia Continent.$R;", "East Gate Guard")
    })
}

/// East Gate Guard (11000964), East Acronia Plains (map 10025001): points the way to Acropolis.
pub const EAST_GATE_GUARD_NORTH: EventDef = event_def(
    11000964,
    "Script.M10025001.S11000964",
    EventKind::Npc,
    east_gate_guard_north,
);

fn east_gate_guard_north(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(11000964, 131, "Ah! Good work!$R;$RIf you keep going forward,$R;you'll find the entrance to 'Acropolis',$R;the largest trading city$R;of the Acronia Continent.$R;", "East Gate Guard")
    })
}

/// Elementalist Senior (11000951), East Acronia Plains (map 10025001): explains the magic-type jobs.
pub const ELEMENTALIST_SENIOR: EventDef = event_def(
    11000951,
    "Script.M10025001.S11000951",
    EventKind::Npc,
    elementalist_senior,
);

const ELEMENTALIST_SENIOR_TALK: Senior = Senior {
    intro: (
        11000951,
        0,
        "Ah? A beginner?$R;Got any questions about magic-type classes?$R;",
        "Elementalist Senior",
    ),
    ask: "Want to ask about magic-type classes?",
    ask_opts: ["Sure", "No thanks"],
    menu_title: "Which one would you like to hear about?",
    menu: [
        "Magic-type features",
        "What's a 'Mage'?",
        "What's an 'Elementalist'?",
        "What's a 'Priest'?",
        "What's a 'Dark Arts User'?",
        "No thanks",
    ],
    answers: [
        (
            11000950,
            131,
            "Then I'll begin the explanation!$R;$PMagic-type classes use magic skills.$R;$RAttack/Support/Recovery/Revival...$R;different classes use different magic.$R;$PThough some classes$R;can obtain valuable 'Knowledge Skills',$R;their gathering ability is not so high!$R;$RThe amount of luggage they can carry is also small,$R;so it's better to act with companions.$R;",
            "Mage Senior",
        ),
        (
            11000950,
            131,
            "Let me introduce the 'Mage'!$R;$PThe 'Mage' can use$R;non-elemental magic called 'Newborn Magic'!$R;$PSince it's not affected by elements,$R;it can demonstrate stable power anywhere.$R;$PThere are also many skills that$R;use status ailments to mess with enemies,$R;or support companions.$R;$RThe 'Mage Afterimage' that creates a small clone$R;is not only fun to look at,$R;but also a very convenient skill to use!$R;",
            "Mage Senior",
        ),
        (
            11000951,
            0,
            "Let me introduce the 'Elementalist'!$R;$PThe 'Elementalist' uses$R;$Rfour types of elemental magic: fire/water/wind/earth!$R;$RLight elemental magic is exclusive to the 'Priest',$R;and dark elemental magic is exclusive to the 'Dark Arts User'.$R;$PElementalists can learn support skills that grant elements,$R;which can power up our team members!$R;$PCasting four types of elemental area magic$R;is really exhilarating!$R;",
            "Elementalist Senior",
        ),
        (
            11000952,
            0,
            "Let me introduce the 'Priest'!$R;$PThe 'Priest' is a unique light elemental class!$R;$PIt mainly learns recovery/support-type skills!$R;$PFighting alone would be a bit difficult,$R;so it mainly takes on the role of healing companions.$R;$RHaving many spells that can cure status ailments,$R;even one Priest in the party is fine.$R;",
            "Priest Senior",
        ),
        (
            11000953,
            131,
            "Let me introduce the 'Dark Arts User'!$R;$PThe 'Dark Arts User' is a unique dark elemental class.$R;$RAmong magic types, it's the only one that can use defense skills.$R;Dark Arts Users skillfully use short swords and maces,$R;and they're magic users that can cast advanced magic$R;even at close range.$R;",
            "Dark Arts User Senior",
        ),
    ],
    outro: None,
};

fn elementalist_senior(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(senior(ctx, &ELEMENTALIST_SENIOR_TALK))
}

/// Farmer Senior (11000955), East Acronia Plains (map 10025001): explains the production-type jobs.
pub const FARMER_SENIOR: EventDef = event_def(
    11000955,
    "Script.M10025001.S11000955",
    EventKind::Npc,
    farmer_senior,
);

const FARMER_SENIOR_TALK: Senior = Senior {
    intro: (
        11000955,
        0,
        "Hello!!$R;$RWant to hear about production-type classes?$R;",
        "Farmer Senior",
    ),
    ask: "Want to hear about production-type classes?",
    ask_opts: ["Sure!", "No thanks"],
    menu_title: "Which class would you like to hear about?",
    menu: [
        "Production-type features?",
        "What's a 'Miner'?",
        "What's a 'Farmer'?",
        "What's a 'Merchant'?",
        "What's an 'Adventurer'?",
        "No thanks",
    ],
    answers: [
        (
            11000954,
            0,
            "Let me first explain the features of production-type!$R;$PProduction-type are classes with super strong abilities$R;in gathering/transport!$R;$PThey can also learn various knowledge,$R;and carry lots of luggage!$R;$PThey can also create$R;'Campfire' and 'Tent' that can recover HP$R;within a certain range!$R;All production-type classes$R;can learn how to set up a 'Tent'.$R;$RWhen resting, it's best to be in a Tent.$R;$PAfter the 2nd job change for production-type,$R;you can give attack commands to pets!$R;",
            "Miner Senior",
        ),
        (
            11000954,
            0,
            "Let me introduce the 'Miner'!$R;$PThe 'Miner' is the expert on 'Minerals'!$R;$PThe strongest at collecting minerals.$R;$RAnd they can directly smelt the minerals they gather!$R;$PThough they can't compare with warrior-type,$R;as long as they boost their combat ability,$R;they can fight to a certain degree!$R;$RThe 'Earth Wall' that summons rock walls$R;to block enemy attacks is quite practical.$R;",
            "Miner Senior",
        ),
        (
            11000955,
            0,
            "Let me introduce the 'Farmer'!$R;$PThe 'Farmer' is a class that shines throughout life!$R;$RSkills like 'Cultivation', 'Refining', 'Cooking'$R;are the pride of farmers.$R;$PTake cooking for example.$R;$REven on the road,$R:as long as you collect materials,$R;you can immediately make recovery items!$R;$RFarmers can also help reduce your luggage,$R;their refining skill is not to be underestimated!$R;$PCombat ability isn't very low either,$R;so you can fight while gathering items!$R;",
            "Farmer Senior",
        ),
        (
            11000956,
            0,
            "Let me introduce the 'Merchant'!$R;$PThe 'Merchant' is a trade-focused class!$R;$PYou can put lots of luggage in your bag,$R;and take items bought at low prices,$R;to sell at other shops at high prices.$R;$RThis is what we call the 'Buy Low' and$R;'Sell High' skills!$R;$PThough not suited for combat...$R;$RAs long as you have companions,$R;there are skills that can demonstrate huge power!$R;",
            "Merchant Senior",
        ),
        (
            11000954,
            0,
            "Where did that Adventurer go...$R;$RAh, that's right!$R;That guy isn't here,$R;let me introduce on his behalf!$R;$PBecause that Adventurer$R;is still inside the 'Tent' over there.$R;$RGo say hi later, okay?$R;$PThe 'Adventurer'$R;is a class with abundant monster knowledge.$R;$RCan collect lots of materials$R;from various types of enemies!$R;$PSince combat ability is quite high,$R;you can fight alone too!$R;$RBut of course, can't compare with...$R;warrior-type!$R;$PAmong 'Adventurer' skills,$R;the most distinctive is 'Camp'.$R;$RYou learn it when you change jobs.$R;$PUsing recovery-type skills,$R;is faster than sitting down to recover!$R;$RIf built in a reliable place like rocks,$P;the recovery amount will increase!$R;",
            "Miner Senior",
        ),
    ],
    outro: Some((
        11000954,
        0,
        "If you want to change jobs,$R;go to the 'Guild Palace' in 'Upper City'!$R;$RBecause most class 'Guild Chiefs',$R;are in the 'Guild Palace'.$R;$POf course there are exceptions.$R;$RLike 'Priest' must change jobs at 'White Cathedral',$R;$Rand 'Magic Striker' must change jobs at 'Black Cathedral'.$R;",
        "Miner Senior",
    )),
};

fn farmer_senior(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(senior(ctx, &FARMER_SENIOR_TALK))
}

/// Airship Garden Rope (11000942), East Acronia Plains (map 10025001): Martha offers a trip back to the Airship Garden.
pub const FLYING_GARDEN_ROPE: EventDef = event_def(
    11000942,
    "Script.M10025001.S11000942",
    EventKind::Npc,
    flying_garden_rope,
);

fn flying_garden_rope(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(
            11000941,
            131,
            "Hm? Do you want to go to the Airship Garden again?$R;",
            "Martha",
        )?;
        if ctx
            .select(
                "Want to go to the Airship Garden again?",
                "",
                &["Yes, I do!", "No, that's okay"],
            )
            .await?
            == 1
        {
            ctx.warp(30201000, 7, 12)?;
        }
        Ok(())
    })
}

/// Food Shop Old Lady (11000961), East Acronia Plains (map 10025001): the overweight tutorial with a heavy stone.
pub const FOOD_SHOP_GRANNY: EventDef = event_def(
    11000961,
    "Script.M10025001.S11000961",
    EventKind::Npc,
    food_shop_granny,
);

const HEAVY_JERICHO: u32 = 10032810;

fn food_shop_granny(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !has(ctx, OverweightTutorialDone)? {
            return overweight_tutorial(ctx);
        }
        ctx.say_npc_t(11000961, 131, "What I gave you earlier was 'Heavy Jericho',$R;generally called heavy stones.$R;$PCarrying too many heavy or bulky things,$R;you can't move!$R;$RAt that time,$R;you must throw away non-essential items.$R;$PDrag the icon outside the window to discard,$R;and then you can move again.$R;$PWhen adventuring, always pay attention to your luggage!$R;Otherwise if surrounded by enemies,$R;you'll be killed by monsters...$R;$RThings like that can happen too!$R;", "Food Shop Old Lady")
    })
}

fn overweight_tutorial(ctx: &mut ScriptCtx) -> ScriptResult {
    if !has(ctx, OverweightTutorialStarted)? {
        set(ctx, OverweightTutorialStarted)?;
        ctx.say_npc_t(11000961, 131, "This is the food shop.$R;$RWhen cooking,$R;you can buy basic materials needed here.$R;$PI... right!$R;Take this and check it out, will you?$R;", "Food Shop Old Lady")?;
        ctx.play_sound(2041, false, 100, 50)?;
        // gift: one heavy stone for the tutorial, once per `OverweightTutorialStarted`
        ctx.give_item(HEAVY_JERICHO, 1, 0, 0)?;
        ctx.say_npc_t(0, 0, "Obtained 'Heavy Jericho'!$R;", " ")?;
    }
    if has(ctx, OverweightTutorialStarted)? && ctx.count_item(HEAVY_JERICHO)? > 0 {
        set(ctx, OverweightTutorialDone)?;
        ctx.say_npc_t(11000961, 131, "Can't move, right?$R;$RYour 'Weight' is too high, that's why.$R;$RIn the item window,$R;'Weight' and 'Volume' will be displayed,$R;take a look?$R;$PIf this shows red, you can't move.$R;$PAt that time you must discard items,$R;to reduce weight and volume so you can move!$R;$PThe 'Heavy Jericho' I just gave you,$R;is generally called a heavy stone.$R;$RIt's heavy and useless, so throw it away quickly!$R;$PDrag the icon outside the window to discard,$R;and then you can walk again.$R;$PWhen adventuring, always pay attention to your luggage!$R;Otherwise if surrounded by enemies,$R;you'll be killed by monsters...$R;$RThings like that can happen too!$R;", "Food Shop Old Lady")?;
    }
    Ok(())
}

/// Girl to be Possessed (11000944), East Acronia Plains (map 10025001): a possession demo, then a menu about the
/// possession system.
pub const GIRL_TO_POSSESS: EventDef = event_def(
    11000944,
    "Script.M10025001.S11000944",
    EventKind::Npc,
    girl_to_possess,
);

const POSSESSION_MENU: [&str; 6] = [
    "About the Possession System",
    "What are the advantages?",
    "Cautions during Possession",
    "What you can/can't do after Possession",
    "What if you log out?",
    "Nothing to ask",
];

fn girl_to_possess(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !has(ctx, TalkedToPossessionGirl)? {
            possession_first_talk(ctx)?;
        } else {
            ctx.say_npc_t(
                11000944,
                131,
                "Want to hear it again?$R;",
                "Girl to be Possessed",
            )?;
        }

        let mut sel = ctx
            .select("Want to ask about Possession?", "", &POSSESSION_MENU)
            .await?;
        while sel != 6 {
            match sel {
                1 => ctx.say_npc_t(11000944, 131, "'Possession' means after the soul separates from the body,$R;the soul attaches to a weapon, armor, or accessory.$R;$RIn that state,$R;as long as someone wears or equips that gear,$R;they will act together with you!$R;$PRight-click on yourself,$R;select 'Possess Self',$R;or right-click on a target,$R;select 'Possess Other',$R;and you're done.$R;$PWhen possessing your own or another's gear directly,$R;the effect is the same.$R;$PThe gear types you can possess are:$R;'Top', 'Right Hand', 'Left Hand',$R;and 'Chest Accessory' - 4 places.$R;$PPossession gear has different colors in the equipment window,$R;so you can spot it at a glance!$R;$PA single person can have at most 3 people possessing them.$R;$RSo even though it looks like one person,$R;in reality it could be 4 people!$R;", "Girl to be Possessed")?,
                2 => {
                    ctx.say_npc_t(11000944, 131, "The possessing person...$R;means the possession target,$R;if they defeat monsters and gain experience,$R;$Rthe possessing person gets 'Possession Experience'!$R;$PBut for 'Material Monsters' like flowers and grass,$R;you can't get experience...$R;$Rso you also can't get 'Possession Experience'.$R;$PIf you want to level up,$R;you shouldn't fight 'Material Monsters',$R;but other monsters with high experience!$R;", "Girl to be Possessed")?;
                    ctx.say_npc_t(11000945, 131, "Also during Possession,$R;the possessing person's HP/MP/SP$R;will recover naturally!$R;$RSo when using magic, possession is more advantageous!$R;$PAnd possessed gear won't break!$R;$RWhen facing strong enemies,$R;isn't this even more advantageous?$R;", "Possession Target Girl")?;
                }
                3 => ctx.say_npc_t(11000944, 131, "If the level difference between possession target$R;and possessor is too great,$R;possession can't be performed!$R;$RSo before possession,$R;best to confirm the other party's level.$R;$PAlso...$R;$REven possessed, you can't be considered absolutely safe,$R;because depending on where you possess,$R;the damage situation is also different!$R;$PWhen possessing someone with low HP,$R;be extra careful!$R;$PAlso when the possessing person uses magic or skills,$R;MP/SP consumption increases.$R;$PIf you can only recover naturally,$R;overusing will be very wasteful.$R;", "Girl to be Possessed")?,
                4 => ctx.say_npc_t(11000944, 131, "Even during Possession you can use items!$R;$RThe used item's effect$R;will take effect on the possession target.$R;$PMeaning if the possessor uses recovery medicine,$R;the one recovering is the possession target!$R;$RWhen using magic,$R;similarly the possessor doesn't recover.$R;$PBut some skills can't be used during Possession!$R;$RSo before using, it's better to check$R;the skill description!$R;$PAlso during Possession you can't pick up items,$R;and can't talk to NPCs!$R;$RWhen you want to talk, you must release Possession first!$R;", "Girl to be Possessed")?,
                5 => ctx.say_npc_t(11000944, 131, "If you log out while possessed in gear,$R;the gear won't disappear!$R;$PFor example,$R;if you possess your own gear and then log out.$R;$RThough you can't see it with your own eyes,$R;the possessed gear$R;will temporarily remain in its original place!$R;$PSuppose someone uses that gear,$R;the possessed gear will still remain in the game.$R;$RIf no one uses the possessed gear,$R;after a while it will disappear from the game.$R;$PEven if someone uses it,$R;that gear won't become someone else's,$R;so you can rest assured.$R;$RNext time you log in,$R;the possessed item will return to your body again.$R;$PAlso during logout,$R;the possessed weapon or you,$R;won't take damage.$R;$RSo don't worry about others using your gear!$R;", "Girl to be Possessed")?,
                _ => {}
            }
            sel = ctx
                .select("Want to ask about Possession?", "", &POSSESSION_MENU)
                .await?;
        }
        Ok(())
    })
}

fn possession_first_talk(ctx: &mut ScriptCtx) -> ScriptResult {
    set(ctx, TalkedToPossessionGirl)?;
    ctx.say_npc_t(
        11000944,
        131,
        "Now starting Possession, don't move!$R;",
        "Girl to be Possessed",
    )?;
    ctx.say_npc_t(11000945, 131, "Got it!$R;", "Possession Target Girl")?;
    ctx.say_npc_t(
        11000944,
        131,
        "...??$R;$RHuh? Someone's already in there?$R;Can't possess?$R;",
        "Girl to be Possessed",
    )?;
    ctx.say_npc_t(11000945, 131, "...Ah! Sorry, sorry!$R;$RIt might be because of this necklace!$R;That's possession gear from someone else.$R;$PI picked it up on the road! Pretty, right?$R;", "Possession Target Girl")?;
    ctx.show_effect_on(11000944, 4506)?;
    ctx.wait(660)?;
    ctx.say_npc_t(
        11000944,
        131,
        "You should have said earlier!$R;$R...Hello!$R;Got anything to ask?$R;",
        "Girl to be Possessed",
    )
}

/// Guild Merchant (11000959), East Acronia Plains (map 10025001): explains the hotkey window and the main window layout.
pub const GUILD_MERCHANT: EventDef = event_def(
    11000959,
    "Script.M10025001.S11000959",
    EventKind::Npc,
    guild_merchant,
);

fn guild_merchant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(11000959, 131, "Ah, a beginner!$R;I'm in the business of safeguarding personal property.$R;$PWell, I can only tell you a couple of things...$R;$PWhen using items or skills,$R;setting them in the 'Hotkey Window'$R;is more convenient!$R;$PThe Hotkey Window$R;is the long window next to 'F1' or 'F2'!$R;$PTry dragging an item into a slot!$R;It's that simple to set up a hotkey.$R;$PThen by pressing 'F1' or 'F2',$R;you can use the items you've set.$R;$RYou can also set$R;'Skill Icons' and 'Emote Icons'.$R;$PWhen actually adventuring, be sure to try it out!$R;$POh! One more thing!$R;Have you pressed the button at the top right of the main window?$R;$RTry pressing it once?$R;$PThe shape of the main window will change, right?$R;$RBy pressing the top right button,$R;the long light bar next to the main window$R;will move to the bottom of the game screen!$R;$PPress the bottom right button again$R;and it'll return to window mode,$R;use it however you prefer!$R;", "Guild Merchant")
    })
}

/// Item Refiner (11000962), East Acronia Plains (map 10025001): explains refining and the recipe window.
pub const ITEM_REFINER: EventDef = event_def(
    11000962,
    "Script.M10025001.S11000962",
    EventKind::Npc,
    item_refiner,
);

fn item_refiner(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(11000962, 131, "Hello!$R;$RI'm an Item Refiner sent by$R;the Acropolis Guild Council!$R;$RI'm responsible for 'refining' items,$R;reducing item weight or$R;opening 'Wooden Boxes' or 'Treasure Chests'.$R;$PI also do 'Synthesis' and$R;'Woodworking' tasks!$R;Come to me whenever you need help.$R;$PLet me secretly tell you a 'Recipe' tip!$R;$RRight-click on an item icon$R;to open the 'Item Info' window,$R;and you'll see a 'Recipe' button.$R;$PAfter pressing 'Recipe',$R;the 'Recipe' window will open.$R;$PIn the 'Recipe' window,$R;you can check what 'skills', 'materials',$R;and 'tools' are needed to craft the item.$R;$RWhen you want to craft items,$R;it's best to check the recipe first!$R;", "Item Refiner")
    })
}

/// Knight Senior (11000947), East Acronia Plains (map 10025001): explains the warrior-type jobs.
pub const KNIGHT_SENIOR: EventDef = event_def(
    11000947,
    "Script.M10025001.S11000947",
    EventKind::Npc,
    knight_senior,
);

const KNIGHT_SENIOR_TALK: Senior = Senior {
    intro: (
        11000947,
        0,
        "A beginner!$R;$RAnything you want to know about warrior-type classes?$R;",
        "Knight Senior",
    ),
    ask: "Want to ask about warrior-type classes?",
    ask_opts: ["Sure", "No thanks"],
    menu_title: "Which one would you like to hear about?",
    menu: [
        "Warrior-type features",
        "What's a 'Swordsman'?",
        "What's a 'Knight'?",
        "What's a 'Thief'?",
        "What's an 'Archer'?",
        "No thanks",
    ],
    answers: [
        (
            11000946,
            131,
            "Let me first explain the features of warrior-type!$R;$PThe warrior-type has comprehensively superb attack power!$R;$REach person's method may be different,$R;but they can act alone too!$R;$PHowever, they can't learn 'Knowledge Skills',$R;and can't carry much luggage,$R;so... they're not suited for gathering or transport.$R;$RWhen training,$R;you might need a companion to help carry luggage.$R;",
            "Swordsman Senior",
        ),
        (
            11000946,
            131,
            "Let me introduce the 'Swordsman'!$R;$PThe 'Swordsman' is on the front lines,$R;attacking enemies with swords or axes!!$R;$ROnly Swordsmen can use two-handed swords!$R;$PThey can have high attack power and reinforcement skills.$R;$RIf you want to use them continuously,$R;I'd recommend$R;the 'Iaiwa' series skills that pack tremendous power!$R;",
            "Swordsman Senior",
        ),
        (
            11000947,
            0,
            "Let me introduce the 'Knight'!$R;$PThe 'Knight' is on the front lines,$R;fighting with sharp swords or long spears!$R;$RIt's the only class that can equip spear-type weapons!$R;$PThey can learn many skills with high defense$R;and skills related to boosting defense.$R;$PLearning 'Heavy Armor Reinforcement' that boosts defense$R;is also nice!$R;$RWith this skill,$R;even getting attacked won't hurt!$R;",
            "Knight Senior",
        ),
        (
            11000948,
            0,
            "Let me introduce the 'Thief'!$R;$PThe 'Thief' is a class specialized in attack power$R;and quick movement!$R;$RGood at using throwing weapons and short swords,$R;and there are reinforcement skills to learn!$R;$PJust by learning 'Stealth' that hides the body,$R;you can easily avoid combat.$R;",
            "Thief Senior",
        ),
        (
            11000949,
            0,
            "Sure, sure~!$R;Let me introduce the 'Archer'!$R;$PThe 'Archer' is characterized by attacking$R;long-range targets with bow and arrow!$R;$RBut because defense is a bit low,$R;when there are many monsters,$R;it might get a bit tricky.$R;$PThere are many skills to enhance bow attack power,$R;so it won't lose to other classes!$R;$RThe 'Impact Arrow' that can knock opponents away$R;is really amazing!$R;",
            "Archer Senior",
        ),
    ],
    outro: None,
};

fn knight_senior(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(senior(ctx, &KNIGHT_SENIOR_TALK))
}

/// Magic Striker Senior (11000953), East Acronia Plains (map 10025001): explains the magic-type jobs.
pub const MAGIC_STRIKER_SENIOR: EventDef = event_def(
    11000953,
    "Script.M10025001.S11000953",
    EventKind::Npc,
    magic_striker_senior,
);

const MAGIC_STRIKER_SENIOR_TALK: Senior = Senior {
    intro: (
        11000953,
        131,
        "Ahh... a beginner!$R;Anything to ask about magic-type classes?$R;",
        "Magic Striker Senior",
    ),
    ask: "Want to ask about magic-type classes?",
    ask_opts: ["Sure", "No thanks"],
    menu_title: "Which one would you like to hear about?",
    menu: [
        "Magic-type features",
        "What's a 'Mage'?",
        "What's an 'Elementalist'?",
        "What's a 'Priest'?",
        "What's a 'Dark Arts User'?",
        "No thanks",
    ],
    answers: [
        (
            11000950,
            131,
            "Then I'll begin the explanation!$R;$PMagic-type classes use magic skills.$R;$RAttack/Support/Recovery/Revival...$R;different classes use different magic.$R;$PThough some classes$R;can obtain valuable 'Knowledge Skills',$R;their gathering ability is not so high!$R;$RThe amount of luggage they can carry is also small,$R;so it's better to act with companions.$R;",
            "Mage Senior",
        ),
        (
            11000950,
            131,
            "Let me introduce the 'Mage'!$R;$PThe 'Mage' can use$R;non-elemental magic called 'Newborn Magic'!$R;$PSince it's not affected by elements,$R;it can demonstrate stable power anywhere.$R;$PThere are also many skills that$R;use status ailments to mess with enemies,$R;or support companions.$R;$RThe 'Mage Afterimage' that creates a small clone$R;is not only fun to look at,$R;but also a very convenient skill to use!$R;",
            "Mage Senior",
        ),
        (
            11000951,
            0,
            "Let me introduce the 'Elementalist'!$R;$PThe 'Elementalist' uses$R;$Rfour types of elemental magic: fire/water/wind/earth!$R;$RLight elemental magic is exclusive to the 'Priest',$R;and dark elemental magic is exclusive to the 'Dark Arts User'.$R;$PElementalists can learn support skills that grant elements,$R;which can power up our team members!$R;$PCasting four types of elemental area magic$R;is really exhilarating!$R;",
            "Elementalist Senior",
        ),
        (
            11000952,
            0,
            "Let me introduce the 'Priest'!$R;$PThe 'Priest' is a unique light elemental class!$R;$PIt mainly learns recovery/support-type skills!$R;$PFighting alone would be a bit difficult,$R;so it mainly takes on the role of healing companions.$R;$RHaving many spells that can cure status ailments,$R;even one Priest in the party is fine.$R;",
            "Priest Senior",
        ),
        (
            11000953,
            131,
            "Let me introduce the 'Dark Arts User'!$R;$PThe 'Dark Arts User' is a unique dark elemental class.$R;$RAmong magic types, it's the only one that can use defense skills.$R;Dark Arts Users skillfully use short swords and maces,$R;and they're magic users that can cast advanced magic$R;even at close range.$R;",
            "Dark Arts User Senior",
        ),
    ],
    outro: None,
};

fn magic_striker_senior(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(senior(ctx, &MAGIC_STRIKER_SENIOR_TALK))
}

/// Mauros (11000943), East Acronia Plains (map 10025001): Martha explains the stone fish-man and gives the stone
/// statue catalog once.
pub const MAOS: EventDef = event_def(11000943, "Script.M10025001.S11000943", EventKind::Npc, maos);

fn maos(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !has(ctx, AskedMarshaAboutMaos)? {
            return maos_first_talk(ctx);
        }
        ctx.say_npc_t(11000941, 131, "$PThat is a 'Stone Fish-Man'!$R;It's a kind of 'Animated Puppet'...$R;$RWell, it's a bit complicated to explain!$R;$PIn the 'Upper City' of 'Acropolis',$R;there's a child named Erina,$R;who will give you a simple introduction!$R;$RGo see her!$R;$PShe's still minding the store right now.$R;$PAfter you obtain an Animated Puppet,$R;go meet the 'Puppet Master Chief'!$R;$RHe's an expert on Animated Puppets,$R;and will tell you detailed information!$R;", "Martha")
    })
}

fn maos_first_talk(ctx: &mut ScriptCtx) -> ScriptResult {
    set(ctx, AskedMarshaAboutMaos)?;
    ctx.say_npc_t(11000941, 131, "Want to know about this fish?$R;$PThat is a 'Stone Fish-Man'!$R;It's a kind of 'Animated Puppet'...$R;$RWell, it's a bit complicated to explain!$R;$PIn Acropolis Upper City,$R;there's a child named Erina,$R;who will give you a simple introduction!$R;$RGo see her!$R;$PShe's still minding the store right now.$R;$RAfter logging out of the ECO world,$R;you can also use stone statues to open shops or collect items!$R;$PAfter you obtain an Animated Puppet,$R;go meet the 'Puppet Master Chief'!$R;$RHe's an expert on Animated Puppets,$R;and will tell you detailed information!$R;$PThe 'Puppet Master Chief' is in$R;the 'Guild Palace' in 'Upper City',$R;$RThe 'Guild Palace' is the$R;huge building on the north side of the city,$R;very easy to find.$R;$POh right! Let me give you this first!$R;This is the 'Stone Statue Catalog'$R;$RWith this tool, you can see all the player shops$R;in the same area!!$R;It's really convenient~!$R;$PJust double-click the catalog to use it.$R;$RWhen you go to 'Lower City', try it out!$R;", "Martha")?;
    ctx.play_sound(2040, false, 100, 50)?;
    // gift: one stone statue catalog, once per `AskedMarshaAboutMaos`
    ctx.give_item(10029600, 1, 0, 0)?;
    ctx.say_npc_t(0, 0, "Obtained 'Stone Statue Catalog'!$R;", " ")
}

/// Martha (11000941), East Acronia Plains (map 10025001): points to Titus on the bridge and shows the way.
pub const MARTHA: EventDef = event_def(
    11000941,
    "Script.M10025001.S11000941",
    EventKind::Npc,
    martha,
);

fn martha(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(11000941, 131, "If you follow the arrows,$R;you'll see 'Acropolis'!$R;$R'Titus' is on the bridge!$R;Go talk to him!$R;$P'Titus' is a Tedanya boy,$R;he should be waiting for you near the bridge.$R;", "Martha")?;
        ctx.navigate(1, 128)
    })
}

/// Merchant Senior (11000956), East Acronia Plains (map 10025001): explains the production-type jobs.
pub const MERCHANT_SENIOR: EventDef = event_def(
    11000956,
    "Script.M10025001.S11000956",
    EventKind::Npc,
    merchant_senior,
);

const MERCHANT_SENIOR_TALK: Senior = Senior {
    intro: (
        11000956,
        0,
        "Oh my, hello!!$R;$RInterested in production-type classes?$R;",
        "Merchant Senior",
    ),
    ask: "Want to hear about production-type classes?",
    ask_opts: ["Sure!", "No thanks"],
    menu_title: "Which class would you like to hear about?",
    menu: [
        "Production-type features?",
        "What's a 'Miner'?",
        "What's a 'Farmer'?",
        "What's a 'Merchant'?",
        "What's an 'Adventurer'?",
        "No thanks",
    ],
    answers: [
        (
            11000954,
            0,
            "Let me first explain the features of production-type!$R;$PProduction-type are classes with super strong abilities$R;in gathering/transport!$R;$PThey can also learn various knowledge,$R;and carry lots of luggage!$R;$PThey can also create$R;'Campfire' and 'Tent' that can recover HP$R;within a certain range!$R;All production-type classes$R;can learn how to set up a 'Tent'.$R;$RWhen resting, it's best to be in a Tent.$R;$PAfter the 2nd job change for production-type,$R;you can give attack commands to pets!$R;",
            "Miner Senior",
        ),
        (
            11000954,
            0,
            "Let me introduce the 'Miner'!$R;$PThe 'Miner' is the expert on 'Minerals'!$R;$PThe strongest at collecting minerals.$R;$RAnd they can directly smelt the minerals they gather!$R;$PThough they can't compare with warrior-type,$R;as long as they boost their combat ability,$R;they can fight to a certain degree!$R;$RThe 'Earth Wall' that summons rock walls$R;to block enemy attacks is quite practical.$R;",
            "Miner Senior",
        ),
        (
            11000955,
            0,
            "Let me introduce the 'Farmer'!$R;$PThe 'Farmer' is a class that shines throughout life!$R;$RSkills like 'Cultivation', 'Refining', 'Cooking'$R;are the pride of farmers.$R;$PTake cooking for example.$R;$REven on the road,$R:as long as you collect materials,$R;you can immediately make recovery items!$R;$RFarmers can also help reduce your luggage,$R;their refining skill is not to be underestimated!$R;$PCombat ability isn't very low either,$R;so you can fight while gathering items!$R;",
            "Farmer Senior",
        ),
        (
            11000956,
            0,
            "Let me introduce the 'Merchant'!$R;$PThe 'Merchant' is a trade-focused class!$R;$PYou can put lots of luggage in your bag,$R;and take items bought at low prices,$R;to sell at other shops at high prices.$R;$RThis is what we call the 'Haggle' and$R;'Trust' skills!$R;$PThough not suited for combat...$R;$RAs long as you have companions,$R;there are skills that can demonstrate huge power!$R;",
            "Merchant Senior",
        ),
        (
            11000954,
            0,
            "Where did that Adventurer go...$R;$RAh, that's right!$R;That guy isn't here,$R;let me introduce on his behalf!$R;$PBecause that Adventurer$R;is still inside the 'Tent' over there.$R;$RGo say hi later, okay?$R;$PThe 'Adventurer'$R;is a class with abundant monster knowledge.$R;$RCan collect lots of materials$R;from various types of enemies!$R;$PSince combat ability is quite high,$R;you can fight alone too!$R;$RBut of course, can't compare with...$R;warrior-type!$R;$PAmong 'Adventurer' skills,$R;the most distinctive is 'Camp'.$R;$RYou learn it when you change jobs.$R;$PUsing recovery-type skills,$R;is faster than sitting down to recover!$R;$RIf built in a reliable place like rocks,$P;the recovery amount will increase!$R;",
            "Miner Senior",
        ),
    ],
    outro: Some((
        11000954,
        0,
        "If you want to change jobs,$R;go to the 'Guild Palace' in 'Upper City'!$R;$RBecause most class 'Guild Chiefs',$R;are in the 'Guild Palace'.$R;$POf course there are exceptions.$R;$RLike 'Priest' must change jobs at 'White Cathedral',$R;$Rand 'Magic Striker' must change jobs at 'Black Cathedral'.$R;",
        "Miner Senior",
    )),
};

fn merchant_senior(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(senior(ctx, &MERCHANT_SENIOR_TALK))
}

pub static EVENTS: &[EventDef] = &[
    DOCTOR_KNOW_IT_ALL,
    EAST_KNIGHT_OFFICER,
    EAST_GATE_GUARD_SOUTH,
    EAST_GATE_GUARD_NORTH,
    ELEMENTALIST_SENIOR,
    FARMER_SENIOR,
    FLYING_GARDEN_ROPE,
    FOOD_SHOP_GRANNY,
    GIRL_TO_POSSESS,
    GUILD_MERCHANT,
    ITEM_REFINER,
    KNIGHT_SENIOR,
    MAGIC_STRIKER_SENIOR,
    MAOS,
    MARTHA,
    MERCHANT_SENIOR,
];
