//! Maimai Island pilgrim camp: the flying garden usher to Tonka, the Forest Guild guide, the grocery, pharmacy and
//! guild merchant, the ruins surveyor, the gunner and fortune teller, and the East and North Army survey team reps.

use futures::future::BoxFuture;
use lumeris_db::item::WarehousePlace;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::{Knights, maimai};

// ---- Maimai Island: Flying Garden Usher (11001261) ----------------------------------------------------------------

const TONKA_MAP: u32 = 10062000;

/// Flying Garden Usher (11001261), Maimai Island (map 10059000): flies the PC to Tonka Island for 200 gold, or on a
/// special seat for holders of skill 706.
pub const FLYING_GARDEN_USHER: EventDef =
    event_def(11001261, "Script.M10059100.S11001261", EventKind::Npc, flying_garden_usher);

fn flying_garden_usher(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc(11001261, 131, "Departing for Tonka Island shortly.$R;")?;
        let (vip, name) =
            ctx.pc_mut(|pc| (pc.skills2.contains_key(&706) || pc.skills_reserve.contains_key(&706), pc.name.clone()))?;
        if vip {
            ctx.say_npc(11001261, 131, &format!("You're {name}, right?$R;The Merchant Guild asked me$R;to give you special treatment.$R;$RWe have a special seat$R;reserved for you.$R;"))?;
            if ctx.select("What will you do?", "", &["Don't board", "Board"]).await? == 2 {
                usher_depart(ctx)?;
            }
            // intentional: the paid menu still follows the special seat
        }
        if ctx.select("What will you do?", "", &["Don't board", "Board (200 Gold)"]).await? != 2 {
            return Ok(());
        }
        let paid = ctx.pc_mut(|pc| {
            if pc.gold() <= 199 {
                return false;
            }
            pc.set_gold(pc.gold() - 200);
            true
        })?;
        if !paid {
            ctx.play_sound(2041, false, 100, 50)?;
            return ctx.say_npc(0, 131, "Not enough money.$R;");
        }
        ctx.play_sound(2040, false, 100, 50)?;
        ctx.say_npc(0, 131, "Paid 200 Gold.$R;")?;
        ctx.say_npc(11001261, 131, "All right, this way to the Flying Garden.$R;")?;
        usher_depart(ctx)
    })
}

/// The departure: sounds, the take-off effect, then the warp to Tonka Island.
fn usher_depart(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.play_sound(2426, false, 100, 50)?;
    ctx.say_npc(0, 131, "Now departing for Tonka Island!$R;")?;
    ctx.play_sound(2438, false, 100, 50)?;
    ctx.show_effect_at(95, 147, 8066)?;
    ctx.wait(2000)?;
    ctx.warp(TONKA_MAP, 198, 48)
}

// ---- Maimai Island: Forest Guild Member (11001269) ----------------------------------------------------------------

/// Forest Guild Member (11001269), Maimai Island (map 10059000): explains the island and points the way.
pub const FOREST_GUILD_MEMBER: EventDef =
    event_def(11001269, "Script.M10059100.S11001269", EventKind::Npc, forest_guild_member);

