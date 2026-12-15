//! Reward vouchers and Time Space Key packs, the EX Lottery Exchanger, Cait Sith's upper rebirth, the level 30 free
//! boost items, the Magic Butterflies that register Warp Key E points, and Mother's DEM Dragon dungeon.

use futures::future::BoxFuture;
use lumeris_db::actor::ActorPc;
use lumeris_db::global::{PcJob, PcRace};
use lumeris_db::ids::ActorKey;
use lumeris_db::quest::QUEST_STATUS_OPEN;
use lumeris_map_core::combat::MobCallbackKind;
use lumeris_map_core::combat::geom::get_xy_diff;
use lumeris_map_core::partner::now;
use lumeris_map_core::pc::info::send_announce;
use lumeris_map_core::quest::quest::{event_mob_killed, quest_mob_killed};
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::timers::TimerKey;
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult, USED_ITEM};
use lumeris_map_core::timed::boost::{EP, stat_window};
use lumeris_map_core::timed::{CapacityBoost, ExpBoost};
use lumeris_map_core::world::spatial::get_actors_area;
use lumeris_scripts::base_event;
use lumeris_scripts::bases::{instance_of, owns_instance};
use lumeris_scripts::flags::Arms_110;

// ---- Reward vouchers --------------------------------------------------------------------------------------------

const VOUCHER_NAME: &str = "Reward Voucher";
/// Time Space Key E, given ten at a time by the ECO Heart and the pack.
pub const TIME_SPACE_KEY: u32 = 16000300;

/// One draw of treasure `group` for one `ticket`.
async fn voucher(ctx: &mut ScriptCtx, group: &'static str, ticket: u32) -> ScriptResult {
    // security: the ticket is taken before the draw, and the take fails without one, so an event started without the
    // ticket gives nothing
    ctx.take_item(ticket, 1)?;
    ctx.give_random_treasure(group)?;
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.say_t(0, "A random gift appeared!", VOUCHER_NAME)
}

/// Ten Time Space Key E for one `item`.
async fn key_pack(ctx: &mut ScriptCtx, item: u32) -> ScriptResult {
    ctx.take_item(item, 1)?;
    ctx.give_item(TIME_SPACE_KEY, 10, 0, 0)?;
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.say_t(0, "Received 10 Time Space Key E!", "ECO Heart")
}

/// Reward Voucher 1 (85000001), item 22000104: one draw of treasure "Reward Voucher 1".
pub const REWARD_VOUCHER_1: EventDef =
    base_event!(85000001, "Script.RKUJI", Item, voucher("Reward Voucher 1", 22000104));
/// Reward Voucher 2 (85000002), item 22000105: one draw of treasure "Reward Voucher 2".
pub const REWARD_VOUCHER_2: EventDef =
    base_event!(85000002, "Script.RKUJI", Item, voucher("Reward Voucher 2", 22000105));
/// Reward Voucher 3 (85000003), item 22000106: one draw of treasure "Reward Voucher 3".
pub const REWARD_VOUCHER_3: EventDef =
    base_event!(85000003, "Script.RKUJI", Item, voucher("Reward Voucher 3", 22000106));
/// Reward Voucher 4 (85000004), item 22000107: one draw of treasure "Reward Voucher 4".
pub const REWARD_VOUCHER_4: EventDef =
    base_event!(85000004, "Script.RKUJI", Item, voucher("Reward Voucher 4", 22000107));
/// Reward Voucher 5 (85000005), item 22000108: one draw of treasure "Reward Voucher 5".
pub const REWARD_VOUCHER_5: EventDef =
    base_event!(85000005, "Script.RKUJI", Item, voucher("Reward Voucher 5", 22000108));
/// Reward Voucher 6 (85000006), item 22000109: one draw of treasure "Reward Voucher 6".
pub const REWARD_VOUCHER_6: EventDef =
    base_event!(85000006, "Script.RKUJI", Item, voucher("Reward Voucher 6", 22000109));
/// Reward Voucher 7 (85000007), item 22000110: one draw of treasure "Reward Voucher 7".
pub const REWARD_VOUCHER_7: EventDef =
    base_event!(85000007, "Script.RKUJI", Item, voucher("Reward Voucher 7", 22000110));
/// Reward Voucher 8 (85000008), item 22000111: one draw of treasure "Reward Voucher 8".
pub const REWARD_VOUCHER_8: EventDef =
    base_event!(85000008, "Script.RKUJI", Item, voucher("Reward Voucher 8", 22000111));
/// Reward Voucher 9 (85000009), item 22000112: one draw of treasure "Reward Voucher 9".
pub const REWARD_VOUCHER_9: EventDef =
    base_event!(85000009, "Script.RKUJI", Item, voucher("Reward Voucher 9", 22000112));
/// Reward Voucher 10 (85000010), item 22000113: one draw of treasure "Reward Voucher 10".
pub const REWARD_VOUCHER_10: EventDef =
    base_event!(85000010, "Script.RKUJI", Item, voucher("Reward Voucher 10", 22000113));
/// Hero Special Edition (85000045), item 22000180: one draw of treasure "Hero Special Edition".
pub const HERO_SPECIAL_EDITION: EventDef =
    base_event!(85000045, "Script.RKUJI", Item, voucher("Hero Special Edition", 22000180));
/// Reward Voucher 11 (85000011), item 22000114: one draw of treasure "Reward Voucher 11".
pub const REWARD_VOUCHER_11: EventDef =
    base_event!(85000011, "Script.RKUJI", Item, voucher("Reward Voucher 11", 22000114));
/// Reward Voucher 12 (85000012), item 22000115: one draw of treasure "Reward Voucher 12".
pub const REWARD_VOUCHER_12: EventDef =
    base_event!(85000012, "Script.RKUJI", Item, voucher("Reward Voucher 12", 22000115));
