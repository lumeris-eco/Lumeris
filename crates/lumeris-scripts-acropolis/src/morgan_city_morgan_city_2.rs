//! Morgo: the city shops, the recycle device, the revival warrior, the trash cans, the welcome bunny, Shotte, the
//! waiting woman, the mercenary corps, the partner tavern, the state smelteries and the Fighter Guild branch.

use std::sync::OnceLock;

use futures::future::BoxFuture;
use lumeris_db::actor::ActorPc;
use lumeris_db::global::PcJob;
use lumeris_map_core::pc::today;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, QuestTexts, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::{LightTower, MorgFlags};

use crate::agopolis_city_downtown_6::TRASH_CAN_01 as TRASH_CAN;
use crate::aion_city_aion_city_lower_2::WELCOME_BUNNY as BUNNY;
use crate::aion_city_aion_city_upper_1::RECYCLE_DEVICE as RECYCLE;

/// An event whose NPC has nothing to say: the click only ends the dialog.
fn nothing(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

/// Buy / sell menu of `shop`.
async fn buy_sell(ctx: &mut ScriptCtx, title: &str, shop: u32) -> ScriptResult {
    match ctx.select(title, "", &["Buy", "Sell", "Nothing"]).await? {
        1 => ctx.open_shop_buy(shop).await,
        2 => ctx.open_shop_sell(shop).await,
        _ => Ok(()),
    }
}

// ---- Morgo: Pharmacy (11000834) -----------------------------------------------------------------------------------

/// Pharmacy (11000834), Morgo (map 10060000): shop 170.
pub const PHARMACY: EventDef = event_def(11000834, "Script.M10060000.S11000834", EventKind::Npc, pharmacy);

fn pharmacy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { buy_sell(ctx, "Need anything?", 170).await })
}

// ---- Morgo: Recycle Device (11003349) -----------------------------------------------------------------------------

/// Recycle Device (11003349), Morgo (map 10060000): recycle delivery, ECO Medal exchange, the world gauge and the
/// trip to the Secret Place.
pub const RECYCLE_DEVICE: EventDef =
    event_def(11003349, "Script.M10060000.S11003349", EventKind::Npc, RECYCLE.on_event);

// ---- Morgo: Revival Warrior (11000845) ----------------------------------------------------------------------------

const MORGO_MAP: u32 = 10060000;

/// Revival Warrior (11000845), Morgo (map 10060000): sets the save point and registers a Warp Key E destination.
pub const REVIVAL_WARRIOR: EventDef =
    event_def(11000845, "Script.M10060000.S11000845", EventKind::Npc, revival_warrior_morgo);

/// The warrior's save spot, drawn once per server run from x 161..=165, y 145..=149.
static WARRIOR_SPOT: OnceLock<(u8, u8)> = OnceLock::new();

fn revival_warrior_morgo(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (x, y) = match WARRIOR_SPOT.get() {
            Some(&spot) => spot,
            None => {
                let spot = (ctx.random(161, 165)? as u8, ctx.random(145, 149)? as u8);
                *WARRIOR_SPOT.get_or_init(|| spot)
            }
        };
        revival_warrior(ctx, MORGO_MAP, x, y).await
    })
}

/// Character string var holding the Warp Key E destinations as `map:x:y` entries joined by `;`.
const WARP_KEY_POINTS: &str = "WarpKeyPoints";

/// The registered Warp Key E destinations, first entry per map, malformed entries skipped.
fn warp_key_points(pc: &ActorPc) -> Vec<(u32, u8, u8)> {
    let mut out: Vec<(u32, u8, u8)> = Vec::new();
    for entry in pc.c_str[WARP_KEY_POINTS].split(';') {
        let f: Vec<&str> = entry.split(':').collect();
        if f.len() < 3 {
            continue;
        }
        if let (Ok(m), Ok(x), Ok(y)) = (f[0].parse::<u32>(), f[1].parse::<u8>(), f[2].parse::<u8>())
            && !out.iter().any(|p| p.0 == m)
        {
            out.push((m, x, y));
        }
    }
    out
}

