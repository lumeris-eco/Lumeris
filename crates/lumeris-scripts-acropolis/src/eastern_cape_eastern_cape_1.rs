//! Eastern Cape: the Istoh Cape shops, border guards, Willow's Sapane request, the dye shop, Lucky, the revival
//! warrior, signposts, and the residence with Imp Gabriel and his dogs.

use std::sync::OnceLock;

use futures::future::BoxFuture;
use lumeris_db::actor::ActorPc;
use lumeris_db::global::{PcGender, PcJob};
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::{DFHJFlags, Knights, mogenmogen};

/// The Eastern Cape mask is stored under this key, not under the enum name.
const DFHJ: &str = "DFHJ";

// ---- Istoh Cape: Bau Alma (20010011) ------------------------------------------------------------------------------

/// Bau Alma (20010011), Istoh Cape (map 10018100): equipment shop and the second shop list.
pub const BAU_ALMA: EventDef = event_def(
    20010011,
    "Script.M30069002.S20010011",
    EventKind::Npc,
    bau_alma,
);

fn bau_alma(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(113, "Hello~$R;$RWelcome~$R;")?;
        match ctx
            .select(
                "What would you like to buy?",
                "",
                &["Equipment", "Ah... that one", "Nothing"],
            )
            .await?
        {
            1 => ctx.open_shop_buy(2009).await,
            2 => ctx.open_shop_buy(2010).await,
            _ => Ok(()),
        }
    })
}

// ---- Istoh Cape: dogs and plain talkers ----------------------------------------------------------------------------

/// Breeze (11000336), Istoh Cape (map 10018100): barks.
pub const BREEZE: EventDef = event_def(
    11000336,
    "Script.M10018100.S11000336",
    EventKind::Npc,
    breeze,
);

fn breeze(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(500, "Woof woof!! Woof!$R;") })
}

/// Bright Moon (11000337), Istoh Cape (map 10018100): stays silent.
pub const BRIGHT_MOON: EventDef = event_def(
    11000337,
    "Script.M10018100.S11000337",
    EventKind::Npc,
    bright_moon,
);

fn bright_moon(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(500, "……$R;") })
}

// ---- Istoh Cape: Dye Shop Auntie (11000402) ------------------------------------------------------------------------

const CLOWN_HAT: u32 = 50021100;
const DYE_PRICE: i64 = 10000;
/// The dyed hats, drawn 1..=7.
const DYED_HATS: [u32; 7] = [50021101, 50021103, 50021104, 50021105, 50021107, 50021109, 50021110];

/// Dye Shop Auntie (11000402), Istoh Cape (map 10018100): dyes a Clown Hat a random color for 10000 gold.
pub const DYE_SHOP_AUNTIE: EventDef = event_def(
    11000402,
    "Script.M10018100.S11000402",
    EventKind::Npc,
    dye_shop_auntie,
);

fn dye_shop_auntie(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(CLOWN_HAT)? < 1 {
            return ctx.say(131, "La la la~♪$R;I'm the lady from the dye shop$R;The cool lady who can dye anything$R;$RDo you have a 'Clown Hat'?$R;");
        }
        ctx.say(131, "La la la~♪$R;I'm the lady from the dye shop$R;The cool lady who can dye anything$R;$RShall I dye your 'Clown Hat'$R;for 10000 gold?$R;")?;
        if ctx
            .select("Dye it for 10000 gold?", "", &["Dye it", "Don't dye"])
            .await?
            != 1
        {
            return Ok(());
        }
        if ctx.pc_mut(|pc| pc.gold())? < DYE_PRICE {
            return ctx.say(131, "Not enough gold♪$R;");
        }
        // security: the hat is taken with `?` after the menu, so dropping it while the menu is open ends the talk
        // before any gold is taken or a dyed hat is given
        ctx.take_item(CLOWN_HAT, 1)?;
        ctx.pc_mut(|pc| pc.set_gold(pc.gold() - DYE_PRICE))?;
        ctx.say(131, "I wonder what color it will turn out$R;")?;
        ctx.play_sound(2215, false, 100, 50)?;
        ctx.wait(2000)?;
        let pick = ctx.random(1, 7)?;
        ctx.give_item(DYED_HATS[(pick - 1) as usize], 1, 0, 0)?;
        ctx.say(131, "It's simple to do, so it's really fun$R;")
    })
}

