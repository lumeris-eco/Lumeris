//! The later Main Story chapters as step tables for [`crate::main_story_walk`]: The Deep Green Door 1 and 2 (navi
//! events 14 and 15), Eternal Bond 1 (16), Memories of the Ice Queen (17) and The Red Ancient City (18). Steps without
//! an NPC of their own run on the map event of the navi map (run on every load of that map).

use futures::future::BoxFuture;
use lumeris_db::actor::ActorPc;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::MZTYSFlags;

use crate::main_story::{self, E9, E14, E15, E16, E17, E18};
use crate::main_story_walk::{Act, Chapter, Step, ask, finished, talk, walk};

/// The El Ciel tower lobby cell (Titus's laboratory).
const LAB: u32 = crate::main_story_beyond_the_truth::TOWER_LOBBY;
/// The El Ciel lower-layer portal by the Titania transfer room.
const LOWER_EXIT: u32 = crate::main_story_beyond_the_truth::TRANSFER_PORTAL;

/// Map events (event id = map id).
pub const DOWNTOWN: u32 = 10024000;
pub const MAIMAI: u32 = 10059000;
pub const BAOBAB: u32 = 10059100;
pub const WIND_CAVE_2F: u32 = 20073000;
pub const WEST_PLAINS: u32 = 10022000;
pub const HILLS: u32 = 10013000;
pub const UNDEAD_ISLAND: u32 = 10019100;
pub const ICE_CAVE: u32 = 20211000;
pub const BRICK_CITY: u32 = 10055000;
pub const DEEPEST_ROOM: u32 = 50217000;

/// Story field map of the Matankikuru fight.
pub const WIND_CAVE_1F_FIELD: u32 = 50195000;

// NPCs that already have a script elsewhere reach these chapters through `main_story::hook`.
const SHY_BOY: u32 = 11001060;
const GOSSIP: u32 = 11001033;
const CRAFTSMAN: u32 = 11001069;
const MAIMAI_GUIDE: u32 = 11001058;
const CAFE_MASTER: u32 = 11000668;
const BRU_HQ: u32 = 11000768;

const TITUS_DOWNTOWN: u32 = 11003252;
const ROUGH_MAN: u32 = 11003255;
const TITUS_UPTOWN: u32 = 11003258;
const TITUS_LAB_GUIDE: u32 = 11003275;
const CARAVAN: u32 = 11003296;
const MONK: u32 = 11003409;
const TIL_SHOP: u32 = 11003386;
const FULLER: u32 = 11003387;
const FORSETI: u32 = 11003388;
const GNEE: u32 = 11003389;
const TIL_CAVE: u32 = 11003410;
const TIL_TREE: u32 = 11003411;
const RESEARCHER_COAST: u32 = 11004046;
const BRU_COAST: u32 = 11004041;
const MEMBER_DESERT: u32 = 11004049;
const RESEARCHER_OASIS: u32 = 11004057;
const BRU_TENT: u32 = 11004052;
const MASTER_NIGHT: u32 = 11004053;
const MASTER_DAY: u32 = 11004060;
const BRU_CITY: u32 = 11004065;
const CHARLES_TENT: u32 = 11004070;
const RESEARCHERS: [u32; 3] = [11004071, 11004072, 11004073];
const BRU_CENTER: u32 = 11004074;
const CHARLES_GATE: u32 = 11004079;
const CHARLES_RUINS: u32 = 11004086;

pub const MATANKIKURU: u32 = 15620003;

static DEEP_GREEN_1: [Step; 11] = [
    talk(&[LAB], "Tita", "Oh, it's you!$R;Brother went out on business again.$R;$PI'm bored...... I want to see$R;the world below with my own eyes!$R;"),
    talk(&[LOWER_EXIT], "Tita", "Here's the way out!$R;Come on, let's go down together.$R;"),
    talk(&[DOWNTOWN], "Tita", "So this is Downtown!$R;$PI heard Emil lives here.$R;He said Tonka has lots of funny people.$R;"),
    talk(&[SHY_BOY], "Shy Boy", "A girl with wings looking around?$R;$PN-not that I care, but the lady$R;over there knows every rumor.$R;"),
    talk(&[GOSSIP], "Gossip Woman", "Did you hear? Something strange$R;lives deep in Maimai Island.$R;$PThe fishermen won't go near the cave.$R;"),
    talk(&[MAIMAI], "Tita", "Maimai Island! It's so green.$R;$PLet's go further in, to the forest.$R;"),
    talk(&[BAOBAB], "Man Betting on Fishing", "You want to go into the wind cave?$R;$PThen catch me one Horse Mackerel.$R;Take this rod and bait. Off you go!$R;"),
    ask(&[BAOBAB], "Man Betting on Fishing", "Did you catch my Horse Mackerel?$R;", "Hand over a Horse Mackerel?"),
    talk(&[WIND_CAVE_2F], "Tita", "Someone is calling me......$R;from the middle of the cave.$R;"),
    talk(&[WIND_CAVE_2F], "???", "......Leave, Titania child.$R;$PThis place is not for you.$R;"),
    talk(&[DOWNTOWN], "Demis", "Tita told me everything.$R;$PThank you for keeping her safe.$R;I'll be up again soon.$R;"),
];

