//! Far East City (Pastel): guards, farmers, shops, the bulletin board, scarecrows and the Mini Crawler trader.

use futures::future::BoxFuture;
use lumeris_db::global::PcJob;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::{PSTFlags, mogenmogen};

/// An event whose NPC has nothing to say: the click only ends the dialog.
fn nothing(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

// ---- Far East City: townsfolk with one line -------------------------------------------------------------------------

/// Green Shield Sergeant (11000654), Far East City (map 10057000): reads the recruiting sign.
pub const GREEN_SHIELD_SERGEANT: EventDef =
    event_def(11000654, "Script.M10057000.S11000654", EventKind::Npc, green_shield_sergeant);

fn green_shield_sergeant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "'Green Shield Army, hurry up and join!'$R;$P...the sign reads$R;") })
}

// ---- Far East City: Hana (11000674) ---------------------------------------------------------------------------------

const HANA: u32 = 11000674;

/// Hana (11000674), Far East City (map 10057000): marks Morgan Morgan's Request once the scent is found.
pub const HANA_COW: EventDef = event_def(HANA, "Script.M10057000.S11000674", EventKind::Npc, hana);

fn hana(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (fame, accepted, talked, name) = ctx.pc_mut(|pc| {
            (
                pc.fame(),
                pc.c_mask.test_flag(mogenmogen::AcceptedRequest),
                pc.c_mask.test_flag(mogenmogen::TalkedToHana),
                pc.name.clone(),
            )
        })?;
        if fame < 10 {
            ctx.say_npc(HANA, 361, "Moo moo!!!$R;")?;
            return ctx.say_npc(0, 131, "It's heavily guarded, you can't approach$R;");
        }
        if accepted && !talked {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(mogenmogen::TalkedToHana, true))?;
            ctx.say_npc(HANA, 361, "Mooo!$R;Moo moo...$R;")?;
            ctx.say_npc(0, 131, &format!("{name} is sniffing the scent$R;$RIt seems to smell Morgan Morgan$R;"))?;
            ctx.say_npc(HANA, 361, "Moo~ moo~$R;")?;
            return ctx.say_npc(0, 131, "Hana seems to be thanking you$R;");
        }
        ctx.say_npc(HANA, 131, "Mooo!$R;")
    })
}

/// Joyful Al (11000681), Far East City (map 10057000): wonders why he raises a pet for Beryl.
pub const JOYFUL_AL: EventDef = event_def(11000681, "Script.M10057000.S11000681", EventKind::Npc, joyful_al);

fn joyful_al(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Per Beryl's request$R;I've been raising Pyrulu$R;$RBut what is the plan exactly?$R;")
    })
}

/// Marsha (11001838), Far East City (map 10057000): no dialog.
pub const MARSHA: EventDef = event_def(11001838, "Script.M10057000.S11001838", EventKind::Npc, nothing);

/// Michelle (11000759), Far East City (map 10057000): warns the player off.
pub const MICHELLE: EventDef = event_def(11000759, "Script.M10057000.S11000759", EventKind::Npc, michelle);

fn michelle(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(255, "It's dangerous if you get too close!$R;") })
}

// ---- Far East City: Mom (11000748) ----------------------------------------------------------------------------------

const LUNCH_BOX: u32 = 10043304;

/// Mom (11000748), Far East City (map 10057000): hands over her husband's lunch box, again if it was lost.
pub const MOM: EventDef = event_def(11000748, "Script.M10057000.S11000748", EventKind::Npc, mom);

