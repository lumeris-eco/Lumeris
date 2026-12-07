//! Halloween (Samhain Festival) event: the Northern Magic Academy students, ghosts, prefects and ritual, its
//! teleports, and the Magic Guild Dropout Boy in the Headquarters Chamber.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, QuestTexts, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::Wsj;

/// Northern Magic Ticket.
const TICKET: u32 = 10048009;
/// Magic Broom DX.
const BROOM_DX: u32 = 60072101;
const ACROPOLIS: u32 = 10023000;
const ACADEMY: u32 = 10069001;

const GEORGES: &str = "Georges";
const HENPIKO_ID: u32 = 13000256;
const HENPIKO: &str = "Henpiko";
const REMIA_ID: u32 = 13000258;
const REMIA: &str = "Time-Knowing Fortune Teller Remia";
const SAKUYA_ID: u32 = 13000287;
const SECOND_YEAR_BOY_ID: u32 = 13000283;
const SOULFUL_MAN_ID: u32 = 13000269;
const LOVER: &str = "Beloved My Lover";
const PREFECT: &str = "Prefect";
const CEREMONY_OVER: &str = "The ceremony is over.$R;Currently being cleaned up,$R;so you can't enter.$R;";
const PASSED_ON_HE: &str = "He seems to have passed on satisfied……$R;";
const WHERE_DID_YOU_GO: &str = "Oh~~~???$R;My beloved my lover~~~ ♪$R;$RWhere did you disappear to~?$R;";
const BROOM_DONE: &str = "Wait a moment!$R;$P………$R;$P……$R;$P…$R;$PPerfect!!$R;$RIt's done, take it.$R;";

// ---- Northern Magic Academy (10069001) -------------------------------------------------------------------------

/// The two-boy skit shared by First Year Boy and Second Year Boy.
async fn school_boys(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_npc_t(
        SECOND_YEAR_BOY_ID,
        131,
        "Northern School was made by$R;renovating an old castle.$R;",
        "Second-Year Boy",
    )?;
    ctx.say_t(
        131,
        "Wow~$R;Senior, you sure know a lot.$R;$P……By the way,$R;whose castle was it?$R;",
        "First-Year Boy",
    )?;
    ctx.say_npc_t(SECOND_YEAR_BOY_ID, 131, "I don't know either!$R;", "Second-Year Boy")?;
    ctx.show_effect_on(13000284, 4506)?;
    ctx.say_t(111, "……$R;", "First-Year Boy")?;
    ctx.say_npc_t(SECOND_YEAR_BOY_ID, 111, "……$R;", "Second-Year Boy")?;
    ctx.say_t(
        131,
        "Senior……um……$R;I don't think it's right to$R;be so brazen about it.$R;",
        "First-Year Boy",
    )
}

/// First Year Boy (13000283), Northern Magic Academy (map 10069001): a skit with the Second Year Boy.
pub const FIRST_YEAR_BOY: EventDef = event_def(13000283, "Script.M10069001.S13000283", EventKind::Npc, first_year_boy);

fn first_year_boy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { school_boys(ctx).await })
}

/// Forgotten King (13000266), Northern Magic Academy (map 10069001): a ghost that passes on once found.
pub const FORGOTTEN_KING: EventDef = event_def(13000266, "Script.M10069001.S13000266", EventKind::Npc, forgotten_king);

fn forgotten_king(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "I was playing hide-and-seek$R;with the maids,$R;but before being found,$R;I died~$R;$RHow sad~$R;$PBut, since you$R;found me,$R;I'll consider it good~~~$R;",
            "Forgotten King",
        )?;
        ctx.wait(330)?;
        ctx.show_effect_on(13000266, 4011)?;
        ctx.wait(1980)?;
        ctx.play_sound(2040, false, 100, 50)?;
        ctx.npc_hide(13000266)?;
        ctx.say_npc_t(0, 131, PASSED_ON_HE, " ")
    })
}

/// Georges (13000289), Northern Magic Academy (map 10069001): customizes a Magic Broom DX for 5 Northern Magic
/// Tickets.
pub const GEORGES_NPC: EventDef = event_def(13000289, "Script.M10069001.S13000289", EventKind::Npc, georges);

