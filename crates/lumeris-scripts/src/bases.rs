//! Shared NPC and item behaviours that many events reuse. An event with only its own id uses a `const fn` here
//! (`rokuhime(id, name)`); an event with its own arguments uses [`base_event!`] with one
//! of the async helpers (`base_event!(90002017, "...", Npc, bases::open_chip_box(16011000, &POOL))`).

pub use futures::future::BoxFuture;
pub use lumeris_map_core::script::registry::{EventKind, event_def};
pub use lumeris_map_core::script::{EventDef, QuestTexts, ScriptCtx, ScriptError, ScriptResult};

use lumeris_db::global::{PcRace, pos_x8to16, pos_x16to8, pos_y8to16, pos_y16to8};
use lumeris_db::map::MapFlags;
use lumeris_db::quest::Quest;
use lumeris_map_core::content::{daily_dungeon, dungeon};
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::World;

use crate::flags::World_01;

/// An event whose body is one call of an async helper with fixed arguments: `base_event!(id, name, Kind,
/// path::helper(a, b))` runs `path::helper(ctx, a, b)` as an `EventKind::Kind` event. Reference arguments must be
/// `'static` (consts, statics or literals).
#[macro_export]
macro_rules! base_event {
    ($id:expr, $name:expr, $kind:ident, $($f:ident)::+ ( $($arg:expr),* $(,)? )) => {{
        fn on_event(
            ctx: &mut $crate::bases::ScriptCtx,
        ) -> $crate::bases::BoxFuture<'_, $crate::bases::ScriptResult> {
            Box::pin($($f)::+(ctx, $($arg),*))
        }
        $crate::bases::event_def($id, $name, $crate::bases::EventKind::$kind, on_event)
    }};
}

fn is_dem(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| pc.race == PcRace::Dem)
}

/// Whether `map` is a live instance created by character `char_id`.
pub fn instance_of(w: &World, map: i32, char_id: lumeris_db::ids::CharId) -> bool {
    u32::try_from(map)
        .ok()
        .and_then(|id| w.maps.get(&id))
        .and_then(|m| m.inst.as_ref())
        .is_some_and(|i| i.creator == Some(char_id))
}

/// Recycle Device: the trip back from the Secret Place to the stored return point, or to the Attraction Zone
/// (31301000) when there is none. The stored point is cleared.
pub fn recycle_return(ctx: &mut ScriptCtx) -> ScriptResult {
    let (ret_map, x, y) =
        ctx.pc_mut(|pc| (pc.c_int["Recycle_RetMap"], pc.c_int["Recycle_RetX"], pc.c_int["Recycle_RetY"]))?;
    // security: a stored instance that is gone or belongs to someone else is never a return point
    let usable = ctx.with(|w, h| {
        let me = w.pc(h.pc).map(|p| p.char_id).ok();
        let Ok(id) = u32::try_from(ret_map) else { return false };
        match w.maps.get(&id) {
            Some(m) if m.inst.is_some() => me.is_some_and(|c| instance_of(w, ret_map, c)),
            Some(_) => true,
            None => lumeris_db::data::gd().maps.get(id).is_some(),
        }
    })?;
    ctx.pc_mut(|pc| pc.c_int["Recycle_RetMap"] = 0)?;
    if usable { ctx.warp_pos(ret_map as u32, x as i16, y as i16) } else { ctx.warp(31301000, 16, 62) }
}

/// Whether `map` is a live instance created by the PC.
pub fn owns_instance(ctx: &mut ScriptCtx, map: i32) -> Result<bool, ScriptError> {
    ctx.with(|w, h| w.pc(h.pc).is_ok_and(|p| instance_of(w, map, p.char_id)))
}

/// Creates a private instance of `template` (exit: `exit_map` at tile `(x, y)`) and stores its id in the PC's
/// `c_int[key]`, which keeps one instance per key and PC.
pub fn renew_instance(ctx: &mut ScriptCtx, key: &str, template: i32, exit_map: u32, x: u8, y: u8) -> Result<i32, ScriptError> {
    let old = ctx.pc_mut(|pc| pc.c_int[key])?;
    // security: the PC's previous instance under `key` is deleted first, so repeated visits never use up the
    // template's id range; a stale id the PC does not own is left alone
    if owns_instance(ctx, old)? {
        ctx.delete_map_instance(old)?;
    }
    let map = ctx.create_map_instance_basic(template, exit_map, x, y, false)?;
    ctx.pc_mut(|pc| pc.c_int[key] = map)?;
    Ok(map)
}

/// `n` ids from `base` in steps of 100: `base`, `base + 100`, ...
pub const fn stat_pool<const N: usize>(base: u32) -> [u32; N] {
    let mut a = [0; N];
    let mut i = 0;
    while i < N {
        a[i] = base + (i as u32) * 100;
        i += 1;
    }
    a
}