fn mom(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (got, handed) = ctx.pc_mut(|pc| {
            (pc.c_mask.test_flag(PSTFlags::GotLunchBox), pc.c_mask.test_flag(PSTFlags::LunchBoxHandedOver))
        })?;
        if !got {
            // gift: a quest item, given once under GotLunchBox set right after
            ctx.give_item(LUNCH_BOX, 1, 0, 0)?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(PSTFlags::GotLunchBox, true))?;
            return ctx.say(
                131,
                "Hey!! Hey!!!$R;He forgot to take his lunch box!$R;$RShouting from here is no use$R;$PWait! Hold on!$R;Could you do me a favor and bring this lunch to my husband?$R;$RHe's in front of the Water Watcher's hut$R;The Water Watcher's hut is to the southeast!$R;",
            );
        }
        if !handed && ctx.count_item(LUNCH_BOX)? == 0 {
            if ctx.check_inventory(LUNCH_BOX, 1)? {
                // gift: a lost quest item, only while none is held and it is not delivered yet
                ctx.give_item(LUNCH_BOX, 1, 0, 0)?;
                return ctx.say(131, "Then I'm counting on you!$R;");
            }
            return ctx.say(131, "I want to give you the lunch box$R;Could you make some room in your bags?$R;");
        }
        ctx.say(131, "Maybe go take another nap?$R;")
    })
}

/// Momoko (11000758), Far East City (map 10057000): prays for a good harvest.
pub const MOMOKO: EventDef = event_def(11000758, "Script.M10057000.S11000758", EventKind::Npc, momoko);

fn momoko(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(159, "Hoping for a good harvest today!$R;")?;
        ctx.say(131, "If you pray here$R;you're sure to have good luck!$R;")
    })
}

/// North Guard (11000647), Far East City (map 10057000): warns about the castle to the north.
pub const NORTH_GUARD: EventDef = event_def(11000647, "Script.M10057000.S11000647", EventKind::Npc, north_guard);

fn north_guard(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(
            131,
            "There's a strange castle to the north$R;It's dangerous, you'd better not go$R;$RIt doesn't hurt to be careful$R;",
        )
    })
}

/// North Guard Dog (11000646), Far East City (map 10057000): growls.
pub const NORTH_GUARD_DOG: EventDef =
    event_def(11000646, "Script.M10057000.S11000646", EventKind::Npc, north_guard_dog);

fn north_guard_dog(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "Grrr grrr!$R;") })
}

// ---- Far East City: Orchard Lady (11000778) -------------------------------------------------------------------------

/// Juice synthesis skill; fighters and casters get level 1, everyone else level 2.
const JUICE_SKILL: u16 = 2023;

/// Fighter and caster jobs, which only get the apple recipe.
const COMBAT_JOBS: [PcJob; 24] = [
    PcJob::SWORDMAN,
    PcJob::BLADEMASTER,
    PcJob::BOUNTYHUNTER,
    PcJob::FENCER,
    PcJob::KNIGHT,
    PcJob::DARKSTALKER,
    PcJob::SCOUT,
    PcJob::ASSASSIN,
    PcJob::COMMAND,
    PcJob::ARCHER,
    PcJob::STRIKER,
    PcJob::GUNNER,
    PcJob::WIZARD,
    PcJob::SORCERER,
    PcJob::SAGE,
    PcJob::SHAMAN,
    PcJob::ELEMENTER,
    PcJob::ENCHANTER,
    PcJob::VATES,
    PcJob::DRUID,
    PcJob::BARD,
    PcJob::WARLOCK,
    PcJob::GAMBLER,
    PcJob::NECROMANCER,
];

/// Orchard Lady (11000778), Far East City (map 10057000): makes fruit juice and explains the recipe.
pub const ORCHARD_LADY: EventDef = event_def(11000778, "Script.M10057000.S11000778", EventKind::Npc, orchard_lady);

fn orchard_lady(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Juice made from fresh fruit!$R;$RHow about juice made from$R;fruit grown in Pasut?$R;")?;
        let sel = ctx.select("What to do?", "", &["Make juice (paid)", "Look at recipe", "Do Nothing"]).await?;
        let combat = COMBAT_JOBS.contains(&ctx.pc_mut(|pc| pc.job)?);
        match sel {
            1 => ctx.synthese(JUICE_SKILL, if combat { 1 } else { 2 }, false).await,
            2 if combat => {
                ctx.say(131, "With 10 'Apples'$R;you can make '100% Natural Juice'$R;$RIt's that simple$R;")
            }
            2 => ctx.say(
                131,
                "With 10 'Apples'$R;you can make '100% Natural Juice'$R;$RBesides apples$R;you can also use sweet plum, orange, or cherry!$R;",
            ),
            _ => Ok(()),
        }
    })
}

