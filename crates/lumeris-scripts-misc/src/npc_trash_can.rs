//! Trash Cans on the field maps, Far East City and Tonka Island: whatever the PC hands over in the trade window is
//! destroyed. The first use explains the bin; a bin is also where the Nekomata Momo quest starts and ends.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult, npc_name};
use lumeris_scripts::flags::{Neko_01, Neko_06, World_01};

/// Whiskers of Unknown Object.
pub const WHISKERS: u32 = 10035610;

/// The shared trash can dialog; every bin runs it unchanged.
fn trash_can(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (used, momo_heart, momo_start, momo_open) = ctx.pc_mut(|pc| {
            let (a, c) = (&pc.a_mask, &pc.c_mask);
            let veteran = pc.fame() > 9 && pc.level() > 19;
            (
                c.test_flag(World_01::UsedTrashCan),
                a.test_flag(Neko_06::AnzuQuestStarted)
                    && !a.test_flag(Neko_06::GotAnzu)
                    && a.test_flag(Neko_01::MomokoQuestDone)
                    && c.test_flag(Neko_06::LearnedRecoveryMethod)
                    && !c.test_flag(Neko_06::GotMomokoShard),
                !a.test_flag(Neko_01::MomokoQuestStarted) && !a.test_flag(Neko_01::MomokoQuestDone) && veteran,
                !a.test_flag(Neko_01::MomokoQuestDone) && !a.test_flag(Neko_01::GotUnknownWhiskers) && veteran,
            )
        })?;
        if !used {
            return first_use(ctx).await;
        }
        if momo_heart {
            ctx.wait(990)?;
            ctx.show_effect(5058)?;
            ctx.wait(990)?;
            ctx.show_effect(5179)?;
            ctx.wait(1980)?;
            ctx.say_npc_t(0, 131, "(...Ah!$R;$RSomehow there's a nostalgic feeling...?!$R;$RThis presence... is Momo!!)$R;", " ")?;
            ctx.say_npc_t(0, 131, "Nyaaa~~~n!$R;", " ")?;
            ctx.wait(990)?;
            ctx.play_sound(4012, false, 100, 50)?;
            ctx.show_effect(4131)?;
            ctx.wait(5940)?;
            ctx.say_npc_t(0, 131, "Recovered the heart of$R'Burdened Demon - Nekomata (Momo)'!$R;", " ")?;
            ctx.say_npc_t(0, 131, "Big sister!$R;", "Nekomata (Anzu)")?;
            ctx.say_npc_t(0, 131, "Anzu!?$R;$RHuh? ...What was I doing...?$R;$RWhy am I in a trash bin...$R;", "Nekomata (Momo)")?;
            ctx.say_npc_t(0, 131, "(...Thank goodness.)$R;", " ")?;
            return ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_06::GotMomokoShard, true));
        }
        if momo_start {
            ctx.pc_mut(|pc| pc.a_mask.set_flag(Neko_01::MomokoQuestStarted, true))?;
            ctx.say_npc_t(0, 65535, "Meow!$R;", " ")?;
            ctx.say_npc_t(0, 65535, "...?!$R;", " ")?;
            return ctx.say_npc_t(0, 65535, "Where is that crying coming from...?$R;", " ");
        }
        // the whiskers turn up with a 9 in 100 chance and only when they fit in the bag
        if momo_open && ctx.random(1, 100)? < 10 && ctx.check_inventory(WHISKERS, 1)? {
            ctx.say_npc_t(0, 65535, "...?$R;", " ")?;
            ctx.say_npc_t(0, 65535, "What was that flash...?$R;", " ")?;
            ctx.play_sound(2040, false, 100, 50)?;
            // gift: the whiskers come once; GotUnknownWhiskers is set with the give and closes this branch
            ctx.give_item(WHISKERS, 1, 0, 0)?;
            ctx.pc_mut(|pc| pc.a_mask.set_flag(Neko_01::GotUnknownWhiskers, true))?;
            ctx.say_npc_t(0, 65535, "Obtained 'Whiskers of Unknown Object'!$R;", " ")?;
        }
        ctx.pc_mut(|pc| pc.c_int["Disposition"] += 1)?;
        discard(ctx).await
    })
}

/// Opens the trade window; whatever the PC hands over is gone.
async fn discard(ctx: &mut ScriptCtx) -> ScriptResult {
    let name = npc_name(ctx.event_id);
    ctx.npc_trade(&name).await?;
    Ok(())
}

