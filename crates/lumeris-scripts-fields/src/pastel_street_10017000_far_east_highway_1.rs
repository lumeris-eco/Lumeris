//! Far East Highway, Snopp Junction and Snopp Snowfield: Walton the flying garden craftsman, the Mandragora carrot,
//! the border guards, the signposts with recipes on their backs, the tailor butterfly, Mr. Louis and his knit beanie,
//! Gabo the dog, Mashusha at the Ice Cave and the pet breeding researcher.

use futures::future::BoxFuture;
use lumeris_db::actor::MaskFlags;
use lumeris_db::econ::garden::FGarden as Garden;
use lumeris_map_core::script::registry::{event_def, EventKind};
use lumeris_map_core::script::{EventDef, QuestTexts, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::{FGarden, Neko_05, Puppet_02, RLSFCLFlags, RLSXYFlags};

/// Garden parts the craftsman keeps for the PC (account mask `FGardenParts`); the bits are also the payload of the
/// creation material window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FGardenParts {
    Foundation = 0x1,
    Engine = 0x2,
    Sail1 = 0x4,
    Sail2 = 0x8,
    Sail3 = 0x10,
    Sail4 = 0x20,
    Sail5 = 0x40,
    SailComplete = 0x80,
    Wheel = 0x100,
    Steer = 0x200,
    Catalyst = 0x400,
}

impl MaskFlags for FGardenParts {
    const KEY: &'static str = "FGardenParts";
    fn bits(self) -> i32 {
        self as i32
    }
}

// ---- Far East Highway: Flying Garden Craftsman (11000786) ---------------------------------------------------------

const CRAFTSMAN: u32 = 11000786;
const GARDEN_KEY: u32 = 10022700;
/// Account variable: the day number (UTC days since 1970) of the last replacement key.
const KEY_REISSUE_DAY: &str = "GardenKeyReissueDay";
const SMALL_HOUSE: u32 = 30001200;
const ROTOR_SAIL: u32 = 10028000;
const ROTOR_SAIL_SET: u32 = 10028100;
const JERICHO_POTION: u32 = 10000104;
const POTION_VAR: &str = "FGarden_Potion";
const POTIONS_NEEDED: i32 = 50000;
const SECOND_GARDEN_PRICE: i64 = 50000;
const LUGGAGE: &str = "Halleluyah inside the luggage";
const BACK_TO_TONKA: &str = "Thank you so much!$R;$R'Guest'! 'Guest'!$RCome on! Hurry! Let's go back to Tonka!!$RBack to where mom is$R;";
const ALREADY_RECEIVED: &str = "The part has already been received?$R;";
const NO_PART: &str = "Hello?$RLooks like you don't have the part?$R;";
const COME_BACK: &str = "Come back when you have time!$R;";

/// Flying Garden Craftsman (11000786), Far East Highway (map 10017000): the Jericho Potion drive, the garden parts, the
/// garden key and a second garden for gold.
pub const FLYING_GARDEN_CRAFTSMAN: EventDef = event_def(
    CRAFTSMAN,
    "Script.M10017000.S11000786",
    EventKind::Npc,
    flying_garden_craftsman,
);

/// The account's GM level (0 without an account).
fn gm_level(ctx: &mut ScriptCtx) -> Result<u8, ScriptError> {
    ctx.with(|w, h| {
        h.sid
            .and_then(|s| w.session(s).ok())
            .and_then(|s| s.account.as_ref())
            .map_or(0, |a| a.gm_level)
    })
}

fn flying_garden_craftsman(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if gm_level(ctx)? >= 100
            && ctx
                .select(
                    "What would you like to do?",
                    "",
                    &["Enter management mode", "Forget it"],
                )
                .await?
                == 1
        {
            return manager_mode(ctx).await;
        }
        let (quest, got_paper, to_garden, told) = ctx.pc_mut(|pc| {
            (
                pc.a_mask.test_flag(Neko_05::AkanekoQuestStarted),
                pc.c_mask.test_flag(Neko_05::GotScrapPaper),
                pc.c_mask.test_flag(Neko_05::WentToHarleleriFlyingGarden),
                pc.c_mask.test_flag(Neko_05::ToldToFindCraftsman),
            )
        })?;
        if quest && got_paper && !to_garden {
            return ctx.say_npc_t(0, 131, BACK_TO_TONKA, LUGGAGE);
        }
        if quest && told && !got_paper {
            return akaneko_scrap_paper(ctx);
        }

        let (got_key, keys, garden, garden2, overweight) = ctx.pc_mut(|pc| {
            (
                pc.a_mask.test_flag(FGarden::GotGardenKey),
                pc.inventory
                    .get_item_by(GARDEN_KEY, lumeris_db::item::SearchType::ItemId)
                    .is_some(),
                pc.fgarden.is_some(),
                pc.fgarden2.is_some(),
                pc.a_mask.test_flag(FGarden::RotorSailReturnOverweight),
            )
        })?;
        if got_key && !keys {
            ctx.say(131, "What?$RYou lost the 'Floating Garden Key'?$R;$RHow careless$RKeys are important, take good care of them!$R;")?;
            // security: at most one replacement key per account per day, so a sold, stored or traded key cannot be reclaimed in a loop for gold
            let today = (std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_secs())
                / 86_400) as i32;
            if ctx.pc_mut(|pc| pc.a_int[KEY_REISSUE_DAY])? == today {
                return Ok(());
            }
            if ctx.check_inventory(GARDEN_KEY, 1)? {
                // gift: a replacement key only for an owner whose key is gone, checked in this step.
                ctx.give_item(GARDEN_KEY, 1, 0, 0)?;
                ctx.pc_mut(|pc| pc.a_int[KEY_REISSUE_DAY] = today)?;
                ctx.say(131, "Here! Here's the 'Floating Garden Key' for you$R;$RDon't lose it this time!$R;")?;
            } else {
                ctx.say(
                    131,
                    "Looks like your luggage is full?$R;$RReduce your luggage and come back!$R;",
                )?;
            }
            return Ok(());
        }
        let potions = ctx.sint(POTION_VAR)?;
        if potions < POTIONS_NEEDED && !got_key {
            return not_enough_potions(ctx).await;
        }
        if overweight {
            return return_rotor_sails(ctx).await;
        }
        if potions > 49000 && !got_key {
            return enough_potions(ctx).await;
        }
        if got_key && garden && !garden2 {
            return second_garden(ctx).await;
        }
        ctx.say(
            131,
            "Hello!$RIs your floating garden running normally lately?$R;",
        )
    })
}

