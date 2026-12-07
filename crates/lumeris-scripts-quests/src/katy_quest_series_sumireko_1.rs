//! Sumireko quest: Onigiri Kado meets his child Riro in the Southern Army Mansion, the Cat Spirit (Sumiko) that
//! watched over Riro joins the PC, and the Hybrid City Knights search Martha's airship garden.

use futures::future::BoxFuture;
use lumeris_db::global::PcGender;
use lumeris_db::item::EquipSlot;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::Neko_03;

const ONIGIRI: u32 = 11001092;
const RIRO: u32 = 11001082;
/// Riro as heard inside Onigiri Kado's scenes.
const RIRO_TALK: u32 = 11001083;
const MARTHA: u32 = 11001089;
const KNIGHT_CAPTAIN: u32 = 11001095;
const KNIGHT: u32 = 11001096;
const MOMOKO: u32 = 10017900;
const RYOKUKO: u32 = 10017902;
const AIKO: u32 = 10017903;
const YAMABUKI: u32 = 10017905;
const SUMIREKO: u32 = 10017906;

const T_YAMABUKI: &str = "Cat Spirit (Yamabuki)";
const T_MOMOKO: &str = "Cat Spirit (Momoko)";
const T_RYOKUKO: &str = "Cat Spirit (Ryokuko)";
const T_AIKO: &str = "Cat Spirit (Aiko)";
const T_SUMIKO: &str = "Cat Spirit (Sumiko)";

const YAMABUKI_MOMOKO_1: &str = "Momoko! Momoko?$R;$RSister! Sumiko sister!!$R;$P??$R...Momoko?$R;$R...Why so shy?$RYour face is all red?$R;";
const YAMABUKI_MOMOKO_2: &str = "Mm!?...So... that...$R;$RSister...$RSumiko sister......?$R;";
const RYOKUKO_MOMOKO_1: &str = "Sister...$RIt's Sumiko sister, isn't it...?$R;";
const RYOKUKO_MOMOKO_2: &str =
    "Sister...$R...You're there, right?$R;$R...Sumiko sister... please answer$R;";
const AIKO_MOMOKO_1: &str = "Sister...... Momoko sister!$R;$RSumiko sister, right?$R;$PWow$RMomoko sister's face is bright red$R;$RTurns out you're a bit mature?$R;";
const AIKO_MOMOKO_2: &str =
    "Really! Ai! That's too much...$R;$RSumiko sister... you're there...?$R;";
const RYOKUKO_CHEERFUL: &str =
    "......Momoko sister always laughs cheerfully$R;$RTo see sister like this is a first...$R;";

/// The lines that differ between Onigiri Kado's and Riro's telling of the same scene.
struct Lines {
    /// Title of Ryokuko's first remark.
    ryokuko: &'static str,
    /// Title of Aiko's first remark and of her greeting to Sumiko.
    aiko: &'static str,
    /// Title of Aiko's line when she is the equipped pet and Momoko is carried.
    aiko_with_momoko: &'static str,
    /// Onigiri Kado's explanation to a male PC.
    gentleman: &'static str,
    /// Title of the closing line once Sumiko has joined Momoko.
    last: &'static str,
}

const ONIGIRI_LINES: Lines = Lines {
    ryokuko: "Kaite (Ryokuko)",
    aiko: "Kaite (Aiko)",
    aiko_with_momoko: "Cat Spirit (Ai)",
    gentleman: "Riro is talking about this gentleman$RHe has other cat spirit companions$R;$RSo I can be with my companions$RHe'll send me away$RYou'll no longer have me by your side to help$R;",
    last: T_RYOKUKO,
};

const RIRO_LINES: Lines = Lines {
    ryokuko: T_RYOKUKO,
    aiko: T_AIKO,
    aiko_with_momoko: T_AIKO,
    gentleman: "Riro! He's talking about this gentleman$RHe has other cat spirit companions$R;$RSo I can be with my companions$RHe'll send me away$RYou'll no longer have me by your side to help$R;",
    last: T_SUMIKO,
};

