//! Item events, partial group 08: the Halloween Shinigami quiz (Titania Candy), the Old Steward Journal, Life
//! Protection: Large, the Professor's Radar, the DEM parts set box, the Thank You / Ruu boxes and the Thai Weapon BOX.
//!
//! Sources: see the item source notes.

use lumeris_db::global::PcGender;
use lumeris_map_core::combat::additions::{self, concrete::blood_leech};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult, USED_ITEM};
use lumeris_scripts::base_event;

use crate::item_partial_03::SHINIGAMI_QUIZ_DONE;

const BAG_FULL: &str = "Your bag is too full.";

/// A uniform index below `n` (n > 0).
fn roll(ctx: &mut ScriptCtx, n: usize) -> Result<usize, ScriptError> {
    let i = ctx.random(0, n as i32 - 1)?;
    Ok(usize::try_from(i).unwrap_or(0).min(n - 1))
}

/// Picks one `(id, count)` from an `(id, count, weight)` table; weights are positive.
fn pick_weighted(ctx: &mut ScriptCtx, pool: &[(u32, u16, i32)]) -> Result<(u32, u16), ScriptError> {
    let total: i32 = pool.iter().map(|e| e.2).sum();
    let mut r = ctx.random(0, total - 1)?;
    for &(id, n, w) in pool {
        if r < w {
            return Ok((id, n));
        }
        r -= w;
    }
    let last = pool[pool.len() - 1];
    Ok((last.0, last.1))
}

/// Trades one `box_item` for `give`; a full bag keeps the box.
fn open_box(ctx: &mut ScriptCtx, box_item: u32, give: (u32, u16)) -> ScriptResult {
    // security: box and content change hands in one step; no box or a full bag changes nothing
    if !ctx.exchange(&[(box_item, 1)], &[give])? {
        return ctx.say_t(0, BAG_FULL, "");
    }
    ctx.play_sound(2040, false, 100, 50)
}

/// Trades `box_item` for one item of `pool`, all equally likely.
async fn uniform_box(ctx: &mut ScriptCtx, box_item: u32, pool: &'static [u32]) -> ScriptResult {
    let item = pool[roll(ctx, pool.len())?];
    open_box(ctx, box_item, (item, 1))
}

// ---- Halloween: the Shinigami quiz ----------------------------------------------------------------------------------

const SHINIGAMI: &str = "Shinigami";
const QUESTIONS_PER_RUN: usize = 10;
/// Account flag: the Chic One-piece was already given on this account.
const ONEPIECE_KEY: &str = "HalloweenShinigamiOnepiece";
const CANDY_BASKET: u32 = 50070750;
const CANDY_BASKET_LEFT: u32 = 50071450;
const CHIC_ONEPIECE: u32 = 60103950;
// guess: the chance (%) that the Shinigami comes when the joined sweet is eaten (the source only says "random")
const APPEAR_PCT: i32 = 50;

/// Story chapter titles 0..=13, asked by chapter number (question text below). guess: the English renderings of the titles.
const CHAPTER_TITLES: [&str; 14] = [
    "Heartbeat of Acronia",
    "White Land and Infinite Corridor",
    "The One Who Runs in the Dawn",
    "Land of Harvest and Dark Castle",
    "Wind of the Rising Nation",
    "Island of Creation and Legend",
    "Door of Rebirth",
    "Village of Distant Water",
    "Land of War Songs",
    "Eternal Paradise",
    "False God and Machine Memories",
    "Time of Awakening",
    "Reviving Pulse and Guardian of the Sky",
    "The Opened Land",
];

const REGIONS: &[&str] = &["Northern", "Far East", "Morg", "Iron South"];
const SIDES: &[&str] = &["North", "East", "South", "West"];