/// The Akaneko quest step: the craftsman writes the dome formula on scrap paper for Halleluyah.
fn akaneko_scrap_paper(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_05::GotScrapPaper, true))?;
    ctx.say_npc(CRAFTSMAN, 111, "...Drowsy...drowsy......thump!!$R;")?;
    ctx.say_npc(
        CRAFTSMAN,
        131,
        "Yes? Yes!! Yes!!$R;$RHe's the one keeping the floating garden parts?$R;",
    )?;
    ctx.say_npc_t(0, 131, "Were you just sleeping?$R;$RI'd like to ask some questions about the floating garden engine...$R;", LUGGAGE)?;
    ctx.say_npc(CRAFTSMAN, 131, "What are you talking about!$RNot sleeping! Not sleeping!!$R;$RJust a bit tired from all the work...$R...Who? ...Who's in the luggage?$R;")?;
    ctx.say_npc_t(0, 131, "I am Lita's son$RThe stone statue 'Halleluyah'!$R;$RI'd like to ask some questions about the floating garden engine...$R;", LUGGAGE)?;
    ctx.say_npc(
        0,
        131,
        "...The conversation between Halleluyah and the floating garden craftsman$Rcontinues...$R;",
    )?;
    ctx.say_npc(CRAFTSMAN, 131, "...Hmm! Still the same problem!$R;$RAh! I know!$RIt's about the dome material!$R;$PIf you change the mixing ratio of the emulsifier$Rthe viscosity will increase, and it can withstand the dome's internal pressure$R;$RWrite the formula down on paper$RThis way it'll work$R;$PI'll write down everything that can be referenced$R;")?;
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.say_npc(0, 131, "'Lita's Halleluyah' received$R'Scrap Paper'!$R;")?;
    ctx.say_npc_t(0, 131, BACK_TO_TONKA, LUGGAGE)
}

/// GM menu: raises or lowers the server-wide Jericho Potion tally, then saves the server variables.
async fn manager_mode(ctx: &mut ScriptCtx) -> ScriptResult {
    match ctx
        .select(
            "Manager mode",
            "",
            &["Add Jericho Potion", "Reduce Jericho Potion", "Do nothing"],
        )
        .await?
    {
        1 => {
            let Ok(n) = ctx
                .input_box("Enter the amount to add", 3)
                .await?
                .parse::<i32>()
            else {
                return Ok(());
            };
            let v = ctx.sint(POTION_VAR)?;
            ctx.set_sint(POTION_VAR, v.wrapping_add(n))?;
        }
        2 => {
            let Ok(n) = ctx
                .input_box("Enter the amount to reduce", 3)
                .await?
                .parse::<i32>()
            else {
                return Ok(());
            };
            let v = ctx.sint(POTION_VAR)?;
            ctx.set_sint(POTION_VAR, if v > n { v - n } else { 0 })?;
        }
        _ => {}
    }
    ctx.save_server_svar()
}

/// The tally is full: the craftsman's story, then the parts list, then the parts menu.
async fn enough_potions(ctx: &mut ScriptCtx) -> ScriptResult {
    let (first, learned) = ctx.pc_mut(|pc| {
        (
            !pc.a_mask.test_flag(FGarden::FirstTalkWithCraftsman),
            pc.a_mask.test_flag(FGarden::LearnedGardenMaterials),
        )
    })?;
    if first {
        ctx.pc_mut(|pc| {
            pc.a_mask.set_flag(FGarden::FirstTalkWithCraftsman, true);
            pc.a_mask.set_flag(FGarden::LearnedGardenMaterials, true);
        })?;
        ctx.say(131, "Oh oh! So busy I'm losing my soul! Too busy!$R;$RIf you want me to make a 'Floating Garden', don't tell me...$R;$PI mean it$R;$RA floating garden crashed on the way from Tonka to Norsen$R;$PBecause the weather around Norsen Island$R;is often bad, it's a no-fly zone$R;$RPassenger flights shouldn't come...$R;$PWhen repairing, 'Jericho Potion' is essential$R;Hard to collect alone$RSo I asked everyone for help!$R;$PThe materials were collected in the blink of an eye$R;I was so moved,$R;so I promised to make 'Floating Gardens' for everyone...$R;$RLook!$R;$PBecause of this$R;I'm rushing to make the delayed 'Floating Garden'$R;$P'Floating Garden' is a garden that flies in the sky!$R;Just like its name, it's a flying garden!$R;$ROn Maimai Island, there are baobab trees$R;that produce buoyancy when they reach 300 years$R;Install a Mechanical Era excavated engine on top$R;$PThen on the engine shaft,$R;install rotating sails to adjust the baobab tree!$R;The floating garden is complete!$R;$PThat 'Floating Garden' is right behind!$R;Imagine it soaring through the sky!$R;$RIsn't it beautiful...$R;$PThat's right!$R;I'm Walton from Tonka, a Floating Garden craftsman$R;$RI'm called a 'Floating Garden Master' in this country$R;It's the highest title for a Tonka master$R;")?;
        return ctx.say(131, "......$R;$P............$R;$P..................$R;$PCould it be...$R;You also want to own a floating garden?$R;$PThat's understandable$R;Oh oh...oh my!$R;$RThen I'll make a floating garden for you too!$R;$PIf you bring me the floating garden parts$R;I'll assemble it for you!$R;$RIf you collect all the necessary parts$R;the floating garden will be complete!$R;$PThe parts you need are...$R;$RFirst, the 'Floating Garden Foundation'$R;Then the 'Floating Garden Engine'$R;$PAnd 6 'Floating Garden Rotating Sails'!$R;$RIf you collect all of these$R;you get the 'Floating Garden Rotating Sail Set'!$R;$PAlso the 'Floating Garden Winch'!$R;$RWhen you also collect the 'Steering Wheel' and 'Catalyst'$R;the floating garden is complete!$R;");
    }
    if !learned {
        ctx.say(131, "Thank you so much!$RThanks to your 50,000 bottles of 'Jericho Potion'$RI've collected them all!$R;$PThank you very much!$R;$RWith this, the engine is fixed$RSo I can fly to Norsen...$R;$POh my! Almost forgot!$R;$RI promised to make a floating garden for you!!$R;$PI'll make the best floating garden, trust me!$R;$RBring me the floating garden parts$RI'll assemble it for you!$R;$RIf you collect all the necessary parts$Rthe floating garden will be complete!$R;")?;
        ctx.say(131, "The parts you need are...$R;$RFirst, the 'Floating Garden Foundation'$R;$PAnd 6 'Floating Garden Rotating Sails'!$R;$RIf you collect all of these$Ryou get the 'Floating Garden Rotating Sail Set'!$R;$PAlso the 'Floating Garden Winch'!$RWhen you also collect the 'Steering Wheel' and 'Catalyst'$Rthe floating garden is complete!$R;")?;
        return ctx.pc_mut(|pc| pc.a_mask.set_flag(FGarden::LearnedGardenMaterials, true));
    }
    build_garden(ctx).await
}

