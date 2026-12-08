//! ECO Hot Springs residents who only end the dialog, and the Abyss of ECO Town: the dragon dungeon entrance with
//! its instance, boss kill and collapse timers, the exit portal, the Emil Dragon King and the residents.

use futures::future::BoxFuture;
use lumeris_db::ids::ActorKey;
use lumeris_db::quest::{QUEST_STATUS_COMPLETED, QUEST_STATUS_OPEN};
use lumeris_map_core::combat::MobCallbackKind;
use lumeris_map_core::combat::geom::get_xy_diff;
use lumeris_map_core::pc::info::send_announce;
use lumeris_map_core::quest::quest::{event_mob_killed, quest_mob_killed};
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::timers::TimerKey;
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_map_core::world::spatial::get_actors_area;
use lumeris_scripts::bases::{instance_of, owns_instance};
use lumeris_scripts::flags::ECOchen;

/// An NPC that only ends the dialog.
fn nothing(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

// ---- ECO Hot Springs (31303000) ---------------------------------------------------------------------------------

/// Bathing Girl (11001868), ECO Hot Springs (map 31303000): ends the dialog.
pub const BATHING_GIRL: EventDef = event_def(11001868, "Script.M31303000.S11001868", EventKind::Npc, nothing);
/// Bunny Girl (11001942), ECO Hot Springs (map 31303000): ends the dialog.
pub const BUNNY_GIRL: EventDef = event_def(11001942, "Script.M31303000.S11001942", EventKind::Npc, nothing);
/// Cat Spirit (Albino) (11001947), ECO Hot Springs (map 31303000): ends the dialog.
pub const CAT_SPIRIT_ALBINO: EventDef = event_def(11001947, "Script.M31303000.S11001947", EventKind::Npc, nothing);
/// Confused Girl (11001869), ECO Hot Springs (map 31303000): ends the dialog.
pub const CONFUSED_GIRL: EventDef = event_def(11001869, "Script.M31303000.S11001869", EventKind::Npc, nothing);
/// Dominion Adventurer (11001945), ECO Hot Springs (map 31303000): ends the dialog.
pub const DOMINION_ADVENTURER: EventDef = event_def(11001945, "Script.M31303000.S11001945", EventKind::Npc, nothing);
/// Emil Adventurer (11001943), ECO Hot Springs (map 31303000): ends the dialog.
pub const EMIL_ADVENTURER: EventDef = event_def(11001943, "Script.M31303000.S11001943", EventKind::Npc, nothing);
/// Interesting Man (11001946), ECO Hot Springs (map 31303000): ends the dialog.
pub const INTERESTING_MAN: EventDef = event_def(11001946, "Script.M31303000.S11001946", EventKind::Npc, nothing);
/// Gambler Dyne (11001941), ECO Hot Springs (map 31303000): ends the dialog.
pub const GAMBLER_DYNE: EventDef = event_def(11001941, "Script.M31303000.S11001941", EventKind::Npc, nothing);
/// Old Man Bathing in Hot Spring (11001726), ECO Hot Springs (map 31303000): ends the dialog.
pub const HOT_SPRING_GRANDPA: EventDef = event_def(11001726, "Script.M31303000.S11001726", EventKind::Npc, nothing);
/// Kilio's Fan (11001871), ECO Hot Springs (map 31303000): ends the dialog.
pub const KILIO_FAN: EventDef = event_def(11001871, "Script.M31303000.S11001871", EventKind::Npc, nothing);
/// Knowledgeable Debay (11001870), ECO Hot Springs (map 31303000): ends the dialog.
pub const KNOWLEDGEABLE_DEBAY: EventDef = event_def(11001870, "Script.M31303000.S11001870", EventKind::Npc, nothing);
/// Glowing Girl (11001872), ECO Hot Springs (map 31303000): ends the dialog.
pub const GLOWING_GIRL: EventDef = event_def(11001872, "Script.M31303000.S11001872", EventKind::Npc, nothing);
/// Tedanian Adventurer (11001944), ECO Hot Springs (map 31303000): ends the dialog.
pub const TEDANIAN_ADVENTURER: EventDef = event_def(11001944, "Script.M31303000.S11001944", EventKind::Npc, nothing);
/// Welcome Bunny? (11001950), ECO Hot Springs (map 31303000): ends the dialog.
pub const WELCOME_BUNNY: EventDef = event_def(11001950, "Script.M31303000.S11001950", EventKind::Npc, nothing);

// ---- Abyss (21193000): dragon dungeon entrance ------------------------------------------------------------------

pub const ABYSS_MAP: u32 = 21193000;
/// Dragon's lair (template)
pub const LAIR_TEMPLATE: i32 = 60908000;
/// The exit portal shown after the boss kill.
pub const EXIT_EVENT: u32 = 5000000;
/// The instance id of the PC's lair for quest 25200003 and 25200004.
pub const ARMS_01: &str = "LV99_ARMS_01";
pub const ARMS_02: &str = "LV99_ARMS_02";
pub const WATER_DRAGON_QUEST: u32 = 25200003;
pub const SERIOUS_DRAGON_QUEST: u32 = 25200004;
/// Lair collapse without a kill, in ms (just under two hours).
const AUTO_COLLAPSE_MS: i32 = 7170000;

/// Abyss Entrance (11001825), Abyss (map 21193000): warps to an open dragon lair of the PC or a party member, or
/// creates the PC's lair for an open dragon quest.
pub const ABYSS_ENTRANCE: EventDef = event_def(11001825, "Script.M21193000.S11001825", EventKind::Npc, abyss_entrance);

fn abyss_entrance(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { warp_to_lair(ctx).await })
}

