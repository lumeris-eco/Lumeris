//! ECO Town Attraction Zone and Shop Zone NPCs: the dealers, Fuka, the prize exchange, the recycle devices of the
//! Secret Place, the ecoin counters and the residents who only talk.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::bases;
use lumeris_scripts::flags::ECOchen;

use crate::m_11024000_el_ciel_lower_level_medicine_se_1::EL_CIEL_RECYCLE_DEVICE;

// ---- Attraction Zone: Dealers ------------------------------------------------------------------------------------

/// Dealer (11001744), Attraction Zone (map 31301000): gambles ecoin or gold.
pub const DEALER_11001744: EventDef = event_def(
    11001744,
    "Script.M31301000.S11001744",
    EventKind::Npc,
    crate::eco_town_21193000_abyss_2::DEALER.on_event,
);
/// Dealer (11001745), Attraction Zone (map 31301000): gambles ecoin or gold.
pub const DEALER_11001745: EventDef = event_def(
    11001745,
    "Script.M31301000.S11001745",
    EventKind::Npc,
    crate::eco_town_21193000_abyss_2::DEALER.on_event,
);
/// Dealer (11001746), Attraction Zone (map 31301000): gambles ecoin or gold.
pub const DEALER_11001746: EventDef = event_def(
    11001746,
    "Script.M31301000.S11001746",
    EventKind::Npc,
    crate::eco_town_21193000_abyss_2::DEALER.on_event,
);
/// Dealer (11001747), Attraction Zone (map 31301000): gambles ecoin or gold.
pub const DEALER_11001747: EventDef = event_def(
    11001747,
    "Script.M31301000.S11001747",
    EventKind::Npc,
    crate::eco_town_21193000_abyss_2::DEALER.on_event,
);
/// Dealer (11001748), Attraction Zone (map 31301000): gambles ecoin or gold.
pub const DEALER_11001748: EventDef = event_def(
    11001748,
    "Script.M31301000.S11001748",
    EventKind::Npc,
    crate::eco_town_21193000_abyss_2::DEALER.on_event,
);
/// Dealer (11001749), Attraction Zone (map 31301000): gambles ecoin or gold.
pub const DEALER_11001749: EventDef = event_def(
    11001749,
    "Script.M31301000.S11001749",
    EventKind::Npc,
    crate::eco_town_21193000_abyss_2::DEALER.on_event,
);
/// Dealer (11001750), Attraction Zone (map 31301000): gambles ecoin or gold.
pub const DEALER_11001750: EventDef = event_def(
    11001750,
    "Script.M31301000.S11001750",
    EventKind::Npc,
    crate::eco_town_21193000_abyss_2::DEALER.on_event,
);

// ---- Attraction Zone: Fuka (11001826) ------------------------------------------------------------------------------

const FUKA_TITLE: &str = "Fuka";

/// Fuka (11001826), Attraction Zone (map 31301000): after the water dragon, trades a fragment for 10,000 ecoin.
pub const FUKA: EventDef = event_def(11001826, "Script.M31301000.S11001826", EventKind::Npc, fuka);

fn fuka(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (water_dragon, ecoin) =
            ctx.pc_mut(|pc| (pc.c_mask.test_flag(ECOchen::AfterWaterDragon), pc.ecoin()))?;
        if !water_dragon {
            return ctx.say_t(131, "Heehee, heeheehee!$R;$P Pile of coins....$R;$R Mmm, I'm so happy.$R;Want to keep increasing them.$R;", FUKA_TITLE);
        }
        if ecoin >= 10000 {
            ctx.say_t(
                131,
                "I'll just give you this fragment$R;What a deal for you$R;",
                FUKA_TITLE,
            )?;
            if ctx.select("Trade?", "", &["Trade", "Don't trade"]).await? == 1 {
                // security: the ecoin is checked again and taken in one step after the selection
                let paid = ctx.pc_mut(|pc| {
                    if pc.ecoin() < 10000 {
                        return false;
                    }
                    pc.set_ecoin(pc.ecoin() - 10000);
                    true
                })?;
                if paid {
                    // gift: paid with the ecoin taken above
                    ctx.give_item(10066500, 1, 0, 0)?;
                    return ctx.say_t(
                        131,
                        "Here you go$R;Actually I don't even know what it's for.$R;",
                        FUKA_TITLE,
                    );
                }
            }
        } else {
            ctx.say_t(0, "$P No ecoin$R;", FUKA_TITLE)?;
        }
        ctx.say_t(
            131,
            "!?$R;Give me 10,000 ecoin and I'll give you something nice.$R;",
            FUKA_TITLE,
        )
    })
}

// ---- Attraction Zone: talk only ------------------------------------------------------------------------------------

/// Gambler Dyne (11001885), Attraction Zone (map 31301000): talks about the lure of gambling.
pub const GAMBLER_DYNE: EventDef = event_def(
    11001885,
    "Script.M31301000.S11001885",
    EventKind::Npc,
    gambler_dyne,
);

