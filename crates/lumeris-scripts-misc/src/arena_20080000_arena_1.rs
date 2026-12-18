//! Arena master and Arena 2, the DEM customization room, the daily stamp rewards, and Dominion NPCs of the Golden
//! Bridge, Helsvark (night) and the West Fort.

use futures::future::BoxFuture;
use lumeris_db::actor::PlayerMode;
use lumeris_db::global::PcRace;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::World_01;

fn nothing(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

// ---- Arena (20080000): Master (11000405) ----------------------------------------------------------------------------

const MASTER_ID: u32 = 11000405;
const MASTER: &str = "Master";

/// Master (11000405), Arena (map 20080000): arena signup and withdrawal, Knights Order Practice rules, and the way
/// out of the arena.
pub const ARENA_MASTER: EventDef = event_def(MASTER_ID, "Script.M20080000.S11000405", EventKind::Npc, arena_master);

fn arena_master(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.mode() == PlayerMode::ColiseumMode)? {
            return cancel_arena_mode(ctx).await;
        }
        ctx.say_npc_t(MASTER_ID, 131, "Welcome to the Arena!!$R;$RThis is a battle space with various combat modes,$R;where adventurers can spar with one another.$R;$PBut you must apply with me first,$R;otherwise you can't participate.$R;$PThe duel modes are:$R;the \"Knights Order Practice\", which divides participants$R;into East, South, West, and North Knights Orders.$R;$RAnd the \"Dream Rhapsody Battle\", which transforms all$R;participants into Pelolos and splits them into two competing groups.$R;$PHow about it?$R;$RWould you like to participate?$R;", MASTER)?;
        let options = [
            "Join the \"Arena\"",
            "Join the \"Knights Order Practice\"",
            "Join the \"Dream Rhapsody Battle\"",
            "Leave the Arena",
            "Do nothing",
        ];
        match ctx.select("'Which event would you like to participate in?", "", &options).await? {
            1 => enter_arena_mode(ctx),
            2 => knights_order_practice(ctx).await,
            4 => {
                let x = ctx.random(134, 135)? as u8;
                let y = ctx.random(47, 50)? as u8;
                ctx.warp(10024000, x, y)
            }
            _ => Ok(()),
        }
    })
}

/// Knights Order Practice: the rules menus; signup is closed.
async fn knights_order_practice(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_npc(MASTER_ID, 131, "You'd like to join the Knights Order Practice?$R;Shall I tell you the rules in detail?$R;")?;
    loop {
        let options = ["Hear the Knights Order Practice rules.", "Knights Order Practice signup method", "Forget it"];
        match ctx.select("Want to hear the Knights Order Practice rules?", "", &options).await? {
            1 => {
                ctx.say_npc(MASTER_ID, 131, "Knights Order Practice divides players into East, South, West, North teams$R;and is a competition to score points within a set time.$R;$PThere are several ways to score points:$R;\"Defeat enemy player\" 2 points$R;\"Destroy Garnet\" 1 point$R;\"Destroy Sapphire\" 3 points$R;\"Destroy Emerald\" 5 points$R;\"Destroy Tourmaline\" 50 points$R;By performing these actions$R;you score points for your team.$R;$PWant to hear more details?$R;")?;
                practice_details(ctx).await?;
            }
            2 => {
                // signup is closed: the level check and the lobby warps after it are never reached
                return ctx.say_npc(MASTER_ID, 131, "Sorry, signup isn't open right now,$R;please come back during signup time.$R;");
            }
            _ => return Ok(()),
        }
    }
}

