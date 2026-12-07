//! Maimai Island (map 10059000): the South and West Army ruin survey representatives, the tavern clerk's save point
//! and the weapon and armor shop. Innsmouth Village (map 20004001): the Maos elder's dried-fish cure and the Maos
//! residents.

use futures::future::BoxFuture;
use lumeris_db::global::{PcJob, PcRace};
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::{Knights, Puppet_Fish, maimai, maimaidao};

// ---- Maimai Island: ruin survey representatives -----------------------------------------------------------------

pub const SOUTH_REP_ID: u32 = 11001265;
pub const WEST_REP_ID: u32 = 11001264;
pub const RUIN_KEY: u32 = 10022850;
pub const REPORT_EAST: u32 = 10021205;
pub const REPORT_WEST: u32 = 10021207;
pub const REPORT_SOUTH: u32 = 10021201;
pub const REPORT_NORTH: u32 = 10021203;
pub const RUIN_REPORT: u32 = 10020601;
pub const ARMY_UNIFORM: u32 = 60001807;
pub const GUNPOWDER_KEY: &str = "Maimai_Gunpowder";
pub const SOUTH_REPORTS_KEY: &str = "遺跡調査報告書_南軍";
pub const WEST_REPORTS_KEY: &str = "遺跡調査報告書_西軍";

const GUNPOWDER_INTRO: &str = "We are the Mixed Knight Order's$R;'Maimai Ruins Investigation Team'!$R;$PThis time, in order to investigate the Maimai Ruins,$R;the Mixed Knight Order jointly funded an investigation team.$R;To clarify the source of ancient civilization, its formation,$R;and its relationship with the Maimai Ruins,$R;we are conducting integrated research$R;combining archaeology and history...$R;";
const GUNPOWDER_ASK: &str = "Oh, ahem.$R;Maybe that was a bit too complicated for you?$R;$PAnyway, we're investigating$R;the inside of these ruins.$R;$RHowever, there's just one problem.$R;These ruins, you see!$R;...have no entrance.$R;$PThere's something resembling a door up top,$R;but it's melted shut$R;and we can't get inside.$R;$PSo, our investigation team$R;decided to blow up the thinnest looking wall,$R;but...$R;$RYou wouldn't happen to have any 'Black Gunpowder', would you?$R;$PWell...$R;We've already tried several times,$R;but the wall is harder than expected.$R;$RWe used up all the 'Black Gunpowder'$R;we brought with us.$R;$RIt's because the South Army cheaped out on the budget...$R;Grumble grumble...$R;$PAccording to the experts,$R;we'll need 100,000 units of 'Black Gunpowder' total.$R;$RIf everyone pitches in to gather it,$R;100,000 will be no problem at all!$R;$PThis is for the advancement of mankind.$R;Please cooperate willingly.$R;$RWe're counting on you!$R;";
const VETERANS: &str = "Right now, experienced veteran adventurers$R;are investigating the Maimai Ruins.$R;$RThe day the mysteries of these ruins are unraveled$R;is finally drawing near!$R;$PHmmm, indeed.$R;I'm overcome with emotion!$R;";
const JOIN_SURVEY: &str = "We are the Mixed Knight Order's$R;'Maimai Ruins Investigation Team'!$R;$RWe're currently investigating the inside of these ruins!$R;How about it?$R;Care to join the investigation?$R;";
const STRANGE_KEY: &str = "What's that strange key...?$R;$POho, picked it up deep inside the ruins, did you?$R;$RHmm, well, no matter.$R;Such a grimy key,$R;you can keep it.$R;$PMore importantly, did you find any weapons,$R;treasures, or anything like that?$R;$P...I see.$R;Nothing was found, huh...$R;$R...Hmm, could that photo$R;have been a complete fake?$R;$POh, no, never mind.$R;Forget I said anything.$R;$PListen here.$R;There's no way nothing can be found.$R;$RThere must be a warp somewhere$R;we haven't searched yet!$R;Start the investigation over from scratch!$R;";
const LEADING: &str = "Hmm, our investigation$R;is the furthest along right now!$R;$RWell done!$R;$RThis success has been recognized,$R;and we're getting funding!$R;$PThe funding will be used as your$R;living expenses on this island.$R;$RYou'll be able to use services like$R;warehouses at lower-than-usual rates!$R;";
const LOSING: &str = "Argh, we're losing to the other armies!$R;$RBecause our reports are so thin,$R;the other captains$R;have been mocking me!$R;";
const UNIFORM_REWARD: &str =
    "Hmm, you're really$R;putting in the effort.$R;$RThis is a reward from the commander.$R;Please accept it!$R;";

