//! Item scripts: consumables (keys, resets, ammunition boxes, partner candies), the Crystal Box, the DEM skill boxes,
//! the EP, EP double and EXP boosts, the EX point items, the emergency summons and the hair colours.

use futures::future::BoxFuture;
use lumeris_db::global::{PcGender, PcJob, PcRace};
use lumeris_db::map::MapFlags;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_map_core::timed::boost;
use lumeris_scripts::flags::{FGarden, Jief, Job2X_07, Job2X_09, Neko_01, Neko_06};
use lumeris_scripts::{base_event, bases};

const CONSUMABLE: &str = "Script.消耗性道具";
const HAIR_COLOR: &str = "Script.頭髮顏色";
const RECOVERED_HAIR_COLOR: &str = "Script.ItemSpecific.RecoveredHairColor";

const EP_BUSY: &str = "An [EP Boost] effect is already active. You can't use another until it ends.";
const EXP_BUSY: &str = "An [EXP Boost] effect is already active. You can't use another until it ends.";
const JOB_EXP_BUSY: &str = "A [Job EXP Boost] effect is already active. You can't use another until it ends.";

const HOME_MAP: u32 = 10023100;
const SPACE_TIME_KEY: u32 = 10022900;
const STATUS_RESET: u32 = 10057000;
const SKILL_RESET: u32 = 10057001;
const HAIR_LOSS_TREATMENT: u32 = 10000608;

// ---- Consumables --------------------------------------------------------------------------------------------------

/// Space Time Key (10000806), item use: warps back to the save point after a confirmation.
pub const SPACE_TIME_KEY_USE: EventDef = event_def(10000806, CONSUMABLE, EventKind::Item, space_time_key);

fn space_time_key(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let save_map = ctx.pc_mut(|pc| pc.save_map)?;
        let old_save = ctx.get_map_name(save_map)?;
        if old_save.is_empty() {
            ctx.warp(HOME_MAP, 250, 127)?;
            return ctx.set_home_point(HOME_MAP, 250, 127);
        }
        ctx.say_t(131, &format!("Do you want to return to '{old_save}'$R;"), " ")?;
        if ctx.select("What to do?", "", &["Go back", "Not now"]).await? != 1 {
            return Ok(());
        }
        let (save_map, x, y, map) = ctx.pc_mut(|pc| (pc.save_map, pc.save_x, pc.save_y, pc.map_id))?;
        if ctx.check_map_flag(save_map, MapFlags::DOMINION)? != ctx.check_map_flag(map, MapFlags::DOMINION)? {
            return ctx.say_t(
                131,
                "Sorry, your current world differs from the saved world, time space key cannot be used",
                " ",
            );
        }
        // security: the key is taken after the menu and before the warp, and the take fails without one
        ctx.take_item(SPACE_TIME_KEY, 1)?;
        ctx.warp(save_map, x, y)
    })
}

/// Flame Wing (90000005), item use: warps to map 20022000.
pub const WINGS_OF_FLAME: EventDef = event_def(90000005, CONSUMABLE, EventKind::Item, wings_of_flame);

fn wings_of_flame(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.warp(20022000, 104, 30) })
}

/// Mermaid Tears (90000124), item use: turns into marionette 20390000 and heals fully.
pub const MERMAIDS_TEAR: EventDef = event_def(90000124, CONSUMABLE, EventKind::Item, mermaids_tear);

fn mermaids_tear(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // security: the tear is a usable item, so the item use already consumes it; a second take would eat another
        ctx.marionette_activate(20390000, false, true)?;
        ctx.heal()?;
        ctx.show_effect(8015)
    })
}

/// Piece of Mind (11000599), item use: warps into the Anzu or Momoko spirit world, or the Vates job change room.
pub const HEART_FRAGMENT: EventDef = event_def(11000599, CONSUMABLE, EventKind::Item, heart_fragment);

fn heart_fragment(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (job_started, neko1_c, neko1_a, neko6_a, neko6_c, vates) = ctx.pc_mut(|pc| {
            (
                pc.c_mask.test_flag(Job2X_07::JobChangeStarted),
                (pc.c_mask.test_flag(Neko_01::GotTailorBandana), pc.c_mask.test_flag(Neko_01::GotMomoko)),
                pc.a_mask.test_flag(Neko_01::MomokoQuestDone),
                (pc.a_mask.test_flag(Neko_06::AnzuQuestStarted), pc.a_mask.test_flag(Neko_06::GotAnzu)),
                (pc.c_mask.test_flag(Neko_06::AskedTaniaRep), pc.c_mask.test_flag(Neko_06::SearchAis)),
                pc.job == PcJob::VATES,
            )
        })?;
        if ctx.possessioned_count()? != 0 {
            return Ok(());
        }
        if neko6_a.0 && !neko6_a.1 && neko6_c.0 && !neko6_c.1 {
            ctx.show_effect(4023)?;
            ctx.wait(1980)?;
            let inst = lumeris_scripts::bases::renew_instance(ctx, "Neko_06_Map_03", 50037000, 10023000, 135, 64)?;
            return ctx.warp(inst as u32, 11, 16);
        }
        if !neko1_a && neko1_c.0 && !neko1_c.1 && ctx.count_item(10017904)? >= 1 {
            ctx.show_effect(4023)?;
            return ctx.warp(30140003, 11, 15);
        }
        if job_started && vates {
            ctx.show_effect(4023)?;
            return ctx.warp(30140003, 11, 15);
        }
        Ok(())
    })
}

/// Salamander Heart (90000006), item use: marks the heart as used for the job change.
pub const SALAMANDER_HEART: EventDef = event_def(90000006, CONSUMABLE, EventKind::Item, salamander_heart);

fn salamander_heart(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_09::UsedSalamanderHeart, true)) })
}

/// Brute Orb (12001189), item use: reserves the dominion skill and marks the orb as used.
pub const BRUTE_ORB: EventDef = event_def(12001189, CONSUMABLE, EventKind::Item, brute_orb);

