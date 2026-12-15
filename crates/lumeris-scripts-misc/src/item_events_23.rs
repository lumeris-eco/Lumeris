//! Item events, group 23: Nekomata heart outfits, the Nekomata heart boxes and the Tita / Marsha heart boxes.

use lumeris_db::item::EquipSlot;
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult, USED_ITEM};
use lumeris_scripts::base_event;

// ---- Nekomata hearts ----------------------------------------------------------------------------------------------

/// Heart item and the Nekomata look it gives, one row per design (Nekomata, Check Ribbon, Shaman, Fur Coat, Thief,
/// Kinder, Kung Fu, Miyabi, Children, Mischievous, Fairy, Exotic, Elegant, Icicle, Marine, Arabian, Cyber, Wonder,
/// Nostalgia, Pretty Frill, Exorcist, Steampunk, Fable, Witch, Butler). Looks from monsterpict.csv.
const AI: [(u32, u32); 25] = [
    (20050200, 10260089), (20050211, 10260100), (20050223, 10260112), (20050236, 10260124),
    (20050249, 10260136), (20050262, 10260148), (20050275, 10260160), (20050289, 10260172),
    (20050302, 10260184), (20050315, 10260196), (20050328, 10260208), (20050341, 10260220),
    (20050354, 10260232), (20050369, 10260245), (20050382, 10260257), (20050394, 10260268),
    (20050407, 10260280), (20050420, 10260292), (20050433, 10260304), (20050446, 10260316),
    (20050459, 10260328), (20050472, 10260340), (20050485, 10260352), (20050498, 10260364),
    (20050511, 10260376),
];
const YAMABUKI: [(u32, u32); 25] = [
    (20050201, 10260090), (20050213, 10260102), (20050225, 10260114), (20050238, 10260126),
    (20050251, 10260138), (20050264, 10260150), (20050277, 10260162), (20050291, 10260174),
    (20050304, 10260186), (20050317, 10260198), (20050330, 10260210), (20050343, 10260222),
    (20050356, 10260234), (20050370, 10260246), (20050383, 10260258), (20050396, 10260270),
    (20050409, 10260282), (20050422, 10260294), (20050435, 10260306), (20050448, 10260318),
    (20050461, 10260330), (20050474, 10260342), (20050487, 10260354), (20050500, 10260366),
    (20050513, 10260378),
];
const SUMIRE: [(u32, u32); 25] = [
    (20050202, 10260091), (20050214, 10260103), (20050226, 10260115), (20050239, 10260127),
    (20050252, 10260139), (20050265, 10260151), (20050278, 10260163), (20050292, 10260175),
    (20050305, 10260187), (20050318, 10260199), (20050331, 10260211), (20050344, 10260223),
    (20050357, 10260235), (20050371, 10260247), (20050384, 10260259), (20050397, 10260271),
    (20050410, 10260283), (20050423, 10260295), (20050436, 10260307), (20050449, 10260319),
    (20050462, 10260331), (20050475, 10260343), (20050488, 10260355), (20050501, 10260367),
    (20050514, 10260379),
];
const AKANE: [(u32, u32); 25] = [
    (20050203, 10260092), (20050215, 10260104), (20050227, 10260116), (20050240, 10260128),
    (20050253, 10260140), (20050266, 10260152), (20050279, 10260164), (20050293, 10260176),
    (20050306, 10260188), (20050319, 10260200), (20050332, 10260212), (20050345, 10260224),
    (20050358, 10260236), (20050372, 10260248), (20050385, 10260260), (20050398, 10260272),
    (20050411, 10260284), (20050424, 10260296), (20050437, 10260308), (20050450, 10260320),
    (20050463, 10260332), (20050476, 10260344), (20050489, 10260356), (20050502, 10260368),
    (20050515, 10260380),
];
const ANZU: [(u32, u32); 25] = [
    (20050204, 10260093), (20050216, 10260105), (20050228, 10260117), (20050241, 10260129),
    (20050254, 10260141), (20050267, 10260153), (20050280, 10260165), (20050294, 10260177),
    (20050307, 10260189), (20050320, 10260201), (20050333, 10260213), (20050346, 10260225),
    (20050359, 10260237), (20050373, 10260249), (20050386, 10260261), (20050399, 10260273),
    (20050412, 10260285), (20050425, 10260297), (20050438, 10260309), (20050451, 10260321),
    (20050464, 10260333), (20050477, 10260345), (20050490, 10260357), (20050503, 10260369),
    (20050516, 10260381),
];
const KURUMI: [(u32, u32); 25] = [
    (20050206, 10260095), (20050218, 10260107), (20050230, 10260119), (20050243, 10260131),
    (20050256, 10260143), (20050269, 10260155), (20050282, 10260167), (20050296, 10260179),
    (20050309, 10260191), (20050322, 10260203), (20050335, 10260215), (20050348, 10260227),
    (20050361, 10260239), (20050375, 10260251), (20050388, 10260263), (20050401, 10260275),
    (20050414, 10260287), (20050427, 10260299), (20050440, 10260311), (20050453, 10260323),
    (20050466, 10260335), (20050479, 10260347), (20050492, 10260359), (20050505, 10260371),
    (20050518, 10260383),
];
const WAKANA: [(u32, u32); 25] = [
    (20050207, 10260096), (20050219, 10260108), (20050231, 10260120), (20050244, 10260132),
    (20050257, 10260144), (20050270, 10260156), (20050283, 10260168), (20050297, 10260180),
    (20050310, 10260192), (20050323, 10260204), (20050336, 10260216), (20050349, 10260228),
    (20050362, 10260240), (20050376, 10260252), (20050389, 10260264), (20050402, 10260276),
    (20050415, 10260288), (20050428, 10260300), (20050441, 10260312), (20050454, 10260324),
    (20050467, 10260336), (20050480, 10260348), (20050493, 10260360), (20050506, 10260372),
    (20050519, 10260384),
];
const SHIRO: [(u32, u32); 25] = [
    (20050208, 10260097), (20050220, 10260109), (20050232, 10260121), (20050245, 10260133),
    (20050258, 10260145), (20050271, 10260157), (20050284, 10260169), (20050298, 10260181),
    (20050311, 10260193), (20050324, 10260205), (20050337, 10260217), (20050350, 10260229),
    (20050363, 10260241), (20050377, 10260253), (20050390, 10260265), (20050403, 10260277),
    (20050416, 10260289), (20050429, 10260301), (20050442, 10260313), (20050455, 10260325),
    (20050468, 10260337), (20050481, 10260349), (20050494, 10260361), (20050507, 10260373),
    (20050520, 10260385),
];

