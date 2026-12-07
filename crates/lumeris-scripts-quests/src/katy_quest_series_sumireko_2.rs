//! Katy quest series, Sumireko part: Momoko's flying squirrel on the Sky Garden Courtyard, the dormant machines of the
//! Acropolis City Underground Room and Riro, who leads into the second underground room.

use futures::future::BoxFuture;
use lumeris_db::global::{pos_x8to16, pos_y8to16};
use lumeris_db::item::EquipSlot;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::Neko_03;

const MOMO_PET: u32 = 10017900;
const RYOKU_PET: u32 = 10017902;
const AI_PET: u32 = 10017903;
const YAMABUKI_PET: u32 = 10017905;
const YAMABUKI: &str = "Cat Spirit (Yamabuki)";
const MOMOKO: &str = "Cat Spirit (Momoko)";
const AIKO: &str = "Cat Spirit (Aiko)";

/// The item id of the equipped pet, if any.
fn pet_slot(ctx: &mut ScriptCtx) -> Result<Option<u32>, ScriptError> {
    ctx.pc_mut(|pc| pc.inventory.equipment(EquipSlot::Pet).map(|i| i.id))
}

/// Whether the equipped pet is `id`.
fn wears(ctx: &mut ScriptCtx, id: u32) -> Result<bool, ScriptError> {
    Ok(pet_slot(ctx)? == Some(id))
}

// ---- Sky Garden Courtyard (50006000): Momoko -------------------------------------------------------------------

const MARTHA: u32 = 11001089;
const MOMOKO_ID: u32 = 11001091;
const KNIGHT: u32 = 11001095;

/// Momoko (11001091), Sky Garden Courtyard (map 50006000): the flying squirrel hides Riro's dagger; Martha sends the
/// PC to the east plains.
pub const MOMOKO_EVENT: EventDef = event_def(MOMOKO_ID, "Script.M50006000.S11001091", EventKind::Npc, momoko);

fn momoko(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        use Neko_03::*;
        let open = ctx.pc_mut(|pc| {
            pc.a_mask.test_flag(SumirekoQuestStarted)
                && !pc.a_mask.test_flag(SumirekoQuestDone)
                && pc.c_mask.test_flag(TalkedToMarshaOnAirship)
                && !pc.c_mask.test_flag(TalkedToMomokoOnAirship)
        })?;
        if open {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(TalkedToMomokoOnAirship, true))?;
            ctx.say_npc(0, 131, "......??$R;$P...The pet flying squirrel$Rseems to want to say something$Rkeeps looking over here...$R;$R...What's going on...?$R;$P...There seems to be something hidden$Rin the flying squirrel's pouch...?$R;$RIt looks like it's deliberately hiding it from the Knights Order!!$R;")?;
            ctx.play_sound(2040, false, 100, 50)?;
            ctx.say_npc(0, 131, "Found an 'Old Dagger'!$R;")?;
            ctx.say_npc(MARTHA, 131, "...??$R;$R(Why? Why is the flying squirrel doing this?)$R;$P(Huh! That dagger!$RIs it Riro's?)$R;$R(So the flying squirrel saved him...!!$RThank goodness)$R;")?;
            ctx.say_npc(MOMOKO_ID, 131, "......$R;")?;
            ctx.say_npc(MARTHA, 131, "(Let me take a look...$R...What's engraved here?$R...Is it a name?...)$R;$P...$R;$P......$R;$PWow!!?$R;")?;
            ctx.say_npc(KNIGHT, 131, "Ah! You scared me!$R;$RWhat are you doing!?$RWhat do you want!?$R;")?;
            ctx.say_npc(MARTHA, 131, "Eh!? No!$RHehe... it's nothing$R;$P(......Right here!...$R...Doesn't it have 'Gaddo' engraved on it!)$R;")?;
            ctx.say_npc(0, 131, "(Gaddo...$RCould it be!? That 'Onikiriha Gaddo'??)$R;")?;
            ctx.say_npc(MARTHA, 131, "(It probably is...$RSo that child is Gaddo's...)$R;$R(This is bad!$RIf I don't tell Gaddo quickly...!)$R;")?;
            ctx.say_npc(KNIGHT, 131, "...??$RHey...!? Take out what you're hiding!!$R;")?;
            ctx.play_sound(2040, false, 100, 50)?;
            ctx.say_npc(0, 131, "The 'Old Dagger' was taken away!$R;")?;
            ctx.say_npc(MARTHA, 131, "Damn it!! They found it!!$R;$PYou hurry and run!$R;$RWe need to quickly notify$RGaddo at the 'Oni Sleep Rock'$Rand go save Riro together!!$R;")?;
            ctx.say_npc(0, 131, "Martha used the emergency button on the ground$R;")?;
            ctx.say_npc(KNIGHT, 131, "...Wait!! What are you doing!?$R;")?;
            ctx.wait(333)?;
            ctx.show_effect_on(0, 4023)?;
            ctx.wait(1000)?;
            return ctx.warp(10025000, 113, 123);
        }
        ctx.say_npc(MOMOKO_ID, 131, "......$R;")
    })
}

