//! South Lynn Cape (map 10046000), the South Dungeon levels 1 to 3 (maps 20020000..20022000) and the Step Desert
//! (map 10042000): the dye shop, the border shops, the veterinarian, the dungeon guards and operators, the Mogo Coal
//! buyer, Humura's medicine request, the Corridor Cleaner, the Fire Spirit and the Guild Merchant.

use futures::future::BoxFuture;
use lumeris_db::global::PcJob;
use lumeris_map_core::pc::today;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, QuestTexts, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::{Crystal, HZFlags, JLFlags, Job2X_06, LLHPFlags, NBDLFlags, Puppet_Fish};

// ---- South Lynn Cape: Dye Shop Auntie (11000404) -----------------------------------------------------------------

const WIZARD_HAT: u32 = 50021500;
const DYED_HATS: [u32; 7] = [50021501, 50021503, 50021504, 50021505, 50021507, 50021509, 50021510];
const DYE_COST: i64 = 1000;

/// Dye Shop Auntie (11000404), South Lynn Cape (map 10046000): dyes a Wizard's Hat a random color for 1000 gold.
pub const DYE_SHOP_AUNTIE: EventDef =
    event_def(11000404, "Script.M10046000.S11000404", EventKind::Npc, dye_shop_auntie);

fn dye_shop_auntie(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(WIZARD_HAT)? < 1 {
            return ctx.say(131, "La la la~ ♪$R;I'm the auntie at the dye shop.$R;The cool auntie who can dye anything.$R;$RDo you have a 'Wizard's Hat'?$R;");
        }
        ctx.say(131, "La la la~ ♪$R;I'm the auntie at the dye shop.$R;The cool auntie who can dye anything.$R;$RWant to dye your 'Wizard's Hat'$R;for 1000 gold?$R;")?;
        if ctx.select("Dye for 1000 gold?", "", &["Dye", "Don't dye"]).await? != 1 {
            return Ok(());
        }
        if ctx.pc_mut(|pc| pc.gold())? <= 999 {
            return ctx.say(131, "Not enough gold ♪$R;");
        }
        // security: the hat is checked again after the menu, so a PC who dropped it meanwhile pays nothing
        if ctx.count_item(WIZARD_HAT)? < 1 {
            return Ok(());
        }
        ctx.take_item(WIZARD_HAT, 1)?;
        ctx.pc_mut(|pc| pc.set_gold(pc.gold() - DYE_COST))?;
        ctx.say(131, "Looking forward to seeing what color comes out.$R;")?;
        ctx.play_sound(2215, false, 100, 50)?;
        ctx.wait(2000)?;
        let n = ctx.random(1, 7)?;
        ctx.give_item(DYED_HATS[n as usize - 1], 1, 0, 0)?;
        ctx.say(131, "It's so easy and fun to make!$R;")
    })
}

// ---- South Lynn Cape: Marta (11000101) ---------------------------------------------------------------------------

/// Marta (11000101), South Lynn Cape (map 10046000): talks about Iron Saus once, then about the heat; transport-quest
/// texts.
pub const MARTA: EventDef = EventDef {
    texts: QuestTexts {
        transport_source: "I've been waiting for you!$R;Here, please take care of this!$R;",
        transport: "Check the destination in the 'Quest Window'.$R;",
        transport_complete_src: "You've already delivered the items?$R;Really, thank you.$R;$RPlease go to the quest service desk to collect your reward!$R;",
        ..QuestTexts::DEFAULT
    },
    ..event_def(11000101, "Script.M10046000.S11000101", EventKind::Npc, marta)
};

fn marta(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(HZFlags::TalkedToMarta))? {
            ctx.say(131, "Have you been to Iron Saus?$R;$RThat's this auntie's hometown.$R It's a really fun village.$R;$PNo matter how busy you are,$R you should make time to visit at least once.$R;")?;
            return ctx.pc_mut(|pc| pc.c_mask.set_flag(HZFlags::TalkedToMarta, true));
        }
        ctx.say(131, "Isn't it hot?$R;Of course it's hot!! It's so hot I'm dying~!!$R;")
    })
}

// ---- South Lynn Cape: border shops (11000408, 11000164) ----------------------------------------------------------