fn brute_orb(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // security: the orb is taken before the flags are set, and the take fails without one
        ctx.take_item(10011700, 1)?;
        ctx.pc_mut(|pc| {
            pc.dominion_reserve_skill = true;
            pc.c_mask.set_flag(Jief::UsedItem, true);
        })
    })
}

/// Status Reset (10057000), item use: returns every spent stat point after a confirmation.
pub const STATUS_RESET_USE: EventDef = event_def(10057000, CONSUMABLE, EventKind::Item, status_reset);

fn status_reset(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.race == PcRace::Dem)? {
            return Ok(());
        }
        ctx.say(131, "After status is reset$R;redistribute bonus points?$R;")?;
        if ctx.select("Reset status?", "", &["Reset", "Not now"]).await? != 1 {
            return Ok(());
        }
        // security: the item is taken after the menu and before the reset, and the take fails without one
        ctx.take_item(STATUS_RESET, 1)?;
        ctx.reset_status_point()?;
        reset_done(ctx, "Returned to initial state$R;")
    })
}

/// Skill Reset (10057001), item use: returns every learned skill after a confirmation.
pub const SKILL_RESET_USE: EventDef = event_def(10057001, CONSUMABLE, EventKind::Item, skill_reset);

fn skill_reset(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (dem, none) = ctx.pc_mut(|pc| (pc.race == PcRace::Dem, pc.skills.is_empty() && pc.skills2.is_empty()))?;
        if dem {
            return Ok(());
        }
        if none {
            return ctx.say(131, "You don't have any skills$R;");
        }
        ctx.say(131, "Reset all skills?$R;")?;
        if ctx.select("Reset skills?", "", &["Reset", "Not now"]).await? != 1 {
            return Ok(());
        }
        // security: the item is taken after the menu and before the reset, and the take fails without one
        ctx.take_item(SKILL_RESET, 1)?;
        ctx.reset_skill(1)?;
        ctx.reset_skill(2)?;
        reset_done(ctx, "Skills have been reset$R;")
    })
}

fn reset_done(ctx: &mut ScriptCtx, msg: &str) -> ScriptResult {
    ctx.play_sound(3087, false, 100, 50)?;
    ctx.show_effect(4131)?;
    ctx.wait(4000)?;
    ctx.say(131, msg)
}

/// Unknown Mustache (10000805), item use: leads into the Momoko spirit world once.
pub const UNKNOWN_WHISKER: EventDef = event_def(10000805, CONSUMABLE, EventKind::Item, unknown_whisker);

fn unknown_whisker(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let open = ctx.pc_mut(|pc| {
            !pc.a_mask.test_flag(Neko_01::MomokoQuestDone)
                && !pc.c_mask.test_flag(Neko_01::TalkedToMaos)
                && !pc.c_mask.test_flag(Neko_01::UsedUnknownWhiskers)
        })?;
        if open {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_01::UsedUnknownWhiskers, true))?;
            ctx.warp(30054000, 3, 6)?;
            ctx.say_npc_t(0, 131, "Meow$R;", " ")?;
        }
        Ok(())
    })
}

/// Hair Loss Treatment (11000117), item use: changes the hair style, or hands the treatment back when it has no
/// effect on the current style.
pub const HAIR_CARE_PRODUCT: EventDef = event_def(11000117, CONSUMABLE, EventKind::Item, hair_care_product);

fn hair_care_product(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (female, style) = ctx.pc_mut(|pc| (pc.gender == PcGender::Female, pc.hair_style()))?;
        let next = if female {
            match style {
                0 | 16 | 18 => Some(7),
                1 | 7 | 9 | 17 => Some(2),
                2..=6 | 8 | 10 | 19..=25 => None,
                14 => Some(0),
                _ => return Ok(()),
            }
        } else {
            match style {
                0 | 2 | 5 | 8 | 12 => Some(1),
                1 | 3 | 6 | 10 | 13..=16 | 20..=22 => None,
                4 => Some(0),
                7 | 11 => Some(4),
                _ => return Ok(()),
            }
        };
        match next {
            Some(style) => {
                ctx.set_wig(255)?;
                ctx.set_hair_style(style)?;
                ctx.show_effect(4112)
            }
            None => {
                ctx.say(131, "Oh!?$R;$P??...is it okay?$R;")?;
                // gift: hands back the treatment the item use consumed (a potion), the event runs only from that use
                ctx.give_item(HAIR_LOSS_TREATMENT, 1, 0, 0)
            }
        }
    })
}

/// Unpacks `n` of `give` from one `take`. Take and give run in one segment, right after the item use.
async fn unpack(ctx: &mut ScriptCtx, take: u32, give: u32, n: u16) -> ScriptResult {
    // security: the bundle is taken before its contents are given, and the take fails without one
    ctx.take_item(take, 1)?;
    ctx.give_item(give, n, 0, 0)
}

/// Arrow Bundle (90000033), item use: unpacks 100 arrows.
pub const MULTI_SHOT_ARROW: EventDef = base_event!(90000033, CONSUMABLE, Item, unpack(10026450, 10026400, 100));
/// Self-Made Arrow Bundle (90000034), item use: unpacks 100 self-made arrows.
pub const SELF_MADE_MULTI_SHOT_ARROW: EventDef =
    base_event!(90000034, CONSUMABLE, Item, unpack(10026451, 10026401, 100));
