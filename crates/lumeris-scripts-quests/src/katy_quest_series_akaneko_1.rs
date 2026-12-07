//! Akaneko quest: Rita and her stone statue Halleluya in the Marionette Workshop, Halleluya's sky garden, and the
//! Cat Spirit (Akane) handed over at the end.

use futures::future::BoxFuture;
use lumeris_db::item::EquipSlot;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::Neko_05;

const RITA: u32 = 11001219;
const HALLELUYA: u32 = 11001218;
const RITA_SKY: u32 = 11001234;
const HALLELUYA_SKY: u32 = 11001220;
/// Computer ROM.
const ROM: u32 = 10057900;
/// Rita's Halleluya (Active).
const HALLELUYA_ITEM: u32 = 10057380;
const MOMOKO: u32 = 10017900;
const MIDORIKO: u32 = 10017902;
const AIKO: u32 = 10017903;
const YAMABUKI: u32 = 10017905;
const SUMIREKO: u32 = 10017906;
const AKANE: u32 = 10017907;
const TONKA_MAP: u32 = 10062000;

const GO_TITLE: &str = "Go to Halleluya's airship garden?";
const GO_OPTS: [&str; 2] = ["Go", "Don't go"];
const COME_TOGETHER: &str = "Want to come to my airship garden together?$R;";
const ASK_CRAFTSMEN: &str =
    "......?$R;$RCould you take me to a place$Rwhere there are airship garden craftsmen?$R;";
const NOT_GOING: &str = "Hmm? Not going?$R;$RThen come back when you want to!$R;";
const MASTER_NOT_GUEST: &str = "$RMaster's name isn't 'guest'!!$R;";
const AKANE_CRY: &str = "Whoo whoo...$R;$RThere's no other way... whoo whoo...$RNow... whoo whoo... there's no...$Rother way... whoo whoo... sisters... whoo whoo... will be by my side...$R;$PDon't get me wrong...!$RThis is to return to Halleluya's side!!$R;$RIt's not because I'm lonely!!!$R;";
const TOWER_PROMISE: &str = "$RDon't cry anymore... stay with us$R;$POur master will surely...$R;$RHe will surely take us to where Halleluya went$Rthe 'Tower Leading to the Sky'$R;";

fn acc(ctx: &mut ScriptCtx, f: Neko_05) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| pc.a_mask.test_flag(f))
}

fn chr(ctx: &mut ScriptCtx, f: Neko_05) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| pc.c_mask.test_flag(f))
}

fn pet(ctx: &mut ScriptCtx) -> Result<Option<u32>, ScriptError> {
    ctx.pc_mut(|pc| pc.inventory.equipment(EquipSlot::Pet).map(|i| i.id))
}

/// Which NPC the shared Halleluya talk runs under.
#[derive(Clone, Copy, PartialEq)]
enum Who {
    Rita,
    Halleluya,
}

// ---- Rita's Marionette Workshop: Rita (11001219) --------------------------------------------------------------------

/// Rita (11001219), Rita's Marionette Workshop (map 50015000): starts the Akaneko quest, takes the Computer ROM and
/// sends the PC to Halleluya's airship garden.
pub const RITA_WORKSHOP: EventDef =
    event_def(RITA, "Script.M50015000.S11001219", EventKind::Npc, rita);

