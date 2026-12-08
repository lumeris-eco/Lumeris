//! Dual job quest (Infinite Corridor basement 41 and its back layer, the Abyss orb sellers), the Farmer's Farm
//! manager and trash cans, the Ruins Entrance Plaza knights and the Tamer second exam venues.

use std::time::{SystemTime, UNIX_EPOCH};

use futures::future::BoxFuture;
use lumeris_db::global::{pos_x8to16, pos_y8to16};
use lumeris_db::ids::ActorKey;
use lumeris_db::item::EquipSlot;
use lumeris_map_core::combat::MobCallbackKind;
use lumeris_map_core::pc::info::send_announce;
use lumeris_map_core::script::registry::{EventKind, QuestTexts, event_def};
use lumeris_map_core::script::timers::TimerKey;
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult, npc_name};
use lumeris_scripts::bases::owns_instance;
use lumeris_scripts::flags::{DJQuest, INSD, Jjxs, Neko_01, Neko_06, World_01};

use crate::jj_job_quests_tamer_quest_1::PET_OUT;

/// An event whose body is empty: activating it only ends the dialog.
fn no_op(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

/// Sends `text` as an announce to the run's PC only.
fn announce_pc(ctx: &mut ScriptCtx, text: &str) -> ScriptResult {
    ctx.with(|w, h| {
        if let Some(sid) = h.sid {
            send_announce(w, sid, text);
        }
    })
}

// ---- Infinite Corridor B41F: Orthos (11004411) ------------------------------------------------------------------

const ORTHOS_ID: u32 = 11004411;
const ORTHOS_TITLE: &str = "Orthos";
/// Orthos battle map (template)
pub const ORTHOS_BATTLE_TEMPLATE: i32 = 20217012;
/// The Orthos boss mob
pub const ORTHOS_BOSS_MOB: u32 = 11004411;
pub const ORTHOS_EXIT_MAP: u32 = 20070050;
const ORTHOS_TIME_LIMIT_MS: i32 = 1_800_000;
const ORTHOS_INST: &str = "DJ_orthos_inst";
const BOSS_KILLED: &str = "DJ_boss_killed";

/// Orthos (11004411), Infinite Corridor B41F (map 20070050): the solo boss trial that grants the dual job, then the
/// dual job skill reselect.
pub const ORTHOS: EventDef = event_def(ORTHOS_ID, "Script.DualJobQuest.S11004411", EventKind::Npc, orthos);

fn orthos(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (learned, unlocked, killed) = ctx.pc_mut(|pc| {
            (
                pc.c_mask.test_flag(DJQuest::Learned),
                pc.c_mask.test_flag(DJQuest::BossUnlocked),
                pc.c_int[BOSS_KILLED],
            )
        })?;
        if learned {
            ctx.say_npc_t(ORTHOS_ID, 131, "Your dual power is already awakened.$R;Shall I help you rearrange your dual job skills?$R;", ORTHOS_TITLE)?;
            if ctx.select("Reselect dual job skills?", "", &["Yes", "No"]).await? == 1 {
                ctx.open_dual_job_ui(true).await?;
            }
            return Ok(());
        }
        if !unlocked {
            return ctx.say_npc_t(ORTHOS_ID, 131, "I sense no trial upon you.$R;Speak with Fraise and appease the four statues first.$R;", ORTHOS_TITLE);
        }
        if killed == 1 {
            return learn_dual_job(ctx).await;
        }
        ctx.say_npc_t(
            ORTHOS_ID,
            131,
            "So you would release the power within.$R;Beyond this point lies a trial you must face alone.$R;Steel yourself against the dark — Abyss and$R;Mega Dark Blaze will test you. You have 30 minutes.$R;",
            ORTHOS_TITLE,
        )?;
        if ctx.select("Enter the trial chamber?", "", &["Yes, I'm ready", "Not yet"]).await? != 1 {
            return Ok(());
        }
        // a fresh solo instance, not shared with the party
        // security: a slot whose instance is gone, or now another character's, gets a fresh instance; the PC is never
        // warped into a map that is not its own
        let cur = ctx.pc_mut(|pc| pc.t_int[ORTHOS_INST])?;
        if !owns_instance(ctx, cur)? {
            let inst = ctx.create_map_instance(ORTHOS_BATTLE_TEMPLATE, ORTHOS_EXIT_MAP, 34, 2, true, 1, false)?;
            ctx.pc_mut(|pc| {
                pc.t_int[ORTHOS_INST] = inst;
                pc.c_int[BOSS_KILLED] = 0;
            })?;
            ctx.spawn_mob(inst as u32, 48, 47, ORTHOS_BOSS_MOB, 1, Some((on_orthos_die, MobCallbackKind::Dying)))?;
            let key = ctx.add_timer("DJOrthosLimit", 10000, ORTHOS_TIME_LIMIT_MS, true, true, true, on_orthos_time_limit)?;
            ctx.activate_timer(&key)?;
        }
        let inst = ctx.pc_mut(|pc| pc.t_int[ORTHOS_INST])? as u32;
        // the instance id has no game-data map row, so the tile converts with the live instance's size
        let Some(info) = ctx.with(|w, _| w.maps.get(&inst).map(|m| m.info))? else {
            return ctx.warp(inst, 48, 60);
        };
        ctx.warp_pos(inst, pos_x8to16(48, info.width), pos_y8to16(60, info.height))
    })
}

/// The boss's dying callback; the run's PC is the last hitter.
fn on_orthos_die(ctx: &mut ScriptCtx, mob: ActorKey, last_hit: Option<ActorKey>) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if last_hit.is_none() {
            return Ok(());
        }
        // security: only the chamber's owner earns the kill, so a hitter from outside the trial gets no dual job
        let here = ctx.with(|w, _| w.resolve(mob).map(|a| a.actor.map_id))?;
        let inst = ctx.pc_mut(|pc| pc.t_int[ORTHOS_INST])? as u32;
        if inst == 0 || here != Some(inst) {
            return Ok(());
        }
        ctx.pc_mut(|pc| pc.c_int[BOSS_KILLED] = 1)?;
        ctx.delete_timer("DJOrthosLimit")?;
        ctx.show_effect(4161)?;
        ctx.announce(inst, "You have prevailed! Return to Orthos. The chamber closes in 20 seconds.")?;
        let key = ctx.add_timer("DJOrthosClose", 10000, 5000, true, true, true, on_orthos_chamber_close)?;
        ctx.activate_timer(&key)
    })
}