fn gambler_dyne(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(0, "Even though I know I'm weak$R;I just can't help doing it....$R;$R There's a kind of demon$R;lurking in the Attraction Zone....$R;", "Gambler Dyne")
    })
}

/// Handsome Boy (11001907), Attraction Zone (map 31301000): says the gate is entrance only.
pub const HANDSOME_BOY: EventDef = event_def(
    11001907,
    "Script.M31301000.S11001907",
    EventKind::Npc,
    handsome_boy,
);

fn handsome_boy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(
            0,
            131,
            "Excuse me, this side$R;is for entrance only.$R;",
            "Handsome Boy",
        )
    })
}

/// Losing Man (11001884), Attraction Zone (map 31301000): talks about the lure of gambling.
pub const LOSING_MAN: EventDef = event_def(
    11001884,
    "Script.M31301000.S11001884",
    EventKind::Npc,
    losing_man,
);

fn losing_man(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(0, "Even though I know I'm weak$R;I just can't help doing it....$R;$R There's a kind of demon$R;lurking in the Attraction Zone....$R;", "Losing Man")
    })
}

// ---- Attraction Zone: Prize Exchange (11001732) --------------------------------------------------------------------

const PRIZE_TITLE: &str = "Prize Exchange";

/// Prize Exchange (11001732), Attraction Zone (map 31301000): ecoin prize shops, the regular one changing by month.
pub const PRIZE_EXCHANGE: EventDef = event_def(
    11001732,
    "Script.M31301000.S11001732",
    EventKind::Npc,
    prize_exchange,
);

fn prize_exchange(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "The ecoin here$R;can be used to exchange$R;for some pretty nice prizes.$R;",
            PRIZE_TITLE,
        )?;
        let (name, ecoin) = ctx.pc_mut(|pc| (pc.name.clone(), pc.ecoin()))?;
        ctx.say_t(131, &format!("$CR {name} $CD you currently have$R;$CR{ecoin} $CD ecoin$R;Want to exchange for prizes?$R;"), PRIZE_TITLE)?;
        if ctx.select("Want to exchange?", "", &["No", "Yes"]).await? != 2 {
            return Ok(());
        }
        if ctx
            .select("Which kind of prize?", "", &["Regular", "New"])
            .await?
            != 1
        {
            return ctx.open_shop_buy(406).await;
        }
        // the regular lineup cycles through shops 401..405 and 400 every six months (local time)
        let month: u32 = lumeris_map_core::pc::today("%m").parse().unwrap_or(1);
        ctx.open_shop_buy(400 + month % 6).await?;
        ctx.say_t(131, "Around 0:00 on the 1st of every month$R;the prize lineup will change$R;Look forward to it ♪$R;", PRIZE_TITLE)
    })
}

// ---- Secret Place: Recycle Devices ---------------------------------------------------------------------------------

/// Recycle Device (11003356), Secret Place (map 31301001): recycle delivery, ECO Medal exchange for points or gold,
/// the world gauge and the trip back.
pub const RECYCLE_DEVICE_1: EventDef = event_def(
    11003356,
    "Script.M31301001.S11003356",
    EventKind::Npc,
    EL_CIEL_RECYCLE_DEVICE.on_event,
);
/// Recycle Device (11003357), Secret Place (map 31301002): recycle delivery, ECO Medal exchange for points or gold,
/// the world gauge and the trip back.
pub const RECYCLE_DEVICE_2: EventDef = event_def(
    11003357,
    "Script.M31301002.S11003357",
    EventKind::Npc,
    EL_CIEL_RECYCLE_DEVICE.on_event,
);
/// Recycle Device (11003358), Secret Place (map 31301003): recycle delivery, ECO Medal exchange for points or gold,
/// the world gauge and the trip back.
pub const RECYCLE_DEVICE_3: EventDef = event_def(
    11003358,
    "Script.M31301003.S11003358",
    EventKind::Npc,
    EL_CIEL_RECYCLE_DEVICE.on_event,
);

// ---- Attraction Zone: talk only ------------------------------------------------------------------------------------

/// Suspicious Man (11001883), Attraction Zone (map 31301000): mutters about ecoin.
pub const SUSPICIOUS_MAN: EventDef = event_def(
    11001883,
    "Script.M31301000.S11001883",
    EventKind::Npc,
    suspicious_man,
);

fn suspicious_man(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_t(0, "ecoin..., ecoin and...$R;", "Suspicious Man") })
}

const TOP_MODEL: &str = "Top Model";

/// Top Model (11001764), Attraction Zone (map 31301000): whispers to the PC to go away.
pub const TOP_MODEL_11001764: EventDef = event_def(
    11001764,
    "Script.M31301000.S11001764",
    EventKind::Npc,
    top_model_1,
);

