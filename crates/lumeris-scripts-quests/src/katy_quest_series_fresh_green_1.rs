//! Katy series, Fresh Green chapter: the grave on Gunkan Island and the cardboard box on the Island of the Tower
//! Reaching the Heavens.

use futures::future::BoxFuture;
use lumeris_db::item::EquipSlot;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::Neko_09;

const RYOKU: &str = "Cat Spirit (Ryoku)";
/// Carried Spirit - Cat Spirit (Shinryoku).
const SHINRYOKU: u32 = 10017918;

// ---- Gunkan Island: Grave (12002103) -------------------------------------------------------------------------

/// Grave (12002103), Gunkan Island (map 12035000): with the Gunkan Island step done and a Katy spirit worn as pet,
/// Ryoku mourns her old master and attaches herself, giving Cat Spirit (Shinryoku) once.
pub const GRAVE: EventDef = event_def(
    12002103,
    "Script.M50063000.S12002103",
    EventKind::Npc,
    grave,
);

fn grave(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (done, sent, pet) = ctx.pc_mut(|pc| {
            (
                pc.c_mask.test_flag(Neko_09::Completed),
                pc.c_mask.test_flag(Neko_09::GoToBattleshipIsland),
                pc.inventory.equipment(EquipSlot::Pet).map(|i| i.id),
            )
        })?;
        if done || !sent {
            return Ok(());
        }
        let Some(&(_, talk)) = GRAVE_TALKS.iter().find(|(id, _)| Some(*id) == pet) else {
            return Ok(());
        };
        grave_talk(ctx, talk)?;
        ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_09::Completed, true))?;
        Ok(())
    })
}

/// Shared grave scene: the spirit-specific `talk` sits between the arrival and Ryoku attaching herself.
fn grave_talk(ctx: &mut ScriptCtx, talk: &[(&str, &str)]) -> ScriptResult {
    ctx.say_npc_t(0, 0, "There's a grave.$R;Here... is it?$R;", "")?;
    ctx.show_effect_at(205, 69, 5057)?;
    ctx.wait(990)?;
    ctx.show_effect_at(205, 69, 5057)?;
    ctx.wait(1980)?;
    ctx.show_effect(5013)?;
    ctx.wait(3960)?;
    ctx.say_npc_t(
        0,
        0,
        "Here......$R;Thank you for bringing me here......$R;$P......$R;",
        RYOKU,
    )?;
    ctx.say_npc_t(
        0,
        0,
        "The Cat Spirit's shoulders are trembling.$R;...She seems to be crying.$R;",
        "",
    )?;
    ctx.wait(1980)?;
    for (msg, title) in talk {
        ctx.say_npc_t(0, 0, msg, title)?;
    }
    ctx.say_npc_t(
        0,
        0,
        "......$R;$PFine. I'll just attach myself anyway.$R;",
        RYOKU,
    )?;
    ctx.wait(990)?;
    ctx.play_sound(4012, false, 100, 50)?;
    ctx.show_effect(4131)?;
    ctx.wait(5940)?;
    // gift: once, Completed is set right after this in the same segment
    ctx.give_item(SHINRYOKU, 1, 0, 0)?;
    ctx.say_npc_t(
        0,
        0,
        "Got 'Carried Spirit - Cat Spirit (Shinryoku)'!$R;$P......$R;$PThe priest of the Black Cathedral said$R;there is a high possibility that$R;she has lost something......$R;",
        "",
    )
}