/// Open lairs as (owner name, instance id): the PC's own first, then those of online party members.
fn possible_lairs(ctx: &mut ScriptCtx) -> Result<Vec<(String, i32)>, lumeris_map_core::script::ScriptError> {
    ctx.with(|w, h| {
        let mut list = Vec::new();
        let Ok(p) = w.pc(h.pc) else { return list };
        for slot in [ARMS_01, ARMS_02] {
            // security: a slot whose instance is gone, or now another character's, is not offered
            if instance_of(w, p.t_int[slot], p.char_id) {
                list.push((p.name.clone(), p.t_int[slot]));
            }
        }
        if let Some((members, _)) = p.party_id.and_then(|id| lumeris_map_core::social::party::members_online(w, id)) {
            for k in members.into_iter().filter(|&k| k != h.pc) {
                let Ok(m) = w.pc(k) else { continue };
                for slot in [ARMS_01, ARMS_02] {
                    if instance_of(w, m.t_int[slot], m.char_id) {
                        list.push((m.name.clone(), m.t_int[slot]));
                    }
                }
            }
        }
        list
    })
}

async fn warp_to_lair(ctx: &mut ScriptCtx) -> ScriptResult {
    let lairs = possible_lairs(ctx)?;
    if lairs.len() == 1 {
        return ctx.warp(lairs[0].1 as u32, 87, 32);
    }
    if !lairs.is_empty() {
        let mut opts: Vec<&str> = lairs.iter().map(|(n, _)| n.as_str()).collect();
        opts.push("Don't go");
        let r = usize::from(ctx.select("Which dungeon to enter?", "", &opts).await?);
        // only the first eight lairs are selectable
        if !(1..=8).contains(&r) || r > lairs.len() {
            return Ok(());
        }
        let id = lairs[r - 1].1;
        // security: the lair is checked again after the menu; the party may have changed or the lair collapsed
        if !possible_lairs(ctx)?.iter().any(|&(_, i)| i == id) {
            return Ok(());
        }
        return ctx.warp(id as u32, 87, 32);
    }
    let Some((qid, status)) = ctx.pc_mut(|pc| pc.quest.as_ref().map(|q| (q.id, q.status)))? else {
        return ctx.say(131, "No quest!");
    };
    let (slot, mob, on_die, on_auto): (&str, u32, DieFn, TimerFn) = if qid == WATER_DRAGON_QUEST && status == QUEST_STATUS_OPEN {
        (ARMS_01, 14520000, die_01, auto_collapse_01)
    } else if qid == SERIOUS_DRAGON_QUEST && status == QUEST_STATUS_OPEN {
        (ARMS_02, 14520001, die_02, auto_collapse_02)
    } else {
        return ctx.say(131, "Quest error!");
    };
    // security: a slot whose instance is gone, or now another character's, gets a fresh instance; the PC is never
    // warped into a map that is not its own
    let cur = ctx.pc_mut(|pc| pc.t_int[slot])?;
    if !owns_instance(ctx, cur)? {
        let inst = ctx.create_map_instance_basic(LAIR_TEMPLATE, ABYSS_MAP, 126, 28, false)?;
        ctx.pc_mut(|pc| pc.t_int[slot] = inst)?;
        ctx.spawn_mob(inst as u32, 60, 60, mob, 1, Some((on_die, MobCallbackKind::Dying)))?;
        let name = if slot == ARMS_01 { "CollapseTimer_01" } else { "CollapseTimer_02" };
        let key = ctx.add_timer(name, 10000, AUTO_COLLAPSE_MS, true, true, true, on_auto)?;
        // security: the lair collapses even when its owner logs out before the timer fires
        ctx.timer_mut(&key, |t| t.instance = Some(inst as u32))?;
        ctx.activate_timer(&key)?;
    }
    let inst = ctx.pc_mut(|pc| pc.t_int[slot])?;
    ctx.warp(inst as u32, 87, 32)
}