static DEEP_GREEN_2: [Step; 11] = [
    talk(&[LAB], "Titus", "Tita went down to the Emil World$R;without telling me!$R;$PI'm going after her. Will you come?$R;"),
    talk(&[LOWER_EXIT], "Titus", "The south exit leads below.$R;Let's hurry.$R;"),
    talk(&[TITUS_DOWNTOWN], "Emil", "Titus? Tita was here yesterday.$R;$PShe went to ask around Downtown.$R;"),
    talk(&[ROUGH_MAN], "Rough-looking Man", "The winged girl? She flew off to Tonka.$R;$PYou'll need a Tonka entry permit$R;to follow her, pal.$R;"),
    ask(&[TITUS_UPTOWN], "Titus", "The ship to Tonka leaves from here.$R;$PDo you have an entry permit?$R;", "Hand over a Tonka entry permit?"),
    talk(&[CRAFTSMAN], "Titus", "Let's ask the craftsman.$R;$P(The craftsman saw a winged girl$R;heading for the shy boy.)$R;"),
    talk(&[SHY_BOY], "Shy Boy", "Her again? She went to Maimai Island.$R;N-not that I was watching!$R;"),
    ask(&[MAIMAI_GUIDE], "Titus", "To Maimai Island, then.$R;The flight costs 200 gold.$R;", "Pay 200 gold and fly?"),
    talk(&[BAOBAB], "Titus", "Tita's trail goes into the wind cave.$R;Stay close.$R;"),
    talk(&[BAOBAB], "Titus", "Matankikuru everywhere!$R;Clear the way, I'll cover you!$R;"),
    talk(&[TITUS_LAB_GUIDE], "Titus", "Tita is safe. Thank you.$R;$PShe wants to see more of this world.$R;Maybe...... I should let her.$R;"),
];

static ETERNAL_BOND: [Step; 7] = [
    talk(&[WEST_PLAINS], "Lux", "You are the one Emil trusts.$R;$PHastur has taken someone dear to us.$R;Gather your friends at Emil's house.$R;"),
    talk(&[DOWNTOWN], "Emil", "Lux came to you too?$R;$PLet's look for clues on the West Plains.$R;"),
    talk(&[WEST_PLAINS], "Marc", "Zanaf's tracks lead north,$R;to the Acronia Hills.$R;"),
    talk(&[HILLS], "Nagi", "Hastur passed here.$R;The caravan merchant may have seen him.$R;"),
    talk(&[CARAVAN], "Caravan Merchant", "A man in a dark coat?$R;He crossed to Undead Island.$R;"),
    talk(&[UNDEAD_ISLAND], "Marc", "Master...... Zanaf is here.$R;But Hastur is inside him.$R;"),
    talk(&[UNDEAD_ISLAND], "Zanaf", "......Run. I can't hold him back!$R;"),
];

static ICE_QUEEN: [Step; 10] = [
    talk(&[ICE_CAVE], " ", "(A cold voice echoes from the ice.$R;Someone in Northern may know more.)$R;"),
    talk(&[MONK], "Northern Monk", "The voice in the ice cave?$R;Til at the shop studies the old tales.$R;"),
    talk(&[TIL_SHOP], "Til", "The Ice Queen's memory sleeps there.$R;$PWe need permission from Fuller,$R;Forseti and Gnee to go deeper.$R;"),
    talk(&[FULLER], "Fuller", "If Til trusts you, so do I.$R;Ask Forseti next.$R;"),
    talk(&[FORSETI], "Forseti", "Bring me one Unmelting Ice.$R;Then I'll know you are ready.$R;"),
    ask(&[FORSETI], "Forseti", "Did you bring the Unmelting Ice?$R;", "Hand over the Unmelting Ice?"),
    talk(&[GNEE], "Gnee", "Two have agreed? Then so do I.$R;Tell Til.$R;"),
    talk(&[TIL_SHOP], "Til", "Everyone agreed! I'll take you there.$R;"),
    talk(&[TIL_CAVE], "Til", "The World Tree lies beyond.$R;Her memory is in the ice.$R;"),
    talk(&[TIL_TREE], "Til", "......So this was her wish.$R;$PTake this record. Keep her song.$R;"),
];