fn pet(ctx: &mut ScriptCtx) -> Result<Option<u32>, ScriptError> {
    ctx.pc_mut(|pc| pc.inventory.equipment(EquipSlot::Pet).map(|i| i.id))
}

fn carries(ctx: &mut ScriptCtx, id: u32) -> Result<bool, ScriptError> {
    Ok(ctx.count_item(id)? >= 1)
}

/// The cat spirit `id` is the equipped pet, or it is carried while no pet is equipped.
fn present(ctx: &mut ScriptCtx, pet: Option<u32>, id: u32) -> Result<bool, ScriptError> {
    match pet {
        Some(p) => Ok(p == id),
        None => carries(ctx, id),
    }
}

/// The cat spirit `id` is the equipped pet or carried.
fn holds(ctx: &mut ScriptCtx, pet: Option<u32>, id: u32) -> Result<bool, ScriptError> {
    Ok(pet == Some(id) || carries(ctx, id)?)
}

/// Onigiri Kado recognises Riro as his child.
fn reunion(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_03::TalkedToPotakaAgain, true))?;
    ctx.wait(1000)?;
    ctx.say_npc(ONIGIRI, 131, "This short sword...$RIt's the keepsake I left with that woman$Rwhen we parted ways...$R;$PAnd your hair, your eyes...$RYou really do look just like her$R;$RYou really are my...$R;")?;
    ctx.say_npc(
        RIRO_TALK,
        131,
        "Da... Daddy...$R;$RYou... are... my... my father?$R;",
    )?;
    ctx.say_npc(
        MARTHA,
        131,
        "Riro...$R;$RDaddy is so glad$Rhe could finally meet you$R;",
    )?;
    ctx.say_npc(ONIGIRI, 131, "...So I had a child...$R;$RWhen we parted$Rshe never said a word...$R;$R...I had no idea... I'm so... sorry...$RAll these years, you must have been so lonely...?$R;")?;
    ctx.say_npc(
        RIRO_TALK,
        131,
        "Mm$R...But I had a guardian,$R;$Rso it wasn't... too lonely$R;",
    )?;
    ctx.say_npc(MARTHA, 131, "??$R;$RA guardian?$R;")
}