fn has_part(ctx: &mut ScriptCtx, p: FGardenParts) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| pc.a_mask.test_flag(p))
}

/// Outcome of offering one part.
enum Offer {
    /// The PC declined: the menu ends without the completion check.
    Declined,
    /// Refused or nothing to hand over: go on to the completion check.
    Done,
    /// The part was handed over: go on to the completion check.
    Kept,
}

/// Offers `item` for part `part`: when the PC agrees, the item is taken and the part recorded.
async fn offer_part(
    ctx: &mut ScriptCtx,
    part: FGardenParts,
    item: u32,
    offer: &str,
    title: &str,
    keep: &str,
    kept: &str,
) -> Result<Offer, ScriptError> {
    if has_part(ctx, part)? {
        ctx.say(131, ALREADY_RECEIVED)?;
        return Ok(Offer::Done);
    }
    if ctx.count_item(item)? < 1 {
        ctx.say(131, NO_PART)?;
        return Ok(Offer::Done);
    }
    ctx.say(131, offer)?;
    match ctx
        .select(title, "", &[keep, "Don't let him keep it"])
        .await?
    {
        1 => {
            // security: the part is checked again after the menu, so it is never paid twice
            if has_part(ctx, part)? {
                ctx.say(131, ALREADY_RECEIVED)?;
                return Ok(Offer::Done);
            }
            ctx.take_item(item, 1)?;
            ctx.pc_mut(|pc| pc.a_mask.set_flag(part, true))?;
            ctx.say(131, kept)?;
            ctx.save_server_svar()?;
            Ok(Offer::Kept)
        }
        2 => {
            ctx.say(131, COME_BACK)?;
            Ok(Offer::Declined)
        }
        _ => Ok(Offer::Done),
    }
}