/// Dresses the worn Nekomata `pet` in the look of the used heart (one of `hearts`), then takes that heart.
async fn nekomata_heart(ctx: &mut ScriptCtx, pet: u32, hearts: &'static [(u32, u32)]) -> ScriptResult {
    let used = ctx.pc_mut(|pc| pc.base.t_int[USED_ITEM] as u32)?;
    let Some(&(heart, pict)) = hearts.iter().find(|h| h.0 == used) else {
        return Ok(());
    };
    // security: the heart is checked before the pet changes and taken with no await in between
    if ctx.count_item(heart)? <= 0 {
        return Ok(());
    }
    if pet_show(ctx, pet, pict)? {
        ctx.take_item(heart, 1)?;
    }
    Ok(())
}

fn pet_show(ctx: &mut ScriptCtx, pet: u32, pict: u32) -> Result<bool, ScriptError> {
    let worn = ctx.pc_mut(|pc| pc.inventory.equipment(EquipSlot::Pet).map(|i| (i.id, i.pict_id)))?;
    match worn {
        None => ctx.say(131, "No cat spirit equipped$R;")?,
        Some((id, _)) if id != pet => ctx.say(131, "This cat spirit cannot equip that item$R;")?,
        Some((_, p)) if p != 0 => ctx.say(131, "This cat spirit already has an item equipped$R;")?,
        Some((id, _)) => {
            let name = lumeris_db::gd().items.items.base(id).name.clone();
            ctx.pet_show_replace(pict)?;
            ctx.say_npc_t(0, 0, &format!("{name} has been equipped successfully."), "")?;
            return Ok(true);
        }
    }
    Ok(false)
}

/// Ai hearts (90000585), items in `AI`: heart look for Catty (Ai) 10017903.
pub const HEART_AI: EventDef = base_event!(90000585, "Script.ItemSpecific.S90000585", Item, nekomata_heart(10017903, &AI));
/// Yamabuki hearts (90000587), items in `YAMABUKI`: heart look for Catty (Yamabuki) 10017905.
pub const HEART_YAMABUKI: EventDef =
    base_event!(90000587, "Script.ItemSpecific.S90000587", Item, nekomata_heart(10017905, &YAMABUKI));
/// Sumire hearts (90000588), items in `SUMIRE`: heart look for Catty (Sumire) 10017906.
pub const HEART_SUMIRE: EventDef =
    base_event!(90000588, "Script.ItemSpecific.S90000588", Item, nekomata_heart(10017906, &SUMIRE));
/// Akane hearts (90000589), items in `AKANE`: heart look for Catty (Akane) 10017907.
pub const HEART_AKANE: EventDef =
    base_event!(90000589, "Script.ItemSpecific.S90000589", Item, nekomata_heart(10017907, &AKANE));
/// Anzu hearts (90000590), items in `ANZU`: heart look for Catty (Anzu) 10017908.
pub const HEART_ANZU: EventDef = base_event!(90000590, "Script.ItemSpecific.S90000590", Item, nekomata_heart(10017908, &ANZU));
/// Kurumi hearts (90000592), items in `KURUMI`: heart look for Catty (Kurumi Wakana) 10017912.
pub const HEART_KURUMI: EventDef =
    base_event!(90000592, "Script.ItemSpecific.S90000592", Item, nekomata_heart(10017912, &KURUMI));
