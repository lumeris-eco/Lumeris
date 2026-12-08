//! Beginner quest prologue: Teeta in the three race dreams, the Acropolis City Command Room, the burning walkway
//! and the ruins where the prologue ends.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::Beginner01;

const TEETA: &str = "Teeta";
const TITA: &str = "Tita";

/// The body of an NPC without dialog: the click only ends the event.
fn silent(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

/// The three chimes and flashes of the dream.
fn dream_chimes(ctx: &mut ScriptCtx) -> ScriptResult {
    for ms in [2000, 1000, 2000] {
        ctx.play_sound(2122, false, 100, 50)?;
        ctx.show_effect(5607)?;
        ctx.wait(ms)?;
    }
    Ok(())
}

/// Opens a private Command Room instance (exit: map 10023100 at 250,132) and warps the PC to a random tile in it.
fn warp_to_command_room(ctx: &mut ScriptCtx) -> ScriptResult {
    let map = lumeris_scripts::bases::renew_instance(ctx, "Beginner_Map", 50030000, 10023100, 250, 132)?;
    let x = ctx.random(2, 9)? as u8;
    let y = ctx.random(2, 4)? as u8;
    ctx.warp(map as u32, x, y)
}

/// The short dream: Teeta's greeting, the chimes, then the Command Room instance (or `warp_to` when given).
fn short_dream(
    ctx: &mut ScriptCtx,
    npc: u32,
    about: &str,
    calm: &str,
    waves: &str,
    warp_to: Option<(u32, u8, u8)>,
) -> ScriptResult {
    ctx.say_npc_t(
        npc,
        131,
        "You seem... a bit confused?$R;$RIs this your first time here?$R;",
        TEETA,
    )?;
    ctx.say_npc_t(npc, 132, about, TEETA)?;
    ctx.say_npc_t(npc, 131, calm, TEETA)?;
    dream_chimes(ctx)?;
    ctx.say_npc_t(npc, 131, waves, TEETA)?;
    ctx.show_effect(4023)?;
    ctx.wait(2000)?;
    match warp_to {
        Some((map, x, y)) => ctx.warp(map, x, y),
        None => warp_to_command_room(ctx),
    }
}

/// The long dream: Teeta's tutorial lines, then a choice to go on to the Command Room or to wake up at `wake`.
async fn long_dream(
    ctx: &mut ScriptCtx,
    lines: [&str; 4],
    options: [&str; 3],
    waves: &str,
    bye: &str,
    wake: (u32, u8, u8),
) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_int["Country"] = 1)?;
    ctx.say_t(131, lines[0], TEETA)?;
    ctx.say_t(132, lines[1], TEETA)?;
    ctx.say_t(131, lines[2], TEETA)?;
    ctx.say_npc_t(0, 131, lines[3], TEETA)?;
    match ctx.select("What will you do?", "", &options).await? {
        1 => {
            ctx.wait(1980)?;
            for (effect, ms) in [(5607, 1980), (5606, 990), (5607, 1980)] {
                ctx.play_sound(2122, false, 100, 50)?;
                ctx.show_effect(effect)?;
                ctx.wait(ms)?;
            }
            ctx.say_npc_t(0, 131, waves, TEETA)?;
            ctx.show_effect(4023)?;
            ctx.wait(1980)?;
            warp_to_command_room(ctx)
        }
        2 => {
            ctx.say_npc_t(0, 131, bye, TEETA)?;
            ctx.show_effect(4023)?;
            ctx.wait(1980)?;
            ctx.warp(wake.0, wake.1, wake.2)
        }
        _ => Ok(()),
    }
}

// ---- Emir Tribe Dream (30203000-30203002) --------------------------------------------------------------------------

const EMIR_ABOUT: &str = "I am Teeta,$R;the Archangel of the Third Tribe of Tedanya.$R;$PThis is your dreamscape!$R;$RThe world of Emir is$R;a brilliantly shining star,$R;such a beautiful place.$R;";
const CALM: &str = "You don't need to worry,$R;$Rlet me guide you to the world of ECO!$R;";
const WAVES: &str = "Ah!!$R;$R...This is...$R;These are 'their' electromagnetic waves...!?$R;";