/// Steel Arrow Bundle (90000035), item use: unpacks 100 steel arrows.
pub const STEEL_ARROW_BUNDLE: EventDef = base_event!(90000035, CONSUMABLE, Item, unpack(10026651, 10026600, 100));
/// Magazine (Lead Bullet) (90000040), item use: unpacks 100 live rounds.
pub const MAGAZINE_LIVE: EventDef = base_event!(90000040, CONSUMABLE, Item, unpack(10055000, 10025900, 100));
/// Magazine (Chemical Bullet) (90000041), item use: unpacks 100 drug rounds.
pub const MAGAZINE_DRUG: EventDef = base_event!(90000041, CONSUMABLE, Item, unpack(10055001, 10025904, 100));
/// Large Magazine (Lead Bullet) (90000042), item use: unpacks 3 live round magazines.
pub const GIANT_MAGAZINE_LIVE: EventDef = base_event!(90000042, CONSUMABLE, Item, unpack(10055100, 10055000, 3));
/// Large Magazine (Chemical Bullet) (90000043), item use: unpacks 3 drug round magazines.
pub const GIANT_MAGAZINE_DRUG: EventDef = base_event!(90000043, CONSUMABLE, Item, unpack(10055101, 10055001, 3));

/// Airship Sail Material List (90000056), item use: shows the airship parts already ordered.
pub const FLYING_SAIL_CATALOG: EventDef = event_def(90000056, CONSUMABLE, EventKind::Item, flying_sail_catalog);

fn flying_sail_catalog(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (deck, engine, whistle, sail, large) = ctx.pc_mut(|pc| {
            let m = &pc.a_mask;
            let pick = |done: FGarden, ordered: FGarden| {
                if m.test_flag(done) {
                    "2"
                } else if m.test_flag(ordered) {
                    "1"
                } else {
                    "0"
                }
            };
            let one = |f: FGarden| if m.test_flag(f) { "1" } else { "0" };
            (
                one(FGarden::OrderedDeck),
                one(FGarden::OrderedTurboEngine),
                one(FGarden::OrderedWhistle),
                pick(FGarden::FlightSailOrderDone, FGarden::OrderedFlightSail),
                pick(FGarden::LargeFlightSailOrderDone, FGarden::OrderedLargeFlightSail),
            )
        })?;
        ctx.say_t(
            131,
            &format!(
                "Airship Deck {deck}/1$R;Turbine Engine {engine}/1$R;Steam Whistle {whistle}/1$R;Flight Sail {sail}/2$R;Large Flight Sail {large}/2$R;"
            ),
            "Flying Sail Material Catalog",
        )
    })
}

/// Restores the partner's mood by `amount` with the PC's own actor id as the cooldown key, using up `item` first.
async fn partner_candy(ctx: &mut ScriptCtx, item: u32, amount: u8) -> ScriptResult {
    // security: the candy is taken before the mood is restored, and the take fails without one
    ctx.take_item(item, 1)?;
    let me = ctx.pc_mut(|pc| pc.actor_id.0)?;
    ctx.restore_partner_mood_via_script(me, amount)
}

/// Heartful Candy (90000025), item use: restores 15 partner mood.
pub const FOUR_LEAF_CLOVER_CANDY: EventDef = base_event!(90000025, CONSUMABLE, Item, partner_candy(10009111, 15));
/// Heartful Beans (90000027), item use: restores 1 partner mood.
pub const FOUR_LEAF_CLOVER_BEAN: EventDef = base_event!(90000027, CONSUMABLE, Item, partner_candy(10034600, 1));
/// Heartful Cotton Candy (90000382), item use: restores 10 partner mood.
pub const HEARTFUL_COTTON_CANDY: EventDef = base_event!(90000382, CONSUMABLE, Item, partner_candy(16014300, 10));

// ---- Crystal Box --------------------------------------------------------------------------------------------------

/// Crystal Box (90000029), item use: opens into one random item of the shop box treasure.
pub const CRYSTAL_BOX: EventDef = event_def(90000029, "Script.S90000029", EventKind::Npc, crystal_box);

fn crystal_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(10049052)? > 0 {
            // security: the box is taken before the treasure is given, and the take fails without one
            ctx.take_item(10049052, 1)?;
            ctx.give_random_treasure("SHOPBOX")?;
        }
        Ok(())
    })
}

// ---- DEM skill boxes ----------------------------------------------------------------------------------------------

const PICK_CHIP: &str = "Choose a skill chip:";

const ZWEI_NAMES: [&str; 16] = [
    "Consecutive Thrust", "Iai 3-Stage", "Dual Arrow", "Somersault Kick", "Iai 2-Stage", "Vanishing Blow",
    "Slow Blow", "Charge Strike", "Crag Blast", "Fire Blast", "Lightning Blast", "Aqua Blast", "Energy Blast",
    "Chaos Widow", "Fire Wall", "Stone Wall",
];
const ZWEI_CHIPS: [u32; 16] = [
    85402100, 85400200, 85403200, 85402000, 85400100, 85301300, 85301200, 85404100, 85502200, 85502000, 85502300,
    85502100, 85500400, 85503900, 85501900, 85600000,
];
const FEAR_NAMES: [&str; 13] = [
    "Whirlwind Sword", "Cloaking", "Dimissory Spear", "Holy Blade", "Barrage Arrow", "Food Fighter", "Meditation",
    "Ares", "Solid Aura", "Energy Barrier", "Seal Magic", "Soul Steal", "Seal",
];
const FEAR_CHIPS: [u32; 13] = [
    85400310, 85402400, 85401000, 85401300, 85403400, 85301600, 85301700, 85503300, 85500500, 85500700, 85503600,
    85504100, 85503500,
];
const FUNFU_NAMES: [&str; 28] = [
    "All or Nothing", "Chaos Gate", "Soul Drain", "Spirit Burn", "Hinder Hand", "Elemental Wrath", "Gravity Fall",
    "Aqua Wave", "Lava Flow", "Icicle Tempest", "Zen", "Luminary Nova", "Doppelganger", "Reflection",
    "Raving Sword", "Magic Barrier", "Divine Barrier", "Cross Crest", "Scatter Shot", "Bullet Dance", "Arm Break",
    "Blast Arrow", "Ambush", "Price of Pain", "Bloody Weapon", "Spear Cyclone", "Divine Spear", "Combine Force",
];
const FUNFU_CHIPS: [u32; 28] = [
    85601900, 85505000, 85504900, 85504800, 85504500, 85503000, 85502800, 85502700, 85502600, 85502500, 85502400,
    85501300, 85501200, 85501100, 85500900, 85500800, 85500600, 85404200, 85404000, 85403900, 85403600, 85403500,
    85402500, 85401600, 85401500, 85401200, 85401100, 85302100,
];
const ZEX_NAMES: [&str; 13] = [
    "Handling Instructions", "Stamina Take", "Aqua Storm: Prime", "Thunder Storm: Prime", "Earth Storm: Prime",
    "Fire Storm: Prime", "Fire Art", "Solid Coating", "Variable Weapon", "Holy Feather", "Solid Body", "Overclock",
    "Giant Killing",
];
const ZEX_CHIPS: [u32; 13] = [
    85602100, 85602000, 85505700, 85505600, 85505500, 85505400, 85505300, 85505200, 85505100, 85503400, 85404400,
    85303100, 85303000,
];