/// Dark Special Edition (85000046), item 22000181: one draw of treasure "Dark Special Edition".
pub const DARK_SPECIAL_EDITION: EventDef =
    base_event!(85000046, "Script.RKUJI", Item, voucher("Dark Special Edition", 22000181));
/// Reward Voucher 13 (85000013), item 22000116: one draw of treasure "Reward Voucher 13".
pub const REWARD_VOUCHER_13: EventDef =
    base_event!(85000013, "Script.RKUJI", Item, voucher("Reward Voucher 13", 22000116));
/// Yellow Special Edition (85000047), item 22000182: one draw of treasure "Yellow Special Edition".
pub const YELLOW_SPECIAL_EDITION: EventDef =
    base_event!(85000047, "Script.RKUJI", Item, voucher("Yellow Special Edition", 22000182));
/// Reward Voucher 14 (85000014), item 22000117: one draw of treasure "Reward Voucher 14".
pub const REWARD_VOUCHER_14: EventDef =
    base_event!(85000014, "Script.RKUJI", Item, voucher("Reward Voucher 14", 22000117));
/// Reward Voucher 15 (85000015), item 22000118: one draw of treasure "Reward Voucher 15".
pub const REWARD_VOUCHER_15: EventDef =
    base_event!(85000015, "Script.RKUJI", Item, voucher("Reward Voucher 15", 22000118));
/// Reward Voucher 16 (85000016), item 22000119: one draw of treasure "Reward Voucher 16".
pub const REWARD_VOUCHER_16: EventDef =
    base_event!(85000016, "Script.RKUJI", Item, voucher("Reward Voucher 16", 22000119));
/// Reward Voucher DX (85000048), item 22000183: one draw of treasure "Reward Voucher DX".
pub const REWARD_VOUCHER_DX: EventDef =
    base_event!(85000048, "Script.RKUJI", Item, voucher("Reward Voucher DX", 22000183));
/// Reward Voucher 17 (85000017), item 22000122: one draw of treasure "Reward Voucher 17".
pub const REWARD_VOUCHER_17: EventDef =
    base_event!(85000017, "Script.RKUJI", Item, voucher("Reward Voucher 17", 22000122));
/// New Year Lucky Pick (85000049), item 22000184: one draw of treasure "New Year Lucky Pick".
pub const NEW_YEAR_LUCKY_PICK: EventDef =
    base_event!(85000049, "Script.RKUJI", Item, voucher("New Year Lucky Pick", 22000184));
/// Reward Voucher 18 (85000018), item 22000125: one draw of treasure "Reward Voucher 18".
pub const REWARD_VOUCHER_18: EventDef =
    base_event!(85000018, "Script.RKUJI", Item, voucher("Reward Voucher 18", 22000125));
/// Reward Voucher DX Vol.2 (85000050), item 22000185: one draw of treasure "Reward Voucher DX Vol.2".
pub const REWARD_VOUCHER_DX_2: EventDef =
    base_event!(85000050, "Script.RKUJI", Item, voucher("Reward Voucher DX Vol.2", 22000185));
/// Reward Voucher 19 (85000019), item 22000123: one draw of treasure "Reward Voucher 19".
pub const REWARD_VOUCHER_19: EventDef =
    base_event!(85000019, "Script.RKUJI", Item, voucher("Reward Voucher 19", 22000123));
/// Halloween costume voucher (85000051), item 22010100: one draw of treasure "Maid's Little Demon Halloween Costume".
pub const HALLOWEEN_COSTUME: EventDef =
    base_event!(85000051, "Script.RKUJI", Item, voucher("Maid's Little Demon Halloween Costume", 22010100));
/// Full costume set voucher (85100050), item 22110100: one draw of treasure "Full Necromancer Costume Set".
pub const NECROMANCER_COSTUME_SET: EventDef =
    base_event!(85100050, "Script.RKUJI", Item, voucher("Full Necromancer Costume Set", 22110100));
/// ECO Heart (85002045), item 22000103: trades the heart for ten Time Space Key E.
pub const ECO_HEART: EventDef = base_event!(85002045, "Script.RKUJI", Item, key_pack(22000103));
/// Shared pack event (90000210): a recommended set opens into its contents (item_engine_26.rs); the Time Space Key E
/// pack 16000301 gives ten keys; any other pack does nothing.
pub const TIME_SPACE_KEY_PACK: EventDef = base_event!(90000210, "Script.RKUJI", Item, shared_pack());

async fn shared_pack(ctx: &mut ScriptCtx) -> ScriptResult {
    let used = ctx.pc_mut(|pc| pc.base.t_int[USED_ITEM] as u32)?;
    if crate::item_engine_26::open_recommend_set(ctx, used).await? {
        return Ok(());
    }
    // another pack on this event (no known contents) must not use up a Warp Key pack it happens to share a bag with
    if used != 16000301 {
        return Ok(());
    }
    key_pack(ctx, 16000301).await
}

// ---- EX Lottery Exchanger (12004117) ----------------------------------------------------------------------------

const LOTTERY_NAME: &str = "EX Lottery Exchanger";
pub const LOTTERY_TICKET: u32 = 10048050;
pub const LOTTERY_GROUP: &str = "kujiex2026";

/// EX Lottery Exchanger (12004117): trades one EX Lottery Ticket for a draw of the event prize treasure.
pub const LOTTERY_EXCHANGER: EventDef = event_def(12004117, "Script.S12004117", EventKind::Npc, lottery_exchanger);

fn lottery_exchanger(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(12004117, 131, "Welcome to the EX Lottery Exchanger!$R;$RInsert 1 EX Lottery Ticket$R;and I'll exchange it for a$R;random event prize.$R;", LOTTERY_NAME)?;
        match ctx.select("What would you like to do?", "", &["Draw a prize (1 ticket)", "How does this work?", "Cancel"]).await? {
            1 => draw_prize(ctx).await,
            2 => ctx.say_npc_t(12004117, 131, "Buy EX Lottery Tickets$R;from the ECO Shop, then$R;bring them here.$R;$PEach ticket gives you one$R;random prize draw.$R;", LOTTERY_NAME),
            3 => ctx.say_npc_t(12004117, 131, "Come back any time!$R;", LOTTERY_NAME),
            _ => Ok(()),
        }
    })
}