/// (question, choices, 0-based right answer). The answers are from the player Q&A tables; the English wording of
/// every question is a guess, and so is each choice list marked "guess".
const QUESTIONS: &[(&str, &[&str], usize)] = &[
    ("Where do cherries come from?", REGIONS, 0),
    ("Where do raspberries come from?", REGIONS, 0),
    ("Where do apples come from?", REGIONS, 1),
    ("Where do grapes come from?", REGIONS, 1),
    ("Where do apricots come from?", REGIONS, 2),
    ("Where do figs come from?", REGIONS, 2),
    ("Where do oranges come from?", REGIONS, 3),
    ("Where do prunes come from?", REGIONS, 3),
    ("On which side of Downtown$Ris the drug store?", SIDES, 0),
    ("On which side of Downtown$Ris the fortune teller?", SIDES, 0),
    ("On which side of Downtown$Ris the tavern?", SIDES, 1),
    ("On which side of Downtown$Ris the weapon shop?", SIDES, 2),
    ("On which side of Downtown$Ris the tool shop?", SIDES, 3),
    (
        "Who is on the 5th floor$Rof the Guild Palace?",
        &["The minor tribes", "The Merchant Guild", "The Fighter Guild"], // guess: choices
        0,
    ),
    (
        "What is on the 2nd floor$Rof the Guild Palace?",
        &["The courtyard", "The Fighter Guild", "The crafting guilds"],
        1,
    ),
    (
        "Which race may not enter$Rthe 5th floor of the Guild Palace?",
        &["Emil", "Titania", "Dominion"],
        0,
    ),
    ("How many floors does$Rthe Guild Palace have?", &["4", "5", "3"], 1),
    (
        "What does Elina in Uptown do?",
        &["Turns into an Innsmouth", "Turns into a Tiny", "Runs away"],
        0,
    ),
    (
        "How much is a haircut$Rat the Uptown hair salon?",
        &["1000 gold", "3000 gold", "10000 gold"], // guess: choices
        1,
    ),
    ("How many ways are there$Rinto Uptown?", &["2", "3", "4"], 1), // guess: choices
    (
        "How do you feel$Rwhen you go to Tiny Island?",
        &["I want to shout", "Bound by money", "Sleepy"],
        2,
    ),
    ("How many Baby Tinies are there?", &["6", "8", "10"], 1), // guess: choices
    ("How many Wanwans are herded$Ron Tiny Island?", &["4", "5", "6"], 0),
    (
        "What is at the root of the rainbow?",
        &["A Tiny", "A treasure chest", "A pot of gold"], // guess: choices
        0,
    ),
    (
        "How does a four-leaf clover$Rmake you feel?",
        &["Happy", "Sorry", "Glad"],
        0,
    ),
    (
        "What do Mineral Water, Soda Water$Rand Tonic Water have in common?",
        &["HP recovery", "MP recovery", "SP recovery"],
        2,
    ),
    (
        "Which herb recovers MP?",
        &["Regna Herb", "Lettuce", "Greens"], // guess: choices
        0,
    ),
    ("Which of these recovers HP?", &["Lettuce", "Greens", "Matsutake-sama"], 0),
    (
        "What is a Flower Shower made from?",
        &["Flower and Scissors", "Flower and Paper", "Flower and Water"], // guess: choices
        0,
    ),
    ("What kind of item is a Zeriko?", &["Tool", "Furniture", "Food"], 2),
    (
        "What are the weight and volume$Rof a Zeriko Potion?",
        &["5.0 / 5.0", "50 / 30", "10 / 7"], // guess: choices
        0,
    ),
    (
        "When did the service start?",
        &["2005-12-09", "2006-04-01", "2005-10-31"], // guess: choices
        0,
    ),
    ("How many lines does /*line have?", &["5", "6", "7"], 0),
    (
        "Who owns the party recruiting board?",
        &["The Guild Council", "The Merchant Guild", "The Knight Orders"], // guess: choices
        0,
    ),
    (
        "Which sweet does the Mysterious Man$RNOT ask for?",
        &["Magic Candy", "Heartful Candy", "Chocolate"],
        1,
    ),
    (
        "What sound does a trash bin make$Rwhen you touch it?",
        &["Nyan♪", "Wan♪", "Pyon♪"], // guess: choices
        0,
    ),
    (
        "What do you need for a contract$Rwith the marionette Salamandra?",
        &["Salamandra's Necklace", "Salamandra's Ring", "Salamandra's Scale"], // guess: choices
        0,
    ),
    ("How many Nekomata sisters are there?", &["10", "11", "12"], 2), // guess: choices
    ("What did I demand first?", &["10 gold", "1000 gold", "100 gold"], 2),
    ("How many nations have$Ra knight order?", &["3", "4", "5"], 1),
    ("When is Halloween?", &["10/31", "11/1", "10/30"], 0), // guess: choices
];

