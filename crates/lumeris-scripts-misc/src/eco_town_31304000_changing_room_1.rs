//! ECO Town Changing Room storage, the Mouth Abyss revival warrior, the Mermaid's Dwelling residents, shops, dye
//! mermaid and rope, and the map name test event.

use std::sync::OnceLock;

use futures::future::BoxFuture;
use lumeris_db::actor::ActorPc;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};

// ---- ECO Town Changing Room: Valuables Storage (11001736, 11001737) -----------------------------------------------

const STORAGE: &str = "Valuables Storage";
const STORAGE_NPC: u32 = 11001736;
const STORAGE_MENU: [&str; 3] = ["Do nothing", "Deposit luggage (300 Gold)", "Deposit luggage to rental warehouse"];

/// Valuables Storage (11001736), ECO Town Changing Room (map 31304000): shows the storage menu, which does nothing.
pub const VALUABLES_STORAGE_1: EventDef =
    event_def(11001736, "Script.M31304000.S11001736", EventKind::Npc, valuables_storage_1);

fn valuables_storage_1(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "We will keep your valuables safe.$R;", STORAGE)?;
        ctx.select("What would you like to do?", "", &STORAGE_MENU).await?;
        Ok(())
    })
}

/// Valuables Storage (11001737), ECO Town Changing Room (map 31304000): shows the storage menu, which does nothing.
pub const VALUABLES_STORAGE_2: EventDef =
    event_def(11001737, "Script.M31304000.S11001737", EventKind::Npc, valuables_storage_2);

fn valuables_storage_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(STORAGE_NPC, 131, "We will keep your valuables safe.$R;", STORAGE)?;
        ctx.select("What would you like to do?", "", &STORAGE_MENU).await?;
        Ok(())
    })
}

// ---- ECO Town Changing Room: Vigilant Woman (11001859) ------------------------------------------------------------

/// Vigilant Woman (11001859), ECO Town Changing Room (map 31304000): busy with her skincare.
pub const VIGILANT_WOMAN: EventDef = event_def(11001859, "Script.M31304000.S11001859", EventKind::Npc, vigilant_woman);

fn vigilant_woman(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "Don't talk to me right now....$R;If I miss this timing,$R;I won't be able to do my perfect skincare.$R;",
            "Vigilant Woman",
        )
    })
}

// ---- Mouth Abyss: Revival Warrior (11001757) ----------------------------------------------------------------------

const ABYSS_MAP: u32 = 21190000;

/// Revival Warrior (11001757), Mouth Abyss (map 21190000): sets the save point and registers a Warp Key E
/// destination.
pub const REVIVAL_WARRIOR: EventDef =
    event_def(11001757, "Script.M10023400.S11001757", EventKind::Npc, revival_warrior_abyss);

/// The warrior's save spot, drawn once per server run from x 31..=33, y 164..=165.
static WARRIOR_SPOT: OnceLock<(u8, u8)> = OnceLock::new();