fn rita(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let started = acc(ctx, Neko_05::AkanekoQuestStarted)?;
        if started
            && chr(ctx, Neko_05::GaveRomToHarleleri)?
            && !chr(ctx, Neko_05::FlyingGardenDone)?
            && ctx.count_item(ROM)? >= 1
        {
            ctx.say_npc(HALLELUYA, 131, COME_TOGETHER)?;
            return go_garden(ctx, true).await;
        }
        if started
            && chr(ctx, Neko_05::EnteredLightTower)?
            && !chr(ctx, Neko_05::GaveRomToHarleleri)?
            && ctx.count_item(ROM)? >= 1
        {
            give_rom(ctx, Who::Rita)?;
            return go_garden(ctx, true).await;
        }
        if (started
            && chr(ctx, Neko_05::WentToHarleleriFlyingGarden)?
            && !chr(ctx, Neko_05::SearchMarshaTrail)?)
            || (started
                && chr(ctx, Neko_05::GotScrapPaper)?
                && !chr(ctx, Neko_05::WentToHarleleriFlyingGarden)?)
        {
            ctx.say_npc(
                RITA,
                131,
                "Halleluya!$R;$RHow are you feeling? Anywhere not feeling well?$R;",
            )?;
            return ctx.say_npc(
                HALLELUYA,
                131,
                "...? Why so suddenly?$R;$RI'm very healthy♪$R;",
            );
        }
        if started && chr(ctx, Neko_05::ToldToFindCraftsman)? && !chr(ctx, Neko_05::GotScrapPaper)?
        {
            return ctx.say_npc(RITA, 131, "Ahh!$R;$RYou're back?$R;");
        }
        if !started && chr(ctx, Neko_05::StartedTalking)? && !chr(ctx, Neko_05::StartedGuidance)? {
            ctx.say_npc(HALLELUYA, 131, ASK_CRAFTSMEN)?;
            return guide(ctx).await;
        }
        if started
            && chr(ctx, Neko_05::StartedGuidance)?
            && !chr(ctx, Neko_05::WentToHarleleriFlyingGarden)?
        {
            return ctx.say_npc(
                RITA,
                131,
                "This child really!$RHalleluya is in your hands!$R;",
            );
        }
        ctx.say_npc(RITA, 131, "Halleluya! Just like that...$R;")?;
        halleluya_talk(ctx, Who::Rita).await
    })
}

// ---- Rita's Marionette Workshop: Rita's Halleluya (11001218) --------------------------------------------------------

/// Rita's Halleluya (11001218), Rita's Marionette Workshop (map 50015000): the stone statue who wants to build an
/// airship garden engine; same quest steps as Rita.
pub const RITAS_HALLELUYA: EventDef = event_def(
    HALLELUYA,
    "Script.M50015000.S11001218",
    EventKind::Npc,
    ritas_halleluya,
);

fn ritas_halleluya(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(halleluya_talk(ctx, Who::Halleluya))
}

/// The Computer ROM handover: takes the ROM (and the carried Halleluya) and plays the homecoming talk.
fn give_rom(ctx: &mut ScriptCtx, who: Who) -> ScriptResult {
    ctx.wait(333)?;
    ctx.show_effect_on(HALLELUYA, 4131)?;
    ctx.take_item(ROM, 1)?;
    // intentional: Halleluya goes back to the workshop whether or not the PC still carries him
    if ctx.count_item(HALLELUYA_ITEM)? >= 1 {
        ctx.take_item(HALLELUYA_ITEM, 1)?;
    }
    ctx.say_npc(0, 131, "Gave the 'Computer ROM' to Halleluya!$R;")?;
    ctx.wait(1000)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_05::GaveRomToHarleleri, true))?;
    ctx.say_npc(HALLELUYA, 131, "Mother!! I'm back!!$R;")?;
    ctx.say_npc(RITA, 131, "You're back?$R;$RBecause you came back late, I was worried...$RYou went to the Tower of Light?$R;$RMartha told me$R;$PTruly, thank you so much!$R;")?;
    ctx.say_npc(HALLELUYA, 131, "Yes! Thanks to the 'guest's help,$Rthe 'Computer ROM' was found too!$R;$RThis time, my airship garden can finally fly♪$R;$PCome on! 'Guest'!! Let's go to my airship garden!!$R;$RCome on! Mother, come along too!$R;")?;
    let msg = match who {
        Who::Rita => "Hey... Halleluya...$R;$RI have something important to tell you......$R;",
        Who::Halleluya => "...Halleluya...$R;$RI have something important to tell you......$R;",
    };
    ctx.say_npc(RITA, 131, msg)?;
    ctx.say_npc(HALLELUYA, 131, "We can talk on the airship garden too♪$R;")
}

