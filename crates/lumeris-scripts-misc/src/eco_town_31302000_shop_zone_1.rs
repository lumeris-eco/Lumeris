//! ECO Town: the Shop Zone (shops and idle NPCs) and the hot spring Changing Room's idle NPCs.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};

// ---- Shop Zone (map 31302000) --------------------------------------------------------------------------------------

/// Curious Man (11001882), Shop Zone (map 31302000): one line of idle talk.
pub const CURIOUS_MAN: EventDef = event_def(
    11001882,
    "Script.M31302000.S11001882",
    EventKind::Npc,
    curious_man,
);

fn curious_man(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_t(0, "Incomprehensible....$R;", "Curious Man") })
}

/// Dejiko-Gazing Man (11001878), Shop Zone (map 31302000): idle talk about Dejiko.
pub const DEJIKO_GAZING_MAN: EventDef = event_def(
    11001878,
    "Script.M31302000.S11001878",
    EventKind::Npc,
    dejiko_gazing_man,
);

fn dejiko_gazing_man(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            0,
            "She's so cute~.$R;Did you know? That girl's name is Dejiko-chan.$R;$R Sigh~.$R;Lately I spend my days just gazing at her....$R;",
            "Man Gazing at Dejiko",
        )
    })
}

/// Di Gi Charat (11001762), Shop Zone (map 31302000): greets the player.
pub const DI_GI_CHARAT: EventDef = event_def(
    11001762,
    "Script.M31302000.S11001762",
    EventKind::Npc,
    di_gi_charat,
);

fn di_gi_charat(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "The Gamers$R;ECO Town branch is open nyo!$R;$P It's a strange place but$R;Dejiko will do her best here too nyo.$R;",
            "Di Gi Charat",
        )
    })
}

const ERYU: u32 = 11001880;
const ARU: u32 = 11001881;

/// Eager Al (11001881), Shop Zone (map 31302000): a short exchange with Eager Eryu.
pub const EAGER_AL: EventDef =
    event_def(ARU, "Script.M31302000.S11001881", EventKind::Npc, eager_al);

fn eager_al(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(0, "Hey, let's go quickly!$R;", "Eager Aru")?;
        ctx.say_npc_t(
            ERYU,
            0,
            "W-wait!$R;$R Let me take a deep breath!$R;",
            "Eager Eryu",
        )
    })
}

/// Eager Eryu (11001880), Shop Zone (map 31302000): a short exchange with Eager Al.
pub const EAGER_ERYU: EventDef = event_def(
    ERYU,
    "Script.M31302000.S11001880",
    EventKind::Npc,
    eager_eryu,
);

fn eager_eryu(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            0,
            "Aru! We're going to$R;obtain the Tedanian Dream$R;right here!$R;",
            "Eager Eryu",
        )?;
        ctx.say_npc_t(ARU, 0, "Whatever, just hurry up!$R;", "Eager Aru")?;
        ctx.say_t(
            0,
            "W-wait a moment!$R;I-I'm not mentally prepared yet....$R;",
            "Eager Eryu",
        )
    })
}

/// Fountain-Watching Man (11001875), Shop Zone (map 31302000): one line of idle talk.
pub const FOUNTAIN_WATCHING_MAN: EventDef = event_def(
    11001875,
    "Script.M31302000.S11001875",
    EventKind::Npc,
    fountain_watching_man,
);

fn fountain_watching_man(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            0,
            "....I'm just gazing at this fountain$R;patiently waiting for$R;my luck to come back....$R;",
            "Man Gazing at Fountain",
        )
    })
}

const JUGGLER: &str = "Furniture Shop Jugler";

/// Furniture Shop Juggler (11001910), Shop Zone (map 31302000): large and small furniture shops.
pub const FURNITURE_SHOP_JUGGLER: EventDef = event_def(
    11001910,
    "Script.M31302000.S11001910",
    EventKind::Npc,
    furniture_shop_juggler,
);