fn revival_warrior_abyss(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (x, y) = match WARRIOR_SPOT.get() {
            Some(&spot) => spot,
            None => {
                let spot = (ctx.random(31, 33)? as u8, ctx.random(164, 165)? as u8);
                *WARRIOR_SPOT.get_or_init(|| spot)
            }
        };
        revival_warrior(ctx, ABYSS_MAP, x, y).await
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

// ---- Mermaid's Dwelling: Dye Mermaid (11001506) -------------------------------------------------------------------

const TEDANIA_ANKLET: u32 = 50062100;
const DYE_PRICE: i64 = 10000;
/// Dyed anklets drawn with equal chance.
const DYED_ANKLETS: [u32; 7] = [50062102, 50062103, 50062105, 50062107, 50062109, 50062110, 50062113];

/// Dye Mermaid (11001506), Mermaid's Dwelling (map 21003000): dyes a Tedania Anklet into a random colour for 10000
/// gold.
pub const DYE_MERMAID: EventDef = event_def(11001506, "Script.M21003000.S11001506", EventKind::Npc, dye_mermaid);

fn dye_mermaid(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        const TITLE: &str = "Dyeing Mermaid";
        if ctx.count_item(TEDANIA_ANKLET)? < 1 {
            return ctx.say_t(
                131,
                "La la la~ ♪$R;I'm the Dyeing Mermaid.$R;I can dye anything, the fabulous mermaid.$R;$R Don't have a 'Tedania Anklet'?$R;",
                TITLE,
            );
        }
        ctx.say_t(
            131,
            "La la la~ ♪$R;I'm the Dyeing Mermaid.$R;I can dye anything, the fabulous mermaid.$R;$R 'Tedania Anklet'$R;",
            TITLE,
        )?;
        if ctx.select("Dye for 10000 gold?", "", &["Dye it", "Don't dye"]).await? != 1 {
            return Ok(());
        }
        if ctx.pc_mut(|pc| pc.gold())? < DYE_PRICE {
            return ctx.say(131, "Not enough gold ♪$R;");
        }
        // security: the anklet is taken before the gold, and a missing anklet ends the script with nothing paid
        ctx.take_item(TEDANIA_ANKLET, 1)?;
        ctx.pc_mut(|pc| pc.set_gold(pc.gold() - DYE_PRICE))?;
        ctx.say(131, "Looking forward to what color it'll be$R;")?;
        ctx.play_sound(2215, false, 100, 50)?;
        ctx.wait(2000)?;
        let pick = ctx.random(0, DYED_ANKLETS.len() as i32 - 1)? as usize;
        ctx.give_item(DYED_ANKLETS[pick], 1, 0, 0)?;
        ctx.say(131, "Easy to make, so it's lots of fun$R;")
    })
}

// ---- Mermaid's Dwelling: Mermaids (11001489-11001500, 11001504) ---------------------------------------------------

const MERMAID: &str = "Mermaid";

/// Mermaid (11001489), Mermaid's Dwelling (map 21003000): blubs.
pub const MERMAID_1489: EventDef = event_def(11001489, "Script.M21003000.S11001489", EventKind::Npc, mermaid_1489);

fn mermaid_1489(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_t(132, "....$R;....blub.$R;", MERMAID) })
}

/// Mermaid (11001490), Mermaid's Dwelling (map 21003000): understands a little.
pub const MERMAID_1490: EventDef = event_def(11001490, "Script.M21003000.S11001490", EventKind::Npc, mermaid_1490);

fn mermaid_1490(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_t(134, "If just a little, I can understand.$R;", MERMAID) })
}

/// Mermaid (11001491), Mermaid's Dwelling (map 21003000): dislikes the people of Tedania.
pub const MERMAID_1491: EventDef = event_def(11001491, "Script.M21003000.S11001491", EventKind::Npc, mermaid_1491);

fn mermaid_1491(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "I don't really like the people of Tedania....$R;They abandoned us....$R;", MERMAID)
    })
}

/// Mermaid (11001492), Mermaid's Dwelling (map 21003000): talks about the unsettled tower.
pub const MERMAID_1492: EventDef = event_def(11001492, "Script.M21003000.S11001492", EventKind::Npc, mermaid_1492);

fn mermaid_1492(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "Ever since you appeared$R;the tower side has become unsettled.$R;", MERMAID)
    })
}

/// Mermaid (11001493), Mermaid's Dwelling (map 21003000): wonders about walking on two feet.
pub const MERMAID_1493: EventDef = event_def(11001493, "Script.M21003000.S11001493", EventKind::Npc, mermaid_1493);

fn mermaid_1493(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_t(133, "What does it feel like to walk on two feet~?$R;", MERMAID) })
}

/// Mermaid (11001494), Mermaid's Dwelling (map 21003000): talks with Mermaid 11001495 about the world of Emil.
pub const MERMAID_1494: EventDef = event_def(11001494, "Script.M21003000.S11001494", EventKind::Npc, mermaid_1494);