/// The 30-minute limit; `DJ_boss_killed` stays 0, so the trial can be taken again without the puzzle.
fn on_orthos_time_limit(ctx: &mut ScriptCtx, key: TimerKey) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.deactivate_timer(&key)?;
        let inst = ctx.pc_mut(|pc| pc.t_int[ORTHOS_INST])?;
        if inst == 0 {
            return Ok(());
        }
        ctx.announce(inst as u32, "Time is up. The trial chamber collapses!")?;
        ctx.wait(3000)?;
        ctx.delete_map_instance(inst)?;
        ctx.pc_mut(|pc| pc.t_int.remove(ORTHOS_INST))?;
        Ok(())
    })
}

/// The chamber-close timer after the kill; deleting the instance sends the player back to basement 41.
fn on_orthos_chamber_close(ctx: &mut ScriptCtx, key: TimerKey) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.deactivate_timer(&key)?;
        let inst = ctx.pc_mut(|pc| pc.t_int[ORTHOS_INST])?;
        ctx.announce(inst as u32, "The chamber closes.")?;
        ctx.wait(15000)?;
        if inst != 0 {
            ctx.delete_map_instance(inst)?;
            ctx.pc_mut(|pc| pc.t_int.remove(ORTHOS_INST))?;
        }
        Ok(())
    })
}

/// After the kill: the dual job window; the quest counts as learned only when a dual job was chosen.
async fn learn_dual_job(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_npc_t(
        ORTHOS_ID,
        131,
        "You have conquered your inner darkness.$R;Now choose the second path that will walk beside you.$R;$RWhen you learn a dual job your Job Level resets to 1,$R;but your base job is preserved.$R;",
        ORTHOS_TITLE,
    )?;
    if ctx.select("Learn a dual job now?", "", &["Yes, awaken my dual job", "Wait, let me decide"]).await? != 1 {
        return ctx.say_npc_t(ORTHOS_ID, 131, "Take your time. I will be here.$R;", ORTHOS_TITLE);
    }
    ctx.open_dual_job_ui(true).await?;
    let chosen = ctx.pc_mut(|pc| {
        let chosen = pc.dual_job_id != 0;
        if chosen {
            pc.c_mask.set_flag(DJQuest::Learned, true);
            pc.c_int[BOSS_KILLED] = 0;
        }
        chosen
    })?;
    if chosen {
        ctx.show_effect(4161)?;
        ctx.say_npc_t(
            ORTHOS_ID,
            131,
            "It is done. Your dual power flows.$R;Return to me anytime to rearrange your skills,$R;and seek Fraise to settle his shop in Uptown.$R;",
            ORTHOS_TITLE,
        )
    } else {
        ctx.say_npc_t(ORTHOS_ID, 131, "You stayed your hand. Come back when ready.$R;", ORTHOS_TITLE)
    }
}

// ---- Infinite Corridor B41F: Senior Warrior (11003464, 11003465) ----------------------------------------------------

/// Lower-layer missions are keyed on this giver.
const SENIOR_MISSION_GIVER: u32 = 11003464;
const SENIOR_QUEST_GROUP: u32 = 7282;

const SENIOR_TEXTS: QuestTexts = QuestTexts {
    least_quest_point: 1,
    got_normal_quest: "These are 'Party' style extermination requests.$R;Party members on the same request share kill counts.$R;$PThe target monsters live on the lower floors (B72F-B101F).$R;",
    got_transport_quest: "Bring me the lithograph fragments and I'll reward you.$R;",
    transport: "Let me see what you've gathered.$R;",
    already_has_quest: "You're already carrying out a request.$R;",
    quest_completed: "Impressive. The deep floors suit you.$R;",
    quest_canceled: "Come back when you're ready.$R;",
    quest_failed: "A shame. Try again next time.$R;",
    not_enough_quest_point: "I've nothing for you right now.$R;Come back later.$R;",
    ..QuestTexts::DEFAULT
};

/// Senior Warrior (11003464), Infinite Corridor B41F (map 20070050): lower-floor quest counter and exploration
/// mission list.
pub const SENIOR_WARRIOR: EventDef = EventDef {
    texts: SENIOR_TEXTS,
    ..event_def(11003464, "Script.M20070050.S11003464", EventKind::Npc, senior_warrior)
};

/// Senior Warrior (11003465), Infinite Corridor B41F (map 20070050): lower-floor quest counter and exploration
/// mission list.
pub const SENIOR_WARRIOR_2: EventDef = EventDef {
    texts: SENIOR_TEXTS,
    ..event_def(11003465, "Script.M20070050.S11003465", EventKind::Npc, senior_warrior)
};

fn senior_warrior(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx.select("What do you need?", "", &["Extermination / Gathering requests", "Exploration missions", "Nothing"]).await? {
            1 => ctx.handle_quest(SENIOR_QUEST_GROUP).await,
            2 => ctx.send_mission_list(SENIOR_MISSION_GIVER),
            _ => Ok(()),
        }
    })
}

// ---- Infinite Corridor B41F: Warrior Chief (11003463) ---------------------------------------------------------------

const WARRIOR_CHIEF_ID: u32 = 11003463;

/// Warrior Chief (11003463), Infinite Corridor B41F (map 20070050): explains the middle and lower floors.
pub const WARRIOR_CHIEF: EventDef = event_def(WARRIOR_CHIEF_ID, "Script.M20070050.S11003463", EventKind::Npc, warrior_chief);