/// Adds `map` as a Warp Key E destination unless it is already registered.
fn register_warp_key_point(pc: &mut ActorPc, map: u32, x: u8, y: u8) {
    let mut list = warp_key_points(pc);
    if list.iter().any(|p| p.0 == map) {
        return;
    }
    list.push((map, x, y));
    let s: Vec<String> = list.iter().map(|(m, x, y)| format!("{m}:{x}:{y}")).collect();
    pc.c_str[WARP_KEY_POINTS] = s.join(";");
}

/// The revival warrior: save point and Warp Key E registration at `map` (`x`, `y`).
async fn revival_warrior(ctx: &mut ScriptCtx, map: u32, x: u8, y: u8) -> ScriptResult {
    const TITLE: &str = "Resurrection Warrior";
    let save_map = ctx.pc_mut(|pc| pc.save_map)?;
    let old_save = ctx.get_map_name(save_map)?;
    let new_save = ctx.get_map_name(map)?;
    if old_save.is_empty() {
        ctx.set_home_point(map, x, y)?;
        ctx.pc_mut(|pc| register_warp_key_point(pc, map, x, y))?;
        return ctx.say_t(131, &format!("Save point set to$R;'{new_save}'!$R;"), TITLE);
    }
    let (saved_here, registered) =
        ctx.pc_mut(|pc| (pc.save_map == map, warp_key_points(pc).iter().any(|p| p.0 == map)))?;
    let op_save = if saved_here { "Already saved here".to_string() } else { format!("Save here ('{new_save}')") };
    let op_warp = if registered { "Already a Warp Key E point" } else { "Register as Warp Key E point" };
    ctx.say_t(
        131,
        &format!("Your current save point is$R;'{old_save}'.$R;$PWhat would you like to do here at$R;'{new_save}'?$R;"),
        TITLE,
    )?;
    match ctx.select(&format!("What to do at '{new_save}'?"), "", &[&op_save, op_warp, "Nothing"]).await? {
        1 if !saved_here => {
            ctx.set_home_point(map, x, y)?;
            ctx.say_t(131, &format!("Save point set to$R;'{new_save}'!$R;"), TITLE)
        }
        2 if !registered => {
            ctx.pc_mut(|pc| register_warp_key_point(pc, map, x, y))?;
            ctx.say_t(131, "Registered!$R;You can now warp here with Warp Key E.", TITLE)
        }
        _ => Ok(()),
    }
}

// ---- Morgo: Smuggling Route Old Man (11001468) --------------------------------------------------------------------

/// Smuggling Route Old Man (11001468), Morgo (map 10060000): nothing to say.
pub const SMUGGLING_ROUTE_OLD_MAN: EventDef =
    event_def(11001468, "Script.M10060000.S11001468", EventKind::Npc, nothing);

// ---- Morgo: Trash Cans (12000132-12000137) ------------------------------------------------------------------------

/// Trash Can (12000132), Morgo (map 10060000): takes any item as trash.
pub const TRASH_CAN_1: EventDef = event_def(12000132, "Script.M10060000.S12000132", EventKind::Npc, TRASH_CAN.on_event);
/// Trash Can (12000133), Morgo (map 10060000): takes any item as trash.
pub const TRASH_CAN_2: EventDef = event_def(12000133, "Script.M10060000.S12000133", EventKind::Npc, TRASH_CAN.on_event);
/// Trash Can (12000134), Morgo (map 10060000): takes any item as trash.
pub const TRASH_CAN_3: EventDef = event_def(12000134, "Script.M10060000.S12000134", EventKind::Npc, TRASH_CAN.on_event);
/// Trash Can (12000135), Morgo (map 10060000): takes any item as trash.
pub const TRASH_CAN_4: EventDef = event_def(12000135, "Script.M10060000.S12000135", EventKind::Npc, TRASH_CAN.on_event);
/// Trash Can (12000136), Morgo (map 10060000): takes any item as trash.
pub const TRASH_CAN_5: EventDef = event_def(12000136, "Script.M10060000.S12000136", EventKind::Npc, TRASH_CAN.on_event);
/// Trash Can (12000137), Morgo (map 10060000): takes any item as trash.
pub const TRASH_CAN_6: EventDef = event_def(12000137, "Script.M10060000.S12000137", EventKind::Npc, TRASH_CAN.on_event);