fn mermaid_1494(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "Did you know? In the world of Emil$R;many races live peacefully$R;Can you see it?$R;", MERMAID)?;
        ctx.say_npc_t(11001495, 132, "Peaceful?$R;Is it really peaceful?$R;", MERMAID)?;
        ctx.say_t(131, "If that's so, I'd love to go look around.$R;", MERMAID)
    })
}

/// Mermaid (11001495), Mermaid's Dwelling (map 21003000): talks with Mermaid 11001494 about the tower people.
pub const MERMAID_1495: EventDef = event_def(11001495, "Script.M21003000.S11001495", EventKind::Npc, mermaid_1495);

fn mermaid_1495(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            132,
            "The people who came from the tower$R;and the people of this world$R;are different, aren't they?$R;",
            MERMAID,
        )?;
        ctx.say_npc_t(11001494, 132, "That world over there$R;could it have mermaids too?$R;", MERMAID)?;
        ctx.say_t(364, "I'm so worried.$R;", MERMAID)?;
        ctx.say_npc_t(11001494, 364, "So worried.$R;", MERMAID)
    })
}

/// Mermaid (11001496), Mermaid's Dwelling (map 21003000): shows a directions menu, which does nothing.
pub const MERMAID_1496: EventDef = event_def(11001496, "Script.M21003000.S11001496", EventKind::Npc, mermaid_1496);

fn mermaid_1496(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "I dislike the people of Tedania....$R;", MERMAID)?;
        ctx.say_t(131, "The air here$R;has changed a little.$R;", MERMAID)?;
        ctx.select(
            "Where to go?",
            "",
            &[
                "Where's the merchant?",
                "Is there a pharmacy?",
                "And the food shop?",
                "And the weapon shop?",
                "Where's the pet doctor?",
                "Want to store here?",
                "Not going anywhere",
            ],
        )
        .await?;
        Ok(())
    })
}

/// Mermaid (11001497), Mermaid's Dwelling (map 21003000): wants pearls.
pub const MERMAID_1497: EventDef = event_def(11001497, "Script.M21003000.S11001497", EventKind::Npc, mermaid_1497);

fn mermaid_1497(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_t(131, "I really want pearls.... pearls.$R;", MERMAID) })
}

/// Mermaid (11001498), Mermaid's Dwelling (map 21003000): notices many humans coming.
pub const MERMAID_1498: EventDef = event_def(11001498, "Script.M21003000.S11001498", EventKind::Npc, mermaid_1498);

fn mermaid_1498(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_t(131, "It seems lately, lots of humans have been coming.$R;", MERMAID) })
}

/// Mermaid (11001499), Mermaid's Dwelling (map 21003000): a disguised mermaid hunter.
pub const MERMAID_1499: EventDef = event_def(11001499, "Script.M21003000.S11001499", EventKind::Npc, mermaid_1499);

fn mermaid_1499(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "....$R;(There's no harm in disguising, actually$R;we're targeting mermaid flesh$R;what's wrong....?)$R;$R (Can't let our guard down.)$R;",
            MERMAID,
        )
    })
}

/// Mermaid (11001500), Mermaid's Dwelling (map 21003000): sees a human for the first time.
pub const MERMAID_1500: EventDef = event_def(11001500, "Script.M21003000.S11001500", EventKind::Npc, mermaid_1500);

fn mermaid_1500(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_t(131, "Oh oh.... first time seeing a human.$R;", MERMAID) })
}

/// Mermaid (11001504), Mermaid's Dwelling (map 21003000): wonders where the statue is.
pub const MERMAID_1504: EventDef = event_def(11001504, "Script.M21003000.S11001504", EventKind::Npc, mermaid_1504);

fn mermaid_1504(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_t(134, "Ah ah... where is that statue$R;now, I wonder....$R;", MERMAID) })
}

// ---- Mermaid's Dwelling: shops (11001477, 11001478, 11001501-11001503) --------------------------------------------