/// `a` followed by `b`; `N` is their summed length.
pub const fn combine<const N: usize>(a: &[u32], b: &[u32]) -> [u32; N] {
    assert!(a.len() + b.len() == N, "combine: N is not the summed length");
    let mut r = [0; N];
    let mut i = 0;
    while i < a.len() {
        r[i] = a[i];
        i += 1;
    }
    while i < N {
        r[i] = b[i - a.len()];
        i += 1;
    }
    r
}

/// One entry of `pool`, drawn uniformly (`random` is inclusive at both ends).
fn pick(ctx: &mut ScriptCtx, pool: &[u32]) -> Result<u32, ScriptError> {
    let i = ctx.random(0, pool.len() as i32 - 1)?;
    Ok(pool[usize::try_from(i).unwrap_or(0).min(pool.len() - 1)])
}

// ---- Rokuhime: party hunting quest counter ----------------------------------------------------------------------

/// Rokuhime (Liu Ji): the first talk explains the party hunting quests, later talks open quest group 19.
pub const fn rokuhime(id: u32, name: &'static str) -> EventDef {
    EventDef {
        texts: QuestTexts {
            quest_failed: "Why did it take so long?!$R;I'm tired of waiting$R;$RThis quest has failed!$R;",
            not_enough_quest_point: "I cannot accept any quests right now",
            least_quest_point: 1,
            got_normal_quest: "When items are too heavy to carry all at once,$R;carry them in batches$R$P;The quests available here are$R;subjugation quests on a 'party' basis$R;$RAs long as you and your party members take the same quest,$R;the number of monsters hunted will be counted together. Nice, right?$R;",
            quest_completed: "Hehe...$R;I'm so glad to have your help$R;$RPlease accept this reward$R;",
            already_has_quest: "What? You're going to give up halfway?",
            quest_canceled: "......",
            ..QuestTexts::DEFAULT
        },
        on_quest_update: Some(rokuhime_quest_update),
        ..event_def(id, name, EventKind::Npc, rokuhime_talk)
    }
}

/// A quest update resets the first talk, so the next talk explains the quests again.
fn rokuhime_quest_update<'a>(ctx: &'a mut ScriptCtx, _q: &'a Quest) -> BoxFuture<'a, ScriptResult> {
    Box::pin(async move { ctx.pc_mut(|pc| pc.c_mask.set_flag(World_01::TalkedToRokuki, false)) })
}

fn rokuhime_talk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let first = ctx.pc_mut(|pc| {
            let first = !pc.c_mask.test_flag(World_01::TalkedToRokuki);
            if first {
                pc.c_mask.set_flag(World_01::TalkedToRokuki, true);
            }
            first
        })?;
        if !first {
            return ctx.handle_quest(19).await;
        }
        ctx.say_t(131, "I really like the number 6!$R;$R6 people, 6 gold coins...$R;and...$R;$PIf you complete the quest perfectly,$R;I'll give you a reward!$R;$RBut having you hunt 666 monsters now$R;might not be easy for you, right?$R;$PHowever, I'm not unreasonable.$R;If you cooperate with party members,$R;I will also acknowledge the quest as complete.$R;$RAs long as you and your party take the same quest,$R;the number of monsters hunted will be counted together.$R;How about it, sounds good?$R;$PWould you like to take on a quest?$R;", "Liu Ji")
    })
}

// ---- DEM Researcher: parts customization and chip shop ----------------------------------------------------------

/// DEM Researcher: DEM PCs open the parts window or the chip shop; others get a greeting.
pub const fn dem_researcher(id: u32, name: &'static str) -> EventDef {
    event_def(id, name, EventKind::Npc, dem_researcher_talk)
}

fn dem_researcher_talk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !is_dem(ctx)? {
            return ctx.say_t(131, "I'm a DEM Researcher.$R;$RI'm studying the DEM that$R;appeared in this world,$R;but I have nothing for you right now.$R;", "DEM Researcher");
        }
        ctx.say_t(131, "Welcome to the$R;Customization Branch Office.$R;$RIt's small compared to$R;the main customization room,$R;but you can adjust your parts$R;and buy chips here.$R;$RWhat would you like to do?$R;", "DEM Researcher")?;
        match ctx.select("Customization Branch Office", "", &["Customize Parts", "Buy Chips", "Nothing"]).await? {
            1 => ctx.dem_parts().await,
            2 => ctx.dem_chip_shop().await,
            _ => Ok(()),
        }
    })
}

// ---- WRP ranking board ------------------------------------------------------------------------------------------

/// The client window id of the WRP ranking.
const UI_WRP_RANKING: u32 = 23;

/// WRP ranking board: opens the WRP ranking window.
pub const fn wrp_ranking(id: u32, name: &'static str) -> EventDef {
    event_def(id, name, EventKind::Npc, wrp_ranking_show)
}