// ---- Acropolis City Underground Room (50007000, 50008000): the machines ----------------------------------------

/// The first look at the machines: the cat spirits the PC wears or carries comment once.
async fn robot(ctx: &mut ScriptCtx, motion: u16, ryoku: &str) -> ScriptResult {
    use Neko_03::*;
    ctx.say(motion, "......$R;")?;
    if ctx.pc_mut(|pc| pc.c_mask.test_flag(FoundRobot))? {
        return Ok(());
    }
    ctx.pc_mut(|pc| pc.c_mask.set_flag(FoundRobot, true))?;
    const TOWER: &str = "What? Aren't these the robots from the Tower of Light?$R;";
    const LOWER_CITY: &str = "Why would there be such things$Rin the Acropolis lower city?......$R;";
    const SCARY: &str = "Somehow this is a bit scary......$R;";
    if wears(ctx, YAMABUKI_PET)? {
        ctx.say_npc_t(0, 111, TOWER, YAMABUKI)?;
    }
    if ctx.count_item(YAMABUKI_PET)? >= 1 {
        ctx.say_npc_t(0, 111, TOWER, YAMABUKI)?;
    }
    if wears(ctx, MOMO_PET)? {
        ctx.say_npc_t(0, 111, LOWER_CITY, MOMOKO)?;
    }
    if ctx.count_item(MOMO_PET)? >= 1 {
        ctx.say_npc_t(0, 111, LOWER_CITY, MOMOKO)?;
    }
    if wears(ctx, RYOKU_PET)? {
        ctx.say_npc_t(0, 111, "......$R;", ryoku)?;
    }
    if ctx.count_item(RYOKU_PET)? >= 1 {
        ctx.say_npc_t(0, 111, "......$R;", ryoku)?;
    }
    if wears(ctx, AI_PET)? {
        return ctx.say_npc_t(0, 111, SCARY, AIKO);
    }
    if ctx.count_item(AI_PET)? >= 1 {
        return ctx.say_npc_t(0, 111, SCARY, AIKO);
    }
    Ok(())
}

fn robot_111(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(robot(ctx, 111, "Cat Spirit (Ryoku)"))
}

fn robot_801(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(robot(ctx, 801, "Cat Spirit (Ryoku)"))
}

fn robot_801_ryokuko(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(robot(ctx, 801, "Cat Spirit (Ryokuko)"))
}

/// Bipedal Robot (11001106), Acropolis City Underground Room (map 50007000): a dormant machine.
pub const BIPEDAL_ROBOT: EventDef = event_def(11001106, "Script.M50007000.S11001106", EventKind::Npc, robot_801);

/// Bipedal Robot B (11001107), Acropolis City Underground Room (map 50007000): a dormant machine.
pub const BIPEDAL_ROBOT_B: EventDef = event_def(11001107, "Script.M50007000.S11001107", EventKind::Npc, robot_801);

/// Bipedal Robot R (11001108), Acropolis City Underground Room (map 50007000): a dormant machine.
pub const BIPEDAL_ROBOT_R: EventDef = event_def(11001108, "Script.M50007000.S11001108", EventKind::Npc, robot_801);