static RED_CITY: [Step; 16] = [
    talk(&[CAFE_MASTER], "Bar Master", "Bru is looking for gang members.$R;Some treasure in the desert, he says.$R;"),
    talk(&[BRU_HQ], "Officer Bru", "An ancient city under Carmine!$R;$PTonka's researchers are on the coast.$R;Find out what they know.$R;"),
    talk(&[RESEARCHER_COAST], "Tonka Researcher", "The ruins? Our team went into the desert.$R;"),
    talk(&[BRU_COAST], "Officer Bru", "The desert it is!$R;Follow our members.$R;"),
    talk(&[MEMBER_DESERT], "Mystery Gang Member", "This way! The oasis!$R;"),
    talk(&[RESEARCHER_OASIS], "Tonka Researcher", "Our leader Charles is in Carmine Brick City.$R;"),
    talk(&[BRU_TENT], "Officer Bru", "Charles, huh?$R;Ask the bar master here first.$R;"),
    talk(&[MASTER_NIGHT], "Bar Master", "Wait for the day. The road is safer then.$R;"),
    talk(&[MASTER_DAY], "Bar Master", "Go north, west, then north.$R;The city is there.$R;"),
    talk(&[BRU_CITY], "Officer Bru", "We made it! The Tonka tent is over there.$R;"),
    talk(&[CHARLES_TENT], "Charles", "The treasure? Ask my three researchers.$R;One by the entrance, one northeast,$R;one southwest.$R;"),
    Step {
        events: &RESEARCHERS,
        who: "Tonka Researcher",
        text: "Here are my notes on the ruins.$R;",
        act: Act::Each,
    },
    talk(&[BRU_CENTER], "Officer Bru", "Good work! Let's meet Charles$R;at the ruins' gate.$R;"),
    talk(&[CHARLES_GATE], "Charles", "We go in together.$R;"),
    talk(&[CHARLES_RUINS], "Charles", "The deepest room is ahead.$R;Check it is safe, then call us in.$R;"),
    Step {
        events: &[DEEPEST_ROOM],
        who: " ",
        text: "(The room is quiet. You call the others in,$R;and the team gathers around the old relics.)$R;",
        act: Act::Leave(&[("Carmine Brick City", BRICK_CITY, 128, 230), ("Carmine Coast", 10080000, 58, 75)]),
    },
];

fn after_final_battle(pc: &ActorPc) -> bool {
    finished(pc, &E9)
}
fn after_deep_green_1(pc: &ActorPc) -> bool {
    finished(pc, &E14)
}
fn after_deep_green_2(pc: &ActorPc) -> bool {
    finished(pc, &E15)
}
fn anyone(_: &ActorPc) -> bool {
    true
}
fn gang_member(pc: &ActorPc) -> bool {
    pc.c_mask.test_flag(MZTYSFlags::AskedMystery2)
}

pub static DEEP_GREEN_DOOR_1: Chapter = Chapter { chain: &E14, opens: after_final_battle, steps: &DEEP_GREEN_1 };
pub static DEEP_GREEN_DOOR_2: Chapter = Chapter { chain: &E15, opens: after_deep_green_1, steps: &DEEP_GREEN_2 };
pub static ETERNAL_BOND_1: Chapter = Chapter { chain: &E16, opens: after_deep_green_2, steps: &ETERNAL_BOND };
pub static ICE_QUEEN_MEMORY: Chapter = Chapter { chain: &E17, opens: anyone, steps: &ICE_QUEEN };
pub static RED_ANCIENT_CITY: Chapter = Chapter { chain: &E18, opens: gang_member, steps: &RED_CITY };

/// Runs the scene of these chapters for this event, if one matches the PC's progress.
pub async fn hook(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    for ch in main_story::CHAPTERS {
        if walk(ctx, ch).await? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// A chapter NPC with nothing to say for the PC's progress.
fn npc(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !main_story::hook(ctx).await? {
            ctx.say(131, "...")?;
        }
        Ok(())
    })
}

/// A map event: the scene for the PC's progress, else nothing.
fn place(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        main_story::hook(ctx).await?;
        Ok(())
    })
}

macro_rules! npc {
    ($id:literal, $map:literal) => {
        event_def($id, concat!("Script.M", $map, ".S", $id), EventKind::Npc, npc)
    };
}
macro_rules! place {
    ($map:literal) => {
        event_def($map, concat!("Script.M", $map), EventKind::Npc, place)
    };
}

pub static EVENTS: &[EventDef] = &[
    place!(10024000),
    place!(10059000),
    place!(10059100),
    place!(20073000),
    place!(10022000),
    place!(10013000),
    place!(10019100),
    place!(20211000),
    place!(50217000),
    npc!(11003252, 10024000),
    npc!(11003255, 10024000),
    npc!(11003258, 10023000),
    npc!(11003275, 10024000),
    npc!(11003296, 10013000),
    npc!(11003409, 20118001),
    npc!(11003386, 20114001),
    npc!(11003387, 20118002),
    npc!(11003388, 20128001),
    npc!(11003389, 20102001),
    npc!(11003410, 20211000),
    npc!(11003411, 20212000),
    npc!(11004046, 10080000),
    npc!(11004041, 10080000),
    npc!(11004049, 10100007),
    npc!(11004057, 10090001),
    npc!(11004052, 30240014),
    npc!(11004053, 10090001),
    npc!(11004060, 10090000),
    npc!(11004065, 10055000),
    npc!(11004070, 30240022),
    npc!(11004071, 10055000),
    npc!(11004072, 10055000),
    npc!(11004073, 10055000),
    npc!(11004074, 10055000),
    npc!(11004079, 10055000),
    npc!(11004086, 20260000),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn step_tables_match_the_chains() {
        for ch in main_story::CHAPTERS {
            assert_eq!(ch.steps.len(), ch.chain.steps.len(), "{}", ch.chain.key);
            for s in ch.steps {
                assert!(!s.events.is_empty());
            }
        }
    }
}