/// Titania Candy (90000121), item 10009114 (the joined sweet): the Shinigami may come and ask 10 random questions
/// (repeats allowed, no time limit). All right: one prize of Candy Basket, Candy Basket (Left Hand) or Chic
/// One-piece (once per account). A character that got a prize does not get the quiz again. The sweet is food and is
/// already eaten when the event runs.
pub const S90000121: EventDef = base_event!(90000121, "Script.ItemSpecific.S90000121", Item, shinigami_quiz());

pub(crate) async fn shinigami_quiz(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.pc_mut(|pc| pc.c_int[SHINIGAMI_QUIZ_DONE])? != 0 {
        return Ok(());
    }
    if ctx.random(1, 100)? > APPEAR_PCT {
        // guess: the same laughter line as the half candies when he does not come
        return ctx.say_t(0, "...Heh heh heh...$RYou hear laughter from somewhere.", "");
    }
    // guess: all Shinigami dialogue
    ctx.say_t(
        0,
        "Heh heh heh......$R;So you joined the sweet.$R;Then answer my 10 questions.$R;\
         Get them all right$R;and I will give you something nice.$R;",
        SHINIGAMI,
    )?;
    for n in 1..=QUESTIONS_PER_RUN {
        if !ask_question(ctx, n).await? {
            // guess: a wrong answer ends the run; the next joined sweet starts over
            return ctx.say_t(0, "Wrong!$R;Heh heh......$R;Try again some other time.$R;", SHINIGAMI);
        }
    }
    quiz_prize(ctx).await
}

/// Asks question number `n` (1-based) drawn at random; true when answered right.
async fn ask_question(ctx: &mut ScriptCtx, n: usize) -> Result<bool, ScriptError> {
    let title = format!("Question {n}");
    // every fixed question, every chapter title and the "which question is this" question share one draw
    let r = roll(ctx, QUESTIONS.len() + CHAPTER_TITLES.len() + 1)?;
    let (text, options, right): (String, Vec<String>, usize) = if r < QUESTIONS.len() {
        let (q, opts, right) = QUESTIONS[r];
        (q.to_owned(), opts.iter().map(|s| (*s).to_owned()).collect(), right)
    } else if r < QUESTIONS.len() + CHAPTER_TITLES.len() {
        let chapter = r - QUESTIONS.len();
        // guess: two other titles as the wrong choices, the right one at a random place
        let mut opts: Vec<String> = Vec::new();
        while opts.len() < 2 {
            let o = roll(ctx, CHAPTER_TITLES.len())?;
            let t = CHAPTER_TITLES[o].to_owned();
            if o != chapter && !opts.contains(&t) {
                opts.push(t);
            }
        }
        let right = roll(ctx, 3)?;
        opts.insert(right, CHAPTER_TITLES[chapter].to_owned());
        (format!("What is the title of SAGA{chapter}?"), opts, right)
    } else {
        // guess: choices n-1, n and n+1 (n+2 on the first question)
        let first = if n == 1 { 1 } else { n - 1 };
        let opts = (first..first + 3).map(|v| v.to_string()).collect();
        ("Which question number is this?".to_owned(), opts, n - first)
    };
    ctx.say_t(0, &format!("{text}$R;"), SHINIGAMI)?;
    let refs: Vec<&str> = options.iter().map(String::as_str).collect();
    let answer = ctx.select(&title, "", &refs).await?;
    Ok(usize::from(answer) == right + 1)
}

