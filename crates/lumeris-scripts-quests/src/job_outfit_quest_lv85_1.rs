//! Arus's Lover in the Iron City residence instance (LV85 outfit curse ritual), and the Akaneko chapter of the Katy
//! series: the Tower of Light, the Southern Army commander's office and Martha's sky garden.

use futures::future::BoxFuture;
use lumeris_db::item::EquipSlot;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::{Lv85Clothes, Neko_05};

const EMIL: u32 = 11001231;
const MARTHA: u32 = 11001230;
const OFFICE_MARTHA_ID: u32 = 11001222;
const COMMANDER: u32 = 11001224;
const GARDEN_EMIL_ID: u32 = 11001227;
const GARDEN_MARTHA_ID: u32 = 11001226;
const HALLELUYA: u32 = 11001221;

const LUGGAGE: &str = "Halleluya in the Luggage";

/// Katy spirit items: having one in the bag lets that spirit join the talk.
const MOMOKO: u32 = 10017900;
const MIDORIKO: u32 = 10017902;
const AIKO: u32 = 10017903;
const YAMABUKI: u32 = 10017905;
const SUMIREKO: u32 = 10017906;
const COMPUTER_ROM: u32 = 10057900;

fn has(ctx: &mut ScriptCtx, item: u32) -> Result<bool, ScriptError> {
    Ok(ctx.count_item(item)? >= 1)
}

/// Akaneko quest masks: (account, character).
fn neko(
    ctx: &mut ScriptCtx,
) -> Result<(lumeris_db::actor::MaskVars, lumeris_db::actor::MaskVars), ScriptError> {
    ctx.pc_mut(|pc| (pc.a_mask.clone(), pc.c_mask.clone()))
}

// ---- Iron City Residence: Arus's Lover (11001352) ---------------------------------------------------------------

const LOVER: &str = "Arus's Lover";
/// Refined cursed LV85 armors, index-matched with [`FREED_ARMORS`].
const CURSED_ARMORS: [u32; 24] = [
    60002951, 60101351, 60101451, 60101551, 60101651, 60101751, 60101851, 60101951, 60102051,
    60102151, 60102251, 60102351, 60102451, 60102551, 60102651, 60102751, 60102851, 60102951,
    60103051, 60103151, 60103251, 60103351, 60103451, 60103551,
];
const FREED_ARMORS: [u32; 24] = [
    60002950, 60101350, 60101450, 60101550, 60101650, 60101750, 60101850, 60101950, 60102050,
    60102150, 60102250, 60102350, 60102450, 60102550, 60102650, 60102750, 60102850, 60102950,
    60103050, 60103150, 60103250, 60103350, 60103450, 60103550,
];

/// Arus's Lover (11001352), Iron City Residence instance (map 50040000): lifts the curse from a worn +5 cursed LV85
/// armor, swapping it for the freed one, otherwise sends the PC back to the residence.
pub const ARUS_LOVER: EventDef = event_def(
    11001352,
    "Script.M50040000.S11001352",
    EventKind::Npc,
    arus_lover,
);

/// Index of the worn upper-body armor in [`CURSED_ARMORS`] when it is refined to +5.
fn worn_cursed_armor(ctx: &mut ScriptCtx) -> Result<Option<usize>, ScriptError> {
    ctx.pc_mut(|pc| {
        pc.inventory
            .equipment(EquipSlot::UpperBody)
            .filter(|i| i.refine == 5)
            .and_then(|i| CURSED_ARMORS.iter().position(|&id| id == i.id))
    })
}

fn arus_lover(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let talked = ctx.pc_mut(|pc| pc.c_mask.test_flag(Lv85Clothes::TalkedToArusLover))?;
        if talked && worn_cursed_armor(ctx)?.is_some() {
            ctx.say_t(131, "Hehehe.....$R;Then, let us begin the ritual right away.$R;$PAh, this is just a work outfit, you know.$R;There's nothing to be afraid of.$R;$RSo relax, alright?$R;", LOVER)?;
            if ctx
                .select(
                    "What do you do?",
                    "",
                    &["Actually, never mind", "Lift the curse on the armor"],
                )
                .await?
                == 2
            {
                // security: the armor is checked again after the menu and taken before the freed one is given.
                let Some(te) = worn_cursed_armor(ctx)? else {
                    return Ok(());
                };
                if !ctx.take_equipment(EquipSlot::UpperBody)? {
                    return Ok(());
                }
                ctx.pc_mut(|pc| pc.c_mask.set_flag(Lv85Clothes::CurseLifted, true))?;

                ctx.say_npc_t(11000282, 131, "I shall now begin the ritual.$R;Whatever happens during it,$R;please do not scream.....$R;$PMutter mutter..... mutter mutter.....$R;Appear before me.....$R;", LOVER)?;
                ctx.show_effect(5020)?;
                ctx.wait(1980)?;

                ctx.say_npc_t(
                    0,
                    131,
                    "NOOO... I DON'T WANT TO VANISHHHH.....$R;",
                    "Strange Voice",
                )?;
                ctx.show_effect(5619)?;
                ctx.wait(990)?;

                ctx.say_npc_t(
                    11000282,
                    131,
                    "Ngghhhh, the resistance is fierce.$R;Take this, secret art, Nugget Throw!$R;",
                    LOVER,
                )?;
                ctx.show_effect(8006)?;

                ctx.say_npc_t(0, 131, "An iron nugget hit you on the head.....$R;", " ")?;

                ctx.say_npc_t(11000282, 131, "Now, all at once.....!$R;", LOVER)?;
                ctx.show_effect(5188)?;
                ctx.wait(660)?;
                ctx.show_effect(5615)?;
                ctx.wait(990)?;
                ctx.show_effect(5615)?;
                ctx.wait(990)?;
                ctx.show_effect(5615)?;
                ctx.wait(990)?;

                ctx.say_npc_t(0, 131, "Uwhiiiiii.....$R;", "Strange Voice")?;

                ctx.say_npc_t(0, 131, "The curse has been lifted.$R;", " ")?;

                ctx.say_t(131, "The ritual ended without incident.$R;$RNow, please try wearing the$R;armor that has been freed from its curse.$R;", LOVER)?;
                // gift: paid for by the cursed armor taken above.
                ctx.give_item(FREED_ARMORS[te], 1, 0, 0)?;
                return Ok(());
            }
        }
        ctx.say_t(
            131,
            "Well then, I'll go change as well.$R;Wait here a moment, okay?$R;",
            LOVER,
        )?;
        ctx.warp(30071000, 3, 5)
    })
}