// ---- Morgo: Waiting Adventurer (11000856) -------------------------------------------------------------------------

/// Waiting Adventurer (11000856), Morgo (map 10060000): asks whether the Tower of Light garden boards here.
pub const WAITING_ADVENTURER: EventDef =
    event_def(11000856, "Script.M10060000.S11000856", EventKind::Npc, waiting_adventurer);

fn waiting_adventurer(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Excuse me$R;Could I ask you something?$R;$RTo board the Flying Garden to the \"Tower of Light\",$R;is this where I get on?$R;")?;
        match ctx.select("Is this where the Flying Garden$R to the Tower of Light boards?", "", &["Yes", "No"]).await? {
            1 => ctx.say(131, "I see!$R;What on earth are those guys doing?$R;$RKeeping me waiting so long!$R;$POh well... thanks for telling me$R;"),
            2 => ctx.say(131, "Really? Are you sure?$R;Oh dear... seems I've come to the wrong place...$R;$ROh dear... what should I do$R;"),
            _ => Ok(()),
        }
    })
}

// ---- Morgo: Waiting Woman (11000844) ------------------------------------------------------------------------------

const POCKET_WATCH: u32 = 10024680;

/// Waiting Woman (11000844), Morgo (map 10060000): tells her story and takes the pocket watch from the Tower of
/// Light.
pub const WAITING_WOMAN: EventDef = event_def(11000844, "Script.M10060000.S11000844", EventKind::Npc, waiting_woman);

fn waiting_woman(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(LightTower::PocketWatchGiven))? {
            return ctx.say(131, "Listening to the pocket watch's ticking$R;I feel like he's right beside me$R;$RThank you so much...$R;");
        }
        if ctx.count_item(POCKET_WATCH)? > 0 {
            ctx.take_item(POCKET_WATCH, 1)?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(LightTower::PocketWatchGiven, true))?;
            return ctx.say(131, "Ah! This is? It's his...$R;Where did you get this?$R;$RI see... So you went to that tower$R;$PThank you... thank you so much$R;$RYes, he must be my deceased love.$R;So it happened long ago...$R;$PThis pocket watch has no hands, right?$R;I have those hands here$R;$PBefore he went to the tower, under this tree$R;he entrusted them to me...$R;$RWhenever I cried in sadness, holding the hands,$R;time seemed to stand still$R;\"It's okay... I'll be back soon...\"$R;He said this and left...$R;$PNow this watch can run again$R;Thank you... thank you so much$R;");
        }
        ctx.say(131, "Hello there, little one$R;$RAsking what I'm doing?$R;$PI'm waiting for someone$R;$RWe promised long ago$R;to meet under this tree$R;$RWould you like to hear my story?$R;")?;
        if ctx.select("Listen to grandma's story?", "", &["Listen", "Don't Listen"]).await? == 1 {
            ctx.say(131, "So you want to hear it?$R;$RWest of here$R;there's an unfinished building$R;from the age of mechanical civilization$R;$PNow there's nothing, just ruins!$R;$RBack when Morgo and Aiensaus$R;were still allied, they planned to rebuild it$R;$PThe people of Aiensaus$R;wanted to finish it$R;to show off their technical abilities to the world$R;$PAt that time, all the residents of Morgo$R;worked hard to rebuild that tower$R;$RMy love was one of them$R;$PWhen he left me, he made a promise$R;$Rin this very place...$R;to meet under this tree$R;$PBut he never came back$R;I just heard there was a big accident at the tower,$R;and he got caught up in it$R;$RI... I... was so heartbroken$R;I just couldn't believe it$R;$PI thought of going to find him$R;but after the accident$R;monsters appeared in the tower, no one could go in...$R;$RNow I can only wait here for him to return$R;$PThough I know he won't come back$R;$Rthis place is$R;very important to me.$R;$PSigh... thank you for listening to my story$R;$RI'll always be here,$R;come visit me again$R;")?;
        }
        Ok(())
    })
}

// ---- Morgo: Welcome Bunny (11001899) ------------------------------------------------------------------------------