/// The first use: the rules of the bin, then the trade window.
async fn first_use(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(World_01::UsedTrashCan, true))?;
    ctx.say_npc_t(0, 65535, "This is the 'trash bin'.$R;To keep this world clean,$R;please throw trash into the bin.$R;$RGod is watching over you anytime, anywhere.$R;", " ")?;
    match ctx.select("Would you like to see the instructions?", "", &["View", "Skip"]).await? {
        1 => {
            ctx.say_npc_t(0, 65535, "You can throw anything into the trash bin.$R;$REven special items that normally cannot be discarded$R;can be thrown into the trash bin.$R;$PDiscarded items$R;can NEVER be recovered.$R;$RBe careful when discarding items!$R;$PIf you consider it trash,$R;even if it was originally expensive,$R;it's just trash.$R;$PTrash can be thrown away through the trade window.$R;$PDrag the items you want to discard to the trade window,$R;press 'Confirm' and 'Trade'.$R;", " ")?;
            discard(ctx).await
        }
        2 => discard(ctx).await,
        _ => Ok(()),
    }
}

/// Trash Can (12000000), Northalin Cape (map 10001000): takes any item as trash.
pub const TRASH_CAN_000: EventDef = event_def(12000000, "Script.M10001000.S12000000", EventKind::Npc, trash_can);

/// Trash Can (12000001), North Acronia Plains (map 10014000): takes any item as trash.
pub const TRASH_CAN_001: EventDef = event_def(12000001, "Script.M10014000.S12000001", EventKind::Npc, trash_can);

/// Trash Can (12000002), Killer Bee Pass (map 10020000): takes any item as trash.
pub const TRASH_CAN_002: EventDef = event_def(12000002, "Script.M10020000.S12000002", EventKind::Npc, trash_can);

/// Trash Can (12000003), West Acronia Plains (map 10022000): takes any item as trash.
pub const TRASH_CAN_003: EventDef = event_def(12000003, "Script.M10022000.S12000003", EventKind::Npc, trash_can);

/// Trash Can (12000004), West Acronia Plains (map 10022000): takes any item as trash.
pub const TRASH_CAN_004: EventDef = event_def(12000004, "Script.M10022000.S12000004", EventKind::Npc, trash_can);

/// Trash Can (12000020), South Acronia Plains (map 10031000): takes any item as trash.
pub const TRASH_CAN_020: EventDef = event_def(12000020, "Script.M10031000.S12000020", EventKind::Npc, trash_can);

/// Trash Can (12000053), South Acronia Plains (map 10031000): takes any item as trash.
pub const TRASH_CAN_053: EventDef = event_def(12000053, "Script.M10031000.S12000053", EventKind::Npc, trash_can);

/// Trash Can (12000054), Gunkan Island (map 10035000): takes any item as trash.
pub const TRASH_CAN_054: EventDef = event_def(12000054, "Script.M10035000.S12000054", EventKind::Npc, trash_can);

/// Trash Can (12000055), South Lynn Cape (map 10046000): takes any item as trash.
pub const TRASH_CAN_055: EventDef = event_def(12000055, "Script.M10046000.S12000055", EventKind::Npc, trash_can);

/// Trash Can (12000056), South Lynn Cape (map 10046000): takes any item as trash.
pub const TRASH_CAN_056: EventDef = event_def(12000056, "Script.M10046000.S12000056", EventKind::Npc, trash_can);

/// Trash Can (12000057), Acronia Forest (map 10015000): takes any item as trash.
pub const TRASH_CAN_057: EventDef = event_def(12000057, "Script.M10015000.S12000057", EventKind::Npc, trash_can);

/// Trash Can (12000058), Snopp Junction (map 10004000): takes any item as trash.
pub const TRASH_CAN_058: EventDef = event_def(12000058, "Script.M10004000.S12000058", EventKind::Npc, trash_can);

/// Trash Can (12000059), Far East Highway (map 10017000): takes any item as trash.
pub const TRASH_CAN_059: EventDef = event_def(12000059, "Script.M10017000.S12000059", EventKind::Npc, trash_can);

/// Trash Can (12000060), Far East Highway (map 10017000): takes any item as trash.
pub const TRASH_CAN_060: EventDef = event_def(12000060, "Script.M10017000.S12000060", EventKind::Npc, trash_can);

/// Trash Can (12000064), Far East Highway (map 10017000): takes any item as trash.
pub const TRASH_CAN_064: EventDef = event_def(12000064, "Script.M10017000.S12000064", EventKind::Npc, trash_can);

/// Trash Can (12000061), Utena Lake (map 10032000): takes any item as trash.
pub const TRASH_CAN_061: EventDef = event_def(12000061, "Script.M10032000.S12000061", EventKind::Npc, trash_can);

/// Trash Can (12000062), Utena Lake (map 10032000): takes any item as trash.
pub const TRASH_CAN_062: EventDef = event_def(12000062, "Script.M10032000.S12000062", EventKind::Npc, trash_can);

/// Trash Can (12000063), Utena Lake (map 10032000): takes any item as trash.
pub const TRASH_CAN_063: EventDef = event_def(12000063, "Script.M10032000.S12000063", EventKind::Npc, trash_can);

