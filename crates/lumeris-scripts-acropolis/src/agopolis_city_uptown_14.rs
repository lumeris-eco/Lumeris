//! Uptown (map 10023000): Tenkai, the Title King, the gate guards, the trash cans and the silent NPCs.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult, npc_name};
use lumeris_scripts::flags::{Neko_01, Neko_06, World_01};

/// An NPC without dialog: the click only ends the event.
fn nothing(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

// ---- Uptown: Tenkai (11002995) ------------------------------------------------------------------------------------

const TENKAI_ID: u32 = 11002995;

/// Tenkai (11002995), Uptown (map 10023000): bond starter gifts and the instruction and achievement point shops.
pub const TENKAI: EventDef = event_def(
    TENKAI_ID,
    "Script.M10023000.S11002995",
    EventKind::Npc,
    tenkai,
);

fn tenkai(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (first, pupils) = ctx.pc_mut(|pc| {
            (
                !pc.bond_first_reward && (pc.master != 0 || !pc.pupilins.is_empty()),
                pc.pupilins.len(),
            )
        })?;
        if first {
            give_first_reward(ctx, pupils > 0)?;
        }
        let (teach, achieve) =
            ctx.pc_mut(|pc| (pc.bond_teaching_point, pc.bond_achievement_point))?;
        ctx.say_npc(
            TENKAI_ID,
            131,
            &format!(
                "I am Tenkai, keeper of the master-and-apprentice bond.$R;$RInstruction Points: {teach}$R;Achievement Points: {achieve}$R;"
            ),
        )?;
        match ctx
            .select(
                "What do you need?",
                "",
                &["Exchange Instruction Points", "Exchange Achievement Points", "About the bond system", "Nothing"],
            )
            .await?
        {
            1 => instruction_shop(ctx).await,
            2 => achievement_shop(ctx).await,
            3 => ctx.say_npc(
                TENKAI_ID,
                131,
                "A master Lv55 or above (or a third-tier job) may take an apprentice$R;below Lv50. While you are on the same map, your apprentice gains$R;+20% experience, and you earn points for their growth.$R;",
            ),
            _ => Ok(()),
        }
    })
}

/// The one-time gift for a bonded master (EXP Stock 5000) or apprentice (beginner boosters).
fn give_first_reward(ctx: &mut ScriptCtx, master: bool) -> ScriptResult {
    if master {
        // gift: once per character; bond_first_reward is set right after the give
        ctx.give_item(16014600, 1, 0, 0)?;
        ctx.say_npc(
            TENKAI_ID,
            131,
            "A gift for taking on an apprentice. Use it well.$R;",
        )?;
    } else {
        // gift: once per character; bond_first_reward is set right after the gives
        ctx.give_item(16000106, 1, 0, 0)?;
        // gift: same once-only starter set
        ctx.give_item(16001005, 1, 0, 0)?;
        // gift: same once-only starter set
        ctx.give_item(16000203, 1, 0, 0)?;
        ctx.say_npc(
            TENKAI_ID,
            131,
            "A gift for your first steps. Grow well under your master.$R;",
        )?;
    }
    ctx.pc_mut(|pc| {
        pc.bond_first_reward = true;
        pc.c_int["BondFirstReward"] = 1;
    })
}

/// Instruction point prizes: the points are spent.
async fn instruction_shop(ctx: &mut ScriptCtx) -> ScriptResult {
    let choice = ctx
        .select(
            "Instruction Point Exchange",
            "",
            &[
                "Apprentice Support Set (100P)",
                "Auto-Recovery Set (300P)",
                "Element Attack Set 1 (320P)",
                "Element Attack Set 2 (320P)",
                "Drinkable Hot Spring (380P)",
                "Finest Goods Set (600P)",
                "Master Support Set (700P)",
                "Drinkable Hot Spring x5 Set (1600P)",
            ],
        )
        .await?;
    let (cost, goods): (i32, &[(u32, u16)]) = match choice {
        1 => (
            100,
            &[
                (10000103, 5),
                (10000102, 5),
                (10000108, 5),
                (10000106, 5),
                (10000604, 5),
            ],
        ),
        2 => (300, &[(10000105, 5), (10000101, 5), (10000107, 5)]),
        3 => (320, &[(10000401, 5), (10000403, 5), (10000404, 5)]),
        4 => (320, &[(10000405, 7), (10000407, 7)]),
        5 => (380, &[(10093400, 1)]),
        6 => (600, &[(10000603, 2), (10000609, 2)]),
        7 => (700, &[(10093500, 5), (10093501, 5), (10093502, 5)]),
        8 => (1600, &[(10093400, 5)]),
        _ => return Ok(()),
    };
    if !spend_teaching(ctx, cost)? {
        return Ok(());
    }
    for &(id, n) in goods {
        // gift: paid with the instruction points spent above
        ctx.give_item(id, n, 0, 0)?;
    }
    let left = ctx.pc_mut(|pc| pc.bond_teaching_point)?;
    ctx.say_npc(
        TENKAI_ID,
        131,
        &format!("Here you are. Remaining Instruction Points: {left}$R;"),
    )
}