/// Welcome Bunny (11001899), Morgo (map 10060000): takes a Rainbow Key from a PC who has been to ECO City and sends
/// it back there; a GM goes for free.
pub const WELCOME_BUNNY: EventDef = event_def(11001899, "Script.M10060000.S11001899", EventKind::Npc, BUNNY.on_event);

// ---- Morgo: Shotte (11000821) -------------------------------------------------------------------------------------

const MEAT_SKEWERS: u32 = 10006550;

/// Shotte (11000821), Morgo (map 10060000): eats Tasty Meat Skewers and once gives a skill point as thanks.
pub const SHOTTE: EventDef = event_def(11000821, "Script.M10060000.S11000821", EventKind::Npc, shotte);

/// True once Shotte has given any of his skill points.
fn shotte_thanked(pc: &ActorPc) -> bool {
    pc.c_mask.test_flag(MorgFlags::GotBasicJob)
        || pc.c_mask.test_flag(MorgFlags::GotTechJob)
        || pc.c_mask.test_flag(MorgFlags::GotExpertJob)
}

fn shotte(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Grumble grumble~$R;")?;
        ctx.say_t(255, "Looks hungry$R;", "")?;
        if ctx.count_item(MEAT_SKEWERS)? <= 0 {
            return Ok(());
        }
        if ctx.select("What to do?", "", &["Do Nothing", "Give Tasty Meat Skewers"]).await? != 2 {
            return Ok(());
        }
        // security: the skewers are taken after the menu; without them the talk ends here
        ctx.take_item(MEAT_SKEWERS, 1)?;
        ctx.say(131, "Gulp!$R;")?;
        ctx.say_t(255, "Shotte happily ate the 'Tasty Meat Skewers'$R;", "")?;
        ctx.say(131, "Woof woof!!$R;")?;
        let (thanked, job) = ctx.pc_mut(|pc| (shotte_thanked(pc), pc.job))?;
        if thanked {
            return Ok(());
        }
        ctx.say_t(255, "Looks like he wants to give me something as thanks$R;", "")?;
        let first_job = matches!(
            job,
            PcJob::NOVICE
                | PcJob::SWORDMAN
                | PcJob::FENCER
                | PcJob::SCOUT
                | PcJob::ARCHER
                | PcJob::WIZARD
                | PcJob::SHAMAN
                | PcJob::VATES
                | PcJob::WARLOCK
                | PcJob::TATARABE
                | PcJob::FARMASIST
                | PcJob::RANGER
                | PcJob::MERCHANT
        );
        let pick = if first_job {
            match ctx.select("Accept skill points?", "", &["Think about it", "Accept"]).await? {
                2 => 2,
                _ => 0,
            }
        } else {
            ctx.select("Which skill points to accept?", "", &["Think about it", "Basic Job", "Advanced Job", "Reserved Job"])
                .await?
        };
        let (flag, pool, msg) = match pick {
            2 => (MorgFlags::GotBasicJob, 0, "Basic job skill points increased by 1$R;"),
            3 => (MorgFlags::GotExpertJob, 1, "Advanced job skill points increased by 1$R;"),
            4 => (MorgFlags::GotTechJob, 2, "Reserved job skill points increased by 1$R;"),
            _ => return Ok(()),
        };
        // security: the thanks flags are read again after the menu, so the skill point is given once
        if ctx.pc_mut(|pc| shotte_thanked(pc))? {
            return Ok(());
        }
        ctx.pc_mut(|pc| pc.c_mask.set_flag(flag, true))?;
        ctx.wait(1000)?;
        ctx.play_sound(3087, false, 100, 50)?;
        ctx.show_effect(4131)?;
        ctx.wait(1000)?;
        ctx.skill_point_bonus(pool, 1)?;
        ctx.say(131, msg)
    })
}

// ---- Morgo Jewelry Shop: Gem Merchant (11000836) ------------------------------------------------------------------

/// Gem Merchant (11000836), Morgo Jewelry Shop (map 30021004): gem amulet shop 199 and item shop 173.
pub const GEM_MERCHANT: EventDef = event_def(11000836, "Script.M30021004.S11000836", EventKind::Npc, gem_merchant);