async fn draw_prize(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.count_item(LOTTERY_TICKET)? < 1 {
        return ctx.say_npc_t(12004117, 131, "You don't have any$R;EX Lottery Tickets...$R;$RPlease buy one from the$R;ECO Shop first.$R;", LOTTERY_NAME);
    }
    if ctx.select("Use 1 ticket and draw?", "", &["Yes, draw!", "No"]).await? != 1 {
        return ctx.say_npc_t(12004117, 131, "No problem, take your time.$R;", LOTTERY_NAME);
    }
    // security: the ticket is taken after the menu and the take fails without one, so a ticket dropped or traded
    // while the menu is open gives no prize
    ctx.take_item(LOTTERY_TICKET, 1)?;
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.give_random_treasure(LOTTERY_GROUP)?;
    ctx.say_npc_t(12004117, 131, "Congratulations!$R;Here is your prize.$R;$RThanks for playing!$R;", LOTTERY_NAME)
}

// ---- Uptown Training Grounds: Cait Sith (20010090) --------------------------------------------------------------

const CAIT: &str = "Cait Sith";

/// The third job of an eligible PC: a level 100 PC whose expert or technical job level is 50, in one of the job
/// families below. `job_2x` is the expert job of the PC's family, so a technical job never matches by itself.
fn upper_rebirth_job(pc: &ActorPc) -> Option<PcJob> {
    if !((pc.job_level2t() == 50 || pc.job_level2x() == 50) && pc.level() >= 100) {
        return None;
    }
    match pc.job_2x() {
        PcJob::BLADEMASTER | PcJob::BOUNTYHUNTER => Some(PcJob::GLADIATOR),
        PcJob::FENCER | PcJob::DARKSTALKER => Some(PcJob::GUARDIAN),
        PcJob::ASSASSIN | PcJob::COMMAND => Some(PcJob::ERASER),
        PcJob::DRUID | PcJob::BARD => Some(PcJob::CARDINAL),
        PcJob::SORCERER | PcJob::SAGE => Some(PcJob::FORCEMASTER),
        _ => None,
    }
}

/// Cait Sith (20010090), Uptown Training Grounds (map 10023001): the upper rebirth to the third job.
pub const CAIT_SITH: EventDef = event_def(20010090, "Script.M10023001.S20010090", EventKind::Npc, cait_sith);

fn cait_sith(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (name, job) = ctx.pc_mut(|pc| (pc.name.clone(), upper_rebirth_job(pc)))?;
        let hello = format!("Hey? So it's {name}?$R;Long time no see, although the one I knew is not the you of this world$R;");
        let Some(job) = job else {
            return ctx.say_npc_t(20010090, 131, &format!("{hello}How have you been lately?"), CAIT);
        };
        ctx.say_npc_t(20010090, 131, &hello, CAIT)?;
        ctx.say_npc_t(20010090, 131, "...You seem so much weaker than the you I knew..$R;Are you okay with that?$R;I can make you about as strong as that one, you know?$R;", CAIT)?;
        match ctx.select("Trust this cat?", "", &["Perform upper rebirth", "Forget it", "Test"]).await? {
            1 => {
                ctx.say_npc_t(20010090, 131, "...Once you become strong, you can never go back to the weak phase$R;You won't regret it, will you?$R;", CAIT)?;
                if ctx.select("What to do?", "", &["Of course no regrets", "Forget it"]).await? != 1 {
                    return Ok(());
                }
                // security: the job, job level and level are checked again after the menus, before the job change
                if ctx.pc_mut(|pc| upper_rebirth_job(pc))? != Some(job) {
                    return Ok(());
                }
                ctx.change_player_job(job).await?;
                ctx.pc_mut(|pc| {
                    pc.set_level(1);
                    pc.set_job_level3(1);
                })?;
                ctx.set_cexp(0)?;
                ctx.set_jexp(0)?;
                ctx.reset_status_point()?;
                ctx.set_stats_point(2)?;
                ctx.show_effect(4161)?;
                ctx.wait(4000)?;
                ctx.say_npc_t(0, 0, "Forget about any books or certificates$R;The me of this world doesn't have enough factors yet$R;And I'm just here for travel$R;", CAIT)?;
                ctx.say_npc_t(0, 0, "So many aspects can't fully perform as expected$R;Forgive me$R;", " Cait Sith")?;
                ctx.wait(4000)?;
                ctx.say_npc_t(0, 0, "Power transfer pass$R;", "Mystery Voice")
            }
            2 => ctx.say_npc_t(0, 0, "Then, I'll continue to rest here$R;", " "),
            _ => Ok(()),
        }
    })
}

// ---- Level 30 free boost items ----------------------------------------------------------------------------------

const LV30_ONLY: &str = "This item can only be used by$Rcharacters level 30 and below.";
const NO_DEM: &str = "DEM characters cannot use this item.";
const STAT_BUSY: &str = "A stat-boosting effect is already active.$RYou can't use another until it ends.";

/// A level 30 item works for a PC of level 30 or below that has not been reborn.
fn lv30(pc: &ActorPc) -> bool {
    pc.level() <= 30 && !pc.rebirth()
}

/// Says the level refusal and returns false when the PC may not use a level 30 item.
fn lv30_ok(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    if ctx.pc_mut(|pc| lv30(pc))? {
        return Ok(true);
    }
    ctx.say_t(0, LV30_ONLY, "")?;
    Ok(false)
}