fn top_model_1(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            65535,
            "(....whisper whisper)$R;$R (....seriously$R;  could you please go over there?)$R;",
            TOP_MODEL,
        )
    })
}

/// Top Model (11001765), Attraction Zone (map 31301000): cannot swim without a swim ring.
pub const TOP_MODEL_11001765: EventDef = event_def(
    11001765,
    "Script.M31301000.S11001765",
    EventKind::Npc,
    top_model_2,
);

fn top_model_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            65535,
            "Geez, without a swim ring$R;I can't swim~!$R;",
            TOP_MODEL,
        )
    })
}

/// Top Model (11001766), Attraction Zone (map 31301000): greets the PC.
pub const TOP_MODEL_11001766: EventDef = event_def(
    11001766,
    "Script.M31301000.S11001766",
    EventKind::Npc,
    top_model_3,
);

fn top_model_3(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_t(65535, "Hi~!$R;Having fun~?$R;", TOP_MODEL) })
}

/// Top Model (11001767), Attraction Zone (map 31301000): says to have fun.
pub const TOP_MODEL_11001767: EventDef = event_def(
    11001767,
    "Script.M31301000.S11001767",
    EventKind::Npc,
    top_model_4,
);

fn top_model_4(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_t(65535, "Aha!$R;It's a waste not to have fun!$R;", TOP_MODEL) })
}

/// Top Model (11001768), Attraction Zone (map 31301000): offers watermelon.
pub const TOP_MODEL_11001768: EventDef = event_def(
    11001768,
    "Script.M31301000.S11001768",
    EventKind::Npc,
    top_model_5,
);

fn top_model_5(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_t(65535, "Care for some watermelon~?$R;", TOP_MODEL) })
}

/// Top Model (11001769), Attraction Zone (map 31301000): finds the curry too spicy.
pub const TOP_MODEL_11001769: EventDef = event_def(
    11001769,
    "Script.M31301000.S11001769",
    EventKind::Npc,
    top_model_6,
);

fn top_model_6(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            65535,
            "Hmm~, this curry....$R;It's a little too spicy!$R;",
            TOP_MODEL,
        )
    })
}

// ---- Attraction Zone: ecoin counters -------------------------------------------------------------------------------

/// ecoin counter (11001733), Attraction Zone (map 31301000): buys ecoin for gold and opens the bank.
pub const ECOIN_COUNTER_11001733: EventDef =
    bases::ecoin_counter(11001733, "Script.M31301000.S11001733");
/// ecoin counter (11001734), Attraction Zone (map 31301000): buys ecoin for gold and opens the bank.
pub const ECOIN_COUNTER_11001734: EventDef =
    bases::ecoin_counter(11001734, "Script.M31301000.S11001734");
/// ecoin counter (11001735), Attraction Zone (map 31301000): buys ecoin for gold and opens the bank.
pub const ECOIN_COUNTER_11001735: EventDef =
    bases::ecoin_counter(11001735, "Script.M31301000.S11001735");

// ---- Shop Zone (31302000) ------------------------------------------------------------------------------------------

/// Air Traffic Controller (11001759), Shop Zone (map 31302000): says airships crash near Whale Mountain.
pub const AIR_TRAFFIC_CONTROLLER: EventDef = event_def(
    11001759,
    "Script.M31302000.S11001759",
    EventKind::Npc,
    air_traffic_controller,
);

fn air_traffic_controller(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "We can launch the airship$R;but moving is dangerous.$R;$R It feels like Whale Mountain$R;is pulling us in$R;and we end up crashing.$R;", "Air Traffic Controller")
    })
}

/// Bunny Shop (11001903), Shop Zone (map 31302000): opens shop 411.
pub const BUNNY_SHOP: EventDef = event_def(
    11001903,
    "Script.M31302000.S11001903",
    EventKind::Npc,
    bunny_shop,
);

fn bunny_shop(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "....$R;", "Bunny Shop")?;
        ctx.open_shop_buy(411).await
    })
}

pub static EVENTS: &[EventDef] = &[
    DEALER_11001744,
    DEALER_11001745,
    DEALER_11001746,
    DEALER_11001747,
    DEALER_11001748,
    DEALER_11001749,
    DEALER_11001750,
    FUKA,
    GAMBLER_DYNE,
    HANDSOME_BOY,
    LOSING_MAN,
    PRIZE_EXCHANGE,
    RECYCLE_DEVICE_1,
    RECYCLE_DEVICE_2,
    RECYCLE_DEVICE_3,
    SUSPICIOUS_MAN,
    TOP_MODEL_11001764,
    TOP_MODEL_11001765,
    TOP_MODEL_11001766,
    TOP_MODEL_11001767,
    TOP_MODEL_11001768,
    TOP_MODEL_11001769,
    ECOIN_COUNTER_11001733,
    ECOIN_COUNTER_11001734,
    ECOIN_COUNTER_11001735,
    AIR_TRAFFIC_CONTROLLER,
    BUNNY_SHOP,
];