fn georges(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "OH YEAH!!$R;When I came back to school after a long time,$R;it just happens to be Samhain Festival! What luck!$R;",
            GEORGES,
        )?;
        ctx.say_t(
            131,
            "Hey, you!!$R;That's a pretty stylish broom$R;you've got there.$R;$PNice, nice.$R;My soul is throbbing with$R;passionate hot beats!$R;$PIf you'd like,$R;I could customize it into$R;an even cooler, rockin' broom$R;for you?$R;$P……Oops!$R;It can't be free.$R;$PLet's see……$R;How about 5 \"Northern Magic Tickets\"?$R;",
            GEORGES,
        )?;
        if ctx.select("What to do?", "", &["I'll pass", "Please"]).await? != 2 {
            return Ok(());
        }
        if ctx.count_item(TICKET)? >= 5 {
            ctx.say_t(131, "That's all right!!$R;Nice decision.$R;", GEORGES)?;
            ctx.say_t(
                131,
                "Choose your design!$R;$R$CR*If you make the exchange,$R;the weapon's enhancement value, card slots,$R;and equipped Iris cards will be lost.$CD$R;",
                GEORGES,
            )?;
            let design = match ctx
                .select(
                    "What to do?",
                    "",
                    &[
                        "Never mind",
                        "Magic Broom DX Custom",
                        "Magic Broom DX Custom (Purple)",
                        "Magic Broom DX Custom (Light Blue)",
                    ],
                )
                .await?
            {
                1 => return Ok(()),
                2 => Some((60072102, "Got the \"Magic Broom DX Custom\"!$R;")),
                3 => Some((60072103, "Got the \"Magic Broom DX Custom (Purple)\"!$R;")),
                4 => Some((60072104, "Got the \"Magic Broom DX Custom (Light Blue)\"!$R;")),
                _ => None,
            };
            if let Some((broom, got)) = design {
                if ctx.count_item(BROOM_DX)? > 0 {
                    ctx.say_t(131, BROOM_DONE, GEORGES)?;
                    ctx.play_sound(2040, false, 100, 50)?;
                    // security: tickets and broom are re-checked after the menu and traded in one step
                    if !ctx.exchange(&[(TICKET, 5), (BROOM_DX, 1)], &[(broom, 1)])? {
                        return Ok(());
                    }
                    ctx.say_npc_t(0, 131, got, " ")?;
                } else {
                    ctx.say_npc_t(0, 131, "No Magic Broom DX$R;", " ")?;
                }
                return Ok(());
            }
        }
        ctx.show_effect_on(10501, 4539)?;
        ctx.say_t(131, "Baby, you don't have enough tickets.$R;", GEORGES)
    })
}

/// Henpiko (13000256), Northern Magic Academy (map 10069001): welcomes the PC and points to the ritual plaza.
pub const HENPIKO_GUIDE: EventDef = event_def(HENPIKO_ID, "Script.M10069001.S13000256", EventKind::Npc, henpiko_guide);

fn henpiko_guide(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "Welcome to the Northern Magic School!$R;This is the school I$R;attend every day.$R;$RWe develop new spells$R;and research medicinal herbs and poisons$R;and that sort of thing!$R;$PSince I'm not an adventurer,$R;well, unlike you with your dark love,$R;I don't actually use spells$R;to fight or anything.$R;$RBut I'm working hard so that$R;the research results$R;will be useful to everyone!$R;",
            HENPIKO,
        )?;
        ctx.say_t(
            131,
            "Oh, that's right!$R;I have to go report to the teacher$R;that I brought you here, you with the dark love!$R;",
            HENPIKO,
        )?;
        ctx.say_t(
            131,
            "The Samhain ritual is being held$R;in the plaza at the very top of the school,$R;so my dear with the dark love,$R;go up the stairs over there,$R;go around the perimeter,$R;and come to the central plaza of the castle!$R;$RWell, I'll go ahead!$R;",
            HENPIKO,
        )?;
        ctx.show_effect_on(HENPIKO_ID, 4011)?;
        ctx.npc_hide(HENPIKO_ID)
    })
}

/// Henpiko (13000257), Northern Magic Academy (map 10069001): the Samhain ritual; gives the Angel and Devil
/// Pendant once and sends the PC back to Acropolis.
pub const HENPIKO_RITUAL: EventDef = event_def(13000257, "Script.M10069001.S13000257", EventKind::Npc, henpiko_ritual);