// ---- Tower of Light Lower (map 20146001) ------------------------------------------------------------------------

/// Emir and Martha leave for Tonka and Halleluya urges the PC on to find the Computer ROM.
fn tower_send_off(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_npc(
        EMIL,
        131,
        "The Tower of Light... actually... going in alone!!$R;$RDo you need my help?$R;",
    )?;
    ctx.say_npc(MARTHA, 131, "Emir... haven't you forgotten something?$R;")?;
    ctx.say_npc(EMIL, 131, "Ah! I'm sorry!$R;$R(Truly sorry... we had agreed today to go to Tonka$Rwith Martha for purchasing supplies...)$R;")?;
    ctx.say_npc(MARTHA, 131, "Alright! We have things to do in Tonka!$RSo we'll be off!$R;$RWhen you come back,$Rjust take the Merchant Guild's airship garden!$R;")?;
    ctx.say_npc_t(0, 131, "Thank you for sending me back♪$R;$RGoing to Tonka? If you have time, be sure to visit$R'Rita's Marionette Workshop'!$R;$RMother will treat you with delicious cookies!$R;", LUGGAGE)?;
    ctx.say_npc(MARTHA, 131, "Yes! I'll definitely visit♪$R;$RI'll also tell her that Halleluya is doing well.$RI think Rita might be worried.$R;")?;
    ctx.say_npc_t(0, 131, "Martha! Emir! Thank you so much!$R;'Guest'! 'Guest'!$R;$RBecoming an item again and troubling the 'guest'$R;$RCome on! Quickly find the 'Computer ROM'$Rand let's head back to Tonka♪$R;", LUGGAGE)
}

/// Emil (11001231), Tower of Light Lower (map 20146001): on the Akaneko quest marks the tower as entered, then
/// chats about the forgotten Tonka trip.
pub const TOWER_EMIL: EventDef = event_def(
    EMIL,
    "Script.M20146001.S11001231",
    EventKind::Npc,
    tower_emil,
);

fn tower_emil(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (a, c) = neko(ctx)?;
        let started = a.test_flag(Neko_05::AkanekoQuestStarted);
        if started
            && c.test_flag(Neko_05::LearnedMemorySource)
            && !c.test_flag(Neko_05::EnteredLightTower)
        {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_05::EnteredLightTower, true))?;
            return tower_send_off(ctx);
        }
        if started
            && c.test_flag(Neko_05::EnteredLightTower)
            && !c.test_flag(Neko_05::GaveRomToHarleleri)
        {
            ctx.say_npc(
                EMIL,
                131,
                "(I already said sorry!$RIt was just a slight slip of memory...)$R;",
            )?;
            ctx.say_npc(MARTHA, 131, "(That's too much!!$RI've been saying it for 3 weeks already...$R;$RAs long as it's about adventures...$RI definitely... no! He forgets everything else!$R;")?;
            if has(ctx, MOMOKO)? && has(ctx, YAMABUKI)? {
                ctx.say_npc_t(
                    0,
                    131,
                    "......$R;$RWow! Emir is really angry!$R;",
                    "Cat Spirit (Yamabuki)",
                )?;
                ctx.say_npc_t(0, 131, "Hmm, Emir... has quite an honest side$R;$RAh......? What's wrong? Why are you so surprised?$R;", "Cat Spirit (Momoko)")?;
                ctx.say_npc_t(
                    0,
                    131,
                    "It's the first time I've seen Momoko speaking ill of others...$R;",
                    "Cat Spirit (Yamabuki)",
                )?;
                ctx.say_npc_t(
                    0,
                    131,
                    "Ah!! ...No it's not!!$R;$RThis isn't speaking ill of anyone!$R;",
                    "Cat Spirit (Momoko)",
                )?;
                ctx.say_npc_t(0, 131, "That's really straightforward$R;$RYou were going to say it's just like Emir, weren't you?$R;", "Cat Spirit (Midoriko)")?;
                ctx.say_npc_t(
                    0,
                    131,
                    "It's not... like that......$R;",
                    "Cat Spirit (Momoko)",
                )?;
            }
            return Ok(());
        }
        ctx.say_npc(EMIL, 131, "Tower of Light......$R;")
    })
}

