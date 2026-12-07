//! Maimai ruins camp (map 20164000): the quest machine and the ruins entry, the broken teleport machines and the
//! scholar; plus the drop test machine.

use futures::future::BoxFuture;
use lumeris_db::data::gd;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, QuestTexts, ScriptCtx, ScriptResult};

// ---- Maimai ruins camp: Machinery (11001443) ---------------------------------------------------------------------

/// Machinery (11001443), Maimai ruins camp (map 20164000): quest counter for the party subjugation quests (group 72).
pub const MAIMAI_QUEST: EventDef = EventDef {
    texts: QuestTexts {
        not_enough_quest_point: "Investigation is going smoothly$RThere's nothing to help with right now$RCome back later$R",
        least_quest_point: 1,
        quest_failed: "Failed?$RDon't take it too hard$RComing back safely is the biggest accomplishment$R",
        already_has_quest: "Sorry$RYour quest isn't finished yet!$R",
        got_normal_quest: "Here we provide subjugation quests$Rfor 'parties'$R$PWithin a party, as long as one person accepts$Rthe same quest$Rmonster kill counts can be shared$R$RWork together! Good luck!$R$RWell... thanks for your help!$R",
        quest_completed: "Good job$RLooks like you succeeded$R$RPlease accept this reward$R;",
        quest_canceled: "Is that so?$RIt can't be helped$R;",
        quest_too_easy: "If you feel it's dangerous, don't push yourself$RPlease retreat immediately, understood?$R;",
        ..QuestTexts::DEFAULT
    },
    ..event_def(11001443, "Script.maimai_quest", EventKind::Npc, maimai_quest)
};

fn maimai_quest(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(
            131,
            "Because of the monsters inside$Rthe investigation work is facing difficulties$R$RWhere on earth did they come from?$R;",
        )?;
        ctx.say(131, "Please save us$R;")?;
        if ctx.select("What to do?", "", &["Quest Service Counter", "Do nothing"]).await? == 1 {
            ctx.say(131, "Consume quest points '1'$R;")?;
            ctx.handle_quest(72).await?;
        }
        Ok(())
    })
}

// ---- Maimai ruins camp: ruins entry (10001446) -------------------------------------------------------------------

const RUINS_QUEST: u32 = 26510002;
const ARMORY_PASS: u32 = 10021000;

/// Ruins entry (10001446), Maimai ruins camp (map 20164000): enters a dungeon of the PC or its party, or for an
/// Armory Pass creates the ruins of quest 26510002 and enters them.
pub const MAIMAI_ENTRY: EventDef = event_def(10001446, "Script.maimai_entry", EventKind::Npc, maimai_entry);

fn maimai_entry(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.possible_dungeons()?.is_empty() {
            return ctx.warp_to_dungeon().await;
        }
        let Some(id) = ctx.pc_mut(|pc| pc.quest.as_ref().map(|q| q.id))? else {
            return ctx.say(131, "You haven't accepted any quests yet.$R;");
        };
        if id != RUINS_QUEST {
            return ctx.say(131, "The quest you accepted cannot be entered from here.$R");
        }
        let template = gd().quests.get(id).map_or(0, |q| q.dungeon_id);
        // security: the pass is taken only when the quest names a dungeon that exists
        if ctx.count_item(ARMORY_PASS)? >= 1 && gd().dungeons.templates.contains_key(&template) {
            ctx.take_item(ARMORY_PASS, 1)?;
            ctx.create_dungeon(template, 20164000, 219, 123)?;
            ctx.warp_to_dungeon().await?;
        }
        Ok(())
    })
}

// ---- Maimai ruins camp: Scholar (11001452) -----------------------------------------------------------------------

/// Scholar (11001452), Maimai ruins camp (map 20164000): talks about the deployment plan.
pub const SCHOLAR: EventDef = event_def(11001452, "Script.P11001452", EventKind::Npc, scholar);

fn scholar(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Based on current intel$Rthis is the only deployment plan we can come up with...$RBut....")?;
        ctx.say(131, "Everyone who went in got eaten...")
    })
}

// ---- Maimai ruins camp: broken teleport machines -----------------------------------------------------------------

const BROKEN: &str = "Looks like all the teleport points are broken now";
const UNRESPONSIVE: &str = "It seems totally unresponsive...";

/// Machinery (11001446), Maimai ruins camp (map 20164000, at 126,40): the teleport point is broken.
pub const MACHINE_NORTH: EventDef = event_def(11001446, "Script.P11001446", EventKind::Npc, broken);

/// Teleport point (10001449), Maimai ruins camp (map 20164000): does not respond.
pub const POINT_10001449: EventDef = event_def(10001449, "Script.P10001449", EventKind::Npc, unresponsive);

/// Machinery (11001444), Maimai ruins camp (map 20164000, at 37,125): the teleport point is broken.
pub const MACHINE_WEST: EventDef = event_def(11001444, "Script.P11001444", EventKind::Npc, broken);