type DieFn = lumeris_map_core::combat::MobCallback;
type TimerFn = lumeris_map_core::script::timers::TimerFn;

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
            send_announce(w, sid, "Distributing kill...");
            let (dx, dy) = get_xy_diff(info, (mx, my), (x, y));
            let range = f64::from(dx * dx + dy * dy).sqrt() as i32;
            send_announce(w, sid, &format!("Your distance from BOSS: {range}"));
            send_announce(w, sid, "Setting kill.....");
            event_mob_killed(w, sid, mob);
            quest_mob_killed(w, sid, mob, false);
            send_announce(w, sid, "Kill setting completed");
        }
    })
}

/// The boss's dying callback; the run's PC is the last hitter, whose lair id (0 when it is not the owner) names the
/// map that collapses.
async fn boss_down(ctx: &mut ScriptCtx, mob: ActorKey, slot: &str, timer: &str, cb: TimerFn) -> ScriptResult {
    set_mission_completed(ctx, mob)?;
    ctx.show_portal(60, 60, EXIT_EVENT, None)?;
    let inst = ctx.pc_mut(|pc| pc.t_int[slot])?;
    ctx.announce(inst as u32, "This map will collapse in 30 seconds")?;
    let key = ctx.add_timer(timer, 10000, 10000, true, true, true, cb)?;
    // security: the lair collapses even when its owner logs out before the timer fires
    ctx.timer_mut(&key, |t| t.instance = Some(inst as u32))?;
    ctx.activate_timer(&key)
}

fn die_01(ctx: &mut ScriptCtx, mob: ActorKey, last_hit: Option<ActorKey>) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if last_hit.is_none() {
            return Ok(());
        }
        boss_down(ctx, mob, ARMS_01, "Collapse_01", collapse_01).await
    })
}

fn die_02(ctx: &mut ScriptCtx, mob: ActorKey, last_hit: Option<ActorKey>) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if last_hit.is_none() {
            return Ok(());
        }
        boss_down(ctx, mob, ARMS_02, "Collapse_02", collapse_02).await
    })
}