fn forest_guild_member(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.navigate_cancel()?;
        ctx.say_npc(11001269, 131, "I'm a member of the Forest Guild,$R;the ones who protect this 'Baobab Forest'.$R;$RIf you'd like, I can show you around the island!$R;")?;
        let opts = ["About this island", "Pilgrim's Camp", "Forest Guild", "Maimai Ruins Investigation Team", "Nothing in particular"];
        match ctx.select("What do you want to know?", "", &opts).await? {
            1 => ctx.say_npc(11001269, 131, "This island sits roughly to the east-southeast$R;of the Acronia continent.$R;It's a tiny, isolated little island.$R;$PBaobab trees cover the whole place,$R;and the standout feature is the Maimai Ruins,$R;said to date from the Machine Age.$R;$PThis area happens to be the camping ground$R;for folks who come to worship at the ruins.$R;$RThese days, the investigation team$R;studying the ruins also has a camp here.$R;$PDeeper in the forest is the 'Forest Guild'$R;that I belong to.$R;$RWell, it's just a little mountain hut, really.$R;$PFurther in is some kind of 'Environmental$R;Protection Zone' or whatever.$R;$RThe Tonka Army guards it,$R;and civilians aren't allowed in.$R;Better not get too close.$R;"),
            2 => {
                ctx.say_npc(11001269, 131, "The Pilgrim's Camp basically refers$R;to this whole area,$R;$Rbut strictly speaking, the main part is$R;on the north side of the ruins.$R;$PYou'll find the Resurrection Warrior, the Guild Merchant,$R;$Rthe Pharmacy, the Weapon Shop, and the Grocery Store$R;and other small shops there.$R;$RYou can rest freely inside the tents,$R;but there are tons of mosquitoes,$R;so don't expect a good night's sleep!$R;")?;
                ctx.navigate(102, 48)
            }
            3 => ctx.say_npc(11001269, 131, "The Forest Guild is up that way.$R;$RFollow the path and you'll see signs.$R;Just follow them.$R;$RTry not to disturb nature, please.$R;"),
            4 => {
                ctx.say_npc(11001269, 131, "You can probably see it from here.$R;It's the tents on the south side of the ruins.$R;$PUntil recently, this was$R;such a quiet little island...$R;$RBut then, out of nowhere, the Acronia Mixed Knight Order$R;showed up to investigate the Maimai Ruins$R;and brought a whole crowd of people$R;with them.$R;$PI don't see what they could possibly gain$R;from poking around these old ruins!$R;$RThey said they're recruiting members$R;for the investigation team.$R;")?;
                ctx.navigate(65, 119)
            }
            _ => Ok(()),
        }
    })
}

// ---- Maimai Island: shops ------------------------------------------------------------------------------------------

/// Grocery Store (11001270), Maimai Island (map 10059000): shop 17 and food synthesis (skill 2040 level 5).
pub const GROCERY_STORE: EventDef = event_def(11001270, "Script.M10059100.S11001270", EventKind::Npc, grocery_store);

fn grocery_store(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx.select("Well well, welcome!", "", &["Buy", "Sell", "Order Food", "Do Nothing"]).await? {
            1 => ctx.open_shop_buy(17).await,
            2 => ctx.open_shop_sell(17).await,
            3 => ctx.synthese(2040, 5, false).await,
            _ => Ok(()),
        }
    })
}

/// Guild Merchant (11000069), Maimai Island (map 10059000): shop 1003, the bank and the Maimai Camp warehouse for 100
/// gold.
pub const GUILD_MERCHANT: EventDef = event_def(11000069, "Script.M10059100.S11000069", EventKind::Npc, guild_merchant);

fn guild_merchant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let opts = ["Buy", "Sell", "Deposit at bank", "Withdraw from bank", "Use Warehouse (100)", "Do Nothing"];
        match ctx.select("What would you like to do?", "", &opts).await? {
            1 => ctx.open_shop_buy(1003).await,
            2 => ctx.open_shop_sell(1003).await,
            3 => ctx.bank(true).await,
            4 => ctx.bank(false).await,
            5 => {
                let paid = ctx.pc_mut(|pc| {
                    if pc.gold() < 100 {
                        return false;
                    }
                    pc.set_gold(pc.gold() - 100);
                    true
                })?;
                if paid {
                    ctx.open_ware_house(WarehousePlace::MaimaiCamp).await
                } else {
                    ctx.say_t(131, "Not enough money!$R;", "Guild Merchant")
                }
            }
            _ => Ok(()),
        }
    })
}

/// Pharmacy (11001272), Maimai Island (map 10059000): shop 294.
pub const PHARMACY: EventDef = event_def(11001272, "Script.M10059100.S11001272", EventKind::Npc, pharmacy);

fn pharmacy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx.select("Come on in!", "", &["Buy", "Sell", "Do Nothing"]).await? {
            1 => ctx.open_shop_buy(294).await,
            2 => ctx.open_shop_sell(294).await,
            _ => Ok(()),
        }
    })
}

// ---- Maimai Island: Pilgrim Fortune Teller (11001260) -------------------------------------------------------------

/// Pilgrim Fortune Teller (11001260), Maimai Island (map 10059000): has nothing to say.
pub const PILGRIM_FORTUNE_TELLER: EventDef =
    event_def(11001260, "Script.M10059100.S11001260", EventKind::Npc, silent);

