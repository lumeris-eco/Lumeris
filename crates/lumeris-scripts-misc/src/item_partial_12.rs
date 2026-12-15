//! Item events, partial group 12: Tutorial Book 3, the beginner Surprise Box (Lv 20), the Bullet Blade
//! Modification Kits and the fourteen 「海賊団と宝島」 equipment boxes.
//!
//! Sources: see the item source notes.

use lumeris_db::global::{PcGender, PcRace};
use lumeris_db::item::types::ContainerType;
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult, USED_ITEM};
use lumeris_scripts::base_event;

// ---- Tutorial Book 3 --------------------------------------------------------------------------------------------

const PLAY_GUIDE_TITLE: &str = "Intermediate Play Guide";

/// guess: the whole card text; the card itself is known to be read by double-click and kept.
async fn play_guide(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(
        0,
        "Once you are used to fighting,$Rinvite other adventurers$Rand form a party.",
        PLAY_GUIDE_TITLE,
    )?;
    ctx.say_t(
        0,
        "Keep potions in your bag$Rand repair your equipment$Rbefore a long trip.",
        PLAY_GUIDE_TITLE,
    )?;
    ctx.say_t(0, "You may throw this card away$Ronce you have read it.", PLAY_GUIDE_TITLE)
}

/// Tutorial Book 3 (90000067), item 10020107 (Intermediate Play Guide card): shows advice; not used up.
pub const S90000067: EventDef = base_event!(90000067, "Script.ItemSpecific.S90000067", Item, play_guide());

// ---- Surprise Box (Lv 20) ---------------------------------------------------------------------------------------

// guess: the 30-day rental expiry, taken over from the Lv 30 box; the costume groups are the Lv 30 box lists.
use crate::item_research_19::{FEMALE_SETS, MALE_SETS, RENTAL_MINUTES};

const SURPRISE_BOX_LV20_ITEM: u32 = 10049099;
const SURPRISE_BOX_LV25_ITEM: u32 = 10073600;
const HEAL_POTION: u32 = 10000103;
const MAGIC_POTION: u32 = 10000102;
const STAMINA_POTION: u32 = 10000108;

async fn surprise_box_lv20(ctx: &mut ScriptCtx) -> ScriptResult {
    let (level, race, gender) = ctx.pc_mut(|pc| (pc.level(), pc.race, pc.gender))?;
    if level < 20 {
        return ctx.say_t(0, "This box opens at base level 20.", "");
    }
    let give = [(HEAL_POTION, 50), (MAGIC_POTION, 50), (STAMINA_POTION, 50), (SURPRISE_BOX_LV25_ITEM, 1)];
    // security: the box and its stackable contents change hands in one step, so a missing box or a full bag gives
    // nothing
    if !ctx.exchange(&[(SURPRISE_BOX_LV20_ITEM, 1)], &give)? {
        return Ok(());
    }
    let race_group = match race {
        PcRace::Emil => Some(0),
        PcRace::Titania => Some(1),
        PcRace::Dominion => Some(2),
        PcRace::Dem | PcRace::None => None,
    };
    if let Some(g) = race_group {
        let sets = if gender == PcGender::Female { &FEMALE_SETS } else { &MALE_SETS };
        // guess: the group right after the race group (the Lv 30 box gives the one after that)
        // security: the box is already taken above; rentals cannot go through `exchange`, and an item that does not
        // fit the bag goes to the warehouse
        for &id in sets[(g + 1) % 3] {
            ctx.give_item(id, 1, 0, RENTAL_MINUTES)?;
        }
    }
    ctx.play_sound(2040, false, 100, 50)
}

/// Surprise Box (Lv 20) (90000723), item 10049099: opens at base level 20; gives 50 each of Heal, Magic and Stamina
/// Potion, one 30-day rental costume set and Surprise Box (Lv 25). DEM and raceless characters get no costume set.
pub const S90000723: EventDef = base_event!(90000723, "Script.ItemSpecific.S90000723", Item, surprise_box_lv20());

// ---- Bullet Blade Modification Kits -----------------------------------------------------------------------------

/// First grade (G1) of each Bullet Blade line: Prototype and Barrett Saber, in blade and handgun form. G1-G9 follow
/// as +0..+8 (LV 30, 40, ... 110).
const BLADE_LINES: [u32; 4] = [60012400, 60012500, 60095300, 60095400];

/// (kit, lowest grade index it upgrades, highest grade index it upgrades); index 0 = G1.
/// Bronze: LV 50 and below (G1-G3); Silver: LV 60-80 (G4-G6); Gold: LV 90 and above (G7-G8, G9 is the last grade).
const KITS: [(u32, u32, u32); 3] = [(10135600, 0, 2), (10135500, 3, 5), (10135400, 6, 7)];

const KIT_TITLE: &str = "Bullet Blade Modification Kit";

/// The grade index of `id` in a Bullet Blade line, if it is one.
fn blade_grade(id: u32) -> Option<u32> {
    BLADE_LINES.iter().find(|&&b| (b..=b + 8).contains(&id)).map(|&b| id - b)
}

