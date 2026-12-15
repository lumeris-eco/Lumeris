//! Item events, partial group 01: the New Year lottery candy, Tutorial Book 4, the Valentine yarn ball, the peach
//! Hinata egg and the ten 「報われない世界」 reward boxes.
//!
//! Sources: see the item source notes.

use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult, USED_ITEM};
use lumeris_scripts::base_event;

/// Picks one id from an (id, weight) table; weights must be positive.
fn pick_weighted(ctx: &mut ScriptCtx, pool: &[(u32, i32)]) -> Result<u32, ScriptError> {
    let total: i32 = pool.iter().map(|e| e.1).sum();
    let mut roll = ctx.random(0, total - 1)?;
    for &(id, w) in pool {
        if roll < w {
            return Ok(id);
        }
        roll -= w;
    }
    Ok(pool[pool.len() - 1].0)
}

/// Picks one id from a list with equal chances.
fn pick_uniform(ctx: &mut ScriptCtx, pool: &[u32]) -> Result<u32, ScriptError> {
    Ok(pool[ctx.random(0, pool.len() as i32 - 1)? as usize])
}

// ---- Lottery Candy ----------------------------------------------------------------------------------------------

const LOTTERY_CANDY: u32 = 10009106;
const FORTUNE_TITLE: &str = "Fortune";

/// (candy given, weight out of 100, fortune text) per rank: 大吉, 中吉, 吉, 凶, 大凶. Candies and weights are from the
/// 10,000-try player sample. Only the 吉 text is known in full; the others are guesses in the same style, keeping the
/// known lines (凶 lost item and rare luck, 大凶 wish and rare luck).
const FORTUNES: [(u32, i32, &str); 5] = [
    // guess: whole 大吉 text
    (
        10037505, // Herb Menthol Candy
        5,
        "◇Fortune: Great Blessing$RYour luck is at its peak. Share it with those around you.$R\
         ◇Wishes: They come true.$R◇Love: Speak your heart without fear.$R\
         ◇Lost items: Found soon, close at hand.$R◇Work: Great success awaits.$R\
         ◇Study: Everything you learn stays with you.$R◇Training: Victory is yours.$R\
         ◇Rare luck: Something good drops today.",
    ),
    // guess: whole 中吉 text (the study line follows a player report that it told them to study English)
    (
        10037501, // Japanese Apricot Menthol Candy
        25,
        "◇Fortune: Middle Blessing$RSteady effort brings good results.$R\
         ◇Wishes: They come true if you are patient.$R◇Love: A good meeting is near.$R\
         ◇Lost items: Look somewhere high.$R◇Work: Things go smoothly.$R\
         ◇Study: Study English.$R◇Training: You will do well.$R\
         ◇Rare luck: Keep trying, it will come.",
    ),
    (
        10009101, // High Magic Candy
        35,
        "◇Fortune: Blessing$RLuck that was not with you will now turn better.$R\
         Be kind to others and good fortune will follow.$R\
         ◇Wishes: Come true early if you do not ask for much.$R\
         ◇Love: Someone stands in the way. Keep it secret.$R◇Lost items: Where you always put it.$R\
         ◇Work: Your effort will be recognised.$R◇Study: Your power grows. Find a good teacher.$R\
         ◇Training: You will not come last, but you will not win either.$R\
         ◇Rare luck: The real treasure is in your heart. Do not ask for too much.",
    ),
    // guess: 凶 text except the lost items and rare luck lines
    (
        10009100, // Magic Candy
        25,
        "◇Fortune: Bad Luck$RBe careful in all things.$R\
         ◇Wishes: Hard to come true.$R◇Love: Wait for a better time.$R\
         ◇Lost items: It seems to be between things. Clean your room.$R\
         ◇Work: Mistakes are likely.$R◇Study: Go back to the basics.$R\
         ◇Training: Do not push too hard.$R\
         ◇Rare luck: It is cheaper to save money and buy it.",
    ),
    // guess: 大凶 text except the wish and rare luck lines
    (
        10037500, // Menthol Candy
        10,
        "◇Fortune: Great Bad Luck$RToday, stay quiet and rest.$R\
         ◇Wishes: They do not come true.$R◇Love: Nothing goes well.$R\
         ◇Lost items: It will not be found.$R◇Work: Take great care.$R\
         ◇Study: Nothing sticks today.$R◇Training: Better to skip it.$R\
         ◇Rare luck: Absolutely none.",
    ),
];

/// Draws a fortune: the candy turns into the candy of the drawn rank, then the fortune is shown.
async fn lottery_candy(ctx: &mut ScriptCtx) -> ScriptResult {
    let pool: Vec<(u32, i32)> = FORTUNES.iter().map(|f| (f.0, f.1)).collect();
    let candy = pick_weighted(ctx, &pool)?;
    // security: candy and prize change hands in one step, so without the candy or with a full bag nothing happens
    if !ctx.exchange(&[(LOTTERY_CANDY, 1)], &[(candy, 1)])? {
        return Ok(());
    }
    let text = FORTUNES.iter().find(|f| f.0 == candy).map_or("", |f| f.2);
    ctx.say_t(0, text, FORTUNE_TITLE)
}

/// Lottery Candy (90000062), item 10009106: a New Year fortune. 大吉 5% gives Herb Menthol Candy, 中吉 25% Japanese
/// Apricot Menthol Candy, 吉 35% High Magic Candy, 凶 25% Magic Candy, 大凶 10% Menthol Candy (player-measured).
/// guess: one fixed text per rank, shown in a plain dialog window after the exchange.
pub const S90000062: EventDef = base_event!(90000062, "Script.ItemSpecific.S90000062", Item, lottery_candy());