fn henpiko_ritual(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (done, name) = ctx.pc_mut(|pc| (pc.c_mask.test_flag(Wsj::GotNecklace), pc.name.clone()))?;
        if done {
            return ctx.say_npc_t(0, 0, CEREMONY_OVER, "");
        }
        ctx.say_npc_t(
            HENPIKO_ID,
            131,
            "Shh, the ritual is about to begin.$R;$RThose witches will$R;summon the King of the Dead here.$R;$PThe King of the Dead will$R;choose just one person from$R;all those gathered at this festival$R;and tell them their future……$R;$RHmm, who will it be this year!?$R;",
            HENPIKO,
        )?;
        ctx.wait(330)?;
        ctx.say_npc_t(REMIA_ID, 131, "Mouse tail……$R;", REMIA)?;
        ctx.wait(990)?;
        ctx.say_npc_t(REMIA_ID, 131, "Bat wings……$R;", REMIA)?;
        ctx.wait(990)?;
        ctx.say_npc_t(REMIA_ID, 131, "Charred lizard……$R;", REMIA)?;
        ctx.wait(990)?;
        ctx.say_npc_t(0, 131, "The witches began to sing……$R;", " ")?;
        ctx.say_npc_t(
            HENPIKO_ID,
            131,
            "(Hey, don't fall asleep……$R;  With the witches' singing voices,$R;  they'll lull the gatekeeper of hell, Cerberus, to sleep.)$R;",
            HENPIKO,
        )?;
        ctx.say_npc_t(
            REMIA_ID,
            131,
            "Sun and moon, life and death, light and dark……$R;$RThe time has come for these opposing worlds to merge.$R;$PFrom today, this very day,$R;the sun's power weakens$R;and the world fills with death……$R;$PDeath is not the end……$R;It grants new power of rebirth.$R;$RNow, the door opens……$R;$PCome forth, King of the Dead, Hades!!!$R;",
            REMIA,
        )?;
        ctx.show_effect(5172)?;
        ctx.wait(660)?;
        ctx.say_npc_t(HENPIKO_ID, 131, "Whoa!$R;", HENPIKO)?;
        ctx.show_effect_at(128, 102, 5320)?;
        ctx.wait(660)?;
        ctx.show_effect_at(128, 102, 5159)?;
        ctx.wait(990)?;
        ctx.wait(1980)?;
        ctx.say_npc_t(
            REMIA_ID,
            131,
            "I see……$R;A silver, ominous thing$R;is covering the world.$R;$PDream island, white land……$R;An otherworldly realm……$R;$RA fateful encounter……$R;$PA destined fate……$R;Sudden change……$R;$R……True form.$R;",
            REMIA,
        )?;
        ctx.wait(3960)?;
        ctx.say_npc_t(
            HENPIKO_ID,
            131,
            "What……could that mean?$R;I've never heard such an$R;incomprehensible prophecy……$R;",
            HENPIKO,
        )?;
        ctx.say_npc_t(REMIA_ID, 131, &format!("{name}……$R;Come over here……$R;"), REMIA)?;
        ctx.say_npc_t(
            HENPIKO_ID,
            131,
            "Oh, looks like she's calling you.$R;Go on.$R;",
            HENPIKO,
        )?;
        ctx.say_t(
            131,
            &format!("{name}.$R;During that prophecy just now,$R;this kind of thing appeared$R;in my hand.$R;"),
            REMIA,
        )?;
        ctx.say_t(131, &format!("{name} should be the one to receive it.$R;"), REMIA)?;
        // gift: once per character, guarded by `Wsj::GotNecklace` checked above and set right after
        ctx.give_item(50058400, 1, 0, 0)?;
        ctx.pc_mut(|pc| pc.c_mask.set_flag(Wsj::GotNecklace, true))?;
        ctx.say_npc_t(0, 131, "Got the \"Angel and Devil Pendant\"!$R;", " ")?;
        ctx.say_t(
            131,
            "From now on, the sun's power will weaken,$R;the leaves of plants will wither,$R;and animals will fall into slumber.$R;$PIt is something necessary for this world.$R;$RIn order to gain new life,$R;in order to gain new light,$R;we obtain a brief rest……$R;$PWe celebrate today, the day that becomes the boundary.$R;That is the Samhain festival.$R;$PNowadays the Halloween festival$R;has become more famous,$R;but we witches celebrate$R;the old festival in the old way$R;like this.$R;",
            REMIA,
        )?;
        ctx.wait(1980)?;
        ctx.say_t(
            131,
            &format!("{name}.$R;$RToday, thank you for participating$R;in the Samhain festival.$R;"),
            REMIA,
        )?;
        ctx.show_effect(9918)?;
        ctx.wait(1980)?;
        ctx.say_t(
            131,
            "This is a witch's kiss.$R;It's a charm to spend the$R;remaining year safely.$R;",
            REMIA,
        )?;
        ctx.say_npc_t(
            HENPIKO_ID,
            131,
            &format!(
                "(Hey, {name}!$R;Don't be deceived!$R;$RDespite how she looks,$R;rumor has it she's already$R;well over 100 years old……)$R;"
            ),
            HENPIKO,
        )?;
        ctx.say_t(131, "Oh my, let me give Henpiko$R;a charm too.$R;", REMIA)?;
        ctx.say_npc_t(
            HENPIKO_ID,
            131,
            &format!("No, I'm fine!$R;Well, I'm going home!$R;{name}, let's go home too!$R;Bye!$R;"),
            HENPIKO,
        )?;
        ctx.show_effect(4011)?;
        ctx.show_effect_on(HENPIKO_ID, 4011)?;
        ctx.wait(1980)?;
        ctx.warp(ACROPOLIS, 131, 139)
    })
}