async fn practice_details(ctx: &mut ScriptCtx) -> ScriptResult {
    loop {
        let options = [
            "What is Garnet?",
            "Why is Tourmaline worth 50 points?",
            "What happens if I get defeated?",
            "Are there participation rewards?",
            "I'm done",
        ];
        match ctx.select("Continue listening?", "", &options).await? {
            1 => ctx.say_npc(MASTER_ID, 131, "\"Garnet\" is a rare magical substance$R;produced during war.$R;$RBesides this, there's also \"Sapphire\",$R;\"Emerald\", \"Tourmaline\" and others$R;all produced during war.$R;$PDestroying these gems$R;scores points for your team.$R;$PAlso, if you have knowledge skills$R;and destroy these magical substances,$R;you can also obtain items.$R;These items won't disappear$R;after the Knights Order Practice ends,$R;so production-class players, be sure$R;to keep your items till the end.$R;")?,
            2 => ctx.say_npc(MASTER_ID, 131, "\"Tourmaline\" is the highest-scoring magical substance,$R;and reveals all participants' positions.$R;$PAlso, those who destroy Tourmaline$R;have their score doubled when participating.$R;$RBut there are several conditions:$R;$P1) When a possessed character destroys Tourmaline,$R;the master gets the doubled score.$R;$P2) If the player with double score logs out,$R;the effect transfers to nearby participants.$R;$P3) If the player with double score dies,$R;the effect transfers to whoever defeated them.$R;")?,
            3 => ctx.say_npc(MASTER_ID, 131, "During Knights Order Practice, even if killed$R;you can be revived with help from teammates$R;or return to the save point.$R;$PBut if you choose to return to the save point,$R;you'll come back to the building lobby where you signed up.$R;$PTo return to the front, you must wait there for 3 minutes,$R;then talk to the signup staff.$R;$PRest assured, there's no death penalty in Knights Order Practice.$R;$PUnlike the dueling field,$R;weapons and armor will not have$R their durability reduced.$R;")?,
            4 => ctx.say_npc(MASTER_ID, 131, "After Knights Order Practice ends,$R;all participants are awarded base experience.$R;$PAllocation is based on the following:$R;1) Number of Knights Order Practice participants$R;2) Your team's ranking$R;3) Number of people in the team$R;4) Your personal score$R;5) Whether you've earned any awards$R;$PThere are several conditions to earn awards:$R;Personal death count,$R;Highest single-hit damage,$R;Number of items personally held,$R;Personal cumulative destruction count.$R;")?,
            5 => return ctx.say_npc(MASTER_ID, 131, "Well then, would you like to give it a try?$R;"),
            _ => {}
        }
    }
}

/// Switches the PC into arena mode unless it is possessing someone.
fn enter_arena_mode(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.possessioned_count()? != 0 {
        return ctx.say_npc_t(MASTER_ID, 131, "Sorry,$R;could you cancel your possession?$R;$RPlease apply for the match first, then possess.$R;", MASTER);
    }
    ctx.say_npc_t(MASTER_ID, 131, "Understood.$R;I'll give you 15 seconds to prepare.$R;$PGet ready!!$R;", MASTER)?;
    ctx.pc_mut(|pc| pc.set_mode(PlayerMode::ColiseumMode))
}

/// Lets a PC in arena mode give up and return to normal mode.
async fn cancel_arena_mode(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_npc_t(MASTER_ID, 131, "What's wrong?$R;$RDon't want to participate anymore?$R;", MASTER)?;
    if ctx.select("Give up participating?", "", &["Don't give up", "Give up participating"]).await? != 2 {
        return Ok(());
    }
    if ctx.possessioned_count()? != 0 {
        return ctx.say_npc_t(MASTER_ID, 131, "Sorry,$R;could you cancel your possession?$R;", MASTER);
    }
    ctx.pc_mut(|pc| pc.set_mode(PlayerMode::Normal))?;
    ctx.say_npc_t(MASTER_ID, 131, "Looking forward to your next participation!!$R;", MASTER)
}

// ---- Arena 2 (20080011): Pudding (11000628) -------------------------------------------------------------------------

/// Pudding (11000628), Arena 2 (map 20080011): no dialog.
pub const PUDDING: EventDef = event_def(11000628, "Script.M20080011.S11000628", EventKind::Npc, nothing);

// ---- DEM Customization Room (50072000): DEM Anything Doctor (18000247), Dr. Quark (11002232) ------------------------

const DR_DEM: &str = "Dr. DEM Know-It-All";

/// DEM Anything Doctor (18000247), DEM Customization Room (map 50072000): introduction and DEM explanations.
pub const DEM_ANYTHING_DOCTOR: EventDef =
    event_def(18000247, "Script.M50072000.S18000247", EventKind::Npc, dem_anything_doctor);

/// Scenes of DEM tutorial 2 already played in this room (bits in `c_int`): Quark's first advice, the apprentice.
const T2_SEEN: &str = "DEM_Tutorial2_Seen";
const SEEN_QUARK: i32 = 1;
const SEEN_APPRENTICE: i32 = 2;

/// True once per PC on DEM tutorial 2: marks scene `bit` played.
fn t2_first(ctx: &mut ScriptCtx, bit: i32) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| {
        let first = pc.c_int[lumeris_scripts_quests::dem_tutorial_2::STAGE] > 0 && pc.c_int[T2_SEEN] & bit == 0;
        if first {
            pc.c_int[T2_SEEN] |= bit;
        }
        first
    })
}