/// Teeta (13000176), Emir Tribe Dream (map 30203000): greets an Emil PC and sends it to the Command Room instance.
pub const TEETA_EMIR_DREAM: EventDef = event_def(
    13000176,
    "Script.M30203000.S13000176",
    EventKind::Npc,
    teeta_emir_dream,
);

fn teeta_emir_dream(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.pc_mut(|pc| pc.c_int["Country"] = 0)?;
        short_dream(ctx, 13000176, EMIR_ABOUT, CALM, WAVES, None)
    })
}

/// Teeta (13000179), Emir Tribe Dream (map 30203001): tutorial greeting, then the Command Room or waking up.
pub const TEETA_EMIR_DREAM_LONG: EventDef = event_def(
    13000179,
    "Script.M30203001.S13000179",
    EventKind::Npc,
    teeta_emir_dream_long,
);

fn teeta_emir_dream_long(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        long_dream(
            ctx,
            [
                "Oh my, are you a little lost?$R;It's nice to meet you.$R;$CL$R$R*Welcome to the world of ECO!$CD$R;$CL  Along with the prologue,$CD$R;$CL  we'll introduce how to play ECO.$CD$R;",
                "I am Teeta.$R;$RThe Archangel of the Third Tribe of Titania.$R;$PThis is within your dream...$R;The world of Emir is$Rsuch a clear and beautiful starry sky.$R;$CL$R[One Point]$CD$R;$CL  In the world of ECO,$CD$R;$CL  there are three races:$CD$R;$CL  Emir, Titania,$CD$R;$CL  and Dominion.$CD$R;",
                "There's nothing to worry about...$R;$R...Teeta will$Rguide you to the world of ECO.$R;",
                "Would you like to continue talking with Teeta?$R;$ROr would you like to wake up immediately$Rand head for Acropolis City?$R;",
            ],
            ["Continue talking", "Wake up immediately and head to Acropolis", "Think a little"],
            "Ah...!$R;$R...This is... 'their' wavelength...!?$R;",
            "Understood.$R;$RWe shall meet again soon.$R;",
            (30090002, 2, 2),
        )
        .await
    })
}

/// Signpost (18000183), Emir Tribe Dream (map 30203001): no dialog.
pub const SIGNPOST_EMIR_DREAM: EventDef = event_def(
    18000183,
    "Script.M30203001.S18000183",
    EventKind::Npc,
    silent,
);

/// Teeta (13000180), Emir Tribe Dream (map 30203002): greets the PC and sends it to the Command Room instance.
pub const TEETA_EMIR_DREAM_2: EventDef = event_def(
    13000180,
    "Script.M30203002.S13000180",
    EventKind::Npc,
    teeta_emir_dream_2,
);

fn teeta_emir_dream_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { short_dream(ctx, 13000180, EMIR_ABOUT, CALM, WAVES, None) })
}

// ---- Tania World Phantom (30204000-30204002) -----------------------------------------------------------------------

const TANIA_ABOUT: &str = "I am Teeta,$R;the Archangel of the Third Tribe of Tedanya.$R;$PThis is your dreamscape!$R;$RThe world of Tania$R;has such a blue sky,$R;what a beautiful place.$R;";

/// Teeta (18001635), Tania World Phantom (map 30204000): greets the PC and warps it to map 20081002.
pub const TEETA_TANIA_DREAM: EventDef = event_def(
    18001635,
    "Script.M30204000.S18001635",
    EventKind::Npc,
    teeta_tania_dream,
);

fn teeta_tania_dream(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.pc_mut(|pc| pc.c_int["Country"] = 0)?;
        short_dream(
            ctx,
            13000177,
            TANIA_ABOUT,
            CALM,
            WAVES,
            Some((20081002, 13, 20)),
        )
    })
}

/// Teeta (13000181), Tania World Phantom (map 30204001): tutorial greeting, then the Command Room or waking up.
pub const TEETA_TANIA_DREAM_LONG: EventDef = event_def(
    13000181,
    "Script.M30204001.S13000181",
    EventKind::Npc,
    teeta_tania_dream_long,
);