fn wrp_ranking_show(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.show_ui(UI_WRP_RANKING) })
}

// ---- ecoin counter ----------------------------------------------------------------------------------------------

/// ecoin counter of the ECO Town attraction zone: buys ecoin for gold (1 ecoin = 100 gold), bank deposit and
/// withdrawal.
pub const fn ecoin_counter(id: u32, name: &'static str) -> EventDef {
    event_def(id, name, EventKind::Npc, ecoin_counter_talk)
}

fn ecoin_counter_talk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let opts = ["No need", "Buy 'ecoin'", "Deposit to bank", "Withdraw from bank"];
        match ctx.select("Is there something you'd like to inquire about?", "", &opts).await? {
            2 => buy_ecoin(ctx).await?,
            3 => ctx.bank(true).await?,
            4 => ctx.bank(false).await?,
            _ => {}
        }
        ctx.say_npc_t(11001724, 131, "Then please continue$R;enjoying ECO City!$R;", "ecoin counter")
    })
}

async fn buy_ecoin(ctx: &mut ScriptCtx) -> ScriptResult {
    let (name, ecoin) = ctx.pc_mut(|pc| (pc.name.clone(), pc.ecoin()))?;
    ctx.say_t(131, &format!("$CR {name} $CDYou currently have$R;$CR{ecoin} $CDecoin.$R;"), "ecoin counter")?;
    ctx.say_t(131, "ecoin exchange cannot exceed 999999$R;Otherwise the exchange cannot be made.$R;$R$CR1$CD ecoin costs$CR100$CD gold$R;How many would you like to purchase?$R;", "ecoin counter")?;
    // input type 2: the bank number box
    let temp = ctx.input_box("Enter the amount to purchase", 2).await?;
    if temp.is_empty() {
        return Ok(());
    }
    // parsed as u32: bad input ends the script with an error
    let ecop: u32 = temp.trim().parse().map_err(|_| ScriptError::Msg("not a number".into()))?;
    ctx.say_t(131, &format!("Purchasing {temp} ecoin$R;will cost $CR{temp}00$CD gold.$R;"), "ecoin counter")?;
    if ctx.select("What would you like to do?", "", &["Purchase", "Cancel"]).await? != 1 {
        return Ok(());
    }
    // security: the price is computed in i64, so a large amount cannot wrap to a small price, and the gold is read in
    // the same step that takes it
    let cost = i64::from(ecop) * 100;
    let paid = ctx.pc_mut(|pc| {
        if pc.gold() < cost {
            return false;
        }
        pc.set_gold(pc.gold() - cost);
        pc.set_ecoin(pc.ecoin().saturating_add(ecop));
        true
    })?;
    if paid {
        ctx.say_t(131, &format!("Purchased$R;$CR{temp}$CD ecoin.$R;"), "ecoin counter")
    } else {
        ctx.say_t(131, "Not enough money...$R;", "ecoin counter")
    }
}

// ---- Daily dungeon master ---------------------------------------------------------------------------------------

/// Dungeon Master inside a dungeon: a normal dungeon offers the way out; a daily dungeon grants the daily reward
/// after the boss kill, then sends the PC out and closes the dungeon.
pub const fn daily_dungeon_master(id: u32, name: &'static str) -> EventDef {
    event_def(id, name, EventKind::Npc, daily_dungeon_master_talk)
}

/// What the Dungeon Master sees: the PC's dungeon, whether it is daily, the boss state and the exit cell.
struct DungeonHere {
    id: u32,
    daily: bool,
    boss_defeated: bool,
    exit: (u32, u8, u8),
}

fn dungeon_here(w: &World, pc: lumeris_db::ids::ActorKey) -> Option<DungeonHere> {
    let p = w.pc(pc).ok()?;
    if !dungeon::is_dungeon(w, p.map_id) {
        return None;
    }
    let d = w.content.dungeon.dungeons.get(&p.dungeon_id)?;
    // security: the PC stands on a piece of its own dungeon, so another dungeon's master grants nothing
    if !d.map_ids().contains(&p.map_id) {
        return None;
    }
    let inst = w.maps.get(&p.map_id).and_then(|m| m.inst.as_ref());
    let exit = inst.map_or((0, 0, 0), |i| (i.exit_map, i.exit_x, i.exit_y));
    Some(DungeonHere { id: d.id, daily: d.daily.is_some(), boss_defeated: d.boss_defeated, exit })
}