/// The parts menu: hands over parts, then gives the garden key once every part is kept.
async fn build_garden(ctx: &mut ScriptCtx) -> ScriptResult {
    use FGardenParts as P;
    ctx.say(131, "What parts did you bring?$R;")?;
    let opts = [
        "Give him the 'Floating Garden Foundation'",
        "Give him the 'Steering Wheel'",
        "Give him the 'Floating Garden Engine'",
        "Give him the 'Catalyst'",
        "Give him the 'Floating Garden Rotating Sail'",
        "Give him the 'Floating Garden Rotating Sail Set'",
        "Give him the 'Floating Garden Winch'",
        "Check how many parts have been collected",
        "Give up",
    ];
    let offer = match ctx.select("What to do?", "", &opts).await? {
        1 => {
            offer_part(
                ctx,
                P::Foundation,
                10027300,
                "It's the 'Floating Garden Foundation'!$R;$RShall I keep it for you?$R;",
                "What to do",
                "Let him keep the 'Floating Garden Foundation'",
                "I'll keep the 'Floating Garden Foundation' safe!$R;",
            )
            .await?
        }
        2 => {
            offer_part(
                ctx,
                P::Steer,
                10028900,
                "It's the 'Steering Wheel'!$R;$RShall I keep it for you?$R;",
                "What to do?",
                "Let him keep the 'Steering Wheel'",
                "I'll keep the 'Steering Wheel' safe!$R;",
            )
            .await?
        }
        3 => {
            offer_part(
                ctx,
                P::Engine,
                10027900,
                "It's the 'Floating Garden Engine'$R;$RShall I keep it for you?$R;",
                "What to do",
                "Let him keep the 'Floating Garden Engine'",
                "I'll keep the 'Floating Garden Engine' safe!$R;",
            )
            .await?
        }
        4 => {
            offer_part(
                ctx,
                P::Catalyst,
                10027600,
                "It's the 'Catalyst'!$R;$RShall I keep it for you?$R;",
                "What to do?",
                "Let him keep the 'Catalyst'",
                "I'll keep the 'Catalyst' safe!$R;",
            )
            .await?
        }
        5 => offer_sail(ctx).await?,
        6 => offer_sail_set(ctx).await?,
        7 => {
            offer_part(
                ctx,
                P::Wheel,
                10028200,
                "It's the 'Floating Garden Winch'!$R;$RShall I keep it for you?$R;",
                "What to do?",
                "Let him keep the 'Floating Garden Winch'",
                "I'll keep the 'Floating Garden Winch' safe!$R;",
            )
            .await?
        }
        9 => return Ok(()),
        _ => Offer::Done,
    };
    if let Offer::Declined = offer {
        return Ok(());
    }

    let (got_key, parts) = ctx.pc_mut(|pc| {
        (
            pc.a_mask.test_flag(FGarden::GotGardenKey),
            pc.a_mask.get(P::KEY).value,
        )
    })?;
    let all = [
        P::Foundation,
        P::Engine,
        P::SailComplete,
        P::Steer,
        P::Wheel,
        P::Catalyst,
    ];
    if !got_key && all.iter().all(|p| parts & p.bits() != 0) {
        ctx.say(131, "Finally collected them all!$R;$PCongratulations!$RYour 'Floating Garden' is complete!$R;$PHere, take this!$R;")?;
        ctx.say(131, "Got the 'Floating Garden Key'!$R;")?;
        ctx.say(131, "If you use this item$Ryou can summon your floating garden$Rin the place where you use it$R;$PThe floating garden has an automatic navigation system$RAs long as it receives the signal from the 'Floating Garden Key'$Rit will fly to where you are!$R;$PThen, when you click on the floating garden$Rit will lower the 'Floating Garden Rope'$RChoose 'Move to floating garden'$Rto enter the floating garden!$R;$PYou can choose 'Tidy up the rope'$Rto put away the 'Floating Garden Rope'$R;$PAfter entering the floating garden, if you have any questions$Rclick on the 'Steering Wheel'$Ror try the 'Control Panel' in the room$R;$PThe 'Floating Garden Key' function is$Ran item used when summoning your own floating garden$RSo people without a floating garden, even if they use it$Rcannot summon a floating garden$R;$PFinally, I want to say$RThe rules for managing floating garden flights are very strict now$R;$RTo prevent floating gardens from being used for military purposes$Rand to protect the rights of transport teams$RThe Merchant Guild also has pressure$Rand there are some unspoken difficulties$R;$PIn the world of Acrolnia$Rif you don't have special permission$Ryou can only summon floating gardens$Rin 'Floating Garden Airport Areas'$R;$RAh!$R;")?;
        ctx.pc_mut(|pc| {
            if pc.fgarden.is_none() {
                pc.fgarden = Some(Garden::default());
            }
        })?;
        // gift: the key rewards the kept parts; `GotGardenKey` is set right after.
        ctx.give_item(GARDEN_KEY, 1, 0, 0)?;
        ctx.pc_mut(|pc| pc.a_mask.set_flag(FGarden::GotGardenKey, true))?;
        // a free small house comes once with the first garden
        if !ctx.pc_mut(|pc| pc.a_mask.test_flag(FGarden::GotSmallHouse))?
            && ctx.check_inventory(SMALL_HOUSE, 1)?
        {
            // gift: once per account, guarded by `GotSmallHouse` set right after.
            ctx.give_item(SMALL_HOUSE, 1, 0, 0)?;
            ctx.pc_mut(|pc| pc.a_mask.set_flag(FGarden::GotSmallHouse, true))?;
        }
    }
    ctx.send_fgarden_create_material(parts)
}

/// One rotating sail: each one fills the next of the six sail slots.
async fn offer_sail(ctx: &mut ScriptCtx) -> Result<Offer, ScriptError> {
    use FGardenParts as P;
    if has_part(ctx, P::SailComplete)? {
        ctx.say(131, "Already collected 6 rotating sails?$R;")?;
        return Ok(Offer::Done);
    }
    if ctx.count_item(ROTOR_SAIL)? < 1 {
        ctx.say(131, NO_PART)?;
        return Ok(Offer::Done);
    }
    ctx.say(
        131,
        "It's the 'Floating Garden Rotating Sail'!$R;$RShall I keep it for you?$R;",
    )?;
    match ctx
        .select(
            "What to do?",
            "",
            &[
                "Let him keep the 'Floating Garden Rotating Sail'",
                "Don't let him keep it",
            ],
        )
        .await?
    {
        1 => {
            // security: a complete sail set takes no more sails
            if has_part(ctx, P::SailComplete)? {
                ctx.say(131, "Already collected 6 rotating sails?$R;")?;
                return Ok(Offer::Done);
            }
            ctx.take_item(ROTOR_SAIL, 1)?;
            let mask = ctx.pc_mut(|pc| pc.a_mask.get(P::KEY).value)?;
            let has = |p: P| mask & p.bits() != 0;
            let next = if !has(P::Sail1) {
                Some((
                    P::Sail1,
                    "Got 1 'Floating Garden Rotating Sail'!$RI'll keep it safe$R;",
                ))
            } else if !has(P::Sail2) {
                Some((
                    P::Sail2,
                    "Got the 2nd 'Floating Garden Rotating Sail'!$RI'll keep it safe;",
                ))
            } else if has(P::Sail2) && !has(P::Sail3) {
                Some((
                    P::Sail3,
                    "Got the 3rd 'Floating Garden Rotating Sail'!$RI'll keep it safe;",
                ))
            } else if has(P::Sail3) && !has(P::Sail4) {
                Some((
                    P::Sail4,
                    "Got the 4th 'Floating Garden Rotating Sail'!$RI'll keep it safe!$R;",
                ))
            } else if has(P::Sail4) && !has(P::Sail5) {
                Some((
                    P::Sail5,
                    "Got the 5th 'Floating Garden Rotating Sail'!$RI'll keep it safe$R;",
                ))
            } else if has(P::Sail5) && !has(P::SailComplete) {
                Some((
                    P::SailComplete,
                    "Got the 6th 'Floating Garden Rotating Sail'!$RI'll keep it safe$R;$RCongratulations!$RAll 'Floating Garden Rotating Sails' have been collected!$R;",
                ))
            } else {
                None
            };
            if let Some((p, msg)) = next {
                ctx.pc_mut(|pc| pc.a_mask.set_flag(p, true))?;
                ctx.say(131, msg)?;
            }
            ctx.save_server_svar()?;
            Ok(Offer::Done)
        }
        2 => {
            ctx.say(131, COME_BACK)?;
            Ok(Offer::Declined)
        }
        _ => Ok(Offer::Done),
    }
}