fn warrior_chief(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc(
            WARRIOR_CHIEF_ID,
            131,
            "So, you've made it down to the 41st floor.$R;From here the corridor grows far more dangerous.$R;$PIf you wish to press deeper, prove your worth.$R;The Junior Warriors handle requests for the middle floors,$R;and the Senior Warriors deal with the lower floors.$R;",
        )?;
        match ctx.select("Tell me more about?", "", &["The middle floors", "The lower floors", "Nothing"]).await? {
            1 => ctx.say_npc(
                WARRIOR_CHIEF_ID,
                131,
                "The middle floors run from B42F to B71F.$R;Speak with a Junior Warrior to take on$R;extermination and gathering requests there.$R;",
            ),
            2 => ctx.say_npc(
                WARRIOR_CHIEF_ID,
                131,
                "The lower floors run from B72F to B101F.$R;Only seasoned fighters should venture there.$R;Speak with a Senior Warrior for those requests.$R;",
            ),
            _ => Ok(()),
        }
    })
}

// ---- Infinite Corridor Back Layer: Fraise (11004404) ----------------------------------------------------------------

const FRAISE_ID: u32 = 11004404;
const FRAISE_TITLE: &str = "Fraise";
pub const BACK_LAYER_MAP: u32 = 20213000;
/// Infinite Corridor Devastator, the orb-farming mob
pub const ORB_MOB: u32 = 10400001;
/// Small orbs needed of each color
const ORB_TARGET: i32 = 9;
/// Small orbs in one large orb; Fraise adds the tenth
const CONVERT_NEED: i32 = 10;
const ORB_KEYS: [&str; 4] = ["DJ_orb_red", "DJ_orb_blue", "DJ_orb_green", "DJ_orb_yellow"];

/// Fraise (11004404), Infinite Corridor Back Layer (map 20213000): orb hunting, large orb forging and the four-statue
/// puzzle that unlocks the Orthos trial.
pub const FRAISE: EventDef = event_def(FRAISE_ID, "Script.DualJobQuest.S11004404", EventKind::Npc, fraise);

fn fraise(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (started, solved) =
            ctx.pc_mut(|pc| (pc.c_mask.test_flag(DJQuest::Started), pc.c_mask.test_flag(DJQuest::PuzzleSolved)))?;
        if !started {
            return ctx.say_npc_t(FRAISE_ID, 131, "This is the back layer of the corridor.$R;Only those who began the Dual Job trial belong here.$R;", FRAISE_TITLE);
        }
        if solved {
            return ctx.say_npc_t(FRAISE_ID, 131, "The statues are appeased. Return to B41F$R;and speak to Orthos to face your trial.$R;", FRAISE_TITLE);
        }
        loop {
            let [red, blue, green, yellow, lr, lb, lg, ly] = ctx.pc_mut(|pc| {
                [
                    "DJ_orb_red",
                    "DJ_orb_blue",
                    "DJ_orb_green",
                    "DJ_orb_yellow",
                    "DJ_large_red",
                    "DJ_large_blue",
                    "DJ_large_green",
                    "DJ_large_yellow",
                ]
                .map(|k| pc.c_int[k])
            })?;
            ctx.say_npc_t(
                FRAISE_ID,
                131,
                &format!("Orbs gathered  —  Red:{red} Blue:{blue} Green:{green} Yellow:{yellow}$R;Large orbs  —  R:{lr} B:{lb} G:{lg} Y:{ly}$R;"),
                FRAISE_TITLE,
            )?;
            let sel = ctx
                .select(
                    "What will you do?",
                    "",
                    &["Hunt for orbs (spawn monsters)", "Convert orbs into large orbs", "Approach the four statues", "Leave"],
                )
                .await?;
            match sel {
                1 => hunt_orbs(ctx)?,
                2 => convert_orbs(ctx)?,
                3 => {
                    if statue_puzzle(ctx).await? {
                        return Ok(());
                    }
                }
                _ => return Ok(()),
            }
        }
    })
}

/// Spawns 8 mobs at the PC; each death gives the last hitter one orb of a lacking color.
fn hunt_orbs(ctx: &mut ScriptCtx) -> ScriptResult {
    let (full, x, y) = ctx.pc_mut(|pc| (ORB_KEYS.iter().all(|k| pc.c_int[*k] >= ORB_TARGET), pc.base.x, pc.base.y))?;
    if full {
        return ctx.say_npc_t(FRAISE_ID, 131, "You already have enough orbs of every color.$R;Convert them next.$R;", FRAISE_TITLE);
    }
    ctx.say_npc_t(FRAISE_ID, 131, "Monsters drawn to your power will appear.$R;Defeat them to claim their orbs.$R;", FRAISE_TITLE)?;
    // intentional: the world coordinates are cut to a byte and used as the tile
    ctx.spawn_mob(BACK_LAYER_MAP, x as u8, y as u8, ORB_MOB, 8, Some((on_orb_mob_die, MobCallbackKind::Dying)))?;
    Ok(())
}

/// The orb mob's dying callback: one orb of the color with the fewest, capped at the target.
fn on_orb_mob_die(ctx: &mut ScriptCtx, _mob: ActorKey, last_hit: Option<ActorKey>) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if last_hit.is_none() {
            return Ok(());
        }
        let got = ctx.pc_mut(|pc| {
            let mut pick: Option<&str> = None;
            let mut lowest = i32::MAX;
            for k in ORB_KEYS {
                let v = pc.c_int[k];
                if v < ORB_TARGET && v < lowest {
                    lowest = v;
                    pick = Some(k);
                }
            }
            pick.map(|k| {
                pc.c_int[k] += 1;
                (k, pc.c_int[k])
            })
        })?;
        let Some((k, n)) = got else { return Ok(()) };
        let label = k.replace("DJ_orb_", "");
        announce_pc(ctx, &format!("You obtained a {label} orb! ({n}/{ORB_TARGET})"))
    })
}