/// Halleluya's quest talk, by progress.
async fn halleluya_talk(ctx: &mut ScriptCtx, who: Who) -> ScriptResult {
    let started = acc(ctx, Neko_05::AkanekoQuestStarted)?;
    let done = acc(ctx, Neko_05::AkanekoQuestDone)?;
    if started && chr(ctx, Neko_05::GaveRomToHarleleri)? && !chr(ctx, Neko_05::FlyingGardenDone)? {
        ctx.say_npc(HALLELUYA, 131, COME_TOGETHER)?;
        return go_garden(ctx, who == Who::Rita).await;
    }
    if started
        && chr(ctx, Neko_05::EnteredLightTower)?
        && !chr(ctx, Neko_05::GaveRomToHarleleri)?
        && ctx.count_item(ROM)? >= 1
    {
        give_rom(ctx, who)?;
        return go_garden(ctx, who == Who::Rita).await;
    }
    if started
        && chr(ctx, Neko_05::WentToHarleleriFlyingGarden)?
        && !chr(ctx, Neko_05::SearchMarshaTrail)?
    {
        ctx.say_npc(
            HALLELUYA,
            131,
            "Ahh! It's 'guest'!!$R;$RThank you so much last time♪$R;",
        )?;
        return cat_spirit_speaks(ctx).await;
    }
    if started
        && chr(ctx, Neko_05::GotScrapPaper)?
        && !chr(ctx, Neko_05::WentToHarleleriFlyingGarden)?
    {
        return back_from_aclonia(ctx).await;
    }
    if !done && chr(ctx, Neko_05::StartedTalking)? && !chr(ctx, Neko_05::StartedGuidance)? {
        ctx.say_npc(HALLELUYA, 131, ASK_CRAFTSMEN)?;
        return guide(ctx).await;
    }
    let (level, fame) = ctx.pc_mut(|pc| (pc.level(), pc.fame()))?;
    if level > 29 && fame > 19 && !done && !chr(ctx, Neko_05::StartedTalking)? {
        ctx.say_npc(HALLELUYA, 131, "Also......$R;$RThe canopy section of the press machine seems to have problems$R;$PBecause it can't withstand high pressure,$Rthe support belt of the rotation shaft gets damaged quickly$R;$RWhat should I do? Mother?$R;")?;
        ctx.say_npc(RITA, 131, "Halleluya! Listen$R;$RThis mother is a master marionette maker,$Rnot an airship garden technician!$R;")?;
        if ctx
            .select("What's wrong?", "", &["Talk", "Give up"])
            .await?
            == 1
        {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_05::StartedTalking, true))?;
            ctx.say_npc(RITA, 131, "I'm sorry... my explanation is a bit late!$R;$RThis child is the stone statue 'Halleluya'.$RHe always dreams that as a marionette stone statue,$Rone day he could become an airship garden craftsman$R;$PThis child decided to use his own hands$Rto build an airship garden engine...$R;$RTonka here is filled with repaired exploration engines,$Rbut he's still this stubborn$R;")?;
            ctx.say_npc(HALLELUYA, 131, "I told you!$RI want to use my own airship garden engine$Rto soar through the sky and look down upon the earth!!$R;$P......?$R;$RIs this person mother's friend?$R;")?;
            ctx.say_npc(RITA, 131, "No! It's a guest who came to find mother$R;$RMother is currently working for the guest,$Rdon't be naughty!$R;")?;
            ctx.say_npc(HALLELUYA, 131, "Then...$RI'd like to ask this 'guest' something♪$R;$RWhen the piston shaft of the external engine is excessively worn...$R;")?;
            ctx.say_npc(RITA, 131, "Halleluya! Enough!$RYou can't ask the guest these things! It will bother them$R;$RFor information about airship gardens,$Ryou should ask airship garden... craftsmen!$R;$PI'm sorry$R;$R...This child doesn't mean it,$Rhe just loves airship gardens too much, so...$R;")?;
            ctx.say_npc(
                HALLELUYA,
                131,
                "Then could 'guest'...$Rtake me to airship garden craftsmen?$R;",
            )?;
            ctx.say_npc(RITA, 131, "Halleluya! Enough!$R;$RHow could the guest agree to such an unreasonable request!$R;")?;
            guide(ctx).await?;
        }
        return Ok(());
    }
    // Rita's step needs the guidance already given; Halleluya's needs it not given yet
    let guided = chr(ctx, Neko_05::StartedGuidance)?;
    if started && guided == (who == Who::Rita) && !chr(ctx, Neko_05::WentToHarleleriFlyingGarden)? {
        ctx.say_npc(HALLELUYA, 111, "......$R;")?;
        ctx.say_npc(0, 131, "No response...$R;$RAsleep...?$R;")?;
        ctx.say_npc_t(
            0,
            111,
            "That's my mask$R;$RI'm in the 'guest's' pocket now$RCome on in and play with me♪$R;",
            "Halleluya in the Luggage",
        )?;
        ctx.say_npc(RITA, 131, "Really! Don't startle me!$R;")?;
        return guide(ctx).await;
    }
    ctx.say_npc(
        HALLELUYA,
        131,
        "Mother! Building an airship garden is so tiring$R;",
    )
}

