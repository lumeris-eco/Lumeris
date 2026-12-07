//! Custom server events: the Motion Learner and EX Emotion items, the fame printout, the Beginner Guide, a few idle
//! or silent NPCs, the ECO Heart teddies and the Warp Key E items.

use futures::future::BoxFuture;
use lumeris_db::global::PcGender;
use lumeris_db::map::MapFlags;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::base_event;
use lumeris_scripts::flags::ace_kujierdiag;

// ---- Motion Learner and EX Emotion items --------------------------------------------------------------------------

const LEARNER_TITLE: &str = "Motion Learner";
/// The emotion unlock mask: one word, bit = extra id.
const EMO_KEY: &str = "MotionUnlockExpr";
/// The motion unlock masks: 160 bits over 5 words, word = extra id / 32, bit = extra id % 32.
const MOTION_KEYS: [&str; 5] =
    ["MotionUnlockEmo1", "MotionUnlockEmo2", "MotionUnlockEmo3", "MotionUnlockEmo4", "MotionUnlockEmo5"];

/// One learnable entry: the menu name and the client's unlock bit index.
type Entry = (&'static str, u32);

const MOTIONS_1: [Entry; 14] = [
    ("Ultra Surprised", 0), ("Sit 2", 1), ("Pose 1", 2), ("Squat Down", 3),
    ("Super Surprised", 4), ("Struggling", 5), ("Sleep 2", 6), ("Bashful", 7),
    ("Surprised", 8), ("Cannot Hear", 9), ("Cannot See", 10), ("Provocation 1", 11),
    ("Provocation 2", 12), ("Refuse", 13),
];
const MOTIONS_2: [Entry; 14] = [
    ("Cross Legs", 14), ("Rest", 15), ("Loring Dance", 16), ("Jump Dance", 17),
    ("Sing", 18), ("Loud", 19), ("Finish Pose 1", 20), ("Finish Pose 2", 21),
    ("Finish Pose 3", 22), ("Bow of Knights", 23), ("Bow of Han", 24), ("Point", 25),
    ("Spare Me", 26), ("Don't Move", 27),
];
const MOTIONS_3: [Entry; 14] = [
    ("Duck Sit", 28), ("Cat", 29), ("Kyun", 30), ("Wasshoi", 31),
    ("Mou!", 32), ("Yareyare", 33), ("Yada Mou", 34), ("Mojimoji", 35),
    ("Stroke", 36), ("Kyoro 1", 37), ("Kyoro 2", 38), ("Hold Hand 1", 39),
    ("Hold Hand 2", 40), ("Hold Hand 3", 41),
];
const MOTIONS_4: [Entry; 14] = [
    ("Awaiting", 42), ("Lazy", 43), ("Secret", 44), ("Thumbs Up", 45),
    ("Talk 2", 46), ("Head Banging", 47), ("Yell", 48), ("Narcissist", 49),
    ("Cute", 50), ("Cry", 51), ("View", 52), ("Wall-don", 53),
    ("Hoist Weapon", 54), ("Hold Weapon", 55),
];
const MOTIONS_5: [Entry; 14] = [
    ("Idle", 56), ("Sprawl", 57), ("High Touch", 58), ("High Touch R", 59),
    ("High Touch L", 60), ("Go!", 61), ("Leave it to me", 62), ("Guts Pose", 63),
    ("Jump (pyon)", 64), ("Line Dance", 65), ("Tramp", 66), ("Nervously", 67),
    ("Batting", 68), ("Cast Magic", 69),
];
const MOTIONS_6: [Entry; 14] = [
    ("Idol Pose", 70), ("Roger", 71), ("Fear", 72), ("Lie Down", 73),
    ("Talk 3", 74), ("Bye 2", 75), ("Cute Bow", 76), ("Gesture O", 77),
    ("Gesture X", 78), ("Chira", 79), ("Shoot", 80), ("Back Kick", 81),
    ("Blown Away 1", 82), ("Blown Away 2", 83),
];
const MOTIONS_7: [Entry; 14] = [
    ("Yah", 84), ("Nande Yanen", 85), ("Prayer", 86), ("Sulk", 87),
    ("Accept", 88), ("Good Luck", 89), ("Shoulder Weapon", 90), ("Hold 2", 91),
    ("Front Turn", 92), ("Moonwalk", 93), ("Bring It On", 94), ("Psyche Up", 95),
    ("Wave", 96), ("Around Dance", 97),
];
const MOTIONS_8: [Entry; 14] = [
    ("Furifuri Dance", 98), ("Please", 99), ("Punch", 100), ("Guts Pose 2", 101),
    ("Provocation 3", 102), ("Wanawana", 103), ("Ache", 104), ("Half Sitting", 105),
    ("Fighting Pose", 106), ("Upper", 107), ("Push", 108), ("Blown Away 3", 109),
    ("Happy", 110), ("Model Pose", 111),
];
const MOTIONS_9: [Entry; 14] = [
    ("Doze", 125), ("Glasses", 126), ("Posing", 127), ("Listen", 128),
    ("Ear", 129), ("Tehe", 130), ("Murimuri", 131), ("Hold Out", 132),
    ("Kneel", 133), ("Chair 2", 134), ("Stand Knee", 135), ("Droop", 136),
    ("Kick Jump", 137), ("Robot Dance", 138),
];
const MOTIONS_10: [Entry; 14] = [
    ("Question", 139), ("Abdominal", 140), ("Emphasize", 141), ("Jab", 142),
    ("Cute 2", 143), ("Toady", 144), ("Cute Bow 2", 145), ("Hopscotch", 146),
    ("Escort", 147), ("Huggy", 148), ("Listen 2", 149), ("Angry (oko)", 150),
    ("Hug", 151), ("Cat Dance", 152),
];
const EX_EMOTIONS: [Entry; 24] = [
    ("Shy", 4), ("Cute", 5), ("Angry", 6), ("Poem", 7),
    ("Protect", 8), ("Doya", 9), ("Sad", 10), ("Anything", 11),
    ("Support", 12), ("Uzu", 13), ("Help~", 14), ("Friend", 15),
    ("Prayer", 16), ("Heal", 17), ("Good Job!", 18), ("Pokapoka", 19),
    ("More Love", 20), ("Riseki", 21), ("Dunno~", 22), ("Also Love", 23),
    ("Question", 24), ("Together", 25), ("Thanks", 26), ("Bye", 27),
];

/// Motion Learner 1 (90000509), item 16017000: learns one of its 14 motions.
pub const MOTION_LEARNER_1: EventDef =
    base_event!(90000509, "Script.MotionLearner", Item, learn(16017000, false, &MOTIONS_1));
/// Motion Learner 2 (90000510), item 16017001: learns one of its 14 motions.
pub const MOTION_LEARNER_2: EventDef =
    base_event!(90000510, "Script.MotionLearner", Item, learn(16017001, false, &MOTIONS_2));
/// Motion Learner 3 (90000511), item 16017002: learns one of its 14 motions.
pub const MOTION_LEARNER_3: EventDef =
    base_event!(90000511, "Script.MotionLearner", Item, learn(16017002, false, &MOTIONS_3));
/// Motion Learner 4 (90000512), item 16017003: learns one of its 14 motions.
pub const MOTION_LEARNER_4: EventDef =
    base_event!(90000512, "Script.MotionLearner", Item, learn(16017003, false, &MOTIONS_4));
/// Motion Learner 5 (90000513), item 16017004: learns one of its 14 motions.
pub const MOTION_LEARNER_5: EventDef =
    base_event!(90000513, "Script.MotionLearner", Item, learn(16017004, false, &MOTIONS_5));
/// Motion Learner 6 (90000514), item 16017005: learns one of its 14 motions.
pub const MOTION_LEARNER_6: EventDef =
    base_event!(90000514, "Script.MotionLearner", Item, learn(16017005, false, &MOTIONS_6));
/// Motion Learner 7 (90000515), item 16017006: learns one of its 14 motions.
pub const MOTION_LEARNER_7: EventDef =
    base_event!(90000515, "Script.MotionLearner", Item, learn(16017006, false, &MOTIONS_7));
/// Motion Learner 8 (90000516), item 16017007: learns one of its 14 motions.
pub const MOTION_LEARNER_8: EventDef =
    base_event!(90000516, "Script.MotionLearner", Item, learn(16017007, false, &MOTIONS_8));
/// Motion Learner 9 (90000517), item 16017008: learns one of its 14 motions.
pub const MOTION_LEARNER_9: EventDef =
    base_event!(90000517, "Script.MotionLearner", Item, learn(16017008, false, &MOTIONS_9));
/// Motion Learner 10 (90000518), item 16017009: learns one of its 14 motions.
pub const MOTION_LEARNER_10: EventDef =
    base_event!(90000518, "Script.MotionLearner", Item, learn(16017009, false, &MOTIONS_10));
/// EX Emotion (90000527), item 16017400: learns one of its 24 emotions.
pub const EX_EMOTION: EventDef = base_event!(90000527, "Script.MotionLearner", Item, learn(16017400, true, &EX_EMOTIONS));

/// The mask key and bit of an entry.
fn unlock_bit(emotion: bool, extra: u32) -> (&'static str, i32) {
    if emotion { (EMO_KEY, 1 << extra) } else { (MOTION_KEYS[(extra / 32) as usize], 1 << (extra % 32)) }
}

/// Lets the PC pick one entry of the set; the chosen bit is stored, the item is used up and the unlock lists are sent
/// again so the motion works at once. Cancel or an already learned entry keeps the item.
async fn learn(ctx: &mut ScriptCtx, item: u32, emotion: bool, entries: &'static [Entry]) -> ScriptResult {
    if ctx.count_item(item)? < 1 {
        return ctx.say_t(0, "You no longer have this item.", LEARNER_TITLE);
    }
    let learned = ctx.pc_mut(|pc| {
        entries
            .iter()
            .map(|&(_, extra)| {
                let (k, bit) = unlock_bit(emotion, extra);
                pc.c_mask.get(k).value & bit != 0
            })
            .collect::<Vec<bool>>()
    })?;
    let mut options: Vec<String> = entries
        .iter()
        .zip(&learned)
        .map(|(&(name, _), &l)| if l { format!("{name} (learned)") } else { name.to_string() })
        .collect();
    options.push("Cancel".into());
    let refs: Vec<&str> = options.iter().map(String::as_str).collect();
    let choice = usize::from(ctx.select("Choose one to learn:", LEARNER_TITLE, &refs).await?);
    if choice < 1 || choice > entries.len() {
        return Ok(());
    }
    let (name, extra) = entries[choice - 1];
    let (k, bit) = unlock_bit(emotion, extra);
    if ctx.pc_mut(|pc| pc.c_mask.get(k).value & bit != 0)? {
        return ctx.say_t(0, &format!("You already learned \"{name}\". Pick another."), LEARNER_TITLE);
    }
    // security: the item is taken before the bit is set, and the take fails if the item left the bag during the
    // menu, so a dropped or traded learner unlocks nothing
    ctx.take_item(item, 1)?;
    ctx.pc_mut(|pc| pc.c_mask.get_mut(k).value |= bit)?;
    ctx.with(|w, h| {
        if let Some(sid) = h.sid {
            lumeris_map_core::pc::info::send_motion_mask(w, sid);
        }
    })?;
    ctx.show_effect(4131)?;
    ctx.play_sound(2162, false, 100, 50)?;
    ctx.say_t(0, &format!("You learned: {name}!"), LEARNER_TITLE)
}

// ---- Fame printout (9600452) --------------------------------------------------------------------------------------

/// Fame printout (9600452), no map placement: shows the PC's fame as a system chat line.
pub const OUTPUT_FAME: EventDef = event_def(9600452, "Scripts.OutPutFame", EventKind::Npc, output_fame);

fn output_fame(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let fame = ctx.pc_mut(|pc| pc.fame())?;
        ctx.with(|w, h| {
            if let Some(sid) = h.sid {
                lumeris_map_core::social::chat::send_system_text(w, sid, &format!("Your Fame now is {fame}"));
            }
        })
    })
}