/// The prize choice after 10 right answers; the quiz flag is set only once a prize is in the bag.
async fn quiz_prize(ctx: &mut ScriptCtx) -> ScriptResult {
    let (male, dress_given) = ctx.pc_mut(|pc| (pc.gender == PcGender::Male, pc.a_int[ONEPIECE_KEY] != 0))?;
    ctx.say_t(0, "Heh heh heh......$R;All correct.$R;Choose your prize.$R;", SHINIGAMI)?;
    let mut items = vec![CANDY_BASKET, CANDY_BASKET_LEFT];
    let mut names = vec!["Candy Basket", "Candy Basket (Left Hand)"];
    if !dress_given {
        items.push(CHIC_ONEPIECE);
        names.push("Chic One-piece");
    }
    let pick = usize::from(ctx.select("Choose a prize", "", &names).await?);
    let Some(&item) = pick.checked_sub(1).and_then(|i| items.get(i)) else {
        return Ok(());
    };
    // security: the prize is given before any flag is set, and a full bag gives nothing and sets nothing
    if !ctx.exchange(&[], &[(item, 1)])? {
        return ctx.say_t(0, BAG_FULL, "");
    }
    ctx.pc_mut(|pc| {
        pc.c_int[SHINIGAMI_QUIZ_DONE] = 1;
        if item == CHIC_ONEPIECE {
            pc.a_int[ONEPIECE_KEY] = 1;
        }
    })?;
    ctx.play_sound(2040, false, 100, 50)?;
    // guess: both lines; the source only says a male character gets a slightly different message
    if item == CHIC_ONEPIECE && male {
        return ctx.say_t(0, "That one?$R;......Heh, to each his own.$R;Take it.$R;", SHINIGAMI);
    }
    ctx.say_t(0, "Take it.$R;Heh heh heh......$R;", SHINIGAMI)
}

// ---- Old Steward Journal --------------------------------------------------------------------------------------------

const JOURNAL_TITLE: &str = "Old Steward's Journal";
/// The diary entries read aloud in the will event, in order.
const JOURNAL: [&str; 4] = [
    "Month of Rain, day △$R$RMaster Goldo left in search of$Rthe treasure sleeping deep in$Rthe dungeon of the northern country.$R\
     He said he would build an igloo$Rdeep in the dungeon and search from there.$R\
     The treasure he seeks is the Back Demon: Boost.$RI pray for Master Goldo's safety......",
    "Month of Heat, day ☆$R$RMaster Goldo has taken on the work of$Rbuilding a trail up the Iron Volcano$Rin the southern country.$R\
     He will first build shelters$Rin several places on the volcano.$R\
     If the trail is built,$RIron South will grow even more.",
    "Month of Heat, day ◎$R$RMaster Goldo introduced me to$Ra blonde woman.$RShe was very beautiful.$R\
     Could she be the future lady of the house?$RLady Platina needs a mother too.$R\
     I pray for Master Goldo's success......",
    "Month of Frost, day ▽$R$RAt the request of the eastern country,$RMaster Goldo went to study$Rthe newest farming methods.$R\
     Morg is a barren land and gets most$Rof its food from Far East.$R\
     For the sake of Morg, farming in$RFar East must be made stable.$RI pray for Master Goldo's success......",
];

/// Old Steward Journal (90000064), item 10043084: the steward's record from the Goldo will event.
/// guess: using it shows the diary entries read in the event; the item is kept (no source says what using it does).
pub const S90000064: EventDef = base_event!(90000064, "Script.ItemSpecific.S90000064", Item, read_journal());

async fn read_journal(ctx: &mut ScriptCtx) -> ScriptResult {
    for page in JOURNAL {
        ctx.say_t(0, page, JOURNAL_TITLE)?;
    }
    Ok(())
}

// ---- Life Protection: Large -----------------------------------------------------------------------------------------

const LIFE_PROTECTION_LARGE: u32 = 10060001;
// guess: 30 minutes, the same as Life Protection: Medium; the item names no duration
const LIFE_PROTECTION_MS: i32 = 30 * 60 * 1000;