/// DEM Skill Box / Zwei (90000607), item use: a DEM picks one of 16 skill chips for box 16018100.
pub const DEM_SKILL_BOX_ZWEI: EventDef = base_event!(
    90000607,
    "Script.ItemSpecific.S90000607",
    Npc,
    bases::dem_skill_box(16018100, PICK_CHIP, &ZWEI_NAMES, &ZWEI_CHIPS)
);
/// DEM Skill Box / Fear (90000609), item use: a DEM picks one of 13 skill chips for box 16018300.
pub const DEM_SKILL_BOX_FEAR: EventDef = base_event!(
    90000609,
    "Script.ItemSpecific.S90000609",
    Npc,
    bases::dem_skill_box(16018300, PICK_CHIP, &FEAR_NAMES, &FEAR_CHIPS)
);
/// DEM Skill Box / Funfu (90000610), item use: a DEM picks one of 28 skill chips for box 16018400.
pub const DEM_SKILL_BOX_FUNFU: EventDef = base_event!(
    90000610,
    "Script.ItemSpecific.S90000610",
    Npc,
    bases::dem_skill_box(16018400, PICK_CHIP, &FUNFU_NAMES, &FUNFU_CHIPS)
);
/// DEM Skill Box / Zex (90000611), item use: a DEM picks one of 13 skill chips for box 16018500.
pub const DEM_SKILL_BOX_ZEX: EventDef = base_event!(
    90000611,
    "Script.ItemSpecific.S90000611",
    Npc,
    bases::dem_skill_box(16018500, PICK_CHIP, &ZEX_NAMES, &ZEX_CHIPS)
);

// ---- EP boosts ----------------------------------------------------------------------------------------------------

/// Starts an EP boost of `rate` percent for `minutes` from `item` (or `alt` when the PC holds no `item`); one boost
/// at a time.
async fn ep_boost(ctx: &mut ScriptCtx, item: u32, alt: u32, rate: u32, minutes: u32) -> ScriptResult {
    if ctx.pc_mut(|pc| boost::EP.is_active(pc, lumeris_map_core::partner::now()))? {
        return ctx.say_t(0, EP_BUSY, "");
    }
    let item = if ctx.count_item(item)? > 0 { item } else { alt };
    // security: the item is taken before the boost starts, and the take fails without one
    ctx.take_item(item, 1)?;
    ctx.give_ep_boost(item, rate, minutes)
}

/// EP Boost 100 (90000288), item use: +100 % greeting EP for 60 minutes.
pub const EP_BOOST_60M: EventDef =
    base_event!(90000288, "Script.ItemSpecific.S90000288", Npc, ep_boost(16006200, 16006202, 100, 60));
/// EP Boost 100, 30 days (90000289), item use: +100 % greeting EP for 30 days.
pub const EP_BOOST_30D: EventDef =
    base_event!(90000289, "Script.ItemSpecific.S90000289", Npc, ep_boost(16006220, 16006220, 100, 30 * 24 * 60));

/// Doubles the maximum EP for `minutes`, using up `item` first.
async fn ep_double(ctx: &mut ScriptCtx, item: u32, minutes: u32) -> ScriptResult {
    // security: the item is taken before the boost starts, and the take fails without one
    ctx.take_item(item, 1)?;
    ctx.give_ep_double_boost(item, minutes)
}

/// EP Double Up! 30 Days (90000778), item use: doubles the maximum EP for 30 days.
pub const EP_DOUBLE_UP_30D: EventDef =
    base_event!(90000778, "Script.ItemSpecific.S90000778", Npc, ep_double(16006300, 30 * 24 * 60));
/// EP Double Up! 1H (90000779), item use: doubles the maximum EP for 60 minutes.
pub const EP_DOUBLE_UP_1H: EventDef =
    base_event!(90000779, "Script.ItemSpecific.S90000779", Npc, ep_double(16006301, 60));

// ---- EX points ----------------------------------------------------------------------------------------------------

/// Adds `n` EX stat points up to 210, using up `item` while below the cap.
async fn ex_stat(ctx: &mut ScriptCtx, item: u32, n: u16) -> ScriptResult {
    if ctx.pc_mut(|pc| pc.ex_stat_point)? < 210 {
        // security: the item is taken before the points are added, and the take fails without one
        ctx.take_item(item, 1)?;
    }
    ctx.pc_mut(|pc| pc.ex_stat_point = 210.min(pc.ex_stat_point.saturating_add(n)))?;
    send_player_info(ctx)
}

fn send_player_info(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.with(|w, h| {
        w.flush_events();
        if let Some(sid) = h.sid {
            lumeris_map_core::pc::info::send_player_info(w, sid);
        }
    })
}

/// EX Stat Point +10 (90000413), item use: adds 10 EX stat points.
pub const EX_STAT_10: EventDef = base_event!(90000413, "Script.M80060050.S90000413", Npc, ex_stat(16015200, 10));
/// EX Stat Point +20 (90000414), item use: adds 20 EX stat points.
pub const EX_STAT_20: EventDef = base_event!(90000414, "Script.M80060050.S90000414", Npc, ex_stat(16015201, 20));
/// EX Stat Point +25 (90000415), item use: adds 25 EX stat points.
pub const EX_STAT_25: EventDef = base_event!(90000415, "Script.M80060050.S90000415", Npc, ex_stat(16015202, 25));

