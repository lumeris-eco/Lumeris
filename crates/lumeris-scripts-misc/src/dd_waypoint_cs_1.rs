//! Custom server content: the Daily Dungeon Masters, the Faraway Green Giant heart exchange, the custom item-use
//! events (EXP stocks, boosts, resets, act cube boxes, the private dungeon maker) and the reward vouchers.

use futures::future::BoxFuture;
use lumeris_db::global::{PcRace, pos_x16to8, pos_y16to8};
use lumeris_db::item::types::EquipSlot;
use lumeris_map_core::content::dungeon;
use lumeris_map_core::partner::now;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult, USED_ITEM};
use lumeris_map_core::timed::boost::{CAST_SPEED, NO_INJURY, TRUST, stat_window};
use lumeris_scripts::{base_event, bases};

// ---- Daily Dungeon Masters ----------------------------------------------------------------------------------------

/// Dungeon Master (11004710), daily dungeon end room: grants the daily reward after the boss and leads out.
pub const DAILY_DUNGEON_MASTER_10: EventDef = bases::daily_dungeon_master(11004710, "Script.DailyDungeonMaster10");
/// Dungeon Master (11004711), daily dungeon end room: grants the daily reward after the boss and leads out.
pub const DAILY_DUNGEON_MASTER_11: EventDef = bases::daily_dungeon_master(11004711, "Script.DailyDungeonMaster11");
/// Dungeon Master (11004712), daily dungeon end room: grants the daily reward after the boss and leads out.
pub const DAILY_DUNGEON_MASTER_12: EventDef = bases::daily_dungeon_master(11004712, "Script.DailyDungeonMaster12");

// ---- Faraway Green Giant: heart exchange --------------------------------------------------------------------------

const GREEN_GIANT_ID: u32 = 20010020;
const GIANT: &str = "Faraway Green Giant";
const HEART: u32 = 22000103;

/// Menu label, heart item, hearts per trade, voucher box item, boxes per trade.
const KUJI_TRADES: [(&str, u32, u16, u32, u16); 4] = [
    ("?", 123, 1, 321, 1),
    ("123", 100, 1, 1005, 1),
    ("234", 100, 1, 1005, 1),
    ("345", 100, 1, 1005, 1),
];

/// Faraway Green Giant (20010020), map 80060050: trades hearts for voucher boxes.
pub const GREEN_GIANT: EventDef = event_def(
    GREEN_GIANT_ID,
    "Script.M80060050.S20010020",
    EventKind::Npc,
    green_giant,
);

fn green_giant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.play_sound(2030, false, 100, 50)?;
        ctx.say_npc_t(
            GREEN_GIANT_ID,
            131,
            "Welcome to the ECO world.$ROnce you have collected enough hearts, I can be your friend!$R;",
            GIANT,
        )?;
        ctx.say_npc_t(
            GREEN_GIANT_ID,
            111,
            "Although you are $Rnot quite the same as I expected!$R;",
            GIANT,
        )?;
        if ctx.count_item(HEART)? < 5 {
            return ctx.say_npc_t(GREEN_GIANT_ID, 111, "$RIf you are interested, come find me.$R;", GIANT);
        }
        ctx.say_npc_t(
            GREEN_GIANT_ID,
            111,
            "Are you interested? Let me introduce!$RToo bad, I cannot return to my hometown right now,I have brought \
             back many things from there$R;But many of them are unusable for now, regrettable~$R;",
            "Green Giant",
        )?;
        let mut opts: Vec<&str> = KUJI_TRADES.iter().map(|t| t.0).collect();
        opts.push("Not interested");
        let option = ctx.select("What do you want?", "", &opts).await?;
        // the options are 1-based; the last one and anything outside the table end the talk
        let Some(&(_, heart, heart_num, kuji_box, box_num)) =
            usize::from(option).checked_sub(1).and_then(|i| KUJI_TRADES.get(i))
        else {
            return Ok(());
        };
        let text = ctx.input_box("How many?", 2).await?;
        let Ok(num) = text.trim().parse::<i32>() else {
            return ctx.say_npc_t(GREEN_GIANT_ID, 111, "Hey! That's not a valid number!;", GIANT);
        };
        // security: the product is computed in i64, so a huge count cannot wrap into a small one
        if i64::from(ctx.count_item(heart)?) < i64::from(heart_num) * i64::from(num) {
            return ctx.say_npc_t(GREEN_GIANT_ID, 111, "Hey! You don't have that many hearts!?!;", GIANT);
        }
        ctx.play_sound(2040, false, 100, 50)?;
        // security: hearts and box change hands in one step after the input wait, so a count of 0 or less, or hearts
        // dropped during the wait, give no free box
        if !ctx.exchange(&[(heart, heart_num)], &[(kuji_box, box_num)])? {
            return Ok(());
        }
        ctx.say_npc_t(GREEN_GIANT_ID, 111, "$RBye~~~~~~~~~$R;", GIANT)
    })
}

// ---- Custom item-use events ---------------------------------------------------------------------------------------

const ACE_ITEMS: &str = "Script.ACEITEMS";

const STAT_BUSY: &str = "A stat-boosting effect is already active.$RYou can't use another until it ends.";
const CAST_BUSY: &str = "A cast-speed effect is already active.$RYou can't use another until it ends.";
const TRUST_BUSY: &str = "A [PARTNER TRUST UP] effect is already active.$RYou can't use another until it ends.";
const NO_INJURY_BUSY: &str = "A [PARTNER NO-INJURY] effect is already active.$RYou can't use another until it ends.";
const EXP_HINT: &str = "About experience...$RGo outside and beat any monster and it will take effect.";