/// Life Protection: Large (90000085), item 10060001: 50% of the damage dealt turns into HP.
pub const S90000085: EventDef = base_event!(90000085, "Script.ItemSpecific.S90000085", Item, life_protection());

async fn life_protection(ctx: &mut ScriptCtx) -> ScriptResult {
    // security: the item is taken before the effect, and the take fails without one
    ctx.take_item(LIFE_PROTECTION_LARGE, 1)?;
    ctx.with(|w, h| additions::apply(w, h.pc, blood_leech(None, LIFE_PROTECTION_MS, 0.5)))
}

// ---- Professor's Radar (Event) --------------------------------------------------------------------------------------

const NORTHERN_DUNGEON: u32 = 20014000;
/// The nameless butterfly (npc 11002434) the radar points to.
const BUTTERFLY_POS: (u8, u8) = (15, 126);

/// Professor's Radar (Event) (90000397), item 10087600: inside the Northern Dungeon it marks the butterfly on the
/// minimap; the item is kept (the butterfly takes it).
pub const S90000397: EventDef = base_event!(90000397, "Script.ItemSpecific.S90000397", Item, professor_radar());

async fn professor_radar(ctx: &mut ScriptCtx) -> ScriptResult {
    // guess: only the plain Northern Dungeon counts, not its D-/PD- copies
    if ctx.pc_mut(|pc| pc.map_id)? != NORTHERN_DUNGEON {
        // guess: refusal text
        return ctx.say_t(0, "The radar does not react here.$RIt only works inside the Northern Dungeon.", "");
    }
    ctx.navigate(BUTTERFLY_POS.0, BUTTERFLY_POS.1)?;
    // guess: message text
    ctx.say_t(0, "The radar is reacting!$RIt points somewhere in the dungeon.", "")
}

// ---- DEM parts set box ----------------------------------------------------------------------------------------------

const DEM_SET_BOX: u32 = 16009610;
// guess: every DEM parts set item of the data (16008000-16009501), each equally likely
const DEM_SETS: [u32; 18] = [
    16008000, 16008100, 16008200, 16008300, 16008400, 16008500, 16008600, 16008700, 16008701, 16008800, 16008900,
    16009000, 16009100, 16009200, 16009300, 16009400, 16009500, 16009501,
];

/// DEM Part set BOX (90000356), item 16009610: one random DEM parts set.
pub const S90000356: EventDef = base_event!(
    90000356,
    "Script.ItemSpecific.S90000356",
    Item,
    uniform_box(DEM_SET_BOX, &DEM_SETS)
);

// ---- Thank You BOX / Ruu's Fluttering Box ---------------------------------------------------------------------------

const THANK_YOU_BOX: u32 = 20050579;
const RUU_BOX: u32 = 20050652;
const DIM_STONE: u32 = 10014651;

/// (item, count, weight): the weights are the counts one player got from 173 boxes.
const THANK_YOU_POOL: [(u32, u16, i32); 22] = [
    (DIM_STONE, 10, 13),
    (10067320, 1, 13), // Blank Iris Card 10
    (10067303, 1, 17), // Blank Iris Card R
    (90000044, 1, 7),  // Crystal of Power
    (90000045, 1, 22), // Crystal of Magic
    (90000043, 1, 14), // Crystal of Life
    (90000046, 1, 15), // Crystal of Critical
    (10089100, 1, 2),  // King's Book page: fire
    (10089101, 1, 5),  // water
    (10089103, 1, 1),  // earth
    (10089102, 1, 5),  // wind
    (10089105, 1, 3),  // light
    (10089104, 1, 2),  // dark
    (10031151, 1, 10), // Fine Purple Dragon Mane
    (10056800, 1, 11), // Mission Ticket
    (10037600, 1, 4),  // Jewel Gold
    (10050852, 1, 8),  // Fire Drago Egg
    (10050851, 1, 6),  // Blue Drago Egg
    (10052000, 1, 3),  // Pegasus
    (10006650, 1, 4),  // Bowbow
    (10052100, 1, 4),  // Moomoo
    (10052400, 1, 4),  // Flying Squirrel
];