/// The whole sail set: completes the sails and offers back the single sails kept so far.
async fn offer_sail_set(ctx: &mut ScriptCtx) -> Result<Offer, ScriptError> {
    let r = offer_part(
        ctx,
        FGardenParts::SailComplete,
        ROTOR_SAIL_SET,
        "It's the 'Floating Garden Rotating Sail Set'!$R;$RShall I keep it for you?$R;",
        "What to do?",
        "Let him keep the 'Floating Garden Rotating Sail Set'",
        "I'll keep the 'Floating Garden Rotating Sail Set' safe!$R;",
    )
    .await?;
    if let Offer::Kept = r {
        return_rotor_sails(ctx).await?;
    }
    Ok(r)
}

/// Offers back the single rotating sails the craftsman keeps.
async fn return_rotor_sails(ctx: &mut ScriptCtx) -> ScriptResult {
    use FGardenParts as P;
    if !has_part(ctx, P::Sail1)? {
        return Ok(());
    }
    ctx.say(
        131,
        "Hmm?$RThe 'Floating Garden Rotating Sail' I've kept$RDo you want it back?$R;",
    )?;
    match ctx
        .select(
            "What to do?",
            "",
            &[
                "Take back the 'Floating Garden Rotating Sail'",
                "Don't need it",
            ],
        )
        .await?
    {
        1 => {
            let mask = ctx.pc_mut(|pc| pc.a_mask.get(P::KEY).value)?;
            let count: u16 = [
                (P::Sail5, 5),
                (P::Sail4, 4),
                (P::Sail3, 3),
                (P::Sail2, 2),
                (P::Sail1, 1),
            ]
            .iter()
            .find(|(p, _)| mask & p.bits() != 0)
            .map_or(0, |&(_, n)| n);
            if ctx.check_inventory(ROTOR_SAIL, i32::from(count))? {
                // security: the overweight mark is cleared with the give, so the sails come back only once
                ctx.pc_mut(|pc| {
                    pc.a_mask
                        .set_flag(FGarden::RotorSailReturnOverweight, false)
                })?;
                // gift: the sails handed in earlier; the overweight flag cleared just above stops a repeat.
                ctx.give_item(ROTOR_SAIL, count, 0, 0)?;
                ctx.save_server_svar()?;
            } else {
                ctx.pc_mut(|pc| pc.a_mask.set_flag(FGarden::RotorSailReturnOverweight, true))?;
                ctx.say(
                    131,
                    "Your luggage is full$RReduce your luggage and come back!$R;",
                )?;
            }
        }
        2 => {
            ctx.say(131, "Don't need it?$ROkay! Then I'll take care of it$R;")?;
            ctx.pc_mut(|pc| {
                pc.a_mask
                    .set_flag(FGarden::RotorSailReturnOverweight, false)
            })?;
        }
        _ => {}
    }
    Ok(())
}

/// The tally is short: the craftsman's request, then the potion trade window.
async fn not_enough_potions(ctx: &mut ScriptCtx) -> ScriptResult {
    if !ctx.pc_mut(|pc| pc.a_mask.test_flag(FGarden::FirstTalkWithCraftsman))? {
        ctx.say(131, "This is really worrying!$R;$RA floating garden crashed on the way from Tonka to Norsen$R;$PBecause the weather around Norsen Island$R;is often bad, it's a no-fly zone$R;$RPassenger flights shouldn't come...$R;I'm Walton from Tonka, a Floating Garden craftsman$R;$RI'm called a 'Floating Garden Master' in this country$R;It's the highest title for a Tonka master$R;$P'Floating Garden' is a garden that flies in the sky!$R;Just like its name, it's a flying garden!$R;$ROn Maimai Island, there are baobab trees$R;that produce buoyancy when they reach 300 years$R;Install a Mechanical Era excavated engine on top$R;$PThen on the engine shaft,$R;install rotating sails to adjust the baobab tree!$R;The floating garden is complete!$R;$POriginally I was going to repair the floating garden$R;but the engine's gasoline all leaked out$R;$RSorry$R;Could you help me collect some items?$R;$PTo make liquid hydrogen, the required raw material$R;is 50,000 bottles of 'Jericho Potion'$R;$RJust one charge$R;From next time, just refill hydrogen when the engine is on standby$R;and it can operate semi-permanently!$R;$PRight!$R;Hmm hmm...$R;$PRight!$R;If you collect 50,000 bottles of 'Jericho Potion'$R;I'll make a floating garden for you as a reward!$R;How about it?$R;$PWhat?$R;$RHahahaha!$R;The floating gardens I make are perfect!!$R;")?;
        return ctx.pc_mut(|pc| pc.a_mask.set_flag(FGarden::FirstTalkWithCraftsman, true));
    }
    match ctx
        .select(
            " What to do?",
            "",
            &[
                "Collect Jericho Potions",
                "How many Jericho Potions are there now?",
                "Do nothing",
            ],
        )
        .await?
    {
        1 => {
            let name = lumeris_map_core::script::npc_name(ctx.here().event_id);
            // the trade window keeps whatever is handed over; only the potions count
            let count = ctx
                .npc_trade(&name)
                .await?
                .iter()
                .filter(|i| i.id == JERICHO_POTION)
                .fold(0i32, |n, i| n.saturating_add(i32::from(i.stack)));
            if count > 0 {
                ctx.say(131, &format!("Received {count} Jericho Potions"))?;
                let v = ctx.sint(POTION_VAR)?;
                // security: the server-wide tally saturates instead of wrapping to a negative value
                ctx.set_sint(POTION_VAR, v.saturating_add(count))?;
            }
        }
        2 => {
            let v = ctx.sint(POTION_VAR)?;
            ctx.say(131, &format!("Currently...$R;{v} Jericho Potions!$R;"))?;
        }
        _ => {}
    }
    Ok(())
}