fn daily_dungeon_master_talk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let Some(here) = ctx.with(|w, h| dungeon_here(w, h.pc))? else {
            return ctx.say_t(0, "There is nothing to do here.", "");
        };
        let (map, x, y) = here.exit;
        if !here.daily {
            if ctx.select("Leave the dungeon?", "", &["Leave", "Stay"]).await? == 1 {
                ctx.warp(map, x, y)?;
            }
            return Ok(());
        }
        if !here.boss_defeated {
            return ctx.say_t(0, "Defeat the boss first, then come talk to me.", "Dungeon Master");
        }
        ctx.with(|w, h| {
            let Some(run) = w.content.dungeon.dungeons.get_mut(&here.id).and_then(|d| d.daily.as_mut()) else { return };
            // the reward is granted once per run
            if run.rewarded {
                return;
            }
            run.rewarded = true;
            let (kind, first) = (run.kind, run.first_clear);
            daily_dungeon::grant_rewards(w, h.pc, kind, first);
        })?;
        ctx.say_t(0, "Well done! Here is your reward.$RCome back tomorrow for more.", "Dungeon Master")?;
        ctx.warp(map, x, y)?;
        ctx.with(|w, _| dungeon::destroy(w, here.id, dungeon::DestroyType::TimeOver))
    })
}

// ---- DEM chip boxes ---------------------------------------------------------------------------------------------

/// DEM chip box (`Npc` kind): a DEM PC holding `box_item` trades it for one random chip of `pool`. The stat chip boxes
/// (16011000-16011500) cannot be brought into the World Tournament maps (official demchip.html), so they do not open
/// there.
pub async fn open_chip_box(ctx: &mut ScriptCtx, box_item: u32, pool: &'static [u32]) -> ScriptResult {
    if !is_dem(ctx)? {
        return ctx.say_t(131, "This box can only be opened by DEM characters.", "");
    }
    let stat_box = (16011000..=16011500).contains(&box_item);
    if stat_box && ctx.pc_mut(|pc| lumeris_map_core::item::is_world_tournament_map(pc.map_id))? {
        // guess: the refusal text
        return ctx.say_t(131, "This box cannot be used in the World Tournament area.", "");
    }
    if ctx.count_item(box_item)? <= 0 {
        return Ok(());
    }
    let chip = pick(ctx, pool)?;
    // security: box and chip change hands in one step; a full bag keeps the box
    ctx.exchange(&[(box_item, 1)], &[(chip, 1)])?;
    Ok(())
}

// ---- DEM skill boxes --------------------------------------------------------------------------------------------

/// DEM skill box (`Npc` kind): a DEM PC holding `box_item` picks one of `names` (plus "Cancel") and trades the box for
/// the chip of the same index in `chips`.
pub async fn dem_skill_box(
    ctx: &mut ScriptCtx,
    box_item: u32,
    title: &'static str,
    names: &'static [&'static str],
    chips: &'static [u32],
) -> ScriptResult {
    if !is_dem(ctx)? {
        return ctx.say_t(131, "This box can only be used by DEM characters.", "");
    }
    if ctx.count_item(box_item)? <= 0 {
        return Ok(());
    }
    let mut opts = names.to_vec();
    opts.push("Cancel");
    let choice = usize::from(ctx.select(title, "DEM Skill Box", &opts).await?);
    if choice < 1 || choice > chips.len() {
        return Ok(());
    }
    // security: the box is checked again after the menu, and box and chip change hands in one step
    ctx.exchange(&[(box_item, 1)], &[(chips[choice - 1], 1)])?;
    Ok(())
}

// ---- Skill card boxes -------------------------------------------------------------------------------------------

/// Skill Scroll items a skill card box draws from.
pub const SKILL_SCROLLS: [u32; 18] = [
    20050088, 20050089, 20050090, 20050091, 20050092, 20050093, 20050094, 20050095, 20050096, 20050097, 20050098,
    20050099, 20050100, 20050101, 20050102, 20050103, 20050104, 20050105,
];

/// Skill card box (`Npc` kind): takes `box_item`, then gives `count` random [`SKILL_SCROLLS`], one at a time.
pub async fn skill_card_box(ctx: &mut ScriptCtx, box_item: u32, count: u32) -> ScriptResult {
    if ctx.count_item(box_item)? <= 0 {
        return Ok(());
    }
    ctx.take_item(box_item, 1)?;
    for _ in 0..count {
        let scroll = pick(ctx, &SKILL_SCROLLS)?;
        ctx.give_item(scroll, 1, 0, 0)?;
    }
    Ok(())
}

// ---- Partner exchange items -------------------------------------------------------------------------------------

/// Partner gacha (`Npc` kind): trades `item` for one random partner of `pool`.
pub async fn random_partner(ctx: &mut ScriptCtx, item: u32, pool: &'static [u32]) -> ScriptResult {
    if ctx.count_item(item)? <= 0 {
        return Ok(());
    }
    let partner = pick(ctx, pool)?;
    // security: item and partner change hands in one step; a full bag keeps the item
    ctx.exchange(&[(item, 1)], &[(partner, 1)])?;
    Ok(())
}