/// Pastel Bulletin Board (12001056), Far East City (map 10057000): opens bulletin board 7 for free.
pub const PASTEL_BULLETIN_BOARD: EventDef =
    event_def(12001056, "Script.M10057000.S12001056", EventKind::Npc, pastel_bulletin_board);

fn pastel_bulletin_board(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.open_bbs(7, 0).await })
}

/// Pharmacy (11000676), Far East City (map 10057000): shop 137.
pub const PHARMACY: EventDef = event_def(11000676, "Script.M10057000.S11000676", EventKind::Npc, pharmacy);

fn pharmacy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx.select("Welcome!", "", &["Buy", "Sell", "Do Nothing"]).await? {
            1 => ctx.open_shop_buy(137).await,
            2 => ctx.open_shop_sell(137).await,
            _ => Ok(()),
        }
    })
}

// ---- Far East City: Pier (11000793) ---------------------------------------------------------------------------------

const MINI_CRAWLER: u32 = 10007597;

/// The pets Pier takes for a Mini Crawler, checked in this order: (pet item, offer). The fourth row repeats the Roc
/// item, so a held Roc always matches the third row first.
const PIER_PETS: [(u32, &str); 5] = [
    (10052000, "Hmm?$RYou brought a 'Little Pegasus'!$R;$RPlanning to trade it for a 'Mini Crawler'?$R;"),
    (10006650, "Hmm?$RYou brought a 'Bauboe'!$R;$RPlanning to trade it for a 'Mini Crawler'?$R;"),
    (10018310, "Hmm?$RYou brought a 'Roc'!$R;$RPlanning to trade it for a 'Mini Crawler'?$R;"),
    (10018310, "Hmm?$RYou brought a 'Mongmoo'!$R;$RPlanning to trade it for a 'Mini Crawler'?$R;"),
    (10048900, "Hmm?$RYou brought a 'Wangwang'!$R;$RPlanning to trade it for a 'Mini Crawler'?$R;"),
];

/// Pier (11000793), Far East City (map 10057000): trades a pet for a Mini Crawler to players of fame 20 and level 31.
pub const PIER: EventDef = event_def(11000793, "Script.M10057000.S11000793", EventKind::Npc, pier);

fn pier(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if lumeris_scripts_quests::main_story::hook(ctx).await? {
            return Ok(());
        }
        let (fame, level) = ctx.pc_mut(|pc| (pc.fame(), pc.level()))?;
        if fame < 20 || level < 31 {
            return ctx.say(131, "Hey! Nice weather, isn't it?$R;");
        }
        let mut offer = None;
        for &(pet, text) in &PIER_PETS {
            if ctx.count_item(pet)? >= 1 {
                offer = Some((pet, text));
                break;
            }
        }
        if let Some((pet, text)) = offer {
            ctx.say(131, text)?;
            if ctx.select("Confirm trade?", "", &["Trade", "No way!"]).await? == 1
                // security: the pet is taken and the crawler given in one step after the menu; a pet gone
                // meanwhile ends the event
                && !ctx.exchange(&[(pet, 1)], &[(MINI_CRAWLER, 1)])?
            {
                return Ok(());
            }
        }
        ctx.say(131, "Here! The 'Mini Crawler' is yours!$R;$RTake good care of it!$R;")
    })
}

/// Pull (11000761), Far East City (map 10057000): hauls with all his might.
pub const PULL: EventDef = event_def(11000761, "Script.M10057000.S11000761", EventKind::Npc, pull);

fn pull(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(255, "Heave-ho! Heave-ho!$R;") })
}

/// Resistance Mercenary (11001670), Far East City (map 10057000): no dialog.
pub const RESISTANCE_MERCENARY: EventDef = event_def(11001670, "Script.M10057000.S11001670", EventKind::Npc, nothing);

// ---- Far East City: scarecrows (12001104-12001109) ------------------------------------------------------------------

fn scarecrow(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "The scarecrow is sneering$R;") })
}

/// Scarecrow (12001104), Far East City (map 10057000): sneers.
pub const SCARECROW_1: EventDef = event_def(12001104, "Script.M10057000.S12001104", EventKind::Npc, scarecrow);