fn furniture_shop_juggler(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "Welcome!$R;$R How about a 'Bath Set'$R;as a souvenir!$R;",
            JUGGLER,
        )?;
        match ctx
            .select(
                "Take your time!",
                "",
                &[
                    "I'm fine",
                    "Show me large furniture",
                    "Show me small furniture",
                ],
            )
            .await?
        {
            2 => ctx.open_shop_buy(408).await?,
            3 => ctx.open_shop_buy(409).await?,
            _ => {}
        }
        ctx.say_t(
            131,
            "(....Lente-chan is so cute.)$R;$R ....ah!$R;Please come again!$R;",
            JUGGLER,
        )
    })
}

/// General Store Rente (11001909), Shop Zone (map 31302000): general store.
pub const GENERAL_STORE_RENTE: EventDef = event_def(
    11001909,
    "Script.M31302000.S11001909",
    EventKind::Npc,
    general_store_rente,
);

fn general_store_rente(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "Welcome!$R;$R How about a 'Headrest Towel'$R;for the hot spring?$R;",
            "General Store Lente",
        )?;
        ctx.open_shop_buy(410).await?;
        ctx.say_t(131, "Thank you very much!$R;", "General Store Lente")
    })
}

const HUNGRY_MAN_ID: u32 = 11001874;

/// Hungry Man (11001874), Shop Zone (map 31302000): one line of idle talk.
pub const HUNGRY_MAN: EventDef = event_def(
    HUNGRY_MAN_ID,
    "Script.M31302000.S11001874",
    EventKind::Npc,
    hungry_man,
);

fn hungry_man(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(0, "You should be careful in the$R;Attraction Zone too....$R;$R You'll end up like us....$R;", "Hungry Man")
    })
}

/// Hungry Woman (11001873), Shop Zone (map 31302000): a short exchange with the Hungry Man.
pub const HUNGRY_WOMAN: EventDef = event_def(
    11001873,
    "Script.M31302000.S11001873",
    EventKind::Npc,
    hungry_woman,
);

fn hungry_woman(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            0,
            "Ah~....$R;I'm so hungry~....$R;$R Hey you, go buy me something~.$R;",
            "Hungry Woman",
        )?;
        ctx.say_npc_t(
            HUNGRY_MAN_ID,
            0,
            "Go yourself~....$R;Get me something while you're at it....$R;",
            "Hungry Man",
        )
    })
}

/// Man Who Lost Everything (11001877), Shop Zone (map 31302000): one line of idle talk.
pub const MAN_WHO_LOST_EVERYTHING: EventDef = event_def(
    11001877,
    "Script.M31302000.S11001877",
    EventKind::Npc,
    man_who_lost_everything,
);

fn man_who_lost_everything(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            0,
            "Damn it, damn it!$R;Pulling a Joker right then$R;is just dirty!$R;",
            "Man Who Lost Everything",
        )
    })
}

/// Menu-Pondering Woman (11001879), Shop Zone (map 31302000): one line of idle talk.
pub const MENU_PONDERING_WOMAN: EventDef = event_def(
    11001879,
    "Script.M31302000.S11001879",
    EventKind::Npc,
    menu_pondering_woman,
);

fn menu_pondering_woman(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            0,
            "Hmm, the menu has so many$R;things I can't choose from!$R;$R I want to try them all but$R;I can't eat all of it alone....$R;$R Hmm....$R;",
            "Woman Choosing Menu",
        )
    })
}

/// Nekomata Clerk (11001760), Shop Zone (map 31302000): Nekomata Restaurant shop.
pub const NEKOMATA_CLERK: EventDef = event_def(
    11001760,
    "Script.M31302000.S11001760",
    EventKind::Npc,
    nekomata_clerk,
);

fn nekomata_clerk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "Welcome!$R;To the Nekomata Restaurant!$R;$R Today's recommendation is$R;the 'Sea Urchin Helmet'.$R;$R The spiky head is sure to$R;win the hearts of boyfriends$R;and girlfriends alike ♪$R;",
            "Nekomata Clerk",
        )?;
        ctx.open_shop_buy(407).await?;
        ctx.say_t(131, "Come again~ ♪$R;", "Nekomata Clerk")
    })
}

/// Sitting Man (11001876), Shop Zone (map 31302000): one line of idle talk.
pub const SITTING_MAN: EventDef = event_def(
    11001876,
    "Script.M31302000.S11001876",
    EventKind::Npc,
    sitting_man,
);

