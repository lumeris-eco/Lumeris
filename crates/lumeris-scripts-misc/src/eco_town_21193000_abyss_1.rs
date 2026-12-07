//! ECO Town Abyss (map 21193000): townsfolk, the water-dragon quest givers and the ancient-weapon traders.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::ECOchen;

/// Plain one-line dialog NPC: says `$text` with the title `$title`.
macro_rules! talker {
    ($fn_name:ident, $text:literal, $title:literal) => {
        fn $fn_name(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
            Box::pin(async move { ctx.say_t(0, $text, $title) })
        }
    };
}

/// Excited Woman (11001811), ECO Town Abyss (map 21193000): small talk.
pub const EXCITED_WOMAN: EventDef = event_def(
    11001811,
    "Script.M21193000.S11001811",
    EventKind::Npc,
    excited_woman,
);

talker!(
    excited_woman,
    "Today is my first date with him!$R;$R....I came a bit early though.$R;$PBut waiting like this is$R;exciting and fun!$R;$PI wonder where he'll take me today?$R;Can't wait!$R;",
    "Excited Woman"
);

/// Flower Viewer (11001790), ECO Town Abyss (map 21193000): small talk.
pub const FLOWER_VIEWER_1790: EventDef = event_def(
    11001790,
    "Script.M21193000.S11001790",
    EventKind::Npc,
    flower_viewer_1790,
);

talker!(
    flower_viewer_1790,
    "Flowers are nice, but....$R;$RWe don't need the singing....$R;$ROnly that one keeps singing....$R;$PMore importantly,$R;I'm hungry.$R;$PI wonder when that guy who went to buy food$R;is coming back.$R;",
    "Flower Viewer"
);

/// Flower Viewer (11001791), ECO Town Abyss (map 21193000): small talk.
pub const FLOWER_VIEWER_1791: EventDef = event_def(
    11001791,
    "Script.M21193000.S11001791",
    EventKind::Npc,
    flower_viewer_1791,
);

talker!(
    flower_viewer_1791,
    "It's not bad, but$R;it's not great either....$R;$PEver since I came here today,$R;I've been forced to listen to it.$R;$PEven if it were the most beautiful voice in the world,$R;hearing it this much would get tiring.$R;",
    "Flower Viewer"
);

/// Flower Viewer (11001792), ECO Town Abyss (map 21193000): small talk.
pub const FLOWER_VIEWER_1792: EventDef = event_def(
    11001792,
    "Script.M21193000.S11001792",
    EventKind::Npc,
    flower_viewer_1792,
);

talker!(
    flower_viewer_1792,
    "There's the saying 'dango over flowers,' but$R;there's no saying 'flowers over dango.'$R;Mysterious!$R;",
    "Flower Viewer"
);

/// Flower Viewer (11001793), ECO Town Abyss (map 21193000): small talk.
pub const FLOWER_VIEWER_1793: EventDef = event_def(
    11001793,
    "Script.M21193000.S11001793",
    EventKind::Npc,
    flower_viewer_1793,
);

talker!(
    flower_viewer_1793,
    "I've been tired lately, so I'm really sleepy....$R;$PMaybe I'll just sleep here~$R;What should I do~$R;I can't decide~$R;",
    "Flower Viewer"
);

/// Great Master (11001818), ECO Town Abyss (map 21193000): small talk.
pub const GREAT_MASTER: EventDef = event_def(
    11001818,
    "Script.M21193000.S11001818",
    EventKind::Npc,
    great_master,
);

talker!(
    great_master,
    "Listen well!$R;Now is the time to unite!$R;$PThe power of our group....$R;No!$R;We must combine the power of humanity$R;to tackle this problem!$R;$PI need your strength, gentlemen!$R;$RWith our power, we shall move the world!$R;",
    "Great Master"
);

// ---- Hagen: ancient weapons ---------------------------------------------------------------------------------------

/// The three base materials every ancient weapon takes, one of each.
const BASE_MATERIALS: [(u32, u16); 3] = [(10066400, 1), (10067000, 1), (10066600, 1)];
const HAGEN_PRICE: u32 = 20000;
const NO_MATERIALS: &str = "Don't waste my time without materials.$R;";