fn silent(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { Ok(()) })
}

// ---- Maimai Island: Ruins Surveyor (11001276) ---------------------------------------------------------------------

/// Ruins Surveyor (11001276), Maimai Island (map 10059000): warns about the ruins.
pub const RUINS_SURVEYOR: EventDef = event_def(11001276, "Script.M10059100.S11001276", EventKind::Npc, ruins_surveyor);

fn ruins_surveyor(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc(11001276, 131, "It's very dangerous inside these ruins!$R;Make sure you're well prepared.$R;")
    })
}

// ---- Maimai Island: survey team reps (11001263, 11001266) ---------------------------------------------------------

/// Server counter of the Black Gunpowder gathered for blasting the ruins wall.
const GUNPOWDER_KEY: &str = "Maimai_Gunpowder";
/// The Ruins Investigation Report handed in for the army tallies.
pub const RUINS_REPORT: u32 = 10020601;
/// The strange key found deep inside the ruins.
pub const RUINS_KEY: u32 = 10022850;
/// The unlock reports, in the order the reps ask for them: green (east), yellow (west), red (south), blue (north).
pub const REPORT_EAST: u32 = 10021205;
pub const REPORT_WEST: u32 = 10021207;
pub const REPORT_SOUTH: u32 = 10021201;
pub const REPORT_NORTH: u32 = 10021203;
pub const EAST_UNIFORM: u32 = 60001805;
pub const NORTH_UNIFORM: u32 = 60001807;
pub const EAST_TALLY: &str = "遺跡調査報告書_東軍";
pub const NORTH_TALLY: &str = "遺跡調査報告書_北軍";