/// Teleport point (10001447), Maimai ruins camp (map 20164000): does not respond.
pub const POINT_10001447: EventDef = event_def(10001447, "Script.P10001447", EventKind::Npc, unresponsive);

/// Machinery (11001445), Maimai ruins camp (map 20164000, at 124,216): the teleport point is broken.
pub const MACHINE_SOUTH: EventDef = event_def(11001445, "Script.P11001445", EventKind::Npc, broken);

/// Teleport point (10001448), Maimai ruins camp (map 20164000): does not respond.
pub const POINT_10001448: EventDef = event_def(10001448, "Script.P10001448", EventKind::Npc, unresponsive);

fn broken(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, BROKEN) })
}

fn unresponsive(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, UNRESPONSIVE) })
}

// ---- Drop test machine (8500000) ---------------------------------------------------------------------------------

/// Kill count limit of one drop test run.
const MAX_TEST_KILLS: i32 = 100_000;
/// The "no drop" placeholder item.
const NO_DROP: u32 = 10000000;

/// Drop test machine (8500000): rolls the basic drops of a monster for a number of kills and lists the results as
/// system lines.
pub const DROP_TEST: EventDef = event_def(8500000, "Script.Scripts.test", EventKind::Npc, drop_test);

fn drop_test(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Welcome to the strange combat test machine")?;
        let Ok(mob_id) = ctx.input_box("Please enter monster ID", 2).await?.trim().parse::<u32>() else {
            return Ok(());
        };
        let Some(md) = gd().mobs.mob(mob_id) else {
            return ctx.say(131, "This monster does not exist");
        };
        let num = ctx.input_box("Please enter quantity", 2).await?;
        let Ok(kills) = num.trim().parse::<i32>() else {
            return Ok(());
        };
        ctx.system_text(&format!("Test target:{} Quantity: {num}", md.name))?;
        ctx.system_text("-----------------------------Basic Drops---------------------------")?;
        if md.drop_items.is_empty() {
            ctx.system_text("No drops")?;
        }
        for (i, d) in md.drop_items.iter().enumerate() {
            let what = match group(d) {
                Some(g) => g,
                None if d.item_id != NO_DROP => {
                    let Some(name) = item_name(d.item_id) else { return Ok(()) };
                    name
                }
                None => "Nothing dropped",
            };
            ctx.system_text(&format!("Drop {}: {what} Rate: {}", i + 1, d.rate))?;
        }
        ctx.system_text("-----------------------------Combat Test---------------------------")?;
        let total: i32 = md.drop_items.iter().map(|d| d.rate).sum();
        if kills >= 1 && !md.drop_items.is_empty() && total < 1 {
            return Ok(());
        }
        // security: the kill count is capped, so one run cannot hold the world for minutes
        let kills = kills.min(MAX_TEST_KILLS);
        let rolls = if md.drop_items.is_empty() {
            Vec::new()
        } else {
            ctx.with(|w, _| (0..kills).map(|_| w.rnd(1, total - 1)).collect::<Vec<_>>())?
        };
        // drop key (treasure group or item id) and count, in first-seen order
        let mut drops: Vec<(String, i32)> = Vec::new();
        for line in rolls {
            let mut last = 0;
            let Some(d) = md.drop_items.iter().find(|d| {
                let now = last + d.rate;
                let hit = line > last && line <= now;
                last = now;
                hit
            }) else {
                continue;
            };
            let key = group(d).map_or_else(|| d.item_id.to_string(), str::to_owned);
            match drops.iter_mut().find(|(k, _)| *k == key) {
                Some((_, n)) => *n += 1,
                None => drops.push((key, 1)),
            }
        }
        ctx.system_text("-----------------------------Basic Drop Results---------------------------")?;
        if drops.is_empty() {
            return ctx.system_text("No items dropped");
        }
        for (i, (key, n)) in drops.iter().enumerate() {
            let what = match key.parse::<u32>() {
                Ok(NO_DROP) => "Nothing dropped",
                Ok(id) => {
                    let Some(name) = item_name(id) else { return Ok(()) };
                    name
                }
                Err(_) => key.as_str(),
            };
            ctx.system_text(&format!("Drop {}: {what} Quantity: {n}", i + 1))?;
        }
        Ok(())
    })
}

/// The treasure group of a drop; a plain item drop has none.
// fix: a plain item drop is listed and counted by item name; it has no treasure group
fn group(d: &lumeris_db::mob::DropData) -> Option<&str> {
    d.treasure_group.as_deref().filter(|g| !g.is_empty())
}

/// An unknown item id ends the test run.
fn item_name(id: u32) -> Option<&'static str> {
    gd().items.items.get(id).map(|i| i.name.as_str())
}

pub static EVENTS: &[EventDef] = &[
    MAIMAI_QUEST,
    MAIMAI_ENTRY,
    SCHOLAR,
    MACHINE_NORTH,
    POINT_10001449,
    MACHINE_WEST,
    POINT_10001447,
    MACHINE_SOUTH,
    POINT_10001448,
    DROP_TEST,
];