// ---- Uptown East Drawbridge: Beginner's Guide (11000532) ----------------------------------------------------------

const GUIDE: u32 = 11000532;
const GUIDE_TITLE: &str = "Beginner Guide";

/// Beginner's Guide (11000532), Uptown East Drawbridge (map 10023100): town gossip on five topics.
pub const BEGINNER_GUIDE: EventDef = event_def(GUIDE, "Script.S11000532", EventKind::Npc, beginner_guide);

fn say(ctx: &mut ScriptCtx, msg: &str) -> ScriptResult {
    ctx.say_npc_t(GUIDE, 131, msg, GUIDE_TITLE)
}

fn beginner_guide(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        say(ctx, "Some things have happened recently in Acropolis,do you want to hear about them?$R;")?;
        let topics = ["Barber Niburungen", "De Bodi", "Ise Kuroe", "Sariere", "Other", "Not interested"];
        match ctx.select("What topic would you like to hear?", "", &topics).await? {
            1 => {
                say(ctx, "That chatterbox Niburungen?$R;...It seems while cutting hair$R;he offended a young girl...$R")?;
                say(ctx, "He got beaten up$RNot only was he chased away, his whereabouts are still unknown$R;Even his shop was taken over by the girl$R;")?;
                say(ctx, "But interestingly enough...$R;That little girl does hairstyles, seems much more$R;reliable than Niburungen..$R;")?;
                if ctx.pc_mut(|pc| pc.gender)? == PcGender::Male {
                    say(ctx, "Of course...$R;If it were you... better not to go, take my advice")?;
                }
            }
            2 => {
                say(ctx, "...You mean that salesperson from the scam company?$R;The boss owed wages and skipped town.$R;Speaking of him is also pitiful, working hard for so many years, only to end up in this state.$R")?;
                say(ctx, "Anyway, that company has been gone for a long time.$RThat salesperson, no one knows where he went either...$RAah, forget it, never mind him. If you still want to exchange other fresh items,$R;go find the one who's often hanging around Continental Cave and Wotereya,$R;that famous adventurer.$R;")?;
                say(ctx, "Although to this day no one knows why she started doing item exchanges,$R;even, whether the title \"Distant Green Giant\" is her real name is suspicious.$R;...Just who exactly is she...?$R;")?;
            }
            3 => {
                say(ctx, "In the residential area, who knows when?$R;Someone appeared offering... what was it called$R;Looks like all girls$R;")?;
                say(ctx, "At the time someone reported it$R;Even the Mixed Knights Order was dispatched$R;After identification, not Emil,$R;not Titania, not Dominion either,$R;so it doesn't constitute human trafficking$R;Of course, you can't buy them with gold either$R;That person seems to want some kind of saint... can't remember$R;")?;
                say(ctx, "My advice is, stay away from her$R;Naturally! Even if the Mixed Knights Order doesn't say anything$R;any way you look at it, it's human trafficking!$R;")?;
            }
            4 => {
                say(ctx, "An angel descending from heaven?$R;Too cliché.$R;Ever since Titania appeared, there's been nothing fresh.$R;")?;
                say(ctx, "Of course, this Titania is somewhat$R;special. After she fell from the sky,$R;she smashed into Fruit Forest like a meteorite,$R;creating a huge crater. The Mixed Knights Order$R;rushed to the scene but found nothing.$R;Of course, we all knew afterwards: she was$R;rescued by an Emil person, and now$R;lives in the commercial district.$R;")?;
                say(ctx, "So who exactly is she?$R;Falling from the sky head-first?$R;I never heard of Titania coming to our world this way!$R;")?;
            }
            5 => {
                say(ctx, "Actually it's not a big deal?$R;In the backup warehouse of Acropolis$R;a large number of Faist entry permits were stolen$R")?;
                say(ctx, "Why is that?$R;When Aensaus is the most developed$R;this thief is way too skilled!$R;")?;
            }
            _ => {}
        }
        Ok(())
    })
}

