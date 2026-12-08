//! ECO Town Abyss (map 21193000), Welcome Center (map 31300000) and Attraction Zone (map 31301000): townsfolk,
//! the information desk and the first dealer.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};

/// Dialog NPC that says each `(npc, motion, text, title)` line in order; `npc` None means the event's own NPC.
macro_rules! talker {
    ($fn_name:ident, $(($npc:expr, $motion:expr, $text:literal, $title:literal)),+ $(,)?) => {
        fn $fn_name(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
            Box::pin(async move {
                $(talk(ctx, $npc, $motion, $text, $title)?;)+
                Ok(())
            })
        }
    };
}

/// One dialog line: `npc` None is the event's own NPC.
fn talk(ctx: &mut ScriptCtx, npc: Option<u32>, motion: u16, text: &str, title: &str) -> ScriptResult {
    match npc {
        Some(npc) => ctx.say_npc_t(npc, motion, text, title),
        None => ctx.say_t(motion, text, title),
    }
}

/// Troubled Girl (11001808), ECO Town Abyss (map 21193000): small talk.
pub const TROUBLED_GIRL: EventDef = event_def(11001808, "Script.M21193000.S11001808", EventKind::Npc, troubled_girl);

talker!(
    troubled_girl,
    (
        None,
        0,
        "It's cold, so I want to light the fireplace.$R;$RBut without fire, it's impossible.$R;$PAt this rate, I'll freeze to death!$R;$RTroubled, troubled....$R;",
        "Troubled Girl"
    )
);

/// Troubled Man (11001798), ECO Town Abyss (map 21193000): small talk.
pub const TROUBLED_MAN: EventDef = event_def(11001798, "Script.M21193000.S11001798", EventKind::Npc, troubled_man);

talker!(
    troubled_man,
    (
        None,
        0,
        "Coffee milk, or$R;$Rfruit milk....$R;$ROr maybe simple plain milk....$R;$PUnexpectedly, the choice of$R;caramel cappuccino is also tempting.$R;$PBut since I came all the way to the sea,$R;I feel like I shouldn't have to make$R;post-bath choices....$R;",
        "Troubled Man"
    )
);

/// Uninterested Audience (11001819), ECO Town Abyss (map 21193000): small talk.
pub const UNINTERESTED_AUDIENCE_1819: EventDef = event_def(
    11001819,
    "Script.M21193000.S11001819",
    EventKind::Npc,
    uninterested_audience_1819,
);

talker!(
    uninterested_audience_1819,
    (
        None,
        0,
        "There he goes again, this guy.$R;$RNothing's going to change anyway.$R;",
        "Uninterested Audience"
    )
);

/// Uninterested Audience (11001820), ECO Town Abyss (map 21193000): small talk.
pub const UNINTERESTED_AUDIENCE_1820: EventDef = event_def(
    11001820,
    "Script.M21193000.S11001820",
    EventKind::Npc,
    uninterested_audience_1820,
);

talker!(
    uninterested_audience_1820,
    (
        None,
        0,
        "I get what that person is saying, but$R;it's all going to be in vain.$R;$RThat's just how the world works.$R;",
        "Uninterested Audience"
    )
);

/// Uninterested Audience (11001821), ECO Town Abyss (map 21193000): small talk.
pub const UNINTERESTED_AUDIENCE_1821: EventDef = event_def(
    11001821,
    "Script.M21193000.S11001821",
    EventKind::Npc,
    uninterested_audience_1821,
);

talker!(
    uninterested_audience_1821,
    (
        None,
        0,
        "Having that person's values forced on me, well....$R;$RHonestly, I can't go along with him.$R;Even if it's a sound argument.$R;",
        "Uninterested Audience"
    )
);

/// Uninterested Audience (11001822), ECO Town Abyss (map 21193000): small talk.
pub const UNINTERESTED_AUDIENCE_1822: EventDef = event_def(
    11001822,
    "Script.M21193000.S11001822",
    EventKind::Npc,
    uninterested_audience_1822,
);

talker!(
    uninterested_audience_1822,
    (
        None,
        0,
        "Even if what that person says is true,$R;we'd just be used by him, right?$R;$PIn the end, he's just shouting loudly$R;for his own satisfaction.$R;$RWhat a waste.$R;",
        "Uninterested Audience"
    )
);

/// Worried Man (11001810), ECO Town Abyss (map 21193000): small talk.
pub const WORRIED_MAN: EventDef = event_def(11001810, "Script.M21193000.S11001810", EventKind::Npc, worried_man);