fn dem_anything_doctor(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // 2013: on DEM tutorial 2 the apprentice is introduced first (the trigger was not visible; a guess)
        if t2_first(ctx, SEEN_APPRENTICE)? {
            ctx.say_t(131, "G-good work...$R;", "Doctor's Apprentice")?;
            ctx.say_t(131, "Come on, speak more clearly.$R;Maybe being tongue-tied$R;runs in the family...$R;", QUARK)?;
            ctx.say_t(131, "Well, this one...$R;you just have to get used to it?$R;", DR_DEM)?;
            ctx.say_t(131, "...Ah, yes.$R;P-pleased... to meet you...$R;...Sorry.$R;", "Doctor's Apprentice")?;
        }
        ctx.say_t(131, "Nice to meet you... I guess?$R;$PTo tell the truth,$R;this isn't really our first meeting.$R;$RWhen I repaired you while you were broken,$R;we already met then.$R;$PWhen I heard a non-functioning DEM$R;had been discovered, I was surprised.$R;$RWhy would a DEM be in the Emil World...$R;I wondered.$R;$PDr. Quark contacted me$R;saying \"Could you help with the repairs?\"$R;and that's how it started.$R;$PNot to brag, but when it comes to DEM,$R;no one knows more than I do!$R;$P...Ah, sorry, sorry,$R;I haven't introduced myself yet.$R;$PI'm called$R;the \"DEM Know-It-All Doctor\"!$R;$R...But that's a bit long$R;and hard to remember,$R;so just call me \"Dr. DEM\" for short.$R;$PWhen I heard you'd awakened,$R;I was truly... truly happy.$R;$PBut I was so busy restoring$R;the equipment for you$R;that I had no time to talk.$R;$PYou'd just awakened after all,$R;and if any problems occurred while incomplete,$R;there'd be nothing we could do.$R;$PI'll always be waiting for you here,$R;so come back anytime you need me.$R;$PAh, that's right!$R;$PThe \"DEManual\" that$R;Dr. Quark had me give you,$R;reading it should broaden your knowledge!$R;$PSpecifically, the more you read,$R;the more EP you'll gain,$R;so be sure to give it a thorough read!$R;", DR_DEM)?;
        let options = [
            "I want to chat",
            "I want to know about DEM basics",
            "I want to hear about customization",
            "I want to know DEM features and limits",
            "End conversation",
        ];
        match ctx.select("Well then, what shall we talk about......", "", &options).await? {
            1 => ctx.say_t(131, "Normal Form is, simply put,$R;the human-type form of a DEM.$R;$PIt's said to have been prepared$R;for sending DEMs as spies$R;to the Dominion World and Emil World...$R;but who knows the truth.$R;$PThe feature of Normal Form is$R;that you can equip$R most weapons and armor,$R;except for race-specific gear.$R;$ROf course, you're still subject to$R;equipment level restrictions.$R;$PBut it's not all-purpose,$R;Normal Form isn't suited for combat.$R;$PRegardless of the various theories,$R;since it seems prepared for non-combat use,$R;to avoid burdening the DEM body,$R;the various chips installed in the DEMIC$R;have their limiters activated.$R;$PStat boost effects all become zero,$R;and skills added through skill chip installation$R;can't be used at all.$R;$PIn other words, you can only fight$R;with the abilities of your equipment,$R;so it's not suited for combat.$R;$RDon't forget to switch to Machina Form$R;during combat!$R;$PBy the way, when you want to change forms,$R;right-click on yourself,$R;and from the menu that appears, select$R;\"Form Change\" and you're set!$R;$RYou can change forms easily$R;anywhere.$R;", DR_DEM),
            2 => dem_basics(ctx).await,
            _ => Ok(()),
        }
    })
}