/// Achievement point prizes: the points are a threshold, and each prize is given once per character.
async fn achievement_shop(ctx: &mut ScriptCtx) -> ScriptResult {
    let choice = ctx
        .select(
            "Achievement Point Exchange",
            "",
            &[
                "Mini Acropolis (24000P)",
                "Mini West Fort (48000P)",
                "Mini El Ciel (72000P)",
                "Mini Sky Castle (288000P)",
            ],
        )
        .await?;
    let (needed, item, bit) = match choice {
        1 => (24000, 31163600, 1),
        2 => (48000, 31163700, 2),
        3 => (72000, 31163800, 4),
        4 => (288000, 31163900, 8),
        _ => return Ok(()),
    };
    if ctx.pc_mut(|pc| pc.bond_achievement_point)? < needed {
        return ctx.say_npc(
            TENKAI_ID,
            131,
            &format!("You need {needed} Achievement Points for this.$R;"),
        );
    }
    // security: each achievement prize is given once per character; the points are a threshold and would otherwise mint unlimited tradeable copies
    let fresh = ctx.pc_mut(|pc| {
        let claimed = pc.c_int["BondAchieveClaimed"];
        if claimed & bit != 0 {
            return false;
        }
        pc.c_int["BondAchieveClaimed"] = claimed | bit;
        true
    })?;
    if !fresh {
        return Ok(());
    }
    // gift: gated by the achievement point threshold and given once per prize
    ctx.give_item(item, 1, 0, 0)?;
    ctx.say_npc(TENKAI_ID, 131, "A token of your dedication as a master.$R;")
}

/// Checks and takes `cost` instruction points in one step, then stores and sends the new balance.
fn spend_teaching(ctx: &mut ScriptCtx, cost: i32) -> Result<bool, ScriptError> {
    let paid = ctx.pc_mut(|pc| {
        if pc.bond_teaching_point < cost {
            return false;
        }
        pc.bond_teaching_point -= cost;
        pc.c_int["BondTeachingPoint"] = pc.bond_teaching_point;
        true
    })?;
    if !paid {
        ctx.say_npc(
            TENKAI_ID,
            131,
            "You don't have enough Instruction Points.$R;",
        )?;
        return Ok(false);
    }
    ctx.send_bond_points()?;
    Ok(true)
}

// ---- Uptown: Tido, Tido Girl's Supporters and Tonka Express Staff -------------------------------------------------

/// Tido (13000070), Uptown (map 10023000): no dialog.
pub const TIDO_1: EventDef = event_def(
    13000070,
    "Script.M10023000.S13000070",
    EventKind::Npc,
    nothing,
);
/// Tido (13000079), Uptown (map 10023000): no dialog.
pub const TIDO_2: EventDef = event_def(
    13000079,
    "Script.M10023000.S13000079",
    EventKind::Npc,
    nothing,
);
/// Tido Girl's Supporter (13000060), Uptown (map 10023000): no dialog.
pub const TIDO_SUPPORTER_1: EventDef = event_def(
    13000060,
    "Script.M10023000.S13000060",
    EventKind::Npc,
    nothing,
);
/// Tido Girl's Supporter (13000075), Uptown (map 10023000): no dialog.
pub const TIDO_SUPPORTER_2: EventDef = event_def(
    13000075,
    "Script.M10023000.S13000075",
    EventKind::Npc,
    nothing,
);

// ---- Uptown: Title King (11004924) --------------------------------------------------------------------------------

const TITLE_KING_ID: u32 = 11004924;

/// Title King (11004924), Uptown (map 10023000): finishes the title tutorial navi and explains titles.
pub const TITLE_KING: EventDef = event_def(
    TITLE_KING_ID,
    "Script.M10023000.S11004924",
    EventKind::Npc,
    title_king,
);