talker!(
    worried_man,
    (
        None,
        0,
        "Even though it's past our meeting time,$R;she still hasn't come....$R;$RDid she stand me up....$R;$PNo, maybe something happened to her!$R;$RIs she alright?$R;Did she get into an accident?$R;$PUgh, I'm so worried!$R;",
        "Worried Man"
    )
);

/// Youthful Man (11001803), ECO Town Abyss (map 21193000): small talk.
pub const YOUTHFUL_MAN: EventDef = event_def(11001803, "Script.M21193000.S11001803", EventKind::Npc, youthful_man);

talker!(
    youthful_man,
    (
        None,
        0,
        "I-it's already autumn.$R;Time flies so fast....$R;$P....It's the same old thing every time,$R;this is getting really boring.$R;",
        "Youthful Man"
    )
);

/// Youthful Woman (11001804), ECO Town Abyss (map 21193000): small talk.
pub const YOUTHFUL_WOMAN: EventDef = event_def(11001804, "Script.M21193000.S11001804", EventKind::Npc, youthful_woman);

talker!(
    youthful_woman,
    (
        None,
        0,
        "I love autumn.$R;There's a quiet liveliness to it,$R;and it makes me feel kind of giddy.$R;$P....I wish this excitement$R;could last forever.$R;",
        "Youthful Woman"
    )
);

/// Bunny-chan (11001739), ECO Town Welcome Center (map 31300000): points to the Attraction Zone.
pub const BUNNY_CHAN_1739: EventDef =
    event_def(11001739, "Script.M31300000.S11001739", EventKind::Npc, bunny_chan_1739);

talker!(
    bunny_chan_1739,
    (None, 65535, "This is the Attraction Zone!$R;", "Bunny-chan")
);

/// Bunny-chan (11001740), ECO Town Welcome Center (map 31300000): points to the Attraction Zone.
pub const BUNNY_CHAN_1740: EventDef =
    event_def(11001740, "Script.M31300000.S11001740", EventKind::Npc, bunny_chan_1740);

talker!(
    bunny_chan_1740,
    (None, 65535, "This is the Attraction Zone!$R;", "Bunny-chan")
);

/// Dominion Adventurer (11001847), ECO Town Welcome Center (map 31300000): small talk.
pub const DOMINION_ADVENTURER: EventDef = event_def(
    11001847,
    "Script.M31300000.S11001847",
    EventKind::Npc,
    dominion_adventurer,
);

talker!(
    dominion_adventurer,
    (
        None,
        0,
        ".... damn it!$R;There's no prize I particularly want$R;$R but I'm hooked on Daifugou$R;and can't quit!!$R;",
        "Dominion Adventurer"
    )
);

/// Emil Adventurer (11001845), ECO Town Welcome Center (map 31300000): three-way small talk.
pub const EMIL_ADVENTURER: EventDef =
    event_def(11001845, "Script.M31300000.S11001845", EventKind::Npc, emil_adventurer);

talker!(
    emil_adventurer,
    (
        None,
        0,
        "Definitely! Pink!$R;I'm not leaving this town$R;until I get my hands on the$R;'Swim Ring (Pink)'!$R;",
        "Emil Adventurer"
    ),
    (
        Some(11001846),
        0,
        "C-calm down.$R;$R Other customers are$R;looking over here....$R;",
        "Tedanian Adventurer"
    ),
    (Some(11001847), 0, ".... oh dear.$R;", "Dominion Adventurer"),
);

/// Fluffy Bunny (11001741), ECO Town Welcome Center (map 31300000): silent mascot.
pub const FLUFFY_BUNNY_1741: EventDef = event_def(
    11001741,
    "Script.M31300000.S11001741",
    EventKind::Npc,
    fluffy_bunny_1741,
);

talker!(fluffy_bunny_1741, (Some(11001741), 131, "....$R;", "Fluffy Bunny"));

/// Fluffy Bunny (11001742), ECO Town Welcome Center (map 31300000): silent mascot.
pub const FLUFFY_BUNNY_1742: EventDef = event_def(
    11001742,
    "Script.M31300000.S11001742",
    EventKind::Npc,
    fluffy_bunny_1742,
);

talker!(fluffy_bunny_1742, (Some(11001741), 131, "....$R;", "Fluffy Bunny"));

/// Fluffy Bunny (11001753), ECO Town Welcome Center (map 31300000): silent mascot.
pub const FLUFFY_BUNNY_1753: EventDef = event_def(
    11001753,
    "Script.M31300000.S11001753",
    EventKind::Npc,
    fluffy_bunny_1753,
);