/// A second garden for an account that owns one, for 50,000 gold.
async fn second_garden(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say(
        131,
        "So you'd like a second Flying Garden?$R;$RBuilding another one costs 50,000 Gold.$R;",
    )?;
    if ctx
        .select(
            "Build a second Flying Garden?",
            "",
            &["Build it (50,000 Gold)", "Not now"],
        )
        .await?
        != 1
    {
        return Ok(());
    }
    if ctx.pc_mut(|pc| pc.gold())? < SECOND_GARDEN_PRICE {
        ctx.play_sound(2041, false, 100, 50)?;
        return ctx.say(131, "You don't have 50,000 Gold...$R;");
    }
    if !ctx.create_second_garden()? {
        return ctx.say(131, "Hmm? I can't build one for you right now.$R;");
    }
    ctx.pc_mut(|pc| pc.set_gold(pc.gold() - SECOND_GARDEN_PRICE))?;
    ctx.play_sound(2060, false, 100, 50)?;
    ctx.say(131, "Your second Flying Garden is ready!$R;$RUse the Airship Key as usual.$R;$RAt the rope, choose 'Switch Garden' to pick which one to summon.$R;")
}

// ---- Far East Highway: Mandrake Wood (11001204) -------------------------------------------------------------------

/// Mandrake Wood (11001204), Far East Highway (map 10017000): the farm manager praises her Mandragora carrot.
pub const MANDRAKE_WOOD: EventDef = event_def(
    11001204,
    "Script.M10017000.S11001204",
    EventKind::Npc,
    mandrake_wood,
);

fn mandrake_wood(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "......♪$R;")?;
        ctx.say_npc(11000536, 131, "This little one is a Mandragora carrot!$R;$RGrown safely without pesticides$Rusing reliable feed, it's a very, very healthy little one♪$R;")
    })
}

// ---- Far East Highway: Pastel Border Guard (11000306) -------------------------------------------------------------

/// Pastel Border Guard (11000306), Far East Highway (map 10017000): turns travellers back.
pub const PASTEL_BORDER_GUARD: EventDef = event_def(
    11000306,
    "Script.M10017000.S11000306",
    EventKind::Npc,
    pastel_border_guard,
);

fn pastel_border_guard(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "From here on is off-limits$RGo back$R;") })
}

// ---- Far East Highway: Signposts (12002011, 12002012) -------------------------------------------------------------

const BACK_TITLE: &str = "Something written on the back...";
const BACK_OPTS: [&str; 2] = ["Take a look!", "Don't look!"];

/// Signpost (12002011), Far East Highway (map 10017000): a milk recipe on its back.
pub const SIGNPOST_12002011: EventDef = event_def(
    12002011,
    "Script.M10017000.S12002011",
    EventKind::Npc,
    signpost_12002011,
);

fn signpost_12002011(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Nothing written??$R;")?;
        if ctx.select(BACK_TITLE, "", &BACK_OPTS).await? == 1 {
            ctx.say(
                131,
                "Heat the 'Milk'$R;Add 'Sugar' and 'Honey'$R;$RAfter cooling, it's done$R;",
            )?;
        }
        Ok(())
    })
}

/// Signpost (12002012), Far East Highway (map 10017000): directions and a baking recipe on its back.
pub const SIGNPOST_12002012: EventDef = event_def(
    12002012,
    "Script.M10017000.S12002012",
    EventKind::Npc,
    signpost_12002012,
);

fn signpost_12002012(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(
            131,
            "Faist Suspension Bridge to the East$R;Monster watering hole to the South$R;",
        )?;
        if ctx.select(BACK_TITLE, "", &BACK_OPTS).await? == 1 {
            ctx.say(131, "Take 'Milk' at room temperature$R;$PQuickly add giant wheat$R;Mix in butter and sugar$R;$PThen bake at 180 degrees for 20 minutes$R;$RWhen it becomes soft, it's done$R;")?;
        }
        Ok(())
    })
}

// ---- Far East Highway: Tailor Butterfly (11000151) ----------------------------------------------------------------

const NEEDLE: u32 = 10019700;
const DAYTIME_NEEDLE: u32 = 10019702;

/// Tailor Butterfly (11000151), Far East Highway (map 10017000): turns a needle into a daytime needle for the teddy
/// request.
pub const TAILOR_BUTTERFLY: EventDef = event_def(
    11000151,
    "Script.M10017000.S11000151",
    EventKind::Npc,
    tailor_butterfly,
);

fn tailor_butterfly(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(NEEDLE)? >= 1
            && ctx.pc_mut(|pc| pc.c_mask.test_flag(Puppet_02::AskedToMakeTeddy))?
        {
            ctx.show_effect_on(11000150, 4112)?;
            ctx.play_sound(3140, false, 100, 50)?;
            ctx.wait(3000)?;
            // security: the needle and the daytime needle change hands in one step; a full bag keeps the needle
            if !ctx.exchange(&[(NEEDLE, 1)], &[(DAYTIME_NEEDLE, 1)])? {
                return Ok(());
            }
            return ctx.say(131, "'Needle' has turned into 'Daytime Needle'!$R;");
        }
        ctx.say(131, "......$R;")
    })
}

// ---- Snopp Junction: Mr. Louis (11000169) -------------------------------------------------------------------------

/// Mr. Louis (11000169), Snopp Junction (map 10004000): the knit beanie lesson and talk about his outfit.
pub const MR_LOUIS: EventDef = event_def(
    11000169,
    "Script.M10004000.S11000169",
    EventKind::Npc,
    mr_louis,
);