/// The six weapon groups: extra materials and the three weapons of the group. Flattened in order they are also the
/// draw table of the fully random exchange.
type WeaponGroup = (&'static [(u32, u16)], [u32; 3]);
const GROUPS: [WeaponGroup; 6] = [
    (
        &[(10066700, 1), (10066800, 1)],
        [10067900, 10068100, 10069500],
    ),
    (
        &[(10066700, 1), (10066900, 1)],
        [10068300, 10068000, 10069100],
    ),
    (
        &[(10066800, 1), (10066900, 1)],
        [10068500, 10068700, 10069000],
    ),
    (&[(10066700, 2)], [10068600, 10068200, 10069200]),
    (&[(10066800, 2)], [10068400, 10069300, 10068900]),
    (&[(10066900, 2)], [10069400, 10068800, 10069600]),
];

/// Hagen (11001788), ECO Town Abyss (map 21193000): trades the three base materials, extra materials and 20000
/// ecoin for an ancient weapon, either fully random or picked from a group.
pub const HAGEN: EventDef = event_def(
    11001788,
    "Script.M21193000.S11001788",
    EventKind::Npc,
    hagen,
);

fn hagen(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !has_base_materials(ctx)? {
            ctx.say_t(0, "Ah... what am I doing?$R;$PRight now I'm searching for$R;good materials, I'm quite busy.$R;$RIf you have something to say, save it for later.$R;", "Hagen")?;
            return ctx.say_t(0, "What, where do you find these things?$R;Although these items also exist in the worlds of the three races,$R;you should be able to find lost people in the depths of the abyss.$R;They often produce some unbelievable things.$R;Try asking them.$R;", "Hagen");
        }
        if ctx.pc_mut(|pc| pc.ecoin())? < HAGEN_PRICE {
            return ctx.say_t(
                0,
                "Hey hey, looks like your ecoin isn't enough!$R;",
                "Hagen",
            );
        }
        ctx.say_t(0, "Each of us has things we must protect.$R;These items$R;should be useful to you.$R;I will take what I need too.", "Hagen")?;
        ctx.say_t(0, "So, how do you want to choose?$R;It's all junk anyway.$R;Bring me something more useful....$P;(Hagen looks around at this strange space)$P;Fine, I'll take some time to sort them for you.$R;", "Hagen")?;
        let opts = [
            "Completely random exchange",
            "Categorized exchange",
            "Don't exchange",
        ];
        match ctx.select("Exchange ancient weapons?", "", &opts).await? {
            1 => {
                // intentional: the draw is 1..=17, so the last weapon of the table (card) never comes up
                let r = ctx.random(1, 17)? as usize - 1;
                hagen_trade(ctx, &[], GROUPS[r / 3].1[r % 3])?;
            }
            2 if has_base_materials(ctx)? => {
                if ctx.pc_mut(|pc| pc.ecoin())? < HAGEN_PRICE {
                    return ctx.say_t(0, "Looks like your ecoin isn't enough!$R;", "Hagen");
                }
                ctx.say_t(0, "Alright, let me explain.$R;Group 1 is one-handed sword, dagger, throwing weapon$R;This group requires Spirit-Possessed Iron Cloth and Heaven Spirit Bead$R;Group 2 is one-handed axe, rapier, and pistol$R;This group requires Spirit-Possessed Iron Cloth and Phantom Flame$R;", "Hagen")?;
                ctx.say_t(0, "Group 3 is one-handed mace, magic wand, and crossbow$R;This group requires Phantom Flame and Heaven Spirit Bead$R;Group 4 is two-handed mace, claw, and rifle$R;This group requires two Spirit-Possessed Iron Cloths$R;", "Hagen")?;
                ctx.say_t(0, "Group 5 is two-handed axe, whip, and bow$R;This group requires two Heaven Spirit Beads$R;Group 6 is instrument, book, and..card$R;This group requires two Phantom Flames$R;", "Hagen")?;
                let groups = [
                    "Group 1",
                    "Group 2",
                    "Group 3",
                    "Group 4",
                    "Group 5",
                    "Group 6",
                    "Don't exchange",
                ];
                let g = ctx.select("Exchange ancient weapons?", "", &groups).await?;
                if (1..=6).contains(&g) {
                    hagen_group(ctx, usize::from(g) - 1).await?;
                }
                return Ok(());
            }
            _ => {}
        }
        ctx.say_t(0, "....Meluti....$R;It won't be long now....$R;", "Hagen")
    })
}