// ---- Downtown: Resistance Mercenary (11001669) --------------------------------------------------------------------

/// Resistance Mercenary (11001669), Downtown (map 10024000): two lines about running out of fuel.
pub const RESISTANCE_MERCENARY: EventDef =
    event_def(11001669, "Script.S11001669", EventKind::Npc, resistance_mercenary);

fn resistance_mercenary(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(0, ".....Out of fuel...$R", "Resistance Mercenary")?;
        ctx.say_t(0, "Really!!! ", "Resistance Mercenary")
    })
}

// ---- Silent NPCs ----------------------------------------------------------------------------------------------------

fn silent(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

/// DEM-AT121 (11002168), Step Canyon (map 50082000): no dialog.
pub const DEM_AT121: EventDef = event_def(11002168, "Script.S11002168", EventKind::Npc, silent);
/// DEM-KN82 (11002169), Step Canyon (map 50082000): no dialog.
pub const DEM_KN82: EventDef = event_def(11002169, "Script.S11002169", EventKind::Npc, silent);
/// DEM-NG62 (11002170), Step Canyon (map 50082000): no dialog.
pub const DEM_NG62: EventDef = event_def(11002170, "Script.S11002170", EventKind::Npc, silent);
/// Dominion Warrior (11002171), Step Canyon (map 50082000): no dialog.
pub const DOMINION_WARRIOR: EventDef = event_def(11002171, "Script.S11002171", EventKind::Npc, silent);
/// Dominion Girl (11002172), Step Canyon (map 50082000): no dialog.
pub const DOMINION_GIRL: EventDef = event_def(11002172, "Script.S11002172", EventKind::Npc, silent);
/// Event 18001050, no map placement: no dialog.
pub const SILENT_18001050: EventDef = event_def(18001050, "Script.S18001050", EventKind::Npc, silent);

// ---- ECO Heart teddies (18030001-18030003) -------------------------------------------------------------------------

const ECO_HEART: u32 = 22000103;
const TEDDY_TITLE: &str = "Loving Teddy";
const DEPUTI_TITLE: &str = "Loving Deputi";

/// Big Teddy (18030001), no map placement: says the newbie packs are given in game.
pub const BIG_TEDDY: EventDef = event_def(18030001, "Script.S18030001", EventKind::Npc, big_teddy);

fn big_teddy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_t(0, "Newbie gift packs are now given$Rdirectly in the game!", "Big Teddy") })
}