// ---- Istoh Cape: East Cape Border Guards (11000413, 11000414) ------------------------------------------------------

const FAIST_PERMIT: u32 = 10041800;

/// East Cape Border Guard (11000413), Istoh Cape (map 10018100): lets East Army knights and holders of the Faist
/// Entry Permit through the border check.
pub const BORDER_GUARD_GATE: EventDef = event_def(
    11000413,
    "Script.M10018100.S11000413",
    EventKind::Npc,
    border_guard_gate,
);

fn border_guard_gate(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (veteran, name, checked, east_army, job) = ctx.pc_mut(|pc| {
            (
                pc.skills2.contains_key(&706) || pc.skills_reserve.contains_key(&706),
                pc.name.clone(),
                pc.c_mask.test_flag(Knights::EastBorderCheckDone),
                pc.c_mask.test_flag(Knights::JoinedEastArmy),
                pc.job,
            )
        })?;
        if veteran {
            return ctx.say(
                131,
                &format!("Oh oh!$R;Isn't that {name}STR1$R;$RCome... you may pass$R;"),
            );
        }
        if checked {
            return ctx.say(131, "Alright... you may pass$R;");
        }
        if east_army {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::EastBorderCheckDone, true))?;
            return ctx.say(131, "Hm? You belong to the East Army?$R;In that case, approval granted!$R;$RYou may pass~!$R;");
        }
        if ctx.count_item(FAIST_PERMIT)? >= 1 {
            ctx.take_item(FAIST_PERMIT, 1)?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::EastBorderCheckDone, true))?;
            return ctx.say(131, "Ah... could that be$R;the 'Faist Entry Permit'?$R;$RIn that case, approval granted!$R;You may pass~!$R;");
        }
        ctx.say(131, "You want to go to Faist?$R;$RIf you want to go$R;you'll need the 'Faist Entry Permit'$R;")?;
        if job.0 > 80 {
            return ctx.say(131, "It's sold at the Production Guild$R;so go buy one$R;");
        }
        ctx.say(
            131,
            "It's sold at the Production Guild$R;ask a friend to buy one for you$R;",
        )
    })
}

/// East Cape Border Guard (11000414), Istoh Cape (map 10018100): explains the entry inspection.
pub const BORDER_GUARD_ENTRANCE: EventDef = event_def(
    11000414,
    "Script.M10018100.S11000414",
    EventKind::Npc,
    border_guard_entrance,
);

fn border_guard_entrance(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Oh my... this is$R;the entrance to Faist$R;$RFor security, we conduct entry inspections here first$R;What... it's just a formality though$R;$PThe inspection is done inside$R;")
    })
}

// ---- Istoh Cape: shops ---------------------------------------------------------------------------------------------

/// East Cape Food Vendor (11000409), Istoh Cape (map 10018100): food shop, buy and sell.
pub const FOOD_VENDOR: EventDef = event_def(
    11000409,
    "Script.M10018100.S11000409",
    EventKind::Npc,
    food_vendor,
);

fn food_vendor(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx
            .select("What would you like to do?", "", &["Buy", "Sell", "Cancel"])
            .await?
        {
            1 => ctx.open_shop_buy(30).await?,
            2 => ctx.open_shop_sell(30).await?,
            _ => {}
        }
        ctx.say(131, "Come again$R;")
    })
}

/// Fishing Tackle Shop Clerk (11003180), Istoh Cape (map 10018100): sells the Bamboo Rod and Shrimp bait.
pub const FISHING_TACKLE_CLERK: EventDef = event_def(
    11003180,
    "Script.M10018100.S11003180",
    EventKind::Npc,
    fishing_tackle_clerk,
);

fn fishing_tackle_clerk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx
            .select(
                "Welcome to the Fishing Tackle Shop. What can I get you?",
                "",
                &["Buy", "Sell", "Cancel"],
            )
            .await?
        {
            // Bamboo Rod (1500 G) and Shrimp (10 G)
            1 => ctx.open_shop_by_list_goods(&[60088200, 10104900]).await?,
            2 => ctx.open_shop_sell_event().await?,
            _ => {}
        }
        ctx.say(131, "Good luck with your catch$R;")
    })
}

// ---- Istoh Cape: Lucky (11000410) ----------------------------------------------------------------------------------