const EXP_STOCK_ITEM: u32 = 16014700;
const JOB_STOCK_ITEM: u32 = 16014900;
const STAT_RESET_ITEM: u32 = 16000400;
const SKILL_RESET_ITEM: u32 = 16000500;
const ENHANCE_RESET_ITEM: u32 = 16002700;
const HP_BOOST_ITEM: u32 = 16000600;
const MP_BOOST_ITEM: u32 = 16000700;
const SP_BOOST_ITEM: u32 = 16000800;

/// The use effect and sound shared by the boost items.
fn boost_fx(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.show_effect(4131)?;
    ctx.play_sound(2162, false, 100, 50)
}

/// Adds 5000 base (`job` false) or job EXP; `msg` is the closing line, if any.
async fn exp_stock(ctx: &mut ScriptCtx, item: u32, job: bool, msg: &'static str) -> ScriptResult {
    // security: the stock is taken before the EXP is added, and the take fails without one
    ctx.take_item(item, 1)?;
    ctx.pc_mut(|pc| {
        if job {
            pc.jexp = pc.jexp.saturating_add(5000);
        } else {
            pc.cexp = pc.cexp.saturating_add(5000);
            lumeris_map_core::combat::exp::add_page_exp(pc, 5000);
        }
    })?;
    boost_fx(ctx)?;
    if msg.is_empty() { Ok(()) } else { ctx.say_t(0, msg, "") }
}

/// One boost per stat window at a time; `calls` starts the window once per stat the item raises, each with its panel.
async fn stat_boost(ctx: &mut ScriptCtx, item: u32, calls: u8, minutes: u32, msg: &'static str) -> ScriptResult {
    if ctx.pc_mut(|pc| stat_window(item).is_active(pc, now()))? {
        return ctx.say_t(0, STAT_BUSY, "");
    }
    ctx.take_item(item, 1)?;
    for _ in 0..calls {
        ctx.give_stat_boost(item, minutes)?;
    }
    boost_fx(ctx)?;
    ctx.say_t(0, msg, "")
}

/// The used item (`USED_ITEM`) when it is one of `items` (variants sharing the event), else the first.
fn used_of(ctx: &mut ScriptCtx, items: &[u32]) -> Result<u32, lumeris_map_core::script::ScriptError> {
    let used = ctx.pc_mut(|pc| pc.base.t_int[USED_ITEM] as u32)?;
    Ok(if items.contains(&used) { used } else { items[0] })
}

async fn cast_speed(ctx: &mut ScriptCtx, items: &[u32], rate: u32, msg: &'static str) -> ScriptResult {
    if ctx.pc_mut(|pc| CAST_SPEED.is_active(pc, now()))? {
        return ctx.say_t(0, CAST_BUSY, "");
    }
    let item = used_of(ctx, items)?;
    ctx.take_item(item, 1)?;
    ctx.give_cast_speed_boost(item, rate, 60)?;
    boost_fx(ctx)?;
    ctx.say_t(0, msg, "")
}

/// `resource` 0 is HP, 1 MP, 2 SP.
async fn field_regen(ctx: &mut ScriptCtx, items: &[u32], resource: i32, msg: &'static str) -> ScriptResult {
    let item = used_of(ctx, items)?;
    ctx.take_item(item, 1)?;
    ctx.give_field_regen(item, resource, 30)?;
    boost_fx(ctx)?;
    ctx.say_t(0, msg, "")
}

async fn trust_boost(ctx: &mut ScriptCtx, item: u32, minutes: u32) -> ScriptResult {
    if ctx.pc_mut(|pc| TRUST.is_active(pc, now()))? {
        return ctx.say_t(0, TRUST_BUSY, "");
    }
    ctx.take_item(item, 1)?;
    ctx.give_trust_boost(item, 250, minutes)?;
    boost_fx(ctx)?;
    ctx.say_t(0, &format!("Partner trust gain x2.5 for {minutes} minutes!"), "")
}

/// Gives the picked cube for the box; options past `cubes` (Cancel) end the use.
async fn cube_box(
    ctx: &mut ScriptCtx,
    box_item: u32,
    prompt: &'static str,
    title: &'static str,
    names: &'static [&'static str],
    cubes: &'static [u32],
) -> ScriptResult {
    let r = ctx.select(prompt, title, names).await?;
    let Some(&cube) = usize::from(r).checked_sub(1).and_then(|i| cubes.get(i)) else {
        return Ok(());
    };
    // security: box and cube change hands in one step after the menu, so a box dropped while the menu is open gives
    // nothing
    if !ctx.exchange(&[(box_item, 1)], &[(cube, 1)])? {
        return Ok(());
    }
    ctx.play_sound(2040, false, 100, 50)
}

/// EXP Stock (90000386), item 16014700: base EXP +5000.
pub const EXP_STOCK: EventDef = base_event!(90000386, ACE_ITEMS, Item, exp_stock(EXP_STOCK_ITEM, false, ""));
/// Job EXP Stock (90000388), item 16014900: job EXP +5000.
pub const JOB_EXP_STOCK: EventDef = base_event!(90000388, ACE_ITEMS, Item, exp_stock(JOB_STOCK_ITEM, true, ""));