fn sitting_man(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            0,
            "Is this a dream?....$R;$R This town that should only have Tedanians$R;now has Emils and Dominions....$R;",
            "Sitting Man",
        )
    })
}

// ---- Changing Room (map 31304000) ----------------------------------------------------------------------------------

const VALUABLES_STORAGE: u32 = 11001737;
const ELLE: u32 = 11001861;
const CLE: u32 = 11001862;

/// Beautiful-Skin Woman (11001852), Changing Room (map 31304000): one line of idle talk.
pub const BEAUTIFUL_SKIN_WOMAN: EventDef = event_def(
    11001852,
    "Script.M31304000.S11001852",
    EventKind::Npc,
    beautiful_skin_woman,
);

fn beautiful_skin_woman(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            0,
            "After soaking in the hot water,$R;applying something cold to your face is great.$R;$RIt tightens your skin and$R;makes your pores less noticeable.$R;",
            "Beautiful Skin Woman",
        )
    })
}

/// Depositing Man (11001864), Changing Room (map 31304000): a short exchange with the Valuables Storage.
pub const DEPOSITING_MAN: EventDef = event_def(
    11001864,
    "Script.M31304000.S11001864",
    EventKind::Npc,
    depositing_man,
);

fn depositing_man(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            0,
            "Excuse me~.$R;$RPlease keep my$R;precious belongings safe~.$R;",
            "Man Depositing",
        )?;
        ctx.say_npc_t(
            VALUABLES_STORAGE,
            131,
            "Your precious belongings, got it!$R;Understood~.$R;$RPlease enjoy the hot spring at your leisure.$R;",
            "Valuables Storage",
        )
    })
}

/// Depositing Woman (11001863), Changing Room (map 31304000): a short exchange with the Valuables Storage.
pub const DEPOSITING_WOMAN: EventDef = event_def(
    11001863,
    "Script.M31304000.S11001863",
    EventKind::Npc,
    depositing_woman,
);

fn depositing_woman(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            0,
            "Excuse me~.$R;$RThis and this and this!$R;Please keep them safe~.$R;",
            "Woman Depositing",
        )?;
        ctx.say_npc_t(
            VALUABLES_STORAGE,
            131,
            "This and this and this, got it!$R;Understood~.$R;$RPlease enjoy the hot spring at your leisure.$R;",
            "Valuables Storage",
        )
    })
}

/// Gossip-Loving El (11001861), Changing Room (map 31304000): gossip with Loose-Lipped Cle.
pub const GOSSIP_LOVING_EL: EventDef = event_def(
    ELLE,
    "Script.M31304000.S11001861",
    EventKind::Npc,
    gossip_loving_el,
);

fn gossip_loving_el(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            0,
            "Hey hey, did you hear, did you hear?$R;$RAbout the rumor of the unseen$R;mysterious gaze in the women's changing room....$R;",
            "Gossipy Elle",
        )?;
        ctx.say_npc_t(CLE, 0, "What's that, what's that~?$R;", "Loose-Lipped Cle")?;
        ctx.say_t(
            0,
            "It's a rumor, but apparently$R;when you're changing in the$R;women's changing room,$R;you can feel an intense gaze from$R;the supposedly empty changing room!$R;",
            "Gossipy Elle",
        )?;
        ctx.say_npc_t(CLE, 0, "And then, and then?$R;", "Loose-Lipped Cle")?;
        ctx.say_t(
            0,
            "And the rumor says the source of the gaze$R;....is the ghost of an Innsmouth$R;who drowned in this hot spring!$R;",
            "Gossipy Elle",
        )?;
        ctx.say_npc_t(
            CLE,
            0,
            "Eh~, really!?$R;$RI'm so scared, I can't go into$R;the changing room alone anymore~.$R;",
            "Loose-Lipped Cle",
        )?;
        ctx.say_t(
            0,
            "What we talked about here is$R;a secret between just you and me!$R;",
            "Gossipy Elle",
        )?;
        ctx.say_npc_t(CLE, 0, "Y-yeah!$R;", "Loose-Lipped Cle")
    })
}

/// Interested Man (11001866), Changing Room (map 31304000): one line of idle talk.
pub const INTERESTED_MAN: EventDef = event_def(
    11001866,
    "Script.M31304000.S11001866",
    EventKind::Npc,
    interested_man,
);