/// South Border Armor Clerk (11000408), South Lynn Cape (map 10046000): buys and sells through shop 32.
pub const SOUTH_BORDER_ARMOR_CLERK: EventDef =
    event_def(11000408, "Script.M10046000.S11000408", EventKind::Npc, south_border_armor_clerk);

fn south_border_armor_clerk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx.select("For defensive equipment, Iron Saus' goods are the best!", "", &["Buy", "Sell", "Cancel"]).await? {
            1 => ctx.open_shop_buy(32).await?,
            2 => ctx.open_shop_sell(32).await?,
            3 => return Ok(()),
            _ => {}
        }
        ctx.say(131, "Want to also visit$R my dear wife's weapon shop?$R;")
    })
}

/// South Border Weapon Clerk (11000164), South Lynn Cape (map 10046000): buys and sells through shop 31.
pub const SOUTH_BORDER_WEAPON_CLERK: EventDef =
    event_def(11000164, "Script.M10046000.S11000164", EventKind::Npc, south_border_weapon_clerk);

fn south_border_weapon_clerk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx.select("Want to buy Iron Saus weapons?", "", &["Buy", "Sell", "Cancel"]).await? {
            1 => ctx.open_shop_buy(31).await?,
            2 => ctx.open_shop_sell(31).await?,
            3 => return Ok(()),
            _ => {}
        }
        ctx.say(131, "Take a look at the armor too.$R;")
    })
}

// ---- South Lynn Cape: Village Veterinarian (11000401) ------------------------------------------------------------

const MOO_COW: u32 = 11000429;
const MOO: &str = "Moo... moo moo!$R;Moo moo moo~! Moo!! Moo moo~!$R;";

/// Village Veterinarian (11000401), South Lynn Cape (map 10046000): from 10 fame on, restores the partner's mood once
/// a day.
pub const VILLAGE_VETERINARIAN: EventDef =
    event_def(11000401, "Script.M10046000.S11000401", EventKind::Npc, village_veterinarian);

fn village_veterinarian(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.fame())? < 10 {
            ctx.say(131, "Good, what a good child.$R;")?;
            return ctx.say_npc(MOO_COW, 361, MOO);
        }
        ctx.say(131, "Yes, isn't it nice?$R;")?;
        ctx.say_npc(MOO_COW, 361, MOO)?;
        ctx.say(131, "Ah, would you like to heal your pet too?$R;")?;
        if ctx.select("What would you like to do?", "", &["Heal pet", "Nothing"]).await? == 1 {
            // partner mood +1, once a day per NPC
            ctx.restore_partner_mood_via_script(11000401, 1)?;
        }
        Ok(())
    })
}

// ---- South Dungeon level 1: Aion City Guards (11000563..11000570) and operators (11000559..11000562) ------------------

const DANGER_AHEAD: &str = "From here on,$R;it gets dangerous. Be careful!!$R;";
const STILL_MONSTERS: &str = "The numbers may have decreased,$R;but there are still vicious monsters here.$R;Be careful.$R;";