/// The shared tail of a boost use: effect, sound and the message.
fn boosted(ctx: &mut ScriptCtx, msg: &str) -> ScriptResult {
    ctx.show_effect(4131)?;
    ctx.play_sound(2162, false, 100, 50)?;
    ctx.say_t(0, msg, "")
}

/// Level 30 EXP Boost 50 (90000402), item 16000105: base EXP +50% for 60 minutes.
pub const LV30_EXP_BOOST: EventDef = event_def(90000402, "Script.LV30FreeItems", EventKind::Item, lv30_exp_boost);

fn lv30_exp_boost(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !lv30_ok(ctx)? {
            return Ok(());
        }
        if ctx.pc_mut(|pc| ExpBoost::base_active(pc, now()))? {
            return ctx.say_t(0, "An [EXP Boost] effect is already active.$RYou can't use another until it ends.", "");
        }
        ctx.take_item(16000105, 1)?;
        ctx.give_exp_boost(16000105, 50, 60)?;
        boosted(ctx, "EXP gain increased by 50% for 60 minutes!")
    })
}

/// Level 30 Job EXP Boost 50 (90000636), item 16001008: job EXP +50% for 60 minutes.
pub const LV30_JOB_EXP_BOOST: EventDef =
    event_def(90000636, "Script.LV30FreeItems", EventKind::Item, lv30_job_exp_boost);

fn lv30_job_exp_boost(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !lv30_ok(ctx)? {
            return Ok(());
        }
        if ctx.pc_mut(|pc| ExpBoost::job_active(pc, now()))? {
            return ctx.say_t(0, "A [Job EXP Boost] effect is already active.$RYou can't use another until it ends.", "");
        }
        ctx.take_item(16001008, 1)?;
        ctx.give_job_exp_boost(16001008, 50, 60)?;
        boosted(ctx, "Job EXP gain increased by 50% for 60 minutes!")
    })
}

/// Level 30 Status Reset Drink (90000638), item 16000401: returns every stat point.
pub const LV30_STATUS_RESET: EventDef =
    event_def(90000638, "Script.LV30FreeItems", EventKind::Item, lv30_status_reset);

fn lv30_status_reset(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !lv30_ok(ctx)? {
            return Ok(());
        }
        if ctx.pc_mut(|pc| pc.race == PcRace::Dem)? {
            return ctx.say_t(0, NO_DEM, "");
        }
        ctx.say_t(0, "Reset all status points?", "Status Reset")?;
        if ctx.select("Reset status?", "", &["Reset", "Cancel"]).await? != 1 {
            return Ok(());
        }
        // security: the level is checked again after the menu, and the drink is taken before the reset (the take
        // fails without one), so a drink dropped while the menu is open resets nothing
        if !ctx.pc_mut(|pc| lv30(pc))? {
            return Ok(());
        }
        ctx.take_item(16000401, 1)?;
        ctx.reset_status_point()?;
        ctx.play_sound(3087, false, 100, 50)?;
        ctx.show_effect(4131)?;
        ctx.wait(2000)?;
        ctx.say_t(0, "Status points have been reset!", "Status Reset")
    })
}

/// Level 30 Skill Reset Drink (90000639), item 16000501: returns the skills of the basic and expert trees.
pub const LV30_SKILL_RESET: EventDef = event_def(90000639, "Script.LV30FreeItems", EventKind::Item, lv30_skill_reset);

fn lv30_skill_reset(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !lv30_ok(ctx)? {
            return Ok(());
        }
        if ctx.pc_mut(|pc| pc.race == PcRace::Dem)? {
            return ctx.say_t(0, NO_DEM, "");
        }
        if ctx.pc_mut(|pc| pc.skills.is_empty() && pc.skills2.is_empty())? {
            return ctx.say_t(0, "You don't have any skills to reset.", "");
        }
        ctx.say_t(0, "Reset all skills?", "Skill Reset")?;
        if ctx.select("Reset skills?", "", &["Reset", "Cancel"]).await? != 1 {
            return Ok(());
        }
        // security: the level is checked again after the menu, and the drink is taken before the reset (the take
        // fails without one), so a drink dropped while the menu is open resets nothing
        if !ctx.pc_mut(|pc| lv30(pc))? {
            return Ok(());
        }
        ctx.take_item(16000501, 1)?;
        ctx.reset_skill(1)?;
        ctx.reset_skill(2)?;
        ctx.play_sound(3087, false, 100, 50)?;
        ctx.show_effect(4131)?;
        ctx.wait(2000)?;
        ctx.say_t(0, "Skills have been reset!", "Skill Reset")
    })
}

/// Level 30 HP Up (90000640), item 16000601: max HP +150 for 60 minutes (the stat boost of the item row).
pub const LV30_MAX_HP: EventDef = event_def(90000640, "Script.LV30FreeItems", EventKind::Item, lv30_max_hp);

fn lv30_max_hp(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !lv30_ok(ctx)? {
            return Ok(());
        }
        // each stat boost item runs in its own window (`stat_window`), so only the same kind is refused
        if ctx.pc_mut(|pc| stat_window(16000601).is_active(pc, now()))? {
            return ctx.say_t(0, STAT_BUSY, "");
        }
        ctx.take_item(16000601, 1)?;
        ctx.give_max_hp_boost(16000601, 60)?;
        boosted(ctx, "Max HP increased by 150 for 60 minutes!")
    })
}

/// Level 30 MP Up (90000641), item 16000701: max MP +100 for 60 minutes (the stat boost of the item row).
pub const LV30_MAX_MP: EventDef = event_def(90000641, "Script.LV30FreeItems", EventKind::Item, lv30_max_mp);