/// Flying Garden Rope (11001232), Tower of Light Lower (map 20146001): Halleluya calls from the luggage.
pub const TOWER_GARDEN_ROPE: EventDef = event_def(
    11001232,
    "Script.M20146001.S11001232",
    EventKind::Npc,
    tower_garden_rope,
);

fn tower_garden_rope(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(0, 131, "'Guest'! 'Guest'!$R;$RCome on! Quickly find the 'Computer ROM'$Rand let's head back to Tonka♪$R;", LUGGAGE)
    })
}

/// Martha (11001230), Tower of Light Lower (map 20146001): on the Akaneko quest explains where the Computer ROM is
/// dug up and marks the tower as entered.
pub const TOWER_MARTHA: EventDef = event_def(
    MARTHA,
    "Script.M20146001.S11001230",
    EventKind::Npc,
    tower_martha,
);

fn tower_martha(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (a, c) = neko(ctx)?;
        let started = a.test_flag(Neko_05::AkanekoQuestStarted);
        if started
            && c.test_flag(Neko_05::LearnedNeedMemory)
            && !c.test_flag(Neko_05::LearnedMemorySource)
        {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_05::LearnedMemorySource, true))?;
            ctx.say_npc(MARTHA, 131, "The 'Computer ROM' can be excavated from the$R'Mechanisms' in the Tower of Light$R;$PBut... the guild members responsible for excavation...$Rtook many of them before reporting they found mechanisms,$Rso I don't know exactly where they are$R;")?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_05::EnteredLightTower, true))?;
            return tower_send_off(ctx);
        }
        if started
            && ((c.test_flag(Neko_05::LearnedMemorySource)
                && !c.test_flag(Neko_05::EnteredLightTower))
                || (c.test_flag(Neko_05::EnteredLightTower)
                    && !c.test_flag(Neko_05::AskedToGreetMarsha)))
        {
            return ctx.say_npc(MARTHA, 131, "The 'Computer ROM' can be excavated$Rfrom the 'Mechanisms' in the Tower of Light$R;$RBut there are very strong mechanical monsters inside the Tower of Light,$Rso be careful$R;$RDon't push yourself!$R;");
        }
        ctx.say_npc(MARTHA, 131, "So this is the Tower of Light......$R;$REvery time I come, I feel this is truly a desolate place...$R;")?;
        ctx.say_npc(EMIL, 131, "Mm......$R;")
    })
}

// ---- Southern Army Mansion Commander's Office (map 30102002) ----------------------------------------------------

const LECTURE: &str = "In other words... after the giant mech G3 type,$Rthe primary weapon was changed to a glide cannon configuration!$R;$RSo the giant mech G3 type uses$Rshell trajectories$Rrather than safe winged shells$Rthat's where the problem lies!$R;$PAccording to the latest research,$Rthe suppression target of the G3 type$Ris armor$R;the view that it's not against hardened targets is dominant.$RSo lately, based on the demand for strong suppression capability,$R;large winged shells with massive explosives$Rare more advantageous than high-speed, high-penetration shells......$R;";
const SAVE_ME: &str = "(Someone... please save me...)$R;";

/// Offers the trip to Martha's sky garden, a private instance; nobody may be possessing the PC.
async fn to_sky_garden(ctx: &mut ScriptCtx) -> ScriptResult {
    match ctx
        .select("Go to Martha's airship garden?", "", &["Go", "Don't go"])
        .await?
    {
        1 => {
            if ctx.possessioned_count()? != 0 {
                return ctx.say_npc(OFFICE_MARTHA_ID, 131, "Ah... who's possessing you?$R;$RA lady's garden is not for bringing strangers to$R;");
            }
            let map = lumeris_scripts::bases::renew_instance(ctx, "Neko_05_Map_03", 50014000, 30032000, 3, 3)?;
            ctx.warp(map as u32, 7, 12)
        }
        2 => ctx.say_npc(OFFICE_MARTHA_ID, 131, "(Ahh... hurry... let's go!!)$R;"),
        _ => Ok(()),
    }
}