/// Jester (13000265), Northern Magic Academy (map 10069001): warns the PC before the ritual hall.
pub const JESTER: EventDef = event_def(13000265, "Script.M10069001.S13000265", EventKind::Npc, jester);

fn jester(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (done, name) = ctx.pc_mut(|pc| (pc.c_mask.test_flag(Wsj::GotNecklace), pc.name.clone()))?;
        // intentional: after the ceremony both lines are shown
        if done {
            ctx.say_t(131, CEREMONY_OVER, "Jester")?;
        }
        ctx.say_t(
            131,
            &format!(
                "I've been waiting for you,$R;Lord/Lady {name}!$R;The ritual will begin shortly.$R;$RNow now, please proceed$R;to the back hall as is.$R;$POops, before that,$R;there's just one thing I need to warn you about……$R;$PListen, in the back you must never$R;make a fuss.$R;$RThe dead dislike intense emotions.$R;Calm your heart……$R;Stay calm no matter what happens……$R;$PIf you can't keep this,$R;your safety cannot be guaranteed.$R;Understood?$R;$RHihihi……$R;$PNow, please head to the back……$R;"
            ),
            "Jester",
        )
    })
}

/// Kyrbis (13000282), Northern Magic Academy (map 10069001): a curt student.
pub const KYRBIS: EventDef = event_def(13000282, "Script.M10069001.S13000282", EventKind::Npc, kyrbis);

fn kyrbis(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "Do you have business with me?$R;$P……Hmph!$R;$RDon't talk to me without a purpose.$R;I'm not idle enough to deal with the likes of you.$R;",
            "Curubis",
        )
    })
}

/// My Beloved Lover (13000268), Northern Magic Academy (map 10069001): a ghost that passes on when called
/// pretty.
pub const BELOVED_LOVER: EventDef = event_def(13000268, "Script.M10069001.S13000268", EventKind::Npc, beloved_lover);

fn beloved_lover(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(
            SOULFUL_MAN_ID,
            131,
            "Oh~~~ ♪$R;My beloved my lover~~~ ♪$R;$RAnswer my love~~~ ♪$R;",
            "Soulful Man",
        )?;
        ctx.say_t(
            131,
            "No~o~~ ♪$R;$RNot now~~, no~ no~~ ♪$R;Still~, too soon~~~ ♪$R;",
            LOVER,
        )?;
        ctx.say_t(131, "Hey, am I pretty~~?$R;", LOVER)?;
        if ctx.select("What to do?", "", &["Aaaah!! Monster!!!", "Pretty"]).await? != 2 {
            return Ok(());
        }
        ctx.say_t(
            131,
            "Oh, thank you ♪$R;Ufufu, ufufu!$R;That person doesn't know I'm a snake woman.$R;$PI couldn't bring myself to tell the truth.$R;Because I didn't want to be hated.$R;$RDeceiving him was so very painful……$R;$PI should've told him the truth……$R;",
            LOVER,
        )?;
        ctx.wait(330)?;
        ctx.show_effect_on(13000268, 4011)?;
        ctx.wait(1980)?;
        ctx.play_sound(2040, false, 100, 50)?;
        ctx.pc_mut(|pc| pc.c_mask.set_flag(Wsj::LoverVanished, true))?;
        ctx.npc_hide(13000268)?;
        ctx.say_npc_t(0, 131, "She seems to have passed on satisfied……$R;", " ")?;
        ctx.say_npc_t(SOULFUL_MAN_ID, 131, WHERE_DID_YOU_GO, "Soulful Man")
    })
}

/// The incantation line shared by the three Praying Witches.
fn praying_witch(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_npc_t(0, 131, "She's chanting some suspicious incantation.$R;", " ") })
}

/// Praying Witch (13000260), Northern Magic Academy (map 10069001): chants at the ritual.
pub const PRAYING_WITCH_1: EventDef = event_def(13000260, "Script.M10069001.S13000260", EventKind::Npc, praying_witch);