/// Loving Teddy (18030002), no map placement: trades ECO Hearts for fame and mall points.
pub const LOVING_TEDDY: EventDef = event_def(18030002, "Script.S18030002", EventKind::Npc, loving_teddy);

fn loving_teddy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(0, "Come on, let's make a deal!", TEDDY_TITLE)?;
        ctx.say_t(0, "How about exchanging your ECO Heart$R$Rfor 800 Mall Points?", TEDDY_TITLE)?;
        let opts = ["Exchange 1", "Exchange 10", "Exchange 100", "Teddy Gacha", "No"];
        match ctx.select("Want to exchange?", "", &opts).await? {
            1 => heart_trade(ctx, 1, 1, 800, "Added 800 Mall Points").await,
            2 => heart_trade(ctx, 10, 1, 8000, "Added 8000 Mall Points").await,
            3 => {
                // security: the bundle of 100 needs 100 hearts, not 10
                if ctx.count_item(ECO_HEART)? < 100 {
                    return ctx.say_t(0, "Not enough... forget it...", TEDDY_TITLE);
                }
                heart_trade(ctx, 100, 10, 80000, "Added 80000 Mall Points").await?;
                ctx.wait(2000)?;
                ctx.play_sound(2040, false, 100, 50)?;
                add_mall_points(ctx, 10000).await?;
                ctx.say_t(0, "Huh? A bonus? 10000 extra points?$R$R$RAdded another 10000 Mall Points", TEDDY_TITLE)
            }
            4 => {
                ctx.say_t(0, "Meow!$R$RTeddy forgot to bring gifts QAQ", TEDDY_TITLE)?;
                ctx.say_t(0, "In other words... can't exchange for now!", TEDDY_TITLE)?;
                ctx.say_t(0, "Meow meow!", TEDDY_TITLE)
            }
            5 => ctx.say_t(0, "Definitely a bit of a loss QAQ...$R$RNo pressure!", TEDDY_TITLE),
            _ => Ok(()),
        }
    })
}