/// One report hand-in of the survey: the report item, its flag and the two dialog lines.
struct Unlock {
    item: u32,
    flag: maimai,
    handed: &'static str,
    reply: &'static str,
}

const UNLOCKS: [Unlock; 4] = [
    Unlock {
        item: REPORT_EAST,
        flag: maimai::UnlockedGreen,
        handed: "Handed over the 'Ruins Investigation Report - East'!$R;",
        reply: "Hmm, hmm.$R;It seems the mission was a success!$R;$RMr. Gadu has reported in too.$R;He was deep inside,$R;but said you delivered it well.$R;$PI'm so glad an excellent person like you$R;is cooperating with us!$R;$PNow, for your next mission,$R;the 'West-side Warp' of the ruins$R;is now operational.$R;$RNext, please investigate$R;inside the West-side Warp!$R;",
    },
    Unlock {
        item: REPORT_WEST,
        flag: maimai::UnlockedYellow,
        handed: "Handed over the 'Ruins Investigation Report - West'!$R;",
        reply: "Hmm, hmm.$R;It seems the mission was a success!$R;$RThe squad leader reported in too.$R;Said you're an exceptionally talented$R;and promising team member!$R;$PI'm so glad an excellent person like you$R;is cooperating with us!$R;$PNow, for your next mission,$R;the 'South-side Warp' of the ruins$R;is now operational.$R;$RNext, please investigate$R;inside the South-side Warp!$R;",
    },
    Unlock {
        item: REPORT_SOUTH,
        flag: maimai::UnlockedRed,
        handed: "Handed over the 'Ruins Investigation Report - South'!$R;",
        reply: "Hmm, hmm.$R;It seems the mission was a success!$R;$RThe squad leader reported in too.$R;Said you're 'unbelievable!$R;Miraculously strong!'$R;$PI'm so glad an excellent person like you$R;is cooperating with us!$R;$PNow, for your next mission,$R;the 'North-side Warp' of the ruins$R;is now operational.$R;$RNext, please investigate$R;inside the North-side Warp!$R;",
    },
    Unlock {
        item: REPORT_NORTH,
        flag: maimai::UnlockedBlue,
        handed: "Handed over the 'Ruins Investigation Report - North'!$R;",
        reply: "Hmm, ah... the report?$R;Just leave it there.$R;$P...Hmm, well.$R;We've now investigated all warps$R;to the east, west, south, and north...$R;$P...Our team's machinery expert says$R;$Rthere must be a hidden warp somewhere,$R;or so he insists.$R;$PHow about it, want to find the hidden warp$R;and investigate it?$R;",
    },
];