talker!(fluffy_bunny_1753, (Some(11001741), 131, "....$R;", "Fluffy Bunny"));

/// Fluffy Bunny (11001754), ECO Town Welcome Center (map 31300000): silent mascot.
pub const FLUFFY_BUNNY_1754: EventDef = event_def(
    11001754,
    "Script.M31300000.S11001754",
    EventKind::Npc,
    fluffy_bunny_1754,
);

talker!(fluffy_bunny_1754, (Some(11001741), 131, "....$R;", "Fluffy Bunny"));

/// Gentle Tiny (11001730), ECO Town Welcome Center (map 31300000): small talk.
pub const GENTLE_TINY: EventDef = event_def(11001730, "Script.M31300000.S11001730", EventKind::Npc, gentle_tiny);

talker!(
    gentle_tiny,
    (
        None,
        131,
        "I just stopped by this town for work$R;and have been stuck for thousands of years.$R;$R Hmm, troubled, troubled....$R;",
        "Gentle Tiny"
    )
);

/// Information Desk (11001724), ECO Town Welcome Center (map 31300000): town guide that points the way to the
/// shops, the hot spring or the minigames.
pub const INFORMATION_DESK: EventDef =
    event_def(11001724, "Script.M31300000.S11001724", EventKind::Npc, information_desk);

fn information_desk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        const TITLE: &str = "Information Center";
        ctx.say_t(
            131,
            "Welcome to ECO Town!$R;$R On your right is the Shop Zone.$R;On your left is the Hot Spring Zone.$R;Beyond is the Attraction Zone.$R;",
            TITLE,
        )?;
        let opts = [
            "No business",
            "I want to shop!",
            "I want to relax in the hot spring!",
            "I want to play minigames!",
        ];
        match ctx.select("Feel free to ask anything!", "", &opts).await? {
            2 => {
                ctx.say_t(
                    131,
                    "Shopping?$R;$P For shopping, please$R;visit the Shop Zone$R;where shops are lined up.$R;$P We sell hot spring essentials like 'Headrest Towels' and$R;'ECO Town T-shirts' which are perfect$R;for souvenirs.$R;$P However, within the town$R;only the town-exclusive coin 'ecoin'$R;is accepted$R;regular currency$R;cannot be used.$R;$P 'ecoin' can be$R;exchanged with gold at the$R;'ecoin Counter'.$R;$R I'll guide you, so$R;please follow the arrow.$R;",
                    TITLE,
                )?;
                ctx.navigate(19, 45)?;
            }
            3 => {
                ctx.say_t(
                    131,
                    "Hot spring?$R;$P The hot spring is on your left.$R;$R Our town's hot spring is$R;called the 'Vitality Spring'$R;and is said to promote health$R;and boost stamina.$R;$P Anyone heading to the Whale Mountain Dungeon$R;should definitely use it before departing.$R;$R I'll guide you, so$R;please follow the arrow.$R;",
                    TITLE,
                )?;
                ctx.navigate(41, 76)?;
            }
            4 => {
                ctx.say_t(
                    131,
                    "Minigames?$R;$P For minigames$R;you can play in the Attraction Zone$R;in the back.$R;$P To play, you'll need$R;the town-exclusive coin 'ecoin'.$R;$P 'ecoin' can be$R;exchanged with gold at the$R;'ecoin Counter'.$R;$R I'll guide you, so$R;please follow the arrow.$R;",
                    TITLE,
                )?;
                ctx.navigate(45, 18)?;
            }
            _ => {}
        }
        Ok(())
    })
}

/// Postino (11001731), ECO Town Welcome Center (map 31300000): small talk.
pub const POSTINO: EventDef = event_def(11001731, "Script.M31300000.S11001731", EventKind::Npc, postino);

talker!(
    postino,
    (
        None,
        131,
        "Actually, sir.$R;$R My wife found out about my affair$R;so I escaped to ECO Town.$R;",
        "Postino"
    )
);

/// Titania Adventurer (11001846), ECO Town Welcome Center (map 31300000): two-way small talk.
pub const TITANIA_ADVENTURER: EventDef = event_def(
    11001846,
    "Script.M31300000.S11001846",
    EventKind::Npc,
    titania_adventurer,
);

talker!(
    titania_adventurer,
    (
        None,
        0,
        "I keep losing to the leader at Daifugou$R;and now I'm deep in the red....$R;",
        "Tedanian Adventurer"
    ),
    (
        Some(11001845),
        0,
        "What are you saying?$R;It's because you're too weak$R;isn't it!$R;",
        "Emil Adventurer"
    ),
);