/// Gigant (11001104), Acropolis City Underground Room (map 50007000): a dormant machine.
pub const GIGANT_A: EventDef = event_def(11001104, "Script.M50007000.S11001104", EventKind::Npc, robot_111);

/// Gigant (11001105), Acropolis City Underground Room (map 50007000): a dormant machine.
pub const GIGANT_B: EventDef = event_def(11001105, "Script.M50007000.S11001105", EventKind::Npc, robot_111);

/// Mechanical Fox (11001100), Acropolis City Underground Room (map 50007000): a dormant machine.
pub const MECHANICAL_FOX_A: EventDef = event_def(11001100, "Script.M50007000.S11001100", EventKind::Npc, robot_111);

/// Mechanical Fox (11001101), Acropolis City Underground Room (map 50007000): a dormant machine.
pub const MECHANICAL_FOX_B: EventDef = event_def(11001101, "Script.M50007000.S11001101", EventKind::Npc, robot_111);

/// Mechanical Hound (11001102), Acropolis City Underground Room (map 50007000): a dormant machine.
pub const MECHANICAL_HOUND_A: EventDef = event_def(11001102, "Script.M50007000.S11001102", EventKind::Npc, robot_111);

/// Mechanical Hound (11001103), Acropolis City Underground Room (map 50007000): a dormant machine.
pub const MECHANICAL_HOUND_B: EventDef = event_def(11001103, "Script.M50007000.S11001103", EventKind::Npc, robot_111);

// ---- Acropolis City Underground Room (50007000): Riro ----------------------------------------------------------

const RIRO_ID: u32 = 11001083;
const RIRO_STORY: &str = "$PThe robots here...$Rthey all went into$Rthe Airship Garden I sneaked into$R;$RAnd there are many others too$R;$PThose old men$Rseem to have been doing some kind of experiment...$R;";

/// Riro (11001083), Acropolis City Underground Room (map 50007000): Riro tells his story, the machines wake and the
/// PC flees into a fresh instance of the second underground room.
pub const RIRO: EventDef = event_def(RIRO_ID, "Script.M50007000.S11001083", EventKind::Npc, riro);

fn riro(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        use Neko_03::*;
        let told = ctx.pc_mut(|pc| {
            pc.a_mask.test_flag(SumirekoQuestStarted)
                && !pc.a_mask.test_flag(SumirekoQuestDone)
                && pc.c_mask.test_flag(FoundRiro)
                && !pc.c_mask.test_flag(UsedTransistor)
        })?;
        if told {
            ctx.say_npc(RIRO_ID, 131, RIRO_STORY)?;
        } else {
            ctx.say_npc(RIRO_ID, 131, "......!$R;$R......Who's there?$R;")?;
            ctx.say_npc(0, 131, "Is this child 'Riro'...?$R;")?;
            // intentional: a worn pet decides alone; only without one does a carried cat spirit count
            let talk = match pet_slot(ctx)? {
                Some(p) => p == YAMABUKI_PET,
                None => {
                    let mut any = false;
                    for id in [YAMABUKI_PET, MOMO_PET, RYOKU_PET, AI_PET] {
                        if ctx.count_item(id)? >= 1 {
                            any = true;
                            break;
                        }
                    }
                    any
                }
            };
            if talk {
                cat_spirits(ctx).await?;
            }
            ctx.say_npc(0, 131, "Tell Riro$Reverything that has happened up until now$R;")?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(FoundRiro, true))?;
            ctx.say_npc(RIRO_ID, 131, "...I see......yes$R;$RI was waiting for sister Martha in the Airship Garden$Rwhen suddenly some scary old men$Rgrabbed me and brought me here$R;$PThe robots here...$Rthey all went into$Rthe Airship Garden I sneaked into$R;$RAnd there are many others too$R;$PThose old men$Rseem to have been doing some kind of experiment...$R;")?;
            ctx.say_npc(RIRO_ID, 131, "Oh?$R......You say it's Daddy??$R;$P......That can't be$RMother said when I was very young$RDaddy had already passed away$R;$R...There were relatives in the eastern country...$RCould it be...$R...you mean Daddy?$R;")?;
        }
        ctx.play_sound(2437, false, 100, 50)?;
        ctx.wait(1000)?;
        ctx.play_sound(2431, false, 100, 50)?;
        ctx.wait(1000)?;
        ctx.play_sound(2122, false, 100, 50)?;
        ctx.show_effect_at(10, 9, 5612)?;
        ctx.wait(2000)?;
        ctx.play_sound(2122, false, 100, 50)?;
        ctx.show_effect_at(6, 7, 5612)?;
        ctx.wait(1000)?;
        ctx.play_sound(2122, false, 100, 50)?;
        ctx.show_effect_at(8, 6, 5612)?;
        ctx.wait(1000)?;
        ctx.play_sound(2231, false, 100, 50)?;
        ctx.say_npc(0, 131, "......!!$R...Really!$R;$REh! Mecha robots...!$R;")?;
        let map = lumeris_scripts::bases::renew_instance(ctx, "Neko_03_Map3", 50008000, 30002000, 4, 2)?;
        ctx.load_spawn_file(map, "DB/Spawns/50008000.xml")?;
        // the tiles convert with the live instance's size: an instance id has no map data entry of its own
        let map = map as u32;
        match ctx.with(|w, _| w.maps.get(&map).map(|m| (m.info.width, m.info.height)))? {
            Some((width, height)) => ctx.warp_pos(map, pos_x8to16(8, width), pos_y8to16(5, height)),
            None => Ok(()),
        }
    })
}