fn has_base_materials(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    for (id, n) in BASE_MATERIALS {
        if ctx.count_item(id)? < i32::from(n) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// One weapon group: the extra materials, a confirmation, then one of the group's weapons.
async fn hagen_group(ctx: &mut ScriptCtx, g: usize) -> ScriptResult {
    let (extra, weapons) = GROUPS[g];
    let mut has = true;
    for &(id, n) in extra {
        has &= ctx.count_item(id)? >= i32::from(n);
    }
    if has
        && ctx
            .select("Exchange?", "", &["Exchange", "Don't exchange"])
            .await?
            == 1
    {
        // intentional: the draw is 1..=2, so the third weapon of a group never comes up
        let r = ctx.random(1, 2)? as usize - 1;
        return hagen_trade(ctx, extra, weapons[r]);
    }
    ctx.say_t(0, NO_MATERIALS, "Hagen")
}

/// Takes the base materials, `extra` and the ecoin price and gives `weapon`.
fn hagen_trade(ctx: &mut ScriptCtx, extra: &[(u32, u16)], weapon: u32) -> ScriptResult {
    // security: the ecoin and materials are checked again after the last selection, and the materials and weapon
    // change hands in one step, so a full bag or a dropped material ends the trade without a payment
    if ctx.pc_mut(|pc| pc.ecoin())? < HAGEN_PRICE {
        return Ok(());
    }
    let mut take = BASE_MATERIALS.to_vec();
    take.extend_from_slice(extra);
    if ctx.exchange(&take, &[(weapon, 1)])? {
        ctx.pc_mut(|pc| pc.set_ecoin(pc.ecoin() - HAGEN_PRICE))?;
    }
    Ok(())
}

/// Happy-Looking Woman (11001806), ECO Town Abyss (map 21193000): small talk.
pub const HAPPY_LOOKING_WOMAN: EventDef = event_def(
    11001806,
    "Script.M21193000.S11001806",
    EventKind::Npc,
    happy_looking_woman,
);

talker!(
    happy_looking_woman,
    "Ahh~$R;Winter really is all about the kotatsu~$R;$PI don't want to leave here~$R;Moving is such a hassle~$R;",
    "Happy-Looking Woman"
);

/// Lewis (11001786), ECO Town Abyss (map 21193000): quest 68 after the water dragon, otherwise a song.
pub const LEWIS: EventDef = event_def(
    11001786,
    "Script.M21193000.S11001786",
    EventKind::Npc,
    lewis,
);

fn lewis(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(ECOchen::AfterWaterDragon))? {
            return ctx.handle_quest(68).await;
        }
        ctx.say_t(0, "Looking back, ah...$R;Your wings are no longer visible$R;$RThe vow on the hill of Acropolis$R;Have you forgotten?$R;$PDon't you cry! Forever pururu$R;$RYour touch, so similar$R;$PDon't you cry! Up to that point, kokko~$R;$RYour warmth, so similar$R;$PWhat won't disappear is the ring on my head$R;Still the same now$R;$PCough cough!$R;$PSomething seems to be wrong with my throat.$R;$PHow troubling,$R;at this rate, I won't be able to share my$R;beautiful voice with everyone!$R;", "Lewis")
    })
}

/// Menu-Choosing Man (11001812), ECO Town Abyss (map 21193000): small talk.
pub const MENU_CHOOSING_MAN: EventDef = event_def(
    11001812,
    "Script.M21193000.S11001812",
    EventKind::Npc,
    menu_choosing_man,
);

talker!(
    menu_choosing_man,
    "Every item on this menu is the right choice.$R;$RIt's one of my daily pleasures!$R;$RNow then, what should I order today?$R;",
    "Menu-Choosing Man"
);