/// Two-tier partner gacha (`Npc` kind): `rare_percent` % draws from `rare`, the rest from `common`, then one random
/// partner of that tier is traded for `item`.
pub async fn weighted_partner(
    ctx: &mut ScriptCtx,
    item: u32,
    common: &'static [u32],
    rare: &'static [u32],
    rare_percent: i32,
) -> ScriptResult {
    if ctx.count_item(item)? <= 0 {
        return Ok(());
    }
    let tier = if ctx.random(0, 99)? < rare_percent { rare } else { common };
    let partner = pick(ctx, tier)?;
    // security: item and partner change hands in one step; a full bag keeps the item
    ctx.exchange(&[(item, 1)], &[(partner, 1)])?;
    Ok(())
}

// ---- Emergency summons ------------------------------------------------------------------------------------------

/// Emergency summon of the party (`Item` kind): the party leader holding `item` pulls every online member (only those
/// on the leader's map when `same_map_only`) to the leader's cell, then the item is used up.
pub async fn summon_party(ctx: &mut ScriptCtx, item: u32, same_map_only: bool) -> ScriptResult {
    summon(ctx, item, same_map_only, false).await
}

/// Emergency summon of the ring (`Item` kind): as [`summon_party`] for the ring master and the ring members.
pub async fn summon_ring(ctx: &mut ScriptCtx, item: u32, same_map_only: bool) -> ScriptResult {
    summon(ctx, item, same_map_only, true).await
}

/// The online members of the PC's party or ring (without the PC), or `None` when the PC does not lead one.
fn led_members(w: &World, pc: lumeris_db::ids::ActorKey, ring: bool) -> Option<Vec<lumeris_db::ids::ActorKey>> {
    let p = w.pc(pc).ok()?;
    let me = p.char_id;
    let chars: Vec<_> = if ring {
        let r = w.social.rings.get(&p.ring_id?)?;
        if r.leader != me {
            return None;
        }
        r.members.values().map(|m| m.char_id).collect()
    } else {
        let party = w.social.parties.get(&p.party_id?)?;
        if party.leader != me {
            return None;
        }
        party.members.values().map(|m| m.char_id).collect()
    };
    let online = chars.into_iter().filter_map(|c| lumeris_map_core::social::find_client(w, c).map(|(_, k)| k));
    Some(online.filter(|&k| k != pc).collect())
}

async fn summon(ctx: &mut ScriptCtx, item: u32, same_map_only: bool, ring: bool) -> ScriptResult {
    let Some(members) = ctx.with(|w, h| led_members(w, h.pc, ring))? else {
        let msg = if ring {
            "This item can only be used by the Ring Master."
        } else {
            "This item can only be used by party leaders."
        };
        return ctx.say_t(0, msg, "");
    };
    if ctx.count_item(item)? <= 0 {
        return Ok(());
    }
    let Some((map, x, y, width, height)) = ctx.with(|w, h| {
        let p = w.pc(h.pc).ok()?;
        let info = w.maps.get(&p.map_id)?.info;
        Some((p.map_id, p.x, p.y, info.width, info.height))
    })?
    else {
        return Ok(());
    };
    // security: the item is taken before anyone is pulled, and the take fails without one
    ctx.take_item(item, 1)?;
    let (x, y) = (pos_x8to16(pos_x16to8(x, width), width), pos_y8to16(pos_y16to8(y, height), height));
    let count = ctx.with(|w, _| {
        let mut count = 0;
        for k in members {
            let Ok(m) = w.pc(k) else { continue };
            if same_map_only && m.map_id != map {
                continue;
            }
            if w.hosted_maps.contains(&map) {
                if m.marionette.is_some() {
                    lumeris_map_core::partner::marionette::marionette_deactivate(w, k);
                }
                lumeris_map_core::world::map_change::send_actor_to_map(w, k, map, x, y, false);
            }
            count += 1;
        }
        count
    })?;
    let what = if ring { "ring" } else { "party" };
    ctx.say_t(0, &format!("Summoned {count} {what} member(s)."), "")
}

// ---- Summon monster items ---------------------------------------------------------------------------------------