/// The commander's lecture; while the PC still lacks the Computer ROM, Halleluya grumbles.
fn office_lecture(
    ctx: &mut ScriptCtx,
    a: &lumeris_db::actor::MaskVars,
    c: &lumeris_db::actor::MaskVars,
) -> ScriptResult {
    ctx.say_npc(COMMANDER, 131, LECTURE)?;
    ctx.say_npc(OFFICE_MARTHA_ID, 131, SAVE_ME)?;
    if a.test_flag(Neko_05::AkanekoQuestStarted)
        && c.test_flag(Neko_05::EnteredLightTower)
        && !c.test_flag(Neko_05::GaveRomToHarleleri)
        && ctx.count_item(COMPUTER_ROM)? == 0
    {
        ctx.say_npc_t(0, 131, "Ahh... Martha got caught by the Officer again$R;$RCome on...$RHurry and find the 'Computer ROM' from inside the Tower of Light$Rand let's head back to Tonka~♪$R;", LUGGAGE)?;
    }
    Ok(())
}

/// Commander Office Guard (11001225), Southern Army Mansion Commander's Office (map 30102002): complains about
/// learning the machine language.
pub const OFFICE_GUARD: EventDef = event_def(
    11001225,
    "Script.M30102002.S11001225",
    EventKind::Npc,
    office_guard,
);

fn office_guard(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc(11001225, 131, "Ahh... come on, underground criminal,$Rgive an example... director...$R;$PCan't understand what gibberish that is, right?$R;$PA language that's only recently been deciphered$R;$PAlthough it's called mechanical-type language...$R;$RIn order to identify enemy languages,$Rmembers of the Knights Order must learn it$R;$RBut I just don't like linguistics... sigh...$R;")
    })
}

/// Emil (11001223), Southern Army Mansion Commander's Office (map 30102002): greets the PC by name.
pub const OFFICE_EMIL: EventDef = event_def(
    11001223,
    "Script.M30102002.S11001223",
    EventKind::Npc,
    office_emil,
);

fn office_emil(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let name = ctx.pc_mut(|pc| pc.name.clone())?;
        ctx.say_npc(11001223, 131, &format!("Ahh!$R;{name}?$R;$RLong time no see!! How have you been??$R;$RLooking for Martha?$R;$RAh... Martha is talking with the Officer, it might take a while.$RYou'll probably have to wait quite some time...$R;"))
    })
}

/// Martha (11001222), Southern Army Mansion Commander's Office (map 30102002): on the Akaneko quest escapes the
/// commander's lecture and takes the PC to her sky garden.
pub const OFFICE_MARTHA: EventDef = event_def(
    OFFICE_MARTHA_ID,
    "Script.M30102002.S11001222",
    EventKind::Npc,
    office_martha,
);

fn office_martha(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (a, c) = neko(ctx)?;
        let started = a.test_flag(Neko_05::AkanekoQuestStarted);
        if started
            && c.test_flag(Neko_05::AskedMarshaAboutEngine)
            && !c.test_flag(Neko_05::LearnedMemorySource)
        {
            return to_sky_garden(ctx).await;
        }
        if started
            && c.test_flag(Neko_05::AskedDowntownAuntAboutMarsha)
            && !c.test_flag(Neko_05::AskedMarshaAboutEngine)
        {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_05::AskedMarshaAboutEngine, true))?;
            let name = ctx.pc_mut(|pc| pc.name.clone())?;
            ctx.say_npc(OFFICE_MARTHA_ID, 131, SAVE_ME)?;
            ctx.say_npc(COMMANDER, 131, LECTURE)?;
            ctx.say_npc(OFFICE_MARTHA_ID, 131, &format!("Ahhh!!$R;{name}♪$R;$RWhat happened!? Is it about me?$R;Right? It is, isn't it?$R;$PI don't know what it is,$Rbut please trust me♪$R;$RCome on♪ Let's leave now!$R;"))?;
            ctx.say_npc(
                COMMANDER,
                131,
                "What?... $RIt's been a while since I've had this much fun...$R;",
            )?;
            ctx.say_npc(OFFICE_MARTHA_ID, 131, "Sorry♪ I'll come again next time!$R;$RWhat you said was very interesting, thank you♪$R;$PCome on! Let's go♪ Hurry!!$R;")?;
            ctx.say_npc_t(
                0,
                131,
                "This person doesn't seem to get along with me!$R;",
                LUGGAGE,
            )?;
            ctx.say_npc(COMMANDER, 131, "Oho?$RA Marionette stone statue??$R;$RSo you like machinery! That must be it!! No mistake!!$R;$PCome and discuss the suspension structure of the$RMachine Fox series with me... about 3 hours should do$R;")?;
            ctx.say_npc_t(
                0,
                131,
                "That's enough!!$R;",
                "Everyone except the Officer and Halleluya",
            )?;
            return to_sky_garden(ctx).await;
        }
        office_lecture(ctx, &a, &c)
    })
}

/// South Army Knight Commander (11001224), Southern Army Mansion Commander's Office (map 30102002): lectures on
/// mech weapons; on the Akaneko quest offers the trip to Martha's sky garden.
pub const KNIGHT_COMMANDER: EventDef = event_def(
    COMMANDER,
    "Script.M30102002.S11001224",
    EventKind::Npc,
    knight_commander,
);