/// Turns each full set of 9 small orbs into a large orb (Fraise adds the tenth).
fn convert_orbs(ctx: &mut ScriptCtx) -> ScriptResult {
    let converted = ctx.pc_mut(|pc| {
        let mut converted = 0;
        for c in ["red", "blue", "green", "yellow"] {
            let small = format!("DJ_orb_{c}");
            let large = format!("DJ_large_{c}");
            while pc.c_int[small.as_str()] + 1 >= CONVERT_NEED && pc.c_int[small.as_str()] >= ORB_TARGET {
                pc.c_int[small.as_str()] -= ORB_TARGET;
                pc.c_int[large.as_str()] += 1;
                converted += 1;
            }
        }
        converted
    })?;
    if converted > 0 {
        ctx.say_npc_t(FRAISE_ID, 131, &format!("I add one of my own to each set...$R;and {converted} large orb(s) take shape.$R;"), FRAISE_TITLE)
    } else {
        ctx.say_npc_t(FRAISE_ID, 131, "You need 9 orbs of a color before I can$R;complete the set and forge a large orb.$R;", FRAISE_TITLE)
    }
}

/// Feeds each statue a large orb; true once all four took the right color.
async fn statue_puzzle(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    let ready = ctx.pc_mut(|pc| ["DJ_large_red", "DJ_large_blue", "DJ_large_green", "DJ_large_yellow"].iter().all(|k| pc.c_int[*k] >= 1))?;
    if !ready {
        ctx.say_npc_t(FRAISE_ID, 131, "You need one large orb of each color$R;before the statues will respond.$R;", FRAISE_TITLE)?;
        return Ok(false);
    }
    ctx.say_npc_t(
        FRAISE_ID,
        131,
        "Four statues stand at the corners:$R;Salamandra, Innsmouth, Elekitel, Mandragora.$R;Offer each the orb it craves. A wrong color$R;shatters the orb.$R;",
        FRAISE_TITLE,
    )?;
    for (statue, correct) in [("Salamandra", "red"), ("Innsmouth", "blue"), ("Elekitel", "yellow"), ("Mandragora", "green")] {
        if !feed_statue(ctx, statue, correct).await? {
            return Ok(false);
        }
    }
    ctx.pc_mut(|pc| {
        pc.c_mask.set_flag(DJQuest::OrbsCollected, true);
        pc.c_mask.set_flag(DJQuest::PuzzleSolved, true);
        pc.c_mask.set_flag(DJQuest::BossUnlocked, true);
    })?;
    ctx.show_effect(4161)?;
    ctx.say_npc_t(FRAISE_ID, 131, "The statues glow as one. The way is open.$R;Return to B41F and face Orthos.$R;", FRAISE_TITLE)?;
    Ok(true)
}

/// One statue: the chosen large orb is used up either way; true when it was the right color.
async fn feed_statue(ctx: &mut ScriptCtx, statue: &str, correct: &str) -> Result<bool, ScriptError> {
    const KEYS: [&str; 4] = ["red", "blue", "yellow", "green"];
    let sel = ctx
        .select(&format!("Which orb for the {statue} statue?"), "", &["Red orb", "Blue orb", "Yellow orb", "Green orb"])
        .await?;
    if !(1..=4).contains(&sel) {
        return Ok(false);
    }
    let chosen = KEYS[usize::from(sel) - 1];
    let large = format!("DJ_large_{chosen}");
    let had = ctx.pc_mut(|pc| {
        let had = pc.c_int[large.as_str()] >= 1;
        if had {
            pc.c_int[large.as_str()] -= 1;
        }
        had
    })?;
    if !had {
        ctx.say_npc_t(FRAISE_ID, 131, &format!("You have no {chosen} large orb to offer.$R;"), FRAISE_TITLE)?;
        return Ok(false);
    }
    if chosen != correct {
        ctx.say_npc_t(
            FRAISE_ID,
            131,
            &format!("The {statue} statue rejects the {chosen} orb —$R;it shatters! Reforge it and try again.$R;"),
            FRAISE_TITLE,
        )?;
        return Ok(false);
    }
    announce_pc(ctx, &format!("The {statue} statue accepts the {correct} orb."))?;
    Ok(true)
}

// ---- Switch quest: Box-Opening Girl (11003964) ----------------------------------------------------------------------

const BOX_GIRL_ID: u32 = 11003964;
const BOX_GIRL_TITLE: &str = "Box-Opening Girl";
const COFFIN_KEY: &str = "DJ_abyss_coffin";
const GREEN_ORB_KEY: &str = "DJ_abyss_green";

/// Box-Opening Girl (11003964), Infinite Corridor B41F (map 20070050): opens the Abyss Sealed Coffin into the green
/// Abyss Orb.
pub const BOX_GIRL: EventDef = event_def(BOX_GIRL_ID, "Script.DualJobQuest.S11003964", EventKind::Npc, box_girl);

fn box_girl(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (started, orb, coffin) =
            ctx.pc_mut(|pc| (pc.c_mask.test_flag(DJQuest::SwitchStarted), pc.c_int[GREEN_ORB_KEY], pc.c_int[COFFIN_KEY]))?;
        if !started {
            return ctx.say_npc_t(BOX_GIRL_ID, 131, "Do you have any boxes for me to open? No? Aww.$R;", BOX_GIRL_TITLE);
        }
        if orb >= 1 {
            return ctx.say_npc_t(BOX_GIRL_ID, 131, "I already opened your coffin! The green orb is yours.$R;", BOX_GIRL_TITLE);
        }
        if coffin < 1 {
            return ctx.say_npc_t(
                BOX_GIRL_ID,
                131,
                "Ooh, do you have an Abyss Sealed Coffin?$R;Buy one from Gildarts in the Abyss Lobby$R;and I'll open it for you!$R;",
                BOX_GIRL_TITLE,
            );
        }
        ctx.say_npc_t(BOX_GIRL_ID, 131, "A sealed coffin! Let me open it, let me open it!$R;", BOX_GIRL_TITLE)?;
        if ctx.select("Let her open the coffin?", "", &["Yes", "Not yet"]).await? != 1 {
            return Ok(());
        }
        // security: the coffin is re-checked after the menu wait and spent in the same step as the orb is given
        let opened = ctx.pc_mut(|pc| {
            if pc.c_int[COFFIN_KEY] < 1 {
                return false;
            }
            pc.c_int[COFFIN_KEY] = 0;
            pc.c_int[GREEN_ORB_KEY] = 1;
            true
        })?;
        if !opened {
            return Ok(());
        }
        ctx.show_effect(4161)?;
        announce_pc(ctx, "The coffin opens — you obtained the green Abyss Orb!")
    })
}