/// The PC's cat spirits notice Riro's guardian; with a sister present Sumiko comes out.
async fn cat_spirits(ctx: &mut ScriptCtx, l: &Lines) -> ScriptResult {
    ctx.say_npc_t(0, 131, "Meow$R;", "Cat Spirit?")?;
    let pet = pet(ctx)?;
    if present(ctx, pet, YAMABUKI)? {
        ctx.say_npc_t(
            0,
            131,
            "Eh!?$R;$RSo it really is like that!?$R;",
            T_YAMABUKI,
        )?;
    }
    if present(ctx, pet, MOMOKO)? {
        ctx.say_npc_t(0, 131, "Eh!... Just as I thought...$R;", T_MOMOKO)?;
    }
    if present(ctx, pet, RYOKUKO)? {
        ctx.say_npc_t(
            0,
            131,
            "Just as I thought......$R;$R...Sister... Sumiko sister?$R;",
            l.ryokuko,
        )?;
    }
    if present(ctx, pet, AIKO)? {
        ctx.say_npc_t(
            0,
            131,
            "Eh!... Just as I thought...$R;$RIt's clearly about big sister$R;",
            l.aiko,
        )?;
    }
    // Only one pet can be equipped, so a pair is the equipped one plus a carried one, or both carried.
    if holds(ctx, pet, YAMABUKI)? && holds(ctx, pet, MOMOKO)? {
        ctx.say_npc_t(0, 131, YAMABUKI_MOMOKO_1, T_YAMABUKI)?;
        ctx.say_npc_t(0, 131, YAMABUKI_MOMOKO_2, T_MOMOKO)?;
        return get_sumireko(ctx, l).await;
    }
    if holds(ctx, pet, RYOKUKO)? && holds(ctx, pet, MOMOKO)? {
        ctx.say_npc_t(0, 131, RYOKUKO_MOMOKO_1, T_MOMOKO)?;
        ctx.say_npc_t(0, 131, RYOKUKO_MOMOKO_2, T_RYOKUKO)?;
        return get_sumireko(ctx, l).await;
    }
    let aiko_title = if pet == Some(AIKO) && carries(ctx, MOMOKO)? {
        Some(l.aiko_with_momoko)
    } else if carries(ctx, AIKO)? && holds(ctx, pet, MOMOKO)? {
        Some(T_AIKO)
    } else {
        None
    };
    if let Some(title) = aiko_title {
        ctx.say_npc_t(0, 131, AIKO_MOMOKO_1, title)?;
        ctx.say_npc_t(0, 131, AIKO_MOMOKO_2, T_MOMOKO)?;
        return get_sumireko(ctx, l).await;
    }
    if present(ctx, pet, MOMOKO)? {
        ctx.say_npc_t(
            0,
            131,
            "Sister...$R;$RSumiko sister, right......?$R;",
            T_MOMOKO,
        )?;
        return get_sumireko(ctx, l).await;
    }
    if present(ctx, pet, YAMABUKI)? {
        ctx.say_npc_t(
            0,
            131,
            "Sister...$R;$R...Sumiko sister......?$R;",
            T_YAMABUKI,
        )?;
        return get_sumireko(ctx, l).await;
    }
    if present(ctx, pet, RYOKUKO)? {
        ctx.say_npc_t(
            0,
            131,
            "Sister...$R...You're over there, right?$R;$R...Sumiko sister... please answer$R;",
            T_RYOKUKO,
        )?;
        return get_sumireko(ctx, l).await;
    }
    if present(ctx, pet, AIKO)? {
        ctx.say_npc_t(0, 131, "Sister...... Sumiko sister!$R;", T_AIKO)?;
        return get_sumireko(ctx, l).await;
    }
    ctx.say_npc(
        0,
        131,
        "Oh? Could it be...$R;$RA cat spirit has possessed Riro...?$R;",
    )
}