fn teeta_tania_dream_long(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        long_dream(
            ctx,
            [
                "Oh my, are you a little lost?$R;It's nice to meet you.$R;$CL$R$R*Welcome to the world of ECO!$CD$R;$CL  Along with the prologue,$CD$R;$CL  we'll introduce how to play ECO.$CD$R;",
                "I am Teeta.$R;$RThe Archangel of the Third Tribe of Titania.$R;$PThis is within your dream...$R;The world of Emir has$Rsuch a clear and beautiful starry sky.$R;$CL$R[One Point]$CD$R;$CL  In the world of ECO,$CD$R;$CL  there are three races:$CD$R;$CL  Emir, Titania,$CD$R;$CL  and Dominion.$CD$R;",
                "There's nothing to worry about...$R;$R...Teeta will$Rguide you to the world of ECO.$R;",
                "Would you like to continue talking with Teeta?$R;$ROr would you like to wake up immediately$Rand head for Acropolis City?$R;",
            ],
            ["Continue talking", "Wake up immediately and head to Acropolis", "Think a little"],
            "Ah...!$R;$R...This is... 'their' wavelength...!?$R;",
            "Understood.$R;$RWe shall meet again soon.$R;",
            (30140000, 12, 15),
        )
        .await
    })
}

/// Signpost (18000184), Tania World Phantom (map 30204000): no dialog.
pub const SIGNPOST_TANIA_DREAM: EventDef = event_def(
    18000184,
    "Script.M30204000.S18000184",
    EventKind::Npc,
    silent,
);

/// Teeta (13000182), Tania World Phantom (map 30204002): greets the PC and sends it to the Command Room instance.
pub const TEETA_TANIA_DREAM_2: EventDef = event_def(
    13000182,
    "Script.M30204002.S13000182",
    EventKind::Npc,
    teeta_tania_dream_2,
);

fn teeta_tania_dream_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { short_dream(ctx, 13000182, TANIA_ABOUT, CALM, WAVES, None) })
}

// ---- Dominion World Phantom (30205000-30205002) --------------------------------------------------------------------

const DOMINION_ABOUT: &str = "I am Teeta,$R;Grand Angel of the Third Tribe of Tania.$R;$PThis is your dream!$R;$RThe world of Dominion is$R;a land of life$R;burning with raging flames.$R;";
const DOMINION_CALM: &str =
    "There's no need to worry,$R;$Rlet me guide you to the world of ECO!$R;";
const DOMINION_WAVES: &str =
    "Ah!!$R;$R...This is...$R;These are the electromagnetic waves of 'those guys'...!?$R;";

/// Teeta (13000178), Dominion World Phantom (map 30205000): greets the PC and sends it to the Command Room instance.
pub const TEETA_DOMINION_DREAM: EventDef = event_def(
    13000178,
    "Script.M30205000.S13000178",
    EventKind::Npc,
    teeta_dominion_dream,
);

fn teeta_dominion_dream(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.pc_mut(|pc| pc.c_int["Country"] = 0)?;
        short_dream(
            ctx,
            13000178,
            DOMINION_ABOUT,
            DOMINION_CALM,
            DOMINION_WAVES,
            None,
        )
    })
}

/// Teeta (13000183), Dominion World Phantom (map 30205001): tutorial greeting, then the Command Room or waking up.
pub const TEETA_DOMINION_DREAM_LONG: EventDef = event_def(
    13000183,
    "Script.M30205001.S13000178",
    EventKind::Npc,
    teeta_dominion_dream_long,
);

fn teeta_dominion_dream_long(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        long_dream(
            ctx,
            [
                "Oh my, are you a little lost?$R;Pleased to meet you.$R;$CL$R$R*Welcome to the world of ECO!$CD$R;$CL  Together with the prologue,$CD$R;$CL  let me introduce how to play ECO.$CD$R;",
                "I am Teeta.$R;$RGrand Angel of the Third Tribe of Tania.$R;$PThis is in your dream...$R;The world of Emir has$Ra very clear and beautiful starry sky.$R;$CL$R[One Point]$CD$R;$CL  In the world of ECO,$CD$R;$CL  three races exist:$CD$R;$CL  Emir, Tania,$CD$R;$CL  and Dominion.$CD$R;",
                "There's no need to worry...$R;$R...Teeta will guide you$Rto the world of ECO.$R;",
                "Will you continue talking with Teeta?$R;$ROr will you wake up immediately$Rand head for Acropolis City?$R;",
            ],
            ["Continue talking", "Wake up now and head for Acropolis", "Think a little"],
            "Ah...!$R;$R...This is... 'their' wave...!?$R;",
            "Understood.$R;$RWe shall meet again before long.$R;",
            (30141000, 11, 17),
        )
        .await
    })
}