const LUCKY_ID: u32 = 11000410;
const GREENS: u32 = 10006850;

/// Lucky (11000410), Istoh Cape (map 10018100): the Morgan Morgan scent and the greens it likes to eat.
pub const LUCKY: EventDef = event_def(
    LUCKY_ID,
    "Script.M10018100.S11000410",
    EventKind::Npc,
    lucky,
);

fn lucky(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (scent, name) = ctx.pc_mut(|pc| {
            let m = &pc.c_mask;
            (
                m.test_flag(mogenmogen::AcceptedRequest) && !m.test_flag(mogenmogen::TalkedToLika),
                pc.name.clone(),
            )
        })?;
        if scent {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(mogenmogen::TalkedToLika, true))?;
            ctx.say_npc(LUCKY_ID, 361, "Moo?$R;Moo~moo! Moo~~!$R;")?;
            ctx.say_npc(
                0,
                131,
                &format!(
                    "{name} is sniffing$R;$RIt seems they caught the scent of Morgan Morgan$R;"
                ),
            )?;
            ctx.say_npc(LUCKY_ID, 361, "Moo woo~!$R;")?;
            return ctx.say_npc(0, 131, "Lika seems to be saying...$R;$P......Thank you$R;");
        }
        if ctx.count_item(GREENS)? < 1 {
            return ctx.say_npc(LUCKY_ID, 111, "......$R;");
        }
        ctx.say_npc(LUCKY_ID, 361, "Moo~moo~~!$R;")?;
        match ctx
            .select(
                "Give it the greens?",
                "",
                &["Give it because it's cute", "Don't give"],
            )
            .await?
        {
            1 => {
                ctx.say_npc(LUCKY_ID, 361, "Moo~!$R;")?;
                // security: the greens are taken with `?` after the menu, so the flag needs the greens in the bag
                ctx.take_item(GREENS, 1)?;
                ctx.say_npc(0, 131, "It's eating the 'Greens' so happily?!$R;")?;
                ctx.pc_mut(|pc| {
                    pc.c_mask
                        .set_value(DFHJ, DFHJFlags::GaveVegetables as i32, true)
                })
            }
            2 => ctx.say_npc(LUCKY_ID, 111, "Moo...$R;"),
            _ => Ok(()),
        }
    })
}

// ---- Istoh Cape: Recycle Device (11003352) and Trash Can (12000065) -------------------------------------------------

/// Recycle Device (11003352), Istoh Cape (map 10018100): recycle delivery, ECO Medal exchange, the world gauge and
/// the trip to the Secret Place.
pub const RECYCLE_DEVICE: EventDef = event_def(
    11003352,
    "Script.M10018100.S11003352",
    EventKind::Npc,
    crate::agopolis_city_downtown_5::RECYCLE_DEVICE.on_event,
);

/// Trash Can (12000065), Istoh Cape (map 10018100): takes any item as trash.
pub const TRASH_CAN: EventDef = event_def(
    12000065,
    "Script.M10018100.S12000065",
    EventKind::Npc,
    crate::agopolis_city_downtown_6::TRASH_CAN_01.on_event,
);

// ---- Istoh Cape: Revival Warrior (11000352) ------------------------------------------------------------------------

const WARRIOR_TITLE: &str = "Resurrection Warrior";
const WARRIOR_MAP: u32 = 10018100;
/// Where the save point lands: drawn once per server run in 227..=230 x 88..=92.
static WARRIOR_POS: OnceLock<(u8, u8)> = OnceLock::new();
/// The Warp Key E destinations: ';'-separated "map:x:y" entries in this character string var.
const WARP_KEY_POINTS: &str = "WarpKeyPoints";

/// Revival Warrior (11000352), Istoh Cape (map 10018100): sets the save point and registers the spot as a Warp Key E
/// destination.
pub const REVIVAL_WARRIOR: EventDef = event_def(
    11000352,
    "Script.M10018100.S11000352",
    EventKind::Npc,
    revival_warrior,
);