/// Heart (82201017), item 22000103: gives 10 Key of Time E.
pub const TIME_KEY_HEART: EventDef = event_def(82201017, ACE_ITEMS, EventKind::Item, time_key_heart);

fn time_key_heart(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // security: the heart is taken before the keys are given, and the take fails without one
        ctx.take_item(HEART, 1)?;
        ctx.give_item(16000300, 10, 0, 0)?;
        ctx.play_sound(2040, false, 100, 50)?;
        ctx.say_t(0, "Obtained 10 \"Key of Time E\"!", "")
    })
}

/// Beginner's Guide (90000065), item 10020105: a welcome letter that gives 10 EXP and 10 job EXP stocks.
pub const BEGINNERS_GUIDE: EventDef = event_def(90000065, ACE_ITEMS, EventKind::Item, beginners_guide);

fn beginners_guide(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        const GUIDE: &str = "Beginner's Guide";
        ctx.say_t(0, "Anyway, thank you for reading this guide", GUIDE)?;
        ctx.say_t(
            0,
            "ECOAce has begun its first journey$RAs a developer, I am excited and worried$R",
            GUIDE,
        )?;
        ctx.say_t(
            0,
            "This situation has been going on for a long time$RAt some point F-zi thought this was a bit out of line",
            GUIDE,
        )?;
        ctx.say_t(0, "But with everyone here, I believe I'll be fine$R", GUIDE)?;
        ctx.say_t(0, "Bring tape, moe big milk one", GUIDE)?;
        ctx.say_t(
            0,
            "Thank you for your support.$RThe national server is gone,$RECOAce will walk with you$Rand stay with you \
             forever.",
            GUIDE,
        )?;
        ctx.say_t(
            0,
            "As proof you've read this guide,$RI'll send you a small gift$RPlease accept it!",
            GUIDE,
        )?;
        ctx.play_sound(4012, false, 100, 50)?;
        ctx.wait(2000)?;
        ctx.say_t(0, EXP_HINT, GUIDE)?;
        ctx.take_item(10020105, 1)?;
        ctx.give_item(EXP_STOCK_ITEM, 10, 0, 0)?;
        ctx.give_item(JOB_STOCK_ITEM, 10, 0, 0)
    })
}

/// Newbie Gift Pack (82201011), item 22000104: gives one EXP and one job EXP stock.
pub const NEWBIE_GIFT_PACK: EventDef = event_def(82201011, ACE_ITEMS, EventKind::Item, newbie_gift_pack);

fn newbie_gift_pack(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        const PACK: &str = "Newbie Gift Pack";
        ctx.play_sound(2040, false, 100, 50)?;
        ctx.say_t(0, "Opened the newbie gift pack, items appeared.", PACK)?;
        // security: the pack is taken before the stocks are given, and the take fails without one
        ctx.take_item(22000104, 1)?;
        ctx.give_item(EXP_STOCK_ITEM, 1, 0, 0)?;
        ctx.give_item(JOB_STOCK_ITEM, 1, 0, 0)?;
        ctx.wait(2000)?;
        ctx.play_sound(4012, false, 100, 50)?;
        ctx.say_t(0, EXP_HINT, PACK)
    })
}

/// Fame test item (90000264), item 16005602: shows the fame and adds 10.
pub const FAME_TEST: EventDef = event_def(90000264, ACE_ITEMS, EventKind::Item, fame_test);

fn fame_test(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        const TEST: &str = "Test 3";
        let fame = ctx.pc_mut(|pc| pc.fame())?;
        ctx.say_t(
            0,
            &format!(
                "Hmm. Now you can use this$Rto view and increase fame$R.......$R$RDo you need to view and increase \
                 fame?{fame}"
            ),
            TEST,
        )?;
        match ctx.select("View fame?", "", &["Yes!", "No"]).await? {
            1 => {
                // security: the item is taken after the menu and before the fame is added, and the take fails without
                // one, so dropping it while the menu is open adds nothing
                ctx.take_item(16005602, 1)?;
                // security: fame stops at the u32 maximum instead of wrapping to 0
                let fame = ctx.pc_mut(|pc| {
                    pc.set_fame(pc.fame().saturating_add(10));
                    pc.fame()
                })?;
                ctx.say_t(
                    0,
                    &format!("Fame increased by 10 points...$RCurrent fame value is:{fame}"),
                    TEST,
                )?;
                boost_fx(ctx)?;
                ctx.say_t(0, "Hehe... it can be done this way too...", "Crowd")?;
            }
            2 => return ctx.say_t(0, "...Then forget it", TEST),
            _ => {}
        }
        ctx.play_sound(2040, false, 100, 50)
    })
}

/// Partner Trust Up (90000543), items 16019500 (60 minutes) and 16019603 (10 minutes): partner trust gain x2.5.
pub const TRUST_UP: EventDef = event_def(90000543, ACE_ITEMS, EventKind::Item, trust_up);

fn trust_up(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // the daily dungeon variant goes first when the player holds both
        let (item, minutes) = if ctx.count_item(16019603)? > 0 {
            (16019603, 10)
        } else {
            (16019500, 60)
        };
        trust_boost(ctx, item, minutes).await
    })
}

/// Partner Trust Up 4H (90000544), item 16019600: partner trust gain x2.5 for 240 minutes.
pub const TRUST_UP_4H: EventDef = base_event!(90000544, ACE_ITEMS, Item, trust_boost(16019600, 240));