/// Wakana hearts (90000593), items in `WAKANA`: heart look for Catty (Kurumi Wakana) 10017912.
pub const HEART_WAKANA: EventDef =
    base_event!(90000593, "Script.ItemSpecific.S90000593", Item, nekomata_heart(10017912, &WAKANA));
/// Shiro hearts (90000594), items in `SHIRO`: heart look for Catty (Shiro) 10017923.
pub const HEART_SHIRO: EventDef =
    base_event!(90000594, "Script.ItemSpecific.S90000594", Item, nekomata_heart(10017923, &SHIRO));

// ---- Choose-one boxes ---------------------------------------------------------------------------------------------

/// Opens a box: the player picks one of `items` (option names `names`, the last one is Cancel).
async fn choose_box(
    ctx: &mut ScriptCtx,
    box_item: u32,
    title: &'static str,
    names: &'static [&'static str],
    items: &'static [u32],
) -> ScriptResult {
    let r = ctx.select("Which one do you want?", title, names).await?;
    let Some(&item) = usize::from(r).checked_sub(1).and_then(|i| items.get(i)) else {
        return Ok(());
    };
    // security: box and content change hands in one step after the menu, so a box dropped while the menu is open
    // (or a full bag) gives nothing and keeps the box
    if !ctx.exchange(&[(box_item, 1)], &[(item, 1)])? {
        return ctx.say_t(0, "Your bag has no room.", title);
    }
    ctx.play_sound(2040, false, 100, 50)
}

const NEKO_NAMES: [&str; 13] =
    ["Momo", "Ai", "Midori", "Yamabuki", "Sumire", "Akane", "Anzu", "Sora", "Kurumi", "Wakana", "Shiro", "Kuro", "Cancel"];
const CHECK_RIBBON_HEARTS: [u32; 12] =
    [20050210, 20050211, 20050212, 20050213, 20050214, 20050215, 20050216, 20050217, 20050218, 20050219, 20050220, 20050221];
const SHAMAN_HEARTS: [u32; 12] =
    [20050222, 20050223, 20050224, 20050225, 20050226, 20050227, 20050228, 20050229, 20050230, 20050231, 20050232, 20050233];

const TITA_NAMES: [&str; 5] =
    ["Princess Dress (F)(Tita)", "Princess Tiara (Tita)", "Princess's Shoes (Tita)", "Princess Bed (Tita)", "Cancel"];
const TITA_ITEMS: [u32; 4] = [60138103, 50117801, 50018404, 31138901];
const MARSHA_NAMES: [&str; 5] =
    ["Marching Top (Marsha)", "Marching Bottoms (Marsha)", "Marching Hat (Marsha)", "Marching Boots (Marsha)", "Cancel"];
const MARSHA_ITEMS: [u32; 4] = [60139003, 50223103, 50118603, 50017201];

/// Tita's Princess Heart BOX (90000540), item 20050189: one of the four Tita princess outfit pieces.
pub const TITA_PRINCESS_BOX: EventDef = base_event!(
    90000540,
    "Script.ItemSpecific.S90000540",
    Item,
    choose_box(20050189, "Tita's Princess Heart BOX", &TITA_NAMES, &TITA_ITEMS)
);
/// Marsha's Marching Heart BOX (90000541), item 20050190: one of the four Marsha marching outfit pieces.
pub const MARSHA_MARCHING_BOX: EventDef = base_event!(
    90000541,
    "Script.ItemSpecific.S90000541",
    Item,
    choose_box(20050190, "Marsha's Marching Heart BOX", &MARSHA_NAMES, &MARSHA_ITEMS)
);
/// Catty Check Ribbon Heart BOX (90000583), item 20050196: the Check Ribbon Heart for a chosen Nekomata.
pub const CHECK_RIBBON_BOX: EventDef = base_event!(
    90000583,
    "Script.ItemSpecific.S90000583",
    Item,
    choose_box(20050196, "Catty Check Ribbon Heart BOX", &NEKO_NAMES, &CHECK_RIBBON_HEARTS)
);
/// Catty Shaman Heart BOX (90000596), item 20050197: the Shaman Heart for a chosen Nekomata.
pub const SHAMAN_BOX: EventDef = base_event!(
    90000596,
    "Script.ItemSpecific.S90000596",
    Item,
    choose_box(20050197, "Catty Shaman Heart BOX", &NEKO_NAMES, &SHAMAN_HEARTS)
);

pub static EVENTS: &[EventDef] = &[
    HEART_AI,
    HEART_YAMABUKI,
    HEART_SUMIRE,
    HEART_AKANE,
    HEART_ANZU,
    HEART_KURUMI,
    HEART_WAKANA,
    HEART_SHIRO,
    TITA_PRINCESS_BOX,
    MARSHA_MARCHING_BOX,
    CHECK_RIBBON_BOX,
    SHAMAN_BOX,
];