fn knight_commander(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (a, c) = neko(ctx)?;
        if a.test_flag(Neko_05::AkanekoQuestStarted)
            && c.test_flag(Neko_05::AskedMarshaAboutEngine)
            && !c.test_flag(Neko_05::LearnedMemorySource)
        {
            return to_sky_garden(ctx).await;
        }
        // The escape scene needs AskedDowntownAuntAboutMarsha both set and unset, so here it never plays.
        office_lecture(ctx, &a, &c)
    })
}

// ---- Marsha's Sky Garden (map 50014000) -------------------------------------------------------------------------

/// Halleluya asks Emir about airship gardens; the Katy spirits in the bag comment on the love triangle.
fn garden_talk(ctx: &mut ScriptCtx) -> ScriptResult {
    let (a, c) = neko(ctx)?;
    if a.test_flag(Neko_05::AkanekoQuestStarted)
        && c.test_flag(Neko_05::AskedMarshaAboutEngine)
        && !c.test_flag(Neko_05::LearnedMarshaEmilRelation)
    {
        ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_05::LearnedMarshaEmilRelation, true))?;
        ctx.say_npc(HALLELUYA, 131, "Emir, do you have an airship garden?$R;")?;
        ctx.say_npc(
            GARDEN_EMIL_ID,
            131,
            "Not now!$R;$RThough I might have had one before.$R;",
        )?;
        ctx.say_npc(HALLELUYA, 131, "???$R;")?;
        ctx.say_npc(GARDEN_EMIL_ID, 131, "The truth is... I... can't remember the past.$R;$RFrom the time I was gravely injured,$Rmy memory was lost...$R;$RUntil my recovery, Martha was the one taking care of me...$R;")?;
        ctx.say_npc(HALLELUYA, 131, "I see, that must have been exhausting!$R;")?;
        ctx.say_npc(GARDEN_EMIL_ID, 131, "Ah! But lately, slowly......$R;$PThose gentle white wings that always protected me...$R;$RShimmering long golden hair...$R;$RKind but slightly melancholy eyes...$R;$PWho exactly is that girl...$R;$RAlways watching me, with a faint smile...$R;")?;
        ctx.say_npc(
            GARDEN_MARTHA_ID,
            131,
            "......$R;$PDon't be in a hurry... to remember the past!$R;",
        )?;
        ctx.say_npc(GARDEN_EMIL_ID, 131, "Why?$R;")?;
        ctx.say_npc(GARDEN_MARTHA_ID, 131, "Because!!$R;")?;
        if has(ctx, MOMOKO)? && has(ctx, AIKO)? && has(ctx, YAMABUKI)? {
            ctx.say_npc_t(
                0,
                131,
                "......$R;$RIs this a love triangle?$R;",
                "Cat Spirit (Momoko)",
            )?;
            return garden_talk_1(ctx);
        }
        if has(ctx, MOMOKO)? && has(ctx, AIKO)? {
            ctx.say_npc_t(
                0,
                131,
                "...$R;$RIs this a love triangle?$R;",
                "Cat Spirit (Momoko)",
            )?;
            ctx.say_npc_t(0, 131, "The woman in Emir's memory must be Tetania!$RThis is destined love!$R;$RWow! How romantic!!$R;$PIf Emir recovers his memory, which side will he choose?$R;", "Cat Spirit (Aiko)")?;
            ctx.say_npc_t(
                0,
                131,
                "Could it be... Martha?$R;$RShe's been by Emir's side all along.$R;",
                "Cat Spirit (Momoko)",
            )?;
            if ctx.count_item(SUMIREKO)? == 0 {
                return Ok(());
            }
            ctx.say_npc_t(0, 131, "I don't think so!$RThis is a love trial arranged by the gods!$R;$REmir will choose the Tetanian girl based on his memories.$R;$PSister Sumireko, don't you think so too?$R;", "Cat Spirit (Aiko)")?;
            ctx.say_npc_t(
                0,
                131,
                "Alright... everyone, stop talking about others.$R;",
                "Cat Spirit (Sumireko)",
            )?;
            ctx.say_npc_t(0, 131, "Oh......$R;", "Cat Spirit (Momoko)")?;
            return garden_talk_2(ctx);
        }
        if has(ctx, MOMOKO)? && has(ctx, YAMABUKI)? {
            ctx.say_npc_t(0, 131, "......$R;$RSeems like a love triangle?$R;$RThe girl Emir remembers seems to be Tetania?$R;", "Cat Spirit (Momoko)")?;
            ctx.say_npc_t(
                0,
                131,
                "$PIf Emir finds his memory,$Rwhich side will he choose?$R;",
                "Cat Spirit (Yamabuki)",
            )?;
            ctx.say_npc_t(
                0,
                131,
                "Could it be... Martha?$R;$RShe's been by Emir's side all along.$R;",
                "Cat Spirit (Momoko)",
            )?;
            ctx.say_npc_t(
                0,
                131,
                "I think so too, it must be Martha!$R;$RHer chest is also big enough.$R;",
                "Cat Spirit (Yamabuki)",
            )?;
            if ctx.count_item(SUMIREKO)? == 0 {
                ctx.say_npc_t(
                    0,
                    131,
                    "Really!!? Yamabuki...!$R;$RSo big chest is all that matters!!$R;",
                    "Cat Spirit (Momoko)",
                )?;
                return garden_talk_2(ctx);
            }
            ctx.say_npc_t(0, 131, "Honestly!!$RI wouldn't... because... of that... make a choice (blushing)$R;$RNo one is loved just because of big chest!!!$R;", "Cat Spirit (Sumireko)")?;
            ctx.say_npc_t(
                0,
                131,
                "Heh...$R;$RSister Sumireko... why are you suddenly... so worked up?$R;",
                "Kaiti (Yamabuki)",
            )?;
            ctx.say_npc_t(
                0,
                131,
                "Ah... well... haha$R;$RCome on! Let's stop this pointless discussion!$R;",
                "Cat Spirit (Sumireko)",
            )?;
            ctx.say_npc_t(0, 131, "Oh......$R;", "Cat Spirit (Momoko + Yamabuki)")?;
            return garden_talk_2(ctx);
        }
        if has(ctx, AIKO)? && has(ctx, YAMABUKI)? {
            ctx.say_npc_t(
                0,
                131,
                "......$R;$RIs this a love triangle?$R;",
                "Cat Spirit (Yamabuki)",
            )?;
            return garden_talk_1(ctx);
        }
        if has(ctx, MOMOKO)? {
            ctx.say_npc_t(0, 131, "......$R;$RThere seems to be a love triangle here!$RAkane, don't you think so too?$R;", "Cat Spirit (Momoko)")?;
            ctx.say_npc_t(
                0,
                131,
                "It has nothing to do with me!$R;",
                "Cat Spirit (Akane)",
            )?;
            ctx.say_npc_t(0, 131, "That's true, but...$R;", "Cat Spirit (Momoko)")?;
            return garden_talk_2(ctx);
        }
        if has(ctx, AIKO)? {
            ctx.say_npc_t(0, 131, "......$R;The woman in Emir's memory must be Tetania!$RThis is destined love!$R;$RWow! How romantic!!$R;", "Cat Spirit (Aiko)")?;
            ctx.say_npc_t(0, 131, "Sister Aiko hasn't changed at all,$Rstill has such a rich imagination... haha...$R;", "Cat Spirit (Akane)")?;
            return garden_talk_2(ctx);
        }
        if has(ctx, YAMABUKI)? {
            ctx.say_npc_t(
                0,
                131,
                "......$R;$RIs this a love triangle?$R;",
                "Cat Spirit (Yamabuki)",
            )?;
            ctx.say_npc_t(
                0,
                131,
                "It has nothing to do with me!$R;",
                "Cat Spirit (Akane)",
            )?;
            ctx.say_npc_t(
                0,
                131,
                "That's true!$RYou can't make money from a love triangle anyway.$R;",
                "Cat Spirit (Yamabuki)",
            )?;
            return garden_talk_2(ctx);
        }
        if has(ctx, SUMIREKO)? {
            ctx.say_npc_t(
                0,
                131,
                "......$R;$R(Could this be a love triangle?)$R;",
                "Cat Spirit (Sumireko)",
            )?;
            return ctx.say_npc_t(
                0,
                131,
                "......$R;$R(A love triangle??)$R;",
                "Cat Spirit (Akane)",
            );
        }
        if has(ctx, MIDORIKO)? {
            ctx.say_npc_t(
                0,
                131,
                "......$R;$RLove triangle...$R;",
                "Cat Spirit (Midoriko)",
            )?;
            ctx.say_npc_t(
                0,
                131,
                "I couldn't possibly have anything with Halleluya!$R;",
                "Cat Spirit (Akane)",
            )?;
            return ctx.say_npc_t(
                0,
                131,
                "I won't have anything with Master either...!$R;$ROnly I... am nothing... sigh$R;",
                "Cat Spirit (Midoriko)",
            );
        }
        return Ok(());
    }
    ctx.say_npc(
        HALLELUYA,
        131,
        "This is Martha's... Ice Airship Garden!$R;$RIt's truly a beautiful airship garden♪$R;",
    )?;
    ctx.say_npc(GARDEN_MARTHA_ID, 131, "Ice is......$R;")?;
    ctx.say_npc(
        0,
        131,
        "......$R;$PWouldn't it be better to call her 'guest'......$R;",
    )
}