// ---- Tutorial Book 4 --------------------------------------------------------------------------------------------

const PLAY_GUIDE_TITLE: &str = "Game Progress Guide";

/// guess: the whole card text; the card itself is known to be read by double-click and kept.
async fn play_guide(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(
        0,
        "Welcome to the world of ECO!$RTalk to the people of the towns$Rto find quests and new friends.",
        PLAY_GUIDE_TITLE,
    )?;
    ctx.say_t(
        0,
        "When you grow stronger,$Rvisit the guild of your job$Rand try the job change.",
        PLAY_GUIDE_TITLE,
    )?;
    ctx.say_t(0, "You may throw this card away$Ronce you have read it.", PLAY_GUIDE_TITLE)
}

/// Tutorial Book 4 (90000068), item 10020108 (Game Progress Guide card): shows beginner advice; not used up.
pub const S90000068: EventDef = base_event!(90000068, "Script.ItemSpecific.S90000068", Item, play_guide());

// ---- Mysterious Yarn Ball (Event) -------------------------------------------------------------------------------

const EVENT_YARN_BALL: u32 = 10063250;
const YARN_BALL: u32 = 10063251;

async fn event_yarn_ball(ctx: &mut ScriptCtx) -> ScriptResult {
    // guess: one event yarn ball turns into one Yarn Ball
    // security: both change hands in one step, so without the event ball nothing is given
    ctx.exchange(&[(EVENT_YARN_BALL, 1)], &[(YARN_BALL, 1)])?;
    Ok(())
}

/// Mysterious Yarn Ball (Event) (90000145), item 10063250: outside the Valentine event it turns into a Yarn Ball.
/// Limit: there is no Valentine event period, so it always behaves as out of season; the in-season sweater
/// knitting flow needs its dialogue, rates and the Tita/Cupid quest flags first.
pub const S90000145: EventDef = base_event!(90000145, "Script.ItemSpecific.S90000145", Item, event_yarn_ball());

// ---- Hinata Egg (Peach) -----------------------------------------------------------------------------------------

const PEACH_EGG: u32 = 10139100;
/// guess: equal chances, one item per egg; the list itself is from the event pages.
const PEACH_EGG_POOL: [u32; 7] = [
    10138900, // Mysterious Feather (Pink)
    10138700, // Mysterious Folding Screen
    10138600, // Mysterious Peach Blossom
    10009200, // Chocolate
    10003400, // Cherry
    10004000, // Potato
    10034400, // Carrot Stick
];

async fn open_peach_egg(ctx: &mut ScriptCtx) -> ScriptResult {
    let item = pick_uniform(ctx, &PEACH_EGG_POOL)?;
    // security: egg and prize change hands in one step, so without the egg nothing is given and a full bag keeps it
    ctx.exchange(&[(PEACH_EGG, 1)], &[(item, 1)])?;
    Ok(())
}

/// Hinata Egg (Peach) (90000684), item 10139100: gives one random material or food from the event list; used up.
pub const S90000684: EventDef = base_event!(90000684, "Script.ItemSpecific.S90000684", Item, open_peach_egg());

// ---- 「報われない世界」 reward boxes -----------------------------------------------------------------------------

/// (box, colours it can give).
/// guess: every box gives the +0 piece of its series (the drop list says so only for another capture's boxes).
/// guess: one random colour with equal chances; the Light Wing box gives only the six base colours (the others are
/// fusion results) and the Pure Headdress box only the three colours without fixed hair.
const REWARD_BOXES: [(u32, &[u32]); 10] = [
    (20051466, &[61022900, 61022903, 61022905, 61022906, 61022907, 61022908]), // Light Wing
    (20051467, &[60168900, 60168901, 60168902]),                               // Pure Dress
    (20051468, &[50254100, 50254101, 50254102]),                               // Pure Headdress
    (20051469, &[50142400, 50142401, 50142402]),                               // Pure Sandals
    (20051470, &[60168400, 60168401, 60168402]),                               // Cunning Folk Coat
    (20051471, &[50253300, 50253301, 50253302]),                               // Cunning Folk Skirt
    (20051472, &[50142100, 50142101, 50142102]),                               // Cunning Folk Cap
    (20051473, &[50011660, 50011661, 50011662]),                               // Cunning Folk Socks
    (20051474, &[50253400, 50253401, 50253402]),                               // Cunning Folk Boots
    (20051475, &[60075300, 60075301, 60075302]),                               // Cunning Folk Rod
];

async fn open_reward_box(ctx: &mut ScriptCtx) -> ScriptResult {
    let used = ctx.pc_mut(|pc| pc.base.t_int[USED_ITEM] as u32)?;
    let Some(&(bx, pool)) = REWARD_BOXES.iter().find(|b| b.0 == used) else {
        return Ok(());
    };
    let item = pick_uniform(ctx, pool)?;
    // security: box and content change hands in one step, so without the box or with a full bag nothing happens
    ctx.exchange(&[(bx, 1)], &[(item, 1)])?;
    Ok(())
}

/// Reward boxes of 「報われない世界」 (90000878), items 20051466-20051475: each gives one +0 piece of its series.
pub const S90000878: EventDef = base_event!(90000878, "Script.ItemSpecific.S90000878", Item, open_reward_box());

pub static EVENTS: &[EventDef] = &[S90000062, S90000068, S90000145, S90000684, S90000878];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fortune_weights_sum_to_100() {
        assert_eq!(FORTUNES.iter().map(|f| f.1).sum::<i32>(), 100);
    }

    #[test]
    fn every_box_has_contents() {
        assert!(REWARD_BOXES.iter().all(|b| !b.1.is_empty()));
    }
}