/// Mermaid Grocery (11001478), Mermaid's Dwelling (map 21003000): talks only, no shop.
pub const MERMAID_GROCERY: EventDef =
    event_def(11001478, "Script.M21003000.S11001478", EventKind::Npc, mermaid_grocery);

fn mermaid_grocery(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_t(131, "You can't buy this anywhere else.$R;", "Mermaid Food Shop") })
}

/// Mermaid Merchant (11001477), Mermaid's Dwelling (map 21003000): shows the merchant menu, which does nothing.
pub const MERMAID_MERCHANT: EventDef =
    event_def(11001477, "Script.M21003000.S11001477", EventKind::Npc, mermaid_merchant);

fn mermaid_merchant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "What do you want to store?$R;", "Mermaid Merchant")?;
        ctx.select(
            "Want to store something?",
            "",
            &["Buy", "Sell", "Deposit gold", "Withdraw gold", "Use storage (1000 gold fee)", "Nothing"],
        )
        .await?;
        Ok(())
    })
}

/// Mermaid Pet Doctor (11001503), Mermaid's Dwelling (map 21003000): treats no human problems.
pub const MERMAID_PET_DOCTOR: EventDef =
    event_def(11001503, "Script.M21003000.S11001503", EventKind::Npc, mermaid_pet_doctor);

fn mermaid_pet_doctor(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_t(131, "Hmm hmm.... not human problems.$R;", "Mermaid Pet Doctor") })
}

/// Mermaid Pharmacy (11001502), Mermaid's Dwelling (map 21003000): talks only.
pub const MERMAID_PHARMACY: EventDef =
    event_def(11001502, "Script.M21003000.S11001502", EventKind::Npc, mermaid_pharmacy);

fn mermaid_pharmacy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_t(131, "Don't say useless things.$R;", "Mermaid Pharmacy") })
}

/// Mermaid Weapon Shop (11001501), Mermaid's Dwelling (map 21003000): talks only, no shop.
pub const MERMAID_WEAPON_SHOP: EventDef =
    event_def(11001501, "Script.M21003000.S11001501", EventKind::Npc, mermaid_weapon_shop);

fn mermaid_weapon_shop(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_t(131, "Ah~ what a rare customer.$R;", "Mermaid Weapon Shop") })
}

// ---- Mermaid's Dwelling: Rope (11001507) --------------------------------------------------------------------------

/// Rope (11001507), Mermaid's Dwelling (map 21003000): climbs up to map 11053000.
pub const ROPE: EventDef = event_def(11001507, "Script.M21003000.S11001507", EventKind::Npc, rope);

fn rope(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.select("Want to climb up?", "", &["Climb up", "Don't use"]).await? == 1 {
            ctx.warp(11053000, 147, 137)?;
        }
        Ok(())
    })
}

// ---- Test: map name (8500001) -------------------------------------------------------------------------------------

/// Map name test (8500001): a debug event that only prints the save map server-side; it shows nothing.
pub const TEST_MAP_NAME: EventDef = event_def(8500001, "Script.Scripts.TestMapName", EventKind::Npc, test_map_name);

fn test_map_name(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

pub static EVENTS: &[EventDef] = &[
    VALUABLES_STORAGE_1,
    VALUABLES_STORAGE_2,
    VIGILANT_WOMAN,
    REVIVAL_WARRIOR,
    DYE_MERMAID,
    MERMAID_1489,
    MERMAID_1490,
    MERMAID_1491,
    MERMAID_1492,
    MERMAID_1493,
    MERMAID_1494,
    MERMAID_1495,
    MERMAID_1496,
    MERMAID_1497,
    MERMAID_1498,
    MERMAID_1499,
    MERMAID_1500,
    MERMAID_1504,
    MERMAID_GROCERY,
    MERMAID_MERCHANT,
    MERMAID_PET_DOCTOR,
    MERMAID_PHARMACY,
    MERMAID_WEAPON_SHOP,
    ROPE,
    TEST_MAP_NAME,
];