fn title_king(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // The single-step tutorial navi 10202660 finishes by talking to this NPC.
        ctx.navi_quest_completed_up(10202660)?;
        ctx.say_npc(
            TITLE_KING_ID,
            131,
            "Ho ho ho!$R;Welcome, welcome!$R;$RI am the Title King!$R;The one who knows all there is to know$R;about \"Titles\" in this world.$R;",
        )?;
        let options = [
            "Nothing for now",
            "What is a Title?",
            "How do I get Titles?",
            "How do I equip Titles?",
        ];
        let msg = match ctx
            .select("What would you like to know?", "", &options)
            .await?
        {
            1 => "Ho ho! Come back anytime$R;you wish to learn about Titles!$R;",
            2 => {
                "A \"Title\" is a mark of honor$R;you earn through your deeds!$R;$PWhen you accomplish certain feats,$R;complete quests, or defeat monsters,$R;you may be awarded a Title.$R;$PAnd here's the best part:$R;equipping a Title doesn't just look good,$R;it grants you bonus stats too!$R;"
            }
            3 => {
                "Titles are earned in many ways!$R;$P- Clearing special quests$R;$P- Defeating powerful monsters$R;$P- Reaching certain milestones$R;$PEach Title has its own condition.$R;Keep adventuring, and the Titles$R;will come to you naturally!$R;"
            }
            4 => {
                "Open your Title window$R;from the menu to see every Title$R;you have collected.$R;$PA Title is made of parts:$R;a Subject, a Conjunction, a Predicate,$R;and a Combat title.$R;$PMix and match the parts you own$R;to build the perfect Title$R;and enjoy its stat bonuses!$R;"
            }
            _ => return Ok(()),
        };
        ctx.say_npc(TITLE_KING_ID, 131, msg)
    })
}

/// Tonka Express Staff (11001335), Uptown (map 10023000): the Main Story ride to Tonka Island, otherwise no dialog.
pub const TONKA_EXPRESS_STAFF: EventDef = event_def(
    11001335,
    "Script.M10023000.S11001335",
    EventKind::Npc,
    tonka_express_staff,
);

fn tonka_express_staff(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        lumeris_scripts_quests::main_story::hook(ctx).await?;
        Ok(())
    })
}

// ---- Uptown: Trash Cans (12000005-12000076) -----------------------------------------------------------------------

/// Trash Can (12000005), Uptown (map 10023000): takes any item as trash.
pub const TRASH_CAN_01: EventDef = event_def(
    12000005,
    "Script.M10023000.S12000005",
    EventKind::Npc,
    trash_can,
);
/// Trash Can (12000007), Uptown (map 10023000): takes any item as trash.
pub const TRASH_CAN_02: EventDef = event_def(
    12000007,
    "Script.M10023000.S12000007",
    EventKind::Npc,
    trash_can,
);
/// Trash Can (12000009), Uptown (map 10023000): takes any item as trash.
pub const TRASH_CAN_03: EventDef = event_def(
    12000009,
    "Script.M10023000.S12000009",
    EventKind::Npc,
    trash_can,
);
/// Trash Can (12000011), Uptown (map 10023000): takes any item as trash.
pub const TRASH_CAN_04: EventDef = event_def(
    12000011,
    "Script.M10023000.S12000011",
    EventKind::Npc,
    trash_can,
);
/// Trash Can (12000017), Uptown (map 10023000): takes any item as trash.
pub const TRASH_CAN_05: EventDef = event_def(
    12000017,
    "Script.M10023000.S12000017",
    EventKind::Npc,
    trash_can,
);
/// Trash Can (12000018), Uptown (map 10023000): takes any item as trash.
pub const TRASH_CAN_06: EventDef = event_def(
    12000018,
    "Script.M10023000.S12000018",
    EventKind::Npc,
    trash_can,
);
/// Trash Can (12000019), Uptown (map 10023000): takes any item as trash.
pub const TRASH_CAN_07: EventDef = event_def(
    12000019,
    "Script.M10023000.S12000019",
    EventKind::Npc,
    trash_can,
);
/// Trash Can (12000021), Uptown (map 10023000): takes any item as trash.
pub const TRASH_CAN_08: EventDef = event_def(
    12000021,
    "Script.M10023000.S12000021",
    EventKind::Npc,
    trash_can,
);
/// Trash Can (12000022), Uptown (map 10023000): takes any item as trash.
pub const TRASH_CAN_09: EventDef = event_def(
    12000022,
    "Script.M10023000.S12000022",
    EventKind::Npc,
    trash_can,
);
/// Trash Can (12000069), Uptown (map 10023000): takes any item as trash.
pub const TRASH_CAN_10: EventDef = event_def(
    12000069,
    "Script.M10023000.S12000069",
    EventKind::Npc,
    trash_can,
);
/// Trash Can (12000070), Uptown (map 10023000): takes any item as trash.
pub const TRASH_CAN_11: EventDef = event_def(
    12000070,
    "Script.M10023000.S12000070",
    EventKind::Npc,
    trash_can,
);
/// Trash Can (12000071), Uptown (map 10023000): takes any item as trash.
pub const TRASH_CAN_12: EventDef = event_def(
    12000071,
    "Script.M10023000.S12000071",
    EventKind::Npc,
    trash_can,
);
/// Trash Can (12000072), Uptown (map 10023000): takes any item as trash.
pub const TRASH_CAN_13: EventDef = event_def(
    12000072,
    "Script.M10023000.S12000072",
    EventKind::Npc,
    trash_can,
);
/// Trash Can (12000073), Uptown (map 10023000): takes any item as trash.
pub const TRASH_CAN_14: EventDef = event_def(
    12000073,
    "Script.M10023000.S12000073",
    EventKind::Npc,
    trash_can,
);
/// Trash Can (12000074), Uptown (map 10023000): takes any item as trash.
pub const TRASH_CAN_15: EventDef = event_def(
    12000074,
    "Script.M10023000.S12000074",
    EventKind::Npc,
    trash_can,
);
/// Trash Can (12000075), Uptown (map 10023000): takes any item as trash.
pub const TRASH_CAN_16: EventDef = event_def(
    12000075,
    "Script.M10023000.S12000075",
    EventKind::Npc,
    trash_can,
);
/// Trash Can (12000076), Uptown (map 10023000): takes any item as trash.
pub const TRASH_CAN_17: EventDef = event_def(
    12000076,
    "Script.M10023000.S12000076",
    EventKind::Npc,
    trash_can,
);