/// Talk at the grave while Cat Spirit Momoko is the worn pet.
const MOMOKO_TALK: &[(&str, &str)] = &[
    ("Ryoku, are you okay now?$R;", "Cat Spirit (Momoko)"),
    (
        "...Yeah, thank you.$R;This is the grave of the person I was attached to before.$R;$PHe was a kind, gentle man......$R;$RHe was a Resistance fighter$R;but he was bright, fun$R;and always laughed heartily......$R;",
        "Cat Spirit (Ryoku)",
    ),
    ("Ryoku......$R;", "Cat Spirit (Momoko)"),
    (
        "Together with Sister Kuro$R;we made the grave here......$R;",
        "Cat Spirit (Ryoku)",
    ),
    (
        "!?$R;$PWait a moment, Ryoku!$R;Just now, Sister Kuro......!?$R;",
        "Cat Spirit (Momoko)",
    ),
    (
        "...I said it.$R;$PSister Kuro and I, the two of us$R;were attached to this person......$R;",
        "Cat Spirit (Ryoku)",
    ),
    ("Eh, ehhh!?$R;Sister Kuro too!?$R;", "Cat Spirit (Momoko)"),
    ("Yes.$R;", "Cat Spirit (Ryoku)"),
    (
        "Th-then!$R;Where is Sister Kuro now!?$R;",
        "Cat Spirit (Momoko)",
    ),
    ("...She's not here now.$R;", "Cat Spirit (Ryoku)"),
    ("Did she... disappear?$R;", "Cat Spirit (Momoko)"),
    ("...No.$R;", "Cat Spirit (Ryoku)"),
    ("Th-then!?$R;", "Cat Spirit (Momoko)"),
    (
        "She went away with the DEM$R;that killed our master.$R;",
        "Cat Spirit (Ryoku)",
    ),
    ("Ehhhhh!?$R;Why, why, why?$R;", "Cat Spirit (Momoko)"),
    (
        "I don't know.$R;$RBut since it's Sister Kuro$R;she must have some reason.$R;",
        "Cat Spirit (Ryoku)",
    ),
    ("...Mn, but!$R;", "Cat Spirit (Momoko)"),
    (
        "...Yeah.$R;I can't accept it either.$R;$RSo, I'm going to ask her again.$R;I'll meet Sister Kuro$R;and ask her the reason.$R;$P...I don't want to say goodbye$R;to Sister Kuro like this......$R;",
        "Cat Spirit (Ryoku)",
    ),
    ("Ryoku......$R;", "Cat Spirit (Momoko)"),
    (
        "This person, ...I'll borrow him.$R;$RTogether with him$R;I'll go meet Sister Kuro......$R;",
        "Cat Spirit (Ryoku)",
    ),
    (
        "Wa-wait a moment!$R;By 'this person', do you mean my master!?$R;$PNo way!$RMaster is mine!$R;",
        "Cat Spirit (Momoko)",
    ),
    ("Let me have him.$R;", "Cat Spirit (Ryoku)"),
    ("No way!$R;Master is mine!$R;", "Cat Spirit (Momoko)"),
];

/// Talk at the grave while Cat Spirit Aiko is the worn pet.
const AIKO_TALK: &[(&str, &str)] = &[
    ("Ryoku, are you okay now?$R;", "Cat Spirit (Aiko)"),
    (
        "...Yeah, thank you.$R;This is the grave of the person I was attached to before.$R;$PHe was a kind, gentle man......$R;$RHe was a Resistance fighter$R;but he was bright, fun$R;and always laughed heartily......$R;",
        "Cat Spirit (Ryoku)",
    ),
    ("Sister Ryoku......$R;", "Cat Spirit (Aiko)"),
    (
        "Together with Sister Kuro$R;we made the grave here......$R;",
        "Cat Spirit (Ryoku)",
    ),
    (
        "!?$R;$PPlease wait a moment, Sister Ryoku!$R;Just now, Sister Kuro......!?$R;",
        "Cat Spirit (Aiko)",
    ),
    (
        "...I said it.$R;$PSister Kuro and I, the two of us$R;were attached to this person......$R;",
        "Cat Spirit (Ryoku)",
    ),
    ("Eh, ehhh!?$R;Sister Kuro too!?$R;", "Cat Spirit (Aiko)"),
    ("Yes.$R;", "Cat Spirit (Ryoku)"),
    (
        "Th-then where is Sister Kuro$R;now!?$R;",
        "Cat Spirit (Aiko)",
    ),
    ("...She's not here now.$R;", "Cat Spirit (Ryoku)"),
    ("Did she... disappear?$R;", "Cat Spirit (Aiko)"),
    ("...No.$R;", "Cat Spirit (Ryoku)"),
    ("Th-then!?$R;", "Cat Spirit (Aiko)"),
    (
        "She went away with the DEM$R;that killed our master.$R;",
        "Cat Spirit (Ryoku)",
    ),
    ("Ehhhhh!?$R;Wh-what does this mean?$R;", "Cat Spirit (Aiko)"),
    (
        "I don't know.$R;$RBut since it's Sister Kuro$R;she must have some reason.$R;",
        "Cat Spirit (Ryoku)",
    ),
    ("...But, sister!$R;", "Cat Spirit (Aiko)"),
    (
        "...Yeah.$R;I can't accept it either.$R;$RSo, I'm going to ask her again.$R;I'll meet Sister Kuro$R;and ask her the reason.$R;$P...I don't want to say goodbye$R;to Sister Kuro like this......$R;",
        "Cat Spirit (Ryoku)",
    ),
    ("Sister Ryoku......$R;", "Cat Spirit (Aiko)"),
    (
        "This person, ...I'll borrow him.$R;$RTogether with him$R;I'll go meet Sister Kuro......$R;",
        "Cat Spirit (Ryoku)",
    ),
    (
        "...Please wait a moment.$R;By 'this person', do you mean my lord?$R;$PI'm truly sorry but$R;this one thing, even for Sister Ryoku$R;I cannot give up......!$R;",
        "Cat Spirit (Aiko)",
    ),
    ("Let me have him.$R;", "Cat Spirit (Ryoku)"),
    (
        "I cannot!$R;My lord is, after all, mine......$R;",
        "Cat Spirit (Aiko)",
    ),
];

