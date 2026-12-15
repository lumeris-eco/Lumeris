//! Item events, group 20: DEM skill boxes, EX Nekomata weapon boxes and the second garden key box.
use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult, USED_ITEM};
use lumeris_scripts::{base_event, bases};

/// The used item (`USED_ITEM`) when it is one of `items` (variants sharing the event), else the first.
fn used_of(ctx: &mut ScriptCtx, items: &[u32]) -> Result<u32, ScriptError> {
    let used = ctx.pc_mut(|pc| pc.base.t_int[USED_ITEM] as u32)?;
    Ok(if items.contains(&used) { used } else { items[0] })
}

// ---- DEM skill boxes ----------------------------------------------------------------------------------------------
// Chip lists: the official ECO SHOP DEM chip page (econline.gungho.jp/gamedata/item/extraitem/demchip.html).

const PICK_CHIP: &str = "Choose a skill chip:";

const AINS_BOX: u32 = 16018000;
const DRY_BOX: u32 = 16018200;
const ACHT_BOX: u32 = 16018501;
const NEUN_BOX: u32 = 16018502;
const ZEHN_BOX: u32 = 16018503;
const ZIEBEN_BOX: u32 = 16021200;

const AINS_NAMES: [&str; 16] = [
    "Grass Trap", "Hiding", "Wrist Blow", "Vital Strike", "Piercing Arrow", "Concentration", "Quick Slash Combo 1",
    "Blow", "Sword Waltz", "Energy Shock", "Healing", "Thunder Bolt", "Earth Tremor", "Ice Arrow", "Fireball",
    "Black Widow",
];
const AINS_CHIPS: [u32; 16] = [
    85601100, 85401800, 85301100, 85401900, 85403000, 85300500, 85400000, 85300400, 85500300, 85500200, 85503100,
    85501800, 85501700, 85501600, 85501500, 85503800,
];
const DRY_NAMES: [&str; 8] = [
    "Soul Burn", "Life Take", "Acid Mist", "Life Staff", "Piercing Shot", "Choking Gas", "Flash Grenade", "Bluff",
];
const DRY_CHIPS: [u32; 8] = [85504700, 85504600, 85502900, 85501000, 85403800, 85402800, 85402600, 85400600];
const ZIEBEN_NAMES: [&str; 7] = [
    "Glass from Ren", "Crossing Edge", "Sonic Breaker", "Rapid Strike", "Coudegra", concat!("Leg", "acy Spell"),
    "Insanity Vortex",
];
const ZIEBEN_CHIPS: [u32; 7] = [85303200, 85404500, 85404600, 85404700, 85404800, 85505800, 85505900];
const ACHT_NAMES: [&str; 15] = [
    "Increased Human Property Damage", "Increased Human Avoidance Rate", "Blow Arm", "Bullet Arm", "Slash Arm",
    "Thrust Arm", "Avoid Burst", "Protect", "Sweep", "Slide", "Overrange", "Energy Shield", "Magic Shield",
    "Resurrection", "Marksman Aura",
];
const ACHT_CHIPS: [u32; 15] = [
    85303400, 85303500, 85303600, 85303700, 85303800, 85303900, 85404900, 85405100, 85405200, 85405300, 85405600,
    85506000, 85506100, 85506200, 85405000,
];
const NEUN_NAMES: [&str; 13] = [
    "Follow-up", "Claymore Trap", "Burst Shot", "Set Bomb", "Teleport", "Debilist", "Clutter", "Chain Lightning",
    "Fire Aura", "Water Aura", "Wind Aura", "Earth Aura", "Skill Break",
];
const NEUN_CHIPS: [u32; 13] = [
    85304000, 85405400, 85405500, 85405700, 85506300, 85506400, 85506500, 85506800, 85507000, 85507100, 85507200,
    85507300, 85602200,
];
const ZEHN_NAMES: [&str; 14] = [
    "Increase Critical Damage", "Vital Shot", "Nautio", "Large Wheels", "Merciless Shadow", "Strong Body",
    "Impact Shot", "Spirit Protect", "Vital Rousing", "Mental Rousing", "Light Whirl", "Black Flare",
    "Weapon Enhance", "Gale Thunder",
];
const ZEHN_CHIPS: [u32; 14] = [
    85303300, 85405800, 85405900, 85406000, 85406100, 85406200, 85406300, 85406400, 85506600, 85506700, 85506900,
    85507400, 85602500, 85602600,
];