async fn dem_basics(ctx: &mut ScriptCtx) -> ScriptResult {
    let options = [
        "About DEMIC and EP",
        "About Status Chips",
        "About Skill Chips",
        "About Limitation Chips",
        "About Engage Tasks",
        "About Forms",
        "Ask about something else",
    ];
    loop {
        match ctx.select("What shall we talk about......", "", &options).await? {
            1 => ctx.say_t(131, "Among the various circuits forming a DEM,$R;the DEMIC is the central one.$R;$RThe DEMIC is composed of$R;multiple \"panels\".$R;$PAnd by installing$R;Status Chips$R;Skill Chips$R;Limitation Chips$R;into each panel,$R;a DEM can grow stronger!$R;$PThe number of cells on the DEMIC$R;is called \"Cost Limit\",$R;and raising the Cost Limit$R;is the basis of DEM growth.$R;$POne DEMIC panel can be$R;expanded up to 9x9 cells.$R;$RBeyond that,$R;the next DEMIC panel will appear.$R;$PHowever, raising the Cost Limit$R;consumes EP, so you'll need to$R;gather a lot of EP.$R;$PNow, what is EP, you ask......$R;$PEP is the power born from bonds with others,$R;the power of the heart caring for precious comrades,$R;or it means the bond itself.$R;$POriginally, DEMs raised their Cost Limit$R;by replacing circuits,$R;but for a DEM with a \"heart\" like you,$R;by carefully nurturing that \"heart\",$R;the Cost Limit seems to rise.$R;$PStrange, isn't it?$R;That the pure power of \"heart\"$R;can manifest physically...$R;$RThere's still so much to research.$R;", DR_DEM)?,
            3 => ctx.say_t(131, "The movements of skilled warriors,$R;specific magic skills,$R;made into a single circuit$R;is what's called a Skill Chip.$R;$PWhen you install a Skill Chip into your DEMIC,$R;you'll be able to use that skill.$R;$PAt DEM facilities,$R;there's a library storing data$R;gathered from various worlds,$R;and it's rumored that almost any$R;Skill Chip can be manufactured there...$R;$PHere, equipment is limited,$R;and Dr. Quark and I$R;have to build them from scratch,$R;so it's a constant trial and error.$R;$PIf you want a Skill Chip,$R;please gather the source combat data (JOB EXP)!$R;$PHigher-performance Skill Chips$R;require more JOB EXP to create.$R;$PAh, since Skill Chips are also created$R;from your own data,$R;they can't be used by other DEMs,$R;and can't be traded either, don't forget.$R;$PAlso, each skill has a maximum level,$R;so installing more Skill Chips than the max$R;level is meaningless.$R;$RDon't make Skill Chips beyond$R;the maximum level of the skill!$R;", DR_DEM)?,
            4 => ctx.say_t(131, "Limitation Chips are$R;extremely high-performance chips that$R;raise basic stats like HP and SP,$R;or multiple basic stats simultaneously.$R;$PHigh performance is good, but$R;Limitation Chips have$R;an installation limit of just 1.$R;$PIn other words, only one can be$R;installed per DEM,$R;so install one that suits your direction.$R;", DR_DEM)?,
            5 => ctx.say_t(131, "When opening up DEMIC panels,$R;strange blocks may appear.$R;$PThose blocks are called$R;\"Engage Tasks\".$R;$P...Why they occur$R;isn't really known.$R;$RI think it's due to the noise generated$R;when opening the DEMIC...$R;$R...Well, hypotheses are just hypotheses.$R;$PRegardless, Engage Tasks$R;aren't just nuisance blocks,$R;they have advantages too.$R;$PAfter all, they enhance chips$R;adjacent to them.$R;$PSpecifically,$R;if a Status Chip or Skill Chip$R;is adjacent to an Engage Task,$R;it has the same effect as if$R;two of that chip were installed.$R;$PA chip with STR+2 effect$R;becomes STR+4 effect, doubled,$R;and a Skill Chip raises the skill level$R;by 2!$R;$ROf course, it won't exceed$R;the skill's maximum level.$R;$PFor Limitation Chips though,$R;unlike other chips,$R;it doesn't count as having two installed.$R;$RInstead, it raises the \"Rank\" by 1,$R;which is still very effective!$R;$PHowever, cells with Engage Tasks$R;can't have chips placed on them,$R;so they're not necessarily good.$R;$RIf used effectively,$R;they'll definitely become your strength!$R;", DR_DEM)?,
            6 => ctx.say_t(131, "DEMs have two \"Forms\":$R;\"Normal Form\" and$R;\"Machina Form\".$R;$PYou can change forms whenever you want...$R;this is called \"Form Change\".$R;$RTo do a Form Change,$R;right-click yourself to display the menu,$R;and select \"Form Change\" and you're set!$R;$PNormal Form is a form$R;with a completely human appearance$R;that can equip Emil, Titania, and Dominion$R;weapons and armor.$R;$PI'll explain the details separately,$R;but it's a form not suited for combat.$R;$RBe careful not to fight in$R;\"Normal Form\".$R;$PMachina Form, on the other hand,$R;is a form specialized for combat.$R;$PYou can swap the 5 parts:$R;Head, Body, Arm, Leg, and Back.$R;$PThe parts installed in each location$R;are called \"Customize Parts\".$R;$PSince Machina Form is specialized for combat,$R;use this form for fighting.$R;$POh right, there's one important thing$R;to note about Form Change.$R;$PWhen switching from Normal Form$R;to the higher-performance Machina Form,$R;the HP, MP, SP increased by$R;Customize Parts and various chip effects$R;won't be at full immediately.$R;$PIf you suddenly change on the battlefield,$R;you'll need to recover,$R;so it's safer to be in$R;Machina Form beforehand!$R;", DR_DEM)?,
            7 => return Ok(()),
            _ => {}
        }
    }
}

const QUARK: &str = "Dr. Quark";

/// Dr. Quark (11002232), DEM Customization Room (map 50072000): cost limit, parts, DEMIC, parts shops and the chip
/// shop.
pub const DR_QUARK: EventDef = event_def(11002232, "Script.M50072000.S11002232", EventKind::Npc, dr_quark);