/// Counts down and deletes the lair in `slot`; `from_30` adds the 30 second warning first. `wait` only sends the
/// wait packet, so the countdown runs at once.
async fn collapse(ctx: &mut ScriptCtx, key: &str, slot: &str, from_30: bool) -> ScriptResult {
    ctx.deactivate_timer(key)?;
    let inst = ctx.pc_mut(|pc| pc.t_int[slot])?;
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
    ctx.pc_mut(|pc| pc.t_int.remove(slot))?;
    Ok(())
}

fn collapse_01(ctx: &mut ScriptCtx, key: TimerKey) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { collapse(ctx, &key, ARMS_01, false).await })
}

fn collapse_02(ctx: &mut ScriptCtx, key: TimerKey) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { collapse(ctx, &key, ARMS_02, false).await })
}

fn auto_collapse_01(ctx: &mut ScriptCtx, key: TimerKey) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { collapse(ctx, &key, ARMS_01, true).await })
}

fn auto_collapse_02(ctx: &mut ScriptCtx, key: TimerKey) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { collapse(ctx, &key, ARMS_02, true).await })
}

/// Lair exit (5000000), dragon's lair: the portal back to the Abyss.
pub const LAIR_EXIT: EventDef = event_def(EXIT_EVENT, "Script.M21193000.SEXIT", EventKind::Npc, lair_exit);

fn lair_exit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // security: the portal works only inside an instance that exits to the Abyss, so the id is no free teleport
        let inside = ctx.with(|w, h| {
            w.pc(h.pc)
                .ok()
                .and_then(|p| w.maps.get(&p.map_id))
                .and_then(|m| m.inst.as_ref())
                .is_some_and(|i| i.exit_map == ABYSS_MAP)
        })?;
        if !inside {
            return Ok(());
        }
        ctx.warp(ABYSS_MAP, 126, 28)
    })
}

// ---- Abyss (21193000): residents ----------------------------------------------------------------------------------

/// Apprentice Artist (11001801), Abyss (map 21193000): one line of talk.
pub const APPRENTICE_ARTIST: EventDef = event_def(11001801, "Script.M21193000.S11001801", EventKind::Npc, apprentice_artist);

fn apprentice_artist(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(0, "What should I paint as a motif....$R;$RHow about this autumn scenery?$R;Or a sketch of a person?$R;Or perhaps the inside of my heart?$R;$PNo! That's too cliche!$R;$RShould I go with a creative idea,$R;or paint honestly from my heart....$R;$RI'm troubled! So troubled!$R;", "Apprentice Artist")
    })
}

/// Artist (11001802), Abyss (map 21193000): one line of talk.
pub const ARTIST: EventDef = event_def(11001802, "Script.M21193000.S11001802", EventKind::Npc, artist);

fn artist(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(0, "For me, art is$R;leaving my soul behind in this world.$R;$REven if I disappear from this world,$R;my soul will continue to live on....$R;$PIn my opinion, what's important when painting$R;is my own heart.$R;$RI am preparing my heart right now.$R;I'll start painting after that.$R;", "Artist")
    })
}

/// Dango Lover Man (11001796), Abyss (map 21193000): one line of talk.
pub const DANGO_LOVER_MAN: EventDef = event_def(11001796, "Script.M21193000.S11001796", EventKind::Npc, dango_lover_man);

fn dango_lover_man(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(0, "They say 'dango over flowers,' but$R;I'm getting tired of just eating dango.$R;$PI'd like to try a different kind of dango soon.$R;", "Dango Lover Man")
    })
}

/// Dango Lover Woman (11001797), Abyss (map 21193000): one line of talk.
pub const DANGO_LOVER_WOMAN: EventDef =
    event_def(11001797, "Script.M21193000.S11001797", EventKind::Npc, dango_lover_woman);

