//! Item events, engine group 26: the recommended-set packs. They share event 90000210, which is registered in
//! ecor_kuji_cs_1.rs and opens them here by the used item. Contents are the official
//! recommended-set page (see the item source notes), names matched to item ids in item.csv / item3.csv.

use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError};

pub static EVENTS: &[EventDef] = &[];

/// Tiny's Special Exchange Coupon and its torn half.
const COUPON: u32 = 16002800;
const TORN_COUPON: u32 = 16002801;
/// Rocket Booster in the Platinum Set, a 30-day rental from its first equip.
const ROCKET_BOOSTER: u32 = 16002900;

const QUEST_POINT_PLUS: u32 = 16000000;
const EXP_50: u32 = 16000100;
const DROP_PLUS: u32 = 16000200;
const JOB_EXP_50: u32 = 16001000;
const VIGOR_SELECTION_PACK: u32 = 16003000;
const EXP_50_30D: u32 = 16000102;
const DROP_PLUS_30D: u32 = 16000202;
const JOB_EXP_50_30D: u32 = 16001002;
const TINY_STORAGE_30D: u32 = 16001102;
const GOLEM_GATHERING_30D: u32 = 16003100;
const INSURANCE_REINFORCE: u32 = 16001300;
const SUPER_CRYSTAL_BOX: u32 = 16005700;
const STR_BOX: u32 = 16011000;
const DEX_BOX: u32 = 16011100;
const VIT_BOX: u32 = 16011300;
const MAG_BOX: u32 = 16011500;
const DEM_SKILL_BOX_ZWEI: u32 = 16018100;
const DEMIC_CUSTOMIZE_30D: u32 = 16006430;
const COST_LIMIT_A_30D: u32 = 16006100;
const COST_LIMIT_B_30D: u32 = 16006110;
const EP_100_30D: u32 = 16006220;

/// The items of recommended set `pack`, and whether it also holds the rental Rocket Booster.
fn contents(pack: u32) -> Option<(&'static [(u32, u16)], bool)> {
    Some(match pack {
        // Happy Beginner Set and its variant
        16003500 | 16003508 => (
            &[(QUEST_POINT_PLUS, 2), (EXP_50, 2), (DROP_PLUS, 2), (JOB_EXP_50, 2), (VIGOR_SELECTION_PACK, 1), (COUPON, 1)],
            false,
        ),
        // Platinum Set
        16003503 => (
            &[
                (EXP_50_30D, 1),
                (DROP_PLUS_30D, 1),
                (JOB_EXP_50_30D, 1),
                (TINY_STORAGE_30D, 1),
                (GOLEM_GATHERING_30D, 1),
                (COUPON, 4),
            ],
            true,
        ),
        // Adventure Set Trial and its variant
        16003504 | 16003509 => (&[(EXP_50, 2), (JOB_EXP_50, 2), (TORN_COUPON, 1)], false),
        // Reinforcing Armor Set
        16003506 => (&[(INSURANCE_REINFORCE, 3), (SUPER_CRYSTAL_BOX, 3), (COUPON, 2)], false),
        // Expert Adventure Set
        16003507 => (&[(EXP_50_30D, 1), (JOB_EXP_50_30D, 1), (COUPON, 2)], false),
        // DEM Basic Pack
        16007300 => (&[(EP_100_30D, 1), (DEMIC_CUSTOMIZE_30D, 1), (COST_LIMIT_A_30D, 1), (COST_LIMIT_B_30D, 1), (COUPON, 2)], false),
        // DEM Pack Macht (Power)
        16018600 => (
            &[
                (STR_BOX, 1),
                (VIT_BOX, 1),
                (DEM_SKILL_BOX_ZWEI, 1),
                (DEMIC_CUSTOMIZE_30D, 1),
                (COST_LIMIT_A_30D, 1),
                (COST_LIMIT_B_30D, 1),
                (COUPON, 3),
            ],
            false,
        ),
        // DEM Pack Magia (Magic)
        16018700 => (
            &[
                (MAG_BOX, 1),
                (DEX_BOX, 1),
                (DEM_SKILL_BOX_ZWEI, 1),
                (DEMIC_CUSTOMIZE_30D, 1),
                (COST_LIMIT_A_30D, 1),
                (COST_LIMIT_B_30D, 1),
                (COUPON, 3),
            ],
            false,
        ),
        _ => return None,
    })
}

/// Opens recommended set `pack`: false when `pack` is not one. A set opened without the pack in the bag, or into a
/// full bag, changes nothing.
pub async fn open_recommend_set(ctx: &mut ScriptCtx, pack: u32) -> Result<bool, ScriptError> {
    let Some((give, booster)) = contents(pack) else { return Ok(false) };
    let mut give = give.to_vec();
    // the booster comes unstarted: its 30 days start on its first equip (see `first_equip_rental_minutes`)
    if booster {
        give.push((ROCKET_BOOSTER, 1));
    }
    // security: the pack and its contents change hands in one step, so a missing pack or a full bag gives nothing
    if ctx.exchange(&[(pack, 1)], &give)? {
        ctx.play_sound(2040, false, 100, 50)?;
    }
    Ok(true)
}