/// What differs between the army reps.
struct Rep {
    npc: u32,
    /// The Black Gunpowder request after "Listen".
    gunpowder: &'static str,
    /// The pitch to a PC outside every army.
    recruit: &'static str,
    /// The answer to "Yes, please!".
    join: &'static str,
    army: Knights,
    /// "East" or "North", as the tally line names the army.
    army_name: &'static str,
    tally: &'static str,
    /// The tallies of the other armies (and the unaffiliated one).
    others: [&'static str; 4],
    uniform_flag: maimai,
    uniform: u32,
    uniform_text: &'static str,
    /// The line for members of other armies.
    captain: &'static str,
    /// intentional: the North rep also says `captain` after a menu that does not end the talk.
    captain_after_menu: bool,
}

const EAST_REP_DATA: Rep = Rep {
    npc: 11001263,
    gunpowder: "Oh, ahem.$R;Maybe that was a bit too complicated for you?$R;$RWell, reasons aside,$R;we've been tasked with investigating$R;the inside of these ruins.$R;$PThere's just one problem though.$R;These ruins, you see!$R;$R...have no entrance.$R;$PThere's something resembling a door up top,$R;but it's melted shut$R;and we can't get inside.$R;$PSo, our investigation team$R;decided to blow up the thinnest looking wall,$R;but...$R;$PYou wouldn't happen to have any 'Black Gunpowder', would you?$R;$PWell...$R;We've already tried several times,$R;but the wall is harder than expected.$R;$RWe used up all the 'Black Gunpowder'$R;we brought with us.$R;$PIt's because the South Army cheaped out on the budget...$R;Grumble grumble...$R;$PAccording to the experts,$R;we'll need 100,000 units of 'Black Gunpowder' total.$R;$RIf everyone pitches in to gather it,$R;100,000 will be no problem at all!$R;$PThis is for the advancement of mankind.$R;Please cooperate willingly.$R;$RWe're counting on you!$R;",
    recruit: "You there, you!$R;$RIt seems you don't belong$R;to any army yet...$R;$RHow about it, why not join the East Army!?$R;$PJoin the East Army and$R;entering Far East$R;becomes much easier.$R;And our army has plenty of food!$R;$RIf you join the East Army,$R;you'll never have to worry about food!$R;",
    join: "Excellent, well said!$R;$PTo join the East Army,$R;you need to meet with the commander first.$R;$RThe commander is at the Knight Order Palace$R;on the east side of Acropolis.$R;$RNow, hurry along and meet with him!$R;",
    army: Knights::JoinedEastArmy,
    army_name: "East",
    tally: EAST_TALLY,
    others: ["遺跡調査報告書_西軍", "遺跡調査報告書_南軍", NORTH_TALLY, "遺跡調査報告書_無軍"],
    uniform_flag: maimai::GotEastArmyUniform,
    uniform: EAST_UNIFORM,
    uniform_text: "Received the 'East Army Uniform'!$R;",
    captain: "I am the captain of the Maimai Ruins$R;Investigation Team, dispatched by the$R;Mixed Knight Order's East Army!$R;$RI have no business with members of other armies!$R;You're getting in the way of work, please leave.$R;",
    captain_after_menu: false,
};

const NORTH_REP_DATA: Rep = Rep {
    npc: 11001266,
    gunpowder: "Oh, ahem.$R;Maybe that was a bit too complicated for you?$R;$PAnyway, we're investigating$R;the inside of these ruins.$R;$RHowever, there's just one problem.$R;These ruins, you see!$R;...have no entrance.$R;$PThere's something resembling a door up top,$R;but it's melted shut$R;and we can't get inside.$R;$PSo, our investigation team$R;decided to blow up the thinnest looking wall,$R;but...$R;$RYou wouldn't happen to have any 'Black Gunpowder', would you?$R;$PWell...$R;We've already tried several times,$R;but the wall is harder than expected.$R;$RWe used up all the 'Black Gunpowder'$R;we brought with us.$R;$RIt's because the South Army cheaped out on the budget...$R;Grumble grumble...$R;$PAccording to the experts,$R;we'll need 100,000 units of 'Black Gunpowder' total.$R;$RIf everyone pitches in to gather it,$R;100,000 will be no problem at all!$R;$PThis is for the advancement of mankind.$R;Please cooperate willingly.$R;$RWe're counting on you!$R;",
    recruit: "You there, you!$R;$RIt seems you don't belong$R;to any army yet...$R;$RHow about it, why not join the North Army!?$R;$PJoin the North Army and$R;entering Northern$R;becomes much easier.$R;Above all, our army has the most beautiful scenery!$R;$RIf you join the North Army,$R;you'll never be short of date spots!$R;",
    join: "Excellent, well said!$R;$PTo join the North Army,$R;you need to meet with the commander first.$R;$RThe commander is at the Knight Order Palace$R;on the north side of Acropolis.$R;$RNow, hurry along and meet with him!$R;",
    army: Knights::JoinedNorthArmy,
    army_name: "North",
    tally: NORTH_TALLY,
    others: [EAST_TALLY, "遺跡調査報告書_西軍", "遺跡調査報告書_南軍", "遺跡調査報告書_無軍"],
    uniform_flag: maimai::GotNorthArmyUniform,
    uniform: NORTH_UNIFORM,
    uniform_text: "Received the 'North Army Uniform'!$R;",
    captain: "I am the captain of the Maimai Ruins$R;Investigation Team, dispatched by the$R;Mixed Knight Order's North Army!$R;$RI have no business with members of other armies!$R;You're getting in the way of work, please leave.$R;",
    captain_after_menu: true,
};

/// Survey Team East Rep (11001263), Maimai Island (map 10059000): asks for Black Gunpowder, recruits for the East
/// Army, takes the unlock reports and Ruins Investigation Reports and gives the East Army Uniform.
pub const SURVEY_TEAM_EAST_REP: EventDef =
    event_def(11001263, "Script.M10059100.S11001263", EventKind::Npc, survey_team_east_rep);

fn survey_team_east_rep(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(survey_rep(ctx, &EAST_REP_DATA))
}

/// Survey Team Gunner (11001277), Maimai Island (map 10059000): has nothing to say.
pub const SURVEY_TEAM_GUNNER: EventDef = event_def(11001277, "Script.M10059100.S11001277", EventKind::Npc, silent);

/// Survey Team North Rep (11001266), Maimai Island (map 10059000): asks for Black Gunpowder, recruits for the North
/// Army, takes the unlock reports and Ruins Investigation Reports and gives the North Army Uniform.
pub const SURVEY_TEAM_NORTH_REP: EventDef =
    event_def(11001266, "Script.M10059100.S11001266", EventKind::Npc, survey_team_north_rep);

fn survey_team_north_rep(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(survey_rep(ctx, &NORTH_REP_DATA))
}

/// The survey team rep talk for the army in `rep`.
async fn survey_rep(ctx: &mut ScriptCtx, rep: &Rep) -> ScriptResult {
    let npc = rep.npc;
    let (in_order, in_army, learned) = ctx.pc_mut(|pc| {
        (
            pc.c_mask.test_flag(Knights::JoinedOrder),
            pc.c_mask.test_flag(rep.army),
            pc.c_mask.test_flag(maimai::LearnedBlackPowder),
        )
    })?;
    ctx.navigate_cancel()?;
    if ctx.sint(GUNPOWDER_KEY)? < 100000 {
        if learned {
            ctx.navigate(83, 139)?;
            return ctx.say_npc(npc, 131, "Please give the 'Black Gunpowder'$R;to the gunner over there!$R;");
        }
        ctx.say_npc(npc, 131, "We are the Mixed Knight Order's$R;'Maimai Ruins Investigation Team'!$R;$PThis time, in order to investigate the Maimai Ruins,$R;the Mixed Knight Order jointly funded an investigation team.$R;To clarify the source of ancient civilization, its formation,$R;and its relationship with the Maimai Ruins,$R;we are conducting integrated research$R;combining archaeology and history...$R;")?;
        if ctx.select("What will you do?", "", &["Ignore", "Listen"]).await? == 2 {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(maimai::LearnedBlackPowder, true))?;
            ctx.say_npc(npc, 131, rep.gunpowder)?;
        }
        return Ok(());
    }
    if !in_order {
        ctx.say_npc(npc, 131, rep.recruit)?;
        return match ctx.select("What will you do?", "", &["No thanks", "Yes, please!"]).await? {
            1 => ctx.say_npc(npc, 131, "Really?$R;What a shame...$R;"),
            2 => ctx.say_npc(npc, 131, rep.join),
            _ => Ok(()),
        };
    }
    if !in_army {
        return ctx.say_npc(npc, 131, rep.captain);
    }
    let (level, explained, name) =
        ctx.pc_mut(|pc| (pc.level(), pc.c_mask.test_flag(maimai::HeardRuinExplanation), pc.name.clone()))?;
    if level < 69 {
        return ctx.say_npc(npc, 131, "Right now, experienced veteran adventurers$R;are investigating the Maimai Ruins.$R;$RThe day the mysteries of these ruins are unraveled$R;is finally drawing near!$R;$PHmmm, indeed.$R;I'm overcome with emotion!$R;");
    }
    if !explained {
        ctx.pc_mut(|pc| pc.c_mask.set_flag(maimai::HeardRuinExplanation, true))?;
        ctx.say_npc(npc, 131, "We are the Mixed Knight Order's$R;'Maimai Ruins Investigation Team'!$R;$RWe're currently investigating the inside of these ruins!$R;How about it?$R;Care to join the investigation?$R;")?;
    } else {
        ctx.say_npc(npc, 131, &format!("Ohhh, if it isn't {name}!$R;"))?;
        show_findings(ctx, npc)?;
    }
    if !report_menu(ctx, rep).await? && rep.captain_after_menu {
        ctx.say_npc(npc, 131, rep.captain)?;
    }
    Ok(())
}