fn lv30_max_mp(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !lv30_ok(ctx)? {
            return Ok(());
        }
        // each stat boost item runs in its own window (`stat_window`), so only the same kind is refused
        if ctx.pc_mut(|pc| stat_window(16000701).is_active(pc, now()))? {
            return ctx.say_t(0, STAT_BUSY, "");
        }
        ctx.take_item(16000701, 1)?;
        ctx.give_max_mp_boost(16000701, 60)?;
        boosted(ctx, "Max MP increased by 100 for 60 minutes!")
    })
}

/// Level 30 SP Up (90000642), item 16000801: max SP +100 for 60 minutes (the stat boost of the item row).
pub const LV30_MAX_SP: EventDef = event_def(90000642, "Script.LV30FreeItems", EventKind::Item, lv30_max_sp);

fn lv30_max_sp(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !lv30_ok(ctx)? {
            return Ok(());
        }
        // each stat boost item runs in its own window (`stat_window`), so only the same kind is refused
        if ctx.pc_mut(|pc| stat_window(16000801).is_active(pc, now()))? {
            return ctx.say_t(0, STAT_BUSY, "");
        }
        ctx.take_item(16000801, 1)?;
        ctx.give_max_sp_boost(16000801, 60)?;
        boosted(ctx, "Max SP increased by 100 for 60 minutes!")
    })
}

/// Level 30 Tiny's Storage Secret (90000643), item 16001107: payload and capacity +50% for 180 minutes.
pub const LV30_CAPACITY: EventDef = event_def(90000643, "Script.LV30FreeItems", EventKind::Item, lv30_capacity);

fn lv30_capacity(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !lv30_ok(ctx)? {
            return Ok(());
        }
        if ctx.pc_mut(|pc| CapacityBoost::is_active(pc, now()))? {
            return ctx.say_t(0, "A capacity boost is already active.$RYou can't use another until it ends.", "");
        }
        ctx.take_item(16001107, 1)?;
        ctx.give_capacity_boost(16001107, 50, 180)?;
        boosted(ctx, "Payload and Capacity increased by 50%$Rfor 180 minutes!")
    })
}

/// A level 30 stat book: its own stat window (`stat_window`), started once per stat named on the item (the deltas come from the item
/// row, so the second start only restarts the same window and panel).
async fn lv30_stat_book(ctx: &mut ScriptCtx, item: u32, msg: &'static str) -> ScriptResult {
    if !lv30_ok(ctx)? {
        return Ok(());
    }
    if ctx.pc_mut(|pc| stat_window(item).is_active(pc, now()))? {
        return ctx.say_t(0, STAT_BUSY, "");
    }
    ctx.take_item(item, 1)?;
    ctx.give_stat_boost(item, 30)?;
    ctx.give_stat_boost(item, 30)?;
    boosted(ctx, msg)
}

/// Level 30 Book of Strength (90000644), item 16001806: STR +7 and VIT +7 for 30 minutes.
pub const LV30_STRENGTH_BOOK: EventDef = base_event!(
    90000644,
    "Script.LV30FreeItems",
    Item,
    lv30_stat_book(16001806, "STR +7 and VIT +7 for 30 minutes!")
);
/// Level 30 Book of Magic (90000645), item 16001906: MAG +7 and INT +8 for 30 minutes.
pub const LV30_MAGIC_BOOK: EventDef = base_event!(
    90000645,
    "Script.LV30FreeItems",
    Item,
    lv30_stat_book(16001906, "MAG +7 and INT +8 for 30 minutes!")
);
/// Level 30 Book of Speed (90000646), item 16002006: DEX +7 and AGI +7 for 30 minutes.
pub const LV30_SPEED_BOOK: EventDef = base_event!(
    90000646,
    "Script.LV30FreeItems",
    Item,
    lv30_stat_book(16002006, "DEX +7 and AGI +7 for 30 minutes!")
);

/// Level 30 EP Boost 100 (90000691), item 16006201: EP gain +100% for 60 minutes.
pub const LV30_EP_BOOST: EventDef = event_def(90000691, "Script.LV30FreeItems", EventKind::Item, lv30_ep_boost);

fn lv30_ep_boost(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !lv30_ok(ctx)? {
            return Ok(());
        }
        if ctx.pc_mut(|pc| EP.is_active(pc, now()))? {
            return ctx.say_t(0, "An [EP Boost] effect is already active.$RYou can't use another until it ends.", "");
        }
        ctx.take_item(16006201, 1)?;
        ctx.give_ep_boost(16006201, 100, 60)?;
        boosted(ctx, "EP gain increased by 100% for 60 minutes!")
    })
}

// ---- Magic Butterflies: Warp Key E points -----------------------------------------------------------------------

/// The Warp Key E destinations: ';'-separated "map:x:y" entries in this character string var.
pub const WARP_KEY_POINTS: &str = "WarpKeyPoints";

/// The registered Warp Key E points in stored order; malformed entries and repeated maps are skipped.
fn warp_key_points(pc: &ActorPc) -> Vec<(u32, u8, u8)> {
    let mut out: Vec<(u32, u8, u8)> = Vec::new();
    for entry in pc.c_str[WARP_KEY_POINTS].split(';') {
        let f: Vec<&str> = entry.split(':').collect();
        if f.len() < 3 {
            continue;
        }
        if let (Ok(m), Ok(x), Ok(y)) = (f[0].parse(), f[1].parse(), f[2].parse())
            && !out.iter().any(|p| p.0 == m)
        {
            out.push((m, x, y));
        }
    }
    out
}

/// Adds `map` as a Warp Key E point unless it is already registered.
fn warp_key_register(pc: &mut ActorPc, map: u32, x: u8, y: u8) {
    let mut list = warp_key_points(pc);
    if list.iter().any(|p| p.0 == map) {
        return;
    }
    list.push((map, x, y));
    let s: Vec<String> = list.iter().map(|(m, x, y)| format!("{m}:{x}:{y}")).collect();
    pc.c_str[WARP_KEY_POINTS] = s.join(";");
}

const BUTTERFLY: &str = "Magic Butterfly";