/// What differs between the army representatives.
struct Army {
    npc: u32,
    joined: Knights,
    recruit: &'static str,
    recruit_yes: &'static str,
    reports_key: &'static str,
    rivals: [&'static str; 4],
    reports_label: &'static str,
    uniform_flag: maimai,
    uniform_msg: &'static str,
    captain_npc: u32,
    captain: &'static str,
}

const SOUTH: Army = Army {
    npc: SOUTH_REP_ID,
    joined: Knights::JoinedSouthArmy,
    recruit: "You there, you!$R;$RIt seems you don't belong$R;to any army yet...$R;$RHow about it, why not join the South Army!?$R;$PJoin the South Army and$R;entering Iron South$R;becomes much easier.$R;Above all, our army is rich in iron!$R;$RIf you join the South Army,$R;you'll never have to worry about weapons or armor!$R;",
    recruit_yes: "Excellent, well said!$R;$PTo join the South Army,$R;you need to meet with the commander first.$R;$RThe commander is at the Knight Order Palace$R;on the south side of Acropolis.$R;$RNow, hurry along and meet with him!$R;",
    reports_key: SOUTH_REPORTS_KEY,
    rivals: [
        "遺跡調査報告書_東軍",
        "遺跡調査報告書_西軍",
        "遺跡調査報告書_北軍",
        "遺跡調査報告書_無軍",
    ],
    reports_label: "Reports submitted by our South Army:$R;",
    uniform_flag: maimai::GotSouthArmyUniform,
    uniform_msg: "Received the 'South Army Uniform'!$R;",
    // the closing line comes from the captain (11001266), not from the representative
    captain_npc: 11001266,
    captain: "I am the captain of the Maimai Ruins$R;Investigation Team, dispatched by the$R;Mixed Knight Order's South Army!$R;$RI have no business with members of other armies!$R;You're getting in the way of work, please leave.$R;",
};

const WEST: Army = Army {
    npc: WEST_REP_ID,
    joined: Knights::JoinedWestArmy,
    recruit: "You there, you!$R;$RIt seems you don't belong$R;to any army yet...$R;$RHow about it, why not join the West Army!?$R;$PJoin the West Army and$R;entering Morgan$R;becomes much easier.$R;And our army has plenty of fuel!$R;$RIf you join the West Army,$R;you'll never have to worry about fuel!$R;",
    recruit_yes: "Excellent, well said!$R;$PTo join the West Army,$R;you need to meet with the commander first.$R;$RThe commander is at the Knight Order Palace$R;on the west side of Acropolis.$R;$RNow, hurry along and meet with him!$R;",
    reports_key: WEST_REPORTS_KEY,
    rivals: [
        "遺跡調査報告書_東軍",
        "遺跡調査報告書_南軍",
        "遺跡調査報告書_北軍",
        "遺跡調査報告書_無軍",
    ],
    reports_label: "Reports submitted by our West Army:$R;",
    uniform_flag: maimai::GotWestArmyUniform,
    uniform_msg: "Received the 'West Army Uniform'!$R;",
    captain_npc: WEST_REP_ID,
    captain: "I am the captain of the Maimai Ruins$R;Investigation Team, dispatched by the$R;Mixed Knight Order's West Army!$R;$RI have no business with members of other armies!$R;You're getting in the way of work, please leave.$R;",
};

/// Survey Team South Rep (11001265), Maimai Island (map 10059000): gunpowder appeal, South Army recruiting, ruin
/// report hand-ins, quest counter and the report tally with the uniform reward.
pub const SOUTH_REP: EventDef = event_def(SOUTH_REP_ID, "Script.M10059100.S11001265", EventKind::Npc, south_rep);

/// Survey Team West Rep (11001264), Maimai Island (map 10059000): gunpowder appeal, West Army recruiting, ruin
/// report hand-ins, quest counter and the report tally with the uniform reward.
pub const WEST_REP: EventDef = event_def(WEST_REP_ID, "Script.M10059100.S11001264", EventKind::Npc, west_rep);

fn south_rep(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(survey_rep(ctx, &SOUTH))
}

fn west_rep(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(survey_rep(ctx, &WEST))
}

/// The GM level of the run's account (0 without an account).
fn gm_level(ctx: &mut ScriptCtx) -> Result<u8, ScriptError> {
    ctx.with(|w, h| {
        h.sid
            .and_then(|s| w.session(s).ok())
            .and_then(|s| s.account.as_ref())
            .map_or(0, |a| a.gm_level)
    })
}

async fn survey_rep(ctx: &mut ScriptCtx, army: &'static Army) -> ScriptResult {
    let npc = army.npc;
    ctx.navigate_cancel()?;
    if ctx.sint(GUNPOWDER_KEY)? < 100000 {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(maimai::LearnedBlackPowder))? {
            ctx.navigate(83, 139)?;
            return ctx.say_npc(
                npc,
                131,
                "Please give the 'Black Gunpowder'$R;to the gunner over there!$R;",
            );
        }
        ctx.say_npc(npc, 131, GUNPOWDER_INTRO)?;
        if ctx.select("What will you do?", "", &["Ignore", "Listen"]).await? == 2 {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(maimai::LearnedBlackPowder, true))?;
            ctx.say_npc(npc, 131, GUNPOWDER_ASK)?;
        }
        return Ok(());
    }
    let (joined_order, joined_army, level) = ctx.pc_mut(|pc| {
        (
            pc.c_mask.test_flag(Knights::JoinedOrder),
            pc.c_mask.test_flag(army.joined),
            pc.level(),
        )
    })?;
    if !joined_order {
        ctx.say_npc(npc, 131, army.recruit)?;
        match ctx
            .select("What will you do?", "", &["No thanks", "Yes, please!"])
            .await?
        {
            1 => ctx.say_npc(npc, 131, "Really?$R;What a shame...$R;")?,
            2 => ctx.say_npc(npc, 131, army.recruit_yes)?,
            _ => {}
        }
        return Ok(());
    }
    if joined_army {
        if level < 69 {
            return ctx.say_npc(npc, 131, VETERANS);
        }
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(maimai::HeardRuinExplanation))? {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(maimai::HeardRuinExplanation, true))?;
            ctx.say_npc(npc, 131, JOIN_SURVEY)?;
        } else {
            hand_in_unlock(ctx, npc).await?;
        }
        let pick = ctx
            .select(
                "What will you do?",
                "",
                &[
                    "Do Nothing",
                    "Quest Counter",
                    "Submit Ruins Investigation Report",
                    "Check submission count",
                ],
            )
            .await?;
        match pick {
            2 => ctx.handle_quest(32).await?,
            3 => {
                if gm_level(ctx)? >= 100 {
                    return report_admin(ctx, army).await;
                }
                if submit_reports(ctx, army)? {
                    return Ok(());
                }
            }
            4 if tally(ctx, army)? => return Ok(()),
            _ => {}
        }
    }
    ctx.say_npc(army.captain_npc, 131, army.captain)
}