/// Status Reset Drink (90000215), item 16000400: returns every stat point.
pub const STATUS_RESET: EventDef = event_def(90000215, ACE_ITEMS, EventKind::Item, status_reset);

fn status_reset(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        const TITLE: &str = "Status Reset";
        if ctx.pc_mut(|pc| pc.race == PcRace::Dem)? {
            return ctx.say_t(0, "DEM characters cannot use this item.", "");
        }
        ctx.say_t(0, "Reset all status points?", TITLE)?;
        if ctx.select("Reset status?", "", &["Reset", "Cancel"]).await? != 1 {
            return Ok(());
        }
        // security: the drink is taken after the menu and before the reset, and the take fails without one
        ctx.take_item(STAT_RESET_ITEM, 1)?;
        ctx.reset_status_point()?;
        ctx.play_sound(3087, false, 100, 50)?;
        ctx.show_effect(4131)?;
        ctx.wait(2000)?;
        ctx.say_t(0, "Status points have been reset!", TITLE)
    })
}

/// Skill Reset Drink (90000216), item 16000500: refunds the basic and expert skill trees.
pub const SKILL_RESET: EventDef = event_def(90000216, ACE_ITEMS, EventKind::Item, skill_reset);

fn skill_reset(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        const TITLE: &str = "Skill Reset";
        let (dem, none) = ctx.pc_mut(|pc| (pc.race == PcRace::Dem, pc.skills.is_empty() && pc.skills2.is_empty()))?;
        if dem {
            return ctx.say_t(0, "DEM characters cannot use this item.", "");
        }
        if none {
            return ctx.say_t(0, "You don't have any skills to reset.", "");
        }
        ctx.say_t(0, "Reset all skills?", TITLE)?;
        if ctx.select("Reset skills?", "", &["Reset", "Cancel"]).await? != 1 {
            return Ok(());
        }
        // security: the drink is taken after the menu and before the reset, and the take fails without one
        ctx.take_item(SKILL_RESET_ITEM, 1)?;
        ctx.reset_skill(1)?;
        ctx.reset_skill(2)?;
        ctx.play_sound(3087, false, 100, 50)?;
        ctx.show_effect(4131)?;
        ctx.wait(2000)?;
        ctx.say_t(0, "Skills have been reset!", TITLE)
    })
}

/// Strength Training Scroll (90000243), item 16001804: STR +7 and VIT +7 for 30 minutes.
pub const STR_SCROLL: EventDef = base_event!(
    90000243,
    ACE_ITEMS,
    Item,
    stat_boost(16001804, 2, 30, "STR +7 and VIT +7 for 30 minutes!")
);
/// Magic Training Scroll (90000249), item 16001904: MAG +7 and INT +8 for 30 minutes.
pub const MAG_SCROLL: EventDef = base_event!(
    90000249,
    ACE_ITEMS,
    Item,
    stat_boost(16001904, 2, 30, "MAG +7 and INT +8 for 30 minutes!")
);
/// Speed Training Scroll (90000255), item 16002004: DEX +7 and AGI +7 for 30 minutes.
pub const DEX_SCROLL: EventDef = base_event!(
    90000255,
    ACE_ITEMS,
    Item,
    stat_boost(16002004, 2, 30, "DEX +7 and AGI +7 for 30 minutes!")
);

/// Quest Point Stock 3 (90000383), item 16014400: three quest points, up to the configured maximum.
pub const QUEST_POINT_STOCK: EventDef = event_def(90000383, ACE_ITEMS, EventKind::Item, quest_point_stock);

fn quest_point_stock(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // security: the stock is taken before the points are added, and the take fails without one
        ctx.take_item(16014400, 1)?;
        let max = lumeris_map_core::config::cfg().quest_points_max;
        ctx.pc_mut(|pc| {
            let rem = pc.quest_remaining().wrapping_add(3);
            pc.set_quest_remaining(if i32::from(rem) > max { max as u16 } else { rem });
        })?;
        ctx.with(|w, h| {
            if let Some(sid) = h.sid {
                lumeris_map_core::quest::quest::send_quest_points(w, sid);
            }
        })?;
        boost_fx(ctx)?;
        ctx.say_t(0, "Gained 3 quest attempts!", "")
    })
}

/// EXP Stock 5000 (90000385), item 16014600: base EXP +5000.
pub const EXP_STOCK_5000: EventDef = base_event!(
    90000385,
    ACE_ITEMS,
    Item,
    exp_stock(16014600, false, "Gained 5000 EXP!")
);
/// Job EXP Stock 5000 (90000387), item 16014800: job EXP +5000.
pub const JOB_EXP_STOCK_5000: EventDef = base_event!(
    90000387,
    ACE_ITEMS,
    Item,
    exp_stock(16014800, true, "Gained 5000 Job EXP!")
);

/// Quick Cast Potion (90000228), items 16001200 and ◎16001206: cast speed +30% for 60 minutes.
pub const QUICK_CAST: EventDef = base_event!(
    90000228,
    ACE_ITEMS,
    Item,
    cast_speed(&[16001200, 16001206], 30, "Casting speed increased by 30% for 60 minutes!")
);
/// ~Quick Cast Potion (90000766), item 16001205: the same as the Quick Cast Potion.
pub const QUICK_CAST_PLUS: EventDef = base_event!(
    90000766,
    ACE_ITEMS,
    Item,
    cast_speed(&[16001205], 30, "Casting speed increased by 30% for 60 minutes!")
);
/// Super Quick Cast Potion (90000380), items 16001203 and ◎16001208: cast speed +50% for 60 minutes.
pub const SUPER_QUICK_CAST: EventDef = base_event!(
    90000380,
    ACE_ITEMS,
    Item,
    cast_speed(&[16001203, 16001208], 50, "Casting speed increased by 50% for 60 minutes!")
);