/// Praying Witch (13000261), Northern Magic Academy (map 10069001): chants at the ritual.
pub const PRAYING_WITCH_2: EventDef = event_def(13000261, "Script.M10069001.S13000261", EventKind::Npc, praying_witch);

/// Praying Witch (13000262), Northern Magic Academy (map 10069001): chants at the ritual.
pub const PRAYING_WITCH_3: EventDef = event_def(13000262, "Script.M10069001.S13000262", EventKind::Npc, praying_witch);

/// Prefect (13000270), Northern Magic Academy (map 10069001): points out the one-way emergency exit.
pub const PREFECT_EXIT: EventDef = event_def(13000270, "Script.M10069001.S13000270", EventKind::Npc, prefect_exit);

fn prefect_exit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let name = ctx.pc_mut(|pc| pc.name.clone())?;
        ctx.say_t(
            131,
            &format!(
                "Lord/Lady {name}.$R;$RThis staircase$R;leads to the emergency exit outside the castle.$R;$RIt's one-way only,$R;so please be careful……$R;"
            ),
            PREFECT,
        )
    })
}

/// Prefect (13000271), Northern Magic Academy (map 10069001): flies the PC back to Acropolis.
pub const PREFECT_RETURN: EventDef = event_def(13000271, "Script.M10069001.S13000271", EventKind::Npc, prefect_return);

fn prefect_return(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let name = ctx.pc_mut(|pc| pc.name.clone())?;
        ctx.say_t(131, &format!("Lord/Lady {name}?$R;Are you heading home?$R;"), PREFECT)?;
        if ctx
            .select("Return to Acropolis?", "", &["Don't return", "Return!"])
            .await?
            != 2
        {
            return Ok(());
        }
        ctx.say_t(
            131,
            "Night flying is dangerous.$R;$RI'll accompany you$R;to Acropolis City.$R;",
            PREFECT,
        )?;
        ctx.show_effect_on(13000271, 8015)?;
        ctx.npc_change_view(13000271, 11001979)?;
        ctx.wait(1650)?;
        ctx.warp(ACROPOLIS, 130, 139)
    })
}

/// Quest texts of the garden-cleaning Prefect.
const PREFECT_TEXTS: QuestTexts = QuestTexts {
    already_has_quest: "In the next selection window$Ryou can also cancel ♪$R;",
    got_normal_quest: "Well then, I'm counting on you!$R;$RWhen the quest is successfully completed,$R;please come report it$R;to the quest counter ♪$R;",
    got_transport_quest: "Um, if the items are too heavy$R;to deliver in one go, please$R;split them into multiple deliveries ♪$R;",
    quest_completed: "Thank you for your hard work.$R;The quest is a success!$R;",
    transport: "",
    quest_canceled: "What a shame……$R;",
    quest_failed: "Failed?$R;$R……That's a shame.$R;Do your best next time!$R;",
    least_quest_point: 0,
    ..QuestTexts::DEFAULT
};

/// Prefect (13000272), Northern Magic Academy (map 10069001): garden-cleaning quest counter; trades 15 Northern
/// Magic Tickets for a Bat Headband.
pub const PREFECT_QUEST: EventDef = EventDef {
    texts: PREFECT_TEXTS,
    ..event_def(13000272, "Script.M10069001.S13000272", EventKind::Npc, prefect_quest)
};

fn prefect_quest(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(TICKET)? >= 15 {
            ctx.say_t(
                131,
                "15 Northern Magic Tickets!$R;You've worked really hard helping out!$R;$RAs thanks, please accept this.$R;",
                PREFECT,
            )?;
            let pick = match ctx
                .select(
                    "What to do?",
                    "",
                    &["Don't need it", "Bat Headband (Purple)", "Bat Headband (Black)"],
                )
                .await?
            {
                1 => return Ok(()),
                2 => Some((50030850, "Got the \"Bat Headband (Purple)\"!$R;")),
                3 => Some((50030851, "Got the \"Bat Headband (Black)\"!$R;")),
                _ => None,
            };
            if let Some((band, got)) = pick {
                // security: the tickets are re-checked after the menu and traded in one step
                if !ctx.exchange(&[(TICKET, 15)], &[(band, 1)])? {
                    return Ok(());
                }
                return ctx.say_npc_t(0, 131, got, " ");
            }
        }
        ctx.say_t(131, "Could you help with cleaning the garden?$R;", PREFECT)?;
        if ctx.select("What to do?", "", &["Decline!", "Sure!"]).await? == 2 {
            ctx.handle_quest(63).await?;
        }
        Ok(())
    })
}