/// Asks to guide Halleluya to the craftsmen; on yes Halleluya turns into an item the PC carries.
async fn guide(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx
        .select("Will you guide Halleluya?", "", &["Guide him", "Decline"])
        .await?
        != 1
    {
        return Ok(());
    }
    // security: Halleluya is handed over once per character; a second open menu gives nothing
    if chr(ctx, Neko_05::StartedGuidance)? {
        return Ok(());
    }
    ctx.say_npc(RITA, 131, "Oh dear... really?$R;$RFor information about airship gardens...$Rit's better to ask craftsmen at the$Rairship garden factory in northwestern Tonka$R;$PPlease take Halleluya to that place...$R;$RTruly thank you...$R;$PHalleluya! You should thank the guest!$R;$RDon't trouble the guest,$Rturn into an item and go together!$R;")?;
    ctx.say_npc(
        HALLELUYA,
        131,
        "Ah! Ahh!$RThank you! 'Guest'♪$R;$RThen I'll turn into an item!$R;",
    )?;
    if ctx.check_inventory(HALLELUYA_ITEM, 1)? {
        ctx.wait(1000)?;
        ctx.show_effect_on(HALLELUYA, 4131)?;
        ctx.wait(1000)?;
        ctx.play_sound(2040, false, 100, 50)?;
        // gift: the quest item, given once and guarded by StartedGuidance set right after
        ctx.give_item(HALLELUYA_ITEM, 1, 0, 0)?;
        ctx.pc_mut(|pc| {
            pc.c_mask.set_flag(Neko_05::StartedGuidance, true);
            pc.a_mask.set_flag(Neko_05::AkanekoQuestStarted, true);
        })?;
        ctx.say_npc(0, 131, "Received 'Rita's Halleluya (Active)'!$R;")?;
        return ctx.say_npc(HALLELUYA, 111, "I'm counting on you♪$R;");
    }
    ctx.say_npc(HALLELUYA, 131, "......$R;$R'Guest's' luggage is full...$R;")
}

/// Halleluya comes back from the Aclonia Continent.
async fn back_from_aclonia(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.wait(1000)?;
    ctx.show_effect_on(HALLELUYA, 4131)?;
    ctx.wait(1000)?;
    ctx.pc_mut(|pc| {
        pc.c_mask
            .set_flag(Neko_05::WentToHarleleriFlyingGarden, true)
    })?;
    ctx.say_npc(HALLELUYA, 131, "Mom! I'm back!$R;")?;
    ctx.say_npc(RITA, 131, "Oh dear!... You're back?$R;$RSo late!! I was so worried...$RYou went to the Aclonia Continent?$R;$PTruly... thank you so much...$R;")?;
    ctx.say_npc(HALLELUYA, 131, "Yes!! All thanks to 'guest'!!$R;$P'Guest' took me to the Aclonia Continent$RI can finally build a great airship garden♪$R;$RThank you! 'Guest'!$R;")?;
    cat_spirit_speaks(ctx).await
}

/// The worn Cat Spirit corrects Halleluya with the PC's name, then the invitation.
async fn cat_spirit_speaks(ctx: &mut ScriptCtx) -> ScriptResult {
    let name = ctx.pc_mut(|pc| pc.name.clone())?;
    let (msg, title) = match pet(ctx)? {
        Some(YAMABUKI) => (
            format!("Ahh! I can't take it anymore!!$R;{MASTER_NOT_GUEST}{name}!!!$R;"),
            "Cat Spirit (Yamabuki)",
        ),
        Some(MOMOKO) => (
            format!("Ahh! I can't take it anymore!!$R;{MASTER_NOT_GUEST}{name}!!!!$R;"),
            "Cat Spirit (Momoko)",
        ),
        Some(SUMIREKO) => (
            format!("Halleluya keeps getting it wrong$R;{MASTER_NOT_GUEST}{name}!$R;"),
            "Cat Spirit (Sumireko)",
        ),
        Some(AIKO) => (
            format!("Mr. Halleluya! The name is wrong!$R;{MASTER_NOT_GUEST}{name}!!$R;"),
            "Cat Spirit (Aiko)",
        ),
        Some(MIDORIKO) => (
            format!("No...! Our master's name is......$R;{name}!!!$R;"),
            "Cat Spirit (Midoriko)",
        ),
        _ => return Ok(()),
    };
    ctx.say_npc_t(0, 131, &msg, title)?;
    invitation(ctx).await
}