fn gem_merchant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx.select("Welcome", "", &["Buy gem amulets", "Buy items", "Sell items", "Do Nothing"]).await? {
            1 => {
                ctx.say(131, "Found old gem amulets in the warehouse$R;Effects might be a bit weak, I'll sell them at a discount.$R;")?;
                ctx.open_shop_buy(199).await
            }
            2 => ctx.open_shop_buy(173).await,
            3 => ctx.open_shop_sell(173).await,
            _ => Ok(()),
        }
    })
}

// ---- Morgo Mercenary Corps Headquarters: Mercenary (11000840), Deputy (11000841) ----------------------------------

/// Mercenary (11000840), Morgo Mercenary Corps Headquarters (map 30094000): grumbles about the tower tickets.
pub const MERCENARY: EventDef = event_def(11000840, "Script.M30094000.S11000840", EventKind::Npc, mercenary);

fn mercenary(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "$RAnother injured person seems to have appeared at the Tower of Light$R;$PDiamond knows it's dangerous$R;$Rbut still forces ticket sales$R;to low-level adventurers...$R;What a terrible person!$R;")
    })
}

/// Mercenary Army Deputy (11000841), Morgo Mercenary Corps Headquarters (map 30094000): nothing to say.
pub const MERCENARY_DEPUTY: EventDef = event_def(11000841, "Script.M30094000.S11000841", EventKind::Npc, nothing);

// ---- Morgo Partner Tavern: Cafe Owner (11000818), Pet Doctor (11000842), Regular Customer (11000843) ---------------

/// Cafe Owner (11000818), Morgo Partner Tavern (map 30010009): shop 167 and quest counter 6.
pub const CAFE_OWNER: EventDef = EventDef {
    texts: QuestTexts {
        not_enough_quest_point: "Let me see...$R;$RNothing to help with right now$R;Go enjoy some adventures$R;",
        least_quest_point: 1,
        quest_failed: "...$PFailed?$R;$RHow troubling! How do I explain to the customer...$R;$PNothing we can do this time$R;but be careful from next time on!$R;",
        already_has_quest: "How is the quest going?$R;",
        got_normal_quest: "Then I'll leave it to you$R;$RAfter completing the quest, come tell me$R;",
        got_transport_quest: "Yes, the items are too heavy$R;so if you can't deliver them all at once$R;delivering them in batches is fine!;",
        quest_completed: "Good work$R;$RQuest succeeded!$R Please accept your reward!$R;",
        transport: "Got them all?;",
        quest_canceled: "If it's you, I believe you can do it...$R;",
        quest_too_easy: "Hmm... but for you$R;this might be too easy$R;$RIs that okay?$R;",
        ..QuestTexts::DEFAULT
    },
    ..event_def(11000818, "Script.M30010009.S11000818", EventKind::Npc, cafe_owner)
};

fn cafe_owner(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx.select("Come on, hurry up!", "", &["Buy items", "Sell items", "Quest counter", "Do Nothing"]).await? {
            1 => {
                ctx.open_shop_buy(167).await?;
                ctx.say(131, "Welcome back$R;")
            }
            2 => ctx.open_shop_sell(167).await,
            3 => ctx.handle_quest(6).await,
            _ => Ok(()),
        }
    })
}

/// Pet Doctor (11000842), Morgo Partner Tavern (map 30010009): restores the partner's mood by 1 once a day.
pub const PET_DOCTOR: EventDef = event_def(11000842, "Script.M30010009.S11000842", EventKind::Npc, pet_doctor);

fn pet_doctor(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.fame())? < 10 {
            return ctx.say(190, "Hello$R;");
        }
        ctx.say(190, "Wha, what's going on?$R;")?;
        if ctx.select("What would you like to do?", "", &["Heal pet", "Do Nothing"]).await? == 1 {
            ctx.restore_partner_mood_via_script(11000842, 1)?;
        }
        Ok(())
    })
}

/// Regular Customer (11000843), Morgo Partner Tavern (map 30010009): talks about Shotte's meat skewers.
pub const REGULAR_CUSTOMER: EventDef =
    event_def(11000843, "Script.M30010009.S11000843", EventKind::Npc, regular_customer);