/// Scarecrow (12001105), Far East City (map 10057000): sneers.
pub const SCARECROW_2: EventDef = event_def(12001105, "Script.M10057000.S12001105", EventKind::Npc, scarecrow);

/// Scarecrow (12001106), Far East City (map 10057000): sneers.
pub const SCARECROW_3: EventDef = event_def(12001106, "Script.M10057000.S12001106", EventKind::Npc, scarecrow);

/// Scarecrow (12001107), Far East City (map 10057000): sneers.
pub const SCARECROW_4: EventDef = event_def(12001107, "Script.M10057000.S12001107", EventKind::Npc, scarecrow);

/// Scarecrow (12001108), Far East City (map 10057000): sneers.
pub const SCARECROW_5: EventDef = event_def(12001108, "Script.M10057000.S12001108", EventKind::Npc, scarecrow);

/// Scarecrow (12001109), Far East City (map 10057000): sneers.
pub const SCARECROW_6: EventDef = event_def(12001109, "Script.M10057000.S12001109", EventKind::Npc, scarecrow);

/// South Guard (11000649), Far East City (map 10057000): warns against crossing the southern bridge.
pub const SOUTH_GUARD: EventDef = event_def(11000649, "Script.M10057000.S11000649", EventKind::Npc, south_guard);

fn south_guard(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(
            131,
            "To the south is a vast granary region$R;There's always tasty grain!$R;$RWahahahaha!$R;$P...$R;$PBut don't cross to the other side of the bridge$R;Got it? This is a warning!$R;",
        )
    })
}

/// South Guard Dog (11000648), Far East City (map 10057000): barks.
pub const SOUTH_GUARD_DOG: EventDef =
    event_def(11000648, "Script.M10057000.S11000648", EventKind::Npc, south_guard_dog);

fn south_guard_dog(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "Woof woof          $R;") })
}

/// Strawberry (11000757), Far East City (map 10057000): waits for the pink squirrel.
pub const STRAWBERRY: EventDef = event_def(11000757, "Script.M10057000.S11000757", EventKind::Npc, strawberry);

fn strawberry(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(
            255,
            "Isn't the pink squirrel ready yet...?$R;I want to head home early today$R;$RAfter sunset, in the city to the south$R;Scary things come out!$R;",
        )
    })
}

/// Swindling Merchant (11000672), Far East City (map 10057000): shop 147 and the forest fairy legend.
pub const SWINDLING_MERCHANT: EventDef =
    event_def(11000672, "Script.M10057000.S11000672", EventKind::Npc, swindling_merchant);

fn swindling_merchant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx.select("Welcome", "", &["Buy", "Sell", "Talk", "Do Nothing"]).await? {
            1 => {
                ctx.say(131, "Buy plenty!$R;")?;
                ctx.open_shop_buy(147).await
            }
            2 => {
                ctx.say(131, "I'll buy anything!$R;")?;
                ctx.open_shop_sell(147).await
            }
            3 => ctx.say(
                131,
                "Legend says, long ago in that forest$R;There lived fairies$R;$PBut due to a war long ago$R;The forest was tainted, so they vanished$R;$PYet now and then, some children claim$R;To have seen fairies, causing a stir$R;",
            ),
            _ => Ok(()),
        }
    })
}

pub static EVENTS: &[EventDef] = &[
    GREEN_SHIELD_SERGEANT,
    HANA_COW,
    JOYFUL_AL,
    MARSHA,
    MICHELLE,
    MOM,
    MOMOKO,
    NORTH_GUARD,
    NORTH_GUARD_DOG,
    ORCHARD_LADY,
    PASTEL_BULLETIN_BOARD,
    PHARMACY,
    PIER,
    PULL,
    RESISTANCE_MERCENARY,
    SCARECROW_1,
    SCARECROW_2,
    SCARECROW_3,
    SCARECROW_4,
    SCARECROW_5,
    SCARECROW_6,
    SOUTH_GUARD,
    SOUTH_GUARD_DOG,
    STRAWBERRY,
    SWINDLING_MERCHANT,
];
