//! Iron City lower and upper floors: the Great factory and Great Tatara lobbies, Pio's house, the power control room,
//! the appraisal shop, the tavern gourmet and the Iron City shop guild merchant.

use futures::future::BoxFuture;
use lumeris_db::global::{PcGender, PcJob};
use lumeris_db::item::WarehousePlace;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::{AYEFlags, Job2X_12, Sinker, World_01};

// ---- Great factory Lobby: Large factory Deputy (11000298) -------------------------------------------------------

const GATLING_GUN: u32 = 10018900;
const GATLING_PERMIT: u32 = 10048000;
const TOO_BAD: &str = "Is that so? Too bad$R;";

/// Large factory Deputy (11000298), Great factory Lobby (map 30081000): quest counter, shop, Gatling gun sales and
/// the Gatling gun modification.
pub const LARGE_FACTORY_DEPUTY: EventDef =
    event_def(11000298, "Script.M30081000.S11000298", EventKind::Npc, large_factory_deputy);

fn large_factory_deputy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (job, talked) = ctx.pc_mut(|pc| (pc.job, pc.c_mask.test_flag(AYEFlags::TalkedToShopOwner)))?;
        if matches!(job, PcJob::TATARABE | PcJob::BLACKSMITH | PcJob::MACHINERY) && ctx.count_item(GATLING_GUN)? > 0 {
            return gatling_modification(ctx).await;
        }
        if talked {
            let opts = ["Buy", "Buy Gatling Gun", "Talk", "Do Nothing"];
            match ctx.select("Welcome to the Great Factory!", "", &opts).await? {
                1 => {
                    ctx.open_shop_buy(98).await?;
                    ctx.say(131, "Thanks!$R;")?;
                }
                2 => gatling_gun(ctx).await?,
                3 => ctx.say(131, "Our company hires$R;famous adventurers for jobs.$R;$RExcuse me, who might you be...?$R;$PHave you got any experience$R;with this kind of work or fighting monsters??$R;")?,
                _ => {}
            }
            return Ok(());
        }
        let opts = ["Quest Counter", "Buy", "Buy Gatling Gun", "Do Nothing"];
        match ctx.select("Welcome to the Great Factory!", "", &opts).await? {
            1 => ctx.handle_quest(21).await,
            2 => {
                ctx.open_shop_buy(98).await?;
                ctx.say(131, "Thanks!$R;")
            }
            3 => gatling_gun(ctx).await,
            _ => Ok(()),
        }
    })
}

/// The 100,000 gold Gatling gun modification for a crafter carrying one. The appearance change itself is not part of
/// the script, so only the gold is taken.
async fn gatling_modification(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say(131, "The Gatling gun you brought is about to break.$R;I suggest you disassemble and reassemble it.$R;Also, here's a special service:$R;I can modify your Gatling gun,$R increasing its power.$R;$PWould you like to equip and modify your Gatling gun?$R;")?;
    match ctx.select("What would you like to do?", "", &["OK", "Forget it"]).await? {
        1 => {}
        2 => return ctx.say(131, TOO_BAD),
        _ => return Ok(()),
    }
    ctx.say(131, "Thanks$R;$RFor disassembly and modification,$R the fee is 100,000 gold total$R;")?;
    match ctx.select("Pay 100,000 gold for the modification?", "", &["Do it", "Don't"]).await? {
        1 => {}
        2 => return ctx.say(131, TOO_BAD),
        _ => return Ok(()),
    }
    if ctx.pc_mut(|pc| pc.gold())? <= 99999 {
        return ctx.say(131, "You don't have enough gold$R;");
    }
    ctx.play_sound(2030, false, 100, 50)?;
    ctx.say(131, "Pets change in appearance as they grow$R;$RPlease note$R;")?;
    match ctx.select("What would you like to do?", "", &["Do it", "Forget it"]).await? {
        1 => {
            // security: the gold is read again after the last menu, so gold spent meanwhile buys nothing
            if ctx.pc_mut(|pc| pc.gold())? < 100000 {
                return ctx.say(131, "You don't have enough gold$R;");
            }
            ctx.say(131, "Thanks$R;$RHere we go$R;")?;
            ctx.play_sound(4001, false, 100, 50)?;
            ctx.wait(5000)?;
            ctx.wait(1000)?;
            ctx.pc_mut(|pc| pc.set_gold(pc.gold() - 100000))?;
            ctx.say(131, "All done.$R;$REnjoy the power of your new Gatling gun!$R;")
        }
        2 => ctx.say(131, TOO_BAD),
        _ => Ok(()),
    }
}

/// Sells a Gatling gun for the sales permit and 300,000 gold, or explains the permit.
async fn gatling_gun(ctx: &mut ScriptCtx) -> ScriptResult {
    const NO_PERMIT: &str = "Looks like you don't have a permit$R;$RSorry, without a permit$R;I can't sell you a Gatling gun.$R;";
    match ctx.select("Do you have a permit?", "", &["Show permit", "What's a permit?"]).await? {
        1 => {
            if ctx.count_item(GATLING_PERMIT)? < 1 {
                return ctx.say(131, NO_PERMIT);
            }
            ctx.say(131, "Confirmed.$R;One Gatling gun costs 300,000 gold$R;")?;
            match ctx.select("300,000 gold, will you buy?", "", &["Buy", "Too expensive"]).await? {
                1 => {
                    if ctx.pc_mut(|pc| pc.gold())? <= 299999 {
                        return ctx.say(131, "Not enough gold$R;");
                    }
                    if !ctx.check_inventory(GATLING_GUN, 1)? {
                        return ctx.say(131, "Looks like your bag is too full, organize it and come back$R;");
                    }
                    // security: the permit is read again after the menu and taken before the gun is given
                    if ctx.count_item(GATLING_PERMIT)? < 1 {
                        return ctx.say(131, NO_PERMIT);
                    }
                    ctx.take_item(GATLING_PERMIT, 1)?;
                    ctx.pc_mut(|pc| pc.set_gold(pc.gold() - 300000))?;
                    ctx.give_item(GATLING_GUN, 1, 0, 0)?;
                    ctx.say(131, "Thanks,$R;it's heavy, be careful$R;")
                }
                2 => {
                    ctx.say(131, "Hmm, a bit pricey, isn't it.$R;This is a secret, don't tell anyone$R;I can offer you another deal$R;$PFrom now on, among the jobs I commission to you$R;if you successfully complete at least one$R;I'll give you a Gatling gun as a reward$R;How about it? This deal sound okay?$R;")?;
                    let (has_quest, remaining) = ctx.pc_mut(|pc| (pc.quest.is_some(), pc.quest_remaining()))?;
                    if has_quest {
                        return ctx.say(131, "Finish your current quest first$R;then come back$R;");
                    }
                    ctx.say(131, "This quest$R;consumes '3' quest points$R;")?;
                    if remaining < 3 {
                        return ctx.say(131, "When you've accumulated more than '3' quest points,$R;come find me again.$R;");
                    }
                    Ok(())
                }
                _ => Ok(()),
            }
        }
        2 => ctx.say(131, "The permit is the 'Gatling Sales Permit'$R;issued by the 'Contract Building'.$R;$RWithout the permit$R;I can't sell you a Gatling gun.$R;$PThe Contract Building is the big building above.$R;$RWant to go check it out?$R;"),
        _ => Ok(()),
    }
}