/// Offers to register `(map, x, y)` as a Warp Key E destination; the save point is left alone.
async fn magic_butterfly(ctx: &mut ScriptCtx, map: u32, x: u8, y: u8) -> ScriptResult {
    let name = ctx.get_map_name(map)?;
    if ctx.pc_mut(|pc| warp_key_points(pc).iter().any(|p| p.0 == map))? {
        return ctx.say_t(131, &format!("'{name}' is already registered$R;as a Warp Key E destination."), BUTTERFLY);
    }
    ctx.say_t(131, &format!("I am a Magic Butterfly.$R;Shall I register this place$R;'{name}'$R;as a Warp Key E destination?"), BUTTERFLY)?;
    if ctx.select(&format!("Register '{name}'?"), "", &["Register", "No"]).await? == 1 {
        ctx.pc_mut(|pc| warp_key_register(pc, map, x, y))?;
        ctx.show_effect(4023)?;
        ctx.say_t(131, "Registered!$R;You can now warp here with Warp Key E.", BUTTERFLY)?;
    }
    Ok(())
}

/// Magic Butterfly (11001979), Snov Snowfield (map 10002000): registers the spot as a Warp Key E point.
pub const BUTTERFLY_SNOV: EventDef =
    base_event!(11001979, "Script.S11001979", Npc, magic_butterfly(10002000, 45, 221));
/// Magic Butterfly (11001980), North Mountain (map 10050001): registers the spot as a Warp Key E point.
pub const BUTTERFLY_NORTH_MOUNTAIN: EventDef =
    base_event!(11001980, "Script.S11001980", Npc, magic_butterfly(10050001, 229, 136));
/// Magic Butterfly (11001981), Acronia Eastern Beach (map 10034000): registers the spot as a Warp Key E point.
pub const BUTTERFLY_EASTERN_BEACH: EventDef =
    base_event!(11001981, "Script.S11001981", Npc, magic_butterfly(10034000, 35, 52));
/// Magic Butterfly (11001982), Mai Mai Island (map 10059000): registers the spot as a Warp Key E point.
pub const BUTTERFLY_MAIMAI: EventDef =
    base_event!(11001982, "Script.S11001982", Npc, magic_butterfly(10059000, 99, 101));
/// Magic Butterfly (11002401), Battleship Island (map 10035000): registers the spot as a Warp Key E point.
pub const BUTTERFLY_BATTLESHIP: EventDef =
    base_event!(11002401, "Script.S11002401", Npc, magic_butterfly(10035000, 42, 191));
/// Magic Butterfly (11002402), Staff Desert (map 10042000): registers the spot as a Warp Key E point.
pub const BUTTERFLY_STAFF_DESERT: EventDef =
    base_event!(11002402, "Script.S11002402", Npc, magic_butterfly(10042000, 83, 133));
/// Magic Butterfly (11002403), Lower Part of Iron City (map 10066000): registers the spot as a Warp Key E point.
pub const BUTTERFLY_IRON_CITY_LOWER: EventDef =
    base_event!(11002403, "Script.S11002403", Npc, magic_butterfly(10066000, 198, 131));
/// Magic Butterfly (11002404), Breadbasket (map 10068000): registers the spot as a Warp Key E point.
pub const BUTTERFLY_BREADBASKET: EventDef =
    base_event!(11002404, "Script.S11002404", Npc, magic_butterfly(10068000, 200, 224));
/// Magic Butterfly (11002405), Light Tower Bottom Floor (map 20146000): registers the spot as a Warp Key E point.
pub const BUTTERFLY_LIGHT_TOWER_BOTTOM: EventDef =
    base_event!(11002405, "Script.S11002405", Npc, magic_butterfly(20146000, 199, 138));
/// Magic Butterfly (11002406), Light Tower Upper Floor (map 20163000): registers the spot as a Warp Key E point.
pub const BUTTERFLY_LIGHT_TOWER_UPPER: EventDef =
    base_event!(11002406, "Script.S11002406", Npc, magic_butterfly(20163000, 152, 107));
/// Magic Butterfly (11002407), Island of the Undead (map 10019000): registers the spot as a Warp Key E point.
pub const BUTTERFLY_UNDEAD_ISLAND: EventDef =
    base_event!(11002407, "Script.S11002407", Npc, magic_butterfly(10019000, 115, 109));
/// Magic Butterfly (11004330), Carmine Brick City (map 10055000): registers the spot as a Warp Key E point.
pub const BUTTERFLY_CARMINE: EventDef =
    base_event!(11004330, "Script.S11004330", Npc, magic_butterfly(10055000, 120, 11));

// ---- Old Acropolis Command Room (22202000): Mother and the DEM Dragon dungeon ------------------------------------

pub const COMMAND_ROOM_MAP: u32 = 22202000;
/// Mock Battle Area (template).
pub const DRAGON_TEMPLATE: i32 = 60912000;
pub const DEM_DRAGON_QUEST: u32 = 50000110;
pub const DEM_DRAGON: u32 = 14720002;
/// The instance id of the PC's dungeon.
pub const ARMS_SLOT: &str = "LV110_ARMS";
/// The portal shown after the boss kill.
pub const BOSS_PORTAL_EVENT: u32 = 5000000;
/// Dungeon collapse without a kill, in ms (just under two hours).
const AUTO_COLLAPSE_MS: i32 = 7170000;
const COLLAPSE_TIMER: &str = "CollapseTimer_01";

/// Mother (11002274), Old Acropolis Command Room (map 22202000): the DEM Dragon fight quest and its dungeon.
pub const MOTHER: EventDef = event_def(11002274, "Script.M10062000.S11002274", EventKind::Npc, mother);