const WHISKERS: u32 = 10035610;

/// The NPC trade window of this trash can; whatever the player hands over is destroyed.
async fn discard(ctx: &mut ScriptCtx) -> ScriptResult {
    let name = npc_name(ctx.event_id);
    ctx.npc_trade(&name).await?;
    Ok(())
}

fn trash_can(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (used, momo, quest1, quest2) = ctx.pc_mut(|pc| {
            let (a, c) = (&pc.a_mask, &pc.c_mask);
            let veteran = pc.fame() > 9 && pc.level() > 19;
            (
                c.test_flag(World_01::UsedTrashCan),
                a.test_flag(Neko_06::AnzuQuestStarted)
                    && !a.test_flag(Neko_06::GotAnzu)
                    && a.test_flag(Neko_01::MomokoQuestDone)
                    && c.test_flag(Neko_06::LearnedRecoveryMethod)
                    && !c.test_flag(Neko_06::GotMomokoShard),
                !a.test_flag(Neko_01::MomokoQuestStarted)
                    && !a.test_flag(Neko_01::MomokoQuestDone)
                    && veteran,
                !a.test_flag(Neko_01::MomokoQuestDone)
                    && !a.test_flag(Neko_01::GotUnknownWhiskers)
                    && veteran,
            )
        })?;
        if !used {
            return first_use(ctx).await;
        }
        if momo {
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
            ctx.say_npc_t(
                0,
                131,
                "Recovered the heart of$R'Burdened Demon - Nekomata (Momo)'!$R;",
                " ",
            )?;
            ctx.say_npc_t(0, 131, "Big sister!$R;", "Nekomata (Anzu)")?;
            ctx.say_npc_t(
                0,
                131,
                "Anzu!?$R;$RHuh? ...What was I doing...?$R;$RWhy am I in a trash bin...$R;",
                "Nekomata (Momo)",
            )?;
            ctx.say_npc_t(0, 131, "(...Thank goodness.)$R;", " ")?;
            return ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_06::GotMomokoShard, true));
        }
        if quest1 {
            ctx.pc_mut(|pc| pc.a_mask.set_flag(Neko_01::MomokoQuestStarted, true))?;
            ctx.say_npc_t(0, 65535, "Meow!$R;", " ")?;
            ctx.say_npc_t(0, 65535, "...?!$R;", " ")?;
            return ctx.say_npc_t(0, 65535, "Where is that crying coming from...?$R;", " ");
        }
        if quest2 && ctx.random(1, 100)? < 10 && ctx.check_inventory(WHISKERS, 1)? {
            ctx.say_npc_t(0, 65535, "...?$R;", " ")?;
            ctx.say_npc_t(0, 65535, "What was that flash...?$R;", " ")?;
            ctx.play_sound(2040, false, 100, 50)?;
            // gift: the whiskers come once; GotUnknownWhiskers is set with the give and blocks this branch
            ctx.give_item(WHISKERS, 1, 0, 0)?;
            ctx.pc_mut(|pc| pc.a_mask.set_flag(Neko_01::GotUnknownWhiskers, true))?;
            ctx.say_npc_t(0, 65535, "Obtained 'Whiskers of Unknown Object'!$R;", " ")?;
        }
        ctx.pc_mut(|pc| pc.c_int["Disposition"] += 1)?;
        discard(ctx).await
    })
}