/// Travel Agency (11001758), ECO Town Welcome Center (map 31300000): small talk.
pub const TRAVEL_AGENCY: EventDef = event_def(11001758, "Script.M31300000.S11001758", EventKind::Npc, travel_agency);

talker!(
    travel_agency,
    (
        None,
        131,
        "Local fresh information and$R;tour, hotel, spa$R;reservation arrangements are my job!$R;",
        "Travel Agency"
    )
);

/// Wilhelm (11001844), ECO Town Welcome Center (map 31300000): small talk.
pub const WILHELM: EventDef = event_def(11001844, "Script.M31300000.S11001844", EventKind::Npc, wilhelm);

talker!(
    wilhelm,
    (
        None,
        65535,
        "....$R;$R ....no more, I....$R;won't fight against fate....$R;",
        "Wilhelm"
    )
);

/// Curious Woman (11001886), ECO Town Attraction Zone (map 31301000): small talk with a narrator line.
pub const CURIOUS_WOMAN: EventDef = event_def(11001886, "Script.M31301000.S11001886", EventKind::Npc, curious_woman);

talker!(
    curious_woman,
    (
        None,
        0,
        "(....Anyway, that outfit$R;isn't she embarrassed?)$R;",
        "Curious Woman"
    ),
    (
        Some(0),
        0,
        "I can intensely feel the gaze$R;of a top model wearing$R;a fundoshi....$R;",
        " "
    ),
    (
        None,
        0,
        "(Honestly, I wish she'd stop looking over here.$R;It's making me feel embarrassed too.$R;)$R;",
        "Curious Woman"
    ),
);

/// Dealer (11001743), ECO Town Attraction Zone (map 31301000): ecoin stamp draw, gold lottery and gold dice.
pub const DEALER: EventDef = event_def(11001743, "Script.M31301000.S11001743", EventKind::Npc, dealer);

fn dealer(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(gamble(ctx))
}

/// The dealer's game menu: pay with ecoin or with gold.
async fn gamble(ctx: &mut ScriptCtx) -> ScriptResult {
    match ctx
        .select("How would you like to play?", "", &["ecoin", "Gold", "Don't gamble"])
        .await?
    {
        1 => {
            let (name, ecoin) = ctx.pc_mut(|pc| (pc.name.clone(), pc.ecoin()))?;
            if ecoin > 1 {
                ctx.say_t(
                    131,
                    &format!("$CR {name} $CDYou currently have$R;$CR{ecoin} $CDecoin$R;"),
                    "",
                )?;
                if ctx
                    .select("What to play?", "", &["Stamp Draw", "Unused", "Don't gamble"])
                    .await?
                    == 1
                {
                    return stamp_draw(ctx).await;
                }
            }
            ctx.say_npc_t(
                0,
                131,
                "To play the mini-game you need$R;to have at least $CR1$CD ecoin.$R;$RFirst go find the $CRecoin counter$CD$R;and purchase enough ecoin.$R;",
                "Dealer",
            )
        }
        2 => match ctx
            .select("What to play?", "", &["Lottery", "Dice", "Don't gamble"])
            .await?
        {
            1 => lottery(ctx),
            2 => dice(ctx).await,
            _ => Ok(()),
        },
        _ => Ok(()),
    }
}

/// Stamp draw: 5000 ecoin for a 20 % chance at one draw of the "100ky" treasure.
async fn stamp_draw(ctx: &mut ScriptCtx) -> ScriptResult {
    let ecoin = ctx.pc_mut(|pc| pc.ecoin())?;
    if ecoin <= 5000 {
        return ctx.say_t(
            131,
            &format!("Not enough ecoin, you currently have$R;$CR{ecoin}$CDecoin$R;"),
            "Dealer",
        );
    }
    if ctx.select("Draw?", "", &["Draw", "Don't draw"]).await? != 1 {
        return Ok(());
    }
    // security: the ecoin is checked again and taken in one step after the menu, so it cannot be spent twice
    let paid = ctx.pc_mut(|pc| {
        let ecoin = pc.ecoin();
        if ecoin <= 5000 {
            return Err(ecoin);
        }
        pc.set_ecoin(ecoin - 5000);
        Ok(())
    })?;
    if let Err(ecoin) = paid {
        return ctx.say_t(
            131,
            &format!("Not enough ecoin, you currently have$R;$CR{ecoin}$CDecoin$R;"),
            "Dealer",
        );
    }
    if ctx.random(0, 99)? < 20 {
        // gift: the draw is paid for with the 5000 ecoin taken above
        return ctx.give_random_treasure("100ky");
    }
    let ecoin = ctx.pc_mut(|pc| pc.ecoin())?;
    ctx.say_t(
        131,
        &format!("Welcome back, you currently have$R;$CR{ecoin}$CDecoin$R;"),
        "Dealer",
    )
}