// ---- Great factory Lobby: Large factory Owner (11000557) --------------------------------------------------------

/// Large factory Owner (11000557), Great factory Lobby (map 30081000): a famous PC is asked to fight in the Southern
/// Dungeon, which opens the deputy's full menu.
pub const LARGE_FACTORY_OWNER: EventDef =
    event_def(11000557, "Script.M30081000.S11000557", EventKind::Npc, large_factory_owner);

fn large_factory_owner(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if lumeris_scripts_quests::main_story::hook(ctx).await? {
            return Ok(());
        }
        let (fame, talked, name) =
            ctx.pc_mut(|pc| (pc.fame(), pc.c_mask.test_flag(AYEFlags::TalkedToShopOwner), pc.name.clone()))?;
        if fame < 100 && !talked {
            ctx.say(131, "I don't know$R;")?;
            return ctx.say(131, &format!("{name}?$R;Never heard your name before!$R;Whatever, you don't seem trustworthy$R;Please leave$R;"));
        }
        if fame > 99 && !talked {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(AYEFlags::TalkedToShopOwner, true))?;
            return ctx.say(131, "Ah, listen to me!$R;Are you really an adventurer?$R;$RHave you considered helping me$R;drive back monsters in the 'Southern Dungeon'?$R;$PThat's the Southern Dungeon here$R;rich in mineral deposits$R;$RBut there are many fierce monsters$R;many people have been wounded$R;$PIf the company runs out of minerals$R;that won't do.$R;$RAlthough I can't pay you much$R;if you help, I'd be very grateful$R;$PThe guide here will$R;collect the defeated monsters$R;Now then, I'm counting on you$R;");
        }
        ctx.say(131, "What?$R;My voice is loud, it's annoying?$R;There's so much machinery here that it's noisy$R;so I have to speak louder$R;")
    })
}

// ---- Great factory Lobby: operators (11000296, 11000558, 11000297) ----------------------------------------------

/// Operator Dudi (11000296), Great factory Lobby (map 30081000): small talk with Operator Inzaghi.
pub const OPERATOR_DUDI: EventDef = event_def(11000296, "Script.M30081000.S11000296", EventKind::Npc, operator_dudi);

fn operator_dudi(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "I told you it's not that side,$R;it's the right side!!$R;")?;
        ctx.say_npc(11000297, 131, "All right,$R;leave it to them$R;")
    })
}

/// Operator Hush (11000558), Great factory Lobby (map 30081000): small talk.
pub const OPERATOR_HUSH: EventDef = event_def(11000558, "Script.M30081000.S11000558", EventKind::Npc, operator_hush);

fn operator_hush(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "Operating things$R;is really fun.$R;") })
}

/// Operator Inzaghi (11000297), Great factory Lobby (map 30081000): small talk.
pub const OPERATOR_INZAGHI: EventDef =
    event_def(11000297, "Script.M30081000.S11000297", EventKind::Npc, operator_inzaghi);

fn operator_inzaghi(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "Work is really fun$R;") })
}

// ---- Pio's House: Fio (11001187) ---------------------------------------------------------------------------------

/// Fio (11001187), Pio's House (map 30071001): says nothing and ends the dialog.
pub const FIO: EventDef = event_def(11001187, "Script.M30071000.S11001187", EventKind::Npc, fio);

fn fio(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { Ok(()) })
}

// ---- Power Control Room: Plantz (11000556), Franz (11000589), Sincere Gurudo (11000584) -------------------------

const OIL: u32 = 10000701;
const FRANZ: u32 = 11000589;
const GURUDO: u32 = 11000584;
const BOUQUETS: &str = "Could you deliver 10 'Bouquets'$R to the guild palace guide on the 4th floor$R of upper Acropolis?$R;$RI'm counting on you$R;";

/// Plantz (11000556), Power Control Room (map 30077000): small talk.
pub const PLANTZ: EventDef = event_def(11000556, "Script.M30077000.S11000556", EventKind::Npc, plantz);

fn plantz(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "We must inspect thoroughly!$R;") })
}

/// Franz (11000589), Power Control Room (map 30077001): the trader job change oil delivery.
pub const FRANZ_EVENT: EventDef = event_def(FRANZ, "Script.M30077001.S11000589", EventKind::Npc, franz);

fn franz(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(Job2X_12::CollectingBouquet))? {
            ctx.say_npc(FRANZ, 131, "Output 100%! Very healthy!$R;")?;
            return ctx.say_npc(GURUDO, 131, "Avoid excessive operation for now$R;$RIf there's any issue with the airflow$R come check on the condition$R;");
        }
        oil_delivery(ctx)
    })
}