fn dr_quark(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // 2013: the first talk on DEM tutorial 2 adds the ECO SHOP advice
        if t2_first(ctx, SEEN_QUARK)? {
            ctx.say_t(
                131,
                "Oh, welcome back.$R;$PAre you using the \"ECO SHOP\"?$R;Support items for Lv30 and below$R;are free to use, so you lose out$R;if you don't use them.$R;$PMy recommendation is...$R;\"Cost Limit Add\", I think.$R;It adds DEMIC panels$R;you can place chips on.$R;$PIf you want to level up fast,$R;\"EP Increase 100\"$R;is recommended.$R;",
                QUARK,
            )?;
        } else {
            ctx.say_t(131, "Ah, you're here.$R;Need something?$R;", QUARK)?;
        }
        let options = [
            "Cost Limit Upgrade",
            "Parts Customization",
            "DEMIC",
            "Buy Parts",
            "Buy Chips",
            "EP Battery",
            "Parts Enhancement",
            "Parts Fusion (Not Implemented)",
            "Nothing",
        ];
        match ctx.select("What would you like to do?", "", &options).await? {
            1 => ctx.dem_cl().await,
            2 => ctx.dem_parts().await,
            3 => ctx.dem_ic().await,
            4 => {
                ctx.say_t(131, "Buy parts.$R;$RDue to funding difficulties..$R;Prices are a bit high.$R;So.$R;$PWhich part$R;would you like to buy?$R;", QUARK)?;
                match ctx.select("......", "", &["Buy Arm Parts", "Buy Other Parts", "Don't Buy"]).await? {
                    1 => ctx.open_shop_buy(292).await,
                    2 => ctx.open_shop_buy(293).await,
                    _ => Ok(()),
                }
            }
            5 => ctx.dem_chip_shop().await,
            6 => ep_battery(ctx),
            7 => {
                if !ctx.item_enhance_parts().await? {
                    ctx.say_t(131, "Hmm...$R;$RYou don't seem to have$R;any Arm or Body Parts I can enhance,$R;or the crystals to do it.$R;", QUARK)?;
                }
                Ok(())
            }
            _ => Ok(()),
        }
    })
}

/// Charges the EP stored in the EP Battery into the DEM's EP.
fn ep_battery(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.pc_mut(|pc| pc.race)? != PcRace::Dem {
        return ctx.say_t(131, "The EP Battery is$R;only for DEMs.$R;", QUARK);
    }
    match lumeris_scripts::bases::discharge_ep_battery(ctx)? {
        (0, 0) => ctx.say_t(131, "Your EP Battery is empty.$R;$PEP builds up in it$R;as you take part in events.$R;", QUARK),
        (0, _) => ctx.say_t(131, "Your EP is already full.$R;$RCome back after you've used some.$R;", QUARK),
        (moved, left) => ctx.say_t(131, &format!("Charging complete!$R;$R{moved} EP moved from the EP Battery.$R;$P{left} EP is still stored.$R;"), QUARK),
    }
}

// ---- Daily stamps (19230000..19230003) ------------------------------------------------------------------------------

const TEDDY_ID: u32 = 11000776;
const TEDDY: &str = "Receptionist Teddy";
const TINY: &str = "Entertainer Tiny";
/// The stamp counter key.
const STAMPS: &str = "DailyStamp";
const LIGHTER_BAG: &str = "I'd like to hand you the prize, so please come back with a lighter bag.";

/// The 10-stamp prize categories, in menu order after "Don't exchange".
const TEN_PRIZES: [&[u32]; 14] = [
    &[16000000, 16000100, 16000200, 16000400, 16000500, 16005400],
    &[60110800, 60110801, 60110802, 50104200],
    &[60110900, 60110901, 60110902, 50104201],
    &[60110950, 60110951, 60110952, 50104202],
    &[50020651, 60114300, 50069200, 31136900, 60084500],
    &[50020652, 10061350],
    &[50020400, 60158604, 50015555, 60152800, 50018402, 50067205],
    &[50041053, 60106550, 50010458, 50017250],
    &[50026950, 50002764, 50001464, 50010156, 50064451],
    &[50029970, 50004300, 50007600, 50013200, 50014500, 50069400],
    &[50106600, 60114800, 50069500],
    &[50106700, 60114900, 60115000, 50069600],
    &[16016500, 16016600, 16016700, 16016100, 16016101, 16016102, 16015900, 16016000],
    &[16002800],
];

const TEN_OPTIONS: [&str; 15] = [
    "Don't exchange",
    "Useful items",
    "Bodysuit (Blue) [LV25 ~]",
    "Bodysuit (Yellow) [LV55 ~]",
    "Bodysuit (Red) [LV85 ~]",
    "Avatar: Detective",
    "Avatar: Childish Assistant",
    "Avatar: Sunflower Summer",
    "Avatar: General",
    "Avatar: Wanwan Dog",
    "Avatar: Adventurer",
    "Avatar: Pilot",
    "Avatar: Horse Riding",
    "Fishing Gear",
    "Tiny's Special Voucher",
];

/// One random item of `pool`.
fn pick(ctx: &mut ScriptCtx, pool: &[u32]) -> Result<u32, lumeris_map_core::script::ScriptError> {
    Ok(pool[ctx.random(0, pool.len() as i32 - 1)? as usize])
}