/// Summon monster item (`Item` kind): outside towns and no-spawn zones, takes `item` and spawns one random mob of
/// `pool` at the PC's cell.
pub async fn summon_monster(ctx: &mut ScriptCtx, item: u32, pool: &'static [u32]) -> ScriptResult {
    let Some((map, x, y, blocked)) = ctx.with(|w, h| {
        let p = w.pc(h.pc).ok()?;
        let info = w.maps.get(&p.map_id)?.info;
        let (x, y) = (pos_x16to8(p.x, info.width), pos_y16to8(p.y, info.height));
        Some((p.map_id, x, y, info.is_in_no_spawn_zone(x, y)))
    })?
    else {
        return Ok(());
    };
    if ctx.check_map_flag(map, MapFlags::HEALING)? || blocked {
        return ctx.say_t(131, "This item cannot be used$Rinside towns or safe zones.", "Summon Monster");
    }
    if ctx.count_item(item)? <= 0 {
        return Ok(());
    }
    ctx.take_item(item, 1)?;
    let mob = pick(ctx, pool)?;
    ctx.show_effect(5019)?;
    ctx.wait(1000)?;
    // a failed spawn ends the event quietly
    let Some(&k) = ctx.spawn_mob(map, x, y, mob, 1, None).unwrap_or_default().first() else {
        return Ok(());
    };
    ctx.with(|w, _| {
        let Some(dead) = w.resolve(k).map(|a| a.actor.max_hp == 0 || a.actor.hp == 0) else { return };
        if dead {
            lumeris_map_core::world::actors::delete_actor(w, k);
        } else {
            lumeris_map_core::world::broadcast::broadcast(w, EventType::CharInfoUpdate, None, k, true);
        }
    })
}

// ---- Guild Merchant: Token Jewel service ---------------------------------------------------------------------------

/// The Token Jewel item.
pub const TOKEN_JEWEL: u32 = 10037600;
const TOKEN_JEWEL_TITLE: &str = "Guild Merchant";
const TOKEN_JEWEL_PRICE: i64 = 1_010_000;
const TOKEN_JEWEL_VALUE: i64 = 1_000_000;
const GOLD_CAP: i64 = 99_999_999;
/// Input box type 2: the bank number box (a kind, not a length limit).
const INPUT_BANK: i32 = 2;

/// The guild merchant's "'Token Jewel' service" menu: buy jewels for 1,010,000 gold each (up to 99), sell them back
/// for 1,000,000 gold each while the purse stays at or below 99,999,999, or hear what they are.
pub async fn token_jewel_service(ctx: &mut ScriptCtx) -> ScriptResult {
    let opts = ["Buy 'Token Jewel'", "Sell 'Token Jewel'", "What is 'Token Jewel'?", "Nothing"];
    match ctx.select("'Token Jewel' service?", "", &opts).await? {
        1 => token_jewel_buy(ctx).await,
        2 => token_jewel_sell(ctx).await,
        3 => ctx.say_npc_t(11000050, 131, "We are accepting$R;a special kind of jewel.$R;$R;It can be purchased for 1 million gold,$R;and at our Guild Merchant,$R;it can be exchanged back for 1 million gold of equivalent value.$R;$POne 'Token Jewel' is equivalent to$R;1 million gold value...$R;$R2 of them are worth 2 million gold!$R;3 of them are worth 3 million gold!$R;$PWhat about 10? That's, that's 10 million gold...$R;$RAh, ah ah ah... so much money?$R;$PAs for why we prepared$R;such a thing...$R;$PFor example, your wallet$R;cannot hold more than$R;99,999,999 gold, right?$R;$PWhen you need to safely trade$R;more than 99,999,999 with$R;friends and party members, please consider using these.$R;$PWith 'Token Jewel' you only$R;need a single trade!$R;$RAfter that you can safely exchange them back to gold.$R;$PAlso, since this is a special jewel,$R;it can only be used at our Guild Merchant.$R;$PAnd when buying, a 1% handling fee$R;will be charged.$R;Please be aware.$R;In other words, 1 'Token Jewel'$R;incurs a 10,000 gold handling fee.$R;$PIf you ever need them, please$R;visit our Guild Merchant anytime.$R;", TOKEN_JEWEL_TITLE),
        _ => Ok(()),
    }
}

/// The typed count as an unsigned number; anything else ends the script with an error.
fn parse_jewel_count<T: std::str::FromStr>(typed: &str) -> Result<T, ScriptError> {
    // security: the count is parsed unsigned, so a negative number never reaches the gold arithmetic
    typed.trim().parse().map_err(|_| ScriptError::Msg("not a number".into()))
}

