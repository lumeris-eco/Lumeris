//! Catty heart boxes: each gives the picked Catty colour's heart of its outfit set.
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::base_event;

/// Menu colours, in the order of every `hearts` list below; the last option cancels.
const COLOURS: &[&str] = &[
    "Momo", "Ai", "Midori", "Yamabuki", "Sumire", "Akane", "Anzu", "Sora", "Kurumi", "Wakana", "Shiro", "Kuro", "Cancel",
];

/// Gives the heart of the picked colour for the box.
async fn heart_box(ctx: &mut ScriptCtx, box_item: u32, hearts: &'static [u32; 12]) -> ScriptResult {
    let r = ctx.select("Which Catty is the heart for?", "", COLOURS).await?;
    let Some(&heart) = usize::from(r).checked_sub(1).and_then(|i| hearts.get(i)) else {
        return Ok(());
    };
    // security: box and heart change hands in one step after the menu, so a box dropped while the menu is open or a
    // full bag gives nothing and keeps the box
    if !ctx.exchange(&[(box_item, 1)], &[(heart, 1)])? {
        return Ok(());
    }
    ctx.play_sound(2040, false, 100, 50)
}

/// Catty Fur Coat Heart BOX (90000624), item 20050234: gives one Fur Coat Heart (20050235-20050246) for the picked Catty colour.
pub const S90000624: EventDef = base_event!(
    90000624,
    "Script.ItemSpecific.S90000624",
    Item,
    heart_box(20050234, &[20050235, 20050236, 20050237, 20050238, 20050239, 20050240, 20050241, 20050242, 20050243, 20050244, 20050245, 20050246])
);
/// Catty Thief Heart BOX (90000637), item 20050247: gives one Thief Heart (20050248-20050259) for the picked Catty colour.
pub const S90000637: EventDef = base_event!(
    90000637,
    "Script.ItemSpecific.S90000637",
    Item,
    heart_box(20050247, &[20050248, 20050249, 20050250, 20050251, 20050252, 20050253, 20050254, 20050255, 20050256, 20050257, 20050258, 20050259])
);
/// Catty Kinder Heart Box (90000651), item 20050260: gives one Kinder Heart (20050261-20050272) for the picked Catty colour.
pub const S90000651: EventDef = base_event!(
    90000651,
    "Script.ItemSpecific.S90000651",
    Item,
    heart_box(20050260, &[20050261, 20050262, 20050263, 20050264, 20050265, 20050266, 20050267, 20050268, 20050269, 20050270, 20050271, 20050272])
);
/// Catty Kung Fu Heart BOX (90000664), item 20050273: gives one Kung Fu Heart (20050274-20050285) for the picked Catty colour.
pub const S90000664: EventDef = base_event!(
    90000664,
    "Script.ItemSpecific.S90000664",
    Item,
    heart_box(20050273, &[20050274, 20050275, 20050276, 20050277, 20050278, 20050279, 20050280, 20050281, 20050282, 20050283, 20050284, 20050285])
);
/// Catty Miyabi Heart Box (90000679), item 20050287: gives one Miyabi Heart (20050288-20050299) for the picked Catty colour.
pub const S90000679: EventDef = base_event!(
    90000679,
    "Script.ItemSpecific.S90000679",
    Item,
    heart_box(20050287, &[20050288, 20050289, 20050290, 20050291, 20050292, 20050293, 20050294, 20050295, 20050296, 20050297, 20050298, 20050299])
);
/// Catty Children Heart Box (90000692), item 20050300: gives one Children Heart (20050301-20050312) for the picked Catty colour.
pub const S90000692: EventDef = base_event!(
    90000692,
    "Script.ItemSpecific.S90000692",
    Item,
    heart_box(20050300, &[20050301, 20050302, 20050303, 20050304, 20050305, 20050306, 20050307, 20050308, 20050309, 20050310, 20050311, 20050312])
);
/// Catty Mischievous Heart Box (90000707), item 20050313: gives one Mischievous Heart (20050314-20050325) for the picked Catty colour.
pub const S90000707: EventDef = base_event!(
    90000707,
    "Script.ItemSpecific.S90000707",
    Item,
    heart_box(20050313, &[20050314, 20050315, 20050316, 20050317, 20050318, 20050319, 20050320, 20050321, 20050322, 20050323, 20050324, 20050325])
);
/// Catty Fairy Heart Box (90000720), item 20050326: gives one Fairy Heart (20050327-20050338) for the picked Catty colour.
pub const S90000720: EventDef = base_event!(
    90000720,
    "Script.ItemSpecific.S90000720",
    Item,
    heart_box(20050326, &[20050327, 20050328, 20050329, 20050330, 20050331, 20050332, 20050333, 20050334, 20050335, 20050336, 20050337, 20050338])
);
/// Catty Exotic Heart Box (90000598), item 20050339: gives one Exotic Heart (20050340-20050351) for the picked Catty colour.
pub const S90000598: EventDef = base_event!(
    90000598,
    "Script.ItemSpecific.S90000598",
    Item,
    heart_box(20050339, &[20050340, 20050341, 20050342, 20050343, 20050344, 20050345, 20050346, 20050347, 20050348, 20050349, 20050350, 20050351])
);
/// Catty Elegant Heart Box (90000599), item 20050352: gives one Elegant Heart (20050353-20050364) for the picked Catty colour.
pub const S90000599: EventDef = base_event!(
    90000599,
    "Script.ItemSpecific.S90000599",
    Item,
    heart_box(20050352, &[20050353, 20050354, 20050355, 20050356, 20050357, 20050358, 20050359, 20050360, 20050361, 20050362, 20050363, 20050364])
);
/// Catty Icicle Heart Box (90000601), item 20050366: gives one Icicle Heart (20050367-20050378) for the picked Catty colour.
pub const S90000601: EventDef = base_event!(
    90000601,
    "Script.ItemSpecific.S90000601",
    Item,
    heart_box(20050366, &[20050367, 20050369, 20050368, 20050370, 20050371, 20050372, 20050373, 20050374, 20050375, 20050376, 20050377, 20050378])
);
/// Catty Marine Heart Box (90000602), item 20050379: gives one Marine Heart (20050380-20050391) for the picked Catty colour.
pub const S90000602: EventDef = base_event!(
    90000602,
    "Script.ItemSpecific.S90000602",
    Item,
    heart_box(20050379, &[20050380, 20050382, 20050381, 20050383, 20050384, 20050385, 20050386, 20050387, 20050388, 20050389, 20050390, 20050391])
);
/// Catty Arabian Heart Box (90000631), item 20050392: gives one Arabian Heart (20050393-20050404) for the picked Catty colour.
pub const S90000631: EventDef = base_event!(
    90000631,
    "Script.ItemSpecific.S90000631",
    Item,
    heart_box(20050392, &[20050393, 20050394, 20050395, 20050396, 20050397, 20050398, 20050399, 20050400, 20050401, 20050402, 20050403, 20050404])
);
/// Catty Cyber Heart Box (90000632), item 20050405: gives one Cyber Heart (20050406-20050417) for the picked Catty colour.
pub const S90000632: EventDef = base_event!(
    90000632,
    "Script.ItemSpecific.S90000632",
    Item,
    heart_box(20050405, &[20050406, 20050407, 20050408, 20050409, 20050410, 20050411, 20050412, 20050413, 20050414, 20050415, 20050416, 20050417])
);
pub static EVENTS: &[EventDef] = &[
    S90000624, S90000637, S90000651, S90000664, S90000679, S90000692, S90000707,
    S90000720, S90000598, S90000599, S90000601, S90000602, S90000631, S90000632,
];