/// Overflowing Stamina (90000259), items 16002200 and ◎16002203: HP regenerates in the field for 30 minutes.
pub const HP_REGEN: EventDef = base_event!(
    90000259,
    ACE_ITEMS,
    Item,
    field_regen(&[16002200, 16002203], 0, "HP now recovers naturally for 30 minutes!")
);
/// ~Overflowing Stamina (90000767), item 16002202: the same as Overflowing Stamina.
pub const HP_REGEN_PLUS: EventDef = base_event!(
    90000767,
    ACE_ITEMS,
    Item,
    field_regen(&[16002202], 0, "HP now recovers naturally for 30 minutes!")
);
/// Overflowing Magic (90000261), items 16002300 and ◎16002303: MP regenerates in the field for 30 minutes.
pub const MP_REGEN: EventDef = base_event!(
    90000261,
    ACE_ITEMS,
    Item,
    field_regen(&[16002300, 16002303], 1, "MP now recovers naturally for 30 minutes!")
);
/// ~Overflowing Magic (90000768), item 16002302: the same as Overflowing Magic.
pub const MP_REGEN_PLUS: EventDef = base_event!(
    90000768,
    ACE_ITEMS,
    Item,
    field_regen(&[16002302], 1, "MP now recovers naturally for 30 minutes!")
);
/// Overflowing Spirit (90000263), item 16002400: SP regenerates in the field for 30 minutes.
pub const SP_REGEN: EventDef = base_event!(
    90000263,
    ACE_ITEMS,
    Item,
    field_regen(&[16002400, 16002403], 2, "SP now recovers naturally for 30 minutes!")
);

/// Equipment Enhancement Reset (90000268), item 16002700: clears the enhance and refine values of one equipped item.
pub const ENHANCE_RESET: EventDef = event_def(90000268, ACE_ITEMS, EventKind::Item, enhance_reset);

const RESET_SLOTS: [EquipSlot; 5] = [
    EquipSlot::RightHand,
    EquipSlot::LeftHand,
    EquipSlot::Head,
    EquipSlot::UpperBody,
    EquipSlot::LowerBody,
];

fn enhance_reset(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        const TITLE: &str = "Enhancement Reset";
        let r = ctx
            .select(
                "Reset enhancement of which equipment?",
                TITLE,
                &["Right Hand", "Left Hand", "Head", "Upper Body", "Lower Body", "Cancel"],
            )
            .await?;
        let Some(&slot) = usize::from(r).checked_sub(1).and_then(|i| RESET_SLOTS.get(i)) else {
            return Ok(());
        };
        let Some((handle, name)) = ctx.pc_mut(|pc| pc.inventory.equipment(slot).map(|i| (i.slot, i.name.clone())))?
        else {
            return ctx.say_t(0, "Nothing is equipped in that slot.", TITLE);
        };
        let ask = format!("Reset all enhancement and latent enhancement on$R{name}?$R(This cannot be undone)");
        if ctx.select(&ask, TITLE, &["Reset", "Cancel"]).await? != 1 {
            return Ok(());
        }
        // security: the same item must still be worn in that slot after the menu, so a swap during the wait resets
        // nothing
        if !ctx.pc_mut(|pc| pc.inventory.equipment(slot).is_some_and(|i| i.slot == handle))? {
            return Ok(());
        }
        // security: the item is taken before the reset, and the take fails without one
        ctx.take_item(ENHANCE_RESET_ITEM, 1)?;
        ctx.with(|w, h| {
            if let Ok(p) = w.pc_mut(h.pc)
                && let Some(it) = p.inventory.equipment_mut(slot)
            {
                it.life_enhance = 0;
                it.power_enhance = 0;
                it.crit_enhance = 0;
                it.mag_enhance = 0;
                it.refine = 0;
                // the hit and magic hit refine values share the DEF and MDEF entries, so every entry clears
                it.refine_stats = [0; 10];
                // the refine bonus is not recomputed at refine 0, so it clears here
                it.refine_bonus = Default::default();
            }
            lumeris_map_core::item::send_item_info(w, h.pc, handle, true);
            lumeris_map_core::status_calc::calc_status(w, h.pc);
            if let Some(sid) = h.sid {
                lumeris_map_core::pc::info::send_player_info(w, sid);
            }
        })?;
        ctx.play_sound(3087, false, 100, 50)?;
        ctx.show_effect(4131)?;
        ctx.say_t(0, &format!("{name} enhancement has been reset."), TITLE)
    })
}

/// Stamina Boost (90000217), item 16000600: max HP +150 for 60 minutes.
pub const MAX_HP_BOOST: EventDef = base_event!(
    90000217,
    ACE_ITEMS,
    Item,
    stat_boost(HP_BOOST_ITEM, 1, 60, "Max HP increased by 150 for 60 minutes!")
);
/// Magic Power Boost (90000218), item 16000700: max MP +100 for 60 minutes.
pub const MAX_MP_BOOST: EventDef = base_event!(
    90000218,
    ACE_ITEMS,
    Item,
    stat_boost(MP_BOOST_ITEM, 1, 60, "Max MP increased by 100 for 60 minutes!")
);
/// Energy Boost (90000219), item 16000800: max SP +100 for 60 minutes.
pub const MAX_SP_BOOST: EventDef = base_event!(
    90000219,
    ACE_ITEMS,
    Item,
    stat_boost(SP_BOOST_ITEM, 1, 60, "Max SP increased by 100 for 60 minutes!")
);