/// Daily Stamp 10 (19230003): the 10-stamp prize menu.
pub const DAILY_STAMP_10: EventDef = event_def(19230003, "Script.M19230003.S19230003", EventKind::Npc, daily_stamp_10);

fn daily_stamp_10(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(TEDDY_ID, 0, "You've filled up your 10th stamp!$R;Which prize would you like?", TEDDY)?;
        let choice = ctx.select("What would you like to do?", "", &TEN_OPTIONS).await?;
        if choice <= 1 {
            return Ok(());
        }
        // a cancel (255) or an out-of-range reply picks nothing
        let Some(pool) = TEN_PRIZES.get(usize::from(choice) - 2) else { return Ok(()) };
        let item = pick(ctx, pool)?;
        // gift: only the host starts this event; no actor carries it, so a client cannot start it by id
        ctx.give_item(item, 1, 0, 0)
    })
}

/// Daily Stamp 5 (19230002): the 5-stamp prize, one of two recovery can packs.
pub const DAILY_STAMP_5: EventDef = event_def(19230002, "Script.M19230002.S19230002", EventKind::Npc, daily_stamp_5);

fn daily_stamp_5(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // Adult Recovery ECO Can Pack or its soda variant, 50 % each
        let item = if ctx.random(1, 9999)? <= 5000 { 10066307 } else { 10066308 };
        // gift: only the host starts this event; no actor carries it, so a client cannot start it by id
        ctx.give_item(item, 1, 0, 0)?;
        ctx.say_npc_t(TEDDY_ID, 0, "You've filled up your 5th stamp!", TEDDY)
    })
}

/// Daily Stamp Book (19230000), the stamp book view: shows the stamp count and trades 5 or 10 stamps for a prize.
pub const DAILY_STAMP_BOOK: EventDef =
    event_def(19230000, "Script.M19230000.S19230000", EventKind::Npc, daily_stamp_book);

fn daily_stamp_book(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let count = ctx.pc_mut(|pc| pc.a_int[STAMPS])?;
        ctx.say_npc_t(TEDDY_ID, 0, "Hi! Nice to see you again! Today, it's Entertainer Tiny\u{266a}", TINY)?;
        ctx.say_npc_t(TEDDY_ID, 0, &format!("The number of stamps on your daily stamp book is... [{count}]!"), TINY)?;
        if count >= 10 {
            exchange_ten(ctx).await
        } else if count >= 5 {
            exchange_five(ctx).await
        } else {
            Ok(())
        }
    })
}

/// Whether the PC still holds `need` stamps.
fn has_stamps(ctx: &mut ScriptCtx, need: i32) -> Result<bool, lumeris_map_core::script::ScriptError> {
    ctx.pc_mut(|pc| pc.a_int[STAMPS] >= need)
}

async fn exchange_five(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.select("What would you like to do?", "", &["Don't exchange", "Exchange 5-stamp prize"]).await? != 2 {
        return Ok(());
    }
    if !ctx.check_inventory(10000000, 1)? {
        return ctx.say_npc_t(TEDDY_ID, 0, LIGHTER_BAG, TINY);
    }
    // security: the stamps are counted again after the menu, so they pay for one prize only
    if !has_stamps(ctx, 5)? {
        return Ok(());
    }
    let item = if ctx.random(1, 10000)? <= 5000 { 10066307 } else { 10066308 };
    // gift: paid with the stamps, which are reset in the same step
    ctx.give_item(item, 1, 0, 0)?;
    ctx.pc_mut(|pc| pc.a_int[STAMPS] = 0)?;
    ctx.say_npc_t(TEDDY_ID, 0, "Here you go! Thank you for collecting 5 stamps\u{266a}", TINY)
}

async fn exchange_ten(ctx: &mut ScriptCtx) -> ScriptResult {
    let choice = ctx.select("What would you like to do?", "", &TEN_OPTIONS).await?;
    // a cancel (255) or an out-of-range reply picks nothing
    let Some(&pool) = TEN_PRIZES.get(usize::from(choice).wrapping_sub(2)) else { return Ok(()) };
    if !ctx.check_inventory(10000000, 1)? {
        return ctx.say_npc_t(TEDDY_ID, 0, LIGHTER_BAG, TINY);
    }
    // security: the stamps are counted again after the menu, so they pay for one prize only
    if !has_stamps(ctx, 10)? {
        return Ok(());
    }
    let item = pick(ctx, pool)?;
    // gift: paid with the stamps, which are reset in the same step
    ctx.give_item(item, 1, 0, 0)?;
    ctx.pc_mut(|pc| pc.a_int[STAMPS] = 0)?;
    ctx.say_npc_t(TEDDY_ID, 0, "Here you go! Thank you for collecting 10 stamps\u{266a}", TINY)
}