// ---- Switch quest: the Abyss orb sellers (11003977, 11004465, 11003694) ---------------------------------------------

/// One NPC selling an Abyss Orb for gold.
struct OrbSeller {
    npc: u32,
    title: &'static str,
    orb_key: &'static str,
    cost: i64,
    not_started: &'static str,
    has_orb: &'static str,
    offer: &'static str,
    question: &'static str,
    no_gold: &'static str,
    obtained: &'static str,
}

/// The sale: the orb for `cost` gold, once.
async fn sell_orb(ctx: &mut ScriptCtx, s: &OrbSeller) -> ScriptResult {
    let (started, orb) = ctx.pc_mut(|pc| (pc.c_mask.test_flag(DJQuest::SwitchStarted), pc.c_int[s.orb_key]))?;
    if !started {
        return ctx.say_npc_t(s.npc, 131, s.not_started, s.title);
    }
    if orb >= 1 {
        return ctx.say_npc_t(s.npc, 131, s.has_orb, s.title);
    }
    ctx.say_npc_t(s.npc, 131, s.offer, s.title)?;
    if ctx.select(s.question, "", &["Yes", "No"]).await? != 1 {
        return Ok(());
    }
    // security: the orb is re-checked after the menu wait, so a second purchase cannot take the gold again
    let (held, paid) = ctx.pc_mut(|pc| {
        if pc.c_int[s.orb_key] >= 1 {
            return (true, false);
        }
        if pc.gold() < s.cost {
            return (false, false);
        }
        pc.set_gold(pc.gold() - s.cost);
        pc.c_int[s.orb_key] = 1;
        (false, true)
    })?;
    if held {
        return Ok(());
    }
    if !paid {
        return ctx.say_npc_t(s.npc, 131, s.no_gold, s.title);
    }
    announce_pc(ctx, s.obtained)
}

const CLUMSY_MERCHANT_SALE: OrbSeller = OrbSeller {
    npc: 11003977,
    title: "Clumsy Merchant",
    orb_key: "DJ_abyss_yellow",
    cost: 100000,
    not_started: "Oh! S-sorry, I'm just minding my wares...$R;",
    has_orb: "You've already got the yellow Abyss Orb!$R;",
    offer: "The yellow Abyss Orb? Ah, yes, I have one!$R;It's... um... 100000 gold. Probably.$R;",
    question: "Buy the yellow Abyss Orb?",
    no_gold: "Oh dear, that's not quite enough gold.$R;",
    obtained: "You obtained the yellow Abyss Orb.",
};

/// Clumsy Merchant (11003977), Infinite Corridor B41F (map 20070050): sells the yellow Abyss Orb for gold.
pub const CLUMSY_MERCHANT: EventDef = event_def(11003977, "Script.DualJobQuest.S11003977", EventKind::Npc, clumsy_merchant);

fn clumsy_merchant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { sell_orb(ctx, &CLUMSY_MERCHANT_SALE).await })
}

const DUSTIN_SALE: OrbSeller = OrbSeller {
    npc: 11004465,
    title: "Abyss Investigator Dustin",
    orb_key: "DJ_abyss_red",
    cost: 50000,
    not_started: "The Abyss is no place for idle talk.$R;",
    has_orb: "You already carry the red Abyss Orb.$R;",
    offer: "You seek the red Abyss Orb?$R;I can spare one for 50000 gold.$R;",
    question: "Obtain the red Abyss Orb?",
    no_gold: "You don't have enough gold.$R;",
    obtained: "You obtained the red Abyss Orb.",
};

/// Abyss Floor Investigator Dustin (11004465), the Abyss: sells the red Abyss Orb for gold.
pub const DUSTIN: EventDef = event_def(11004465, "Script.DualJobQuest.S11004465", EventKind::Npc, dustin);

fn dustin(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { sell_orb(ctx, &DUSTIN_SALE).await })
}

const FORCE_MASTER_SALE: OrbSeller = OrbSeller {
    npc: 11003694,
    title: "Force Master Woman",
    orb_key: "DJ_abyss_blue",
    cost: 50000,
    not_started: "Hmph. The Abyss keeps its secrets.$R;",
    has_orb: "You already hold the blue Abyss Orb.$R;",
    offer: "The blue Abyss Orb? I'll part with one$R;for 50000 gold.$R;",
    question: "Obtain the blue Abyss Orb?",
    no_gold: "Come back with more gold.$R;",
    obtained: "You obtained the blue Abyss Orb.",
};

/// Force Master Woman (11003694), Infinite Corridor B41F (map 20070050): sells the blue Abyss Orb for gold.
pub const FORCE_MASTER_WOMAN: EventDef =
    event_def(11003694, "Script.DualJobQuest.S11003694", EventKind::Npc, force_master_woman);

fn force_master_woman(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { sell_orb(ctx, &FORCE_MASTER_SALE).await })
}

// ---- Abyss Lobby: Gildarts (11004442) -------------------------------------------------------------------------------

const GILDARTS_ID: u32 = 11004442;
const GILDARTS_TITLE: &str = "Gildarts";
const COFFIN_COST: i64 = 100000;

/// Gildarts (11004442), Abyss Lobby (map 30280000): sells the Abyss Sealed Coffin for gold.
pub const GILDARTS: EventDef = event_def(GILDARTS_ID, "Script.DualJobQuest.S11004442", EventKind::Npc, gildarts);