/// Takes `hearts` ECO Hearts, then adds `fame` and `points`.
async fn heart_trade(ctx: &mut ScriptCtx, hearts: u16, fame: u32, points: i64, done: &str) -> ScriptResult {
    if ctx.count_item(ECO_HEART)? < i32::from(hearts) {
        return ctx.say_t(0, "Not enough... forget it...", TEDDY_TITLE);
    }
    // security: the hearts are taken before the points are added, and the take fails without them
    ctx.take_item(ECO_HEART, hearts)?;
    // security: a failed points write gives the hearts back and grants no fame
    if let Err(e) = add_mall_points(ctx, points).await {
        ctx.give_item(ECO_HEART, hearts, 0, 0)?;
        return Err(e);
    }
    ctx.pc_mut(|pc| pc.set_fame(pc.fame().saturating_add(fame)))?;
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.wait(1000)?;
    ctx.say_t(0, done, TEDDY_TITLE)
}

/// Adds mall points in the login table and mirrors the stored totals on the PC; the table is the only lasting copy.
async fn add_mall_points(ctx: &mut ScriptCtx, points: i64) -> ScriptResult {
    let account = ctx.pc_mut(|pc| pc.account_id.0)?;
    let r = ctx.db(move |db| Box::pin(async move { db.add_vshop(account, points, 0).await })).await?;
    let (total, used) = r.map_err(|e| ScriptError::Msg(format!("mall points not saved: {e}")))?;
    ctx.pc_mut(|pc| {
        pc.vshop_points = total;
        pc.used_vshop_points = used;
    })
}