/// Talk at the grave while Cat Spirit Yamabuki is the worn pet.
const YAMABUKI_TALK: &[(&str, &str)] = &[
    ("Sis Ryoku, are ya okay now?$R;", "Cat Spirit (Yamabuki)"),
    (
        "...Yeah, thank you.$R;This is the grave of the person I was attached to before.$R;$PHe was a kind, gentle man......$R;$RHe was a Resistance fighter$R;but he was bright, fun$R;and always laughed heartily......$R;",
        "Cat Spirit (Ryoku)",
    ),
    ("Sis Ryoku......$R;", "Cat Spirit (Yamabuki)"),
    (
        "Together with Sister Kuro$R;we made the grave here......$R;",
        "Cat Spirit (Ryoku)",
    ),
    (
        "!?$R;$PHold on a sec, Sis Ryoku!$R;Just now, Sister Kuro......!?$R;",
        "Cat Spirit (Yamabuki)",
    ),
    (
        "...I said it.$R;$PSister Kuro and I, the two of us$R;were attached to this person......$R;",
        "Cat Spirit (Ryoku)",
    ),
    (
        "Eh, ehhh!?$R;That Sis Kuro too!?$R;",
        "Cat Spirit (Yamabuki)",
    ),
    ("Yes.$R;", "Cat Spirit (Ryoku)"),
    (
        "S-so where did Sis Kuro$R;go now??$R;",
        "Cat Spirit (Yamabuki)",
    ),
    ("...She's not here now.$R;", "Cat Spirit (Ryoku)"),
    ("Did she... disappear?$R;", "Cat Spirit (Yamabuki)"),
    ("...No.$R;", "Cat Spirit (Ryoku)"),
    ("Th-then!?$R;", "Cat Spirit (Yamabuki)"),
    (
        "She went away with the DEM$R;that killed our master.$R;",
        "Cat Spirit (Ryoku)",
    ),
    (
        "Ehhhhh!?$R;Wh-what's that supposed to mean?$R;",
        "Cat Spirit (Yamabuki)",
    ),
    (
        "I don't know.$R;$RBut since it's Sister Kuro$R;she must have some reason.$R;",
        "Cat Spirit (Ryoku)",
    ),
    ("...But, Sis Ryoku!$R;", "Cat Spirit (Yamabuki)"),
    (
        "...Yeah.$R;I can't accept it either.$R;$RSo, I'm going to ask her again.$R;I'll meet Sister Kuro$R;and ask her the reason.$R;$P...I don't want to say goodbye$R;to Sister Kuro like this......$R;",
        "Cat Spirit (Ryoku)",
    ),
    ("Sis Ryoku......$R;", "Cat Spirit (Yamabuki)"),
    (
        "This person, ...I'll borrow him.$R;$RTogether with him$R;I'll go meet Sister Kuro......$R;",
        "Cat Spirit (Ryoku)",
    ),
    (
        "Wa-wait a moment!$R;What about me?$R;",
        "Cat Spirit (Yamabuki)",
    ),
    ("Sorry.$R;", "Cat Spirit (Ryoku)"),
    ("No way!$R;Master is mine!$R;", "Cat Spirit (Yamabuki)"),
];