fn revival_warrior(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (x, y) = match WARRIOR_POS.get() {
            Some(&p) => p,
            None => {
                let p = (ctx.random(227, 230)? as u8, ctx.random(88, 92)? as u8);
                *WARRIOR_POS.get_or_init(|| p)
            }
        };
        let save_map = ctx.pc_mut(|pc| pc.save_map)?;
        let old_save = ctx.get_map_name(save_map)?;
        let new_save = ctx.get_map_name(WARRIOR_MAP)?;
        let saved = format!("Save point set to$R;'{new_save}'!$R;");
        // first contact without a save point: set it at once
        if old_save.is_empty() {
            ctx.set_home_point(WARRIOR_MAP, x, y)?;
            ctx.pc_mut(|pc| warp_key_register(pc, WARRIOR_MAP, x, y))?;
            return ctx.say_t(131, &saved, WARRIOR_TITLE);
        }
        let (saved_here, registered) = ctx.pc_mut(|pc| {
            (
                pc.save_map == WARRIOR_MAP,
                warp_key_registered(pc, WARRIOR_MAP),
            )
        })?;
        let op_save = if saved_here {
            "Already saved here".to_string()
        } else {
            format!("Save here ('{new_save}')")
        };
        let op_warp = if registered {
            "Already a Warp Key E point"
        } else {
            "Register as Warp Key E point"
        };
        ctx.say_t(131, &format!("Your current save point is$R;'{old_save}'.$R;$PWhat would you like to do here at$R;'{new_save}'?$R;"), WARRIOR_TITLE)?;
        let title = format!("What to do at '{new_save}'?");
        match ctx
            .select(&title, "", &[op_save.as_str(), op_warp, "Nothing"])
            .await?
        {
            1 if !saved_here => {
                ctx.set_home_point(WARRIOR_MAP, x, y)?;
                ctx.say_t(131, &saved, WARRIOR_TITLE)
            }
            2 if !registered => {
                ctx.pc_mut(|pc| warp_key_register(pc, WARRIOR_MAP, x, y))?;
                ctx.say_t(
                    131,
                    "Registered!$R;You can now warp here with Warp Key E.",
                    WARRIOR_TITLE,
                )
            }
            _ => Ok(()),
        }
    })
}

/// The registered Warp Key E points in stored order; malformed entries and repeated maps are skipped.
fn warp_key_points(pc: &ActorPc) -> Vec<(u32, u8, u8)> {
    let mut out: Vec<(u32, u8, u8)> = Vec::new();
    for entry in pc.c_str[WARP_KEY_POINTS].split(';') {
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

fn warp_key_registered(pc: &ActorPc, map: u32) -> bool {
    warp_key_points(pc).iter().any(|p| p.0 == map)
}

/// Adds `map` as a Warp Key E point unless it is already registered.
fn warp_key_register(pc: &mut ActorPc, map: u32, x: u8, y: u8) {
    let mut list = warp_key_points(pc);
    if list.iter().any(|p| p.0 == map) {
        return;
    }
    list.push((map, x, y));
    let s: Vec<String> = list
        .iter()
        .map(|(m, x, y)| format!("{m}:{x}:{y}"))
        .collect();
    pc.c_str[WARP_KEY_POINTS] = s.join(";");
}

// ---- Istoh Cape: Signposts (12002027, 12002028) --------------------------------------------------------------------

/// Signpost (12002027), Istoh Cape (map 10018100): the Merchant's Shop sign with a sandwich recipe on the back.
pub const SIGNPOST_MERCHANT: EventDef = event_def(
    12002027,
    "Script.M10018100.S12002027",
    EventKind::Npc,
    signpost_merchant,
);

fn signpost_merchant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Merchant's Shop$R;")?;
        if ctx
            .select(
                "Something is written on the back...",
                "",
                &["Take a look!", "Don't look!"],
            )
            .await?
            == 1
        {
            ctx.say(131, "Put meat and vegetables on a breadfruit$R;add salt and the sandwich is done$R;$RAnyone can easily make it$R;")?;
        }
        Ok(())
    })
}

/// Signpost (12002028), Istoh Cape (map 10018100): the Synthesis Specialist sign.
pub const SIGNPOST_SYNTHESIS: EventDef = event_def(
    12002028,
    "Script.M10018100.S12002028",
    EventKind::Npc,
    signpost_synthesis,
);

fn signpost_synthesis(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "Synthesis Specialist$R;") })
}

// ---- Istoh Cape: Willow (11000398) ---------------------------------------------------------------------------------