/// Declares a South Dungeon level 1 NPC that shows one text.
macro_rules! b1f_npc {
    ($(#[$m:meta])* $name:ident, $f:ident, $id:literal, $text:expr) => {
        $(#[$m])*
        pub const $name: EventDef =
            event_def($id, concat!("Script.M20020000.S", stringify!($id)), EventKind::Npc, $f);

        fn $f(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
            Box::pin(async move { ctx.say(131, $text) })
        }
    };
}

b1f_npc!(
    /// Aion City Guard (11000563), South Dungeon level 1 (map 20020000): warns of the danger ahead.
    AION_CITY_GUARD_563, aion_city_guard_563, 11000563, DANGER_AHEAD
);
b1f_npc!(
    /// Aion City Guard (11000564), South Dungeon level 1 (map 20020000): warns of the remaining monsters.
    AION_CITY_GUARD_564, aion_city_guard_564, 11000564, STILL_MONSTERS
);
b1f_npc!(
    /// Aion City Guard (11000565), South Dungeon level 1 (map 20020000): warns of the danger ahead.
    AION_CITY_GUARD_565, aion_city_guard_565, 11000565, DANGER_AHEAD
);
b1f_npc!(
    /// Aion City Guard (11000566), South Dungeon level 1 (map 20020000): warns of the remaining monsters.
    AION_CITY_GUARD_566, aion_city_guard_566, 11000566, STILL_MONSTERS
);
b1f_npc!(
    /// Aion City Guard (11000567), South Dungeon level 1 (map 20020000): warns of the danger ahead.
    AION_CITY_GUARD_567, aion_city_guard_567, 11000567, DANGER_AHEAD
);
b1f_npc!(
    /// Aion City Guard (11000568), South Dungeon level 1 (map 20020000): warns of the remaining monsters.
    AION_CITY_GUARD_568, aion_city_guard_568, 11000568, STILL_MONSTERS
);
b1f_npc!(
    /// Aion City Guard (11000569), South Dungeon level 1 (map 20020000): warns of the danger ahead.
    AION_CITY_GUARD_569, aion_city_guard_569, 11000569, DANGER_AHEAD
);
b1f_npc!(
    /// Aion City Guard (11000570), South Dungeon level 1 (map 20020000): warns of the remaining monsters.
    AION_CITY_GUARD_570, aion_city_guard_570, 11000570, STILL_MONSTERS
);
b1f_npc!(
    /// Operator Beit (11000559), South Dungeon level 1 (map 20020000): warns about the freight trains.
    OPERATOR_BEIT, operator_beit, 11000559,
    "This is where freight trains pass through.$R;Be careful!$R;$RIf you get hit, it'll be a disaster.$R;"
);
b1f_npc!(
    /// Operator Mundu (11000562), South Dungeon level 1 (map 20020000): says the area is safer now.
    OPERATOR_MUNDU, operator_mundu, 11000562,
    "Adventurers have driven the monsters back here,$R;so it's much safer now.$R;$RBut don't let your guard down.$R;"
);
b1f_npc!(
    /// Operator Munsia (11000560), South Dungeon level 1 (map 20020000): asks not to obstruct the transport.
    OPERATOR_MUNSIA, operator_munsia, 11000560,
    "This is where freight trains pass through.$R;Be careful!$R;$RDon't obstruct the transport.$R;"
);
b1f_npc!(
    /// Operator Raru (11000561), South Dungeon level 1 (map 20020000): tells outsiders to leave.
    OPERATOR_RARU, operator_raru, 11000561,
    "You're getting in the way of our work.$R;Outsiders, please leave!$R;"
);

// ---- South Dungeon level 2: Reed Marun (11000632) --------------------------------------------------------------------

const MOGO_COAL: u32 = 10016700;

/// Reed Marun (11000632), South Dungeon level 2 (map 20021000): buys Mogo Coal at a price that changes with the date.
pub const REED_MARUN: EventDef = event_def(11000632, "Script.M20021000.S11000632", EventKind::Npc, reed_marun);

fn reed_marun(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // weekday 0 = Sunday
        let date = today("%d %w");
        let mut parts = date.split(' ').map(|s| s.parse::<i64>().unwrap_or(0));
        let (day, wday) = (parts.next().unwrap_or(0), parts.next().unwrap_or(0));
        let mut a = day * 5 + wday * 10 + 100;
        if ctx.count_item(MOGO_COAL)? < 1 {
            return ctx.say(131, "Ah, it's so hot.$R;Awful......$R;");
        }
        ctx.say(131, "Hey,$R;$RIs that Mogo Coal?$R;Sell it to me?$R;I'll pay top price!$R;")?;
        ctx.say(131, &format!("Today's market price is {a} gold per piece.$R;"))?;
        if ctx.select("Sell Mogo Coal?", "", &["Sell", "Don't sell"]).await? != 1 {
            return Ok(());
        }
        // security: the coal is counted after the menu and taken before the gold is paid
        let mgt = u16::try_from(ctx.count_item(MOGO_COAL)?.max(0)).unwrap_or(u16::MAX);
        if mgt > 0 {
            ctx.take_item(MOGO_COAL, mgt)?;
        }
        // intentional: the payout adds 250 to the quoted price
        a += 250;
        let pay = i64::from(mgt) * a;
        ctx.pc_mut(|pc| pc.set_gold(pc.gold() + pay))?;
        ctx.say(131, &format!("Sold {mgt} Mogo Coal,$R;received {pay} gold.$R;"))
    })
}