/// Talk at the grave while Cat Spirit Sumiko is the worn pet.
const SUMIKO_TALK: &[(&str, &str)] = &[
    ("Ryoku, are you okay now?$R;", "Cat Spirit (Sumiko)"),
    (
        "...Yeah, thank you.$R;This is the grave of the person I was attached to before.$R;$PHe was a kind, gentle man......$R;$RHe was a Resistance fighter$R;but he was bright, fun$R;and always laughed heartily......$R;",
        "Cat Spirit (Ryoku)",
    ),
    ("Ryoku......$R;", "Cat Spirit (Sumiko)"),
    (
        "Together with Sister Kuro$R;we made the grave here......$R;",
        "Cat Spirit (Ryoku)",
    ),
    (
        "!?$R;$PWait a moment, Ryoku!$R;Just now, Sister Kuro......!?$R;",
        "Cat Spirit (Sumiko)",
    ),
    (
        "...I said it.$R;$PSister Kuro and I, the two of us$R;were attached to this person......$R;",
        "Cat Spirit (Ryoku)",
    ),
    ("Eh, ehhh!?$R;Sister Kuro too!?$R;", "Cat Spirit (Sumiko)"),
    ("Yes.$R;", "Cat Spirit (Ryoku)"),
    (
        "Th-then where is Sister Kuro$R;now!?!?$R;",
        "Cat Spirit (Sumiko)",
    ),
    ("...She's not here now.$R;", "Cat Spirit (Ryoku)"),
    ("Did she... disappear?$R;", "Cat Spirit (Sumiko)"),
    ("...No.$R;", "Cat Spirit (Ryoku)"),
    ("Th-then!?$R;", "Cat Spirit (Sumiko)"),
    (
        "She went away with the DEM$R;that killed our master.$R;",
        "Cat Spirit (Ryoku)",
    ),
    (
        "Ehhhhh!?$R;Wh-what does this mean?$R;",
        "Cat Spirit (Sumiko)",
    ),
    (
        "I don't know.$R;$RBut since it's Sister Kuro$R;she must have some reason.$R;",
        "Cat Spirit (Ryoku)",
    ),
    ("...But, Ryoku!!$R;", "Cat Spirit (Sumiko)"),
    (
        "...Yeah.$R;I can't accept it either.$R;$RSo, I'm going to ask her again.$R;I'll meet Sister Kuro$R;and ask her the reason.$R;$P...I don't want to say goodbye$R;to Sister Kuro like this......$R;",
        "Cat Spirit (Ryoku)",
    ),
    ("Ryoku......$R;", "Cat Spirit (Sumiko)"),
    (
        "This person, ...I'll borrow him.$R;$RTogether with him$R;I'll go meet Sister Kuro......$R;",
        "Cat Spirit (Ryoku)",
    ),
    (
        "Wa-wait a moment!$R;By 'this person', my person is off-limits!$R;",
        "Cat Spirit (Sumiko)",
    ),
    ("Let me have him.$R;", "Cat Spirit (Ryoku)"),
    (
        "Even for you, Ryoku, this is the one thing!$R;Even for you, Ryoku, this is the one thing!$R;",
        "Cat Spirit (Sumiko)",
    ),
];