/// Sincere Gurudo (11000584), Power Control Room (map 30077001): the trader job change oil delivery.
pub const SINCERE_GURUDO: EventDef = event_def(GURUDO, "Script.M30077001.S11000584", EventKind::Npc, sincere_gurudo);

fn sincere_gurudo(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { oil_delivery(ctx) })
}

/// During the trader job change, 10 Oil are handed over once and the bouquet delivery starts.
fn oil_delivery(ctx: &mut ScriptCtx) -> ScriptResult {
    let (started, collecting, gave) = ctx.pc_mut(|pc| {
        let m = &pc.c_mask;
        (m.test_flag(Job2X_12::JobChangeStarted), m.test_flag(Job2X_12::CollectingOil), m.test_flag(Job2X_12::GaveOil))
    })?;
    if !started {
        return Ok(());
    }
    if !collecting || gave {
        return ctx.say_npc(GURUDO, 131, BOUQUETS);
    }
    ctx.say_npc(FRANZ, 131, "Mr. Gurudu! Output's started up again$R Voltage is rising too$R;$RAh, it's alive now! And here I thought we were done!!$R;$RThis great power furnace is the heart of Iansaus$R If the heart stops, it'd be a disaster!$R;")?;
    ctx.say_npc(GURUDO, 131, "Hmm... finding excavated parts at the antique shop$R and reusing them seems to work nicely$R;$RThis is all thanks to your skill$R Let me give you a fine piece$R of Acropolis machinery as a reward$R;")?;
    ctx.say_npc(GURUDO, 131, "Ah, it's you$R Too late~! Too late!$R;$R...??$R;")?;
    if ctx.count_item(OIL)? < 10 {
        return ctx.say_npc(GURUDO, 131, "!!$R That isn't 10 'Oils'!!$R Bring it again!$R;");
    }
    ctx.take_item(OIL, 10)?;
    ctx.pc_mut(|pc| {
        pc.c_mask.set_flag(Job2X_12::GaveOil, true);
        pc.c_mask.set_flag(Job2X_12::CollectingBouquet, true);
        pc.c_mask.set_flag(Job2X_12::CollectingOil, false);
    })?;
    ctx.say_npc(GURUDO, 131, "Definitely 10 'Oils'$R No problem$R;$RDelivering goods exactly as ordered$R is the most important thing$R for us merchants$R;")?;
    ctx.say_npc(FRANZ, 131, "Ah, it's the apprentice?$R Thanks so much for the 'Petroleum'$R;$PThis 'Petroleum' is distilled and refined$R into lubricant for the great power furnace$R;$RI'm always indebted to Mr. Gurudu$R;$PMr. Gurudu$R has taken on quite a clever apprentice~$R;")?;
    ctx.say_npc(GURUDO, 131, "No no!! Far from it, don't praise me!$R;$RNow, the next place to deliver is...$R;Could you deliver 10 'Bouquets'$R to the guild palace guide on the 4th floor$R of upper Acropolis?$R;$PI'll head over later$R Counting on you!$R;")
}

// ---- Great Tatara Lobby: Operator Hans (11000300), Operator Steve (11000301) ------------------------------------

/// Operator Hans (11000300), Great Tatara Lobby (map 30082000): small talk.
pub const OPERATOR_HANS: EventDef = event_def(11000300, "Script.M30082000.S11000300", EventKind::Npc, operator_hans);

fn operator_hans(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "The boss is watching, really.$R;") })
}

/// Operator Steve (11000301), Great Tatara Lobby (map 30082000): small talk.
pub const OPERATOR_STEVE: EventDef =
    event_def(11000301, "Script.M30082000.S11000301", EventKind::Npc, operator_steve);

fn operator_steve(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "Ah, I really want to take a break$R;") })
}

// ---- Great Tatara Lobby: Steel factory Deputy (11000302) --------------------------------------------------------

const LIFE_CRYSTAL: u32 = 90000043;
const ENHANCE_NOTES: &str = "Enhancing weapons puts strain on the item.$R;Each piece of equipment can be enhanced 'ten times' at most.$R;The more you enhance, the more easily it is damaged,$R;so please be careful.$R;$PHowever, if it shatters during enhancement,$R;the service fee won't be refunded.$R;Please take note$R;But one or two enhancements won't shatter,$R;so don't worry.$R;$PAh! Also, equipment to enhance$R must be taken off,$R hand it over carefully$R;";

/// Steel factory Deputy (11000302), Great Tatara Lobby (map 30082000): forging, equipment enhancement, a one-time
/// Crystal of Life, and the quest counter and shop once the owner trusts the PC.
pub const STEEL_FACTORY_DEPUTY: EventDef =
    event_def(11000302, "Script.M30082000.S11000302", EventKind::Npc, steel_factory_deputy);

fn steel_factory_deputy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(AYEFlags::TalkedToSteelFactoryOwner))? {
            let opts = ["Forge Weapon", "Enhance Equipment", "Enhancement Notes", "Talk", "Do Nothing"];
            return match ctx.select("Welcome to the Steel Factory!", "", &opts).await? {
                1 => forge(ctx).await,
                2 => enhance_explanation(ctx).await,
                3 => ctx.say(131, ENHANCE_NOTES),
                4 => {
                    let name = ctx.pc_mut(|pc| pc.name.clone())?;
                    ctx.say(131, &format!("The boss only introduces quests$R;to famous adventurers$R;$P...You$R;{name}?$R;$P...don't seem qualified yet$R;Never heard of you!$R;Work more, gain more experience, then come back!$R;"))
                }
                _ => Ok(()),
            };
        }
        let opts = ["Quest Counter", "Buy", "Forge Weapon", "Enhance Equipment", "Enhancement Notes", "Do Nothing"];
        match ctx.select("Welcome to the Steel Factory!", "", &opts).await? {
            1 => ctx.handle_quest(45).await,
            2 => ctx.open_shop_buy(97).await,
            3 => forge(ctx).await,
            4 => enhance_explanation(ctx).await,
            5 => ctx.say(131, ENHANCE_NOTES),
            _ => Ok(()),
        }
    })
}