/// The carried Cat Spirits remember their sister Akane, then the trip to the sky garden.
async fn invitation(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_npc(HALLELUYA, 131, "The Cat Spirit talked?$R;$RAh! Right!$R'Guest'! Would you like to come see my airship garden?$R;$PI'll give you a special welcome!$RAkane is waiting for you too!$R;")?;
    let lines: [(u32, &str, &str); 12] = [
        (MOMOKO, "What? Akane??$R;", "Cat Spirit (Momoko)"),
        (
            SUMIREKO,
            "Wait a moment!!$RDid you just say 'Akane'...?$R;",
            "Cat Spirit (Sumireko)",
        ),
        (AIKO, "Akane...?$R;", "Cat Spirit (Aiko)"),
        (MIDORIKO, "...Akane...$R;", "Cat Spirit (Midoriko)"),
        (YAMABUKI, "What...? Who??$R;", "Cat Spirit (Yamabuki)"),
        (MOMOKO, "Akane! It's Akane!$R;", "Cat Spirit (Momoko)"),
        (
            SUMIREKO,
            "Akane is in Halleluya's airship garden!$R;$RAhh! How long ago was that!!$R;",
            "Cat Spirit (Sumireko)",
        ),
        (
            YAMABUKI,
            "...? Akane? Who is she?$R;$RI don't know her......$R;",
            "Cat Spirit (Yamabuki)",
        ),
        (
            AIKO,
            "Akane......?$R;$RIs she one of our sisters?$R;",
            "Cat Spirit (Aiko)",
        ),
        (
            SUMIREKO,
            "Akane was separated from us when she was very young$RAkane doesn't remember anything$R;$RDo you remember, Momoko?$R;",
            "Cat Spirit (Sumireko)",
        ),
        (
            MOMOKO,
            "Yes! Don't you remember?$RAkane is our sister♪$R;$RShe's a quiet, fragile child who gets lonely easily$R;",
            "Cat Spirit (Momoko)",
        ),
        (
            SUMIREKO,
            "Akane... is staying alone in the airship garden?$R;$RA bit worried... maybe she's crying because of loneliness$R;",
            "Cat Spirit (Sumireko)",
        ),
    ];
    for (cat, msg, title) in lines {
        if ctx.count_item(cat)? >= 1 {
            ctx.say_npc_t(0, 131, msg, title)?;
        }
    }
    if ctx.select(GO_TITLE, "", &GO_OPTS).await? != 1 {
        return ctx.say_npc(HALLELUYA, 131, NOT_GOING);
    }
    ctx.say_npc(HALLELUYA, 131, "Come on~ let's go!$R;$RAll set?$R;")?;
    if ctx.select(GO_TITLE, "", &GO_OPTS).await? != 1 {
        return ctx.say_npc(HALLELUYA, 131, NOT_GOING);
    }
    let map = lumeris_scripts::bases::renew_instance(ctx, "Neko_05_Map_02", 50018000, TONKA_MAP, 110, 88)?;
    ctx.warp(map as u32, 7, 12)
}

/// The trip to the finished airship garden; Halleluya's own menu does not warp.
async fn go_garden(ctx: &mut ScriptCtx, warp: bool) -> ScriptResult {
    if ctx.select(GO_TITLE, "", &GO_OPTS).await? != 1 {
        return ctx.say_npc(HALLELUYA, 131, "Hmm? Then come back when you want to!$R;");
    }
    if !warp {
        return Ok(());
    }
    let map = lumeris_scripts::bases::renew_instance(ctx, "Neko_05_Map_05", 50019000, TONKA_MAP, 110, 87)?;
    ctx.warp(map as u32, 7, 12)
}