/// (item, count, weight): twice the counts one player got from 50 boxes. guess: weight 1 for the items only
/// reported elsewhere (Boosts, Kakkaran, Worm Dragon Egg, four book pages); the dimension stone count is rolled
/// separately.
const RUU_POOL: [(u32, u16, i32); 27] = [
    (10000609, 1, 6),  // Concentrated Magista Potion
    (90000044, 1, 12), // Crystal of Power
    (90000045, 1, 2),  // Crystal of Magic
    (90000043, 1, 2),  // Crystal of Life
    (90000046, 1, 14), // Crystal of Critical
    (10089103, 1, 2),  // King's Book page: earth
    (10089102, 1, 2),  // wind
    (10009111, 1, 16), // Heartful Candy
    (10067320, 1, 8),  // Blank Iris Card 10
    (10056800, 1, 4),  // Mission Ticket
    (DIM_STONE, 1, 8),
    (10135300, 1, 4), // Otherworld Gold Coin
    (10031151, 1, 2), // Fine Purple Dragon Mane
    (10052400, 1, 2), // Flying Squirrel
    (10006650, 1, 2), // Bowbow
    (10052100, 1, 2), // Moomoo
    (10052000, 1, 2), // Pegasus
    (10050851, 1, 6), // Blue Drago Egg
    (10050852, 1, 4), // Fire Drago Egg
    (10049500, 1, 1), // Back Demon: Boost
    (10049551, 1, 1), // Back Demon: Boost (Dark)
    (10142300, 1, 1), // Kakkaran
    (10050854, 1, 1), // Worm Dragon Egg
    (10089100, 1, 1), // King's Book page: fire
    (10089101, 1, 1), // water
    (10089104, 1, 1), // dark
    (10089105, 1, 1), // light
];

/// Thank You BOX and Ruu's Fluttering Box (90000793), items 20050579 and 20050652: one random item.
pub const S90000793: EventDef = base_event!(90000793, "Script.ItemSpecific.S90000793", Item, thanks_box());

async fn thanks_box(ctx: &mut ScriptCtx) -> ScriptResult {
    let used = ctx.pc_mut(|pc| pc.base.t_int[USED_ITEM] as u32)?;
    let pool: &[(u32, u16, i32)] = match used {
        THANK_YOU_BOX => &THANK_YOU_POOL,
        RUU_BOX => &RUU_POOL,
        _ => return Ok(()),
    };
    let (item, mut n) = pick_weighted(ctx, pool)?;
    if used == RUU_BOX && item == DIM_STONE {
        // guess: 1 to 10 stones, each count equally likely
        n = ctx.random(1, 10)? as u16;
    }
    open_box(ctx, used, (item, n))
}

// ---- Weapon BOX (Thai) ----------------------------------------------------------------------------------------------

const WEAPON_BOX: u32 = 29007104;
// guess: the Thai weapons of the same item range (King Naresuan and Thai Legion weapons, Crab Hand, Trident, Memory
// Book), each equally likely
const WEAPONS: [u32; 12] = [
    29001400, 29001500, 29001600, 29005500, 29005600, 29005700, 29005800, 29005900, 29006000, 29006100, 29006200,
    29006300,
];

/// Weapon BOX (90000154), item 29007104: one random rare weapon.
pub const S90000154: EventDef = base_event!(
    90000154,
    "Script.ItemSpecific.S90000154",
    Item,
    uniform_box(WEAPON_BOX, &WEAPONS)
);

pub static EVENTS: &[EventDef] = &[S90000121, S90000064, S90000085, S90000397, S90000356, S90000793, S90000154];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quiz_answers_are_in_range() {
        for (q, opts, right) in QUESTIONS {
            assert!(*right < opts.len(), "{q}");
            assert!(opts.iter().all(|o| !o.is_empty()), "{q}");
        }
    }
}