async fn first_use(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(World_01::UsedTrashCan, true))?;
    ctx.say_npc_t(0, 65535, "This is the 'trash bin'.$R;To keep this world clean,$R;please throw trash into the bin.$R;$RGod is watching over you anytime, anywhere.$R;", " ")?;
    match ctx
        .select(
            "Would you like to see the instructions?",
            "",
            &["View", "Skip"],
        )
        .await?
    {
        1 => {
            ctx.say_npc_t(0, 65535, "You can throw anything into the trash bin.$R;$REven special items that normally cannot be discarded$R;can be thrown into the trash bin.$R;$PDiscarded items$R;can NEVER be recovered.$R;$RBe careful when discarding items!$R;$PIf you consider it trash,$R;even if it was originally expensive,$R;it's just trash.$R;$PTrash can be thrown away through the trade window.$R;$PDrag the items you want to discard to the trade window,$R;press 'Confirm' and 'Trade'.$R;", " ")?;
            discard(ctx).await
        }
        2 => discard(ctx).await,
        _ => Ok(()),
    }
}

// ---- Uptown: Unused NPCs (13000038-13000044) ----------------------------------------------------------------------

/// Unused (13000038), Uptown (map 10023000): no dialog.
pub const UNUSED_38: EventDef = event_def(
    13000038,
    "Script.M10023000.S13000038",
    EventKind::Npc,
    nothing,
);
/// Unused (13000039), Uptown (map 10023000): no dialog.
pub const UNUSED_39: EventDef = event_def(
    13000039,
    "Script.M10023000.S13000039",
    EventKind::Npc,
    nothing,
);
/// Unused (13000040), Uptown (map 10023000): no dialog.
pub const UNUSED_40: EventDef = event_def(
    13000040,
    "Script.M10023000.S13000040",
    EventKind::Npc,
    nothing,
);
/// Unused (13000041), Uptown (map 10023000): no dialog.
pub const UNUSED_41: EventDef = event_def(
    13000041,
    "Script.M10023000.S13000041",
    EventKind::Npc,
    nothing,
);
/// Unused (13000042), Uptown (map 10023000): no dialog.
pub const UNUSED_42: EventDef = event_def(
    13000042,
    "Script.M10023000.S13000042",
    EventKind::Npc,
    nothing,
);
/// Unused (13000043), Uptown (map 10023000): no dialog.
pub const UNUSED_43: EventDef = event_def(
    13000043,
    "Script.M10023000.S13000043",
    EventKind::Npc,
    nothing,
);
/// Unused (13000044), Uptown (map 10023000): no dialog.
pub const UNUSED_44: EventDef = event_def(
    13000044,
    "Script.M10023000.S13000044",
    EventKind::Npc,
    nothing,
);

// ---- Uptown: Gate Guards ------------------------------------------------------------------------------------------