/// Reacts to the first finding the PC carries: the strange key (kept), then the four unlock reports (taken).
fn show_findings(ctx: &mut ScriptCtx, npc: u32) -> ScriptResult {
    let has = |ctx: &mut ScriptCtx, f: maimai, item: u32| -> Result<bool, ScriptError> {
        Ok(!ctx.pc_mut(|pc| pc.c_mask.test_flag(f))? && ctx.count_item(item)? >= 1)
    };
    let report = if has(ctx, maimai::GotKey, RUINS_KEY)? {
        ctx.pc_mut(|pc| pc.c_mask.set_flag(maimai::GotKey, true))?;
        return ctx.say_npc(npc, 131, "What's that strange key...?$R;$POho, picked it up deep inside the ruins, did you?$R;$RHmm, well, no matter.$R;Such a grimy key,$R;you can keep it.$R;$PMore importantly, did you find any weapons,$R;treasures, or anything like that?$R;$P...I see.$R;Nothing was found, huh...$R;$R...Hmm, could that photo$R;have been a complete fake?$R;$POh, no, never mind.$R;Forget I said anything.$R;$PListen here.$R;There's no way nothing can be found.$R;$RThere must be a warp somewhere$R;we haven't searched yet!$R;Start the investigation over from scratch!$R;");
    } else if has(ctx, maimai::UnlockedGreen, REPORT_EAST)? {
        (maimai::UnlockedGreen, REPORT_EAST, "Handed over the 'Ruins Investigation Report - East'!$R;", "Hmm, hmm.$R;It seems the mission was a success!$R;$RMr. Gadu has reported in too.$R;He was deep inside,$R;but said you delivered it well.$R;$PI'm so glad an excellent person like you$R;is cooperating with us!$R;$PNow, for your next mission,$R;the 'West-side Warp' of the ruins$R;is now operational.$R;$RNext, please investigate$R;inside the West-side Warp!$R;")
    } else if has(ctx, maimai::UnlockedYellow, REPORT_WEST)? {
        (maimai::UnlockedYellow, REPORT_WEST, "Handed over the 'Ruins Investigation Report - West'!$R;", "Hmm, hmm.$R;It seems the mission was a success!$R;$RThe squad leader reported in too.$R;Said you're an exceptionally talented$R;and promising team member!$R;$PI'm so glad an excellent person like you$R;is cooperating with us!$R;$PNow, for your next mission,$R;the 'South-side Warp' of the ruins$R;is now operational.$R;$RNext, please investigate$R;inside the South-side Warp!$R;")
    } else if has(ctx, maimai::UnlockedRed, REPORT_SOUTH)? {
        (maimai::UnlockedRed, REPORT_SOUTH, "Handed over the 'Ruins Investigation Report - South'!$R;", "Hmm, hmm.$R;It seems the mission was a success!$R;$RThe squad leader reported in too.$R;Said you're 'unbelievable!$R;Miraculously strong!'$R;$PI'm so glad an excellent person like you$R;is cooperating with us!$R;$PNow, for your next mission,$R;the 'North-side Warp' of the ruins$R;is now operational.$R;$RNext, please investigate$R;inside the North-side Warp!$R;")
    } else if has(ctx, maimai::UnlockedBlue, REPORT_NORTH)? {
        (maimai::UnlockedBlue, REPORT_NORTH, "Handed over the 'Ruins Investigation Report - North'!$R;", "Hmm, ah... the report?$R;Just leave it there.$R;$P...Hmm, well.$R;We've now investigated all warps$R;to the east, west, south, and north...$R;$P...Our team's machinery expert says$R;$Rthere must be a hidden warp somewhere,$R;or so he insists.$R;$PHow about it, want to find the hidden warp$R;and investigate it?$R;")
    } else {
        return Ok(());
    };
    let (f, item, handed, reply) = report;
    ctx.take_item(item, 1)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(f, true))?;
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.say_npc(0, 131, handed)?;
    ctx.say_npc(npc, 131, reply)
}