/// EX Skill Point (90000417), item use: adds 3 points to every skill pool, up to 3 uses.
pub const EX_SKILL: EventDef = event_def(90000417, "Script.M80060050.S90000417", EventKind::Npc, ex_skill);

fn ex_skill(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.ex_skill_point)? < 3 {
            // security: the item is taken before the points are added, and the take fails without one
            ctx.take_item(16015400, 1)?;
            ctx.pc_mut(|pc| {
                pc.set_skill_point(pc.skill_point().wrapping_add(3));
                pc.set_skill_point2t(pc.skill_point2t().wrapping_add(3));
                pc.set_skill_point2x(pc.skill_point2x().wrapping_add(3));
                pc.set_skill_point3(pc.skill_point3().wrapping_add(3));
                pc.ex_skill_point = pc.ex_skill_point.wrapping_add(1);
            })?;
        }
        send_player_info(ctx)
    })
}

// ---- EXP boosts ---------------------------------------------------------------------------------------------------

const H150_ONLY: &str = "This item can only be used by reincarnated$Rcharacters or non-reincarnated characters LV100+.";

/// Starts a base and job EXP boost of `rate` percent for `minutes` from `item` (or `alt` when the PC holds no `item`);
/// one boost at a time. `h150` limits it to reborn PCs and PCs of level 100 and up.
async fn exp_boost(ctx: &mut ScriptCtx, item: u32, alt: u32, rate: u32, minutes: u32, h150: bool) -> ScriptResult {
    let (low, busy) = ctx.pc_mut(|pc| {
        let now = lumeris_map_core::partner::now();
        (
            !pc.rebirth() && pc.level() < 100,
            boost::ExpBoost::base_active(pc, now) || boost::ExpBoost::job_active(pc, now),
        )
    })?;
    if h150 && low {
        return ctx.say_t(0, H150_ONLY, "");
    }
    if busy {
        return ctx.say_t(0, EXP_BUSY, "");
    }
    let item = if ctx.count_item(item)? > 0 { item } else { alt };
    // security: the item is taken before the boost starts, and the take fails without one
    ctx.take_item(item, 1)?;
    ctx.give_exp_boost(item, rate, minutes)
}

/// EXP Boost 50 (90000206), item use: +50 % EXP for 60 minutes.
pub const EXP_BOOST_50: EventDef =
    base_event!(90000206, "Script.ItemSpecific.S90000206", Npc, exp_boost(16000100, 16000110, 50, 60, false));
/// EXP Boost 50, 30 days (90000208), item use: +50 % EXP for 30 days.
pub const EXP_BOOST_50_30D: EventDef = base_event!(
    90000208,
    "Script.ItemSpecific.S90000208",
    Npc,
    exp_boost(16000102, 16000102, 50, 30 * 24 * 60, false)
);
/// EXP Boost 100 (90000374), item use: +100 % EXP for 60 minutes.
pub const EXP_BOOST_100: EventDef =
    base_event!(90000374, "Script.ItemSpecific.S90000374", Npc, exp_boost(16000103, 16000112, 100, 60, false));
/// EXP Boost 150 (90000446), item use: +150 % EXP for 60 minutes, for reborn or level 100+ PCs.
pub const EXP_BOOST_H150: EventDef =
    base_event!(90000446, "Script.ItemSpecific.S90000446", Npc, exp_boost(16000107, 16000114, 150, 60, true));
/// EXP Boost 50 Beginner (90000406), item use: +50 % EXP for 60 minutes.
pub const EXP_BOOST_BEGINNER: EventDef =
    base_event!(90000406, "Script.ItemSpecific.S90000406", Npc, exp_boost(16000106, 16000106, 50, 60, false));
/// EXP Booster 50 (90000765), item use: +50 % EXP for 10 minutes.
pub const EXP_BOOST_10M: EventDef =
    base_event!(90000765, "Script.ItemSpecific.S90000765", Npc, exp_boost(16000116, 16000116, 50, 10, false));

/// EXP Boost Light (90000327), item use: +50 % EXP for 30 minutes.
pub const EXP_BOOST_LIGHT: EventDef =
    base_event!(90000327, "Script.ItemSpecific.S90000327", Npc, exp_boost(16012800, 16012800, 50, 30, false));

/// Job EXP Boost Light (90000328), item use: +50 % job EXP for 30 minutes.
pub const JOB_EXP_BOOST_LIGHT: EventDef =
    event_def(90000328, "Script.ItemSpecific.S90000328", EventKind::Npc, job_exp_boost_light);

fn job_exp_boost_light(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| boost::ExpBoost::job_active(pc, lumeris_map_core::partner::now()))? {
            return ctx.say_t(0, JOB_EXP_BUSY, "");
        }
        // security: the item is taken before the boost starts, and the take fails without one
        ctx.take_item(16012900, 1)?;
        ctx.give_job_exp_boost(16012900, 50, 30)
    })
}

// ---- Emergency summons --------------------------------------------------------------------------------------------

/// Knight Order Emergency Summon - Party (90000240), item use: pulls the party to its leader.
pub const SUMMON_KNIGHT_PARTY: EventDef =
    base_event!(90000240, "Script.ItemSpecific.S90000240", Item, bases::summon_party(16004902, false));
/// Knight Order Emergency Summon - Ring (90000242), item use: pulls the ring to its master.
pub const SUMMON_KNIGHT_RING: EventDef =
    base_event!(90000242, "Script.ItemSpecific.S90000242", Item, bases::summon_ring(16004952, false));
/// Siege Emergency Summons - Party (90000244), item use: pulls the party members on the same map to the leader.
pub const SUMMON_SIEGE_PARTY: EventDef =
    base_event!(90000244, "Script.ItemSpecific.S90000244", Item, bases::summon_party(16005002, true));