fn regular_customer(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(190, "Hmm... in a while, it's my pet's birthday$R;$RIts name is Shotte, and the little guy is so cute!$R;$RWhat should I make for it this year?$R;$PWell, it's a bit difficult$R;but occasionally I'd like to make him$R;$R...'Delicious Meat Skewers'$R;But Morgo is short on food supplies,$R;finding 'Premium Meat' is quite a chore$R;$PIf I gave Shotte meat skewers$R he'd be ecstatic, right?$R;")
    })
}

// ---- Morgo Tailor Shop: Clerk (11000837); Morgo Weapon Shop: Clerk (11000850) -------------------------------------

/// Tailor Shop Clerk (11000837), Morgo Tailor Shop (map 30020006): shop 172.
pub const TAILOR_SHOP_CLERK: EventDef =
    event_def(11000837, "Script.M30020006.S11000837", EventKind::Npc, tailor_shop_clerk);

fn tailor_shop_clerk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { buy_sell(ctx, "What is it?", 172).await })
}

/// Weapon Shop Clerk (11000850), Morgo Weapon Shop (map 30012004): shop 168.
pub const WEAPON_SHOP_CLERK: EventDef =
    event_def(11000850, "Script.M30012004.S11000850", EventKind::Npc, weapon_shop_clerk);

fn weapon_shop_clerk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { buy_sell(ctx, "Lots of good weapons!", 168).await })
}

// ---- State Smeltery: Refinery Deputies (11000857, 11000859) -------------------------------------------------------

const MORGO_CHARCOAL: u32 = 10016700;

/// Refinery Deputy (11000857), State Smeltery (map 30099000): buys Morgo Charcoal at a price set by the date and
/// sells it through shop 222.
pub const REFINERY_DEPUTY_1: EventDef =
    event_def(11000857, "Script.M30099000.S11000857", EventKind::Npc, refinery_deputy_1);

fn refinery_deputy_1(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { charcoal_smelter(ctx, 2, 5).await })
}

/// Refinery Deputy (11000859), State Smeltery (map 30099002): buys Morgo Charcoal at a price set by the date and
/// sells it through shop 222.
pub const REFINERY_DEPUTY_2: EventDef =
    event_def(11000859, "Script.M30099002.S11000859", EventKind::Npc, refinery_deputy_2);

fn refinery_deputy_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { charcoal_smelter(ctx, 3, 4).await })
}

/// The charcoal smelter: the price per piece is `day * day_rate + weekday * weekday_rate + 10` (weekday 0 = Sunday).
async fn charcoal_smelter(ctx: &mut ScriptCtx, day_rate: i64, weekday_rate: i64) -> ScriptResult {
    let date = today("%d %w");
    let mut parts = date.split(' ').map(|s| s.parse::<i64>().unwrap_or(0));
    let (day, wday) = (parts.next().unwrap_or(0), parts.next().unwrap_or(0));
    let a = day * day_rate + wday * weekday_rate + 10;
    ctx.say(131, "This is the Morgo Charcoal Smelter$R;It's where Morgo Charcoal is bought and sold$R;")?;
    match ctx.select("", "", &["Sell Morgo Charcoal", "Buy Morgo Charcoal", "Do Nothing"]).await? {
        1 => {
            ctx.say(131, &format!("Today's price per piece is...$R;{a} gold!$R;"))?;
            if ctx.select("Sell Morgo Charcoal?", "", &["Sell", "Don't Sell"]).await? != 1 {
                return Ok(());
            }
            // security: the charcoal is counted after the menu, capped at one take, and taken before the gold is paid
            let mgt = u16::try_from(ctx.count_item(MORGO_CHARCOAL)?.max(0)).unwrap_or(u16::MAX);
            if mgt > 0 {
                ctx.take_item(MORGO_CHARCOAL, mgt)?;
            }
            let pay = i64::from(mgt) * a;
            ctx.pc_mut(|pc| pc.set_gold(pc.gold() + pay))?;
            ctx.say(131, &format!("Sold {mgt} Morgo Charcoal,$R;received {pay} gold$R;"))
        }
        2 => ctx.open_shop_buy(222).await,
        _ => Ok(()),
    }
}

