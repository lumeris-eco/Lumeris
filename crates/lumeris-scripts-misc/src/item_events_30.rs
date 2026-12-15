//! Item events, group 30: the Expert partner Act Cubes that teach the summoned partner their skill.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult, USED_ITEM};

/// Teaches the partner the used cube (rows of `partner_actcube.csv`); the cube is used up only when it is learned.
async fn learn(ctx: &mut ScriptCtx, cubes: &[u32]) -> ScriptResult {
    let used = ctx.pc_mut(|pc| pc.base.t_int[USED_ITEM] as u32)?;
    // security: only a cube of this event is taught, and only while it is held, so the event cannot teach a free cube
    if !cubes.contains(&used) || ctx.count_item(used)? < 1 {
        return Ok(());
    }
    ctx.on_partner_cube_learn(used)?;
    Ok(())
}

macro_rules! cube_event {
    ($name:ident, $f:ident, $event:literal, [$($item:literal),+]) => {
        fn $f(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
            Box::pin(learn(ctx, &[$($item),+]))
        }
        #[doc = concat!("Expert Act Cube event ", stringify!($event), ", items ", $(stringify!($item), " ",)+ ": teaches the partner the used cube.")]
        pub const $name: EventDef =
            event_def($event, concat!("Script.ItemSpecific.S", stringify!($event)), EventKind::Item, $f);
    };
}

cube_event!(HEALING_EXPERT, healing_expert, 90000774, [68301028]);
cube_event!(CONCENTRATE_EXPERT, concentrate_expert, 90000775, [68301029]);
cube_event!(CRITICAL_EXPERT, critical_expert, 90000776, [68301030]);
// Assault, Stamina Take, Avoid Burst, Slugish
cube_event!(ASSAULT_EXPERT, assault_expert, 90000777, [68301031, 68301033, 68301034, 68301035]);
cube_event!(CURE_POISON_EXPERT, cure_poison_expert, 90000789, [68301032]);
cube_event!(ZEN_EXPERT, zen_expert, 90000790, [68301037]);
cube_event!(MAGIC_POISON_EXPERT, magic_poison_expert, 90000780, [68301040]);
// Fungu Attack, Howl
cube_event!(FUNGU_ATTACK_EXPERT, fungu_attack_expert, 90000781, [68301041, 68301042]);
// Emity Roar, Rage About, Glitter Body
cube_event!(EMITY_ROAR_EXPERT, emity_roar_expert, 90000782, [68301043, 68301044, 68301045]);
// Plant Poison, Rose Whip, Plant Healing
cube_event!(PLANT_POISON_EXPERT, plant_poison_expert, 90000783, [68301046, 68301047, 68301048]);
// Bestial Roar, Violent Topic
cube_event!(BESTIAL_ROAR_EXPERT, bestial_roar_expert, 90000784, [68301049, 68301050]);
// Sacred Embrace, Backlash, Solid Aura, Defense Burst, Lullaby, Attack Burst
cube_event!(SACRED_EMBRACE_EXPERT, sacred_embrace_expert, 90000785, [68301070, 68301071, 68301076, 68301077, 68301078, 68301079]);

pub static EVENTS: &[EventDef] = &[
    HEALING_EXPERT,
    CONCENTRATE_EXPERT,
    CRITICAL_EXPERT,
    ASSAULT_EXPERT,
    CURE_POISON_EXPERT,
    ZEN_EXPERT,
    MAGIC_POISON_EXPERT,
    FUNGU_ATTACK_EXPERT,
    EMITY_ROAR_EXPERT,
    PLANT_POISON_EXPERT,
    BESTIAL_ROAR_EXPERT,
    SACRED_EMBRACE_EXPERT,
];