// ---- South Dungeon level 3: Humura (11000574, 11000575, 11000576) ----------------------------------------------------

const HUMURA: u32 = 11000575;
const HUMURA_DECLINED: u32 = 11000574;
const FLAME_MEDICINE: u32 = 10000601;
const FLAME_PHOENIX_DOLL: u32 = 10021700;
const SOUTH_DUNGEON_B3F: u32 = 20022000;

/// Humura (11000574), South Dungeon level 3 (map 20022000): asks for the Flame Special Medicine and trades it for the
/// Flame Phoenix doll, then sends the PC back into the dungeon.
pub const HUMURA_574: EventDef = event_def(11000574, "Script.M10063000.S11000574", EventKind::Npc, humura);
/// Humura (11000575), South Dungeon level 3 (map 20022000): the same request as 11000574.
pub const HUMURA_575: EventDef = event_def(11000575, "Script.M10063000.S11000575", EventKind::Npc, humura);
/// Humura (11000576), South Dungeon level 3 (map 20022000): the same request as 11000574.
pub const HUMURA_576: EventDef = event_def(11000576, "Script.M10063000.S11000576", EventKind::Npc, humura);

fn humura(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let x = ctx.random(121, 135)? as u8;
        let y = ctx.random(49, 59)? as u8;
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(NBDLFlags::SearchingForMedicine))? {
            if ctx.count_item(FLAME_MEDICINE)? >= 1 {
                ctx.say_npc(HUMURA, 131, "Ah! Isn't that the 'Flame Special Medicine'!!$R;$RReally! I don't know what to say.$R;$PThank you so much.$R;I'll never forget your kindness.$R;$RThis time I'll grant you power as a token of gratitude.$R;")?;
                // security: the medicine and the doll change hands in one step
                if !ctx.exchange(&[(FLAME_MEDICINE, 1)], &[(FLAME_PHOENIX_DOLL, 1)])? {
                    return Ok(());
                }
                ctx.say(131, "Gave him the 'Flame Special Medicine'.$R;Received the Flame Phoenix doll.$R;")?;
                ctx.pc_mut(|pc| pc.c_mask.set_flag(NBDLFlags::SearchingForMedicine, false))?;
                return ctx.warp(SOUTH_DUNGEON_B3F, x, y);
            }
            ctx.say_npc(HUMURA, 131, "Will the special medicine still take a long time?$R;")?;
            if ctx.select("Return to the original place?", "", &["Sure", "No thanks"]).await? == 1 {
                ctx.warp(SOUTH_DUNGEON_B3F, x, y)?;
            }
            return Ok(());
        }
        ctx.say_npc(HUMURA, 131, "How many people$R;have come here?$R;$RYou're so strong.$R;$PCould I ask you for a favor?$R;")?;
        match ctx.select("Accept?", "", &["Accept", "Decline"]).await? {
            1 => {
                ctx.say_npc(HUMURA, 131, "Thank you so much.$R;I haven't been feeling well lately,$R;and I can't move around.$R;Could you$R;go fetch me some natural recovery medicine?$R;Go to Iron Volcano.$R;The Flame Lizards there should have that kind of medicine.$R;Could you bring some back for me?$R;$PThank you.$R;")?;
                ctx.pc_mut(|pc| {
                    pc.c_mask.set_flag(NBDLFlags::AcceptedMedicineQuest, true);
                    pc.c_mask.set_flag(NBDLFlags::SearchingForMedicine, true);
                })?;
                ctx.warp(SOUTH_DUNGEON_B3F, x, y)
            }
            2 => {
                ctx.say_npc(HUMURA_DECLINED, 131, "Is that so?$R;People these days are so cold.$R;")?;
                ctx.warp(SOUTH_DUNGEON_B3F, x, y)
            }
            _ => Ok(()),
        }
    })
}

// ---- Step Desert: Corridor Cleaner (11000914) --------------------------------------------------------------------

const CORRIDOR_MENU: [&str; 3] = ["Go", "Don't go", "What is the Corridor Pet Breeding Farm?"];