/// Sakuya (13000288), Northern Magic Academy (map 10069001): scolds Baldo.
pub const SAKUYA: EventDef = event_def(13000288, "Script.M10069001.S13000288", EventKind::Npc, sakuya);

fn sakuya(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(SAKUYA_ID, 131, "Honestly~$R;You really are a handful.$R;", "Sakuya")?;
        ctx.say_t(153, "I'm really sorry!$R;", "Baldo")?;
        ctx.say_npc_t(SAKUYA_ID, 131, "Hmm~$R;Are you really reflecting?$R;", "Sakuya")?;
        ctx.say_t(
            153,
            "I am, I am!$R;$RDear god, dear buddha, dear Lady Sakuya$R;please have mercy!!!$R;",
            "Baldo",
        )?;
        ctx.show_effect_on(SAKUYA_ID, 4506)?;
        ctx.say_npc_t(
            SAKUYA_ID,
            131,
            "It can't be helped.$R;Just this once, okay!$R;$PI'll let your assignment failure$R;slide just this once,$R;but there won't be a next time!$R;",
            "Sakuya",
        )?;
        ctx.say_t(
            153,
            "Yes ma'am!!!$R;$RStill, thanks to my excellent childhood friend$R;becoming a prefect,$R;I'm saved in many ways……$R;",
            "Baldo",
        )?;
        ctx.show_effect_on(SAKUYA_ID, 4516)?;
        ctx.say_npc_t(SAKUYA_ID, 131, "Hm?$R;Did you say something?$R;", "Sakuya")?;
        ctx.say_t(153, "N-no$R;Nothing at all!!$R;", "Baldo")
    })
}

/// Second Year Boy (13000284), Northern Magic Academy (map 10069001): a skit with the First Year Boy.
pub const SECOND_YEAR_BOY: EventDef =
    event_def(13000284, "Script.M10069001.S13000284", EventKind::Npc, second_year_boy);

fn second_year_boy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { school_boys(ctx).await })
}

/// Second Year Student (13000263), Northern Magic Academy (map 10069001): hushes the PC.
pub const SECOND_YEAR_STUDENT_1: EventDef = event_def(
    13000263,
    "Script.M10069001.S13000263",
    EventKind::Npc,
    second_year_student_1,
);

fn second_year_student_1(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_t(65535, "Shh, be quiet!$R;", "Second-Year Student") })
}

/// Second Year Student (13000264), Northern Magic Academy (map 10069001): explains the cauldron.
pub const SECOND_YEAR_STUDENT_2: EventDef = event_def(
    13000264,
    "Script.M10069001.S13000264",
    EventKind::Npc,
    second_year_student_2,
);

fn second_year_student_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(
            13000263,
            65535,
            "That large cauldron is$R;for summoning the dead.$R;",
            "Second-Year Student",
        )
    })
}

/// Soulful Man (13000269), Northern Magic Academy (map 10069001): sings to his lover.
pub const SOULFUL_MAN: EventDef = event_def(
    SOULFUL_MAN_ID,
    "Script.M10069001.S13000269",
    EventKind::Npc,
    soulful_man,
);

fn soulful_man(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(Wsj::LoverVanished))? {
            return ctx.say_t(131, WHERE_DID_YOU_GO, "Soulful Man");
        }
        ctx.say_t(131, WHERE_DID_YOU_GO, "Soulful Man")?;
        ctx.say_t(
            131,
            "Above this wall, my sweetheart is there.$R;$RMy beloved my lover~~~ ♪$R;Answer my love~~~ ♪$R;",
            "Soulful Man",
        )
    })
}

// ---- Northern Magic Academy teleports ---------------------------------------------------------------------------

/// Teleport (10001744), Northern Magic Academy (map 10069001): warps to 119,185.
pub const TELEPORT_10001744: EventDef = event_def(10001744, "Script.P10001744", EventKind::Npc, teleport_10001744);

fn teleport_10001744(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.warp(ACADEMY, 119, 185) })
}

/// Teleport (10001745), Northern Magic Academy (map 10069001): warps to 129,155.
pub const TELEPORT_10001745: EventDef = event_def(10001745, "Script.P10001745", EventKind::Npc, teleport_10001745);

fn teleport_10001745(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.warp(ACADEMY, 129, 155) })
}

/// Teleport (10001746), Northern Magic Academy (map 10069001): warps to 125,163.
pub const TELEPORT_10001746: EventDef = event_def(10001746, "Script.P10001746", EventKind::Npc, teleport_10001746);