fn dango_lover_woman(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(0, "Dango are round, aren't they?$R;$RI think those curves are art.$R;So you should enjoy them with your eyes before eating.$R;$PDango that gives you double satisfaction....$R;$RAh,$R;what a wonderful food!$R;", "Dango Lover Woman")
    })
}

/// Man Gazing into the Distance (11001800), Abyss (map 21193000): one line of talk.
pub const DISTANCE_GAZING_MAN: EventDef =
    event_def(11001800, "Script.M21193000.S11001800", EventKind::Npc, distance_gazing_man);

fn distance_gazing_man(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(0, "Wow!$R;The sea is great!$R;$RIt's vast, it's cool, and summer means the sea!$R;$PLook at this, this blue sea!$R;$RCompared to this,$R;humans are$R;such tiny things!$R;", "Man Gazing into the Distance")
    })
}

/// Dozing Man (11001794), Abyss (map 21193000): one line of talk.
pub const DOZING_MAN: EventDef = event_def(11001794, "Script.M21193000.S11001794", EventKind::Npc, dozing_man);

fn dozing_man(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_t(0, "Snore snore....$R;$P....$R;$P......$R;$P.......hugh!$R;", "Dozing Man") })
}

/// Dozing Woman (11001795), Abyss (map 21193000): one line of talk.
pub const DOZING_WOMAN: EventDef = event_def(11001795, "Script.M21193000.S11001795", EventKind::Npc, dozing_woman);

fn dozing_woman(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(0, "Zzz....$R;$P....You thought I was sleeping, didn't you?$R;$PThat's right, I am sleeping.$R;$RZzz....$R;", "Dozing Woman")
    })
}

/// Dreamy Girl (11001823), Abyss (map 21193000): one line of talk.
pub const DREAMY_GIRL: EventDef = event_def(11001823, "Script.M21193000.S11001823", EventKind::Npc, dreamy_girl);

fn dreamy_girl(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(0, "They say if you throw a coin into this fountain,$R;your wish will come true.$R;$PI tried it too,$R;but I threw the coin in$R;before deciding what to wish for.$R;$RHmm, what should I wish for?$R;$P....But what's nice about these things$R;is the feeling of expectation that$R;your wish might come true~$R;$PI like the way expectations grow$R;in your mind like that.$R;$RThough of course it's better if it actually comes true.$R;", "Dreamy Girl")
    })
}

/// Man Eating (11001814), Abyss (map 21193000): one line of talk.
pub const EATING_MAN: EventDef = event_def(11001814, "Script.M21193000.S11001814", EventKind::Npc, eating_man);

fn eating_man(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(0, "Mmm! Delicious!$R;$RAs expected, just the kind of restaurant I had my eye on!$R;$POops, I need to calm down and savor it properly!$R;$RI must savor this blissful time too.$R;", "Man Eating")
    })
}

// ---- Abyss (21193000): Emil Dragon King ---------------------------------------------------------------------------

const KING: &str = "Emil Dragon King";
const UNLEASH: &str = "Want to unleash the weapon's power?";
/// Price of a lesser unsealing, in ecoin.
pub const UNSEAL_ECOIN: u32 = 10000;
/// Ancient weapons for the full unsealing after the serious fight: (ancient weapon, unsealed weapon).
pub const TRUE_RELEASE: [(u32, u32); 3] = [(10067600, 60021500), (10067700, 60061700), (10067800, 60061800)];
/// Ancient weapons that open the lesser unsealing after the easy fight.
const WATER_TRIGGER: [u32; 17] = [
    10067900, 10068000, 10068100, 10068200, 10068300, 10068400, 10068500, 10068600, 10068700, 10068800, 10068900,
    10069100, 10069200, 10069300, 10069400, 10069500, 10069600,
];
/// Lesser unsealing, checked in order: (ancient weapon, unsealed weapon, count given).
pub const RELEASE: [(u32, u32, u16); 18] = [
    (10067900, 60024600, 1),
    (10068000, 60024700, 1),
    (10068100, 60024800, 1),
    (10068200, 60024900, 1),
    (10068300, 60052200, 1),
    (10068400, 60052300, 1),
    (10068500, 60043900, 1),
    (10068600, 60044000, 1),
    (10068700, 60071700, 1),
    (10068800, 60084600, 1),
    (10068900, 60092800, 1),
    (10069000, 60092900, 1),
    (10069100, 60093000, 1),
    (10069200, 60093200, 1),
    (10069300, 61030200, 1),
    (10069400, 61040600, 1),
    (10069500, 61011200, 200),
    (10069600, 61050057, 200),
];

