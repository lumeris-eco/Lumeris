//! Quest maps: a `start_event` chain (Helm -> Emil, Katy series) and the dual-job switch boss gate (instance, mob
//! death callback, two timers, announces).

use futures::future::BoxFuture;
use lumeris_db::ids::ActorKey;
use lumeris_map_core::combat::MobCallbackKind;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::timers::TimerKey;
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};

use crate::bases::owns_instance;
use crate::flags::{DJQuest, Neko_06};

// ---- Marsha's Flying Garden (50038000) -------------------------------------------------------------------------

/// Helm (11001349), Marsha's Flying Garden (map 50038000): hands over to Emil.
pub const HELM: EventDef = event_def(11001349, "Script.M50038000.S11001349", EventKind::Npc, helm);

fn helm(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.start_event(EMIL_ID) })
}

const EMIL_ID: u32 = 11001345;

/// Emil (11001345), Marsha's Flying Garden (map 50038000): the Anzu part of the Katy quest series.
pub const EMIL: EventDef = event_def(EMIL_ID, "Script.M50038000.S11001345", EventKind::Npc, emil);

fn emil(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        use Neko_06::*;
        let (a_started, a_got, c_emil, c_marsha, c_search, c_tito, name) = ctx.pc_mut(|pc| {
            let (a, c) = (&pc.a_mask, &pc.c_mask);
            (
                a.test_flag(AnzuQuestStarted),
                a.test_flag(GotAnzu),
                c.test_flag(TalkedToEmil),
                c.test_flag(TalkedToMarsha),
                c.test_flag(SearchAis),
                c.test_flag(TalkedToTito),
                pc.name.clone(),
            )
        })?;
        let open = a_started && !a_got && !c_search;
        if open && c_emil && c_marsha {
            ctx.say_t(111, "Ah, we've arrived above$RNorthern City.$R;", "Emir")?;
            if ctx.select("What will you do?", "", &["Disembark from the airship garden", "Not yet"]).await? == 1 {
                ctx.pc_mut(|pc| pc.c_mask.set_flag(SearchAis, true))?;
                ctx.say_t(
                    111,
                    "Icy Island is on the western shore$Rof 'Northern Limit', northwest from the airport.$R;$RWell, take care!$R;",
                    "Emir",
                )?;
                ctx.warp(10050000, 74, 141)?;
            }
        } else if open && c_emil {
            ctx.say_npc_t(EMIL_ID, 111, "......$R;", "Emir")?;
            ctx.say_npc_t(0, 111, "(Ah... he's lost in thought.)$R;", " ")?;
        } else if open && c_tito && !c_emil {
            let e = |ctx: &mut ScriptCtx, m: &str| ctx.say_npc_t(EMIL_ID, 111, m, "Emir");
            let n = |ctx: &mut ScriptCtx, m: &str, t: &str| ctx.say_npc_t(0, 111, m, t);
            e(ctx, "Huh!?$RIt's a Nekomata!?$R;$RWhy is one on this airship garden?$RDid you get separated from your master?$R;$PWhat a cute Nekomata.$RIs it a girl...$R;")?;
            n(ctx, "I'm a boy!!$R;", "Nekomata (Kyou)")?;
            e(ctx, "Whoa! It spoke human words!?$R;$R...Is this a new kind of marionette?$R;")?;
            n(ctx, "I told Emir everything that has happened.$R;", " ")?;
            e(ctx, &format!("So you're {name}.$R;$RWow,$Rso this is how you ended up as a Nekomata,$R;$Rthere really are strange things in this world.$R;$P...Yes,$Rthis airship garden is on its way to Northern$Ron a request from Goldau.$R;$RTo the airport in front of Northern City, right?$RI'll take you there.$R;"))?;
            n(ctx, "Thanks~ Emir♪$R;", "Nekomata (Kyou)")?;
            n(ctx, "...Huh? Speaking of which, where's Martha?$R;", " ")?;
            e(ctx, "She wanted some time alone$Rso she's inside the house.$R;$R...Martha hasn't been doing well lately.$R;")?;
            n(ctx, "......$R;", " ")?;
            n(ctx, "It's Emir's fault!$R;", "Nekomata (Kyou)")?;
            ctx.say_npc_t(0, 131, "Whoaaa!! Out loud!$RAnd in human words!!$R;$RAlso,$Rdon't say what I'm thinking!$R;", " ")?;
            n(ctx, "But I can hear it.$R;", "Nekomata (Kyou)")?;
            e(ctx, "Eh!? ...My... my fault?$R;$R......$R;")?;
            n(ctx, "No! That just now! Forget what I just said!!$R;$RKyou~~!!$R;", " ")?;
            n(ctx, "Hmph.$R;", "Nekomata (Kyou)")?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(TalkedToEmil, true))?;
        }
        Ok(())
    })
}

// ---- Infinite Corridor, basement 41: Abyss Investigator Romell (11004434) ---------------------------------------

const ROMELL: u32 = 11004434;
const TITLE: &str = "Abyss Investigator Romell";
/// Warped Abyss battle map (template)
pub const BATTLE_TEMPLATE: i32 = 20216001;
/// Old Scratch
pub const BOSS_MOB: u32 = 17150003;
pub const EXIT_MAP: u32 = 20070050;
const TIME_LIMIT_MS: i32 = 1_800_000;
const INST: &str = "DJ_switch_inst";
const KILLED: &str = "DJ_switchboss_killed";
const ORBS: [&str; 4] = ["DJ_abyss_red", "DJ_abyss_blue", "DJ_abyss_green", "DJ_abyss_yellow"];