/// Stat Boost Selection Pack (90000271), item 16003000: three of the picked max HP, MP or SP boost.
pub const BOOST_PACK: EventDef = event_def(90000271, ACE_ITEMS, EventKind::Item, boost_pack);

fn boost_pack(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        const TITLE: &str = "Stat Boost Selection Pack";
        let give = match ctx
            .select(
                "Choose which boost to receive (you get 3):",
                TITLE,
                &[
                    "Stamina Boost (Max HP)",
                    "Magic Power Boost (Max MP)",
                    "Energy Boost (Max SP)",
                    "Cancel",
                ],
            )
            .await?
        {
            1 => HP_BOOST_ITEM,
            2 => MP_BOOST_ITEM,
            3 => SP_BOOST_ITEM,
            _ => return Ok(()),
        };
        // security: pack and boosts change hands in one step after the menu, so a pack dropped while the menu is
        // open gives nothing
        if !ctx.exchange(&[(16003000, 1)], &[(give, 3)])? {
            return Ok(());
        }
        ctx.play_sound(2040, false, 100, 50)?;
        ctx.say_t(0, "Received 3 boost items!", TITLE)
    })
}

const ACT_CUBE_PROMPT: &str = "Choose an act cube to receive:";
const BOX1_NAMES: [&str; 6] = [
    "Area Heal",
    "Luminary Nova",
    "Rouse Body",
    "Ares",
    "Revive",
    "Icicle Tempest",
];
const BOX1_CUBES: [u32; 6] = [68300013, 68300022, 68300014, 68300074, 68300006, 68300055];
const BOX2_NAMES: [&str; 6] = [
    "Mortal Fear",
    "Zen",
    "Delay Cancel",
    "Resurrection",
    "Squeeze Power",
    "Dead March",
];
const BOX2_CUBES: [u32; 6] = [68300050, 68300031, 68300008, 68301016, 68301018, 68300028];
const PASSIVE_NAMES: [&str; 4] = [
    "HP Natural Recovery (400)",
    "MP Natural Recovery (40)",
    "SP Natural Recovery (40)",
    "Cancel",
];
const PASSIVE_CUBES: [u32; 3] = [68400023, 68400043, 68400063];

/// EX Act Cube BOX 1 (90000548), item 16019900: one of six act cubes.
pub const ACT_CUBE_BOX_1: EventDef = base_event!(
    90000548,
    ACE_ITEMS,
    Item,
    cube_box(16019900, ACT_CUBE_PROMPT, "EX Act Cube BOX 1", &BOX1_NAMES, &BOX1_CUBES)
);
/// EX Act Cube BOX 2 (90000549), item 16020000: one of six act cubes.
pub const ACT_CUBE_BOX_2: EventDef = base_event!(
    90000549,
    ACE_ITEMS,
    Item,
    cube_box(16020000, ACT_CUBE_PROMPT, "EX Act Cube BOX 2", &BOX2_NAMES, &BOX2_CUBES)
);
/// EX Passive Act Cube BOX 1 (90000710), item 16022100: one of three natural recovery cubes.
pub const PASSIVE_CUBE_BOX_1: EventDef = base_event!(
    90000710,
    ACE_ITEMS,
    Item,
    cube_box(
        16022100,
        "Choose a passive cube to receive:",
        "EX Passive Act Cube BOX 1",
        &PASSIVE_NAMES,
        &PASSIVE_CUBES
    )
);

/// Partner No-Injury (90000660): items 16021500, ◎16021502 (60 minutes) and 16021503 (10 minutes) share the event;
/// a knocked-out partner takes no injury while it runs.
pub const NO_INJURY_10M: EventDef = event_def(90000660, ACE_ITEMS, EventKind::Item, no_injury);
/// ∽Partner No-Injury (90000787), item 16021501: the same, 60 minutes.
pub const NO_INJURY_60M: EventDef = event_def(90000787, ACE_ITEMS, EventKind::Item, no_injury);

/// The No-Injury items and their minutes.
const NO_INJURY_ITEMS: [(u32, u32); 4] = [(16021500, 60), (16021501, 60), (16021502, 60), (16021503, 10)];

fn no_injury(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| NO_INJURY.is_active(pc, now()))? {
            return ctx.say_t(0, NO_INJURY_BUSY, "");
        }
        let used = ctx.pc_mut(|pc| pc.base.t_int[USED_ITEM] as u32)?;
        let Some(&(item, minutes)) = NO_INJURY_ITEMS.iter().find(|i| i.0 == used) else {
            return Ok(());
        };
        // security: the take fails without the item, so the effect is never free
        ctx.take_item(item, 1)?;
        ctx.give_no_injury_boost(item, minutes)?;
        boost_fx(ctx)?;
        ctx.say_t(0, &format!("Your partner will not be injured for {minutes} minutes!"), "")
    })
}

/// Private Dungeon Maker 10 minutes (90000825), item 20050655: creates a personal dungeon and warps the PC to it;
/// its exit returns to the cell of use.
pub const PRIVATE_DUNGEON: EventDef = event_def(90000825, ACE_ITEMS, EventKind::Item, private_dungeon);