/// Uptown East Gate Guard (11000374), Uptown (map 10023000): no dialog.
pub const EAST_GATE_GUARD_SILENT: EventDef = event_def(
    11000374,
    "Script.M10023000.S11000374",
    EventKind::Npc,
    nothing,
);
/// Uptown East Gate Guard (11000045), Uptown (map 10023000): warps to any Uptown gate bridge for 100 gold.
pub const EAST_GATE_GUARD: EventDef = event_def(
    11000045,
    "Script.M10023000.S11000045",
    EventKind::Npc,
    east_guard,
);
/// Uptown North Gate Guard (11000377), Uptown (map 10023000): no dialog.
pub const NORTH_GATE_GUARD_SILENT: EventDef = event_def(
    11000377,
    "Script.M10023000.S11000377",
    EventKind::Npc,
    nothing,
);
/// Uptown North Gate Guard (11000067), Uptown (map 10023000): warps to any Uptown gate bridge for 100 gold.
pub const NORTH_GATE_GUARD: EventDef = event_def(
    11000067,
    "Script.M10023000.S11000067",
    EventKind::Npc,
    north_guard,
);
/// Uptown South Gate Guard (11000376), Uptown (map 10023000): no dialog.
pub const SOUTH_GATE_GUARD_SILENT: EventDef = event_def(
    11000376,
    "Script.M10023000.S11000376",
    EventKind::Npc,
    nothing,
);
/// Uptown South Gate Guard (11000047), Uptown (map 10023000): warps to any Uptown gate bridge for 100 gold.
pub const SOUTH_GATE_GUARD: EventDef = event_def(
    11000047,
    "Script.M10023000.S11000047",
    EventKind::Npc,
    south_guard,
);
/// Uptown West Gate Guard (11000375), Uptown (map 10023000): no dialog.
pub const WEST_GATE_GUARD_SILENT: EventDef = event_def(
    11000375,
    "Script.M10023000.S11000375",
    EventKind::Npc,
    nothing,
);
/// Uptown West Gate Guard (11000046), Uptown (map 10023000): warps to any Uptown gate bridge for 100 gold.
pub const WEST_GATE_GUARD: EventDef = event_def(
    11000046,
    "Script.M10023000.S11000046",
    EventKind::Npc,
    west_guard,
);

fn east_guard(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(gate_guard(ctx, 11000045, "Uptown East Gate Guard"))
}

fn north_guard(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(gate_guard(ctx, 11000067, "Uptown North Gate Guard"))
}

fn south_guard(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(gate_guard(ctx, 11000047, "Uptown South Gate Guard"))
}

fn west_guard(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(gate_guard(ctx, 11000046, "Uptown West Gate Guard"))
}

/// The gate menu shared by the four guards: 100 gold for a warp to one of the four gate bridges.
async fn gate_guard(ctx: &mut ScriptCtx, npc: u32, title: &str) -> ScriptResult {
    ctx.say_npc_t(
        npc,
        131,
        "Welcome, traveler.$R;$RFor 100 Gold I can take you to$R;any of the four Uptown gates.$R;",
        title,
    )?;
    let options = [
        "East Gate Bridge",
        "West Gate Bridge",
        "South Gate Bridge",
        "North Gate Bridge",
        "Cancel",
    ];
    let (map, x, y) = match ctx
        .select("Where would you like to go?", "", &options)
        .await?
    {
        1 => (10023100, 223, 128),
        2 => (10023200, 31, 126),
        3 => (10023300, 127, 224),
        4 => (10023400, 127, 31),
        5 => return ctx.say_npc_t(npc, 131, "Stay safe out there.$R;", title),
        _ => return Ok(()),
    };
    let paid = ctx.pc_mut(|pc| {
        if pc.gold() < 100 {
            return false;
        }
        pc.set_gold(pc.gold() - 100);
        true
    })?;
    if !paid {
        return ctx.say_npc_t(
            npc,
            131,
            "You need 100 Gold to use$R;the gate service.$R;",
            title,
        );
    }
    ctx.warp(map, x, y)
}

pub static EVENTS: &[EventDef] = &[
    TENKAI,
    TIDO_1,
    TIDO_2,
    TIDO_SUPPORTER_1,
    TIDO_SUPPORTER_2,
    TITLE_KING,
    TONKA_EXPRESS_STAFF,
    TRASH_CAN_01,
    TRASH_CAN_02,
    TRASH_CAN_03,
    TRASH_CAN_04,
    TRASH_CAN_05,
    TRASH_CAN_06,
    TRASH_CAN_07,
    TRASH_CAN_08,
    TRASH_CAN_09,
    TRASH_CAN_10,
    TRASH_CAN_11,
    TRASH_CAN_12,
    TRASH_CAN_13,
    TRASH_CAN_14,
    TRASH_CAN_15,
    TRASH_CAN_16,
    TRASH_CAN_17,
    UNUSED_38,
    UNUSED_39,
    UNUSED_40,
    UNUSED_41,
    UNUSED_42,
    UNUSED_43,
    UNUSED_44,
    EAST_GATE_GUARD_SILENT,
    EAST_GATE_GUARD,
    NORTH_GATE_GUARD_SILENT,
    NORTH_GATE_GUARD,
    SOUTH_GATE_GUARD_SILENT,
    SOUTH_GATE_GUARD,
    WEST_GATE_GUARD_SILENT,
    WEST_GATE_GUARD,
];