/// Talk at the grave while Cat Spirit Akane is the worn pet.
const AKANE_TALK: &[(&str, &str)] = &[
    ("Sister Ryoku, are you okay now?$R;", "Cat Spirit (Akane)"),
    (
        "...Yeah, thank you.$R;This is the grave of the person I was attached to before.$R;$PHe was a kind, gentle man......$R;$RHe was a Resistance fighter$R;but he was bright, fun$R;and always laughed heartily......$R;",
        "Cat Spirit (Ryoku)",
    ),
    ("Sister Ryoku......$R;", "Cat Spirit (Akane)"),
    (
        "Together with Sister Kuro$R;we made the grave here......$R;",
        "Cat Spirit (Ryoku)",
    ),
    (
        "!?$R;$PWait a moment, Sister Ryoku!$R;Just now, Sister Kuro......!?$R;",
        "Cat Spirit (Akane)",
    ),
    (
        "...I said it.$R;$PSister Kuro and I, the two of us$R;were attached to this person......$R;",
        "Cat Spirit (Ryoku)",
    ),
    ("Eh, ehhh!?$R;Sister Kuro too!?$R;", "Cat Spirit (Akane)"),
    ("Yes.$R;", "Cat Spirit (Ryoku)"),
    (
        "Th-then Sister Kuro!$R;Where is she now??$R;",
        "Cat Spirit (Akane)",
    ),
    ("...She's not here now.$R;", "Cat Spirit (Ryoku)"),
    ("Did she... disappear?$R;", "Cat Spirit (Akane)"),
    ("...No.$R;", "Cat Spirit (Ryoku)"),
    ("Th-then!?$R;", "Cat Spirit (Akane)"),
    (
        "She went away with the DEM$R;that killed our master.$R;",
        "Cat Spirit (Ryoku)",
    ),
    ("Ehhhhh!?$R;Wh-what's that?$R;", "Cat Spirit (Akane)"),
    (
        "I don't know.$R;$RBut since it's Sister Kuro$R;she must have some reason.$R;",
        "Cat Spirit (Ryoku)",
    ),
    ("...But, Sister Ryoku!$R;", "Cat Spirit (Akane)"),
    (
        "...Yeah.$R;I can't accept it either.$R;$RSo, I'm going to ask her again.$R;I'll meet Sister Kuro$R;and ask her the reason.$R;$P...I don't want to say goodbye$R;to Sister Kuro like this......$R;",
        "Cat Spirit (Ryoku)",
    ),
    ("Sister Ryoku......$R;", "Cat Spirit (Akane)"),
    (
        "This person, ...I'll borrow him.$R;$RTogether with him$R;I'll go meet Sister Kuro......$R;",
        "Cat Spirit (Ryoku)",
    ),
    (
        "Wa-wait a moment!$R;What are you suddenly saying!$R;",
        "Cat Spirit (Akane)",
    ),
    ("Let me have him.$R;", "Cat Spirit (Ryoku)"),
    (
        "Listen, this guy is mine!$R;He's been with me alllll along!$R;Lending or borrowing, no way!!!$R;",
        "Cat Spirit (Akane)",
    ),
];