fn mr_louis(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (talked, done) = ctx.pc_mut(|pc| {
            (
                pc.c_mask.test_flag(RLSFCLFlags::TalkedToMrLouis),
                pc.c_mask.test_flag(RLSFCLFlags::KnitCapDone),
            )
        })?;
        if !talked {
            ctx.say(131, "My 'Knit Beanie' looks cool, doesn't it?$R;I made it through synthesis!$R;$RWant to give it a try?$R;")?;
            if ctx
                .select(
                    "Take the challenge?",
                    "",
                    &["Yeah! Challenge!", "Ugh......"],
                )
                .await?
                == 1
            {
                ctx.say(131, "If you want to make a Knit Beanie$R;you need to find 'Knit Cloth'$R;$PThe 'Polar Bears' up ahead drop it$R;$RTell me when you get one$R;")?;
                ctx.pc_mut(|pc| pc.c_mask.set_flag(RLSFCLFlags::TalkedToMrLouis, true))?;
            }
            return Ok(());
        }
        if !done {
            if ctx.count_item(50022900)? >= 1 {
                ctx.say(131, "All done!! Looks pretty good, doesn't it?$R;$RWant to try making other items?$R;I can teach you various methods$R;")?;
                return ctx.pc_mut(|pc| pc.c_mask.set_flag(RLSFCLFlags::KnitCapDone, true));
            }
            if ctx.count_item(10000407)? >= 1 && ctx.count_item(10045900)? >= 1 {
                return ctx.say(131, "All the materials are gathered!$R;Now go to the Tailor Auntie's house$R;$RIt's in the upper city of Acrolnia$R;$PIf you select 'Ask the Tailor'$R;Auntie will help you make it right away$R;$RShow me when it's done, alright?$R;");
            }
            if ctx.count_item(10045900)? >= 1 {
                return ctx.say(131, "After getting the 'Knit Cloth'$R;next find 'Wind Perfume'$R;$RYou can also make it via synthesis$R;but buying it directly from a merchant is faster and more convenient$R;$PThey should be selling it in the lower city of Acrolnia$R;$RIf you need it, go buy it$R;");
            }
            return ctx.say(131, "If you want to make a Beanie$R;you need to find 'Knit Cloth'$R;$PThe 'Polar Bears' up ahead drop it$R;$RTell me when you get one$R;");
        }
        ctx.say(131, "I look cool, don't I?$R;$RAsk me anything!$R;")?;
        let opts = [
            "About weapons",
            "About hats",
            "About glasses",
            "About clothes",
            "About socks",
            "About shoes",
            "Nothing to ask",
        ];
        match ctx.select("What would you like to ask?", "", &opts).await? {
            1 => ctx.say(131, "Huh? This? It's the 'Noble Magic Wand'$R;with a 'Purple-Gold Orb' symbolizing magical power$R;Doesn't it suit me well...$R;$PHow to make this wand?$R;I can't teach you that easily$R;$RLooking is free though, what do you think it's made of?$R;"),
            2 => ctx.say(131, "Oh? This? It's the 'Knit Beanie'$R;$RFurther ahead it gets even colder$R;I was worried about catching a cold, so...$R;$PThough they say merchants at the Northern Cape sell them$R;"),
            3 => ctx.say(131, "Ah? This? It's 'Round-frame Glasses'$R;$RI hate to say it, but let me explain the$R;merits of these glasses!$R;$PThis is an accessory worn on the face$R;$RIt won't improve your eyesight or boost your defense$R;It has no function whatsoever!$R;$PEven so, isn't it cool?$R;$RCome on, take a look at me!$R;$PHow to make Round-frame Glasses?$R;$RThese glasses are made of titanium metal!$R;Just process this and that here a bit$R;and the rest is a secret!$R;"),
            4 => ctx.say(131, "Ah? This? It's the 'Warm Coat'$R;$RFurther ahead it gets even colder$R;I was worried about catching a cold, so...$R;$PThough they say merchants at the Northern Cape sell them$R;"),
            5 => ctx.say(131, "Knit tights... very warm!$R;Merchants in the north sell them$R;"),
            6 => ctx.say(131, "Ah? This? They're 'Work Boots'$R;$RBought them on Battleship Island$R;$PIt would have been better to ask about something more impressive!$R;"),
            _ => Ok(()),
        }
    })
}

// ---- Snopp Junction: Norton Border Guard (11000173) ---------------------------------------------------------------

/// Norton Border Guard (11000173), Snopp Junction (map 10004000): tells of the Northern Cape and the Frozen Tunnel.
pub const NORTON_BORDER_GUARD: EventDef = event_def(
    11000173,
    "Script.M10004000.S11000173",
    EventKind::Npc,
    norton_border_guard,
);

fn norton_border_guard(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx.select("What would you like to know about?", "", &["Northern Cape", "Frozen Tunnel", "Nothing to ask"]).await? {
            1 => ctx.say(131, "Heading north from here is the 'Northern Cape'$R;$RThere's a huge bridge leading to the 'Norsen Kingdom'$R;$PThere's a village around the bridge$R;so you can rest there$R;$RIt'll be cold, so wearing warm clothing$R;is the best way to go!!$R;"),
            2 => ctx.say(131, "To the west is a dungeon called 'Frozen Tunnel'$R;$RIf you don't want to die$R;the best plan is not to go there!$R;"),
            _ => Ok(()),
        }
    })
}

// ---- Snopp Snowfield: Gabo (11000917) -----------------------------------------------------------------------------

/// Gabo (11000917), Snopp Snowfield (map 10002000): a hunting dog that barks.
pub const GABO: EventDef = event_def(11000917, "Script.M10002000.S11000917", EventKind::Npc, gabo);

fn gabo(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(
            342,
            "Woof! Woof!$R;$R(Looks like it wants to catch more prey...)$R;",
        )
    })
}

// ---- Snopp Snowfield: Mashusha (11000090) -------------------------------------------------------------------------

const MASHUSHA_PRICE: i64 = 5000;