const FAIST_SHOP_JOBS: [PcJob; 12] = [
    PcJob::TATARABE,
    PcJob::BLACKSMITH,
    PcJob::MACHINERY,
    PcJob::FARMASIST,
    PcJob::ALCHEMIST,
    PcJob::MARIONEST,
    PcJob::RANGER,
    PcJob::EXPLORER,
    PcJob::TREASUREHUNTER,
    PcJob::MERCHANT,
    PcJob::TRADER,
    PcJob::GAMBLER,
];
const WAITING: &str =
    "How long is it going to take Sister Sapane to get here?$R;I really can't manage my sister$R;";

/// Willow (11000398), Istoh Cape (map 10018100): the search for his sister Sapane, then Faist clothing shops for the
/// backpacker jobs.
pub const WILLOW: EventDef = event_def(
    11000398,
    "Script.M10018100.S11000398",
    EventKind::Npc,
    willow,
);

fn willow(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (job, done, opened, found, started, fame, level, name) = ctx.pc_mut(|pc| {
            let m = &pc.c_mask;
            (
                pc.job,
                m.test(DFHJ, DFHJFlags::SapaneSearchDone as i32),
                m.test(DFHJ, DFHJFlags::ShopOpened as i32),
                m.test(DFHJ, DFHJFlags::FoundSapane as i32),
                m.test(DFHJ, DFHJFlags::SapaneSearchStarted as i32),
                pc.fame(),
                pc.level(),
                pc.name.clone(),
            )
        })?;
        if !FAIST_SHOP_JOBS.contains(&job) {
            return ctx.say(131, WAITING);
        }
        if done {
            if !opened {
                ctx.pc_mut(|pc| {
                    pc.c_mask
                        .set_value(DFHJ, DFHJFlags::ShopOpened as i32, true)
                })?;
                ctx.say(131, "Thank you so much for what you did before$R;$RSince my sister isn't coming, there's nothing I can do$R;I thought I'd try doing some business here$R;")?;
            }
            ctx.say(
                131,
                "Would you like to take a look at Faist's beautiful clothing?$R;",
            )?;
            let shop = match FAIST_SHOP_JOBS.iter().position(|j| *j == job) {
                Some(0..=2) => 124,
                Some(3..=5) => 125,
                Some(6..=8) => 126,
                Some(_) => 127,
                None => return ctx.say(131, "There's nothing to sell$R;"),
            };
            return ctx.open_shop_buy(shop).await;
        }
        if found {
            ctx.pc_mut(|pc| {
                pc.c_mask
                    .set_value(DFHJ, DFHJFlags::SapaneSearchDone as i32, true)
            })?;
            return ctx.say(131, "Ah... you saw her?$R;Thank you so much!$R;$PHm? She's still in Acropolis?$R;$RShe's really unreliable...$R;$PAt least I know where she is now, that's a relief$R;$RThank you so much$R;$PI heard the bridge to Faist has been unblocked too$R;I should head back...$R;");
        }
        if started {
            return ctx.say(131, "If you see Sister Sapane anywhere$R;please tell her I'm waiting in the East Country$R;and ask her to come quickly$R;");
        }
        ctx.say(131, WAITING)?;
        if ctx
            .select(
                "What would you like to do?",
                "",
                &["Just pretend not to know", "What's wrong?"],
            )
            .await?
            != 2
        {
            return Ok(());
        }
        if fame > 99 && level > 39 {
            ctx.say(131, &format!("Um... excuse me, you are?$R;$PAh, you're...$R;{name}, aren't you?$R;An adventurer$R;$RYou don't seem like an ordinary person$R;$PI'm Liu from Faist$R;$RI came to Acropolis sightseeing with my sister$R;But I really don't like crowds...$R;$PSo we set a date to meet next time$R;and I came back to this East Country village first$R;$PBut no matter how long I wait, my sister doesn't come$R;It's been a week now since I started counting$R;$RI really... don't know what to do anymore...$R;$PIf you happen to see my sister somewhere$R;could you tell her I'm waiting in the East Country$R;and ask her to come quickly?$R;"))?;
            if ctx
                .select("What would you like to do?", "", &["No", "Got it"])
                .await?
                == 2
            {
                ctx.pc_mut(|pc| {
                    pc.c_mask
                        .set_value(DFHJ, DFHJFlags::SapaneSearchStarted as i32, true)
                })?;
                ctx.say(131, "Then please$R;")?;
            }
            return Ok(());
        }
        ctx.say(131, "It... it's nothing$R;Don't talk to strangers, my parents told me!$R;$RAn adventurer's name like yours$R;I've never seen or heard of it!$R;I can't trust you!$R;")
    })
}