/// The forging menu: weapons, armor, metal refining and arrows.
async fn forge(ctx: &mut ScriptCtx) -> ScriptResult {
    let opts = ["Forge Weapon", "Forge Armor", "Refine Metal", "Forge 'Arrows'", "Don't forge"];
    match ctx.select("What will you do?", "", &opts).await? {
        1 => match ctx.select("What do you want to make?", "", &["Make Weapon", "Make Magic Wand", "Make Bow", "Cancel"]).await? {
            1 => ctx.synthese(2010, 10, false).await,
            2 => ctx.synthese(2021, 5, false).await,
            3 => ctx.synthese(2034, 5, false).await,
            _ => Ok(()),
        },
        2 => ctx.synthese(2017, 5, false).await,
        3 => ctx.synthese(2051, 3, false).await,
        4 => ctx.synthese(2035, 5, false).await,
        _ => Ok(()),
    }
}

/// The first visit explains enhancement; a PC with fame 10 or more gets one Crystal of Life; afterwards the enhance
/// window opens when the PC has the fee and a catalyst.
async fn enhance_explanation(ctx: &mut ScriptCtx) -> ScriptResult {
    if !ctx.pc_mut(|pc| pc.c_mask.test_flag(AYEFlags::HeardEnhanceExplanation))? {
        ctx.pc_mut(|pc| pc.c_mask.set_flag(AYEFlags::HeardEnhanceExplanation, true))?;
        ctx.say(131, "Is this your first time using$R;our equipment enhancement service?$R;Then let me give you a brief explanation, all right?$R;")?;
        match ctx.select("Hear the explanation?", "", &["Listen", "Don't listen"]).await? {
            1 => {
                ctx.say(131, "Equipment enhancement is a technique$R;to boost weapon or armor performance.$R;It's a technology unique to our company$R;$PTo receive this service$R;you must meet a few conditions.$R;$RFirst, you need a suitable catalyst 'item'$R;$PAlso, you must pay our company$R;a 'service fee of 5000 gold'$R;$PEquipment to enhance$R must be taken off,$R hand it over carefully$R;Different catalysts$R;yield different enhancement results.$R;$RPlease prepare$R;a catalyst suitable for your equipment.$R;")?;
                if ctx.pc_mut(|pc| pc.fame())? < 10 {
                    return ctx.say(131, "Since you've come all this way$R;let me give you a catalyst as a gift.$R;$P...$R;$PCustomer, you seem to be a beginner.$R;Your current equipment is still good enough$R;you don't need enhancement yet, do you?$R;Adventure more in the future,$R;and when you really need to enhance equipment$R;come back then.$R;$RI'll give you the gift then.$R;");
                }
            }
            2 if crystal_owed(ctx)? => return life_crystal(ctx),
            _ => {}
        }
        return Ok(());
    }
    if crystal_owed(ctx)? {
        return life_crystal(ctx);
    }
    ctx.say(131, "Each enhancement$R;costs 5000 gold service fee$R;$RThe fee is deducted automatically,$R;just make sure you have enough gold on hand.$R;")?;
    if ctx.pc_mut(|pc| pc.gold())? < 5000 {
        return ctx.say(131, "This service requires a 5000 gold service fee$R;Your current cash doesn't seem to be enough.$R;");
    }
    let mut catalysts = 0;
    for id in [LIFE_CRYSTAL, 90000044, 90000045, 90000046] {
        catalysts += ctx.count_item(id)?;
    }
    if catalysts == 0 {
        return ctx.say(131, "You don't have any catalyst items.$R;");
    }
    if !ctx.item_enhance(200000).await? {
        return ctx.say(131, "You don't have the material items.$R;");
    }
    Ok(())
}

/// The Crystal of Life is still owed: not yet given and fame above 9.
fn crystal_owed(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| !pc.c_mask.test_flag(AYEFlags::GotLifeCrystal) && pc.fame() > 9)
}

/// Gives the one-time Crystal of Life when it fits the bag.
fn life_crystal(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say(131, "Since you've come all this way$R;let me give you a catalyst as a gift.$R;")?;
    if !ctx.check_inventory(LIFE_CRYSTAL, 1)? {
        return ctx.say(131, "Organize your inventory and reduce items,$R;then come back.$R;");
    }
    // gift: one catalyst per PC, guarded by `GotLifeCrystal` set in this step
    ctx.give_item(LIFE_CRYSTAL, 1, 0, 0)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(AYEFlags::GotLifeCrystal, true))?;
    ctx.say(131, "This is the 'Crystal of Life'.$R;Using this$R;you can craft 'armor' that boosts maximum HP$R;$RGive it a try$R;")
}

// ---- Great Tatara Lobby: Steel factory Owner (11000299) ---------------------------------------------------------

const SYNTHESIS_REPORT: u32 = 10020762;
const PRESIDENT_LETTER: u32 = 10043083;
const UNKNOWN_ALLOY: u32 = 10011202;
const SYNTHESIS_MEDICINE: u32 = 10000510;
const BAG_FULL: &str = "Your inventory is too full, organize it and come back$R;";
const COUNTING: &str = "Then I'm counting on you$R;";

/// Steel factory Owner (11000299), Great Tatara Lobby (map 30082000): the Sinker synthesis medicine, unknown alloy and
/// test report deliveries, and the iron request that opens the deputy's full menu.
pub const STEEL_FACTORY_OWNER: EventDef =
    event_def(11000299, "Script.M30082000.S11000299", EventKind::Npc, steel_factory_owner);

fn sinker(ctx: &mut ScriptCtx, f: Sinker) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| pc.a_mask.test_flag(f))
}