async fn modify_blade(ctx: &mut ScriptCtx) -> ScriptResult {
    let used = ctx.pc_mut(|pc| pc.base.t_int[USED_ITEM] as u32)?;
    let Some(&(kit, lo, hi)) = KITS.iter().find(|k| k.0 == used) else {
        return Ok(());
    };
    // guess: only blades in the body bag (not worn) are offered, picked from a menu
    let blades: Vec<(u32, u32, String)> = ctx.pc_mut(|pc| {
        let db = &lumeris_db::data::gd().items.items;
        pc.inventory
            .get_container(ContainerType::Body)
            .iter()
            .filter(|i| blade_grade(i.id).is_some_and(|g| (lo..=hi).contains(&g)))
            .map(|i| (i.slot, i.id, i.base_data(db).name.clone()))
            .collect()
    })?;
    if blades.is_empty() {
        // guess: refusal text
        return ctx.say_t(0, "You have no Bullet Blade in your bag$Rthat this kit can modify.", KIT_TITLE);
    }
    let mut opts: Vec<&str> = blades.iter().map(|b| b.2.as_str()).collect();
    opts.push("Cancel");
    let r = ctx.select("Choose a Bullet Blade to modify:", KIT_TITLE, &opts).await?;
    let Some(&(slot, id, _)) = usize::from(r).checked_sub(1).and_then(|i| blades.get(i)) else {
        return Ok(());
    };
    // security: the bag may have changed while the menu was open, so the slot must still hold the same blade
    let Some(mut upgraded) = ctx.pc_mut(|pc| {
        pc.inventory.get_container(ContainerType::Body).iter().find(|i| i.slot == slot && i.id == id).cloned()
    })?
    else {
        return Ok(());
    };
    // security: kit, then blade, then the new blade, with no await in between; a missing kit stops before the blade
    ctx.take_item(kit, 1)?;
    ctx.take_item_by_slot(slot, 1)?;
    // guess: the blade keeps its state (enhancements, cards, durability) and only its grade changes; never fails
    upgraded = upgraded.clone_item();
    upgraded.id = id + 1;
    upgraded.stack = 1;
    ctx.give_item_obj(upgraded)?;
    ctx.play_sound(2040, false, 100, 50)
}

/// Bullet Blade Modification Kit Gold / Silver / Bronze (90000654-90000656), items 10135400 / 10135500 / 10135600:
/// one Bullet Blade of the kit's level range (Prototype or Barrett Saber, blade or handgun form) becomes the same
/// blade one grade up; the kit is used up.
pub const S90000654: EventDef = base_event!(90000654, "Script.ItemSpecific.S90000654", Item, modify_blade());
pub const S90000655: EventDef = base_event!(90000655, "Script.ItemSpecific.S90000655", Item, modify_blade());
pub const S90000656: EventDef = base_event!(90000656, "Script.ItemSpecific.S90000656", Item, modify_blade());

// ---- 「海賊団と宝島」 equipment boxes ----------------------------------------------------------------------------

/// (box, pieces it can give); each box gives one +0 piece.
/// guess: the Hermit Hood box gives one of its three base colours and the Jonbera box one of types A-J, at random
/// with equal chances; the Pirate Musket box gives the single gun, not the dual one.
const PIRATE_BOXES: [(u32, &[u32]); 14] = [
    (20051451, &[50141400, 50141406, 50141412]), // Hermit Hood (White / Black / Brown)
    (20051452, &[60167700]),                     // Jonbera Dress (White)
    (
        20051453,
        &[60167800, 60167810, 60167820, 60167830, 60167840, 60167850, 60167860, 60167870, 60167880, 60167890],
    ), // Jonbera A-J (Blue)
    (20051454, &[50252600]),                     // Jonbera Skirt (Blue)
    (20051455, &[50252700]),                     // Jonbera Pants (Blue)
    (20051456, &[60167900]),                     // Pirate Coat (Brown)
    (20051457, &[50252800]),                     // Pirate Bottoms (Brown)
    (20051458, &[50253000]),                     // Pirate Shoes (Brown)
    (20051459, &[60168000]),                     // Surf Tops Female (Blue)
    (20051460, &[50252900]),                     // Surf Pants (Blue)
    (20051461, &[50141500]),                     // Spirit Mantle (White)
    (20051462, &[50141600]),                     // Shoulder Mantle (White)
    (20051463, &[60054600]),                     // Pirate Hatchet (Iron)
    (20051464, &[60097100]),                     // Pirate Musket (Gold)
];

async fn open_pirate_box(ctx: &mut ScriptCtx) -> ScriptResult {
    let used = ctx.pc_mut(|pc| pc.base.t_int[USED_ITEM] as u32)?;
    let Some(&(bx, pool)) = PIRATE_BOXES.iter().find(|b| b.0 == used) else {
        return Ok(());
    };
    let item = pool[ctx.random(0, pool.len() as i32 - 1)? as usize];
    // security: box and content change hands in one step, so without the box or with a full bag nothing happens
    ctx.exchange(&[(bx, 1)], &[(item, 1)])?;
    Ok(())
}

/// Equipment boxes of 「海賊団と宝島」 (90000846), items 20051451-20051464: each gives one +0 piece of its series.
pub const S90000846: EventDef = base_event!(90000846, "Script.ItemSpecific.S90000846", Item, open_pirate_box());

pub static EVENTS: &[EventDef] = &[S90000067, S90000723, S90000654, S90000655, S90000656, S90000846];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kit_ranges_follow_blade_grades() {
        assert_eq!(blade_grade(60012400), Some(0));
        assert_eq!(blade_grade(60095408), Some(8));
        assert_eq!(blade_grade(60012409), None);
        // every grade but the last has exactly one kit, G9 none
        for g in 0..9 {
            let kits = KITS.iter().filter(|k| (k.1..=k.2).contains(&g)).count();
            assert_eq!(kits, usize::from(g < 8), "grade index {g}");
        }
    }
}