/// Corridor Cleaner (11000914), Step Desert (map 10042000): talks about the Corridor Pet Breeding Farm and takes the
/// PC there.
pub const CORRIDOR_CLEANER: EventDef =
    event_def(11000914, "Script.M10042000.S11000914", EventKind::Npc, corridor_cleaner);

fn corridor_cleaner(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(JLFlags::TalkedToCorridorCleaner))? {
            ctx.say(255, "Phew~ let me rest a moment...$R;$RCleaning the pet breeding farm$Rthere's so much dust, it's really annoying...$R;$RBy the way! This paper envelope is for the dust$R;$PWant to go take a look?$RIf you do, I'll show you the way...$R;")?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(JLFlags::TalkedToCorridorCleaner, true))?;
        } else {
            ctx.say(255, "So! Are you going to the Corridor Pet Breeding Farm?$R;")?;
        }
        loop {
            match ctx.select("Go to the Corridor Pet Breeding Farm?", "", &CORRIDOR_MENU).await? {
                1 => {
                    ctx.say(255, "I'll just clean the inside while we're at it~$R;")?;
                    // the farm's 1F entrance, where the desert teleport point lands
                    return ctx.warp(20070100, 23, 84);
                }
                3 => ctx.say(255, "It's an additional facility of the Infinite Corridor$RIt's set up for those who don't want to disturb others$Rbut still want to raise pets$R;$RThere are 3 floors in total$RWhere you raise what kind of pet$Ris up to your own preference$R;")?,
                _ => return Ok(()),
            }
        }
    })
}

// ---- Step Desert: Flame Spirit (11000111) ------------------------------------------------------------------------

const CRYSTAL: u32 = 10014300;
const FLAME_LIZARD_NECKLACE: u32 = 10013800;
const MARIONETTE_FLAME_LIZARD: u32 = 10013850;
const POISON_LIZARD_TAIL: u32 = 10035600;
const HUNTER_BATTLE_BOW: u32 = 60091051;
const HEART_RUBY: u32 = 10012100;
const HUNTER_BATTLE_BOW_FIRE: u32 = 60091052;
const FLAME_SUMMONING_STONE: u32 = 10011201;
const WOODEN_ARROW: u32 = 10026400;
const FLAME_ARROW: u32 = 10026500;
const MISUNDERSTOOD: &str = "Oh no... I misunderstood you$R;";
const TOO_MANY_ITEMS: &str = "Too many items, can't give it to you$R;Reduce items and come back$R;";

/// Flame Spirit (11000111), Step Desert (map 10042000): infuses fire into the Crystal, binds the Flame Lizard
/// marionette, blesses advanced job-change pilgrims, and turns the Hunter Battle Bow and Wooden Arrows into fire
/// versions.
pub const FLAME_SPIRIT: EventDef = event_def(11000111, "Script.M10042000.S11000111", EventKind::Npc, flame_spirit);