/// The cat spirits react to Riro's voice; Ryoku's reply ends the scene before the PC notices.
async fn cat_spirits(ctx: &mut ScriptCtx) -> ScriptResult {
    let pet = pet_slot(ctx)?;
    for (id, msg, title, stop) in [
        (YAMABUKI_PET, "Meow meow?$R;", YAMABUKI, false),
        (MOMO_PET, "Meow!$R;", MOMOKO, false),
        (RYOKU_PET, "Meow meow ow......$R;", "Cat Spirit (Ryoku)", true),
        (AI_PET, "...Meow$R;", AIKO, false),
    ] {
        let hit = match pet {
            Some(p) => p == id,
            None => ctx.count_item(id)? >= 1,
        };
        if hit {
            ctx.say_npc_t(0, 111, msg, title)?;
            if stop {
                return Ok(());
            }
        }
    }
    ctx.say_npc(0, 111, "......Huh?$R;$RIt sounded like a cat's cry......$R;")
}

// ---- Acropolis City Underground Room (50008000): the machines --------------------------------------------------

/// Bipedal Robot (11001115), Acropolis City Underground Room (map 50008000): a waking machine.
pub const BIPEDAL_ROBOT_2: EventDef =
    event_def(11001115, "Script.M50008000.S11001115", EventKind::Npc, robot_801_ryokuko);

/// Bipedal Robot B (11001116), Acropolis City Underground Room (map 50008000): a waking machine.
pub const BIPEDAL_ROBOT_B_2: EventDef =
    event_def(11001116, "Script.M50008000.S11001116", EventKind::Npc, robot_801_ryokuko);

/// Bipedal Robot R (11001117), Acropolis City Underground Room (map 50008000): a waking machine.
pub const BIPEDAL_ROBOT_R_2: EventDef =
    event_def(11001117, "Script.M50008000.S11001117", EventKind::Npc, robot_801_ryokuko);

pub static EVENTS: &[EventDef] = &[
    MOMOKO_EVENT,
    BIPEDAL_ROBOT,
    BIPEDAL_ROBOT_B,
    BIPEDAL_ROBOT_R,
    GIGANT_A,
    GIGANT_B,
    MECHANICAL_FOX_A,
    MECHANICAL_FOX_B,
    MECHANICAL_HOUND_A,
    MECHANICAL_HOUND_B,
    RIRO,
    BIPEDAL_ROBOT_2,
    BIPEDAL_ROBOT_B_2,
    BIPEDAL_ROBOT_R_2,
];