/// Trash Can (12000067), East Acronia Plains (map 10025000): takes any item as trash.
pub const TRASH_CAN_067: EventDef = event_def(12000067, "Script.M10025000.S12000067", EventKind::Npc, trash_can);

/// Trash Can (12000068), Forest of Fruits (map 10030000): takes any item as trash.
pub const TRASH_CAN_068: EventDef = event_def(12000068, "Script.M10030000.S12000068", EventKind::Npc, trash_can);

/// Trash Can (12000077), East Acronia Coast (map 10034000): takes any item as trash.
pub const TRASH_CAN_077: EventDef = event_def(12000077, "Script.M10034000.S12000077", EventKind::Npc, trash_can);

/// Trash Can (12000078), Snopp Snowfield (map 10002000): takes any item as trash.
pub const TRASH_CAN_078: EventDef = event_def(12000078, "Script.M10002000.S12000078", EventKind::Npc, trash_can);

/// Trash Can (12000091), North Central Mountain Range (South Side) (map 10050000): takes any item as trash.
pub const TRASH_CAN_091: EventDef = event_def(12000091, "Script.M10050000.S12000091", EventKind::Npc, trash_can);

/// Trash Can (12000092), North Plateau (map 10049000): takes any item as trash.
pub const TRASH_CAN_092: EventDef = event_def(12000092, "Script.M10049000.S12000092", EventKind::Npc, trash_can);

/// Trash Can (12000093), North Plateau (map 10049000): takes any item as trash.
pub const TRASH_CAN_093: EventDef = event_def(12000093, "Script.M10049000.S12000093", EventKind::Npc, trash_can);

/// Trash Can (12000094), Northern Edge of Eternity (map 10051000): takes any item as trash.
pub const TRASH_CAN_094: EventDef = event_def(12000094, "Script.M10051000.S12000094", EventKind::Npc, trash_can);

/// Trash Can (12000095), Demon's Rock Bed (map 10061000): takes any item as trash.
pub const TRASH_CAN_095: EventDef = event_def(12000095, "Script.M10061000.S12000095", EventKind::Npc, trash_can);

/// Trash Can (12000115), Moomoo Grassland (map 10056000): takes any item as trash.
pub const TRASH_CAN_115: EventDef = event_def(12000115, "Script.M10056000.S12000115", EventKind::Npc, trash_can);

/// Trash Can (12000118), Far East City (map 10057000): takes any item as trash.
pub const TRASH_CAN_118: EventDef = event_def(12000118, "Script.M10057000.S12000118", EventKind::Npc, trash_can);

/// Trash Can (12000119), Far East City (map 10057000): takes any item as trash.
pub const TRASH_CAN_119: EventDef = event_def(12000119, "Script.M10057000.S12000119", EventKind::Npc, trash_can);

/// Trash Can (12000120), Far East City (map 10057000): takes any item as trash.
pub const TRASH_CAN_120: EventDef = event_def(12000120, "Script.M10057000.S12000120", EventKind::Npc, trash_can);

/// Trash Can (12000121), Far East City (map 10057000): takes any item as trash.
pub const TRASH_CAN_121: EventDef = event_def(12000121, "Script.M10057000.S12000121", EventKind::Npc, trash_can);

/// Trash Can (12000122), Far East City (map 10057000): takes any item as trash.
pub const TRASH_CAN_122: EventDef = event_def(12000122, "Script.M10057000.S12000122", EventKind::Npc, trash_can);

/// Trash Can (12000123), Far East City (map 10057000): takes any item as trash.
pub const TRASH_CAN_123: EventDef = event_def(12000123, "Script.M10057000.S12000123", EventKind::Npc, trash_can);

/// Trash Can (12000124), Far East City (map 10057000): takes any item as trash.
pub const TRASH_CAN_124: EventDef = event_def(12000124, "Script.M10057000.S12000124", EventKind::Npc, trash_can);

/// Trash Can (12000125), Far East City (map 10057000): takes any item as trash.
pub const TRASH_CAN_125: EventDef = event_def(12000125, "Script.M10057000.S12000125", EventKind::Npc, trash_can);

/// Trash Can (12000126), Far East City (map 10057000): takes any item as trash.
pub const TRASH_CAN_126: EventDef = event_def(12000126, "Script.M10057000.S12000126", EventKind::Npc, trash_can);

/// Trash Can (12000127), Far East City (map 10057000): takes any item as trash.
pub const TRASH_CAN_127: EventDef = event_def(12000127, "Script.M10057000.S12000127", EventKind::Npc, trash_can);

/// Trash Can (12000128), Far East City (map 10057000): takes any item as trash.
pub const TRASH_CAN_128: EventDef = event_def(12000128, "Script.M10057000.S12000128", EventKind::Npc, trash_can);