fn gildarts(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (started, orb, coffin) =
            ctx.pc_mut(|pc| (pc.c_mask.test_flag(DJQuest::SwitchStarted), pc.c_int[GREEN_ORB_KEY], pc.c_int[COFFIN_KEY]))?;
        if !started {
            return ctx.say_npc_t(GILDARTS_ID, 131, "The Abyss wares aren't for everyone.$R;", GILDARTS_TITLE);
        }
        if orb >= 1 {
            return ctx.say_npc_t(GILDARTS_ID, 131, "You already have the green Abyss Orb.$R;", GILDARTS_TITLE);
        }
        if coffin >= 1 {
            return ctx.say_npc_t(GILDARTS_ID, 131, "You've already bought a sealed coffin.$R;Have the Box Girl on B41F open it.$R;", GILDARTS_TITLE);
        }
        ctx.say_npc_t(GILDARTS_ID, 131, "The Abyss Sealed Coffin, eh? Dangerous goods.$R;It'll cost you 100000 gold.$R;", GILDARTS_TITLE)?;
        if ctx.select("Buy the Abyss Sealed Coffin?", "", &["Yes", "No"]).await? != 1 {
            return Ok(());
        }
        // security: coffin and orb are re-checked after the menu wait, so a second purchase cannot take the gold again
        let (held, paid) = ctx.pc_mut(|pc| {
            if pc.c_int[GREEN_ORB_KEY] >= 1 || pc.c_int[COFFIN_KEY] >= 1 {
                return (true, false);
            }
            if pc.gold() < COFFIN_COST {
                return (false, false);
            }
            pc.set_gold(pc.gold() - COFFIN_COST);
            pc.c_int[COFFIN_KEY] = 1;
            (false, true)
        })?;
        if held {
            return Ok(());
        }
        if !paid {
            return ctx.say_npc_t(GILDARTS_ID, 131, "Not enough gold. The Abyss waits for no one.$R;", GILDARTS_TITLE);
        }
        ctx.say_npc_t(GILDARTS_ID, 131, "There you go. Take it to the Box Girl on B41F —$R;she loves opening things.$R;", GILDARTS_TITLE)
    })
}

// ---- Farmer's Farm: Farm Manager (11000537) -------------------------------------------------------------------------

/// Farm Manager (11000537), Farmer's Farm (map 10017001): warps back to the plains; GMs can also exchange seeds.
pub const FARM_MANAGER: EventDef = event_def(11000537, "Script.M10017001.S11000537", EventKind::Npc, farm_manager);

fn gm_level(ctx: &mut ScriptCtx) -> Result<u8, ScriptError> {
    ctx.with(|w, h| h.sid.and_then(|s| w.session(s).ok()).and_then(|s| s.account.as_ref()).map_or(0, |a| a.gm_level))
}

fn farm_manager(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if gm_level(ctx)? >= 1 {
            return match ctx.select("Going back?", "", &["Go back", "Exchange seeds", "Not yet"]).await? {
                1 => ctx.warp(10017000, 134, 69),
                2 => ctx.synthese(2025, 1, false).await,
                _ => Ok(()),
            };
        }
        if ctx.select("Going back?", "", &["Go back", "Not yet"]).await? == 1 {
            ctx.warp(10017000, 134, 69)?;
        }
        Ok(())
    })
}

// ---- Farmer's Farm: Trash Can (12000130, 12000131) ------------------------------------------------------------------

/// Trash Can (12000130), Farmer's Farm (map 10017001): discards items through a trade window; part of the Nekomata
/// Momo quest.
pub const TRASH_CAN_130: EventDef = event_def(12000130, "Script.M10017001.S12000130", EventKind::Npc, trash_can);
/// Trash Can (12000131), Farmer's Farm (map 10017001): discards items through a trade window; part of the Nekomata
/// Momo quest.
pub const TRASH_CAN_131: EventDef = event_def(12000131, "Script.M10017001.S12000131", EventKind::Npc, trash_can);

fn trash_can(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (used, momo_heart, momo_start, momo_open) = ctx.pc_mut(|pc| {
            let (a, c) = (&pc.a_mask, &pc.c_mask);
            let big = pc.fame() > 9 && pc.level() > 19;
            (
                c.test_flag(World_01::UsedTrashCan),
                a.test_flag(Neko_06::AnzuQuestStarted)
                    && !a.test_flag(Neko_06::GotAnzu)
                    && a.test_flag(Neko_01::MomokoQuestDone)
                    && c.test_flag(Neko_06::LearnedRecoveryMethod)
                    && !c.test_flag(Neko_06::GotMomokoShard),
                !a.test_flag(Neko_01::MomokoQuestStarted) && !a.test_flag(Neko_01::MomokoQuestDone) && big,
                !a.test_flag(Neko_01::MomokoQuestDone) && !a.test_flag(Neko_01::GotUnknownWhiskers) && big,
            )
        })?;
        if !used {
            return first_trash_can_use(ctx).await;
        }
        if momo_heart {
            return momo_heart_recovered(ctx);
        }
        if momo_start {
            ctx.pc_mut(|pc| pc.a_mask.set_flag(Neko_01::MomokoQuestStarted, true))?;
            ctx.say_npc_t(0, 65535, "Meow!$R;", " ")?;
            ctx.say_npc_t(0, 65535, "...?!$R;", " ")?;
            return ctx.say_npc_t(0, 65535, "Where is that crying coming from...?$R;", " ");
        }
        if momo_open {
            unknown_whiskers(ctx)?;
        }
        ctx.pc_mut(|pc| pc.c_int["Disposition"] += 1)?;
        trash_trade(ctx).await
    })
}

/// Opens the trade window; whatever is handed over is gone.
async fn trash_trade(ctx: &mut ScriptCtx) -> ScriptResult {
    let name = npc_name(ctx.here().event_id);
    ctx.npc_trade(&name).await?;
    Ok(())
}

/// The first use: the rules of the trash bin, then the trade window.
async fn first_trash_can_use(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(World_01::UsedTrashCan, true))?;
    ctx.say_npc_t(0, 65535, "This is the 'trash bin'.$R;To keep this world clean,$R;please throw trash into the bin.$R;$RGod is watching over you anytime, anywhere.$R;", " ")?;
    match ctx.select("Would you like to see the instructions?", "", &["View", "Skip"]).await? {
        1 => {
            ctx.say_npc_t(0, 65535, "You can throw anything into the trash bin.$R;$REven special items that normally cannot be discarded$R;can be thrown into the trash bin.$R;$PDiscarded items$R;can NEVER be recovered.$R;$RBe careful when discarding items!$R;$PIf you consider it trash,$R;even if it was originally expensive,$R;it's just trash.$R;$PTrash can be thrown away through the trade window.$R;$PDrag the items you want to discard to the trade window,$R;press 'Confirm' and 'Trade'.$R;", " ")?;
            trash_trade(ctx).await
        }
        2 => trash_trade(ctx).await,
        _ => Ok(()),
    }
}