/// Siege Emergency Summons - Ring (90000246), item use: pulls the ring members on the same map to the master.
pub const SUMMON_SIEGE_RING: EventDef =
    base_event!(90000246, "Script.ItemSpecific.S90000246", Item, bases::summon_ring(16005052, true));

// ---- Hair colours -------------------------------------------------------------------------------------------------

/// Dyes the hair `color`, using up `item` first.
async fn dye(ctx: &mut ScriptCtx, item: u32, color: u8) -> ScriptResult {
    // security: the dye is not consumed by the item use, so it is taken here before the colour changes, and the
    // take fails without one
    ctx.take_item(item, 1)?;
    ctx.set_hair_color(color)
}

/// Cherry Red Hair Color (11000416), item use: dyes the hair colour 1.
pub const HAIR_CHERRY_RED: EventDef = base_event!(11000416, HAIR_COLOR, Item, dye(10031301, 1));
/// Jade Purple Hair Color (11000417), item use: dyes the hair colour 2.
pub const HAIR_PURPLE: EventDef = base_event!(11000417, HAIR_COLOR, Item, dye(10031302, 2));
/// Blue Hair Color (11000418), item use: dyes the hair colour 3.
pub const HAIR_BLUE: EventDef = base_event!(11000418, HAIR_COLOR, Item, dye(10031303, 3));
/// Ice Blue Hair Color (11000419), item use: dyes the hair colour 4.
pub const HAIR_ICE_BLUE: EventDef = base_event!(11000419, HAIR_COLOR, Item, dye(10031304, 4));
/// Green Hair Color (11000420), item use: dyes the hair colour 5.
pub const HAIR_GREEN: EventDef = base_event!(11000420, HAIR_COLOR, Item, dye(10031305, 5));
/// Light Green Hair Color (11000421), item use: dyes the hair colour 6.
pub const HAIR_TEAL: EventDef = base_event!(11000421, HAIR_COLOR, Item, dye(10031306, 6));
/// Candy Yellow Hair Color (11000422), item use: dyes the hair colour 7.
pub const HAIR_YELLOW: EventDef = base_event!(11000422, HAIR_COLOR, Item, dye(10031307, 7));
/// Orange Hair Color (11000423), item use: dyes the hair colour 8.
pub const HAIR_ORANGE: EventDef = base_event!(11000423, HAIR_COLOR, Item, dye(10031308, 8));
/// Matt Black Hair Color (11000424), item use: dyes the hair colour 9.
pub const HAIR_PURE_BLACK: EventDef = base_event!(11000424, HAIR_COLOR, Item, dye(10031309, 9));
/// Light Grey Hair Color (11000425), item use: dyes the hair colour 10.
pub const HAIR_GREY_BLACK: EventDef = base_event!(11000425, HAIR_COLOR, Item, dye(10031310, 10));
/// Silver Hair Color (11000426), item use: dyes the hair colour 11.
pub const HAIR_SHINY: EventDef = base_event!(11000426, HAIR_COLOR, Item, dye(10031311, 11));
/// Pearl White Hair Color (11000427), item use: dyes the hair colour 12.
pub const HAIR_SILVER: EventDef = base_event!(11000427, HAIR_COLOR, Item, dye(10031312, 12));
/// Honey Beige Hair Color (11000439), item use: dyes the hair colour 50.
pub const HAIR_EMIL_LIGHT: EventDef = base_event!(11000439, HAIR_COLOR, Item, dye(10031313, 50));
/// Cocoa Brown Hair Color (11000440), item use: dyes the hair colour 51.
pub const HAIR_EMIL_MEDIUM: EventDef = base_event!(11000440, HAIR_COLOR, Item, dye(10031314, 51));
/// Deep Brown Hair Color (11000441), item use: dyes the hair colour 52.
pub const HAIR_EMIL_DARK: EventDef = base_event!(11000441, HAIR_COLOR, Item, dye(10031315, 52));
/// White Gold Hair Color (11000442), item use: dyes the hair colour 60.
pub const HAIR_TANIA_LIGHT: EventDef = base_event!(11000442, HAIR_COLOR, Item, dye(10031316, 60));
/// Platinum Blond Hair Color (11000443), item use: dyes the hair colour 61.
pub const HAIR_TANIA_MEDIUM: EventDef = base_event!(11000443, HAIR_COLOR, Item, dye(10031317, 61));
/// Champagne Gold Color (11000444), item use: dyes the hair colour 62.
pub const HAIR_TANIA_DARK: EventDef = base_event!(11000444, HAIR_COLOR, Item, dye(10031318, 62));
/// Light Dominion Hair Color (11000445), item use: dyes the hair colour 70.
pub const HAIR_DOMINION_LIGHT: EventDef = base_event!(11000445, HAIR_COLOR, Item, dye(10031319, 70));
/// Medium Dominion Hair Color (11000446), item use: dyes the hair colour 71.
pub const HAIR_DOMINION_MEDIUM: EventDef = base_event!(11000446, HAIR_COLOR, Item, dye(10031320, 71));
/// Dark Dominion Hair Color (11000447), item use: dyes the hair colour 72.
pub const HAIR_DOMINION_DARK: EventDef = base_event!(11000447, HAIR_COLOR, Item, dye(10031321, 72));
/// Autumn Hair Color (90000052), item use: dyes the hair colour 18.
pub const HAIR_AUTUMN: EventDef = base_event!(90000052, HAIR_COLOR, Item, dye(10031322, 18));
/// Winter Hair Color (90000053), item use: dyes the hair colour 19.
pub const HAIR_WINTER: EventDef = base_event!(90000053, HAIR_COLOR, Item, dye(10031323, 19));
/// Spring Hair Color (90000054), item use: dyes the hair colour 20.
pub const HAIR_SPRING: EventDef = base_event!(90000054, HAIR_COLOR, Item, dye(10031326, 20));
/// Summer Hair Color (90000055), item use: dyes the hair colour 21.
pub const HAIR_SUMMER: EventDef = base_event!(90000055, HAIR_COLOR, Item, dye(10031325, 21));