/// Mysterious Girl (11001799), ECO Town Abyss (map 21193000): small talk.
pub const MYSTERIOUS_GIRL: EventDef = event_def(
    11001799,
    "Script.M21193000.S11001799",
    EventKind::Npc,
    mysterious_girl,
);

talker!(
    mysterious_girl,
    "It's scary outside, so I don't want to leave the swim ring.$R;$PBut sometimes I want to come out.$R;$RBut I can't.$R;Mysterious!$R;",
    "Mysterious Girl"
);

/// Over-Relaxed Woman (11001816), ECO Town Abyss (map 21193000): small talk.
pub const OVER_RELAXED_WOMAN: EventDef = event_def(
    11001816,
    "Script.M21193000.S11001816",
    EventKind::Npc,
    over_relaxed_woman,
);

talker!(
    over_relaxed_woman,
    "I've relaxed too much,$R;I don't want to leave this place anymore~$R;$PAhh~ moving is too much trouble....$R;$RI could just stay like this forever~$R;",
    "Over-Relaxed Woman"
);

/// Post-Meal Man (11001815), ECO Town Abyss (map 21193000): small talk.
pub const POST_MEAL_MAN: EventDef = event_def(
    11001815,
    "Script.M21193000.S11001815",
    EventKind::Npc,
    post_meal_man,
);

talker!(
    post_meal_man,
    "Whew....$R;$RWow, that was delicious!$R;$PNow I'm enjoying one of the post-meal pleasures,$R;savoring some coffee.$R;$PHuh?$R;By the way, where is this place?$R;$PThat's obvious.$R;$RIt's a family restaurant.$R;",
    "Post-Meal Man"
);

/// Pre-Meal Man (11001813), ECO Town Abyss (map 21193000): small talk.
pub const PRE_MEAL_MAN: EventDef = event_def(
    11001813,
    "Script.M21193000.S11001813",
    EventKind::Npc,
    pre_meal_man,
);

talker!(
    pre_meal_man,
    "The time between ordering food and it arriving$R;feels really long, doesn't it?$R;$PNot yet, not yet~?$R;Restless.$R;",
    "Pre-Meal Man"
);

/// Spiritually Sensitive Man (11001809), ECO Town Abyss (map 21193000): small talk.
pub const SPIRITUALLY_SENSITIVE_MAN: EventDef = event_def(
    11001809,
    "Script.M21193000.S11001809",
    EventKind::Npc,
    spiritually_sensitive_man,
);

talker!(
    spiritually_sensitive_man,
    "I-I can see them!$R;I can see them!$R;$RCountless souls are swirling in this land!$R;$PYou should run away too, quickly!$R;$RIt's dangerous to stay here!$R;$P....Me?$R;$RI'm taking refuge in this tent$R;because it's dangerous out there.$R;",
    "Spiritually Sensitive Man"
);

/// Relaxing Woman (11001817), ECO Town Abyss (map 21193000): small talk.
pub const RELAXING_WOMAN: EventDef = event_def(
    11001817,
    "Script.M21193000.S11001817",
    EventKind::Npc,
    relaxing_woman,
);

talker!(
    relaxing_woman,
    "It's a little break from busy daily life.$R;$RSorry, but could you leave me alone?$R;Just for this moment, I don't want to return to reality.$R;",
    "Relaxing Woman"
);

/// Baked Sweet Potato Girl (11001805), ECO Town Abyss (map 21193000): small talk.
pub const BAKED_SWEET_POTATO_GIRL: EventDef = event_def(
    11001805,
    "Script.M21193000.S11001805",
    EventKind::Npc,
    baked_sweet_potato_girl,
);

talker!(
    baked_sweet_potato_girl,
    "I'm baking sweet potatoes.$R;Will they turn out delicious?$R;$P....Huh?$R;The fire's gone out!$R;$RWell, for delicious baked sweet potatoes,$R;I'll patiently wait for the fire to start~$R;",
    "Baked Sweet Potato Girl"
);

// ---- Lowen: rainbow-colored thread --------------------------------------------------------------------------------