/// The greeting, then at most one hand-over: the ruin key (kept) or the first report not yet handed over.
async fn hand_in_unlock(ctx: &mut ScriptCtx, npc: u32) -> ScriptResult {
    let name = ctx.pc_mut(|pc| pc.name.clone())?;
    ctx.say_npc(npc, 131, &format!("Ohhh, if it isn't {name}!$R;"))?;
    if !ctx.pc_mut(|pc| pc.c_mask.test_flag(maimai::GotKey))? && ctx.count_item(RUIN_KEY)? >= 1 {
        ctx.pc_mut(|pc| pc.c_mask.set_flag(maimai::GotKey, true))?;
        return ctx.say_npc(npc, 131, STRANGE_KEY);
    }
    for u in &UNLOCKS {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(u.flag))? && ctx.count_item(u.item)? >= 1 {
            ctx.take_item(u.item, 1)?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(u.flag, true))?;
            ctx.play_sound(2040, false, 100, 50)?;
            ctx.say_npc(0, 131, u.handed)?;
            return ctx.say_npc(npc, 131, u.reply);
        }
    }
    Ok(())
}

/// Hands in every ruin report of the first stack and adds them to the army's tally; the uniform goes out once at
/// fame 100 and a tally of 100000. True when the uniform was given (the dialog ends there).
fn submit_reports(ctx: &mut ScriptCtx, army: &Army) -> Result<bool, ScriptError> {
    // the count is the first stack, cut to 16 bits
    let temp = ctx.count_item(RUIN_REPORT)? as u16;
    if temp < 1 {
        return Ok(false);
    }
    ctx.take_item(RUIN_REPORT, temp)?;
    let total = ctx.sint(army.reports_key)?.wrapping_add(i32::from(temp));
    ctx.set_sint(army.reports_key, total)?;
    ctx.say_npc(0, 131, &format!("Submitted$R;{temp} 'Ruins Investigation Reports'!$R;"))?;
    let eligible = ctx.pc_mut(|pc| !pc.c_mask.test_flag(army.uniform_flag) && pc.fame() > 99)?
        && total > 99999
        && ctx.check_inventory(ARMY_UNIFORM, 1)?;
    if !eligible {
        return Ok(false);
    }
    // gift: once per character, guarded by the uniform flag set on the next line
    ctx.give_item(ARMY_UNIFORM, 1, 0, 0)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(army.uniform_flag, true))?;
    ctx.say_npc(army.npc, 131, UNIFORM_REWARD)?;
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.say_npc(0, 131, army.uniform_msg)?;
    Ok(true)
}