/// Aiko and Yamabuki argue over whom Emir will choose.
fn garden_talk_1(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_npc_t(0, 131, "The woman in Emir's memory must be Tetania!$RThis is destined love!$R;$RWow! How romantic!!$R;$PIf Emir recovers his memory, which side will he choose?$R;", "Cat Spirit (Aiko)")?;
    ctx.say_npc_t(
        0,
        131,
        "I think he'll choose this girl!$R;",
        "Cat Spirit (Yamabuki)",
    )?;
    ctx.say_npc_t(0, 131, "Listen to me!$RThis is a love trial arranged by the gods!$R;$REmir will choose the Tetanian girl based on his memories.$R;", "Cat Spirit (Aiko)")?;
    if ctx.count_item(SUMIREKO)? == 0 {
        ctx.say_npc_t(
            0,
            131,
            "No way!$R;$RThis girl has both big chest and lots of money!$R;",
            "Cat Spirit (Yamabuki)",
        )?;
        if has(ctx, MOMOKO)? {
            ctx.say_npc_t(
                0,
                131,
                "Really!!? Yamabuki...!$R;$RSo big chest is all that matters!!$R;",
                "Cat Spirit (Momoko)",
            )?;
        }
        return garden_talk_2(ctx);
    }
    ctx.say_npc_t(
        0,
        131,
        "That's not it!$R;$RThis girl is very rich, isn't she!$RIsn't that right, sister Aiko?$R;",
        "Cat Spirit (Yamabuki)",
    )?;
    ctx.say_npc_t(
        0,
        131,
        "Of course! Financial conditions are also very important...$R;",
        "Cat Spirit (Sumireko)",
    )?;
    ctx.say_npc_t(
        0,
        131,
        "Right? So I think he'll choose this side!$R;$RAnd her chest is big enough too!$R;",
        "Cat Spirit (Yamabuki)",
    )?;
    ctx.say_npc_t(0, 131, "Honestly!!$RI wouldn't... because... of that... make a choice (blushing)$R;$RNo one is loved just because of big chest!!!$R;", "Cat Spirit (Sumireko)")?;
    ctx.say_npc_t(
        0,
        131,
        "Heh...$R;$RSister Sumireko... why are you suddenly... so worked up?$R;",
        "Cat Spirit (Yamabuki)",
    )?;
    if has(ctx, MIDORIKO)? {
        ctx.say_npc_t(0, 131, "......$R;", "Cat Spirit (Midoriko)")?;
        ctx.say_npc_t(0, 131, "Why isn't sister Midoriko saying anything?$R;$RDoes sister Midoriko also think...$REmir will choose this person?$R;", "Cat Spirit (Yamabuki)")?;
        ctx.say_npc_t(0, 131, "Honestly!!$REmir will definitely choose the Tetanian girl!$R;$RSister Midoriko, you think so too, right?$R;", "Cat Spirit (Aiko)")?;
        ctx.say_npc_t(
            0,
            131,
            "......$R;$PYeah... if he really has to choose... maybe both?$R;",
            "Cat Spirit (Midoriko)",
        )?;
        ctx.say_npc_t(0, 131, "......$R;", "Cat Spirit (everyone except Midori)")?;
        if ctx.count_item(MOMOKO)? == 0 {
            return Ok(());
        }
        ctx.say_npc_t(
            0,
            131,
            "Hmm......$R;$RAlright alright! That's enough!$R;$RHm...? What's wrong with Momoko?$R;",
            "Cat Spirit (Sumireko)",
        )?;
        return ctx.say_npc_t(
            0,
            131,
            "Sister... I... my stomach hurts...$R;",
            "Cat Spirit (Momoko)",
        );
    }
    ctx.say_npc_t(
        0,
        131,
        "Ah... well... haha$R;$RCome on! Let's stop this pointless discussion!$R;",
        "Cat Spirit (Sumireko)",
    )
}