fn teleport_10001746(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.warp(ACADEMY, 125, 163) })
}

/// Teleport (10001747), Northern Magic Academy (map 10069001): warps to 88,161.
pub const TELEPORT_10001747: EventDef = event_def(10001747, "Script.P10001747", EventKind::Npc, teleport_10001747);

fn teleport_10001747(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.warp(ACADEMY, 88, 161) })
}

/// Teleport (10001748), Northern Magic Academy (map 10069001): warps to 98,171.
pub const TELEPORT_10001748: EventDef = event_def(10001748, "Script.P10001748", EventKind::Npc, teleport_10001748);

fn teleport_10001748(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.warp(ACADEMY, 98, 171) })
}

/// Teleport (10001749), Northern Magic Academy (map 10069001): warps into the ritual plaza until the ceremony is
/// over.
pub const TELEPORT_10001749: EventDef = event_def(10001749, "Script.P10001749", EventKind::Npc, teleport_10001749);

fn teleport_10001749(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(Wsj::GotNecklace))? {
            return ctx.say_npc_t(0, 0, CEREMONY_OVER, "");
        }
        ctx.warp(ACADEMY, 127, 118)
    })
}

/// Teleport (10001750), Northern Magic Academy (map 10069001): warps to 119,144.
pub const TELEPORT_10001750: EventDef = event_def(10001750, "Script.P10001750", EventKind::Npc, teleport_10001750);

fn teleport_10001750(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.warp(ACADEMY, 119, 144) })
}

/// Third Year Girl (13000285), Northern Magic Academy (map 10069001): explains the ritual costumes.
pub const THIRD_YEAR_GIRL: EventDef =
    event_def(13000285, "Script.M10069001.S13000285", EventKind::Npc, third_year_girl);

fn third_year_girl(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "During the Samhain Festival period,$R;the committee members involved in the ritual$R;wear ritual costumes.$R;$PThe kids wearing things other than uniforms$R;are all involved in the ritual$R;in some way.$R;$PI participated in the ritual last year too,$R;but it was a little scary.$R;",
            "Third-Year Girl",
        )
    })
}

/// Time-Knowing Fortune Teller Remia (13000258), Northern Magic Academy (map 10069001): concentrates on the
/// ritual.
pub const REMIA_NPC: EventDef = event_def(REMIA_ID, "Script.M10069001.S13000258", EventKind::Npc, remia);

fn remia(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_npc_t(0, 131, "She seems to be concentrating……$R;", " ") })
}

/// Troubled Prefect (13000286), Northern Magic Academy (map 10069001): asks for confession advice.
pub const TROUBLED_PREFECT: EventDef =
    event_def(13000286, "Script.M10069001.S13000286", EventKind::Npc, troubled_prefect);

fn troubled_prefect(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        const T: &str = "Troubled Prefect";
        ctx.say_t(
            112,
            "……Sigh.$R;$RI'm thinking of confessing$R;at the end of the Samhain Festival,$R;but I can't muster up the courage.$R;",
            T,
        )?;
        if ctx.select("What to do?", "", &["Do nothing", "Cheer him on"]).await? != 2 {
            return Ok(());
        }
        ctx.say_npc_t(
            0,
            131,
            "It'll be fine!$R;If you just convey your feelings normally,$R;things will surely go well!!$R;",
            " ",
        )?;
        ctx.say_t(
            112,
            "……Normally, huh.$R;$P……$R;$PHmm.$R;I still feel like it's impossible.$R;$PThinking normally,$R;asking someone to play with me using a whip$R;would surely get rejected……$R;",
            T,
        )?;
        ctx.say_npc_t(
            0,
            131,
            "………$R;$P……$R;$P…$R;$P……Ah, eh, yeah.$R;$RPeople have$R;all sorts of hobbies, don't they?$R;",
            " ",
        )?;
        ctx.say_t(
            112,
            "Maybe I should just go with$R;\"Step on me with over-knee socks ♪\"$R;instead?$R;",
            T,
        )?;
        ctx.show_effect(4508)?;
        ctx.say_npc_t(0, 131, "……$R;", " ")
    })
}

/// Unpopular Zombie (13000267), Northern Magic Academy (map 10069001): a ghost that passes on after holding hands.
pub const UNPOPULAR_ZOMBIE: EventDef =
    event_def(13000267, "Script.M10069001.S13000267", EventKind::Npc, unpopular_zombie);