/// Shows the army's tally; true when it leads at least one rival (the dialog ends there).
fn tally(ctx: &mut ScriptCtx, army: &Army) -> Result<bool, ScriptError> {
    let own = ctx.sint(army.reports_key)?;
    ctx.say_npc(army.npc, 131, &format!("{}{own}!$R;", army.reports_label))?;
    let mut leads = false;
    for k in army.rivals {
        leads |= own > ctx.sint(k)?;
    }
    if leads {
        ctx.say_npc(army.npc, 131, LEADING)?;
        return Ok(true);
    }
    ctx.say_npc(army.npc, 131, LOSING)?;
    Ok(false)
}

/// GM menu: raise, lower or show the army's tally. Bad numbers end the script with an error.
async fn report_admin(ctx: &mut ScriptCtx, army: &Army) -> ScriptResult {
    // input type 3: the item code box
    const ITEM_CODE: i32 = 3;
    let pick = ctx
        .select(
            "Admin privileges",
            "",
            &[
                "Do Nothing",
                "Increase report count",
                "Decrease report count",
                "Check report count",
            ],
        )
        .await?;
    match pick {
        2 => {
            let n = parse(&ctx.input_box("Enter amount to increase", ITEM_CODE).await?)?;
            let v = ctx.sint(army.reports_key)?.wrapping_add(n);
            ctx.set_sint(army.reports_key, v)?;
            ctx.say_npc(0, 131, &format!("Increased 'Investigation Report' by$R;{n}.$R;"))?;
        }
        3 => {
            let n = parse(&ctx.input_box("Enter amount to decrease", ITEM_CODE).await?)?;
            let v = ctx.sint(army.reports_key)?;
            if v >= n {
                ctx.set_sint(army.reports_key, v.wrapping_sub(n))?;
            }
            ctx.say_npc(0, 131, &format!("Decreased 'Investigation Report' by$R;{n}.$R;"))?;
        }
        4 => {
            tally(ctx, army)?;
        }
        _ => {}
    }
    Ok(())
}

fn parse(s: &str) -> Result<i32, ScriptError> {
    s.trim().parse().map_err(|_| ScriptError::Msg("not a number".into()))
}

// ---- Maimai Island: Tavern Clerk (11001273) ---------------------------------------------------------------------

/// Tavern Clerk (11001273), Maimai Island (map 10059000): greets newcomers and sets the save point.
pub const TAVERN_CLERK: EventDef = event_def(11001273, "Script.M10059100.S11001273", EventKind::Npc, tavern_clerk);

fn tavern_clerk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (first, novice_talk, job, save_map) = ctx.pc_mut(|pc| {
            (
                pc.c_mask.test_flag(maimaidao::ClerkFirstTalk),
                pc.c_mask.test_flag(maimaidao::NoviceTalk),
                pc.job,
                pc.save_map,
            )
        })?;
        if !first {
            ctx.say(131, "Welcome to Maimai Island!$R;You've come a long way, must be tired.$R;$RI'm a Resurrection Warrior.$R;If you fall in battle during your adventures,$R;I'll bring you back here to Maimai Island.$R;$PIf you'd rather respawn somewhere else,$R;ask another Resurrection Warrior.$R;$RThere are plenty of us around.$R;We all dress like this, so we're easy to spot.$R;")?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(maimaidao::ClerkFirstTalk, true))?;
        } else if job > PcJob::NOVICE && !novice_talk {
            ctx.say(131, "Changed jobs, did you?$R;Now you're a real adventurer.$R;$RYou can't keep falling like before.$R;An adventurer without good judgment won't be trusted.$R;")?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(maimaidao::NoviceTalk, true))?;
        }
        let place = ctx.get_map_name(save_map)?;
        ctx.say(131, &format!("Your current save point is$R;{place}!$R;"))?;
        if ctx
            .select("Set your save point here?", "", &["No change", "Save here"])
            .await?
            == 2
        {
            ctx.set_home_point(10059000, 98, 54)?;
            ctx.say_npc(0, 131, "Save point set to$R;'Maimai Island'!$R;")?;
        }
        Ok(())
    })
}