/// Signpost (18000185), Dominion World Phantom (map 30205000): no dialog.
pub const SIGNPOST_DOMINION_DREAM: EventDef = event_def(
    18000185,
    "Script.M30205000.S18000185",
    EventKind::Npc,
    silent,
);

/// Teeta (13000184), Dominion World Phantom (map 30205002): greets the PC and sends it to the Command Room instance.
pub const TEETA_DOMINION_DREAM_2: EventDef = event_def(
    13000184,
    "Script.M30205002.S13000184",
    EventKind::Npc,
    teeta_dominion_dream_2,
);

fn teeta_dominion_dream_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        short_dream(
            ctx,
            13000184,
            DOMINION_ABOUT,
            DOMINION_CALM,
            DOMINION_WAVES,
            None,
        )
    })
}

// ---- Acropolis City Command Room (50030000) ------------------------------------------------------------------------

const COMMANDER: u32 = 13000162;
const OPERATOR_A: u32 = 13000163;
const OPERATOR_B: u32 = 13000164;
const EVACUATE: &str = "...!!What...!!$R;$RWhat are those civilians doing here?$R;$PMartial law has been declared!$R;Have them evacuate immediately!$R;";

/// The first click on anyone in the Command Room plays the main cannon order once; returns whether it played.
fn main_cannon_scene(ctx: &mut ScriptCtx) -> Result<bool, lumeris_map_core::script::ScriptError> {
    let first = ctx.pc_mut(|pc| {
        let first = !pc.c_mask.test_flag(Beginner01::CommanderFiredMainCannon);
        if first {
            pc.c_mask
                .set_flag(Beginner01::CommanderFiredMainCannon, true);
        }
        first
    })?;
    if !first {
        return Ok(false);
    }
    ctx.say_npc_t(
        COMMANDER,
        131,
        "Port side!$R;What are you doing! The barrage is too thin!$R;",
        "Commander",
    )?;
    ctx.say_npc_t(OPERATOR_A, 135, "Enemy mecha fortress is closing in rapidly!$R;$RAttack output power has dropped thirty percent!$R;We can't hold out anymore!$R;", "Operator")?;
    ctx.say_npc_t(OPERATOR_B, 135, "The enemy has landed in the right Upper Town district!$R;Looks like the defense line has been breached!$R;", "Operator")?;
    ctx.say_npc_t(COMMANDER, 131, "Reserve units assemble!!$R;No matter what...$R;we absolutely cannot let the enemy invade the central district.$R;$P......Alright, disengage mobile mode!$R;$RGather all the energy in the city,$R;fire the most powerful main cannon!$R;Target is the enemy mecha fortress 'Maimai'.$R;", "Commander")?;
    ctx.say_npc_t(
        OPERATOR_A,
        135,
        "C-commander... if...$R;$R...if we lose power,$R;what about Acropolis...$R;",
        "Operator",
    )?;
    ctx.say_npc_t(COMMANDER, 131, "We can't keep this up much longer anyway,$R;$Rthis time we'll fight them to the death!$R;Wipe out those bastards in one go!$R;", "Commander")?;
    ctx.say_npc_t(
        OPERATOR_B,
        135,
        "U-understood!$R;Initiating main cannon firing sequence!$R;",
        "Operator",
    )?;
    ctx.say_npc_t(COMMANDER, 131, EVACUATE, "Commander")?;
    Ok(true)
}

/// Commander (13000162), Acropolis City Command Room (map 50030000): plays the main cannon order once, then orders the
/// civilians out.
pub const COMMANDER_EVENT: EventDef = event_def(
    COMMANDER,
    "Script.M50030000.S13000162",
    EventKind::Npc,
    commander,
);