async fn token_jewel_buy(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_npc_t(11000050, 131, "Ah, esteemed customer...$R;We have plenty in stock,$R;please come and purchase some.$R;$P'Token Jewel'$R;When purchasing,$R;a 1% handling fee will be charged.$R;Is that acceptable?$R;", TOKEN_JEWEL_TITLE)?;
    if ctx.select("How about a 1% handling fee?", "", &["OK", "No"]).await? != 1 {
        return Ok(());
    }
    let typed = ctx.input_box("How many to purchase?", INPUT_BANK).await?;
    if typed.is_empty() {
        return Ok(());
    }
    let count: u16 = parse_jewel_count(&typed)?;
    // at most 65,535 * 1,010,000, far inside i64
    let cost = i64::from(count) * TOKEN_JEWEL_PRICE;
    // security: a count of 0 is refused, so no empty stack is given
    if count == 0 || count > 99 || ctx.pc_mut(|pc| pc.gold())? < cost {
        return ctx.say_npc_t(0, 131, "It seems you don't have enough money!$R;", " ");
    }
    ctx.say_npc_t(11000050, 131, &format!("'Token Jewel'$R;{count} purchased.$R;Please accept...$R;"), TOKEN_JEWEL_TITLE)?;
    ctx.play_sound(2040, false, 100, 50)?;
    // security: the gold is re-read in the step that takes it, and nothing is given unless it was taken
    let paid = ctx.pc_mut(|pc| {
        if pc.gold() < cost {
            return false;
        }
        pc.set_gold(pc.gold() - cost);
        true
    })?;
    if !paid {
        return Ok(());
    }
    // gift: paid with the gold taken just above
    ctx.give_item(TOKEN_JEWEL, count, 0, 0)?;
    ctx.say_npc_t(0, 131, &format!("'Token Jewel'$R;{count}$R;obtained!$R;"), " ")
}

async fn token_jewel_sell(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.count_item(TOKEN_JEWEL)? < 1 {
        return ctx.say_npc_t(0, 131, "You don't have any 'Token Jewel'!$R;", TOKEN_JEWEL_TITLE);
    }
    if ctx.select("Exchange?", "", &["Yes", "No"]).await? != 1 {
        return Ok(());
    }
    let typed = ctx.input_box("How many to exchange?", INPUT_BANK).await?;
    if typed == "temp" {
        return Ok(());
    }
    let count: u32 = parse_jewel_count(&typed)?;
    // security: a count of 0 trades nothing and is refused
    if count == 0 {
        return Ok(());
    }
    // security: the jewels are counted after the input box; a count above them (or above a stack) is refused
    let held = u32::try_from(ctx.count_item(TOKEN_JEWEL)?).unwrap_or(0);
    let Some(n) = u16::try_from(count).ok().filter(|_| count <= held) else {
        return ctx.say_npc_t(0, 131, "You don't seem to have enough 'Token Jewel'.$R;", TOKEN_JEWEL_TITLE);
    };
    // security: the value is computed in i64 with checked arithmetic, so the gold credited always matches the jewels
    let value = i64::from(n) * TOKEN_JEWEL_VALUE;
    let fits = ctx.pc_mut(|pc| pc.gold().checked_add(value).is_some_and(|g| g <= GOLD_CAP))?;
    if !fits {
        return ctx.say_npc_t(0, 131, "You're carrying too much money.$R;", TOKEN_JEWEL_TITLE);
    }
    ctx.say_npc_t(0, 131, &format!("Lost {count} 'Token Jewel'.$R;"), TOKEN_JEWEL_TITLE)?;
    // security: the jewels are taken first (an error if they are gone), then the gold is credited on a fresh read
    ctx.take_item(TOKEN_JEWEL, n)?;
    ctx.pc_mut(|pc| pc.set_gold(pc.gold() + value))?;
    ctx.say_npc_t(0, 131, &format!("Obtained {value}G.$R;"), TOKEN_JEWEL_TITLE)
}

// ---- Item Ticket Exchange Machine ----------------------------------------------------------------------------------

/// The input box type for a ticket number.
const INPUT_ITEM_CODE: i32 = 3;
const TICKET_WARNING: &str = "Wait a moment!$R;Before exchanging, please confirm$R;weight/volume/quantity carried,$R;exchange in the lightest state possible.$R;$RItems that cannot be received because$R;weight/volume/quantity exceeds the limit$R;will NOT have their item tickets restored,$R;please be careful!$R;";

/// The 16 digits of a ticket number as typed, with spaces and hyphens dropped; `None` when it is not 16 digits.
pub fn ticket_number(typed: &str) -> Option<String> {
    let code: String = typed.chars().filter(|c| !matches!(c, ' ' | '-')).collect();
    (code.len() == 16 && code.bytes().all(|b| b.is_ascii_digit())).then_some(code)
}

/// The machine's exchange: the player types the 16-digit number of an item ticket and receives its item once.
/// security: codes are 16 random digits made by `lumeris-login create-ticket`, so guessing one is not feasible, and
/// the database marks a code used in one statement before the item is given.
pub async fn exchange_item_ticket(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_npc_t(0, 65535, TICKET_WARNING, " ")?;
    let typed = ctx.input_box("Please enter the item ticket number", INPUT_ITEM_CODE).await?;
    if typed.is_empty() {
        return Ok(());
    }
    let got = match ticket_number(&typed) {
        Some(code) => ctx.exchange_item_ticket(&code).await?,
        None => None,
    };
    if got.is_none() {
        return ctx.say_npc_t(0, 65535, "Incorrect number entered!$R;$RPlease enter the number again.$R;", " ");
    }
    ctx.play_sound(4006, false, 100, 50)?;
    ctx.say_npc_t(0, 65535, "The item has been placed$R;in the glass box.$R;$RPlease take it with you!$R;", " ")
}