/// Loving Deputi (18030003), no map placement: explains ECO Hearts once, then trades hearts for reward vouchers.
pub const LOVING_DEPUTI: EventDef = event_def(18030003, "Script.S18030003", EventKind::Npc, loving_deputi);

fn loving_deputi(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(0, "Meow meow!", DEPUTI_TITLE)?;
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(ace_kujierdiag::TalkedWithDeputy))? {
            ctx.say_t(0, "Do you know about the ECO Heart?!", DEPUTI_TITLE)?;
            ctx.say_t(0, "It's the cotton-candy-shaped thing!$R$RJust collect 15 of them, and you can get$Rthe exchange voucher we've prepared!$R$R", DEPUTI_TITLE)?;
            ctx.say_t(0, "Meow meow!!! Meow meow!!!!!$R$R$R", DEPUTI_TITLE)?;
            ctx.say_t(0, "If you have a glittering heart, come find me!$R$RMeow meow!!!$R", DEPUTI_TITLE)?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(ace_kujierdiag::TalkedWithDeputy, true))?;
        }
        let lists = ["Reward Voucher List (1-10)", "Reward Voucher List (11-20)", "Reward Voucher List (21 - 30)", "Cancel"];
        match ctx.select("View reward voucher list?", "", &lists).await? {
            1 => old_kuji(ctx).await,
            2 => ctx.say_t(0, "Just won't give it to you, meow ♪", DEPUTI_TITLE),
            3 => {
                if ctx.count_item(ECO_HEART)? < 15 {
                    return ctx.say_t(0, "Meow, there's nothing!", DEPUTI_TITLE);
                }
                ctx.play_sound(6014, false, 100, 50)?;
                ctx.say_t(0, "Hehe", DEPUTI_TITLE)?;
                ctx.say_t(0, "This time you'll get an ECO exchange voucher", DEPUTI_TITLE)?;
                ctx.say_t(0, "Don't throw it away", DEPUTI_TITLE)?;
                ctx.say_t(0, "Actually it's useless$R$R$RBoo hoo...", DEPUTI_TITLE)?;
                let n = voucher_menu(ctx, 21).await?;
                if !(1..=10).contains(&n) {
                    return Ok(());
                }
                ctx.play_sound(2040, false, 100, 50)?;
                ctx.say_t(0, &format!("Obtained Reward Voucher {}", 20 + n), DEPUTI_TITLE)?;
                // security: the hearts are counted again after the menu; the voucher and the hearts change hands in
                // one step, and nothing is given when they are gone
                if !ctx.exchange(&[(ECO_HEART, 15)], &[(22001020 + u32::from(n) - 1, 1)])? {
                    return Ok(());
                }
                ctx.wait(300)?;
                ctx.play_sound(6016, false, 100, 50)?;
                ctx.say_t(0, "Obtained ECO exchange voucher.", DEPUTI_TITLE)?;
                ctx.give_item(22000182, 1, 0, 0)
            }
            _ => Ok(()),
        }
    })
}

/// The "Reward Voucher List" menu from voucher `first` to `first + 9`, plus Cancel; returns the 1-based choice.
async fn voucher_menu(ctx: &mut ScriptCtx, first: u32) -> Result<u8, ScriptError> {
    let mut opts: Vec<String> = (first..first + 10).map(|i| format!("Reward Voucher {i}")).collect();
    opts.push("Cancel".into());
    let refs: Vec<&str> = opts.iter().map(String::as_str).collect();
    ctx.select("Reward Voucher List", "", &refs).await
}