/// Talk at the grave while Cat Spirit Kyouko is the worn pet.
const KYOUKO_TALK: &[(&str, &str)] = &[
    ("Big Sis Ryoku, are you okay now?$R;", "Cat Spirit (Kyouko)"),
    (
        "...Yeah, thank you.$R;This is the grave of the person I was attached to before.$R;$PHe was a kind, gentle man......$R;$RHe was a Resistance fighter$R;but he was bright, fun$R;and always laughed heartily......$R;",
        "Cat Spirit (Ryoku)",
    ),
    ("Big Sis Ryoku......$R;", "Cat Spirit (Kyouko)"),
    (
        "Together with Sister Kuro$R;we made the grave here......$R;",
        "Cat Spirit (Ryoku)",
    ),
    ("!?$R;Just now, Big Sis Kuro?$R;", "Cat Spirit (Kyouko)"),
    (
        "...I said it.$R;$PSister Kuro and I, the two of us$R;were attached to this person......$R;",
        "Cat Spirit (Ryoku)",
    ),
    (
        "Eh, ehhh!?$R;Big Sis Kuro was there too?$R;",
        "Cat Spirit (Kyouko)",
    ),
    ("Yes.$R;", "Cat Spirit (Ryoku)"),
    (
        "Th-then Big Sis Kuro$R;is where now??$R;",
        "Cat Spirit (Kyouko)",
    ),
    ("...She's not here now.$R;", "Cat Spirit (Ryoku)"),
    ("Did she... disappear?$R;", "Cat Spirit (Kyouko)"),
    ("...No.$R;", "Cat Spirit (Ryoku)"),
    ("Th-then!?$R;", "Cat Spirit (Kyouko)"),
    (
        "She went away with the DEM$R;that killed our master.$R;",
        "Cat Spirit (Ryoku)",
    ),
    (
        "Ehhhhh!?$R;Wh-what does this mean?$R;",
        "Cat Spirit (Kyouko)",
    ),
    (
        "I don't know.$R;$RBut since it's Sister Kuro$R;she must have some reason.$R;",
        "Cat Spirit (Ryoku)",
    ),
    ("...But, Big Sis Ryoku!$R;", "Cat Spirit (Kyouko)"),
    (
        "...Yeah.$R;I can't accept it either.$R;$RSo, I'm going to ask her again.$R;I'll meet Sister Kuro$R;and ask her the reason.$R;$P...I don't want to say goodbye$R;to Sister Kuro like this......$R;",
        "Cat Spirit (Ryoku)",
    ),
    ("Big Sis Ryoku......$R;", "Cat Spirit (Kyouko)"),
    (
        "This person, ...I'll borrow him.$R;$RTogether with him$R;I'll go meet Sister Kuro......$R;",
        "Cat Spirit (Ryoku)",
    ),
    (
        "Eh, wait a moment!$R;$PWhat about me?$R;",
        "Cat Spirit (Kyouko)",
    ),
    ("Stay home and watch the house.$R;", "Cat Spirit (Ryoku)"),
    (
        "Noooo!$R;Besides, he's MY master$R;so why am I the one staying home!!!$R;",
        "Cat Spirit (Kyouko)",
    ),
];

/// Talk at the grave while Cat Spirit Sora is the worn pet.
const SORA_TALK: &[(&str, &str)] = &[
    ("Ryoku, are you okay now?$R;", "Cat Spirit (Sora)"),
    (
        "...Yeah, thank you.$R;This is the grave of the person I was attached to before.$R;$PHe was a kind, gentle man......$R;$RHe was a Resistance fighter$R;but he was bright, fun$R;and always laughed heartily......$R;",
        "Cat Spirit (Ryoku)",
    ),
    ("Ryoku......$R;", "Cat Spirit (Sora)"),
    (
        "Together with Sister Kuro$R;we made the grave here......$R;",
        "Cat Spirit (Ryoku)",
    ),
    ("!?$R;Just now, Sis Kuro?$R;", "Cat Spirit (Sora)"),
    (
        "...I said it.$R;$PSister Kuro and I, the two of us$R;were attached to this person......$R;",
        "Cat Spirit (Ryoku)",
    ),
    (
        "Eh, ehhh!?$R;Sis Kuro was there too???$R;",
        "Cat Spirit (Sora)",
    ),
    ("Yes.$R;", "Cat Spirit (Ryoku)"),
    ("Th-then where is sis$R;now??$R;", "Cat Spirit (Sora)"),
    ("...She's not here now.$R;", "Cat Spirit (Ryoku)"),
    ("Th-then!?$R;", "Cat Spirit (Sora)"),
    ("...No.$R;", "Cat Spirit (Ryoku)"),
    ("Th-then!?$R;", "Cat Spirit (Sora)"),
    (
        "She went away with the DEM$R;that killed our master.$R;",
        "Cat Spirit (Ryoku)",
    ),
    ("Ehhhhh!?$R;Wh-what does that mean?$R;", "Cat Spirit (Sora)"),
    (
        "I don't know.$R;$RBut since it's Sister Kuro$R;she must have some reason.$R;",
        "Cat Spirit (Ryoku)",
    ),
    ("...Hey, Ryoku!$R;", "Cat Spirit (Sora)"),
    (
        "...Yeah.$R;I can't accept it either.$R;$RSo, I'm going to ask her again.$R;I'll meet Sister Kuro$R;and ask her the reason.$R;$P...I don't want to say goodbye$R;to Sister Kuro like this......$R;",
        "Cat Spirit (Ryoku)",
    ),
    ("Ryoku......$R;", "Cat Spirit (Sora)"),
    (
        "This person, ...I'll borrow him.$R;$RTogether with him$R;I'll go meet Sister Kuro......$R;",
        "Cat Spirit (Ryoku)",
    ),
    (
        "Wa-wait a moment!$R;By 'this person', do you mean my master!?$R;$PNo way!$RMaster is mine!$R;",
        "Cat Spirit (Sora)",
    ),
    ("Let me have him.$R;", "Cat Spirit (Ryoku)"),
    (
        "As if I could!!$R;This I won't give up!!$R;",
        "Cat Spirit (Sora)",
    ),
];