/// The daily login prize tiers, rarest first, with their cumulative roll limits out of 10000.
const NORMAL_TIERS: [(i32, &[u32]); 5] = [
    // ECO Medal, Quest Point Plus, Private Dungeon Maker, seasonal hair colors: 7 %
    (700, &[10128800, 10064800, 20050133, 10031358, 10031357, 10031355, 10031356, 10031359, 10031363]),
    // EXP, job EXP and drop boosters, Super Vegetable Stick: 13 %
    (2000, &[10086800, 10086900, 10065000, 10087000, 10034450]),
    // furniture, scarecrow, summon cards, skill scrolls, Mysterious Match, Bat Illusion: 20 %
    (4000, &[10070900, 20050051, 20050018, 20050019, 20050097, 20050105, 20050056, 20050068]),
    // stat crystals and condensed potions: 25 %
    (6500, &[90000043, 90000044, 90000045, 90000046, 10000609, 10000602, 10000600, 10034104]),
    // fishing bait, onsen springs, Space Time Key: 35 %
    (10000, &[10120300, 10120400, 10120500, 20050073, 10022900]),
];

/// Daily Stamp Normal (19230001), the daily login stamp: one prize from a tiered lottery.
pub const DAILY_STAMP_NORMAL: EventDef =
    event_def(19230001, "Script.M19230001.S19230001", EventKind::Npc, daily_stamp_normal);

fn daily_stamp_normal(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let roll = ctx.random(1, 10000)?;
        let pool = NORMAL_TIERS.iter().find(|(limit, _)| roll <= *limit).map_or(NORMAL_TIERS[4].1, |t| t.1);
        let item = pick(ctx, pool)?;
        // gift: the host starts this event once per day, right after it stamps the day; a client cannot start it by id
        ctx.give_item(item, 1, 0, 0)
    })
}

// ---- Golden Bridge (12019000, 12019001): Rebel Mercenary (11001783), West Fortress Guards (11001579, 11001580) -----

/// Rebel Mercenary (11001783), Golden Bridge (map 12019000): ride to Battleship Island.
pub const REBEL_MERCENARY: EventDef =
    event_def(11001783, "Script.M11001783.S11001783", EventKind::Npc, rebel_mercenary);

fn rebel_mercenary(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.select("Go to Battleship Island?", "", &["No", "Yes"]).await? == 2 {
            ctx.say_npc_t(11001669, 65535, "Alright, let's go.$R;$Get on$R;Hold on tight!$R;", "Resistance Mercenary")?;
            ctx.warp(12035000, 47, 159)?;
        }
        Ok(())
    })
}

/// The West Fortress guard warning and the way back to the West Fort.
async fn fortress_guard(ctx: &mut ScriptCtx, id: u32) -> ScriptResult {
    ctx.say_npc_t(id, 65535, "Hey$R;You, if you're not on a special mission, get inside quickly to take shelter$R;It's very dangerous out there!$R;", "Western Fortress Guard")?;
    if ctx.select("Going back?", "", &["Go back", "Forget it"]).await? == 1 {
        ctx.warp(12021000, 209, 127)?;
    }
    Ok(())
}

/// West Fortress Guard (11001579), Golden Bridge night (map 12019001): back to the West Fort.
pub const WEST_FORTRESS_GUARD_1: EventDef =
    event_def(11001579, "Script.M12035100.S11001579", EventKind::Npc, west_fortress_guard_1);

fn west_fortress_guard_1(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(fortress_guard(ctx, 11001579))
}

/// West Fortress Guard (11001580), Golden Bridge night (map 12019001): back to the West Fort.
pub const WEST_FORTRESS_GUARD_2: EventDef =
    event_def(11001580, "Script.M12035200.S11001580", EventKind::Npc, west_fortress_guard_2);

fn west_fortress_guard_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(fortress_guard(ctx, 11001580))
}

// ---- Helsvark night (12020001): Dark Spirit (12001184), Dominion Dragon (12001183) ---------------------------------

/// Dark Spirit (12001184), Helsvark night (map 12020001): sends the PC back with an effect.
pub const DARK_SPIRIT: EventDef = event_def(12001184, "Script.M12020001.S12001184", EventKind::Npc, dark_spirit);

fn dark_spirit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "당신도 받았군요$R;어둠의 힘을…$R;$R어둠의 힘은 대단해요……。$R;후훗 이제 곧 나도 어둠과 하나야…$R;", "어둠의 정령")?;
        if ctx.select("어떻게 할까？", "", &["돌아간다", "돌아가지 않는다"]).await? == 1 {
            ctx.show_effect(5066)?;
            ctx.show_effect(5180)?;
            ctx.wait(990)?;
            ctx.warp(12035001, 204, 73)?;
        }
        Ok(())
    })
}

const DRAGON: &str = "도미니언 드래곤";