/// Hands over the Cat Spirit (Sumiko) when it fits and ends the quest, otherwise Sumiko stays with Riro.
async fn get_sumireko(ctx: &mut ScriptCtx, l: &Lines) -> ScriptResult {
    if ctx.check_inventory(SUMIREKO, 1)? {
        // gift: quest reward, once, guarded by `Neko_03::SumirekoQuestDone` and `Neko_03::GotSumireko`
        ctx.give_item(SUMIREKO, 1, 0, 0)?;
        ctx.pc_mut(|pc| {
            pc.a_mask.set_flag(Neko_03::SumirekoQuestDone, true);
            pc.c_mask.set_flag(Neko_03::GotSumireko, true);
        })?;
        ctx.say_npc(0, 131, "Meowoo!!$R;")?;
        ctx.wait(1000)?;
        ctx.play_sound(4012, false, 100, 50)?;
        ctx.show_effect(4131)?;
        ctx.wait(6000)?;
        ctx.say_npc(0, 131, "Obtained 'Cat Spirit (Sumiko)'!$R;")?;
        ctx.say_npc(ONIGIRI, 131, "Oh?$R;$RAhh! So a cat spirit has been watching over him!$R;$RTaking care of Riro all this time... thank you$R;")?;
        ctx.say_npc(
            RIRO_TALK,
            131,
            "Eh!? The cat spirit$R;$RIs leaving? What's happening?$R;",
        )?;
        if ctx.pc_mut(|pc| pc.gender)? == PcGender::Female {
            ctx.say_npc(ONIGIRI, 131, "Riro is talking about this lady$RShe has other cat spirit companions$R;$RSo I can be with my companions$RShe'll send me away$RYou'll no longer have me by your side to help$R;")?;
        } else {
            ctx.say_npc(ONIGIRI, 131, l.gentleman)?;
        }
        ctx.say_npc(
            RIRO_TALK,
            131,
            "...Mm$RI understand$R;$RThank you so much... well then... goodbye$R;",
        )?;
        ctx.say_npc_t(0, 131, "Meow......$R;", T_SUMIKO)?;
        ctx.say_npc(
            0,
            131,
            "...Eh! Just as I thought...$R;$RHow many more... will keep showing up...$R;",
        )?;
        let pet = pet(ctx)?;
        if holds(ctx, pet, MOMOKO)? {
            return momoko_cries(ctx, l, pet);
        }
        if holds(ctx, pet, RYOKUKO)? {
            ctx.say_npc_t(0, 131, "...Sumiko sister...$R;", T_RYOKUKO)?;
            return ctx.say_npc_t(0, 131, "I've missed you so much, Ryoku!$R;$RFrom now on...$RI can be with Ryoku all the time$R;", T_SUMIKO);
        }
        if holds(ctx, pet, AIKO)? {
            ctx.say_npc_t(0, 131, "...Sumiko sister...$R;$RAi is so happy$R;", l.aiko)?;
            return ctx.say_npc_t(
                0,
                131,
                "I'm so happy too!$R;$RFrom now on...$RI can be with Ai all the time$R;",
                T_SUMIKO,
            );
        }
        if holds(ctx, pet, YAMABUKI)? {
            ctx.say_npc_t(
                0,
                131,
                "...Sumiko sister! Is it really Sumiko sister?$R;",
                T_YAMABUKI,
            )?;
            return ctx.say_npc_t(0, 131, "Mm! Hehe!$RYamabuki, you're really something!!$R;$RFrom now on...$RI can be with Yamabuki all the time$R;", T_SUMIKO);
        }
        return Ok(());
    }
    ctx.wait(1000)?;
    ctx.play_sound(4012, false, 100, 50)?;
    ctx.show_effect(4131)?;
    ctx.wait(6000)?;
    ctx.say_npc_t(0, 131, "Meow meow...$R;", T_SUMIKO)?;
    ctx.say_npc(0, 131, "??$RReally!?$R;$RYour inventory is full$R;")?;
    ctx.say_npc_t(0, 131, "Meow...$R;", T_SUMIKO)
}

/// Yamabuki and her sisters talk about why Momoko always acts cheerful.
fn yamabuki_wonders(ctx: &mut ScriptCtx, pet: Option<u32>) -> ScriptResult {
    ctx.say_npc_t(
        0,
        131,
        "Momoko was crying......$R;$RShe used to be such a cheerful child$R;",
        T_YAMABUKI,
    )?;
    // An equipped and a carried copy each play the exchange.
    for hit in [pet == Some(RYOKUKO), carries(ctx, RYOKUKO)?] {
        if hit {
            ctx.say_npc_t(0, 131, "......Momoko sister$Rhas really had it tough$R;$RFor our sake$Rsister has been working hard, it must be exhausting$R;", T_RYOKUKO)?;
            ctx.say_npc_t(0, 131, "Eh... So that's how it is...$R;", T_YAMABUKI)?;
        }
    }
    for hit in [pet == Some(AIKO), carries(ctx, AIKO)?] {
        if hit {
            ctx.say_npc_t(
                0,
                131,
                "Momoko sister, for our sake...$R;$Rhas always been so cheerful$R;",
                T_AIKO,
            )?;
            ctx.say_npc_t(0, 131, "...So that's how it is...$R;", T_YAMABUKI)?;
        }
    }
    ctx.say_npc_t(0, 131, "...So... Momoko...$Rfor our sake$Rhas been pretending to be strong and cheerful all along......$R;", T_YAMABUKI)
}