/// Talk at the grave while Cat Spirit Kurumi and Wakana is the worn pet.
const KURUMI_WAKANA_TALK: &[(&str, &str)] = &[
    ("Sister Ryoku, are you okay now?$R;", "Cat Spirit (Kurumi)"),
    (
        "...Yeah, thank you.$R;This is the grave of the person I was attached to before.$R;$PHe was a kind, gentle man......$R;$RHe was a Resistance fighter$R;but he was bright, fun$R;and always laughed heartily......$R;",
        "Cat Spirit (Ryoku)",
    ),
    ("Mmm... big sister......$R;", "Cat Spirit (Wakana)"),
    (
        "Together with Sister Kuro$R;we made the grave here......$R;",
        "Cat Spirit (Ryoku)",
    ),
    ("!?$R;Just now, Sister Kuro?$R;", "Cat Spirit (Kurumi)"),
    (
        "...I said it.$R;$PSister Kuro and I, the two of us$R;were attached to this person......$R;",
        "Cat Spirit (Ryoku)",
    ),
    (
        "Eh, ehhh!?$R;Sister Kuro was there too?$R;",
        "Cat Spirit (Kurumi)",
    ),
    ("Yes.$R;", "Cat Spirit (Ryoku)"),
    (
        "Mm... and Big Sis Kuro?$R;Wakana wants to meet Big Sis Kuro too.$R;",
        "Cat Spirit (Wakana)",
    ),
    ("...She's not here now.$R;", "Cat Spirit (Ryoku)"),
    ("Mm... why?$R;", "Cat Spirit (Wakana)"),
    (
        "She went away with the DEM$R;that killed our master.$R;",
        "Cat Spirit (Ryoku)",
    ),
    (
        "Ehhhhh!?$R;Wh-what does this mean?$R;",
        "Cat Spirit (Kurumi)",
    ),
    (
        "I don't know.$R;$RBut since it's Sister Kuro$R;she must have some reason.$R;",
        "Cat Spirit (Ryoku)",
    ),
    ("...Big sister, but!$R;", "Cat Spirit (Wakana)"),
    (
        "...Yeah.$R;I can't accept it either.$R;$RSo, I'm going to ask her again.$R;I'll meet Sister Kuro$R;and ask her the reason.$R;$P...I don't want to say goodbye$R;to Sister Kuro like this......$R;",
        "Cat Spirit (Ryoku)",
    ),
    ("Big Sis Ryoku......$R;", "Cat Spirit (Wakana)"),
    (
        "This person, ...I'll borrow him.$R;$RTogether with him$R;I'll go meet Sister Kuro......$R;",
        "Cat Spirit (Ryoku)",
    ),
    (
        "Yes, ...wait a moment please!$R;$PWhat about us?$R;",
        "Cat Spirit (Kurumi)",
    ),
    ("Stay home and watch the house.$R;", "Cat Spirit (Ryoku)"),
    ("Mm... Wakana doesn't want that!$R;", "Cat Spirit (Wakana)"),
    ("I, Kurumi, don't want it either!$R;", "Cat Spirit (Kurumi)"),
];

/// Worn Katy spirit pet and the talk it has at the grave.
const GRAVE_TALKS: [(u32, &[(&str, &str)]); 8] = [
    (10017900, MOMOKO_TALK),
    (10017903, AIKO_TALK),
    (10017905, YAMABUKI_TALK),
    (10017906, SUMIKO_TALK),
    (10017907, AKANE_TALK),
    (10017908, KYOUKO_TALK),
    (10017910, SORA_TALK),
    (10017912, KURUMI_WAKANA_TALK),
];