/// Emil Dragon King (11001789), Abyss (map 21193000): the dragon fight quests and the ancient weapon unsealing.
pub const EMIL_DRAGON: EventDef = event_def(11001789, "Script.M21193000.S11001789", EventKind::Npc, emil_dragon);

fn holds_any(ctx: &mut ScriptCtx, items: &[u32]) -> Result<bool, lumeris_map_core::script::ScriptError> {
    for &id in items {
        if ctx.count_item(id)? > 0 {
            return Ok(true);
        }
    }
    Ok(false)
}

fn emil_dragon(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if lumeris_scripts_quests::main_story::hook(ctx).await? {
            return Ok(());
        }
        use ECOchen::*;
        let quest = ctx.pc_mut(|pc| pc.quest.as_ref().map(|q| (q.id, q.status)))?;
        if quest == Some((SERIOUS_DRAGON_QUEST, QUEST_STATUS_COMPLETED)) {
            ctx.pc_mut(|pc| {
                pc.c_mask.set_flag(DefeatedDragonOnce, true);
                pc.c_mask.set_flag(AfterSeriousDragon, true);
            })?;
            return ctx.handle_quest(67).await;
        }
        if quest == Some((WATER_DRAGON_QUEST, QUEST_STATUS_COMPLETED)) {
            ctx.pc_mut(|pc| {
                pc.c_mask.set_flag(DefeatedDragonOnce, true);
                pc.c_mask.set_flag(AfterWaterDragon, true);
            })?;
            return ctx.handle_quest(66).await;
        }
        let (serious, water, met) = ctx.pc_mut(|pc| {
            let c = &pc.c_mask;
            (c.test_flag(AfterSeriousDragon), c.test_flag(AfterWaterDragon), c.test_flag(FirstTalkWithEmilDragon))
        })?;
        if serious {
            return true_release(ctx).await;
        }
        if water && holds_any(ctx, &WATER_TRIGGER)? {
            return release(ctx).await;
        }
        if !met {
            return first_talk(ctx);
        }
        if holds_any(ctx, &TRUE_RELEASE.map(|(a, _)| a))? {
            ctx.say_t(0, "Oh?$R;Want to unleash the power of an ancient weapon?$R;Are you prepared?$R;", KING)?;
            if ctx.select("How about it?", "", &["Challenge", "Don't challenge"]).await? == 1 {
                return ctx.handle_quest(67).await;
            }
            return Ok(());
        }
        ctx.say_t(0, "Oh?$R;Are you ready?$R;$RJust so you know, I'm pretty strong, you know?$R;Are you prepared?$R;", KING)?;
        match ctx.select("How about it?", "", &["Challenge", "Don't challenge"]).await? {
            1 => {
                if ctx.pc_mut(|pc| pc.level())? >= 84 {
                    return ctx.handle_quest(66).await;
                }
                ctx.say_t(0, "Hmm?$R;You're.... weaker than I imagined?$R;$RGo train more and come back.$R;", KING)
            }
            2 => ctx.say_t(0, "What, not feeling well!$R;$RIf you change your mind, come back!$R;$RI really have nothing better to do.$R;", KING),
            _ => Ok(()),
        }
    })
}