/// Midoriko, when present, closes the talk with "maybe both".
fn garden_talk_2(ctx: &mut ScriptCtx) -> ScriptResult {
    if !has(ctx, MIDORIKO)? {
        return Ok(());
    }
    if has(ctx, YAMABUKI)? {
        ctx.say_npc_t(0, 131, "Who will Emir choose... after he finds his memory?$R;$RSister Midoriko, you think so too, right?$R;", "Cat Spirit (Yamabuki)")?;
    } else if has(ctx, AIKO)? {
        ctx.say_npc_t(
            0,
            131,
            "Sister... sister Midoriko!$R;$RWho will Emir choose after he finds his memory?$R;",
            "Cat Spirit (Aiko)",
        )?;
    } else if has(ctx, MOMOKO)? {
        ctx.say_npc_t(0, 131, "Where will Emir go after finding his memory...$R;$RSister Midoriko, what do you think?$R;", "Cat Spirit (Momoko)")?;
    }
    ctx.say_npc_t(
        0,
        131,
        "......$R;$PYeah... if he has to choose... maybe both?$R;",
        "Cat Spirit (Midoriko)",
    )?;
    ctx.say_npc_t(0, 131, "......$R;", "Cat Spirit (everyone except Midori)")
}

/// Martha explains the engine fault and flies the PC to the Tower of Light for a Computer ROM.
fn engine_talk(ctx: &mut ScriptCtx) -> ScriptResult {
    let (a, c) = neko(ctx)?;
    ctx.say_npc(GARDEN_MARTHA_ID, 131, "Thanks for earlier!$R;$RIt's hard to understand machine language,$Ryou must be tired...?$R;")?;
    if a.test_flag(Neko_05::AkanekoQuestStarted)
        && c.test_flag(Neko_05::LearnedMarshaEmilRelation)
        && !c.test_flag(Neko_05::EnteredLightTower)
    {
        ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_05::LearnedNeedMemory, true))?;
        ctx.say_npc(HALLELUYA, 131, "I'm Rita's son! The stone statue 'Halleluya'!$R;$RI want to ask about the airship garden engine!$R;")?;
        ctx.say_npc(
            GARDEN_MARTHA_ID,
            131,
            "What do you want to ask!?$R;$RI'll tell you everything I can answer.$R;",
        )?;
        ctx.say_npc(0, 131, "Halleluya and Martha started a conversation...$R;")?;
        ctx.say_npc(GARDEN_MARTHA_ID, 131, "Mm-hmm$R;$RIt's a different type from my airship garden's$R'Thruster Flight Sail'$R;$RThe other parts in use seem fine too.$RWith proper tuning... it could fly very fast...$R;")?;
        ctx.say_npc(HALLELUYA, 131, "Yes! I think so too!$R;")?;
        ctx.say_npc(
            GARDEN_MARTHA_ID,
            131,
            "Ah! Could it be...$R;$RMaybe the computer settings are wrong...!!$R;",
        )?;
        ctx.say_npc(
            HALLELUYA,
            131,
            "Settings??$R;You mean the turbo engine settings?$R;",
        )?;
        ctx.say_npc(GARDEN_MARTHA_ID, 131, "Yes!$R;$RI heard if the turbo settings are wrong,$Reven a well-assembled engine won't start!$R;$PLet's swap out the computer's read-only memory,$Rsee if that improves things...$R;$RBut getting one in hand... is too difficult.$R;$RAlthough I asked a member of the merchant guild to bring one♪$R;")?;
        ctx.say_npc(
            HALLELUYA,
            131,
            "Where can we get a computer's read-only memory?$R;$RPlease take me there!$R;",
        )?;
        ctx.say_npc(GARDEN_MARTHA_ID, 131, "I don't mind, but......$R;")?;
        ctx.say_npc(
            0,
            131,
            "Martha is looking this way...$R;$RIt seems like there's a bad feeling...$R;",
        )?;
        ctx.say_npc(GARDEN_MARTHA_ID, 131, "It's in the Tower of Light!$R;")?;
        ctx.say_npc(
            HALLELUYA,
            131,
            "Off to the Tower of Light!!$R;$RMartha Ice♪$R;",
        )?;
        ctx.say_npc(GARDEN_MARTHA_ID, 131, "Understood, sir♪$R;$RIce is...$R;")?;
        ctx.say_npc(
            0,
            131,
            "Wait... wait! Wait!! Hold on!!$R;$RAhhhh, is this for real!?$R;",
        )?;
        ctx.play_sound(2438, false, 100, 50)?;
        ctx.wait(1000)?;
        ctx.warp(20146001, 199, 144)?;
    }
    Ok(())
}