/// Hair Color: Cherry Red (90000553), item use: dyes the hair colour 1.
pub const RE_HAIR_CHERRY_RED: EventDef = base_event!(90000553, RECOVERED_HAIR_COLOR, Item, dye(10031334, 1));
/// Hair Color: Jade Purple (90000554), item use: dyes the hair colour 2.
pub const RE_HAIR_JADE_PURPLE: EventDef = base_event!(90000554, RECOVERED_HAIR_COLOR, Item, dye(10031335, 2));
/// Hair Color: Blue (90000555), item use: dyes the hair colour 3.
pub const RE_HAIR_BLUE: EventDef = base_event!(90000555, RECOVERED_HAIR_COLOR, Item, dye(10031336, 3));
/// Hair Color: Ice Blue (90000556), item use: dyes the hair colour 4.
pub const RE_HAIR_ICE_BLUE: EventDef = base_event!(90000556, RECOVERED_HAIR_COLOR, Item, dye(10031337, 4));
/// Hair Color: Green (90000557), item use: dyes the hair colour 5.
pub const RE_HAIR_GREEN: EventDef = base_event!(90000557, RECOVERED_HAIR_COLOR, Item, dye(10031338, 5));
/// Hair Color: Light Green (90000558), item use: dyes the hair colour 6.
pub const RE_HAIR_LIGHT_GREEN: EventDef = base_event!(90000558, RECOVERED_HAIR_COLOR, Item, dye(10031339, 6));
/// Hair Color: Candy Yellow (90000559), item use: dyes the hair colour 7.
pub const RE_HAIR_CANDY_YELLOW: EventDef = base_event!(90000559, RECOVERED_HAIR_COLOR, Item, dye(10031340, 7));
/// Hair Color: Orange (90000560), item use: dyes the hair colour 8.
pub const RE_HAIR_ORANGE: EventDef = base_event!(90000560, RECOVERED_HAIR_COLOR, Item, dye(10031341, 8));
/// Hair Color: Matte Black (90000561), item use: dyes the hair colour 9.
pub const RE_HAIR_MATTE_BLACK: EventDef = base_event!(90000561, RECOVERED_HAIR_COLOR, Item, dye(10031342, 9));
/// Hair Color: Dull Gray (90000562), item use: dyes the hair colour 10.
pub const RE_HAIR_DULL_GRAY: EventDef = base_event!(90000562, RECOVERED_HAIR_COLOR, Item, dye(10031343, 10));
/// Hair Color: Silver (90000563), item use: dyes the hair colour 12.
pub const RE_HAIR_SILVER: EventDef = base_event!(90000563, RECOVERED_HAIR_COLOR, Item, dye(10031344, 12));
/// Hair Color: Moist Silver (90000564), item use: dyes the hair colour 11.
pub const RE_HAIR_MOIST_SILVER: EventDef = base_event!(90000564, RECOVERED_HAIR_COLOR, Item, dye(10031345, 11));
/// Hair Color: Emil Light (90000565), item use: dyes the hair colour 50.
pub const RE_HAIR_EMIL_LIGHT: EventDef = base_event!(90000565, RECOVERED_HAIR_COLOR, Item, dye(10031346, 50));
/// Hair Color: Emil Middle (90000566), item use: dyes the hair colour 51.
pub const RE_HAIR_EMIL_MIDDLE: EventDef = base_event!(90000566, RECOVERED_HAIR_COLOR, Item, dye(10031347, 51));
/// Hair Color: Emil Heavy (90000567), item use: dyes the hair colour 52.
pub const RE_HAIR_EMIL_HEAVY: EventDef = base_event!(90000567, RECOVERED_HAIR_COLOR, Item, dye(10031348, 52));
/// Hair Color: Titania Light (90000568), item use: dyes the hair colour 60.
pub const RE_HAIR_TITANIA_LIGHT: EventDef = base_event!(90000568, RECOVERED_HAIR_COLOR, Item, dye(10031349, 60));
/// Hair Color: Titania Middle (90000569), item use: dyes the hair colour 61.
pub const RE_HAIR_TITANIA_MIDDLE: EventDef = base_event!(90000569, RECOVERED_HAIR_COLOR, Item, dye(10031350, 61));
/// Hair Color: Titania Heavy (90000570), item use: dyes the hair colour 62.
pub const RE_HAIR_TITANIA_HEAVY: EventDef = base_event!(90000570, RECOVERED_HAIR_COLOR, Item, dye(10031351, 62));
/// Hair Color: Dominion Light (90000571), item use: dyes the hair colour 70.
pub const RE_HAIR_DOMINION_LIGHT: EventDef = base_event!(90000571, RECOVERED_HAIR_COLOR, Item, dye(10031352, 70));
/// Hair Color: Dominion Middle (90000572), item use: dyes the hair colour 71.
pub const RE_HAIR_DOMINION_MIDDLE: EventDef = base_event!(90000572, RECOVERED_HAIR_COLOR, Item, dye(10031353, 71));
/// Hair Color: Dominion Heavy (90000573), item use: dyes the hair colour 72.
pub const RE_HAIR_DOMINION_HEAVY: EventDef = base_event!(90000573, RECOVERED_HAIR_COLOR, Item, dye(10031354, 72));
/// Hair Color: Autumn (90000574), item use: dyes the hair colour 18.
pub const RE_HAIR_AUTUMN: EventDef = base_event!(90000574, RECOVERED_HAIR_COLOR, Item, dye(10031355, 18));
/// Hair Color: Winter (90000575), item use: dyes the hair colour 19.
pub const RE_HAIR_WINTER: EventDef = base_event!(90000575, RECOVERED_HAIR_COLOR, Item, dye(10031356, 19));
/// Hair Color: Summer (90000576), item use: dyes the hair colour 21.
pub const RE_HAIR_SUMMER: EventDef = base_event!(90000576, RECOVERED_HAIR_COLOR, Item, dye(10031357, 21));
/// Hair Color: Spring (90000577), item use: dyes the hair colour 20.
pub const RE_HAIR_SPRING: EventDef = base_event!(90000577, RECOVERED_HAIR_COLOR, Item, dye(10031358, 20));
/// Hair Color: Pale Gold (90000578), item use: dyes the hair colour 22.
pub const RE_HAIR_PALE_GOLD: EventDef = base_event!(90000578, RECOVERED_HAIR_COLOR, Item, dye(10031359, 22));
/// Hair Color: Ceramic White (90000579), item use: dyes the hair colour 80.
pub const RE_HAIR_CERAMIC_WHITE: EventDef = base_event!(90000579, RECOVERED_HAIR_COLOR, Item, dye(10031360, 80));
/// Hair Color: Dark Blue (90000580), item use: dyes the hair colour 81.
pub const RE_HAIR_DARK_BLUE: EventDef = base_event!(90000580, RECOVERED_HAIR_COLOR, Item, dye(10031361, 81));
/// Hair Color: Light Violet (90000581), item use: dyes the hair colour 82.
pub const RE_HAIR_LIGHT_VIOLET: EventDef = base_event!(90000581, RECOVERED_HAIR_COLOR, Item, dye(10031362, 82));
/// Hair Color: Metallic Pink (90000582), item use: dyes the hair colour 23.
pub const RE_HAIR_METALLIC_PINK: EventDef = base_event!(90000582, RECOVERED_HAIR_COLOR, Item, dye(10031363, 23));