fn steel_factory_owner(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(SYNTHESIS_REPORT)? >= 1 && sinker(ctx, Sinker::GotUnknownAlloy)? {
            return ctx.say(131, COUNTING);
        }
        if sinker(ctx, Sinker::AwaitingSynthesisReport)? {
            return give_report(ctx);
        }
        if ctx.count_item(PRESIDENT_LETTER)? >= 1 && sinker(ctx, Sinker::GotUnknownAlloy)? {
            ctx.say(131, "Ah, it's you$R;back so soon.$R;Thank you so much.$R;$RWhat? He has a letter for me?$R;")?;
            ctx.play_sound(2040, false, 100, 50)?;
            ctx.say(131, "Delivered the 'Letter for the President'.$R;")?;
            ctx.take_item(PRESIDENT_LETTER, 1)?;
            ctx.say(131, "Ah,$R;start over again?$R;...$R;$RIf Diomant requested it,$R;I can't refuse, but what to do?$R;$PWhatever, this concerns your honor and standing$R;this is the compiled synthesis test report,$R;please deliver it to the Farmers' Guild representative.$R;")?;
            return give_report(ctx);
        }
        if sinker(ctx, Sinker::GotUnknownAlloy)? {
            return ctx.say(131, "Be very careful,$R;deliver it to Diomant.$R;Don't forget the 'Amethyst' either.$R;$RIf anything happens$R;come back right away.$R;Counting on you$R;");
        }
        if sinker(ctx, Sinker::AwaitingUnknownAlloy)? {
            return give_alloy(ctx);
        }
        let got_drug = sinker(ctx, Sinker::GotCompoundDrug)?;
        if sinker(ctx, Sinker::RefusedHelp)? && got_drug {
            ctx.say(131, "Oh? Changed your mind?$R;")?;
            return ask_help(ctx).await;
        }
        if got_drug {
            ctx.say(131, "Who are you?$R;What? You're from the Farmers' Guild?$R;Ah, I've been waiting for you$R;Finally got it back safely!$R;")?;
            ctx.play_sound(2040, false, 100, 50)?;
            ctx.say(131, "Delivered 'Synthesis Medicine'$R;")?;
            ctx.say(131, "Let me run a test$R;wait a moment$R;")?;
            ctx.take_item(SYNTHESIS_MEDICINE, 1)?;
            ctx.wait(6000)?;
            ctx.say(131, "Synthesis test is finished$R;Sorry$R;I forgot you were waiting$R;$PAh! There's something else to tell you$R;another favor to ask,$R;how about it?$R;")?;
            return ask_help(ctx).await;
        }

        let (fame, talked, name) = ctx.pc_mut(|pc| {
            (pc.fame(), pc.c_mask.test_flag(AYEFlags::TalkedToSteelFactoryOwner), pc.name.clone())
        })?;
        if fame < 100 && !talked {
            ctx.say(131, "Who are you?$R;")?;
            return ctx.say(131, &format!("{name}?$R;Never heard of you, you don't seem trustworthy$R;Get going.$R;"));
        }
        if fame > 99 && !talked {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(AYEFlags::TalkedToSteelFactoryOwner, true))?;
            return ctx.say(131, "Over there at the Great Factory$R;they've bought up all the iron from the miners.$R;Here we can't even see a trace of iron$R;$RHmph! Infuriating$R;So I have something to ask you,$R;if you find 'Flame Iron',$R;'Ice Iron', 'Demon Iron', or 'Mirror Iron' in the dungeon,$R;would you bring them to my Steel Factory?$R;$PI'll definitely give you a reward.$R;$RI'll let the person in charge know$R;Just bring the items$R;and hand them to the person in charge.$R;Counting on you$R;");
        }
        ctx.say(131, "Hey!$R What are you doing not working?$R;")?;
        ctx.say_npc(11000300, 131, "Ah, sorry.$R;")
    })
}

/// Hands over the synthesis test report, or marks it as owed when the bag is full.
fn give_report(ctx: &mut ScriptCtx) -> ScriptResult {
    if !ctx.check_inventory(SYNTHESIS_REPORT, 1)? {
        ctx.say(131, BAG_FULL)?;
        return ctx.pc_mut(|pc| pc.a_mask.set_flag(Sinker::AwaitingSynthesisReport, true));
    }
    ctx.pc_mut(|pc| pc.a_mask.set_flag(Sinker::AwaitingSynthesisReport, false))?;
    // gift: owed for the president's letter just taken, or once while `AwaitingSynthesisReport` (cleared above) is set
    ctx.give_item(SYNTHESIS_REPORT, 1, 0, 0)?;
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.say(131, "Received 'Synthesis Test Report'$R;")?;
    ctx.say(131, COUNTING)
}

/// Asks the PC to carry the alloy to Diomant.
async fn ask_help(ctx: &mut ScriptCtx) -> ScriptResult {
    match ctx.select("Help out?", "", &["Let me help!", "Refuse"]).await? {
        1 => {
            ctx.say(131, "Thank you$R;Then please deliver this alloy$R;to Diomant at the Morgan Merchants' Guild HQ$R;")?;
            // security: the alloy flag is read again after the menu, so a second run waiting in the same menu gets
            // no second alloy
            if sinker(ctx, Sinker::GotUnknownAlloy)? {
                return Ok(());
            }
            give_alloy(ctx)
        }
        2 => {
            ctx.pc_mut(|pc| pc.a_mask.set_flag(Sinker::RefusedHelp, true))?;
            ctx.say(131, "Is that so?$R;")
        }
        _ => Ok(()),
    }
}

/// Hands over the unknown alloy, or marks it as owed when the bag is full.
fn give_alloy(ctx: &mut ScriptCtx) -> ScriptResult {
    if !ctx.check_inventory(UNKNOWN_ALLOY, 1)? {
        ctx.say(131, BAG_FULL)?;
        return ctx.pc_mut(|pc| pc.a_mask.set_flag(Sinker::AwaitingUnknownAlloy, true));
    }
    // gift: the delivery item, once: `GotUnknownAlloy` set in this step ends every path that leads here
    ctx.give_item(UNKNOWN_ALLOY, 1, 0, 0)?;
    ctx.pc_mut(|pc| {
        pc.a_mask.set_flag(Sinker::AwaitingUnknownAlloy, false);
        pc.a_mask.set_flag(Sinker::GotUnknownAlloy, true);
    })?;
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.say(131, "Received 'Unknown Alloy'$R;")?;
    ctx.say(131, "I'm counting on this too.$R;Got an order from Diomant$R;to make accessories.$R;But one of the materials, 'Amethyst'$R;hasn't been bought yet.$R;Could you find me some 'Amethyst'?$R;The alloy is very precious,$R;please be very careful,$R;$RIf anything happens$R;come back right away.$R;Counting on you$R;")
}