/// Momoko cries on meeting Sumiko again and the other sisters react.
fn momoko_cries(ctx: &mut ScriptCtx, l: &Lines, pet: Option<u32>) -> ScriptResult {
    ctx.say_npc_t(0, 131, "Sister......$R;$Rsob sob...$R;", T_MOMOKO)?;
    ctx.say_npc_t(
        0,
        131,
        "Momoko? What's wrong?$R;$RWhy are you crying!$RIt's not like you!$R;",
        T_SUMIKO,
    )?;
    ctx.say_npc_t(
        0,
        131,
        "Sister...$RSumiko sister...$R;$RSumiko sister......$R;",
        T_MOMOKO,
    )?;
    // An equipped and a carried copy each play their part.
    for hit in [pet == Some(YAMABUKI), carries(ctx, YAMABUKI)?] {
        if hit {
            yamabuki_wonders(ctx, pet)?;
        }
    }
    for hit in [pet == Some(AIKO), carries(ctx, AIKO)?] {
        if hit {
            ctx.say_npc_t(
                0,
                131,
                "...Momoko sister is crying......$R;$RS... so... sob sob$R;",
                T_AIKO,
            )?;
            if pet == Some(RYOKUKO) {
                ctx.say_npc_t(0, 131, RYOKUKO_CHEERFUL, T_RYOKUKO)?;
            }
            if carries(ctx, RYOKUKO)? {
                ctx.say_npc_t(0, 131, RYOKUKO_CHEERFUL, T_RYOKUKO)?;
            }
        }
    }
    for hit in [pet == Some(RYOKUKO), carries(ctx, RYOKUKO)?] {
        if hit {
            ctx.say_npc_t(0, 131, RYOKUKO_CHEERFUL, T_RYOKUKO)?;
        }
    }
    ctx.say_npc_t(
        0,
        131,
        "Don't cry...$R;$RFrom now on...$RWe can all be together always$R;",
        l.last,
    )
}

// ---- Southern Army Mansion Commander's Office: Onigiri Kado (11001092) ---------------------------------------------

/// Onigiri Kado (11001092), Southern Army Mansion Commander's Office (map 30102001): recognises Riro as his child and
/// lets the PC's cat spirits draw out Cat Spirit (Sumiko).
pub const ONIGIRI_KADO: EventDef = event_def(
    ONIGIRI,
    "Script.M30102001.S11001092",
    EventKind::Npc,
    onigiri_kado,
);

fn onigiri_kado(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (started, done, left, again, got) = ctx.pc_mut(|pc| {
            (
                pc.a_mask.test_flag(Neko_03::SumirekoQuestStarted),
                pc.a_mask.test_flag(Neko_03::SumirekoQuestDone),
                pc.c_mask.test_flag(Neko_03::LeftWithRiro),
                pc.c_mask.test_flag(Neko_03::TalkedToPotakaAgain),
                pc.c_mask.test_flag(Neko_03::GotSumireko),
            )
        })?;
        let waiting = started && !done && again && !got;
        if started && !done && left && !again {
            reunion(ctx)?;
        } else if !waiting {
            return ctx.say_npc(ONIGIRI, 131, "Is that so!?$RSo your name is Riro$R;$RIt must have been the name your mother gave you$R;");
        }
        cat_spirits(ctx, &ONIGIRI_LINES).await
    })
}

// ---- Southern Army Mansion Commander's Office: Riro (11001082) -----------------------------------------------------

/// Riro (11001082), Southern Army Mansion Commander's Office (map 30102001): the reunion with Onigiri Kado, told from
/// Riro's side, ending with Cat Spirit (Sumiko).
pub const RIRO_OFFICE: EventDef =
    event_def(RIRO, "Script.M30102001.S11001082", EventKind::Npc, riro);

fn riro(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (started, done, left, again) = ctx.pc_mut(|pc| {
            (
                pc.a_mask.test_flag(Neko_03::SumirekoQuestStarted),
                pc.a_mask.test_flag(Neko_03::SumirekoQuestDone),
                pc.c_mask.test_flag(Neko_03::LeftWithRiro),
                pc.c_mask.test_flag(Neko_03::TalkedToPotakaAgain),
            )
        })?;
        if started && !done && left && !again {
            reunion(ctx)?;
            return cat_spirits(ctx, &RIRO_LINES).await;
        }
        ctx.say_npc(RIRO, 131, "Daddy......$R;")
    })
}