// ---- Island of the Tower Reaching the Heavens: Cardboard Box (12002101) ---------------------------------------

const BOX: u32 = 12002101;
const EMPTY_BOX: &str = "An ordinary cardboard box.$R;There's nothing inside.$R;";
/// Soul water container carried for the soul shards.
const DARK_GRAIL: u32 = 10002002;
/// Katy spirit pets that can sense the hidden Cat Spirit.
const KATY_SPIRITS: [u32; 8] = [
    10017900, 10017903, 10017905, 10017906, 10017907, 10017908, 10017910, 10017912,
];

/// Cardboard Box (12002101), Island of the Tower Reaching the Heavens (map 12058000): starts the Fresh Green quest
/// when a level 30+ PC with fame 10+ wears a Katy spirit, then gives hints for the later steps.
pub const CARDBOARD_BOX: EventDef = event_def(
    BOX,
    "Script.M12002101.S12002101",
    EventKind::Npc,
    cardboard_box,
);

fn cardboard_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (m, level, fame, pet) = ctx.pc_mut(|pc| {
            (
                pc.c_mask.clone(),
                pc.level(),
                pc.fame(),
                pc.inventory.equipment(EquipSlot::Pet).map(|i| i.id),
            )
        })?;
        if m.test_flag(Neko_09::Completed) {
            return ctx.say_npc_t(0, 131, EMPTY_BOX, " ");
        }
        if ctx.count_item(DARK_GRAIL)? > 0
            && m.test_flag(Neko_09::GotSoulShard1)
            && m.test_flag(Neko_09::GotSoulShard2)
            && m.test_flag(Neko_09::GotSoulShard3)
            && m.test_flag(Neko_09::GotSoulShard4)
        {
            return ctx.say_npc_t(
                0,
                131,
                "I remembered the words of$R;the Black Cathedral priest......$R;$P(On the night when the power of darkness is strongest.$R;$R...Pour this soul water$Rinto the place where the soul shattered.)$R;$PThere's still time until sunset.$R;Is there somewhere I can rest...?$R;",
                " ",
            );
        }
        if m.test_flag(Neko_09::GotDarkGrail)
            || m.test_flag(Neko_09::GotGreenBandana)
            || m.test_flag(Neko_09::FreshGreenQuestStarted)
        {
            ctx.say_npc_t(0, 131, "There's no sign of the Cat Spirit......$R;", " ")?;
            return ctx.say_npc_t(0, 131, "Meow......$R;", "Cat Spirit");
        }
        if level >= 30 && fame >= 10 && pet.is_some_and(|p| KATY_SPIRITS.contains(&p)) {
            ctx.say_npc_t(
                0,
                131,
                "An ordinary cardboard box.$R;There's nothing inside.$R;$RHowever, I sense something......$R;",
                " ",
            )?;
            ctx.show_effect_on(BOX, 8015)?;
            ctx.npc_change_view(BOX, 11001687)?;
            ctx.wait(1980)?;
            ctx.say_npc_t(0, 131, "Meow~~!?$R;", "Cat Spirit")?;
            ctx.show_effect_on(BOX, 5241)?;
            ctx.wait(330)?;
            ctx.npc_change_view(BOX, BOX)?;
            ctx.wait(3630)?;
            ctx.say_npc_t(
                0,
                131,
                "Mrowr!?$R;$PMeow~, meow~!!$R;$RMeow meow meow!!!$R;Meow~ meow meow meow meow meow!$R;Meow meow!! Meow!!!$R;",
                "Cat Spirit",
            )?;
            ctx.say_npc_t(
                0,
                131,
                "What I just saw for a moment was... a Cat Spirit!?$R;",
                " ",
            )?;
            return ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_09::FreshGreenQuestStarted, true));
        }
        ctx.say_npc_t(0, 131, EMPTY_BOX, " ")
    })
}

pub static EVENTS: &[EventDef] = &[GRAVE, CARDBOARD_BOX];