fn private_dungeon(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.dungeon_id)? != 0 {
            return ctx.say_t(0, "You are already inside a dungeon.", "");
        }
        let here = ctx.with(|w, h| {
            let p = w.pc(h.pc).ok()?;
            let m = w.maps.get(&p.map_id)?;
            if m.inst.is_some() || dungeon::is_dungeon(w, p.map_id) {
                return None;
            }
            Some((p.map_id, pos_x16to8(p.x, m.info.width), pos_y16to8(p.y, m.info.height)))
        })?;
        let Some((map, x, y)) = here else {
            return ctx.say_t(0, "You cannot create a private dungeon here.", "");
        };
        ctx.take_item(20050655, 1)?;
        ctx.create_dungeon(1, map, x, y)?;
        ctx.warp_to_dungeon().await?;
        boost_fx(ctx)?;
        ctx.say_t(0, "You have created a private dungeon!", "")
    })
}

// ---- Reward vouchers ----------------------------------------------------------------------------------------------

/// Opens treasure group `group` for one voucher `ticket`.
async fn kuji(ctx: &mut ScriptCtx, group: &'static str, ticket: u32) -> ScriptResult {
    // security: the voucher is taken before the treasure is given, and the take fails without one
    ctx.take_item(ticket, 1)?;
    ctx.give_random_treasure(group)?;
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.say_t(0, "A random gift appeared!", "Reward Voucher")
}

const KUJI_A: &str = "Script.ACEKUJI";
const KUJI_B: &str = "Script.ACEKUJI2";
const KUJI_C: &str = "Script.ACEKUJI3";

/// Reward Voucher 1 (82202000), item 22001000: treasure group `KUJIBOX_1`.
pub const KUJI_1: EventDef = base_event!(82202000, KUJI_A, Item, kuji("KUJIBOX_1", 22001000));
/// Reward Voucher 2 (82202001), item 22001001: treasure group `KUJIBOX_2`.
pub const KUJI_2: EventDef = base_event!(82202001, KUJI_A, Item, kuji("KUJIBOX_2", 22001001));
/// Reward Voucher 3 (82202002), item 22001002: treasure group `KUJIBOX_3`.
pub const KUJI_3: EventDef = base_event!(82202002, KUJI_A, Item, kuji("KUJIBOX_3", 22001002));
/// Reward Voucher 4 (82202003), item 22001003: treasure group `KUJIBOX_4`.
pub const KUJI_4: EventDef = base_event!(82202003, KUJI_A, Item, kuji("KUJIBOX_4", 22001003));
/// Reward Voucher 5 (82202004), item 22001004: treasure group `KUJIBOX_5`.
pub const KUJI_5: EventDef = base_event!(82202004, KUJI_A, Item, kuji("KUJIBOX_5", 22001004));
/// Reward Voucher 6 (82202005), item 22001005: treasure group `KUJIBOX_6`.
pub const KUJI_6: EventDef = base_event!(82202005, KUJI_A, Item, kuji("KUJIBOX_6", 22001005));
/// Reward Voucher 7 (82202006), item 22001006: treasure group `KUJIBOX_7`.
pub const KUJI_7: EventDef = base_event!(82202006, KUJI_A, Item, kuji("KUJIBOX_7", 22001006));
/// Reward Voucher 8 (82202007), item 22001007: treasure group `KUJIBOX_8`.
pub const KUJI_8: EventDef = base_event!(82202007, KUJI_A, Item, kuji("KUJIBOX_8", 22001007));
/// Reward Voucher 9 (82202008), item 22001008: treasure group `KUJIBOX_9`.
pub const KUJI_9: EventDef = base_event!(82202008, KUJI_A, Item, kuji("KUJIBOX_9", 22001008));
/// Reward Voucher 10 (82202009), item 22001009: treasure group `KUJIBOX_10`.
pub const KUJI_10: EventDef = base_event!(82202009, KUJI_A, Item, kuji("KUJIBOX_10", 22001009));
/// Reward Voucher 11 (82202010), item 22001010: treasure group `KUJIBOX_11`.
pub const KUJI_11: EventDef = base_event!(82202010, KUJI_B, Item, kuji("KUJIBOX_11", 22001010));
/// Reward Voucher 12 (82202011), item 22001011: treasure group `KUJIBOX_12`.
pub const KUJI_12: EventDef = base_event!(82202011, KUJI_B, Item, kuji("KUJIBOX_12", 22001011));
/// Reward Voucher 13 (82202012), item 22001012: treasure group `KUJIBOX_13`.
pub const KUJI_13: EventDef = base_event!(82202012, KUJI_B, Item, kuji("KUJIBOX_13", 22001012));
/// Reward Voucher 14 (82202013), item 22001013: treasure group `KUJIBOX_14`.
pub const KUJI_14: EventDef = base_event!(82202013, KUJI_B, Item, kuji("KUJIBOX_14", 22001013));
/// Reward Voucher 15 (82202014), item 22001014: treasure group `KUJIBOX_15`.
pub const KUJI_15: EventDef = base_event!(82202014, KUJI_B, Item, kuji("KUJIBOX_15", 22001014));
/// Reward Voucher 16 (82202015), item 22001015: treasure group `KUJIBOX_16`.
pub const KUJI_16: EventDef = base_event!(82202015, KUJI_B, Item, kuji("KUJIBOX_16", 22001015));
/// Reward Voucher 17 (82202016), item 22001016: treasure group `KUJIBOX_17`.
pub const KUJI_17: EventDef = base_event!(82202016, KUJI_B, Item, kuji("KUJIBOX_17", 22001016));
/// Reward Voucher 18 (82202017), item 22001017: treasure group `KUJIBOX_18`.
pub const KUJI_18: EventDef = base_event!(82202017, KUJI_B, Item, kuji("KUJIBOX_18", 22001017));
/// Reward Voucher 19 (82202018), item 22001018: treasure group `KUJIBOX_19`.
pub const KUJI_19: EventDef = base_event!(82202018, KUJI_B, Item, kuji("KUJIBOX_19", 22001018));
/// Reward Voucher 20 (82202019), item 22001019: treasure group `KUJIBOX_20`.
pub const KUJI_20: EventDef = base_event!(82202019, KUJI_B, Item, kuji("KUJIBOX_20", 22001019));
/// Reward Voucher 21 (82202020), item 22001020: treasure group `KUJIBOX_21`.
pub const KUJI_21: EventDef = base_event!(82202020, KUJI_C, Item, kuji("KUJIBOX_21", 22001020));
/// Reward Voucher 22 (82202021), item 22001021: treasure group `KUJIBOX_22`.
pub const KUJI_22: EventDef = base_event!(82202021, KUJI_C, Item, kuji("KUJIBOX_22", 22001021));
/// Reward Voucher 23 (82202022), item 22001022: treasure group `KUJIBOX_23`.
pub const KUJI_23: EventDef = base_event!(82202022, KUJI_C, Item, kuji("KUJIBOX_23", 22001022));
/// Reward Voucher 24 (82202023), item 22001023: treasure group `KUJIBOX_24`.
pub const KUJI_24: EventDef = base_event!(82202023, KUJI_C, Item, kuji("KUJIBOX_24", 22001023));
/// Reward Voucher 25 (82202024), item 22001024: treasure group `KUJIBOX_25`.
pub const KUJI_25: EventDef = base_event!(82202024, KUJI_C, Item, kuji("KUJIBOX_25", 22001024));
/// Reward Voucher 26 (82202025), item 22001025: treasure group `KUJIBOX_26`.
pub const KUJI_26: EventDef = base_event!(82202025, KUJI_C, Item, kuji("KUJIBOX_26", 22001025));
/// Reward Voucher 27 (82202026), item 22001026: treasure group `KUJIBOX_27`.
pub const KUJI_27: EventDef = base_event!(82202026, KUJI_C, Item, kuji("KUJIBOX_27", 22001026));
/// Reward Voucher 28 (82202027), item 22001027: treasure group `KUJIBOX_28`.
pub const KUJI_28: EventDef = base_event!(82202027, KUJI_C, Item, kuji("KUJIBOX_28", 22001027));
/// Reward Voucher 29 (82202028), item 22001028: treasure group `KUJIBOX_29`.
pub const KUJI_29: EventDef = base_event!(82202028, KUJI_C, Item, kuji("KUJIBOX_29", 22001028));
/// Reward Voucher 30 (82202029), item 22001029: treasure group `KUJIBOX_30`.
pub const KUJI_30: EventDef = base_event!(82202029, KUJI_C, Item, kuji("KUJIBOX_30", 22001029));