/// The rep menu. True when the talk ends here, false when it goes on after the menu.
async fn report_menu(ctx: &mut ScriptCtx, rep: &Rep) -> Result<bool, ScriptError> {
    let opts = ["Do Nothing", "Quest Counter", "Submit Ruins Investigation Report", "Check submission count"];
    match ctx.select("What will you do?", "", &opts).await? {
        2 => ctx.handle_quest(32).await?,
        3 => {
            if gm_level(ctx)? >= 100 {
                gm_menu(ctx, rep).await?;
                return Ok(true);
            }
            return submit_reports(ctx, rep);
        }
        4 => return tally(ctx, rep),
        _ => {}
    }
    Ok(false)
}

/// Reads the GM level of the PC's account (0 without one).
fn gm_level(ctx: &mut ScriptCtx) -> Result<u8, ScriptError> {
    ctx.with(|w, h| h.sid.and_then(|s| w.session(s).ok()).and_then(|s| s.account.as_ref()).map_or(0, |a| a.gm_level))
}

/// The GM menu: raise, lower or read the army's report tally.
async fn gm_menu(ctx: &mut ScriptCtx, rep: &Rep) -> ScriptResult {
    let opts = ["Do Nothing", "Increase report count", "Decrease report count", "Check report count"];
    match ctx.select("Admin privileges", "", &opts).await? {
        2 => {
            // input type 3: the item code box
            let n = parse_amount(&ctx.input_box("Enter amount to increase", 3).await?)?;
            let v = ctx.sint(rep.tally)?;
            ctx.set_sint(rep.tally, v.wrapping_add(n))?;
            ctx.say_npc(0, 131, &format!("Increased 'Investigation Report' by$R;{n}.$R;"))
        }
        3 => {
            let n = parse_amount(&ctx.input_box("Enter amount to decrease", 3).await?)?;
            let v = ctx.sint(rep.tally)?;
            if v >= n {
                ctx.set_sint(rep.tally, v.wrapping_sub(n))?;
            }
            ctx.say_npc(0, 131, &format!("Decreased 'Investigation Report' by$R;{n}.$R;"))
        }
        4 => tally(ctx, rep).map(|_| ()),
        _ => Ok(()),
    }
}