/// Momo's heart is found in the trash bin during the Anzu quest.
fn momo_heart_recovered(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.wait(990)?;
    ctx.show_effect(5058)?;
    ctx.wait(990)?;
    ctx.show_effect(5179)?;
    ctx.wait(1980)?;
    ctx.say_npc_t(0, 131, "(...Ah!$R;$RSomehow there's a nostalgic feeling...?!$R;$RThis presence... is Momo!!)$R;", " ")?;
    ctx.say_npc_t(0, 131, "Nyaaa~~~n!$R;", " ")?;
    ctx.wait(990)?;
    ctx.play_sound(4012, false, 100, 50)?;
    ctx.show_effect(4131)?;
    ctx.wait(5940)?;
    ctx.say_npc_t(0, 131, "Recovered the heart of$R'Burdened Demon - Nekomata (Momo)'!$R;", " ")?;
    ctx.say_npc_t(0, 131, "Big sister!$R;", "Nekomata (Anzu)")?;
    ctx.say_npc_t(0, 131, "Anzu!?$R;$RHuh? ...What was I doing...?$R;$RWhy am I in a trash bin...$R;", "Nekomata (Momo)")?;
    ctx.say_npc_t(0, 131, "(...Thank goodness.)$R;", " ")?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_06::GotMomokoShard, true))
}

/// A 9% chance per visit to find the whiskers of the unknown object, once per account.
fn unknown_whiskers(ctx: &mut ScriptCtx) -> ScriptResult {
    const WHISKERS: u32 = 10035610;
    if ctx.random(1, 100)? >= 10 || !ctx.check_inventory(WHISKERS, 1)? {
        return Ok(());
    }
    ctx.pc_mut(|pc| pc.a_mask.set_flag(Neko_01::GotUnknownWhiskers, true))?;
    ctx.say_npc_t(0, 65535, "...?$R;", " ")?;
    ctx.say_npc_t(0, 65535, "What was that flash...?$R;", " ")?;
    ctx.play_sound(2040, false, 100, 50)?;
    // gift: once per account, guarded by `GotUnknownWhiskers` set above in this segment
    ctx.give_item(WHISKERS, 1, 0, 0)?;
    ctx.say_npc_t(0, 65535, "Obtained 'Whiskers of Unknown Object'!$R;", " ")
}

// ---- Ruins Entrance Plaza: the army knights (11000904, 11000909, 11000908, 11001576) --------------------------------

/// East Army Knight Member (11000904), Ruins Entrance Plaza (map 20080012): the ruins extermination quest counter.
pub const EAST_ARMY_KNIGHT: EventDef = EventDef {
    texts: QuestTexts {
        not_enough_quest_point: "The investigation is going smoothly$R;There is nothing to help with right now$R;Come back later$R;",
        least_quest_point: 3,
        quest_failed: "Did you fail?$R;Don't worry too much about it$R;Coming back safely is the greatest result of all$R;",
        already_has_quest: "I'm sorry$R;But the quest isn't finished yet!$R;",
        got_normal_quest: "Here we offer extermination quests$R;for \"parties\"$R;$PIf even one party member accepts$R;the same quest$R;the kill counts can be shared$R;$RWork together! Do your best!$R;$RWell then... I'm counting on you!$R;",
        quest_completed: "Good work$R;It seems you succeeded$R;$RPlease accept your reward$R;",
        quest_canceled: "Is that so?$R;Then it can't be helped$R;",
        quest_too_easy: "If it feels dangerous, don't push yourself$R;Withdraw immediately, understood?$R;",
        ..QuestTexts::DEFAULT
    },
    ..event_def(11000904, "Script.M20080012.S11000904", EventKind::Npc, east_army_knight)
};

fn east_army_knight(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let first = ctx.pc_mut(|pc| {
            let first = !pc.c_mask.test_flag(INSD::TalkedToEastLegion);
            if first {
                pc.c_mask.set_flag(INSD::TalkedToEastLegion, true);
            }
            first
        })?;
        if first {
            ctx.say(131, "Thank you for your help$R;$RThis is the entrance to the underground ruins$R;There are entrances on the east, west, and north$R;When leaving, please use the southern entrance$R;$PWhat we need your help with this time is$R;exterminating the monsters obstructing$R;the investigation. An extermination quest$R;")?;
        } else {
            ctx.say(131, "Because of the monsters inside$R;the investigation is in serious trouble$R;$RWhere on earth are they coming from?$R;")?;
            ctx.say(131, "Please lend us your aid$R;")?;
        }
        if ctx.select("What would you like to do?", "", &["Quest counter", "Nothing"]).await? == 1 {
            ctx.say(131, "This consumes \"3\" quest points$R;")?;
            ctx.handle_quest(38).await?;
        }
        Ok(())
    })
}

/// North Army Knight Member (11000909), Ruins Entrance Plaza (map 20080012): a warning about the ruins.
pub const NORTH_ARMY_KNIGHT: EventDef = event_def(11000909, "Script.M20080012.S11000909", EventKind::Npc, north_army_knight);

fn north_army_knight(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "Thanks for helping out$R;$RThe inside is vast, take care not to get lost$R;") })
}

/// South Army Knight Member (11000908), Ruins Entrance Plaza (map 20080012): points to the way out.
pub const SOUTH_ARMY_KNIGHT: EventDef = event_def(11000908, "Script.M20080012.S11000908", EventKind::Npc, south_army_knight);

fn south_army_knight(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "If you wish to return, please go this way$R;$PAh~ it feels like I just came back$R;from exploring the ruins myself$R;")
    })
}