pub static EVENTS: &[EventDef] = &[
    SPACE_TIME_KEY_USE,
    WINGS_OF_FLAME,
    MERMAIDS_TEAR,
    HEART_FRAGMENT,
    SALAMANDER_HEART,
    BRUTE_ORB,
    STATUS_RESET_USE,
    SKILL_RESET_USE,
    UNKNOWN_WHISKER,
    HAIR_CARE_PRODUCT,
    MULTI_SHOT_ARROW,
    SELF_MADE_MULTI_SHOT_ARROW,
    STEEL_ARROW_BUNDLE,
    MAGAZINE_LIVE,
    MAGAZINE_DRUG,
    GIANT_MAGAZINE_LIVE,
    GIANT_MAGAZINE_DRUG,
    FLYING_SAIL_CATALOG,
    FOUR_LEAF_CLOVER_CANDY,
    FOUR_LEAF_CLOVER_BEAN,
    HEARTFUL_COTTON_CANDY,
    CRYSTAL_BOX,
    DEM_SKILL_BOX_ZWEI,
    DEM_SKILL_BOX_FEAR,
    DEM_SKILL_BOX_FUNFU,
    DEM_SKILL_BOX_ZEX,
    EP_BOOST_60M,
    EP_BOOST_30D,
    EP_DOUBLE_UP_30D,
    EP_DOUBLE_UP_1H,
    EX_STAT_10,
    EX_STAT_20,
    EX_STAT_25,
    EX_SKILL,
    EXP_BOOST_50,
    EXP_BOOST_50_30D,
    EXP_BOOST_100,
    EXP_BOOST_H150,
    EXP_BOOST_BEGINNER,
    EXP_BOOST_10M,
    EXP_BOOST_LIGHT,
    JOB_EXP_BOOST_LIGHT,
    SUMMON_KNIGHT_PARTY,
    SUMMON_KNIGHT_RING,
    SUMMON_SIEGE_PARTY,
    SUMMON_SIEGE_RING,
    HAIR_CHERRY_RED,
    HAIR_PURPLE,
    HAIR_BLUE,
    HAIR_ICE_BLUE,
    HAIR_GREEN,
    HAIR_TEAL,
    HAIR_YELLOW,
    HAIR_ORANGE,
    HAIR_PURE_BLACK,
    HAIR_GREY_BLACK,
    HAIR_SHINY,
    HAIR_SILVER,
    HAIR_EMIL_LIGHT,
    HAIR_EMIL_MEDIUM,
    HAIR_EMIL_DARK,
    HAIR_TANIA_LIGHT,
    HAIR_TANIA_MEDIUM,
    HAIR_TANIA_DARK,
    HAIR_DOMINION_LIGHT,
    HAIR_DOMINION_MEDIUM,
    HAIR_DOMINION_DARK,
    HAIR_AUTUMN,
    HAIR_WINTER,
    HAIR_SPRING,
    HAIR_SUMMER,
    RE_HAIR_CHERRY_RED,
    RE_HAIR_JADE_PURPLE,
    RE_HAIR_BLUE,
    RE_HAIR_ICE_BLUE,
    RE_HAIR_GREEN,
    RE_HAIR_LIGHT_GREEN,
    RE_HAIR_CANDY_YELLOW,
    RE_HAIR_ORANGE,
    RE_HAIR_MATTE_BLACK,
    RE_HAIR_DULL_GRAY,
    RE_HAIR_SILVER,
    RE_HAIR_MOIST_SILVER,
    RE_HAIR_EMIL_LIGHT,
    RE_HAIR_EMIL_MIDDLE,
    RE_HAIR_EMIL_HEAVY,
    RE_HAIR_TITANIA_LIGHT,
    RE_HAIR_TITANIA_MIDDLE,
    RE_HAIR_TITANIA_HEAVY,
    RE_HAIR_DOMINION_LIGHT,
    RE_HAIR_DOMINION_MIDDLE,
    RE_HAIR_DOMINION_HEAVY,
    RE_HAIR_AUTUMN,
    RE_HAIR_WINTER,
    RE_HAIR_SUMMER,
    RE_HAIR_SPRING,
    RE_HAIR_PALE_GOLD,
    RE_HAIR_CERAMIC_WHITE,
    RE_HAIR_DARK_BLUE,
    RE_HAIR_LIGHT_VIOLET,
    RE_HAIR_METALLIC_PINK,
];