const RAINBOW_FRAGMENT: u32 = 10066500;
const RAINBOW_THREAD: u32 = 10066600;
const LOWEN_PRICE: u32 = 10000;

/// Lowen (11001787), ECO Town Abyss (map 21193000): after the water dragon, makes rainbow-colored thread from a
/// rainbow-colored fragment and 10000 ecoin.
pub const LOWEN: EventDef = event_def(
    11001787,
    "Script.M21193000.S11001787",
    EventKind::Npc,
    lowen,
);

fn lowen(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(ECOchen::AfterWaterDragon))? {
            if ctx.count_item(RAINBOW_FRAGMENT)? > 0 {
                if ctx.pc_mut(|pc| pc.ecoin())? >= LOWEN_PRICE {
                    ctx.say_t(0, "Bring the rainbow-colored fragments$R;$PAlong with 10000 ecoin$R;I'll make it for you right away, hehe.$R;", "Lowen")?;
                    if ctx
                        .select("Exchange?", "", &["Exchange", "Don't exchange"])
                        .await?
                        == 1
                    {
                        // security: the ecoin is checked again after the selection, and the fragment and thread
                        // change hands in one step before the ecoin is taken
                        if ctx.pc_mut(|pc| pc.ecoin())? >= LOWEN_PRICE
                            && ctx.exchange(&[(RAINBOW_FRAGMENT, 1)], &[(RAINBOW_THREAD, 1)])?
                        {
                            ctx.pc_mut(|pc| pc.set_ecoin(pc.ecoin() - LOWEN_PRICE))?;
                        }
                        return Ok(());
                    }
                } else {
                    ctx.say_t(0, "No ecoin.$R;", "Lowen")?;
                }
                return Ok(());
            }
            return ctx.say_t(0, "You want rainbow-colored thread?$R;$PPrepare rainbow-colored fragments and a processing fee$R;of 10000 ecoin, then go.$R;", "Lowen");
        }
        ctx.say_t(0, "As you can see, I love books.$R;$RJust having my favorite books lined up on the bookshelf$R;is enough to make me grin.$R;$PWell now, what shall I read today?$R;", "Lowen")
    })
}

/// Shiki (11001785), ECO Town Abyss (map 21193000): quest 69 after the water dragon, otherwise small talk.
pub const SHIKI: EventDef = event_def(
    11001785,
    "Script.M21193000.S11001785",
    EventKind::Npc,
    shiki,
);

fn shiki(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(ECOchen::AfterWaterDragon))? {
            return ctx.handle_quest(69).await;
        }
        ctx.say_t(0, "Phew.... I got a bit tired from swimming, so$R;I'm taking a break.$R;$PHowever, the sea is$R;surprisingly thirst-inducing, isn't it.$R;$RMy body seems to be craving water.$R;", "Shiki")
    })
}

/// Sleepy Man (11001807), ECO Town Abyss (map 21193000): small talk.
pub const SLEEPY_MAN: EventDef = event_def(
    11001807,
    "Script.M21193000.S11001807",
    EventKind::Npc,
    sleepy_man,
);

talker!(
    sleepy_man,
    "....$R;$P......$R;$P........Hah!?$R;$RI ended up dozing off.$R;That was close!$R;$P....But I'm still sleepy....$R;$R....$R;",
    "Sleepy Man"
);

pub static EVENTS: &[EventDef] = &[
    EXCITED_WOMAN,
    FLOWER_VIEWER_1790,
    FLOWER_VIEWER_1791,
    FLOWER_VIEWER_1792,
    FLOWER_VIEWER_1793,
    GREAT_MASTER,
    HAGEN,
    HAPPY_LOOKING_WOMAN,
    LEWIS,
    MENU_CHOOSING_MAN,
    MYSTERIOUS_GIRL,
    OVER_RELAXED_WOMAN,
    POST_MEAL_MAN,
    PRE_MEAL_MAN,
    SPIRITUALLY_SENSITIVE_MAN,
    RELAXING_WOMAN,
    BAKED_SWEET_POTATO_GIRL,
    LOWEN,
    SHIKI,
    SLEEPY_MAN,
];