/// Abyss Investigator Romell (11004434): the gate to the dual-job switch boss.
pub const ROMELL_EVENT: EventDef = event_def(ROMELL, "Script.DualJobQuest.S11004434", EventKind::Npc, romell);

fn romell(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (started, done, killed, orbs) = ctx.pc_mut(|pc| {
            (
                pc.c_mask.test_flag(DJQuest::SwitchStarted),
                pc.c_mask.test_flag(DJQuest::SwitchBossDone),
                pc.c_int[KILLED],
                ORBS.map(|k| pc.c_int[k]),
            )
        })?;
        if !started {
            return ctx.say_npc_t(ROMELL, 131, "The Abyss back layer is sealed to you.$R;Speak with Fraise in Uptown if you wish to$R;change your dual job.$R;", TITLE);
        }
        if done {
            return ctx.say_npc_t(ROMELL, 131, "You hold the Conversion Orb. Return to Fraise$R;to choose your new dual job.$R;", TITLE);
        }
        if killed == 1 {
            ctx.pc_mut(|pc| {
                pc.c_int[KILLED] = 0;
                pc.c_mask.set_flag(DJQuest::SwitchBossDone, true);
            })?;
            ctx.show_effect(4161)?;
            return ctx.say_npc_t(ROMELL, 131, "Old Scratch is vanquished! Take this Conversion Orb.$R;Return to Fraise to walk a new path.$R;", TITLE);
        }
        if orbs.iter().any(|&n| n < 1) {
            let [r, b, g, y] = orbs;
            return ctx.say_npc_t(
                ROMELL,
                131,
                &format!("Bring me all four Abyss Orbs first:$R;red, blue, green, and yellow.$R;$RYou have — R:{r} B:{b} G:{g} Y:{y}$R;"),
                TITLE,
            );
        }
        ctx.say_npc_t(
            ROMELL,
            131,
            "All four orbs... good. Beyond lies Old Scratch.$R;This battle allows a party, but tread carefully —$R;you'll need both physical and magical might.$R;You have 30 minutes.$R;",
            TITLE,
        )?;
        if ctx.select("Enter the Abyss battle?", "", &["Yes, I'm ready", "Not yet"]).await? != 1 {
            return Ok(());
        }
        // security: the orbs are re-checked after the menu wait, so orbs spent meanwhile allow no entry
        if ctx.pc_mut(|pc| ORBS.iter().any(|k| pc.c_int[*k] < 1))? {
            return Ok(());
        }
        ctx.pc_mut(|pc| ORBS.iter().for_each(|k| pc.c_int[*k] = 0))?;
        // security: a slot whose instance is gone, or now another character's, gets a fresh instance; the PC is never
        // warped into a map that is not its own
        let cur = ctx.pc_mut(|pc| pc.t_int[INST])?;
        if !owns_instance(ctx, cur)? {
            let inst = ctx.create_map_instance(BATTLE_TEMPLATE, EXIT_MAP, 1, 24, true, 1, false)?;
            ctx.pc_mut(|pc| {
                pc.t_int[INST] = inst;
                pc.c_int[KILLED] = 0;
            })?;
            ctx.spawn_mob(inst as u32, 80, 80, BOSS_MOB, 1, Some((on_old_scratch_die, MobCallbackKind::Dying)))?;
            let key = ctx.add_timer("DJSwitchLimit", 10000, TIME_LIMIT_MS, true, true, true, on_time_limit)?;
            ctx.activate_timer(&key)?;
        }
        let inst = ctx.pc_mut(|pc| pc.t_int[INST])?;
        ctx.warp(inst as u32, 80, 90)
    })
}

/// The boss's dying callback; the run's PC is the last hitter.
fn on_old_scratch_die(ctx: &mut ScriptCtx, mob: ActorKey, last_hit: Option<ActorKey>) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if last_hit.is_none() {
            return Ok(());
        }
        // security: only the chamber's owner earns the kill, so a party member who paid no orbs gets no conversion
        let here = ctx.with(|w, _| w.resolve(mob).map(|a| a.actor.map_id))?;
        let inst = ctx.pc_mut(|pc| pc.t_int[INST])? as u32;
        if inst == 0 || here != Some(inst) {
            return Ok(());
        }
        ctx.pc_mut(|pc| pc.c_int[KILLED] = 1)?;
        ctx.delete_timer("DJSwitchLimit")?;
        ctx.show_effect(4161)?;
        ctx.announce(inst, "Old Scratch falls! Return to Romell. The chamber closes in 20 seconds.")?;
        let key = ctx.add_timer("DJSwitchClose", 10000, 5000, true, true, true, on_chamber_close)?;
        ctx.activate_timer(&key)
    })
}

/// The time-limit timer; the run's PC is the timer's invoker.
fn on_time_limit(ctx: &mut ScriptCtx, key: TimerKey) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.deactivate_timer(&key)?;
        let inst = ctx.pc_mut(|pc| pc.t_int[INST])?;
        if inst == 0 {
            return Ok(());
        }
        ctx.announce(inst as u32, "Time is up. The Abyss chamber collapses!")?;
        ctx.wait(3000)?;
        ctx.delete_map_instance(inst)?;
        ctx.pc_mut(|pc| pc.t_int.remove(INST))?;
        Ok(())
    })
}

/// The chamber-close timer after the kill.
fn on_chamber_close(ctx: &mut ScriptCtx, key: TimerKey) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.deactivate_timer(&key)?;
        let inst = ctx.pc_mut(|pc| pc.t_int[INST])?;
        ctx.announce(inst as u32, "The chamber closes.")?;
        ctx.wait(15000)?;
        if inst != 0 {
            ctx.delete_map_instance(inst)?;
            ctx.pc_mut(|pc| pc.t_int.remove(INST))?;
        }
        Ok(())
    })
}