fn mother(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        use Arms_110::*;
        if ctx.pc_mut(|pc| pc.quest.as_ref().map(|q| q.id))? == Some(DEM_DRAGON_QUEST) {
            ctx.say_t(131, "Then come on", "Mother")?;
            return warp_to_dungeon(ctx).await;
        }
        let talked = ctx.pc_mut(|pc| {
            pc.c_mask.set_flag(EngagedWithResearcherFirstStep, true);
            pc.c_mask.test_flag(TalkedToDEMDragonFirstTime)
        })?;
        if talked {
            ctx.say_t(131, "How is it?$R;Made up your mind yet?", "Mother")?;
            if ctx.select("What to do?", "", &["Challenge DEM Dragon", "Forget it"]).await? == 1 {
                ctx.handle_quest(110).await?;
            }
            return Ok(());
        }
        ctx.say_t(131, "Who are you?$R;.....$R;Lily's companions?$R;What do you need?", "Mother")?;
        if ctx.select("What is it?", "", &["Need Dragon Jade", "Nothing"]).await? == 1 {
            ctx.say_t(131, "Dragon Jade?$R;.....$R;So that's what's going on$R;", "Mother")?;
        }
        ctx.say_t(131, "However$R;Dragon Jade is very precious, I can't just give it to you$R;Show me your strength$R;Or run away with your tail between your legs", "Mother")?;
        ctx.pc_mut(|pc| pc.c_mask.set_flag(TalkedToDEMDragonFirstTime, true))
    })
}

/// Open dungeons as (owner name, instance id): the PC's own first, then those of online party members.
fn possible_dungeons(ctx: &mut ScriptCtx) -> Result<Vec<(String, i32)>, ScriptError> {
    ctx.with(|w, h| {
        let mut list = Vec::new();
        let Ok(p) = w.pc(h.pc) else { return list };
        // security: a slot whose instance is gone, or now another character's, is not offered
        if instance_of(w, p.t_int[ARMS_SLOT], p.char_id) {
            list.push((p.name.clone(), p.t_int[ARMS_SLOT]));
        }
        if let Some((members, _)) = p.party_id.and_then(|id| lumeris_map_core::social::party::members_online(w, id)) {
            for k in members.into_iter().filter(|&k| k != h.pc) {
                let Ok(m) = w.pc(k) else { continue };
                if instance_of(w, m.t_int[ARMS_SLOT], m.char_id) {
                    list.push((m.name.clone(), m.t_int[ARMS_SLOT]));
                }
            }
        }
        list
    })
}

async fn warp_to_dungeon(ctx: &mut ScriptCtx) -> ScriptResult {
    let dungeons = possible_dungeons(ctx)?;
    if dungeons.len() == 1 {
        return ctx.warp(dungeons[0].1 as u32, 14, 31);
    }
    if !dungeons.is_empty() {
        let mut opts: Vec<&str> = dungeons.iter().map(|(n, _)| n.as_str()).collect();
        opts.push("Don't go");
        let r = usize::from(ctx.select("Which dungeon to enter?", "", &opts).await?);
        // only the first eight dungeons are selectable
        if !(1..=8).contains(&r) || r > dungeons.len() {
            return Ok(());
        }
        let id = dungeons[r - 1].1;
        // security: the dungeon is checked again after the menu; the party may have changed or the dungeon collapsed
        if !possible_dungeons(ctx)?.iter().any(|&(_, i)| i == id) {
            return Ok(());
        }
        return ctx.warp(id as u32, 14, 31);
    }
    let Some((qid, status)) = ctx.pc_mut(|pc| pc.quest.as_ref().map(|q| (q.id, q.status)))? else {
        return ctx.say(131, "No quest!");
    };
    if qid != DEM_DRAGON_QUEST || status != QUEST_STATUS_OPEN {
        return ctx.say(131, "Quest error!");
    }
    // security: a slot whose instance is gone, or now another character's, gets a fresh instance; the PC is never
    // warped into a map that is not its own
    let cur = ctx.pc_mut(|pc| pc.t_int[ARMS_SLOT])?;
    if !owns_instance(ctx, cur)? {
        let inst = ctx.create_map_instance_basic(DRAGON_TEMPLATE, COMMAND_ROOM_MAP, 154, 31, false)?;
        ctx.pc_mut(|pc| pc.t_int[ARMS_SLOT] = inst)?;
        ctx.spawn_mob(inst as u32, 148, 31, DEM_DRAGON, 1, Some((dragon_down, MobCallbackKind::Dying)))?;
        let key = ctx.add_timer(COLLAPSE_TIMER, 10000, AUTO_COLLAPSE_MS, true, true, true, auto_collapse)?;
        // security: the dungeon collapses even when its owner logs out before the timer fires
        ctx.timer_mut(&key, |t| t.instance = Some(inst as u32))?;
        ctx.activate_timer(&key)?;
    }
    let inst = ctx.pc_mut(|pc| pc.t_int[ARMS_SLOT])?;
    ctx.warp(inst as u32, 87, 32)
}

/// Credits the boss kill to every online PC near the boss, with the distance announced to each.
fn set_mission_completed(ctx: &mut ScriptCtx, mob: ActorKey) -> ScriptResult {
    ctx.with(|w, _| {
        let Some((map_id, mx, my)) = w.resolve(mob).map(|a| (a.actor.map_id, a.actor.x, a.actor.y)) else { return };
        let Some(info) = w.maps.get(&map_id).map(|m| m.info) else { return };
        for k in get_actors_area(w, mob, 12700, false, true) {
            if !w.pc(k).is_ok_and(|p| p.online) {
                continue;
            }
            let (Some(sid), Some((x, y))) = (w.session_of(k), w.resolve(k).map(|a| (a.actor.x, a.actor.y))) else {
                continue;
            };
            send_announce(w, sid, "Distributing kills...");
            let (dx, dy) = get_xy_diff(info, (mx, my), (x, y));
            let range = f64::from(dx * dx + dy * dy).sqrt() as i32;
            send_announce(w, sid, &format!("Distance to BOSS: {range}"));
            send_announce(w, sid, "Setting kill.....");
            event_mob_killed(w, sid, mob);
            quest_mob_killed(w, sid, mob, false);
            send_announce(w, sid, "Kill setting completed");
        }
    })
}