// ---- Iron City Appraisal Shop: Appraiser (11000273) --------------------------------------------------------------

/// Appraiser (11000273), Iron City Appraisal Shop (map 30011003): first-talk introduction, then item appraisal.
pub const APPRAISER: EventDef = event_def(11000273, "Script.M30011003.S11000273", EventKind::Npc, appraiser);

fn appraiser(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(World_01::TalkedToAppraiser))? {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(World_01::TalkedToAppraiser, true))?;
            return ctx.say_t(131, "Hello! I am the 'Appraiser'.$R;$RThere's a saying: an old horse knows the way.$R;$PI use my long life experience$R;to 'Appraise' unidentified items.$R;$PWhen you find unidentified items,$R;bring them to me.$R;", "Appraiser");
        }
        ctx.identify().await
    })
}

// ---- Iron City Appraisal Shop: Item Refiner (11000272) -----------------------------------------------------------

const REFINER: &str = "Item Refiner";

/// Item Refiner (11000272), Iron City Appraisal Shop (map 30011003): hair tonic tutorial, treasure boxes, synthesis
/// and the repair toolbox shop.
pub const ITEM_REFINER: EventDef = event_def(11000272, "Script.M30011003.S11000272", EventKind::Npc, item_refiner);

fn item_refiner(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (tonic_done, talked, level) = ctx.pc_mut(|pc| {
            (
                pc.c_mask.test_flag(World_01::HairTonicQuestDone),
                pc.c_mask.test_flag(World_01::TalkedToItemRefiner),
                pc.level(),
            )
        })?;
        if !tonic_done {
            return hair_tonic_quest(ctx).await;
        }
        if !talked {
            return refiner_first_talk(ctx).await;
        }
        let (free, money) = if level < 16 { ("free", 0) } else { ("100 gold", 100) };
        let box_opt = format!("Open Treasure Box ({free})");
        let opts =
            [box_opt.as_str(), "Refine Item", "Medicine Synthesis", "Wood Processing", "Buy Repair Toolbox", "Cancel"];
        match ctx.select("What to do?", "", &opts).await? {
            1 => {
                let paid = ctx.pc_mut(|pc| {
                    if pc.gold() < money {
                        return false;
                    }
                    pc.set_gold(pc.gold() - money);
                    true
                })?;
                if paid { ctx.open_treasure_box().await } else { ctx.say(131, "Not enough funds!$R;") }
            }
            2 => ctx.synthese(2009, 4, false).await,
            3 => ctx.synthese(2022, 5, false).await,
            4 => ctx.synthese(2020, 3, false).await,
            5 => ctx.open_shop_buy(6).await,
            _ => Ok(()),
        }
    })
}

/// The Item Refiner introduces himself and answers questions until "Nothing to ask".
async fn refiner_first_talk(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(World_01::TalkedToItemRefiner, true))?;
    ctx.say_t(131, "I am the 'Item Refiner'$R;dispatched by the 'Guild Council'$R;of 'Acropolis'.$R;$PI'm responsible for handling the 'Refinement' and 'Synthesis' of items,$R;and besides that,$R;also opening 'Treasure Boxes'.$R;$RIf there's a 'Treasure Box' that won't open,$R;bring it to me!$R;", REFINER)?;
    let opts = [
        "What is 'Refinement'?",
        "What is 'Synthesis'?",
        "How to request 'Refinement' and 'Synthesis'",
        "What is a 'Treasure Box'?",
        "Nothing to ask",
    ];
    let mut selection = ctx.select("Anything you'd like to ask?", "", &opts).await?;
    while selection != 5 {
        match selection {
            1 => ctx.say_t(131, "'Refinement'$R;is the process of removing impurities from items,$R;turning them into more useful materials.$R;$PIf you are a 'Production-class job',$R;one day,$R;you'll be able to do this yourself.$R;$PIn addition,$R;it also has the effect of reducing 'weight' and 'volume',$R;so when you want to transport items,$R;learning 'Refinement' will be quite handy!$R;", REFINER)?,
            2 => ctx.say_t(131, "'Synthesis'$R;means using 2 or more items$R;to create a new item.$R;$RWhat I'm in charge of is$R;'Medicine Synthesis' and 'Wood Processing'.$R;$P'Medicine Synthesis' is mixing medicinal$R;powders and liquids together$R;to create medicines with better effects.$R;$R'Wood Processing' is the method of$R;processing wood materials into other shaped parts.$R;$PIf you are a 'Production-class job',$R;by using different skills,$R;you can perform different syntheses,$R;and complete it yourself.$R;", REFINER)?,
            3 => ctx.say_t(131, "The way to request is simple!$R;$RWith the materials in hand,$R;just talk to me.$R;$PWith the materials you carry,$R;I'll tell you the recipes you can$R;'Refine' or 'Synthesize'.$R;$RThen decide what and how many to make,$R;and press 'OK'.$R;$PWhen items are insufficient,$R;I'll tell you what's missing.$R;$RUse that as a reference!$R;$P'Refinement' and 'Synthesis'$R;may both fail.$R;$RTo prevent failure,$R;preparing extra materials$R;will give you peace of mind.$R;", REFINER)?,
            4 => ctx.say_t(131, "A 'Treasure Box'$R;is a box found in fields or dungeons,$R;containing items.$R;$PVarious items are inside,$R;but unless opened,$R;no one knows what's inside.$R;$RAh! You can also sell them unopened!$R;$PThere are three types of 'Treasure Boxes':$R;'Wooden Box', 'Treasure Chest', 'Container'.$R;$REspecially the 'Container',$R;which is a product of the Mechanical Era.$R;$RInside are valuable items called 'Excavated Goods'!$R;$POpening 1 'Treasure Box' costs 100 gold,$R;but there's a special bonus for beginners!$R;$RAll free up to LV16,$R;so feel free to bring them in!$R;", REFINER)?,
            _ => {}
        }
        selection = ctx.select("Anything you'd like to ask?", "", &opts).await?;
    }
    Ok(())
}