/// Trash Can (12000129), Far East City (map 10057000): takes any item as trash.
pub const TRASH_CAN_129: EventDef = event_def(12000129, "Script.M10057000.S12000129", EventKind::Npc, trash_can);

/// Trash Can (12000138), Tonka Island (map 10062000): takes any item as trash.
pub const TRASH_CAN_138: EventDef = event_def(12000138, "Script.M10062000.S12000138", EventKind::Npc, trash_can);

/// Trash Can (12000139), Tonka Island (map 10062000): takes any item as trash.
pub const TRASH_CAN_139: EventDef = event_def(12000139, "Script.M10062000.S12000139", EventKind::Npc, trash_can);

/// Trash Can (12000140), Tonka Island (map 10062000): takes any item as trash.
pub const TRASH_CAN_140: EventDef = event_def(12000140, "Script.M10062000.S12000140", EventKind::Npc, trash_can);

/// Trash Can (12000141), Tonka Island (map 10062000): takes any item as trash.
pub const TRASH_CAN_141: EventDef = event_def(12000141, "Script.M10062000.S12000141", EventKind::Npc, trash_can);

/// Trash Can (12000142), Tonka Island (map 10062000): takes any item as trash.
pub const TRASH_CAN_142: EventDef = event_def(12000142, "Script.M10062000.S12000142", EventKind::Npc, trash_can);

/// Trash Can (12000143), Tonka Island (map 10062000): takes any item as trash.
pub const TRASH_CAN_143: EventDef = event_def(12000143, "Script.M10062000.S12000143", EventKind::Npc, trash_can);

/// Trash Can (12000144), Tonka Island (map 10062000): takes any item as trash.
pub const TRASH_CAN_144: EventDef = event_def(12000144, "Script.M10062000.S12000144", EventKind::Npc, trash_can);

/// Trash Can (12000145), Tonka Island (map 10062000): takes any item as trash.
pub const TRASH_CAN_145: EventDef = event_def(12000145, "Script.M10062000.S12000145", EventKind::Npc, trash_can);

/// Trash Can (12000146), Tonka Island (map 10062000): takes any item as trash.
pub const TRASH_CAN_146: EventDef = event_def(12000146, "Script.M10062000.S12000146", EventKind::Npc, trash_can);

/// Trash Can (12000147), Tonka Island (map 10062000): takes any item as trash.
pub const TRASH_CAN_147: EventDef = event_def(12000147, "Script.M10062000.S12000147", EventKind::Npc, trash_can);

/// Trash Can (12000148), Tonka Island (map 10062000): takes any item as trash.
pub const TRASH_CAN_148: EventDef = event_def(12000148, "Script.M10062000.S12000148", EventKind::Npc, trash_can);

/// Trash Can (12000149), Tonka Island (map 10062000): takes any item as trash.
pub const TRASH_CAN_149: EventDef = event_def(12000149, "Script.M10062000.S12000149", EventKind::Npc, trash_can);

pub static EVENTS: &[EventDef] = &[
    TRASH_CAN_000,
    TRASH_CAN_001,
    TRASH_CAN_002,
    TRASH_CAN_003,
    TRASH_CAN_004,
    TRASH_CAN_020,
    TRASH_CAN_053,
    TRASH_CAN_054,
    TRASH_CAN_055,
    TRASH_CAN_056,
    TRASH_CAN_057,
    TRASH_CAN_058,
    TRASH_CAN_059,
    TRASH_CAN_060,
    TRASH_CAN_064,
    TRASH_CAN_061,
    TRASH_CAN_062,
    TRASH_CAN_063,
    TRASH_CAN_067,
    TRASH_CAN_068,
    TRASH_CAN_077,
    TRASH_CAN_078,
    TRASH_CAN_091,
    TRASH_CAN_092,
    TRASH_CAN_093,
    TRASH_CAN_094,
    TRASH_CAN_095,
    TRASH_CAN_115,
    TRASH_CAN_118,
    TRASH_CAN_119,
    TRASH_CAN_120,
    TRASH_CAN_121,
    TRASH_CAN_122,
    TRASH_CAN_123,
    TRASH_CAN_124,
    TRASH_CAN_125,
    TRASH_CAN_126,
    TRASH_CAN_127,
    TRASH_CAN_128,
    TRASH_CAN_129,
    TRASH_CAN_138,
    TRASH_CAN_139,
    TRASH_CAN_140,
    TRASH_CAN_141,
    TRASH_CAN_142,
    TRASH_CAN_143,
    TRASH_CAN_144,
    TRASH_CAN_145,
    TRASH_CAN_146,
    TRASH_CAN_147,
    TRASH_CAN_148,
    TRASH_CAN_149,
];