/// The "broken" list of vouchers 1-10: only the fifth answer opens it, at 30 hearts each.
async fn old_kuji(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.wait(1000)?;
    ctx.say_t(0, "Huh? This part is broken...!", DEPUTI_TITLE)?;
    ctx.wait(5000)?;
    ctx.say_t(0, "But... do you still want it???", DEPUTI_TITLE)?;
    ctx.wait(1000)?;
    let answers = ["I want it!", "Meow~ QAQ", "Meow meow meow!~ ♪", "Woof woof woof!!!", "I want to crush this jerk", "No"];
    match ctx.select("How should I answer?", "", &answers).await? {
        1 => ctx.say_t(0, "Huh?", DEPUTI_TITLE),
        2 => ctx.say_t(0, "Huh huh?", DEPUTI_TITLE),
        3 => ctx.say_t(0, "Huh huh huh?", DEPUTI_TITLE),
        4 => ctx.say_t(0, "Huh huh huh huh?", DEPUTI_TITLE),
        5 => {
            ctx.say_t(0, "Okay... okay... okay okay okay! $R$RI got it... I'll take them out!", DEPUTI_TITLE)?;
            ctx.say_t(0, "Hehehehe... old kuji prices have gone up!", DEPUTI_TITLE)?;
            ctx.say_t(0, "Now, you need 30 hearts$Rto exchange one old kuji series$R(kuji1-10)", "System")?;
            ctx.wait(500)?;
            for _ in 0..4 {
                ctx.play_sound(6011, false, 100, 50)?;
                ctx.wait(100)?;
            }
            ctx.play_sound(6001, false, 100, 50)?;
            ctx.say_t(0, "Want to clear it, want to break my dungeon?$RTry this!$R$RYes, I know you hate me.$RI designed this stuff to make you HATE ME!$R$RHATE ME!", "F-zi")?;
            ctx.wait(6000)?;
            if ctx.count_item(ECO_HEART)? < 30 {
                return ctx.say_t(0, "Just won't give it to you, meow ♪", DEPUTI_TITLE);
            }
            let n = voucher_menu(ctx, 1).await?;
            if !(1..=10).contains(&n) {
                return Ok(());
            }
            ctx.play_sound(2040, false, 100, 50)?;
            ctx.say_t(0, &format!("Obtained Reward Voucher {n}"), DEPUTI_TITLE)?;
            // security: the hearts are counted again after the menu; the voucher and the hearts change hands in one
            // step, and nothing is given when they are gone
            ctx.exchange(&[(ECO_HEART, 30)], &[(22001000 + u32::from(n) - 1, 1)])?;
            Ok(())
        }
        _ => Ok(()),
    }
}

// ---- Warp Key E (90000212, 90000832, 90000984, 90000986) ----------------------------------------------------------

const WARP_TITLE: &str = "Warp Key E";
/// The registered Warp Key E destinations: ';'-separated "map:x:y" entries in this character string var.
const WARP_KEY_POINTS: &str = "WarpKeyPoints";
/// Single-use key variants, taken in this order: normal, bound, free.
const SINGLE_KEYS: [u32; 3] = [16000300, 16000304, 16000303];

/// Warp Key E (90000212), items 16000300, 16000303 and 16000304: warps to a registered Warp Key E destination; uses
/// one key unless a rental is active.
pub const WARP_KEY_E: EventDef = event_def(90000212, "Script.S90000212", EventKind::Item, warp_key_e);
/// Warp Key E (30 Days) (90000832), item 16000307: starts a 30-day window of free warps.
pub const WARP_KEY_E_30D: EventDef = event_def(90000832, "Script.S90000212", EventKind::Item, warp_key_e_30d);
/// Warp Key E (1H) (90000984), item 16000308: starts a 1-hour window of free warps.
pub const WARP_KEY_E_1H: EventDef = event_def(90000984, "Script.S90000212", EventKind::Item, warp_key_e_1h);
/// Warp Key E pack (90000986), items 16000301, 16000302, 16000305 and 16000306: opens into 10 or 20 keys.
pub const WARP_KEY_E_PACK: EventDef = event_def(90000986, "Script.S90000212", EventKind::Item, warp_key_e_pack);

/// The registered points in stored order; malformed entries and repeated maps are skipped.
fn warp_key_points(raw: &str) -> Vec<(u32, u8, u8)> {
    let mut out: Vec<(u32, u8, u8)> = Vec::new();
    for entry in raw.split(';') {
        let f: Vec<&str> = entry.split(':').collect();
        if f.len() < 3 {
            continue;
        }
        if let (Ok(m), Ok(x), Ok(y)) = (f[0].parse(), f[1].parse(), f[2].parse())
            && !out.iter().any(|p| p.0 == m)
        {
            out.push((m, x, y));
        }
    }
    out
}