/// Takes `cost` gold when the PC holds more than `cost - 1`; false when it does not.
fn pay_gold(ctx: &mut ScriptCtx, cost: i64) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| {
        let gold = pc.gold();
        if gold < cost {
            return false;
        }
        pc.set_gold(gold - cost);
        true
    })
}

/// Lottery: 100000 gold for a 20 % chance at one draw of the "kuji14" treasure.
fn lottery(ctx: &mut ScriptCtx) -> ScriptResult {
    if !pay_gold(ctx, 100_000)? {
        return ctx.say(131, "Not enough gold!$R;");
    }
    if ctx.random(0, 99)? < 20 {
        // gift: the draw is paid for with the 100000 gold taken by pay_gold above
        return ctx.give_random_treasure("kuji14");
    }
    ctx.say(131, "Bad luck!$R;")
}

/// Shows the die face `effect`, then the result line.
fn roll(ctx: &mut ScriptCtx, effect: u32, text: &str) -> ScriptResult {
    ctx.show_effect(effect)?;
    ctx.wait(660)?;
    ctx.say_npc_t(0, 131, text, "")
}

const TOO_BAD: &str = "Too bad!$R;";
const CONGRATULATIONS: &str = "Congratulations!$R;";

/// Dice: the 100K and 500K stakes play; the larger stakes do nothing.
async fn dice(ctx: &mut ScriptCtx) -> ScriptResult {
    let opts = [
        "1 - 100K",
        "2 - 500K",
        "3 - 1M",
        "4 - 5M",
        "5 - 10M",
        "6 - 50M",
        "Don't gamble",
    ];
    match ctx.select("Choose", "", &opts).await? {
        1 => {
            if !pay_gold(ctx, 100_000)? {
                return ctx.say(131, "Not enough gold!$R;");
            }
            match ctx.random(1, 6)? {
                1 => {
                    roll(ctx, 4523, CONGRATULATIONS)?;
                    // gift: the prize is paid for with the 100000 gold taken by pay_gold above
                    ctx.give_item(10009551, 1, 0, 0)?;
                }
                face => roll(ctx, 4522 + face as u32, TOO_BAD)?,
            }
        }
        2 => {
            if !pay_gold(ctx, 500_000)? {
                return ctx.say(131, "Not enough gold!$R;");
            }
            match ctx.random(1, 3)? {
                1 => {
                    if ctx.random(0, 99)? < 20 {
                        ctx.show_effect(4524)?;
                        ctx.wait(660)?;
                        // gift: the draw is paid for with the 500000 gold taken by pay_gold above
                        ctx.give_random_treasure("RPG")?;
                        return ctx.say_npc_t(0, 131, CONGRATULATIONS, "");
                    }
                    roll(ctx, 4523, TOO_BAD)?;
                }
                // faces 3/4 on a 2, faces 5/6 on a 3, each half the time
                pair => {
                    let face = if ctx.random(0, 99)? < 50 { 2 * pair - 1 } else { 2 * pair };
                    roll(ctx, 4522 + face as u32, TOO_BAD)?;
                }
            }
        }
        _ => {}
    }
    Ok(())
}

pub static EVENTS: &[EventDef] = &[
    TROUBLED_GIRL,
    TROUBLED_MAN,
    UNINTERESTED_AUDIENCE_1819,
    UNINTERESTED_AUDIENCE_1820,
    UNINTERESTED_AUDIENCE_1821,
    UNINTERESTED_AUDIENCE_1822,
    WORRIED_MAN,
    YOUTHFUL_MAN,
    YOUTHFUL_WOMAN,
    BUNNY_CHAN_1739,
    BUNNY_CHAN_1740,
    DOMINION_ADVENTURER,
    EMIL_ADVENTURER,
    FLUFFY_BUNNY_1741,
    FLUFFY_BUNNY_1742,
    FLUFFY_BUNNY_1753,
    FLUFFY_BUNNY_1754,
    GENTLE_TINY,
    INFORMATION_DESK,
    POSTINO,
    TITANIA_ADVENTURER,
    TRAVEL_AGENCY,
    WILHELM,
    CURIOUS_WOMAN,
    DEALER,
];