// ---- Rita's Marionette Workshop: Rita (11001234) --------------------------------------------------------------------

/// Rita (11001234), Rita's Marionette Workshop (map 50016000): after the airship garden flies, Akane joins the PC's
/// Cat Spirits and the Cat Spirit (Akane) is handed over.
pub const RITA_AKANE: EventDef = event_def(
    RITA_SKY,
    "Script.M50016000.S11001234",
    EventKind::Npc,
    rita_akane,
);

fn rita_akane(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if acc(ctx, Neko_05::AkanekoQuestStarted)?
            && chr(ctx, Neko_05::FlyingGardenDone)?
            && !chr(ctx, Neko_05::GotAkaneko)?
        {
            let order = [MOMOKO, SUMIREKO, MIDORIKO, AIKO, YAMABUKI];
            let worn = pet(ctx)?.filter(|p| order.contains(p));
            let mut cat = worn;
            if cat.is_none() {
                for c in order {
                    if ctx.count_item(c)? >= 1 {
                        cat = Some(c);
                        break;
                    }
                }
            }
            if let Some(c) = cat {
                return akane_joins(ctx, c);
            }
        }
        ctx.say_npc(
            RITA_SKY,
            131,
            "Akane... and the other Cat Spirits...$R;$RDon't blame... Halleluya too much$R;",
        )
    })
}

/// The sister `cat` comforts Akane, who agrees to come along.
fn akane_joins(ctx: &mut ScriptCtx, cat: u32) -> ScriptResult {
    let (open, comfort, reply, title) = match cat {
        MOMOKO => (
            "Akane...$R;",
            "Ah... Akane...?$R;",
            "Whoo whoo... mm... I understand!$R;$RDon't worry! Akane$R;",
            "Cat Spirit (Momoko)",
        ),
        SUMIREKO => (
            "Akane...$R;",
            "Ah... Akane...$R;",
            "Mm... I understand!$R;$RDon't worry! Akane$R;",
            "Cat Spirit (Sumireko)",
        ),
        MIDORIKO => (
            "Akane...$R;",
            "Akane...$R;",
            "Mm... I understand!$R;$RAkane...$R;",
            "Cat Spirit (Midoriko)",
        ),
        AIKO => (
            "Akane...$R;",
            "Ahh... Akane...$R;",
            "Mm... I understand!$R;$RAkane...$R;",
            "Cat Spirit (Aiko)",
        ),
        _ => (
            "Akane......$R;",
            "",
            "Mm... understood!$R;$RAkane... chin up!$R;",
            "Cat Spirit (Yamabuki)",
        ),
    };
    ctx.say_npc(RITA_SKY, 131, open)?;
    if cat == YAMABUKI {
        ctx.say_npc_t(0, 131, "Um... Akane...$R;$RChin up... I mean... I... I'll be with you$R;$POur master... I think master...$R;$RHe will surely take us to where Halleluya went$Rthe 'Tower Leading to the Sky'$R;$RMaybe it could even become a business venture...$R;", title)?;
    } else {
        ctx.say_npc_t(0, 131, &format!("{comfort}{TOWER_PROMISE}"), title)?;
    }
    ctx.say_npc_t(0, 131, AKANE_CRY, "Cat Spirit (Akane)")?;
    ctx.say_npc_t(0, 131, reply, title)?;
    if ctx.check_inventory(AKANE, 1)? {
        // gift: the quest reward, guarded by GotAkaneko checked on entry and set right after
        ctx.give_item(AKANE, 1, 0, 0)?;
        ctx.pc_mut(|pc| {
            pc.c_mask.set_flag(Neko_05::GotAkaneko, true);
            pc.a_mask.set_flag(Neko_05::AkanekoQuestDone, true);
            pc.a_mask.set_flag(Neko_05::AkanekoQuestStarted, true);
        })?;
        ctx.wait(1000)?;
        ctx.play_sound(4012, false, 100, 50)?;
        ctx.show_effect(4131)?;
        ctx.wait(6000)?;
        ctx.say_npc(0, 131, "Obtained$R'Cat Spirit (Akane)'$R;")?;
        return ctx.say_npc(RITA_SKY, 131, "Guest!$R;Halleluya... that child's persistence$Rmade all our wishes come true. Truly thank you!$R;$RNow... please take care of Akane!$R;");
    }
    ctx.say_npc_t(0, 131, "Meow, meow, meow...$R;", "Cat Spirit")?;
    ctx.say_npc(0, 131, "The Cat Spirits are so noisy... will 'Akane' come along?$R;$RWow! Your luggage is so full...$R;")
}