/// Warp Key E works in the Emil world only, never in a dungeon.
fn can_use_here(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    let map = ctx.pc_mut(|pc| pc.map_id)?;
    if ctx.with(|w, _| lumeris_map_core::content::dungeon::is_dungeon(w, map))? {
        ctx.say_t(131, "This item cannot be used in dungeons.", WARP_TITLE)?;
        return Ok(false);
    }
    if ctx.check_map_flag(map, MapFlags::DOMINION)? {
        ctx.say_t(131, "This item can only be used in the Emil world.", WARP_TITLE)?;
        return Ok(false);
    }
    Ok(true)
}

fn warp_key_e(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !can_use_here(ctx)? {
            return Ok(());
        }
        let dests = warp_key_points(&ctx.pc_mut(|pc| pc.c_str[WARP_KEY_POINTS].clone())?);
        if dests.is_empty() {
            return ctx.say_t(131, "You have no registered warp destinations.$RRegister one at a Magic Butterfly or Warrior of Resurrection first.", WARP_TITLE);
        }
        let mut opts = Vec::with_capacity(dests.len() + 1);
        for &(map, _, _) in &dests {
            let name = ctx.get_map_name(map)?;
            opts.push(if name.is_empty() { format!("Map {map}") } else { name });
        }
        opts.push("Cancel".into());
        let refs: Vec<&str> = opts.iter().map(String::as_str).collect();
        let choice = usize::from(ctx.select("Where to warp?", "", &refs).await?);
        if choice < 1 || choice > dests.len() {
            return Ok(());
        }
        let (map, x, y) = dests[choice - 1];
        // security: the map is checked again after the menu, since the PC can be moved while it is open
        if !can_use_here(ctx)? {
            return Ok(());
        }
        // a rental window gives free warps; otherwise one key is used
        if !ctx.is_warp_key_rental_active()? {
            let mut held = None;
            for id in SINGLE_KEYS {
                if ctx.count_item(id)? > 0 {
                    held = Some(id);
                    break;
                }
            }
            let Some(id) = held else {
                return ctx.say_t(131, "You have no Warp Key E.", WARP_TITLE);
            };
            ctx.take_item(id, 1)?;
        }
        ctx.show_effect(4023)?;
        ctx.warp(map, x, y)
    })
}

fn warp_key_e_30d(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.take_item(16000307, 1)?;
        ctx.give_warp_key_rental(16000307, 30 * 24 * 60)?;
        ctx.say_t(131, "Warp Key E (30 Days) is now active.$RYou can warp to your registered points freely for 30 days.", WARP_TITLE)
    })
}

fn warp_key_e_1h(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.take_item(16000308, 1)?;
        ctx.give_warp_key_rental(16000308, 60)?;
        ctx.say_t(131, "Warp Key E (1H) is now active.$RYou can warp to your registered points freely for 1 hour.", WARP_TITLE)
    })
}

fn warp_key_e_pack(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // pack item, key item, keys inside
        const PACKS: [(u32, u32, u16); 4] =
            [(16000301, 16000300, 10), (16000302, 16000300, 20), (16000305, 16000304, 10), (16000306, 16000304, 20)];
        let mut found = None;
        for p in PACKS {
            if ctx.count_item(p.0)? > 0 {
                found = Some(p);
                break;
            }
        }
        let Some((pack, key, n)) = found else { return Ok(()) };
        ctx.take_item(pack, 1)?;
        ctx.give_item(key, n, 0, 0)?;
        ctx.play_sound(2040, false, 100, 50)?;
        ctx.say_t(0, "Opened the pack — Warp Key E appeared!", WARP_TITLE)
    })
}

pub static EVENTS: &[EventDef] = &[
    MOTION_LEARNER_1,
    MOTION_LEARNER_2,
    MOTION_LEARNER_3,
    MOTION_LEARNER_4,
    MOTION_LEARNER_5,
    MOTION_LEARNER_6,
    MOTION_LEARNER_7,
    MOTION_LEARNER_8,
    MOTION_LEARNER_9,
    MOTION_LEARNER_10,
    EX_EMOTION,
    OUTPUT_FAME,
    BEGINNER_GUIDE,
    RESISTANCE_MERCENARY,
    DEM_AT121,
    DEM_KN82,
    DEM_NG62,
    DOMINION_WARRIOR,
    DOMINION_GIRL,
    SILENT_18001050,
    BIG_TEDDY,
    LOVING_TEDDY,
    LOVING_DEPUTI,
    WARP_KEY_E,
    WARP_KEY_E_30D,
    WARP_KEY_E_1H,
    WARP_KEY_E_PACK,
];