/// Dominion Dragon (12001183), Helsvark night (map 12020001): sends a PC that asks for the power of darkness to
/// its battle field.
pub const DOMINION_DRAGON: EventDef =
    event_def(12001183, "Script.M12020001.S12001183", EventKind::Npc, dominion_dragon);

fn dominion_dragon(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "인간 녀석이 나한테 무슨 용무냐……?$R;", "Dominion Dragon")?;
        if ctx.select("무슨 일이냐……?", "", &["힘을……어둠의 힘을 주십시오", "Dominion Dragon"]).await? != 1 {
            return Ok(());
        }
        ctx.say_t(131, "어리석은……$R;인간은 어디까지나 욕심이 많아$R;$R힘을 가져서 어떻게 할건가?$R;네가 힘을 얻는다고 이 세계는$R;변하지 않는다$R;$P나한테 힘을 얻으려한 자들이$R;몇명인가 왔지만 오히려$R;힘에 먹혀갔을 뿐이다……$R;$P어리석은 인간이여$R;그래도 내힘을 얻으려는가?$R;", DRAGON)?;
        if ctx.select("어떻게 할까?", "", &["각오는 하고 있다", "제어 불가능한 힘은 필요없다"]).await? != 1 {
            return Ok(());
        }
        ctx.say_t(393, "욕심 많은 녀석$R;그러면 내가 몸소 느끼게 해주지$R;어서 덤비는게 좋아$R;$R너의 강함을 나한테 보여라$R;", DRAGON)?;
        ctx.warp(50062000, 55, 96)?;
        ctx.show_effect_on(10000, 4539)
    })
}

// ---- West Fort (12021000): Ada, Amary, Appraisal Shop, item boxes ---------------------------------------------------

/// Ada (11001628), West Fort (map 12021000): one line.
pub const ADA: EventDef = event_def(11001628, "Script.M12021000.S11001628", EventKind::Npc, ada);

fn ada(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if lumeris_scripts_quests::main_story::hook(ctx).await? {
            return Ok(());
        }
        ctx.say_t(332, "......What do you want with me?$R;Even though I'm currently busy with training?$R;$RIf you have something to say, please be brief.$R;", "Ada")
    })
}

/// Amary (11001610), West Fort (map 12021000): one line.
pub const AMARY: EventDef = event_def(11001610, "Script.M12021000.S11001610", EventKind::Npc, amary);

fn amary(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_t(135, "We're discussing how to resist$R;DEM.$R;", "Emery") })
}

/// Appraisal Shop (11001600), West Fort (map 12021000): first-talk introduction, then item appraisal.
pub const APPRAISAL_SHOP: EventDef = event_def(11001600, "Script.M12021000.S11001600", EventKind::Npc, appraiser);

fn appraiser(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(World_01::TalkedToAppraiser))? {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(World_01::TalkedToAppraiser, true))?;
            return ctx.say_t(131, "Hello! I am the 'Appraiser'.$R;$RThere's a saying: an old horse knows the way.$R;$PI use my long life experience$R;to 'Appraise' unidentified items.$R;$PWhen you find unidentified items,$R;bring them to me.$R;", "Appraiser");
        }
        ctx.identify().await
    })
}

/// BOX (12002093), West Fort (map 12021000): the medal item box; the menu has no effect.
pub const MEDAL_BOX: EventDef = event_def(12002093, "Script.M12021000.S12002093", EventKind::Npc, medal_box);

fn medal_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.play_sound(2559, false, 100, 50)?;
        ctx.say_npc_t(0, 131, "Really looking forward to what comes out of this!$R;Heart-pounding Item Box!$R;", " ")?;
        ctx.select("Which medal would you like to put in?", "", &["Gold Medal", "Not interested"]).await?;
        Ok(())
    })
}

/// Box (12002097), West Fort (map 12021000): the item ticket box; the menu has no effect.
pub const TICKET_BOX: EventDef = event_def(12002097, "Script.M12021000.S12002097", EventKind::Npc, ticket_box);

fn ticket_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.play_sound(2559, false, 100, 50)?;
        ctx.select("WELCOME", "", &["Item Ticket Exchange", "Read the instructions", "Nothing"]).await?;
        Ok(())
    })
}

pub static EVENTS: &[EventDef] = &[
    ARENA_MASTER,
    PUDDING,
    DEM_ANYTHING_DOCTOR,
    DR_QUARK,
    DAILY_STAMP_10,
    DAILY_STAMP_5,
    DAILY_STAMP_BOOK,
    DAILY_STAMP_NORMAL,
    REBEL_MERCENARY,
    WEST_FORTRESS_GUARD_1,
    WEST_FORTRESS_GUARD_2,
    DARK_SPIRIT,
    DOMINION_DRAGON,
    ADA,
    AMARY,
    APPRAISAL_SHOP,
    MEDAL_BOX,
    TICKET_BOX,
];