// ---- Maimai Island: Weapon & Armor Shop (11001271) --------------------------------------------------------------

/// Weapon & Armor Shop (11001271), Maimai Island (map 10059000): buy and sell.
pub const WEAPON_ARMOR_SHOP: EventDef = event_def(
    11001271,
    "Script.M10059100.S11001271",
    EventKind::Npc,
    weapon_armor_shop,
);

fn weapon_armor_shop(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx
            .select("What do you need?", "", &["Buy", "Sell", "Do Nothing"])
            .await?
        {
            1 => ctx.open_shop_buy(209).await,
            2 => ctx.open_shop_sell(209).await,
            _ => Ok(()),
        }
    })
}

// ---- Innsmouth Village: Maos ------------------------------------------------------------------------------------

pub const MAOS_ELDER_ID: u32 = 11000139;
pub const DRIED_FISH: u32 = 10007400;
pub const DRIED_FISHMAN: u32 = 10007450;
pub const THUNDERFISH_SWEAT: u32 = 10008600;
pub const SALMON: u32 = 10007250;
pub const FISHMAN_PUPPET: u32 = 10019400;

/// A roll over a one-value range: it always returns 1, so the first branch always runs.
fn roll(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    Ok(ctx.random(1, 1)? == 1)
}

/// Maos Chancellor (11000148), Innsmouth Village (map 20004001): talks about the Fishmen.
pub const MAOS_CHANCELLOR: EventDef =
    event_def(11000148, "Script.M20004001.S11000148", EventKind::Npc, maos_chancellor);

fn maos_chancellor(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if roll(ctx)? {
            ctx.say(131, "This is a Fishman gathering place$R;$RYou just haven't discovered it yet$R;There are many places like this elsewhere too!$R;$PIt's no use searching$R;Without someone's permission$R;you'll never find them$R;")?;
        }
        ctx.say(131, "If a Fishman lacks water$R;they can't move$R;$RBut they won't die$R;They just wait quietly for someone to help$R;")
    })
}

/// Maos Elder (11000139), Innsmouth Village (map 20004001): turns dried fish back into a Fishman (Thunderfish Sweat)
/// or a salmon, then hands out the Fishman puppet once.
pub const MAOS_ELDER: EventDef = event_def(MAOS_ELDER_ID, "Script.M20004001.S11000139", EventKind::Npc, maos_elder);

fn maos_elder(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(Puppet_Fish::GotOmas))? {
            ctx.say(131, "Hehe, got the 'Thunderfish Sweat'$R;Still not satisfied?$R;$RThen let me send this little friend along on your journey.$R;")?;
            if ctx.check_inventory(FISHMAN_PUPPET, 1)? {
                // gift: once, guarded by the flag cleared below in the same step
                ctx.give_item(FISHMAN_PUPPET, 1, 0, 0)?;
                ctx.play_sound(4006, false, 100, 50)?;
                ctx.say_npc(0, 131, "Got the 'Animated Fishman Puppet'$R;")?;
                ctx.say(131, "It's a bit weak against fire,$R;but it can still help you out.$R;$RPlease take good care of it.$R;")?;
                return ctx.pc_mut(|pc| pc.c_mask.set_flag(Puppet_Fish::GotOmas, false));
            }
            return ctx.say(131, "Your bag is too full. Please tidy it up.$R;");
        }
        if ctx.count_item(DRIED_FISH)? >= 1 || ctx.count_item(DRIED_FISHMAN)? >= 1 {
            return restore_fish(ctx);
        }
        ctx.say(131, "I am the Elder of the Fishmen$R;")
    })
}