fn flame_spirit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (collecting, fire, other_spirit) = ctx.pc_mut(|pc| {
            let c = |f| pc.c_mask.test_flag(f);
            (
                c(Crystal::StartedCollecting),
                c(Crystal::MetFireSpirit),
                c(Crystal::MetLightSpirit)
                    || c(Crystal::MetDarkSpirit)
                    || c(Crystal::MetWaterSpirit)
                    || c(Crystal::MetEarthSpirit)
                    || c(Crystal::MetWindSpirit),
            )
        })?;
        if collecting && !fire && ctx.count_item(CRYSTAL)? >= 1 {
            if !other_spirit {
                ctx.pc_mut(|pc| pc.c_mask.set_flag(Crystal::MetFireSpirit, true))?;
                ctx.say(131, "$RMy name is Tieqi! I'm the Fire Spirit$R;$RWhat can I do for you?$R;$P...$R;Just need to infuse power$R;into the 'Crystal'?$R;$RThat's easy!$R;$PThen here we go~$R;")?;
                ctx.play_sound(3120, false, 100, 50)?;
                ctx.show_effect(4032)?;
                return ctx.say(131, "Power was infused into the 'Crystal'$R;...?$R;Can't infuse$R;any more of my power$R;");
            }
            return ctx.say(131, "Hello$R;$RMy name is Tieqi! I'm the Fire Spirit$R;$RWhat can I do for you?$R;$P...$R;What? Infuse power into the 'Crystal'?$R;$R...??$R;It already has another spirit's power$R;$PMy power can no longer be infused into the crystal$R;");
        }

        if ctx.count_item(FLAME_LIZARD_NECKLACE)? >= 1 {
            return flame_lizard_contract(ctx).await;
        }
        if ctx.count_item(POISON_LIZARD_TAIL)? >= 1 {
            ctx.say(131, "Ah! $R'Poison Lizard's Tail'!$R;You have such a wondrous thing$R;$PCombining the 'Poison Lizard's Tail' with$R;the most beautiful fire gem$R;will turn it into a precious item$R;$PIs there something you need from me?$R;")?;
        }
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(JLFlags::TalkedToFireSpirit))? {
            ctx.say(131, "Hello!$R;$RMy name is Tieqi! I'm the Fire Spirit$R;$RWhat can I do for you?$R;")?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(JLFlags::TalkedToFireSpirit, true))?;
        } else {
            ctx.say(131, "Hello!$R;Is there something you need from me?$R;")?;
        }
        let (prayed, started) = ctx.pc_mut(|pc| {
            (pc.c_mask.test_flag(Job2X_06::PrayedFireSpirit), pc.c_mask.test_flag(Job2X_06::JobChangeStarted))
        })?;
        if prayed {
            return ctx.say(131, "Keep it up!$R;");
        }
        if started {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_06::PrayedFireSpirit, true))?;
            ctx.say(131, "Wow! A pilgrim, haven't seen one in ages...$R;$PIn the past, many people came here...$R;$PDo you wish to receive the blessing of fire?$R;")?;
            return ctx.show_effect(4032);
        }
        if ctx.count_item(HUNTER_BATTLE_BOW)? >= 1 && ctx.count_item(HEART_RUBY)? >= 1 {
            return fire_bow(ctx).await;
        }
        if ctx.count_item(FLAME_SUMMONING_STONE)? >= 1 && ctx.count_item(WOODEN_ARROW)? >= 1 {
            return flame_arrows(ctx).await;
        }
        ctx.say(131, "...?$R;There's nothing$R;")
    })
}

/// Turns the Flame Lizard's Necklace into the Marionette Flame Lizard for a drop of blood, unless the PC helped a
/// Fishman.
async fn flame_lizard_contract(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say(131, "Ah, that's the 'Flame Lizard's Necklace'$R;$RDo you want to form a contract with the Flame Lizard?$R;")?;
    match ctx.select("What to do?", "", &["Form contract", "Give up"]).await? {
        1 => {}
        2 => return ctx.say(131, MISUNDERSTOOD),
        _ => return Ok(()),
    }
    // security: the necklace is checked again after the menu, so a PC who dropped it meanwhile gets nothing
    if ctx.count_item(FLAME_LIZARD_NECKLACE)? < 1 {
        return Ok(());
    }
    ctx.say(131, "I'd like a bit of your blood$R;")?;
    ctx.wait(0)?;
    ctx.play_sound(2041, false, 100, 50)?;
    let helped_fishman = ctx.pc_mut(|pc| {
        pc.hp = pc.hp.saturating_sub(1);
        pc.c_mask.test_flag(Puppet_Fish::HelpedMaosElder)
    })?;
    if helped_fishman {
        ctx.say(361, "Bleh!$R;")?;
        return ctx.say(131, "Pew pew! It tastes terrible!$R;It tastes like Fishman$R;$RSorry$R;I don't want to accept help from someone who helped a Fishman...$R;Sorry, I can't form the contract$R;");
    }
    ctx.say(131, "Mmm! Sweet and tasty$R;$RAlright! Contract formed!$R;")?;
    ctx.wait(0)?;
    ctx.play_sound(3017, false, 100, 50)?;
    ctx.show_effect(8014)?;
    ctx.wait(2000)?;
    ctx.say(131, "$R'Flame Lizard's Necklace'$R;turned into 'Marionette Flame Lizard'$R;")?;
    // security: the necklace and the marionette change hands in one step
    if !ctx.exchange(&[(FLAME_LIZARD_NECKLACE, 1)], &[(MARIONETTE_FLAME_LIZARD, 1)])? {
        return Ok(());
    }
    ctx.say(131, "Rough personality, but a decent fellow!$R;")
}