/// West Army Knight Member (11001576), Ruins Entrance Plaza (map 20080012): says nothing.
pub const WEST_ARMY_KNIGHT: EventDef = event_def(11001576, "Script.M20080012.S11001576", EventKind::Npc, no_op);

// ---- Tamer second exam venue (20070103, 20070104) -------------------------------------------------------------------

/// Arc (11001377), Second Exam Venue (map 20070103): lost in the maze.
pub const ARC: EventDef = event_def(11001377, "Script.M20070103.S11001377", EventKind::Npc, arc);

fn arc(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_t(134, "Argh! Why is this place$R;so complicated!$R;$RWhere's the goal!?$R;", "Arc") })
}

/// Dark Drago (11001378), Second Exam Venue (map 20070103): growls.
pub const DARK_DRAGO: EventDef = event_def(11001378, "Script.M20070103.S11001378", EventKind::Npc, dark_drago);

fn dark_drago(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_t(131, "Graah$R;", "Dark Drago") })
}

/// Dark Drago (11001379), Second Exam Venue (map 20070103): growls.
pub const DARK_DRAGO_2: EventDef = event_def(11001379, "Script.M20070103.S11001379", EventKind::Npc, dark_drago_2);

fn dark_drago_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_t(131, "Graah......$R;", "Dark Drago") })
}

/// The exam Drago lent for the first test
const EXAM_DRAGO: u32 = 10052310;

/// Flam (11001375), Second Exam Venue (map 20070103): the goal of the first Tamer test; takes back the exam Drago,
/// passes the test within 4 minutes of its start and warps back to the Breeder Guild.
pub const FLAM: EventDef = event_def(11001375, "Script.M20070103.S11001375", EventKind::Npc, flam);

/// True when `TIME` (the test start, unix seconds) is less than 4 minutes ago; `None` when it holds no time.
fn within_four_minutes(time: &str) -> Option<bool> {
    let start: u64 = time.trim().parse().ok()?;
    let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();
    Some(start + 240 > now)
}

fn flam(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (held, pet) = ctx.pc_mut(|pc| {
            let held = pc.inventory.get_item_by(EXAM_DRAGO, lumeris_db::item::SearchType::ItemId).map_or(0, |i| i.stack);
            (held, pc.inventory.equipment(EquipSlot::Pet).map(|i| i.id))
        })?;
        if held == 0 && pet.is_some_and(|p| p != EXAM_DRAGO) {
            return ctx.warp(30130001, 3, 2);
        }
        let returned = held > 0 || pet == Some(EXAM_DRAGO);
        if pet == Some(EXAM_DRAGO) {
            ctx.take_equipment(EquipSlot::Pet)?;
            // security: the exam mount pet is back, so a new one may be issued
            ctx.pc_mut(|pc| pc.c_str[PET_OUT] = String::new())?;
        }
        take_exam_drago(ctx)?;
        let (started, time) = ctx.pc_mut(|pc| (pc.c_mask.test_flag(Jjxs::FirstTestStarted), pc.c_str["TIME"].clone()))?;
        if started {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Jjxs::FirstTestStarted, false))?;
            // security: the first test passes only when the exam mount pet is handed back
            if within_four_minutes(&time) == Some(true) && returned {
                ctx.say_t(131, "Make sure you're properly mounted.$R;Otherwise I won't pass you.$R;", "Flam")?;
                ctx.pc_mut(|pc| pc.c_mask.set_flag(Jjxs::FirstTestPassed, true))?;
                take_exam_drago(ctx)?;
                ctx.say_t(131, "Congratulations, for now you've$R;cleared the first stage.$R;$RThis exam still continues, so$R;don't let your guard down.$R;", "Flam")?;
            } else {
                ctx.say_t(131, "Too bad...$R;", "Flam")?;
            }
        }
        ctx.warp(30130001, 3, 2)
    })
}

/// Takes one exam Drago from the bag; nothing happens without one.
fn take_exam_drago(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.count_item(EXAM_DRAGO)? >= 1 {
        ctx.take_item(EXAM_DRAGO, 1)?;
        // security: the exam mount pet is back, so a new one may be issued
        ctx.pc_mut(|pc| pc.c_str[PET_OUT] = String::new())?;
    }
    Ok(())
}

/// Ion (11001376), Second Exam Venue (map 20070103): a fellow examinee.
pub const ION: EventDef = event_def(11001376, "Script.M20070103.S11001376", EventKind::Npc, ion);

fn ion(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "Oh, you're the one who took$R;the interview with me, right?$R;$RI'm Ion, nice to meet you.$R;$PPhew, looks like I can$R;make it to the goal somehow.$R;$RLet's both do our best to the end.$R;",
            "Ion",
        )
    })
}

/// Arc (11001382), Second Exam Venue (map 20070104): running out of time.
pub const ARC_2: EventDef = event_def(11001382, "Script.M20070104.S11001382", EventKind::Npc, arc_2);

fn arc_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(134, "It's no use! I'm running out of time!$R;What, what, what should I do!?$R;", "Arc")?;
        if ctx.select("What do you do?", "", &["Ignore him", "Encourage him"]).await? == 2 {
            ctx.say_t(134, "Who the heck are you!?$R;Argh, I might really be done for!$R;", "Arc")?;
        }
        Ok(())
    })
}

pub static EVENTS: &[EventDef] = &[
    ORTHOS,
    SENIOR_WARRIOR,
    SENIOR_WARRIOR_2,
    WARRIOR_CHIEF,
    FRAISE,
    BOX_GIRL,
    CLUMSY_MERCHANT,
    DUSTIN,
    FORCE_MASTER_WOMAN,
    GILDARTS,
    FARM_MANAGER,
    TRASH_CAN_130,
    TRASH_CAN_131,
    EAST_ARMY_KNIGHT,
    NORTH_ARMY_KNIGHT,
    SOUTH_ARMY_KNIGHT,
    WEST_ARMY_KNIGHT,
    ARC,
    DARK_DRAGO,
    DARK_DRAGO_2,
    FLAM,
    ION,
    ARC_2,
];