/// Mashusha (11000090), Snopp Snowfield (map 10002000): warns about the Ice Cave and sells a rumour for 5000 gold;
/// delivery quest texts.
pub const MASHUSHA: EventDef = EventDef {
    texts: QuestTexts {
        transport_source: "Hey kid, will you deliver this for me?$R;I'm feeling a bit uneasy about it...$R;$RNo choice...gotta make do! I'm counting on you$R;",
        transport: "Hey kid, I'll leave it to you$R;",
        transport_dest: "You brought something for me?$R;Young miss, you're really impressive$RThank you$R;",
        transport_complete_src: "You've already delivered it?$R;You work fast, kid, thanks!$R;$RPlease go to the quest counter to claim your reward!$R;",
        ..QuestTexts::DEFAULT
    },
    ..event_def(
        11000090,
        "Script.M10002000.S11000090",
        EventKind::Npc,
        mashusha,
    )
};

fn mashusha(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(RLSXYFlags::TalkedToMashusha))? {
            ctx.say(131, "This is the 'Ice Cave' Got all your equipment ready?$R;If you underestimate this place, accidents happen easily$R;")?;
            return ctx.pc_mut(|pc| pc.c_mask.set_flag(RLSXYFlags::TalkedToMashusha, true));
        }
        ctx.say(131, "Not long ago, screams came from the dungeon$R;I rushed in to take a look, and as a result......$R;$PThe story stops here for now!$RIf you want to hear more, pay up!$R;What would you like to do?$R;")?;
        ctx.pc_mut(|pc| pc.c_mask.set_flag(RLSXYFlags::TalkedToMashusha, false))?;
        if ctx
            .select("Pay 5000 gold?", "", &["Pay", "Don't pay"])
            .await?
            != 1
        {
            return Ok(());
        }
        if ctx.pc_mut(|pc| pc.gold())? > 4999 {
            ctx.say(
                131,
                "Yeah, you've thought it over$R;I'll take the money first$R;",
            )?;
            ctx.pc_mut(|pc| pc.set_gold(pc.gold() - MASHUSHA_PRICE))?;
            ctx.play_sound(2030, false, 100, 50)?;
            ctx.say(131, "Gave him 5000 gold$R;")?;
            return ctx.say(131, "Hehehe...money money, well I'll continue then$R;At that time I rushed in to see what was happening...$R;$PThat little guy was right there!$R;$RHis appearance looked cute, but he was super strong!$R;Really too cute, to the point of being annoying$R;$PHis name? I don't know...$R;Why don't you go confirm it yourself?$R;I saw him on Basement Floor 2$R;");
        }
        ctx.play_sound(2041, false, 100, 50)?;
        ctx.say(
            131,
            "Not enough money...what a pity$R;In that case, I can't tell you about it$R;",
        )
    })
}

// ---- Snopp Snowfield: Pet Breeding Researcher (11000912) ----------------------------------------------------------

const FARM_TITLE: &str = "Going to the Pet Breeding Farm?";
const FARM_OPTS: [&str; 3] = ["Go", "Don't go", "What's a Pet Breeding Farm?"];

/// Pet Breeding Researcher (11000912), Snopp Snowfield (map 10002000): explains the pet breeding farm; the trip itself
/// is not open.
pub const PET_BREEDING_RESEARCHER: EventDef = event_def(
    11000912,
    "Script.M10002000.S11000912",
    EventKind::Npc,
    pet_breeding_researcher,
);

fn pet_breeding_researcher(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| {
            pc.c_mask
                .test_flag(RLSXYFlags::TalkedToPetBreedingResearcher)
        })? {
            ctx.say(131, "Hello!$RA bit chilly today~$R;$RI want to breed Crow, so I came here...$RThere are quite a few people here$R;$PSo! Off to the Pet Breeding Farm...$R;$RA few days ago I found a place suitable for breeding pets$R;$RWould you like to come along?$R;")?;
            ctx.pc_mut(|pc| {
                pc.c_mask
                    .set_flag(RLSXYFlags::TalkedToPetBreedingResearcher, true)
            })?;
        } else {
            ctx.say(131, "Hello!$R;$RWant to head to the Pet Breeding Farm?$R;")?;
        }
        // intentional: only the explanation repeats the menu; "Go" and "Don't go" both end the talk
        while ctx.select(FARM_TITLE, "", &FARM_OPTS).await? == 3 {
            ctx.say(131, "A Pet Breeding Farm$RAs the name suggests$RIs a place to breed your own pets$R;$RIt's a place where you can$Rbreed pets to your heart's content$R;$POne was found in the southeast, you can go check it out$R;$RAlso in the desert region$RI heard there's a great spot too...$R;")?;
        }
        Ok(())
    })
}

// ---- Snopp Snowfield: Signposts (12002003, 12002005) --------------------------------------------------------------

/// Signpost (12002003), Snopp Snowfield (map 10002000): points to the Frozen Tunnel.
pub const SIGNPOST_12002003: EventDef = event_def(
    12002003,
    "Script.M10002000.S12002003",
    EventKind::Npc,
    signpost_12002003,
);

fn signpost_12002003(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "To the mountain area 'Frozen Tunnel'$R;") })
}

/// Signpost (12002005), Snopp Snowfield (map 10002000): a stew recipe on its back.
pub const SIGNPOST_12002005: EventDef = event_def(
    12002005,
    "Script.M10002000.S12002005",
    EventKind::Npc,
    signpost_12002005,
);

fn signpost_12002005(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Heading out the back!$R;")?;
        if ctx.select(BACK_TITLE, "", &BACK_OPTS).await? == 1 {
            ctx.say(131, "Boil 'Meat' and 'Potato'$Rin 'Water'$R;$RAdd 'Spices' and continue boiling$R;$RWhen the ingredients are tender, it's done$R;")?;
        }
        Ok(())
    })
}

pub static EVENTS: &[EventDef] = &[
    FLYING_GARDEN_CRAFTSMAN,
    MANDRAKE_WOOD,
    PASTEL_BORDER_GUARD,
    SIGNPOST_12002011,
    SIGNPOST_12002012,
    TAILOR_BUTTERFLY,
    MR_LOUIS,
    NORTON_BORDER_GUARD,
    GABO,
    MASHUSHA,
    PET_BREEDING_RESEARCHER,
    SIGNPOST_12002003,
    SIGNPOST_12002005,
];