/// DEM Skill Box / Ains (90000606), item 16018000: a DEM picks one of 16 skill chips.
pub const DEM_SKILL_BOX_AINS: EventDef = base_event!(
    90000606,
    "Script.ItemSpecific.S90000606",
    Item,
    bases::dem_skill_box(AINS_BOX, PICK_CHIP, &AINS_NAMES, &AINS_CHIPS)
);
/// DEM Skill Box / Dry (90000608), item 16018200: a DEM picks one of 8 skill chips.
pub const DEM_SKILL_BOX_DRY: EventDef = base_event!(
    90000608,
    "Script.ItemSpecific.S90000608",
    Item,
    bases::dem_skill_box(DRY_BOX, PICK_CHIP, &DRY_NAMES, &DRY_CHIPS)
);
/// DEM Skill Box / Zieben (90000605), item 16021200: a DEM picks one of 7 skill chips.
pub const DEM_SKILL_BOX_ZIEBEN: EventDef = base_event!(
    90000605,
    "Script.ItemSpecific.S90000605",
    Item,
    bases::dem_skill_box(ZIEBEN_BOX, PICK_CHIP, &ZIEBEN_NAMES, &ZIEBEN_CHIPS)
);

/// DEM Skill Box / Achat, Noin, Zane (90000754), items 16018501, 16018502, 16018503: a DEM picks one chip of the
/// used box's list (15, 13 or 14 chips).
pub const DEM_SKILL_BOX_8_9_10: EventDef =
    event_def(90000754, "Script.ItemSpecific.S90000754", EventKind::Item, dem_skill_box_8_9_10);

fn dem_skill_box_8_9_10(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match used_of(ctx, &[ACHT_BOX, NEUN_BOX, ZEHN_BOX])? {
            NEUN_BOX => bases::dem_skill_box(ctx, NEUN_BOX, PICK_CHIP, &NEUN_NAMES, &NEUN_CHIPS).await,
            ZEHN_BOX => bases::dem_skill_box(ctx, ZEHN_BOX, PICK_CHIP, &ZEHN_NAMES, &ZEHN_CHIPS).await,
            _ => bases::dem_skill_box(ctx, ACHT_BOX, PICK_CHIP, &ACHT_NAMES, &ACHT_CHIPS).await,
        }
    })
}

// ---- EX Nekomata weapon boxes -------------------------------------------------------------------------------------
// Weapon lists: the official ECO SHOP partner page (econline.gungho.jp/gamedata/item/extraitem/pet.html).

const NEKO_TITLE: &str = "EX Nekomata Weapon BOX";
const PICK_WEAPON: &str = "Choose a weapon:";

const NEKO_1_NAMES: [&str; 8] = [
    "P. Iron Ghost Club", "P. Paper Fan", "P. Marching Tiny", "P. Bear Buster", "P. Ancient Wand",
    "P. Pururu Staff", "P. Mikes Baton", "Cancel",
];
const NEKO_1: [u32; 7] = [65005500, 65005600, 65005700, 65015300, 65025500, 65025600, 65025700];
const NEKO_2_NAMES: [&str; 14] = [
    "P. Serpent Eye Umbrella", "P. 1000 Needles", "P. Lightning Speed Stick", "P. Tennis Club's Racket",
    "P. Hand Sakura", "P. Grim Ripper Scythe", "P. Grim Ripper Scythe Dark", "P. Bug Net", "P. Bug Net *",
    "P. Lightning Wand", "P. Flame Wand", "P. Minstrel Note", "P. Jongleur Note", "Cancel",
];
const NEKO_2: [u32; 13] = [
    65006300, 65006400, 65006500, 65006600, 65006700, 65015600, 65015700, 65026400, 65026500, 65026600, 65026700,
    65026800, 65026900,
];
const NEKO_3_NAMES: [&str; 12] = [
    "P. Ruby Mace", "P. Sapphire Mace", "P. Large Anchor", "P. Time-Space Fire Staff", "P. Time-Space Water Staff",
    "P. Time-Space Wind Staff", "P. Time-Space Earth Staff", "P. Time-Space Light Staff", "P. Time-Space Dark Staff",
    "P. Sacred Staff (Green)", "P. Sacred Staff (Blue)", "Cancel",
];
const NEKO_3: [u32; 11] = [
    65007200, 65007300, 65007500, 65027600, 65027700, 65027800, 65027900, 65028000, 65028100, 65028200, 65028300,
];
const NEKO_4_NAMES: [&str; 13] = [
    "P. Festival Lantern", "P. Festival Lantern *", "P. Whisk", "P. Sky Frying Pan", "P. Titania Rod",
    "P. High Titania Rod", "P. Heart Queen's Staff", "P. Flower Bloom Stick", "P. King's Cane", "P. Skull Stick",
    "P. God Seed Staff", "P. Tiny Rake", "Cancel",
];
const NEKO_4: [u32; 12] = [
    65008000, 65008100, 65008200, 65008300, 65028900, 65029000, 65029100, 65029200, 65029300, 65029400, 65029500,
    65029600,
];
const NEKO_5_NAMES: [&str; 9] = [
    "P. Thor Hammer", "P. Chrono Star", "P. Urchin Star", "P. Funkotsusaishin", "P. Dragon Blow bar",
    "P. Machine Axe", "P. Magical Scythe", "P. Tomato Staff", "Cancel",
];
const NEKO_5: [u32; 8] = [65008700, 65008800, 65008900, 65009000, 65016600, 65016700, 65016800, 65029800];

