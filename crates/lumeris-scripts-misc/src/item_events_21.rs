//! Item events, group 21: Dominion EXP medals and the Aquarian Age card pack.

use futures::future::BoxFuture;
use lumeris_db::actor::ActorPc;
use lumeris_map_core::combat::exp::{LevelType, apply_tamaire_exp, exp_for_level, max_level};
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::base_event;

// ---- Dominion medals ------------------------------------------------------------------------------------------------

/// Upper level bound and percent of the next level's EXP, first matching row wins.
type Rates = [(u8, u64); 4];

const CROSS: Rates = [(80, 50), (90, 30), (100, 20), (110, 10)];
const BLACK_DRAGON_CROSS: Rates = [(80, 100), (90, 75), (100, 50), (110, 25)];
const HONOR: Rates = [(20, 50), (30, 30), (40, 20), (u8::MAX, 10)];
const BLACK_DRAGON_HONOR: Rates = [(20, 100), (30, 75), (40, 50), (u8::MAX, 25)];

/// The PC's job level and the exp track job exp goes to (the tracks raw exp uses).
fn job_track(pc: &ActorPc) -> (u8, LevelType) {
    let ty = if pc.rebirth() {
        LevelType::JLevel3
    } else if pc.job == pc.job_basic() {
        LevelType::JLevel
    } else {
        LevelType::JLevel2
    };
    (pc.current_job_level(), ty)
}

/// Gives `rates`% of the EXP between the PC's current level and the next one, base EXP or (`job`) job EXP, as raw
/// EXP (no rate or boost); an overflow past the next level is kept.
async fn medal(ctx: &mut ScriptCtx, item: u32, job: bool, rates: &'static Rates) -> ScriptResult {
    let gain = ctx.with(|w, h| {
        let pc = w.pc(h.pc).ok()?;
        let (level, ty) = if job {
            job_track(pc)
        } else {
            (pc.level(), if pc.rebirth() { LevelType::CLevel2 } else { LevelType::CLevel })
        };
        let lv = u32::from(level);
        // a PC at the level cap would gain nothing, so the medal is kept
        if lv >= max_level(ty) {
            return None;
        }
        let &(_, pct) = rates.iter().find(|r| level <= r.0)?;
        let need = exp_for_level(lv + 1, ty).saturating_sub(exp_for_level(lv, ty));
        u32::try_from(need * pct / 100).ok().filter(|&g| g > 0)
    })?;
    let Some(gain) = gain else { return Ok(()) };
    // security: the take fails without the medal, so the EXP is never free
    ctx.take_item(item, 1)?;
    let (c, j) = if job { (0, gain) } else { (gain, 0) };
    // the chat line is the raw-exp one
    ctx.with(|w, h| apply_tamaire_exp(w, h.pc, c, j))?;
    ctx.play_sound(2040, false, 100, 50)
}

/// Dominion Cross Medal (90000501), item 20050159: base EXP +50/30/20/10% of the next level at base LV
/// <=80/<=90/<=100/<=110.
pub const DOMINION_CROSS_MEDAL: EventDef =
    base_event!(90000501, "Script.ItemSpecific.S90000501", Item, medal(20050159, false, &CROSS));
/// Dominion Black Dragon Cross Medal (90000502), item 20050160: base EXP +100/75/50/25% of the next level at base LV
/// <=80/<=90/<=100/<=110.
pub const DOMINION_BLACK_DRAGON_CROSS_MEDAL: EventDef =
    base_event!(90000502, "Script.ItemSpecific.S90000502", Item, medal(20050160, false, &BLACK_DRAGON_CROSS));
/// Dominion Medal of Honor (90000503), item 20050161: job EXP +50/30/20/10% of the next level at job LV
/// <=20/<=30/<=40/41+.
pub const DOMINION_MEDAL_OF_HONOR: EventDef =
    base_event!(90000503, "Script.ItemSpecific.S90000503", Item, medal(20050161, true, &HONOR));
/// Dominion Black Dragon Medal of Honor (90000504), item 20050162: job EXP +100/75/50/25% of the next level at job LV
/// <=20/<=30/<=40/41+.
pub const DOMINION_BLACK_DRAGON_MEDAL_OF_HONOR: EventDef =
    base_event!(90000504, "Script.ItemSpecific.S90000504", Item, medal(20050162, true, &BLACK_DRAGON_HONOR));

// ---- Card Pack (Aquarian Age) -------------------------------------------------------------------------------------

const CARD_PACK: u32 = 20050113;

/// The 18 Aquarian Age iris cards (third iris series).
const AQUARIAN_AGE_CARDS: [u32; 18] = [
    70030010, 70030020, 70030030, 70030040, 70030050, 70030060, 70031010, 70031020, 70031030, 70031040, 70031050,
    70031060, 70032010, 70032020, 70032030, 70032040, 70032050, 70032060,
];

/// Card Pack (Aquarian Age) (90000280), item 20050113: gives one of the 18 Aquarian Age iris cards.
pub const CARD_PACK_AQUARIAN_AGE: EventDef =
    event_def(90000280, "Script.ItemSpecific.S90000280", EventKind::Item, card_pack);

fn card_pack(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // Limit: the draw rates were never published, so every card is equally likely
        let i = ctx.random(0, AQUARIAN_AGE_CARDS.len() as i32 - 1)?;
        let card = AQUARIAN_AGE_CARDS[usize::try_from(i).unwrap_or(0).min(AQUARIAN_AGE_CARDS.len() - 1)];
        // security: pack and card change hands in one step, so a full bag keeps the pack
        if !ctx.exchange(&[(CARD_PACK, 1)], &[(card, 1)])? {
            return ctx.say_t(0, "Your inventory is full.", "");
        }
        ctx.play_sound(2040, false, 100, 50)
    })
}

pub static EVENTS: &[EventDef] = &[
    DOMINION_CROSS_MEDAL,
    DOMINION_BLACK_DRAGON_CROSS_MEDAL,
    DOMINION_MEDAL_OF_HONOR,
    DOMINION_BLACK_DRAGON_MEDAL_OF_HONOR,
    CARD_PACK_AQUARIAN_AGE,
];