/// The boss's dying callback; the run's PC is the last hitter, whose dungeon id (0 when it is not the owner) names
/// the map that collapses. The new collapse timer replaces the automatic one of the same name.
fn dragon_down(ctx: &mut ScriptCtx, mob: ActorKey, last_hit: Option<ActorKey>) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if last_hit.is_none() {
            return Ok(());
        }
        set_mission_completed(ctx, mob)?;
        ctx.show_portal(148, 31, BOSS_PORTAL_EVENT, None)?;
        let inst = ctx.pc_mut(|pc| pc.t_int[ARMS_SLOT])?;
        ctx.announce(inst as u32, "This map will collapse in 30 seconds")?;
        let key = ctx.add_timer(COLLAPSE_TIMER, 10000, 10000, true, true, true, collapse_after_kill)?;
        // security: the dungeon collapses even when its owner logs out before the timer fires
        ctx.timer_mut(&key, |t| t.instance = Some(inst as u32))?;
        ctx.activate_timer(&key)
    })
}

/// Counts down and deletes the PC's dungeon; `from_30` adds the 30 second warning first. `wait` only sends the wait
/// packet, so the countdown runs at once.
async fn collapse(ctx: &mut ScriptCtx, key: &str, from_30: bool) -> ScriptResult {
    ctx.deactivate_timer(key)?;
    let inst = ctx.pc_mut(|pc| pc.t_int[ARMS_SLOT])?;
    if from_30 {
        ctx.announce(inst as u32, "This map will collapse in 30 seconds")?;
        ctx.wait(10000)?;
    }
    ctx.announce(inst as u32, "This map will collapse in 20 seconds")?;
    ctx.wait(10000)?;
    for i in (1..=10).rev() {
        ctx.wait(1000)?;
        ctx.announce(inst as u32, &format!("This map will collapse in {i} seconds"))?;
    }
    ctx.delete_map_instance(inst)?;
    ctx.pc_mut(|pc| pc.t_int.remove(ARMS_SLOT))?;
    Ok(())
}

fn auto_collapse(ctx: &mut ScriptCtx, key: TimerKey) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { collapse(ctx, &key, true).await })
}

fn collapse_after_kill(ctx: &mut ScriptCtx, key: TimerKey) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { collapse(ctx, &key, false).await })
}

/// Dungeon exit (9000009), Mock Battle Area: back to the Old Acropolis Command Room.
pub const DRAGON_EXIT: EventDef =
    event_def(9000009, "Script.M10062000.S11002274+SEXIT", EventKind::Npc, dragon_exit);

fn dragon_exit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // security: the exit works only inside an instance that exits to the Command Room, so the id is no free
        // teleport
        let inside = ctx.with(|w, h| {
            w.pc(h.pc)
                .ok()
                .and_then(|p| w.maps.get(&p.map_id))
                .and_then(|m| m.inst.as_ref())
                .is_some_and(|i| i.exit_map == COMMAND_ROOM_MAP)
        })?;
        if !inside {
            return Ok(());
        }
        ctx.warp(COMMAND_ROOM_MAP, 148, 31)
    })
}

pub static EVENTS: &[EventDef] = &[
    REWARD_VOUCHER_1,
    REWARD_VOUCHER_2,
    REWARD_VOUCHER_3,
    REWARD_VOUCHER_4,
    REWARD_VOUCHER_5,
    REWARD_VOUCHER_6,
    REWARD_VOUCHER_7,
    REWARD_VOUCHER_8,
    REWARD_VOUCHER_9,
    REWARD_VOUCHER_10,
    HERO_SPECIAL_EDITION,
    REWARD_VOUCHER_11,
    REWARD_VOUCHER_12,
    DARK_SPECIAL_EDITION,
    REWARD_VOUCHER_13,
    YELLOW_SPECIAL_EDITION,
    REWARD_VOUCHER_14,
    REWARD_VOUCHER_15,
    REWARD_VOUCHER_16,
    REWARD_VOUCHER_DX,
    REWARD_VOUCHER_17,
    NEW_YEAR_LUCKY_PICK,
    REWARD_VOUCHER_18,
    REWARD_VOUCHER_DX_2,
    REWARD_VOUCHER_19,
    HALLOWEEN_COSTUME,
    NECROMANCER_COSTUME_SET,
    ECO_HEART,
    TIME_SPACE_KEY_PACK,
    LOTTERY_EXCHANGER,
    CAIT_SITH,
    LV30_EXP_BOOST,
    LV30_JOB_EXP_BOOST,
    LV30_STATUS_RESET,
    LV30_SKILL_RESET,
    LV30_MAX_HP,
    LV30_MAX_MP,
    LV30_MAX_SP,
    LV30_CAPACITY,
    LV30_STRENGTH_BOOK,
    LV30_MAGIC_BOOK,
    LV30_SPEED_BOOK,
    LV30_EP_BOOST,
    BUTTERFLY_SNOV,
    BUTTERFLY_NORTH_MOUNTAIN,
    BUTTERFLY_EASTERN_BEACH,
    BUTTERFLY_MAIMAI,
    BUTTERFLY_BATTLESHIP,
    BUTTERFLY_STAFF_DESERT,
    BUTTERFLY_IRON_CITY_LOWER,
    BUTTERFLY_BREADBASKET,
    BUTTERFLY_LIGHT_TOWER_BOTTOM,
    BUTTERFLY_LIGHT_TOWER_UPPER,
    BUTTERFLY_UNDEAD_ISLAND,
    BUTTERFLY_CARMINE,
    MOTHER,
    DRAGON_EXIT,
];