/// The beginner hair tonic tutorial: hands out the three ingredients once and offers the medicine synthesis.
async fn hair_tonic_quest(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.pc_mut(|pc| pc.c_mask.test_flag(World_01::HairTonicQuestStarted))? {
        ctx.pc_mut(|pc| pc.c_mask.set_flag(World_01::HairTonicQuestDone, true))?;
        return ctx.say_t(131, "All done, want to take a look?$R;$RBy synthesizing this way,$R;you can make interesting things.$R;$RGo experience various syntheses yourself!$R;", REFINER);
    }
    ctx.say_t(131, "Hello, I am the Item Refiner.$R;$RWe currently have a giveaway event$R;for beginners that hands out items.$R;$PWould you like to try a synthesis?$R;", REFINER)?;
    match ctx.select("What will you do?", "", &["Try it", "Don't"]).await? {
        1 => {
            if !(ctx.check_inventory(10000604, 1)?
                && ctx.check_inventory(10001905, 1)?
                && ctx.check_inventory(10035400, 1)?)
            {
                return ctx.say_t(131, "Hmm?$R;$RI cannot give you the items!$R;Reduce what you're carrying and come back!$R;", REFINER);
            }
            // security: the started flag is read again after the menu, so a second run that waited in the same menu
            // gives nothing
            if ctx.pc_mut(|pc| pc.c_mask.test_flag(World_01::HairTonicQuestStarted))? {
                return Ok(());
            }
            ctx.pc_mut(|pc| pc.c_mask.set_flag(World_01::HairTonicQuestStarted, true))?;
            ctx.play_sound(2040, false, 100, 50)?;
            // gift: the tutorial ingredients, once, guarded by `HairTonicQuestStarted` set above in this step
            ctx.give_item(10000604, 1, 0, 0)?;
            // gift: the tutorial ingredients, once, guarded by `HairTonicQuestStarted`
            ctx.give_item(10001905, 1, 0, 0)?;
            // gift: the tutorial ingredients, once, guarded by `HairTonicQuestStarted`
            ctx.give_item(10035400, 1, 0, 0)?;
            ctx.say_npc_t(0, 65535, "Obtained 'Honey',$R;'Bark Essence',$R;'Resurrection Potion'!$R;", " ")?;
            ctx.say_t(131, "What we'll make this time is$R;a mysterious potion that makes hair grow rapidly,$R;'Hair Tonic'.$R;$PThe well-moisturizing 'Honey'$R;dropped by Killer Bees!$R;$RGrowing on small trees,$R;the 'Bark Essence' that makes hair$R;soft and shiny!$R;$PAnd the 'Resurrection Potion'$R;that revives dead hair follicles!$R;$PUse the 'Medicine Synthesis' skill$R;with these items, give it a try?$R;", REFINER)?;
            match ctx.select("What will you do?", "", &["Try it", "Just take the items"]).await? {
                1 => ctx.synthese(2022, 5, false).await,
                2 => {
                    ctx.pc_mut(|pc| {
                        pc.c_mask.set_flag(World_01::HairTonicQuestDone, true);
                        // intentional: fame 0 wraps and `set_fame` turns it back into 0
                        pc.set_fame(pc.fame().wrapping_sub(1));
                    })?;
                    ctx.say_t(131, "How cruel...QAQ!$R;", REFINER)
                }
                _ => Ok(()),
            }
        }
        2 => ctx.pc_mut(|pc| pc.c_mask.set_flag(World_01::HairTonicQuestDone, true)),
        _ => Ok(()),
    }
}

// ---- Iron City Tavern: Cafe Clerk (11000390), Gourmet (11000389) ------------------------------------------------

const MENU: u32 = 10020101;
const STRAW_HAT: u32 = 50023500;
const THANKS_HAT: u32 = 50062750;
const ORGANIZE: &str = "To give you the reward,$R;please go organize your inventory$R;";
const ORDER: &str = "Hey,$R;is the food I ordered going to take much longer?$R;";
const CRUNCH: &str = "Crunch crunch...$R;The texture is really...$R;Crunch crunch...$R;So fluffy... mmm... delicious......$R;Crunch crunch...$R;";
const FULL: &str = "Just looking at it makes me feel full.$R;";

/// The dishes on the gourmet's menu, one of each.
const FOODS: [u32; 22] = [
    10001600, 10004500, 10007750, 10002208, 10002205, 10006150, 10006200, 10033900, 10033902, 10001700, 10006550,
    10008850, 10008950, 10034400, 10004050, 10006800, 10008451, 10007100, 10009450, 10037450, 10002350, 10009300,
];

/// Cafe Clerk (11000390), Iron City Tavern (map 30010003): the gourmet's food order for level 45+ farmers, alchemists
/// and marionettists, rewarded with a hat.
pub const CAFE_CLERK: EventDef = event_def(11000390, "Script.M30010003.S11000390", EventKind::Npc, cafe_clerk);