pub static EVENTS: &[EventDef] = &[
    DAILY_DUNGEON_MASTER_10,
    DAILY_DUNGEON_MASTER_11,
    DAILY_DUNGEON_MASTER_12,
    GREEN_GIANT,
    EXP_STOCK,
    JOB_EXP_STOCK,
    TIME_KEY_HEART,
    BEGINNERS_GUIDE,
    NEWBIE_GIFT_PACK,
    FAME_TEST,
    TRUST_UP,
    TRUST_UP_4H,
    STATUS_RESET,
    SKILL_RESET,
    STR_SCROLL,
    MAG_SCROLL,
    DEX_SCROLL,
    QUEST_POINT_STOCK,
    EXP_STOCK_5000,
    JOB_EXP_STOCK_5000,
    QUICK_CAST,
    QUICK_CAST_PLUS,
    SUPER_QUICK_CAST,
    HP_REGEN,
    HP_REGEN_PLUS,
    MP_REGEN,
    MP_REGEN_PLUS,
    SP_REGEN,
    ENHANCE_RESET,
    MAX_HP_BOOST,
    MAX_MP_BOOST,
    MAX_SP_BOOST,
    BOOST_PACK,
    ACT_CUBE_BOX_1,
    ACT_CUBE_BOX_2,
    PASSIVE_CUBE_BOX_1,
    NO_INJURY_10M,
    NO_INJURY_60M,
    PRIVATE_DUNGEON,
    KUJI_1,
    KUJI_2,
    KUJI_3,
    KUJI_4,
    KUJI_5,
    KUJI_6,
    KUJI_7,
    KUJI_8,
    KUJI_9,
    KUJI_10,
    KUJI_11,
    KUJI_12,
    KUJI_13,
    KUJI_14,
    KUJI_15,
    KUJI_16,
    KUJI_17,
    KUJI_18,
    KUJI_19,
    KUJI_20,
    KUJI_21,
    KUJI_22,
    KUJI_23,
    KUJI_24,
    KUJI_25,
    KUJI_26,
    KUJI_27,
    KUJI_28,
    KUJI_29,
    KUJI_30,
];