/// Trades the Hunter Battle Bow and a Heart-Shaped Ruby for the Hunter Battle Bow (Fire).
async fn fire_bow(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say(131, "Ah, that's a 'Heart-Shaped Ruby'$R;In exchange for the power$R;you want me to infuse fire power$R;into the 'Hunter Battle Bow', is that right?$R;")?;
    match ctx.select("What to do?", "", &["Have him infuse fire power", "Give up"]).await? {
        1 => {}
        2 => return ctx.say(131, MISUNDERSTOOD),
        _ => return Ok(()),
    }
    if !ctx.check_inventory(HUNTER_BATTLE_BOW_FIRE, 1)? {
        return ctx.say(131, TOO_MANY_ITEMS);
    }
    ctx.play_sound(3068, false, 100, 50)?;
    ctx.wait(2000)?;
    // security: bow and ruby are taken in the same step as the fire bow is given, after the menu
    if !ctx.exchange(&[(HUNTER_BATTLE_BOW, 1), (HEART_RUBY, 1)], &[(HUNTER_BATTLE_BOW_FIRE, 1)])? {
        return Ok(());
    }
    ctx.say(131, "Got 'Hunter Battle Bow (Fire)'$R;")?;
    ctx.say(131, "I'll take the 'Heart-Shaped Ruby'! Thank you$R;Come back to play sometime!$R;")
}

/// Turns up to 200 Wooden Arrows into Flame Arrows for one Flame Summoning Stone.
async fn flame_arrows(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say(131, "Ah! It's a 'Flame Summoning Stone'!$R;$RWant to use the Flame Summoning Stone to$R;infuse fire power into 'Wooden Arrows'?$R;")?;
    match ctx.select("What to do?", "", &["Infuse fire power", "Give up"]).await? {
        1 => {}
        2 => return ctx.say(131, MISUNDERSTOOD),
        _ => return Ok(()),
    }
    ctx.play_sound(3014, false, 100, 50)?;
    ctx.wait(3000)?;
    let mj = u16::try_from(ctx.count_item(WOODEN_ARROW)?.max(0)).unwrap_or(u16::MAX);
    if mj > 200 {
        // intentional: the Self-Made Arrows branch repeats the same room check, so only Wooden Arrows are converted
        if !ctx.check_inventory(FLAME_ARROW, 200)? {
            return ctx.say(131, TOO_MANY_ITEMS);
        }
        // security: stone and arrows are taken in the same step as the Flame Arrows are given
        if !ctx.exchange(&[(FLAME_SUMMONING_STONE, 1), (WOODEN_ARROW, 200)], &[(FLAME_ARROW, 200)])? {
            return Ok(());
        }
        ctx.say(131, "'Wooden Arrows' turned into 'Flame Arrows'$R;")?;
        return ctx.say(131, "Phew, so tired!$R;$RThat's enough for today$R;If you want to continue making more$R;bring the 'Flame Summoning Stone'!$R;");
    }
    // security: stone and arrows are re-checked after the menu and change hands in one step; no reward without both
    if mj == 0 || !ctx.exchange(&[(FLAME_SUMMONING_STONE, 1), (WOODEN_ARROW, mj)], &[(FLAME_ARROW, mj)])? {
        return Ok(());
    }
    ctx.say(131, "'Wooden Arrows' turned into 'Flame Arrows'!$R;")?;
    ctx.say(131, "Thanks for giving me the 'Flame Summoning Stone'!$R;Please come visit again!$R;")
}

// ---- Step Desert: Guild Merchant (11000344) ----------------------------------------------------------------------

const MOISTURE_PROOF_MAT: u32 = 10021302;