/// Emil (11001227), Marsha's Sky Garden (map 50014000): on the Akaneko quest talks about his lost memory.
pub const GARDEN_EMIL: EventDef = event_def(
    GARDEN_EMIL_ID,
    "Script.M50014000.S11001227",
    EventKind::Npc,
    garden_emil,
);

fn garden_emil(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc(
            GARDEN_EMIL_ID,
            131,
            "This is Martha's airship garden.$R;What do you think, Halleluya?$R;",
        )?;
        garden_talk(ctx)
    })
}

/// Helm (11001085), Marsha's Sky Garden (map 50014000): Martha warns the PC off the wheel, then on the Akaneko quest
/// flies to the Tower of Light.
pub const GARDEN_HELM: EventDef = event_def(
    11001085,
    "Script.M50014000.S11001085",
    EventKind::Npc,
    garden_helm,
);

fn garden_helm(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc(
            GARDEN_MARTHA_ID,
            131,
            "Ahh, danger!! Don't touch the steering wheel!$R;",
        )?;
        engine_talk(ctx)
    })
}

/// Martha (11001226), Marsha's Sky Garden (map 50014000): on the Akaneko quest explains the engine fault and flies
/// to the Tower of Light.
pub const GARDEN_MARTHA: EventDef = event_def(
    GARDEN_MARTHA_ID,
    "Script.M50014000.S11001226",
    EventKind::Npc,
    garden_martha,
);

fn garden_martha(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { engine_talk(ctx) })
}

/// Rita's Hallelujah (11001221), Marsha's Sky Garden (map 50014000): on the Akaneko quest asks Emir about airship
/// gardens.
pub const GARDEN_HALLELUYA: EventDef = event_def(
    HALLELUYA,
    "Script.M50014000.S11001221",
    EventKind::Npc,
    garden_halleluya,
);

fn garden_halleluya(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { garden_talk(ctx) })
}

pub static EVENTS: &[EventDef] = &[
    ARUS_LOVER,
    TOWER_EMIL,
    TOWER_GARDEN_ROPE,
    TOWER_MARTHA,
    OFFICE_GUARD,
    OFFICE_EMIL,
    OFFICE_MARTHA,
    KNIGHT_COMMANDER,
    GARDEN_EMIL,
    GARDEN_HELM,
    GARDEN_MARTHA,
    GARDEN_HALLELUYA,
];