/// Parses a typed amount as i32; bad input ends the script with an error.
fn parse_amount(s: &str) -> Result<i32, ScriptError> {
    s.trim().parse().map_err(|_| ScriptError::Msg("not a number".into()))
}

/// Hands in every Ruins Investigation Report and gives the army uniform once the tally passes 99,999. True when the
/// uniform is given.
fn submit_reports(ctx: &mut ScriptCtx, rep: &Rep) -> Result<bool, ScriptError> {
    // intentional: the count is cut to 16 bits
    let n = ctx.count_item(RUINS_REPORT)? as u16;
    if n < 1 {
        return Ok(false);
    }
    ctx.take_item(RUINS_REPORT, n)?;
    // each rep adds to its own army tally (fixes the North rep adding to the South tally)
    let total = ctx.sint(rep.tally)?.wrapping_add(i32::from(n));
    ctx.set_sint(rep.tally, total)?;
    ctx.say_npc(0, 131, &format!("Submitted$R;{n} 'Ruins Investigation Reports'!$R;"))?;
    let (got, fame) = ctx.pc_mut(|pc| (pc.c_mask.test_flag(rep.uniform_flag), pc.fame()))?;
    if got || fame <= 99 || total <= 99999 || !ctx.check_inventory(rep.uniform, 1)? {
        return Ok(false);
    }
    // gift: one uniform per PC; the flag set right after the give blocks a second one
    ctx.give_item(rep.uniform, 1, 0, 0)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(rep.uniform_flag, true))?;
    ctx.say_npc(rep.npc, 131, "Hmm, you're really$R;putting in the effort.$R;$RThis is a reward from the commander.$R;Please accept it!$R;")?;
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.say_npc(0, 131, rep.uniform_text)?;
    Ok(true)
}

/// Reads out the army's tally and whether it leads any other. True when it does.
fn tally(ctx: &mut ScriptCtx, rep: &Rep) -> Result<bool, ScriptError> {
    let own = ctx.sint(rep.tally)?;
    ctx.say_npc(rep.npc, 131, &format!("Reports submitted by our {} Army:$R;{own}!$R;", rep.army_name))?;
    let mut ahead = false;
    for k in rep.others {
        ahead |= own > ctx.sint(k)?;
    }
    if ahead {
        ctx.say_npc(rep.npc, 131, "Hmm, our investigation$R;is the furthest along right now!$R;$RWell done!$R;$RThis success has been recognized,$R;and we're getting funding!$R;$PThe funding will be used as your$R;living expenses on this island.$R;$RYou'll be able to use services like$R;warehouses at lower-than-usual rates!$R;")?;
        return Ok(true);
    }
    ctx.say_npc(rep.npc, 131, "Argh, we're losing to the other armies!$R;$RBecause our reports are so thin,$R;the other captains$R;have been mocking me!$R;")?;
    Ok(false)
}

pub static EVENTS: &[EventDef] = &[
    FLYING_GARDEN_USHER,
    FOREST_GUILD_MEMBER,
    GROCERY_STORE,
    GUILD_MERCHANT,
    PHARMACY,
    PILGRIM_FORTUNE_TELLER,
    RUINS_SURVEYOR,
    SURVEY_TEAM_EAST_REP,
    SURVEY_TEAM_GUNNER,
    SURVEY_TEAM_NORTH_REP,
];