fn cafe_clerk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (level, job, m) = ctx.pc_mut(|pc| (pc.level(), pc.job, pc.c_mask.clone()))?;
        if level <= 44 || !matches!(job, PcJob::FARMASIST | PcJob::ALCHEMIST | PcJob::MARIONEST) {
            ctx.say(190, CRUNCH)?;
            return ctx.say(131, FULL);
        }
        if m.test_flag(AYEFlags::CollectQuestDone) {
            ctx.say(190, CRUNCH)?;
            return ctx.say(131, FULL);
        }
        if m.test_flag(AYEFlags::CollectingDone) {
            return food_reward(ctx, ORGANIZE);
        }
        if m.test_flag(AYEFlags::CollectQuestStarted) {
            for id in FOODS {
                if ctx.count_item(id)? < 1 {
                    ctx.say(190, ORDER)?;
                    return ctx.say(131, "Yes yes... please wait a moment!$R;$R...I'm begging you$R;please bring it over quickly$R;");
                }
            }
            for id in FOODS {
                ctx.take_item(id, 1)?;
            }
            // intentional: the menu is taken only when still held; the order does not need it
            if ctx.count_item(MENU)? >= 1 {
                ctx.take_item(MENU, 1)?;
            }
            ctx.pc_mut(|pc| pc.c_mask.set_flag(AYEFlags::CollectingDone, true))?;
            ctx.say(131, "Ah, I can smell it.$R;All the food is ready$R;Thank you!$R;")?;
            ctx.say(131, "Delivered the food$R;")?;
            return food_reward(ctx, "To give you the reward,$R;please organize your inventory first$R;");
        }
        ctx.say(190, ORDER)?;
        ctx.say(131, "I've never seen anyone eat so much before$R;please help me$R;I beg you, bring over the food on the menu,$R;$Rour pantry is already empty.$R;")?;
        if ctx.select("What will you do?", "", &["No", "OK"]).await? != 2 {
            return Ok(());
        }
        // security: the started flag is read again after the menu, so a second run waiting in the same menu gets no
        // second menu
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(AYEFlags::CollectQuestStarted))? {
            return Ok(());
        }
        if !ctx.check_inventory(MENU, 1)? {
            return ctx.say(131, "Thank you$R;$RHere's the menu$R;Please organize your inventory$R;");
        }
        // gift: the order menu, once, guarded by `CollectQuestStarted` set in this step
        ctx.give_item(MENU, 1, 0, 0)?;
        ctx.pc_mut(|pc| pc.c_mask.set_flag(AYEFlags::CollectQuestStarted, true))?;
        ctx.say(131, "Thank you$R;$RHere's that customer's order$R;Now... I'm counting on you!$R;")
    })
}

/// The hat for the delivered food: the straw hat for a female PC, the other hat otherwise. `male_full` is the
/// full-bag line for a male PC.
fn food_reward(ctx: &mut ScriptCtx, male_full: &str) -> ScriptResult {
    let female = ctx.pc_mut(|pc| pc.gender == PcGender::Female)?;
    let (item, thanks, full) = if female {
        (STRAW_HAT, "This is a token of my gratitude,$R;a straw hat I made myself.$R;$RMy mom taught me how to make it$R;I hope you like it$R;", ORGANIZE)
    } else {
        (THANKS_HAT, "This is a token of my gratitude,$R;I hope you like it$R;", male_full)
    };
    if !ctx.check_inventory(item, 1)? {
        return ctx.say(131, full);
    }
    ctx.pc_mut(|pc| pc.c_mask.set_flag(AYEFlags::CollectQuestStarted, true))?;
    // gift: owed for the food delivered, once: `CollectQuestDone` is set right after
    ctx.give_item(item, 1, 0, 0)?;
    // security: `CollectQuestDone` ends the order, so the hat is handed out only once
    ctx.pc_mut(|pc| pc.c_mask.set_flag(AYEFlags::CollectQuestDone, true))?;
    ctx.say(131, thanks)
}

/// Gourmet (11000389), Iron City Tavern (map 30010003): small talk.
pub const GOURMET: EventDef = event_def(11000389, "Script.M30010003.S11000389", EventKind::Npc, gourmet);

fn gourmet(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(190, "Drip drip...$R;") })
}

// ---- Iron City Shop: Guild Merchant (11000281) -------------------------------------------------------------------

const GUILD_MERCHANT_TITLE: &str = "Guild Merchant";

/// Guild Merchant (11000281), Iron City Shop (map 30060003): shop 92, bank, the Iron South warehouse for 100 gold and
/// Token Jewels.
pub const GUILD_MERCHANT: EventDef =
    event_def(11000281, "Script.M30060003.S11000281", EventKind::Npc, guild_merchant_iron_city);

fn guild_merchant_iron_city(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(guild_merchant(ctx, 92, 100, WarehousePlace::FederalOfIronSouth))
}

/// The guild merchant menu: buy and sell in `shop`, the bank, the warehouse at `place` for `ware_fee` gold, and the
/// Token Jewel service.
async fn guild_merchant(ctx: &mut ScriptCtx, shop: u32, ware_fee: i64, place: WarehousePlace) -> ScriptResult {
    let fee = if ware_fee > 0 { format!("{ware_fee} gold") } else { "free".to_string() };
    let ware = format!("Use warehouse ({fee})");
    let opts = ["Buy", "Sell", "Bank deposit", "Bank withdraw", ware.as_str(), "'Token Jewel' service", "Nothing"];
    match ctx.select("What would you like to do?", "", &opts).await? {
        1 => ctx.open_shop_buy(shop).await?,
        2 => ctx.open_shop_sell(shop).await?,
        3 => ctx.bank(true).await?,
        4 => ctx.bank(false).await?,
        5 => {
            let paid = ctx.pc_mut(|pc| {
                if pc.gold() < ware_fee {
                    return false;
                }
                pc.set_gold(pc.gold() - ware_fee);
                true
            })?;
            if paid {
                ctx.open_ware_house(place).await?;
            } else {
                ctx.say_t(131, "Not enough funds!$R;", GUILD_MERCHANT_TITLE)?;
            }
        }
        6 => lumeris_scripts::bases::token_jewel_service(ctx).await?,
        _ => {}
    }
    ctx.say_t(131, "Welcome back next time!$R;", GUILD_MERCHANT_TITLE)
}

pub static EVENTS: &[EventDef] = &[
    LARGE_FACTORY_DEPUTY,
    LARGE_FACTORY_OWNER,
    OPERATOR_DUDI,
    OPERATOR_HUSH,
    OPERATOR_INZAGHI,
    FIO,
    PLANTZ,
    FRANZ_EVENT,
    SINCERE_GURUDO,
    OPERATOR_HANS,
    OPERATOR_STEVE,
    STEEL_FACTORY_DEPUTY,
    STEEL_FACTORY_OWNER,
    APPRAISER,
    ITEM_REFINER,
    CAFE_CLERK,
    GOURMET,
    GUILD_MERCHANT,
];