fn commander(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if main_cannon_scene(ctx)? {
            return Ok(());
        }
        ctx.say_npc_t(COMMANDER, 131, EVACUATE, "Commander")
    })
}

/// Signpost (18000192), Acropolis City Command Room (map 50030000): no dialog.
pub const SIGNPOST_COMMAND_ROOM: EventDef =
    event_def(18000192, "Script.路标2.S18000192", EventKind::Npc, silent);

/// Operator (13000163), Acropolis City Command Room (map 50030000): plays the main cannon order once, then tells the
/// PC to hide.
pub const OPERATOR_A_EVENT: EventDef = event_def(
    OPERATOR_A,
    "Script.M50030000.S13000163",
    EventKind::Npc,
    operator_a,
);

fn operator_a(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if main_cannon_scene(ctx)? {
            return Ok(());
        }
        ctx.say_npc_t(
            OPERATOR_A,
            135,
            "Why are you in a place like this!$R;Hurry and hide!$R;",
            "Operator",
        )
    })
}

/// Operator (13000164), Acropolis City Command Room (map 50030000): plays the main cannon order once, then points to
/// the exit.
pub const OPERATOR_B_EVENT: EventDef = event_def(
    OPERATOR_B,
    "Script.M50030000.S13000164",
    EventKind::Npc,
    operator_b,
);

fn operator_b(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if main_cannon_scene(ctx)? {
            return Ok(());
        }
        ctx.say_npc_t(
            OPERATOR_B,
            135,
            "The exit is in front of the room!$R;Hurry and escape from here! Quickly!$R;",
            "Operator",
        )
    })
}

// ---- Acropolis City Walkway (50031000) -----------------------------------------------------------------------------

/// DEM-00 (13000160), Acropolis City Walkway (map 50031000): no dialog.
pub const DEM_00_WALKWAY: EventDef = event_def(
    13000160,
    "Script.M50031000.S13000160",
    EventKind::Npc,
    silent,
);

/// Mech Hound (13000161), Acropolis City Walkway (map 50031000): no dialog.
pub const MECH_HOUND_WALKWAY_1: EventDef = event_def(
    13000161,
    "Script.M50031000.S13000161",
    EventKind::Npc,
    silent,
);

/// Mech Hound (13000166), Acropolis City Walkway (map 50031000): no dialog.
pub const MECH_HOUND_WALKWAY_2: EventDef = event_def(
    13000166,
    "Script.M50031000.S13000166",
    EventKind::Npc,
    silent,
);

/// Sets `flag` and returns true when it was not set yet.
fn first_time(
    ctx: &mut ScriptCtx,
    flag: Beginner01,
) -> Result<bool, lumeris_map_core::script::ScriptError> {
    ctx.pc_mut(|pc| {
        let first = !pc.c_mask.test_flag(flag);
        if first {
            pc.c_mask.set_flag(flag, true);
        }
        first
    })
}

/// Tita (13000167), Acropolis City Walkway (map 50031000): meets the PC again and points to the exit, once.
pub const TITA_WALKWAY_MEET: EventDef = event_def(
    13000167,
    "Script.M50031000.S13000167",
    EventKind::Npc,
    tita_walkway_meet,
);

fn tita_walkway_meet(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if first_time(ctx, Beginner01::MetWeiweiAgain)? {
            ctx.say_npc_t(0, 0, "Hey! So you're here!$R;$RI'm sorry...$R;they escaped from me again.$R;$PIt seems you fell through$R;a dimensional rift made by 'them'$R;into 'this era'.$R;$PI'll explain the details later!$R;Hurry and escape!$R;The exit is at the end of the walkway!$R;$RAcropolis of 'this era'...$R;is about to be destroyed...!$R;", TITA)?;
        }
        Ok(())
    })
}

/// Tita (13000168), Acropolis City Walkway (map 50031000): turns the PC into Tita's Salamander marionette and heals it,
/// once.
pub const TITA_WALKWAY_SALAMANDER: EventDef = event_def(
    13000168,
    "Script.M50031000.S13000168",
    EventKind::Npc,
    tita_walkway_salamander,
);