// ---- Residence: Imp Gabriel (11000434) and his dogs ----------------------------------------------------------------

const GABRIEL: u32 = 11000434;

/// Dingding (11000331), Residence (map 30020001): Gabriel introduces Tintin.
pub const DINGDING: EventDef = event_def(
    11000331,
    "Script.M30020001.S11000331",
    EventKind::Npc,
    dingding,
);

fn dingding(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc(
            GABRIEL,
            131,
            "His name is Tintin$R;He loves following people around$R;",
        )?;
        ctx.say(500, "Woof woof!$R;")
    })
}

/// Dooley (11000334), Residence (map 30020001): Gabriel introduces Dooley.
pub const DOOLEY: EventDef = event_def(
    11000334,
    "Script.M30020001.S11000334",
    EventKind::Npc,
    dooley,
);

fn dooley(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc(GABRIEL, 131, "His name is Dooley!$R;$RHe's the big brother of these guys$R;A really warm-hearted fellow$R;")?;
        ctx.say(111, "Woof woof!$R;")
    })
}

/// Genie (11000335), Residence (map 30020001): Gabriel introduces Gini.
pub const GENIE: EventDef = event_def(
    11000335,
    "Script.M30020001.S11000335",
    EventKind::Npc,
    genie,
);

fn genie(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc(
            GABRIEL,
            131,
            "His name is Gini$R;$RA really slow, plodding fellow$R;",
        )?;
        ctx.say(501, "Woof woof woof!$R;")
    })
}

/// Go Game (11000333), Residence (map 30020001): Gabriel introduces Igo.
pub const GO_GAME: EventDef = event_def(
    11000333,
    "Script.M30020001.S11000333",
    EventKind::Npc,
    go_game,
);

fn go_game(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc(
            GABRIEL,
            131,
            "His name is Igo$R;He's pretty fierce, so be careful!$R;",
        )?;
        ctx.say(111, "Grrrrrr!!!$R;")
    })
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

/// Imp Gabriel (11000434), Residence (map 30020001): talks about his dogs; accounts of GM level 1 who like pets are
/// taken to the secret pet place.
pub const IMP_GABRIEL: EventDef = event_def(
    GABRIEL,
    "Script.M30020001.S11000434",
    EventKind::Npc,
    imp_gabriel,
);

fn imp_gabriel(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if gm_level(ctx)? != 1 {
            return ctx.say(131, "Mom said I can keep doggies!!$R;I'm so happy!$R;");
        }
        if ctx.pc_mut(|pc| pc.gender)? == PcGender::Female {
            ctx.say(131, "Big sis, do you like pets too?$R;")?;
        } else {
            ctx.say(131, "Big bro, do you like pets too?$R;")?;
        }
        if ctx
            .select(
                "Do you like pets?",
                "",
                &["Like them", "So-so", "Hate them"],
            )
            .await?
            == 1
        {
            ctx.say(131, "Ah... really?$R;Then I'll take you to a great place$R;$RBut the location is a secret, you'll need to cover your eyes$R;")?;
            ctx.warp(30112000, 25, 13)?;
        }
        // intentional: the closing line follows every answer, the warp included
        ctx.say(
            131,
            "What? You don't like them?$R;Hmm... well, can't be helped$R;",
        )
    })
}

pub static EVENTS: &[EventDef] = &[
    BAU_ALMA,
    BREEZE,
    BRIGHT_MOON,
    DYE_SHOP_AUNTIE,
    BORDER_GUARD_GATE,
    BORDER_GUARD_ENTRANCE,
    FOOD_VENDOR,
    FISHING_TACKLE_CLERK,
    LUCKY,
    RECYCLE_DEVICE,
    REVIVAL_WARRIOR,
    SIGNPOST_MERCHANT,
    SIGNPOST_SYNTHESIS,
    TRASH_CAN,
    WILLOW,
    DINGDING,
    DOOLEY,
    GENIE,
    GO_GAME,
    IMP_GABRIEL,
];