// ---- Item Box: medal draws ------------------------------------------------------------------------------------------

pub const COPPER_MEDAL: u32 = 10009500;
/// Also handed out as the "Emil Badge" by the beginner tutorial.
pub const EMIL_MEDAL: u32 = 10009550;

/// One medal for one draw from the handle's treasure group (the Downtown item box groups).
pub async fn medal_draw(ctx: &mut ScriptCtx, medal: u32, title: &str, none: &str) -> ScriptResult {
    if ctx.count_item(medal)? < 1 {
        return ctx.say_npc(0, 131, none);
    }
    ctx.play_sound(2060, false, 100, 50)?;
    let group = match ctx.select(title, "", &["'Cute'", "'Cool'", "'Practical'"]).await? {
        1 => "COPPER_D1",
        2 => "COPPER_D2",
        3 => "COPPER_D3",
        _ => return Ok(()),
    };
    ctx.play_sound(2429, false, 100, 50)?;
    ctx.wait(1000)?;
    // security: the medal is taken before the draw, and the take fails when it left the bag during the menu
    ctx.take_item(medal, 1)?;
    ctx.give_random_treasure(group)?;
    ctx.say_npc(0, 131, "Item obtained!$R;")
}

/// The badge item box: an Emil Badge (Emil Medal) or a Bronze Badge (Copper Medal) buys one draw, as at the
/// Downtown item box.
pub fn badge_item_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.play_sound(2559, false, 100, 50)?;
        ctx.say_npc_t(0, 65535, "What amazing item could it be?$R;What an exciting item box!$R;", " ")?;
        match ctx.select("Which badge to insert?", "", &["Emil Badge", "Bronze Badge", "Not interested"]).await? {
            1 => medal_draw(ctx, EMIL_MEDAL, "Which handle will you pull?", "No Emil Badge!$R;").await,
            2 => medal_draw(ctx, COPPER_MEDAL, "Which handle will you pull?", "No Bronze Badge!$R;").await,
            _ => Ok(()),
        }
    })
}

// ---- DEM: EP Battery ----------------------------------------------------------------------------------------------

/// The character variable holding the EP Battery charge.
pub const EP_BATTERY: &str = "EPBattery";

/// Adds `ep` to the EP Battery; events that reward a DEM with battery charge call this.
pub fn charge_ep_battery(ctx: &mut ScriptCtx, ep: u32) -> ScriptResult {
    ctx.pc_mut(|pc| {
        let v = &mut pc.c_int[EP_BATTERY];
        *v = v.saturating_add(i32::try_from(ep).unwrap_or(i32::MAX));
    })
}

/// How much of `stored` fits under the EP limit, and what stays in the battery.
fn battery_split(stored: u32, ep: u32, max_ep: u32) -> (u32, u32) {
    let moved = stored.min(max_ep.saturating_sub(ep));
    (moved, stored - moved)
}

/// Moves the EP Battery charge into the PC's EP, up to the EP limit; the rest stays in the battery. Returns
/// (moved, left).
pub fn discharge_ep_battery(ctx: &mut ScriptCtx) -> Result<(u32, u32), ScriptError> {
    ctx.pc_mut(|pc| {
        let (moved, left) = battery_split(u32::try_from(pc.c_int[EP_BATTERY]).unwrap_or(0), pc.ep, pc.max_ep);
        pc.ep += moved;
        pc.c_int[EP_BATTERY] = i32::try_from(left).unwrap_or(i32::MAX);
        (moved, left)
    })
}

#[cfg(test)]
mod ticket_tests {
    #[test]
    fn ticket_number_shapes() {
        use super::ticket_number;
        assert_eq!(ticket_number("1234-5678-9012-3456").as_deref(), Some("1234567890123456"));
        assert_eq!(ticket_number(" 1234 5678 9012 3456 ").as_deref(), Some("1234567890123456"));
        assert_eq!(ticket_number("123456789012345"), None, "15 digits");
        assert_eq!(ticket_number("12345678901234567"), None, "17 digits");
        assert_eq!(ticket_number("12345678901234５6"), None, "a full-width digit");
        assert_eq!(ticket_number("abcd567890123456"), None);
    }
}

#[cfg(test)]
mod battery_tests {
    use super::battery_split;

    #[test]
    fn battery_fills_up_to_the_limit() {
        assert_eq!(battery_split(0, 10, 100), (0, 0));
        assert_eq!(battery_split(30, 10, 100), (30, 0));
        assert_eq!(battery_split(30, 90, 100), (10, 20));
        assert_eq!(battery_split(30, 100, 100), (0, 30));
        assert_eq!(battery_split(5, 120, 100), (0, 5), "EP above the limit takes nothing");
    }
}