fn interested_man(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            0,
            "Aaaah!!$R;$RI can't hold back anymore!$R;",
            "Interested Man",
        )
    })
}

/// Loose-Lipped Cle (11001862), Changing Room (map 31304000): gossip with Gossip-Loving El.
pub const LOOSE_LIPPED_CLE: EventDef = event_def(
    CLE,
    "Script.M31304000.S11001862",
    EventKind::Npc,
    loose_lipped_cle,
);

fn loose_lipped_cle(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            0,
            "Hey, hey!$R;$RThe true identity of the$R;mysterious shadow appearing in the women's changing room$R;is an old man with a$R;blue, slimy body!$R;",
            "Loose-Lipped Cle",
        )?;
        ctx.say_npc_t(
            ELLE,
            0,
            "Cle!$R;$RThat's....not quite right....$R;",
            "Gossipy Elle",
        )?;
        ctx.say_t(0, "Huh?$R;", "Loose-Lipped Cle")
    })
}

/// Observing Woman (11001857), Changing Room (map 31304000): one line of idle talk.
pub const OBSERVING_WOMAN: EventDef = event_def(
    11001857,
    "Script.M31304000.S11001857",
    EventKind::Npc,
    observing_woman,
);

fn observing_woman(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            0,
            "Eh? What am I doing here?$R;$R....I get embarrassed when there are people around$R;and can't change clothes.$R;$RSo I'm waiting here for$R;everyone to leave the changing room.$R;",
            "Watching Woman",
        )
    })
}

/// Post-Bath Woman (11001858), Changing Room (map 31304000): one line of idle talk.
pub const POST_BATH_WOMAN: EventDef = event_def(
    11001858,
    "Script.M31304000.S11001858",
    EventKind::Npc,
    post_bath_woman,
);

fn post_bath_woman(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            65535,
            "Ahh~, maybe I should just$R;fall asleep here.$R;",
            "Post-Bath Woman",
        )
    })
}

/// Relaxing Woman (11001865), Changing Room (map 31304000): one line of idle talk.
pub const RELAXING_WOMAN: EventDef = event_def(
    11001865,
    "Script.M31304000.S11001865",
    EventKind::Npc,
    relaxing_woman,
);

fn relaxing_woman(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_t(0, "Drowsy....$R;", "Relaxing Woman") })
}

/// Sharp Woman (11001853), Changing Room (map 31304000): one line of idle talk.
pub const SHARP_WOMAN: EventDef = event_def(
    11001853,
    "Script.M31304000.S11001853",
    EventKind::Npc,
    sharp_woman,
);

fn sharp_woman(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            0,
            "I can't change clothes$R;with that gaze on me....$R;",
            "Sharp-Sensed Woman",
        )
    })
}

/// Troubled Woman (11001851), Changing Room (map 31304000): one line of idle talk.
pub const TROUBLED_WOMAN: EventDef = event_def(
    11001851,
    "Script.M31304000.S11001851",
    EventKind::Npc,
    troubled_woman,
);

fn troubled_woman(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            0,
            "Why do milk and coffee milk$R;after a bath taste so good?$R;$RHmm~, it's a real puzzle.$R;",
            "Troubled Woman",
        )
    })
}

pub static EVENTS: &[EventDef] = &[
    CURIOUS_MAN,
    DEJIKO_GAZING_MAN,
    DI_GI_CHARAT,
    EAGER_AL,
    EAGER_ERYU,
    FOUNTAIN_WATCHING_MAN,
    FURNITURE_SHOP_JUGGLER,
    GENERAL_STORE_RENTE,
    HUNGRY_MAN,
    HUNGRY_WOMAN,
    MAN_WHO_LOST_EVERYTHING,
    MENU_PONDERING_WOMAN,
    NEKOMATA_CLERK,
    SITTING_MAN,
    BEAUTIFUL_SKIN_WOMAN,
    DEPOSITING_MAN,
    DEPOSITING_WOMAN,
    GOSSIP_LOVING_EL,
    INTERESTED_MAN,
    LOOSE_LIPPED_CLE,
    OBSERVING_WOMAN,
    POST_BATH_WOMAN,
    RELAXING_WOMAN,
    SHARP_WOMAN,
    TROUBLED_WOMAN,
];