/// The cure: a dried Fishman becomes a Fishman (reward Thunderfish Sweat), otherwise the dried fish is a salmon.
fn restore_fish(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say(
        131,
        "Huh? 'Dried Fish'?$R;$RLet me change you back to your original form$R;",
    )?;
    ctx.fade(1, 0)?;
    ctx.wait(1000)?;
    ctx.play_sound(3040, false, 100, 50)?;
    ctx.wait(4000)?;
    ctx.fade(0, 0)?;
    if ctx.count_item(DRIED_FISHMAN)? >= 1 {
        ctx.say_npc(0, 131, "The 'Dried Fish' turned into a Fishman$R;")?;
        ctx.take_item(DRIED_FISHMAN, 1)?;
        ctx.say(131, "Ah, back to the original form.$R;Without clothes,$R;probably embarrassed, hiding in the back.$R;$RAt an age that knows shame, eh.$R;$PThank you so much.$R;Giving you a thank-you gift seems a bit...$R;but I still want to send you something good!$R;")?;
        ctx.play_sound(2040, false, 100, 50)?;
        ctx.say_npc(0, 131, "Got the 'Thunderfish Sweat'.$R;")?;
        ctx.give_item(THUNDERFISH_SWEAT, 1, 0, 0)?;
        return ctx.pc_mut(|pc| pc.c_mask.set_flag(Puppet_Fish::GotOmas, true));
    }
    ctx.say_npc(0, 131, "The 'Dried Fish' turned into a 'Salmon'.$R;")?;
    ctx.say(
        131,
        "Hmm, looking carefully$R;it seems to be an ordinary 'Salmon'$R;$RThey look alike, must've been mistaken$R;",
    )?;
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.say_npc(0, 131, "Got 'Salmon'$R;")?;
    ctx.take_item(DRIED_FISH, 1)?;
    ctx.give_item(SALMON, 1, 0, 0)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Puppet_Fish::HelpedMaosElder, true))
}

/// Maos Resident (11000140), Innsmouth Village (map 20004001): points to the elder.
pub const MAOS_RESIDENT_140: EventDef = event_def(
    11000140,
    "Script.M20004001.S11000140",
    EventKind::Npc,
    maos_resident_140,
);

fn maos_resident_140(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if roll(ctx)? {
            ctx.say(
                131,
                "This is a Fishman gathering place$R;$RIt's a closed-off space no one knows about.$R;",
            )?;
        }
        ctx.say(
            131,
            "Looking for the Elder?$R;$RHe's inside. What business do you have with him?$R;",
        )
    })
}

/// Maos Resident (11000141), Innsmouth Village (map 20004001): greets the PC by race.
pub const MAOS_RESIDENT_141: EventDef = event_def(
    11000141,
    "Script.M20004001.S11000141",
    EventKind::Npc,
    maos_resident_141,
);

fn maos_resident_141(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if roll(ctx)? {
            ctx.say(
                131,
                "Issss$R;$P......$R;$PSaying 'Maouss'$R;is how Fishmen greet each other$R;",
            )?;
        }
        ctx.say(131, "Oh,$R;a human!$R;")?;
        match ctx.pc_mut(|pc| pc.race)? {
            PcRace::Titania => ctx.say(131, "What? Not a human?$R;A Titania?$R;Oh!$R;So you're a Titania!!$R;"),
            PcRace::Dominion => ctx.say(
                131,
                "What? Not a human?$R;A Dominion?$R;$POh!$R;So you're a Dominion!!$R;",
            ),
            _ => Ok(()),
        }
    })
}

/// Maos Resident (11000142), Innsmouth Village (map 20004001): misses Voltaire.
pub const MAOS_RESIDENT_142: EventDef = event_def(
    11000142,
    "Script.M20004001.S11000142",
    EventKind::Npc,
    maos_resident_142,
);

fn maos_resident_142(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if roll(ctx)? {
            ctx.say(
                131,
                "......$R;$RI'm not in a good mood right now$R;This guy looks pretty excited$R;",
            )?;
        }
        ctx.say(131, "Voltaire$R;is our hometown$R;$RI really want to go back...$R;")
    })
}

/// Maos Resident (11000143), Innsmouth Village (map 20004001): talks about the Flying Fish.
pub const MAOS_RESIDENT_143: EventDef = event_def(
    11000143,
    "Script.M20004001.S11000143",
    EventKind::Npc,
    maos_resident_143,
);

fn maos_resident_143(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if roll(ctx)? {
            ctx.say(131, "Flying Fish!$R;They're our idols$R;$RThey're really beautiful!$R;")?;
        }
        ctx.say(
            131,
            "The Flying Fish here are very quiet$R;$RYou mustn't disturb them$R;",
        )
    })
}