fn unpopular_zombie(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "I~ just want to hold hands$R;with a girl just once~$R;",
            "Unpopular Zombie",
        )?;
        if ctx.select("What to do?", "", &["Eh……!?", "Hold hands"]).await? != 2 {
            return Ok(());
        }
        ctx.say_npc_t(
            0,
            131,
            "Splat!$R;$PSome strange liquid$R;got stuck all over my hand……$R;",
            " ",
        )?;
        ctx.say_t(
            131,
            "You're so kind……$R;$RThank you, thank you.$R;Now I can finally pass on~$R;",
            "Unpopular Zombie",
        )?;
        ctx.wait(330)?;
        ctx.show_effect_on(13000267, 4011)?;
        ctx.wait(1980)?;
        ctx.play_sound(2040, false, 100, 50)?;
        ctx.npc_hide(13000267)?;
        ctx.say_npc_t(0, 131, PASSED_ON_HE, " ")
    })
}

// ---- Headquarters Chamber (50000000) ---------------------------------------------------------------------------

/// Magic Guild Dropout Boy (13000012), Headquarters Chamber (map 50000000): the broom quest start; sends the PC
/// to map 10067000, or back to Acropolis once the broom quest is underway.
pub const DROPOUT_BOY: EventDef = event_def(13000012, "Script.M50000000.S13000012", EventKind::Npc, dropout_boy);

fn dropout_boy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        const T: &str = "Magic Guild Dropout Boy";
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(Wsj::BroomQuest))? {
            ctx.say_t(112, "Aww…$R;I finally made a friend.$R;That's mean, Master……$R;", T)?;
            ctx.pc_mut(|pc| {
                pc.c_mask.set_flag(Wsj::GotBroom, true);
                pc.c_mask.set_flag(Wsj::BroomQuest, false);
            })?;
            return ctx.warp(ACROPOLIS, 130, 139);
        }
        ctx.say_t(
            131,
            "Huh?$R;$RThis isn't a tea house.$R;$PThis place, I'm sure it's…$R;the Magic Guild Main Temple!$R;How strange!$R;$RWhy is this, why is this~!?$R;",
            T,
        )?;
        ctx.say_npc_t(0, 131, "Now then, Henpiko.$R;", " ")?;
        ctx.say_t(131, "Whoa……Master.$R;", T)?;
        ctx.say_npc_t(
            0,
            131,
            "You skipped cleaning duty again, didn't you.$R;Reflect on it for a while there!$R;",
            " ",
        )?;
        ctx.show_effect_on(13000012, 8013)?;
        ctx.play_sound(2430, false, 100, 50)?;
        ctx.say_t(374, "Ouch!$R;", T)?;
        ctx.say_t(
            131,
            "Wait……no way.$R;Master, my friend is here too!$R;Hey, are you listening!$R;$RHey~!!$R;$P……No response!$R;$PAh, sorry.$R;I dragged you into this somehow.$R;$RThat just now, that's my Master,$R;but for his age, his blood rises easily$R;and he's the type who can't see his surroundings.$R;$PCan I get out with my magic……$R;$RHere we go!$R;Here we go!$R;Heeeeere we go!$R;$P……$R;$PTch, he put up a barrier!$R;If only I could send you away$R;with just dark love……$R;$RHeeeeeeere we go!$R;",
            T,
        )?;
        ctx.pc_mut(|pc| {
            pc.c_mask.set_flag(Wsj::Started, true);
            pc.c_mask.set_flag(Wsj::BroomQuest, true);
        })?;
        ctx.show_effect(4011)?;
        ctx.wait(1980)?;
        ctx.warp(10067000, 36, 32)
    })
}

pub static EVENTS: &[EventDef] = &[
    FIRST_YEAR_BOY,
    FORGOTTEN_KING,
    GEORGES_NPC,
    HENPIKO_GUIDE,
    HENPIKO_RITUAL,
    JESTER,
    KYRBIS,
    BELOVED_LOVER,
    PRAYING_WITCH_1,
    PRAYING_WITCH_2,
    PRAYING_WITCH_3,
    PREFECT_EXIT,
    PREFECT_RETURN,
    PREFECT_QUEST,
    SAKUYA,
    SECOND_YEAR_BOY,
    SECOND_YEAR_STUDENT_1,
    SECOND_YEAR_STUDENT_2,
    SOULFUL_MAN,
    TELEPORT_10001744,
    TELEPORT_10001745,
    TELEPORT_10001746,
    TELEPORT_10001747,
    TELEPORT_10001748,
    TELEPORT_10001749,
    TELEPORT_10001750,
    THIRD_YEAR_GIRL,
    REMIA_NPC,
    TROUBLED_PREFECT,
    UNPOPULAR_ZOMBIE,
    DROPOUT_BOY,
];