// ---- Hallelujah's Sky Garden: Rita's Halleluya (11001220) -----------------------------------------------------------

/// Rita's Halleluya (11001220), Hallelujah's Sky Garden (map 50018000): meeting Akane, the failed turbo engine test,
/// and the hint to look for Martha.
pub const HALLELUYA_GARDEN: EventDef = event_def(
    HALLELUYA_SKY,
    "Script.M50018000.S11001220",
    EventKind::Npc,
    halleluya_garden,
);

fn halleluya_garden(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !(acc(ctx, Neko_05::AkanekoQuestStarted)?
            && chr(ctx, Neko_05::WentToHarleleriFlyingGarden)?
            && !chr(ctx, Neko_05::SearchMarshaTrail)?)
        {
            return ctx.say_npc(HALLELUYA_SKY, 131, "Welcome to my airship garden!$R;");
        }
        ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_05::SearchMarshaTrail, true))?;
        ctx.say_npc(HALLELUYA_SKY, 131, "Welcome to my airship garden!$R;")?;
        let momoko = ctx.count_item(MOMOKO)? >= 1;
        let sumireko = ctx.count_item(SUMIREKO)? >= 1;
        if momoko {
            ctx.say_npc_t(
                0,
                131,
                "Wahhh!$R;$RI missed you so much! Akane♪$R;",
                "Cat Spirit (Momoko)",
            )?;
        }
        if sumireko {
            ctx.say_npc_t(
                0,
                131,
                "Akane...? Akane!?$R;$RYou're doing well......$R;",
                "Cat Spirit (Sumireko)",
            )?;
        }
        ctx.say_npc_t(0, 131, "What were you doing!! Why so late!!$R;$RWhy so slow and sluggish!$R;$PMaking such a cute girl wait!!$RThat's rude behavior!$R;", "Cat Spirit (Akane)")?;
        ctx.say_npc_t(0, 131, "!!!!!!!$R;", "Cat Spirits (everyone except Akane)")?;
        ctx.say_npc(
            HALLELUYA_SKY,
            131,
            "Ahh!! I'm so sorry!$R;$RBecause the airship garden engine was a bit slow...$R;",
        )?;
        ctx.say_npc_t(0, 131, "No need to make excuses!$R;$RAlways leaving me to be alone...$RA guest came...??$R;$RYou! Even when this happened, you came in......$R;", "Cat Spirit (Akane)")?;
        if momoko {
            ctx.say_npc_t(
                0,
                131,
                "Eh! No! That! I mean...$RAkane......?$R;$RWhat!!? Why has she changed...?$R;",
                "Cat Spirit (Momoko)",
            )?;
        }
        if sumireko {
            ctx.say_npc_t(0, 131, "Akane... is that really Akane......?$R;$RHer personality is completely... different!!$R;", "Kaiti (Sumireko)")?;
        }
        if ctx.count_item(YAMABUKI)? >= 1 {
            ctx.say_npc_t(
                0,
                131,
                "...This child is Akane...?$R;",
                "Cat Spirit (Yamabuki)",
            )?;
        }
        ctx.say_npc_t(
            0,
            131,
            "Oh my...... it's my sisters!!?$R;$RIt's been so long!$R;",
            "Kaiti (Akane)",
        )?;
        const PANIC: &str =
            "Ah! Ahhhh! Sister... what do we do!!?$RAkane! She seems to have turned bad!!!!!!$R;";
        if momoko && sumireko {
            ctx.say_npc_t(0, 131, PANIC, "Panicked Cat Spirit (Momoko)")?;
            ctx.say_npc_t(0, 131, "Ahh! No matter what! Calm down first... Momoko!!$R;$RAkane has become like this...$RWe can only revive Akane through sisterly love......$R;", "Panicked Cat Spirit (Sumireko)")?;
        } else if momoko {
            ctx.say_npc_t(0, 131, PANIC, "Panicked Cat Spirit (Momoko)")?;
        } else if sumireko {
            ctx.say_npc_t(
                0,
                131,
                "Calm down first!!$RWe can only revive Akane through sisterly love......$R;",
                "Panicked Cat Spirit (Sumireko)",
            )?;
        } else {
            ctx.say_npc_t(0, 131, "$RHey! Halleluya!!$R;$RWhat exactly are you trying to do leaving my sister over there?$R;", "Cat Spirit (Akane)")?;
        }
        ctx.say_npc_t(0, 131, "What? What do you mean?$R;$RHey! Halleluya!!$R;$RWhat exactly are you trying to do leaving my sister over there?$R;", "Panicked Cat Spirit (Akane)")?;
        ctx.say_npc(HALLELUYA_SKY, 131, "Ahh! I'm adjusting the engine according to what I learned!$R;$RIf this works...$Rmy airship garden will smoothly soar through the sky$R;$RAlright!!! I finally succeeded!!!!$R;$RHehe! I gathered the courage to install the flight turbo engine♪$R;")?;
        ctx.play_sound(2438, false, 100, 50)?;
        ctx.wait(1333)?;
        ctx.play_sound(2123, false, 100, 50)?;
        ctx.wait(2000)?;
        ctx.say_npc(HALLELUYA_SKY, 131, "Oh dear...?$R;")?;
        ctx.play_sound(2122, false, 100, 50)?;
        ctx.show_effect_on(7, 5612)?;
        ctx.wait(1000)?;
        ctx.fade(1, 0)?;
        ctx.wait(4000)?;
        ctx.fade(0, 0)?;
        ctx.say_npc(HALLELUYA_SKY, 131, "......$R;$PSeems it failed......$R;")?;
        ctx.say_npc_t(0, 131, "Are you okay...!? Not hurt are you...?$R;$RAny discomfort? Didn't hit your head, did you?$R;$RShould I tell Rita?$R;", "Cat Spirit (Akane)")?;
        ctx.say_npc(
            HALLELUYA_SKY,
            131,
            "No! I just got startled!$R;$RAkane! No need to worry so much!$R;",
        )?;
        ctx.say_npc_t(0, 131, "Thank goodness...$R;$POh dear......!$R;$RI was asking... my sisters!$RNot Halleluya!$R;", "Cat Spirit (Akane)")?;
        ctx.say_npc(HALLELUYA_SKY, 131, "I'm fine.$RAre you okay, 'guest'?$R;$RHmm... the turbo engine settings are difficult$R;$PMaybe I tightened the engine too much......$R;$RI just wanted to make the fastest$Rairship garden in Aclonia!!$R;$PYes!$R;$RPerhaps reading the records written by airship garden craftsmen$Rmight reveal something new!$R;$ROr something important might be written there!!$R;$PAclonia's fastest airship garden...$Ris owned by the granddaughter of the Guild Council Chairman...$R;$RYes! That's it!$R;")?;
        ctx.say_npc(0, 131, "Ahhh!!$R;")?;
        ctx.say_npc(HALLELUYA_SKY, 131, "What's wrong?$R;$RDon't tell me... you know that person?$R;$RIn that case, take me to find them!$R;")?;
        ctx.say_npc_t(0, 131, "Wait a moment!$RI'm coming along this time too!!$R;$RHalleluya is always making mistakes,$RI can't trust him at all!$R;", "Cat Spirit (Akane)")?;
        ctx.say_npc(0, 131, "Ahh... really! I can see...$R;$RAcropolis... is too... far... isn't it?$R;$RGo to the lower city and ask Lulan, she might know where Martha is...$R;")?;
        ctx.warp(TONKA_MAP, 110, 88)
    })
}

// ---- Hallelujah's Sky Garden: Helm (11001235) -----------------------------------------------------------------------

/// Helm (11001235), Hallelujah's Sky Garden (map 50019000): no dialog; the click only ends the event.
pub const HELM: EventDef = event_def(11001235, "Script.M50019000.S11001235", EventKind::Npc, helm);

fn helm(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

pub static EVENTS: &[EventDef] = &[
    RITA_WORKSHOP,
    RITAS_HALLELUYA,
    RITA_AKANE,
    HALLELUYA_GARDEN,
    HELM,
];