// ---- Sky Garden Courtyard: Martha (11001089) -----------------------------------------------------------------------

/// Martha (11001089), Sky Garden Courtyard (map 50006000): the Hybrid City Knights search her airship garden and take
/// Riro away.
pub const MARTHA_GARDEN: EventDef =
    event_def(MARTHA, "Script.M50006000.S11001089", EventKind::Npc, martha);

fn martha(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (started, done, marsha, momoko, potaka) = ctx.pc_mut(|pc| {
            (
                pc.a_mask.test_flag(Neko_03::SumirekoQuestStarted),
                pc.a_mask.test_flag(Neko_03::SumirekoQuestDone),
                pc.c_mask.test_flag(Neko_03::TalkedToMarshaOnAirship),
                pc.c_mask.test_flag(Neko_03::TalkedToMomokoOnAirship),
                pc.c_mask.test_flag(Neko_03::TalkedToPotaka),
            )
        })?;
        if started && !done && ((momoko && !potaka) || (marsha && !momoko)) {
            return ctx.say_npc(MARTHA, 131, "What should I do...$RRiro......$R;");
        }
        ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_03::TalkedToMarshaOnAirship, true))?;
        ctx.say_npc(MARTHA, 131, "!!...The Hybrid City Knights' armored squad!?$R;$RYou people are despicable!!$RHow can you barge into$Rsomeone else's airship garden so casually?$R;")?;
        ctx.say_npc(KNIGHT_CAPTAIN, 131, "We are the Hybrid City Knights Order's$Raerial reconnaissance squad$R;$RWe're acting on orders from above$Reven though we know it's unreasonable$Rwe still need to search Martha's airship garden!$R;$POf course, aside from the 'target' we're looking for$Rwe won't take anyone else$R;$RBy our orders, until the investigation is complete$Rthis airship garden is temporarily under our management$R;")?;
        ctx.say_npc(
            KNIGHT,
            131,
            "Captain!$RThe 'target' has been transferred to the cargo bay!$R;",
        )?;
        ctx.say_npc(KNIGHT_CAPTAIN, 131, "Good! Tell them to depart!$R;")?;
        ctx.say_npc(MARTHA, 131, "Captain?...Riro!!$R;")?;
        ctx.play_sound(2438, false, 100, 50)?;
        ctx.wait(2000)?;
        ctx.say_npc(MARTHA, 131, "How could it be......$R;")?;
        ctx.say_npc(KNIGHT, 131, "We couldn't find the 'target'$Rjust one pet$R;$RAnd a large amount of failed synthesis materials......$R;")?;
        ctx.say_npc(MARTHA, 131, "Aiyaiyai!!$RTha...that... is for cooking......$R;$PI even put it under the bed...$R;$RAh~ really!$R;")
    })
}

// ---- Sky Garden Courtyard: Mixed Castle Knight Members (11001095, 11001096) -----------------------------------------

/// Mixed Castle Knight Member (11001095), Sky Garden Courtyard (map 50006000): silent.
pub const KNIGHT_MEMBER_A: EventDef = event_def(
    KNIGHT_CAPTAIN,
    "Script.M50006000.S11001095",
    EventKind::Npc,
    knight_silent,
);

/// Mixed Castle Knight Member (11001096), Sky Garden Courtyard (map 50006000): silent.
pub const KNIGHT_MEMBER_B: EventDef = event_def(
    KNIGHT,
    "Script.M50006000.S11001096",
    EventKind::Npc,
    knight_silent,
);

fn knight_silent(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(111, "......$R;") })
}

pub static EVENTS: &[EventDef] = &[
    ONIGIRI_KADO,
    RIRO_OFFICE,
    MARTHA_GARDEN,
    KNIGHT_MEMBER_A,
    KNIGHT_MEMBER_B,
];