/// Gives the picked weapon for the box; the last option (Cancel) ends the use.
async fn weapon_box(
    ctx: &mut ScriptCtx,
    box_item: u32,
    names: &'static [&'static str],
    weapons: &'static [u32],
) -> ScriptResult {
    if ctx.count_item(box_item)? <= 0 {
        return Ok(());
    }
    let r = ctx.select(PICK_WEAPON, NEKO_TITLE, names).await?;
    let Some(&weapon) = usize::from(r).checked_sub(1).and_then(|i| weapons.get(i)) else {
        return Ok(());
    };
    // security: box and weapon change hands in one step after the menu, so a box dropped while the menu is open
    // gives nothing and a full bag keeps the box
    if !ctx.exchange(&[(box_item, 1)], &[(weapon, 1)])? {
        return Ok(());
    }
    ctx.play_sound(2040, false, 100, 50)
}

/// EX Nekomata Weapon BOX 1 (90000622), item 16020100: picks one of 7 Nekomata weapons.
pub const NEKO_WEAPON_BOX_1: EventDef = base_event!(
    90000622,
    "Script.ItemSpecific.S90000622",
    Item,
    weapon_box(16020100, &NEKO_1_NAMES, &NEKO_1)
);
/// EX Nekomata Weapon BOX 2 (90000678), item 16021100: picks one of 13 Nekomata weapons.
pub const NEKO_WEAPON_BOX_2: EventDef = base_event!(
    90000678,
    "Script.ItemSpecific.S90000678",
    Item,
    weapon_box(16021100, &NEKO_2_NAMES, &NEKO_2)
);
/// EX Nekomata Weapon BOX 3 (90000734), item 16021101: picks one of 11 Nekomata weapons.
pub const NEKO_WEAPON_BOX_3: EventDef = base_event!(
    90000734,
    "Script.ItemSpecific.S90000734",
    Item,
    weapon_box(16021101, &NEKO_3_NAMES, &NEKO_3)
);
/// EX Nekomata Weapon BOX 4 (90000735), item 16021102: picks one of 12 Nekomata weapons.
pub const NEKO_WEAPON_BOX_4: EventDef = base_event!(
    90000735,
    "Script.ItemSpecific.S90000735",
    Item,
    weapon_box(16021102, &NEKO_4_NAMES, &NEKO_4)
);
/// EX Nekomata Weapon BOX 5 (90000736), item 16021103: picks one of 8 Nekomata weapons.
pub const NEKO_WEAPON_BOX_5: EventDef = base_event!(
    90000736,
    "Script.ItemSpecific.S90000736",
    Item,
    weapon_box(16021103, &NEKO_5_NAMES, &NEKO_5)
);

// ---- Second garden key box ----------------------------------------------------------------------------------------

const GARDEN2_BOX: u32 = 16021600;
const GARDEN2_KEY: u32 = 10022701;

/// Sky Garden Activation Key (2nd Unit) BOX (90000665), item 16021600: gives the second garden key and unlocks the
/// account's second garden (official ECO SHOP description).
pub const GARDEN2_KEY_BOX: EventDef =
    event_def(90000665, "Script.ItemSpecific.S90000665", EventKind::Item, garden2_key_box);

fn garden2_key_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (first, second) = ctx.pc_mut(|pc| (pc.fgarden.is_some(), pc.fgarden2.is_some()))?;
        if !first {
            return ctx.say_t(131, "You need a Flying Garden before you can open this box.", "");
        }
        if second {
            return ctx.say_t(131, "You already have a second Flying Garden.", "");
        }
        // security: box and key change hands in one step; a missing box or a full bag unlocks nothing
        if !ctx.exchange(&[(GARDEN2_BOX, 1)], &[(GARDEN2_KEY, 1)])? {
            return Ok(());
        }
        ctx.create_second_garden()?;
        ctx.play_sound(2060, false, 100, 50)?;
        ctx.say_t(131, "Your second Flying Garden is ready! Choose 'Switch Garden' at the rope to summon it.", "")
    })
}

pub static EVENTS: &[EventDef] = &[
    DEM_SKILL_BOX_AINS,
    DEM_SKILL_BOX_DRY,
    DEM_SKILL_BOX_ZIEBEN,
    DEM_SKILL_BOX_8_9_10,
    NEKO_WEAPON_BOX_1,
    NEKO_WEAPON_BOX_2,
    NEKO_WEAPON_BOX_3,
    NEKO_WEAPON_BOX_4,
    NEKO_WEAPON_BOX_5,
    GARDEN2_KEY_BOX,
];