/// Guild Merchant (11000344), Step Desert (map 10042000): gives craft and adventure jobs a Moisture-proof Mat once,
/// sells through shop 70; transport-quest texts.
pub const GUILD_MERCHANT: EventDef = EventDef {
    texts: QuestTexts {
        transport_source: "Can you deliver this for me?$R;",
        transport_dest: "Ah~ this is so embarrassing$R;Thanks for your hard work$R;Really, thank you$R;",
        transport: "Then I'll trust you to deliver it$R;",
        transport_complete_src: "$RReward$R;Go pick it up at the quest counter!$R;",
        ..QuestTexts::DEFAULT
    },
    ..event_def(11000344, "Script.M10042000.S11000344", EventKind::Npc, guild_merchant)
};

fn guild_merchant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (craft, level, got_mat) = ctx.pc_mut(|pc| {
            (
                matches!(
                    pc.job,
                    PcJob::TATARABE
                        | PcJob::BLACKSMITH
                        | PcJob::MACHINERY
                        | PcJob::FARMASIST
                        | PcJob::ALCHEMIST
                        | PcJob::MARIONEST
                        | PcJob::RANGER
                        | PcJob::EXPLORER
                        | PcJob::TREASUREHUNTER
                        | PcJob::MERCHANT
                        | PcJob::TRADER
                        | PcJob::GAMBLER
                ),
                pc.level(),
                pc.c_mask.test_flag(LLHPFlags::GotDeluxeSeat),
            )
        })?;
        if craft {
            if level < 15 {
                ctx.say(131, "Owning your own 'Tent' is$R;proof that you've become a true adventurer$R;$RYou should become like me$R;as well!$R;")?;
            }
            if !got_mat {
                ctx.say(131, "You've now become a true adventurer$R;$RHere's a small$R;gift from me$R;")?;
                if ctx.check_inventory(MOISTURE_PROOF_MAT, 1)? {
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(LLHPFlags::GotDeluxeSeat, true))?;
                    // gift: once per character, guarded by LLHPFlags::GotDeluxeSeat set just above
                    ctx.give_item(MOISTURE_PROOF_MAT, 1, 0, 0)?;
                    ctx.say(131, "This is a synthesis material$R;for making tents, 'Moisture-proof Mat'$R;$RPlace it at the very bottom, then use 'Waterproof Cloth'$R;'Sturdy Rope' and 'Iron Bar'$R;to make the roof and the tent is complete$R;$PThough it's a bit difficult to operate$R;the feeling of completing your own tent is$R;truly the most thrilling!$R;$RNow work hard on making the tent!$R;")?;
                    ctx.play_sound(2040, false, 100, 50)?;
                    return ctx.say(131, "Got 'Moisture-proof Mat'!$R;");
                }
                ctx.say(131, "Too many items$R;Throw away or reduce items$R;and come back$R;")?;
            }
            ctx.say(131, "That floating thing in the back$RCan you see it?$RThat's what's called a 'Floating Garden'$Rthe 'Garden' that flies in the sky$R;$PWe merchants$Rmainly use it for transporting goods$R;$RBut you can also cultivate crops on it$Ror attach a large sail$Rand fly across multiple cities$R;$PYou should hurry up$Rand get one too$R;")?;
        }
        match ctx.select("Welcome!", "", &["Buy", "Sell", "Do nothing"]).await? {
            1 => ctx.open_shop_buy(70).await,
            2 => ctx.open_shop_sell(70).await,
            _ => Ok(()),
        }
    })
}

pub static EVENTS: &[EventDef] = &[
    DYE_SHOP_AUNTIE,
    MARTA,
    SOUTH_BORDER_ARMOR_CLERK,
    SOUTH_BORDER_WEAPON_CLERK,
    VILLAGE_VETERINARIAN,
    AION_CITY_GUARD_563,
    AION_CITY_GUARD_564,
    AION_CITY_GUARD_565,
    AION_CITY_GUARD_566,
    AION_CITY_GUARD_567,
    AION_CITY_GUARD_568,
    AION_CITY_GUARD_569,
    AION_CITY_GUARD_570,
    OPERATOR_BEIT,
    OPERATOR_MUNDU,
    OPERATOR_MUNSIA,
    OPERATOR_RARU,
    REED_MARUN,
    HUMURA_574,
    HUMURA_575,
    HUMURA_576,
    CORRIDOR_CLEANER,
    FLAME_SPIRIT,
    GUILD_MERCHANT,
];