fn tita_walkway_salamander(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !first_time(ctx, Beginner01::TransformedIntoSalamander)? {
            return Ok(());
        }
        ctx.say_npc_t(0, 0, "Ah... wait!!$R;$RThere's flames ahead... going on like this is dangerous...$R;$PThis is a 'Skill Stone',$R;using its power,$R;you can use flames to protect your body.$R;", TITA)?;
        ctx.say_npc_t(0, 0, "Tita threw a strangely-shaped stone into the air,$R;and started chanting.$R;What is this......??$R;Flickering light......?!$R;", " ")?;
        ctx.marionette_activate(20040301, false, true)?;
        ctx.heal()?;
        ctx.show_effect(8015)?;
        ctx.say_npc_t(0, 0, "Transformed into 'Tita's Salamander'!$R;", " ")?;
        ctx.say_npc_t(0, 0, "The marionette salamander's body$R;can withstand heat and flames.$R;$RHurry! Pass through the walkway quickly!$R;", TITA)
    })
}

/// Tita (13000169), Acropolis City Walkway (map 50031000): warns of the enemies ahead, once.
pub const TITA_WALKWAY_ENEMY: EventDef = event_def(
    13000169,
    "Script.M50031000.S13000169",
    EventKind::Npc,
    tita_walkway_enemy,
);

fn tita_walkway_enemy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if first_time(ctx, Beginner01::MetEnemy)? {
            ctx.say_npc_t(0, 0, "Are these enemies?!$R;How could they invade this far!$R;$RStay calm...$R;you've already transformed into a marionette,$R;you can defeat them!$R;", TITA)?;
        }
        Ok(())
    })
}

// ---- Ocrunia Continent Ruins (50032000) ----------------------------------------------------------------------------

/// DEM-00 (13000174), Ocrunia Continent Ruins (map 50032000): no dialog.
pub const DEM_00_RUINS_1: EventDef = event_def(
    13000174,
    "Script.M50032000.S13000174",
    EventKind::Npc,
    silent,
);

/// DEM-00 (13000175), Ocrunia Continent Ruins (map 50032000): no dialog.
pub const DEM_00_RUINS_2: EventDef = event_def(
    13000175,
    "Script.M50032000.S13000175",
    EventKind::Npc,
    silent,
);

/// Mecha Hound (13000172), Ocrunia Continent Ruins (map 50032000): no dialog.
pub const MECH_HOUND_RUINS_1: EventDef = event_def(
    13000172,
    "Script.M50032000.S13000172",
    EventKind::Npc,
    silent,
);

/// Mecha Hound (13000173), Ocrunia Continent Ruins (map 50032000): no dialog.
pub const MECH_HOUND_RUINS_2: EventDef = event_def(
    13000173,
    "Script.M50032000.S13000173",
    EventKind::Npc,
    silent,
);

/// Signpost (18000188), Ocrunia Continent Ruins (map 50032000): no dialog.
pub const SIGNPOST_RUINS: EventDef = event_def(
    18000188,
    "Script.M50032000.S18000188",
    EventKind::Npc,
    silent,
);

pub static EVENTS: &[EventDef] = &[
    TEETA_EMIR_DREAM,
    TEETA_EMIR_DREAM_LONG,
    SIGNPOST_EMIR_DREAM,
    TEETA_EMIR_DREAM_2,
    TEETA_TANIA_DREAM,
    TEETA_TANIA_DREAM_LONG,
    SIGNPOST_TANIA_DREAM,
    TEETA_TANIA_DREAM_2,
    TEETA_DOMINION_DREAM,
    TEETA_DOMINION_DREAM_LONG,
    SIGNPOST_DOMINION_DREAM,
    TEETA_DOMINION_DREAM_2,
    COMMANDER_EVENT,
    SIGNPOST_COMMAND_ROOM,
    OPERATOR_A_EVENT,
    OPERATOR_B_EVENT,
    DEM_00_WALKWAY,
    MECH_HOUND_WALKWAY_1,
    MECH_HOUND_WALKWAY_2,
    TITA_WALKWAY_MEET,
    TITA_WALKWAY_SALAMANDER,
    TITA_WALKWAY_ENEMY,
    DEM_00_RUINS_1,
    DEM_00_RUINS_2,
    MECH_HOUND_RUINS_1,
    MECH_HOUND_RUINS_2,
    SIGNPOST_RUINS,
];