fn first_talk(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(0, "....Hmm?$R;$ROh, it's rare to see a normal human$R;make it all the way here!$R;$PThat said, you're a bit out of the ordinary.$R;$RHow did you get here.$R;$PWell, it doesn't matter how.$R;$RI've been here for a long time and$R;I'm really bored.$R;$PHow about it?$R;Care to keep me company for a while?$R;$PIt's simple!$R;Just fight me!$R;$ROf course, since my opponent is a human, I'll$R;go easy on you, don't worry!$R;$POh, and if you defeat me,$R;I'll give you a precious item as a reward.$R;$PIf you're ready,$R;come talk to me again!$R;", KING)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(ECOchen::FirstTalkWithEmilDragon, true))
}

/// The full unsealing: the first ancient weapon held is traded for its unsealed form.
async fn true_release(ctx: &mut ScriptCtx) -> ScriptResult {
    for (old, new) in TRUE_RELEASE {
        if ctx.count_item(old)? > 0 {
            if ctx.select(UNLEASH, "", &["Yes", "No"]).await? == 1 {
                // security: the trade is one step after the menu, so a weapon dropped meanwhile earns nothing
                if !ctx.exchange(&[(old, 1)], &[(new, 1)])? {
                    return Ok(());
                }
                ctx.pc_mut(|pc| pc.c_mask.set_flag(ECOchen::AfterSeriousDragon, false))?;
            }
            return Ok(());
        }
    }
    Ok(())
}

/// The lesser unsealing for 10000 ecoin: the first ancient weapon held, in table order, is traded.
async fn release(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(0, "Hmm?$R;You want me to unseal your weapons?$R;$RAlright, but on one condition.$R;Bring 10000 ecoin and I'll help you.$R;", KING)?;
    if ctx.pc_mut(|pc| pc.ecoin())? < UNSEAL_ECOIN {
        return ctx.say_t(0, "$PLooks like your ecoin isn't enough.$R;", KING);
    }
    if ctx.select(UNLEASH, "", &["Yes", "No"]).await? != 1 {
        return Ok(());
    }
    for (old, new, n) in RELEASE {
        if ctx.count_item(old)? > 0 {
            // security: the ecoin is read and taken in one step after the menu, and the weapon trade is one step;
            // a failed trade refunds the ecoin
            let paid = ctx.pc_mut(|pc| {
                let have = pc.ecoin();
                if have < UNSEAL_ECOIN {
                    return false;
                }
                pc.set_ecoin(have - UNSEAL_ECOIN);
                true
            })?;
            if !paid {
                return Ok(());
            }
            if !ctx.exchange(&[(old, 1)], &[(new, n)])? {
                return ctx.pc_mut(|pc| pc.set_ecoin(pc.ecoin() + UNSEAL_ECOIN));
            }
            return ctx.pc_mut(|pc| pc.c_mask.set_flag(ECOchen::AfterWaterDragon, false));
        }
    }
    Ok(())
}

pub static EVENTS: &[EventDef] = &[
    BATHING_GIRL,
    BUNNY_GIRL,
    CAT_SPIRIT_ALBINO,
    CONFUSED_GIRL,
    DOMINION_ADVENTURER,
    EMIL_ADVENTURER,
    INTERESTING_MAN,
    GAMBLER_DYNE,
    HOT_SPRING_GRANDPA,
    KILIO_FAN,
    KNOWLEDGEABLE_DEBAY,
    GLOWING_GIRL,
    TEDANIAN_ADVENTURER,
    WELCOME_BUNNY,
    ABYSS_ENTRANCE,
    LAIR_EXIT,
    APPRENTICE_ARTIST,
    ARTIST,
    DANGO_LOVER_MAN,
    DANGO_LOVER_WOMAN,
    DISTANCE_GAZING_MAN,
    DOZING_MAN,
    DOZING_WOMAN,
    DREAMY_GIRL,
    EATING_MAN,
    EMIL_DRAGON,
];