/// Maos Resident (11000144), Innsmouth Village (map 20004001): talks about the plaza.
pub const MAOS_RESIDENT_144: EventDef = event_def(
    11000144,
    "Script.M20004001.S11000144",
    EventKind::Npc,
    maos_resident_144,
);

fn maos_resident_144(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if roll(ctx)? {
            ctx.say(131, "This is everyone's plaza$R;The Elder is inside too$R;")?;
        }
        ctx.say(131, "Lately, our companions have all gone off adventuring.$R;The gathering place's population has shrunk$R;$RI hope you'll tell our companions to come visit more often$R;")
    })
}

/// Maos Resident (11000145), Innsmouth Village (map 20004001): the arm-measuring trio.
pub const MAOS_RESIDENT_145: EventDef = event_def(11000145, "Script.M20004001.S11000145", EventKind::Npc, muscle_trio);

/// Maos Resident (11000146), Innsmouth Village (map 20004001): the arm-measuring trio.
pub const MAOS_RESIDENT_146: EventDef = event_def(11000146, "Script.M20004001.S11000146", EventKind::Npc, muscle_trio);

/// Maos Resident (11000147), Innsmouth Village (map 20004001): the arm-measuring trio.
pub const MAOS_RESIDENT_147: EventDef = event_def(11000147, "Script.M20004001.S11000147", EventKind::Npc, muscle_trio);

const TRIO_A: u32 = 11000145;
const TRIO_B: u32 = 11000146;
const TRIO_C: u32 = 11000147;

/// The trio's talk; the same for each of the three.
fn muscle_trio(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if roll(ctx)? {
            ctx.say_npc(TRIO_A, 131, "How do my muscles look?$R;")?;
            ctx.say_npc(TRIO_B, 131, "You want to be famous for your muscles?$R;")?;
            return ctx.say_npc(TRIO_C, 131, "Hahahahahaha!$R;");
        }
        ctx.say_npc(TRIO_A, 131, "We're measuring$R;each other's arm thickness.$R;")?;
        ctx.say_npc(TRIO_B, 131, "Want to measure yours too?$R;")?;
        ctx.say_npc(TRIO_C, 131, "Hahaha!$R;")?;
        if ctx
            .select("Want to keep listening to the story?", "", &["Listen", "Don't listen"])
            .await?
            == 1
        {
            ctx.say_npc(TRIO_A, 131, "48!$R;")?;
            ctx.say_npc(TRIO_B, 131, "42.5!$R;")?;
            ctx.say_npc(TRIO_C, 131, "51!$R;")?;
            ctx.say_npc(TRIO_A, 131, "Did you say 51?$R;")?;
            ctx.say_npc(TRIO_B, 131, "Really?$R;")?;
            ctx.say_npc(TRIO_C, 131, "Hahaha!$R;")?;
            ctx.say_npc(TRIO_A, 131, "How do you get that buff?$R;")?;
            ctx.say_npc(TRIO_B, 131, "Teach me!$R;")?;
            ctx.say_npc(TRIO_C, 131, "Eat eggs every day.$R;That's about all it takes$R;")?;
            ctx.say_npc(TRIO_A, 131, "That's it?$R;")?;
            ctx.say_npc(TRIO_B, 131, "So the method's that simple$R;")?;
            ctx.say_npc(
                TRIO_C,
                131,
                "Boohoohoo~$R;I can have strong muscles too,$RI'm so moved I could cry$R;",
            )?;
        }
        Ok(())
    })
}

pub static EVENTS: &[EventDef] = &[
    SOUTH_REP,
    WEST_REP,
    TAVERN_CLERK,
    WEAPON_ARMOR_SHOP,
    MAOS_CHANCELLOR,
    MAOS_ELDER,
    MAOS_RESIDENT_140,
    MAOS_RESIDENT_141,
    MAOS_RESIDENT_142,
    MAOS_RESIDENT_143,
    MAOS_RESIDENT_144,
    MAOS_RESIDENT_145,
    MAOS_RESIDENT_146,
    MAOS_RESIDENT_147,
];