// ---- Fighter Guild Branch: Bioletta (11000861), Warrior Guild Deputy (11000860) -----------------------------------

/// Bioletta (11000861), Fighter Guild Branch (map 30096000): wonders why Emil stays away.
pub const BIOLETTA: EventDef = event_def(11000861, "Script.M30096000.S11000861", EventKind::Npc, bioletta);

fn bioletta(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Why hasn't Emil been coming lately?$R;$PI hear that on the Tower of Light$R;they've discovered something rare$R;Is it to investigate that matter$R;that he went to Tonka?$R;$PSigh...$R;I thought it was a good opportunity$R;$RUnfortunate, but nothing can be done...$R;")
    })
}

/// Warrior Guild Deputy (11000860), Fighter Guild Branch (map 30096000): quest counter talk for experienced
/// fighter-type jobs.
pub const WARRIOR_GUILD_DEPUTY: EventDef =
    event_def(11000860, "Script.M30096000.S11000860", EventKind::Npc, warrior_guild_deputy);

fn warrior_guild_deputy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let fighter = ctx.pc_mut(|pc| {
            matches!(pc.job_basic(), PcJob::SWORDMAN | PcJob::FENCER | PcJob::SCOUT | PcJob::ARCHER)
        })?;
        if fighter {
            ctx.say(131, "Hello, what brings you here today?$R;")?;
            if ctx.select("What brings you here today?", "", &["Quest counter", "Do Nothing"]).await? == 1 {
                // past the basic job of the same line, above level 63
                let ready = ctx.pc_mut(|pc| {
                    let basic = pc.job_basic();
                    pc.level() > 63
                        && matches!(basic, PcJob::SWORDMAN | PcJob::FENCER | PcJob::SCOUT | PcJob::ARCHER)
                        && pc.job != basic
                })?;
                if ready {
                    return guild_quest(ctx);
                }
                ctx.say(131, "The quests requested here$R;require physical strength, mental fortitude,$R;and most importantly, rich experience$R;$PIf you want to challenge these quests,$R;you need more training$R;Go gain experience and improve your level first.$R;")?;
            }
        }
        ctx.say(131, "Morgo wasn't this hot before$R;but for some reason this guild is very hot...$R;Honestly, it's like a steam room$R;$POh dear... to anyone Warrior-related$R;this must be kept absolutely secret$R;")
    })
}

fn guild_quest(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say(131, "This is the Warrior Guild Branch,$R;we introduce various jobs to people in Warrior-type classes.$R;$PHowever, the quests here$R;are honestly quite difficult.$R;$PWhy?$R;Because the requested matters$R are things only Warrior-related people can do$R;like driving back ferocious monsters.$R;$PTake a look at the matters here$R;$REven Emil, after learning about it, fled$R;you can imagine the seriousness...$R;")?;
    ctx.say(131, "You... stop talking nonsense!$R;")?;
    ctx.say(131, "Oh dear... I said something I shouldn't have$R;$PMany are dangerous matters,$R;so we only introduce them to experienced people.$R;$PLet me see... let me find$R;if there's something suitable for you$R;")
}

pub static EVENTS: &[EventDef] = &[
    PHARMACY,
    RECYCLE_DEVICE,
    REVIVAL_WARRIOR,
    SMUGGLING_ROUTE_OLD_MAN,
    TRASH_CAN_1,
    TRASH_CAN_2,
    TRASH_CAN_3,
    TRASH_CAN_4,
    TRASH_CAN_5,
    TRASH_CAN_6,
    WAITING_ADVENTURER,
    WAITING_WOMAN,
    WELCOME_BUNNY,
    SHOTTE,
    GEM_MERCHANT,
    MERCENARY,
    MERCENARY_DEPUTY,
    CAFE_OWNER,
    PET_DOCTOR,
    REGULAR_CUSTOMER,
    TAILOR_SHOP_CLERK,
    WEAPON_SHOP_CLERK,
    REFINERY_DEPUTY_1,
    REFINERY_DEPUTY_2,
    BIOLETTA,
    WARRIOR_GUILD_DEPUTY,
];
