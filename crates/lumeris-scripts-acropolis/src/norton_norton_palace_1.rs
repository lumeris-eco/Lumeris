//! Norton palace and promenade: Yepde's treasure box, the palace hall guards and the outfit quest counter, and the
//! Northern Promenade townsfolk, monks, the EX card exchange, the recycle device and the revival warrior.

use std::sync::OnceLock;

use futures::future::BoxFuture;
use lumeris_db::actor::ActorPc;
use lumeris_db::global::{PcGender, PcJob};
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, QuestTexts, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::{NDFlags, Wsj};

use crate::aion_city_aion_city_upper_1::RECYCLE_DEVICE as RECYCLE;

/// An event whose NPC has nothing to say: the click only ends the dialog.
fn nothing(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

// ---- Treasury: Yepde's Treasure Box (12001115) --------------------------------------------------------------------

const YEPDE_BOX: u32 = 12001115;
const QUEENS_KEY: u32 = 10022600;
const RESURRECTION_POTION: u32 = 10000604;

/// Yepde's Treasure Box (12001115), Treasury (map 20013002): opens with the Queen's Key for a Resurrection Potion
/// the first time, then for a job outfit piece.
pub const YEPDE_TREASURE_BOX: EventDef = event_def(
    YEPDE_BOX,
    "Script.M20013002.S12001115",
    EventKind::Npc,
    yepde_treasure_box,
);

fn yepde_treasure_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(QUEENS_KEY)? < 1 {
            return ctx.say(255, "The treasure chest is locked$R;");
        }
        if ctx
            .select(
                "Open Tipperet's treasure chest?",
                "",
                &["Do Nothing", "Use Queen's Key"],
            )
            .await?
            != 2
        {
            return Ok(());
        }
        if !ctx.check_inventory(RESURRECTION_POTION, 1)? {
            return ctx.say(255, "Your inventory is full!$R;");
        }
        let (first, gender, job) = ctx.pc_mut(|pc| {
            (
                !pc.c_mask.test_flag(NDFlags::FirstJobOutfit),
                pc.gender,
                pc.job_basic(),
            )
        })?;
        if first {
            if open_box(ctx, RESURRECTION_POTION, "Got 'Resurrection Potion'$R;")? {
                ctx.pc_mut(|pc| pc.c_mask.set_flag(NDFlags::FirstJobOutfit, true))?;
            }
            return Ok(());
        }
        let reward = if gender == PcGender::Female {
            match job {
                PcJob::SHAMAN => Some((50014752, "Got 'Indigo Shrine Maiden Hakama (Loose)'$R;")),
                PcJob::TATARABE => Some((50014850, "Got 'Female Artisan Pants'$R;")),
                PcJob::FARMASIST => Some((50014950, "Got 'Infirmary Shorts'$R;")),
                PcJob::ARCHER => Some((50072252, "Got 'Dragon Horn Quiver (Pink)'$R;")),
                _ => None,
            }
        } else {
            match job {
                PcJob::ARCHER => Some((50072251, "Got 'Dragon Horn Quiver (Black)'$R;")),
                PcJob::TATARABE => Some((50015350, "Got 'Artisan Pants'$R;")),
                PcJob::FARMASIST => Some((50015450, "Got 'Genius Doctor Shorts'$R;")),
                PcJob::RANGER => Some((50015050, "Got 'Mountaineer Shorts'$R;")),
                PcJob::MERCHANT => Some((50015150, "Got 'Bazaar Shorts'$R;")),
                _ => None,
            }
        };
        match reward {
            Some((item, got)) => open_box(ctx, item, got).map(|_| ()),
            None => {
                ctx.play_sound(2041, false, 100, 50)?;
                ctx.say(255, "Wrong key$R;")
            }
        }
    })
}

/// Trades the Queen's Key for `item`; false when the key is gone or the item does not fit.
fn open_box(ctx: &mut ScriptCtx, item: u32, got: &str) -> Result<bool, ScriptError> {
    ctx.play_sound(2420, false, 100, 50)?;
    ctx.npc_motion(YEPDE_BOX, 112)?;
    // security: the key and the reward change hands in one step after the menu, so a key dropped during the menu
    // opens nothing
    if !ctx.exchange(&[(QUEENS_KEY, 1)], &[(item, 1)])? {
        return Ok(false);
    }
    ctx.say(255, got)?;
    Ok(true)
}

// ---- Northern Palace Hall: guards ---------------------------------------------------------------------------------

/// Female Guard (11000230), Northern Palace Hall (map 30160000): warns about the Queen's reception room.
pub const FEMALE_GUARD_1: EventDef = event_def(
    11000230,
    "Script.M30160000.S11000230",
    EventKind::Npc,
    female_guard_1,
);

fn female_guard_1(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(
            131,
            "Ahead is the Queen's reception room$R;Be careful! Do not be rude to Her Majesty$R;",
        )
    })
}

/// Female Guard (11000241), Northern Palace Hall (map 30160000): praises Her Majesty.
pub const FEMALE_GUARD_2: EventDef = event_def(
    11000241,
    "Script.M30160000.S11000241",
    EventKind::Npc,
    female_guard_2,
);

fn female_guard_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(
            131,
            "Her Majesty is great,$R;$Rto protect Her Majesty,$R;we put our lives aside$R;",
        )
    })
}

/// Female Guard (11000242), Northern Palace Hall (map 30160000): cheers for the Queen.
pub const FEMALE_GUARD_3: EventDef = event_def(
    11000242,
    "Script.M30160000.S11000242",
    EventKind::Npc,
    female_guard_3,
);

fn female_guard_3(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(
            131,
            "We exist to protect Her Majesty$R;$RLong live the Queen!$R;",
        )
    })
}

/// Female Guard (11000243), Northern Palace Hall (map 30160000): blocks the way, or on the job outfit quest offers
/// the quest counter and the way to the treasury.
pub const FEMALE_GUARD_4: EventDef = EventDef {
    texts: QuestTexts {
        not_enough_quest_point: "Her Majesty's request requires$R;3 quest points$R;$RIt's an important matter$R;Please take it seriously$R;",
        least_quest_point: 3,
        quest_failed: "...$R;$RHer Majesty is generous$R;she will surely forgive you$R;",
        already_has_quest: "How's the quest going?$R;",
        got_normal_quest: "Then I'm counting on you$R;$RCome back when the quest is done;",
        quest_completed: "Congratulations on succeeding$R;Please accept your reward$R;",
        quest_canceled: "...What a shame$R;",
        ..QuestTexts::DEFAULT
    },
    ..event_def(
        11000243,
        "Script.M30160000.S11000243",
        EventKind::Npc,
        female_guard_4,
    )
};

fn female_guard_4(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(NDFlags::JobOutfitQuest))? {
            return job_outfit_quest(ctx).await;
        }
        ctx.say(131, "...$R;From here on, entry is forbidden$R;")
    })
}

/// The job outfit quest menu: the quest counter or the way to the treasury.
async fn job_outfit_quest(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say(
        131,
        "I heard from Her Majesty$R;What would you like to do?$R;",
    )?;
    match ctx
        .select(
            "What now?",
            "",
            &["Quest Counter", "Treasure Vault", "Do Nothing"],
        )
        .await?
    {
        1 => {
            ctx.say(131, "This is a request from the Underground Royal Magic Research Institute$R;$RWhat we need is$R;a highly capable adventurer$R;$RDetails of the request:$R;$PSubdue the Mini Rabbits$R;Yesterday during an experiment, the mini rabbits escaped,$R;and seem to have gone to the cave in the north.$R;$RAt their current breeding rate, they'll be a problem$R;Hurry and take care of them$R;$P...Mini Rabbits?$R;Sounds easy$R;but they may not be ordinary mini rabbits$R;$PSo what now?$R;")?;
            if ctx
                .select("What now?", "", &["Accept the request", "Decline"])
                .await?
                == 1
            {
                ctx.handle_quest(26).await?;
            }
            Ok(())
        }
        2 => {
            ctx.say(131, "Then please follow me$R;")?;
            ctx.warp(20013002, 63, 60)
        }
        _ => Ok(()),
    }
}

/// Guard (11000229), Northern Palace Hall (map 30160000): warns about the Queen's reception room.
pub const GUARD_1: EventDef = event_def(
    11000229,
    "Script.M30160000.S11000229",
    EventKind::Npc,
    guard_1,
);

fn guard_1(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(
            131,
            "This is the Queen's reception room$R;Be careful! Do not be rude to Her Majesty$R;",
        )
    })
}

/// Guard (11000238), Northern Palace Hall (map 30160000): swears loyalty to the Queen.
pub const GUARD_2: EventDef = event_def(
    11000238,
    "Script.M30160000.S11000238",
    EventKind::Npc,
    guard_2,
);

fn guard_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "We, the Norton Royal Guards, swear$R;eternal loyalty to Her Majesty,$R;we are proud knights$R;")
    })
}

/// Guard (11000239), Northern Palace Hall (map 30160000): only the reception room is open.
pub const GUARD_3: EventDef = event_def(
    11000239,
    "Script.M30160000.S11000239",
    EventKind::Npc,
    guard_3,
);

fn guard_3(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(
            131,
            "Only Her Majesty's reception room is open to us$R;$ROther areas are off-limits$R;",
        )
    })
}

/// Guard (11000240), Northern Palace Hall (map 30160000): protecting the Queen is an honor.
pub const GUARD_4: EventDef = event_def(
    11000240,
    "Script.M30160000.S11000240",
    EventKind::Npc,
    guard_4,
);

fn guard_4(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(
            131,
            "...$R;$RProtecting Her Majesty is our honor,$R;and our happiness$R;",
        )
    })
}

// ---- Northern Promenade: Baby (11000210) --------------------------------------------------------------------------

const PROMENADE_MAP: u32 = 10065000;
const SWEETHEART: u32 = 11000211;
const BABY_TITLE: &str = "The boy is telling stories he knows";
const BABY_TOPICS: [&str; 7] = [
    "About this bridge",
    "About the city gate",
    "About the Fountain of Light",
    "About the Rose Crest",
    "About the castle",
    "Magic Guild Headquarters",
    "That's enough for now",
];

/// Baby (11000210), Northern Promenade (map 10065000): Halloween advice, then stories about Norton City.
pub const BABY: EventDef = event_def(11000210, "Script.M10065000.S11000210", EventKind::Npc, baby);

fn baby(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(Wsj::TalkedToShopClerk))? {
            baby_halloween(ctx)?;
        }
        ctx.say(131, "What a pretty street...$R;")?;
        ctx.say(131, "Right?$R;I want to walk this street with you$R;")?;
        loop {
            let text = match ctx.select(BABY_TITLE, "", &BABY_TOPICS).await? {
                7 => return Ok(()),
                1 => {
                    "This bridge is called the 'Bridge of Love'$R;$RThere's a legend that$R;two people who walk across hand in hand$R;will love each other forever$R;$PThe surroundings are lovely$R;Every Christmas and Valentine's Day,$R;lots of couples gather here$R;$RWe'll cross that bridge in a bit too$R;"
                }
                2 => {
                    "What a massive gate$R;$RIt has guarded this city through the ages$R;from blizzards and enemy attacks$R;$PThe door is exceptionally heavy,$R;human strength alone can't open it$R;$POnly Her Majesty's magic power$R;can open and close it$R;$RIt must take immense magical power, right?$R;"
                }
                3 => {
                    "You mean the sparkling fountain in front of the castle$R;$RWhat sprays out isn't water, but particles of light$R;$PIt's like the smile of a sparkling lover$R;$RToo dazzling for me$R;"
                }
                4 => {
                    "The Rose Crest is the symbol of Norton$R;Carved all over the city streets$R;$RHer Majesty seems to like it very much$R;"
                }
                5 => {
                    "This is the castle where Her Majesty lives$R;$RWhen you first see Her Majesty,$R;you'll be amazed$R;"
                }
                6 => {
                    "The kindly old gentleman$R;recently received some snacks$R;$RHe mutters incantations under his breath$R;and there are many people praying constantly$R;It feels a bit eerie$R;"
                }
                _ => continue,
            };
            ctx.say(131, text)?;
        }
    })
}

/// The Halloween hint from the couple: marks the talk with the baby done.
fn baby_halloween(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(
        131,
        "What is it?$R;$RThere's nothing we don't know$R;about, you know.$R;",
        "Darling",
    )?;
    ctx.say_npc_t(SWEETHEART, 131, "Leave it to us!$R;", "Honey")?;
    ctx.say_t(
        131,
        "Yes, indeed.$R;$RMale monk soldiers$R;are weak to homemade cooking.$R;",
        "Darling",
    )?;
    ctx.say_npc_t(SWEETHEART, 131, "How about having the tavern make it$R;and pretending you made it yourself?$R;$RDon't worry, no one will find out!$R;(You've got to live smart!)$R;", "Honey")?;
    ctx.pc_mut(|pc| {
        pc.c_mask.set_flag(Wsj::TalkedToBaby, true);
        pc.c_mask.set_flag(Wsj::TalkedToShopClerk, false);
    })
}

/// Cool Bike (12001187), Northern Promenade (map 10065000): nothing happens.
pub const COOL_BIKE: EventDef = event_def(
    12001187,
    "Script.M10065000.S12001187",
    EventKind::Npc,
    nothing,
);

// ---- Northern Promenade: Desperate Merchant (11000792) ------------------------------------------------------------

const MERCHANT_TITLE: &str = "Talk to him?";
const MERCHANT_TOPICS: [&str; 3] = ["Why so restless?", "What's this animal?", "Don't talk"];

/// Desperate Merchant (11000792), Northern Promenade (map 10065000): tells the story of Gourdou's dragon.
pub const DESPERATE_MERCHANT: EventDef = event_def(
    11000792,
    "Script.M10065000.S11000792",
    EventKind::Npc,
    desperate_merchant,
);

fn desperate_merchant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(
            131,
            "It's terrifying. I have no idea how long I have to wait$R;",
        )?;
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(NDFlags::DesperateMerchantDone))? {
            return Ok(());
        }
        if ctx
            .select(MERCHANT_TITLE, "", &["What's wrong?", "Don't talk"])
            .await?
            != 1
        {
            return Ok(());
        }
        ctx.say(131, "You're an adventurer, right? When did you arrive here?$R Have you met the great merchant Gourdou?$R;$PGourdou has the largest trading volume$R among us in the merchants' guild$R;$P...$R;$PI see... seems you don't know him...$R;$ROh well, I have no idea how long I'll be waiting$R;")?;
        loop {
            match ctx.select(MERCHANT_TITLE, "", &MERCHANT_TOPICS).await? {
                3 => return Ok(()),
                1 => {
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(NDFlags::DesperateMerchantTalk1, true))?;
                    ctx.say(131, "It's because I'm a bit scared of taking care of this animal$R;$PGourdou left it in my care$R and went off traveling, told me to wait for his return$R;$PThis fellow is normally docile,$R but sometimes shows scary fangs$R or breathes fire$R;$RI'm worried I'll get bitten one day, or turned to charcoal$R;")?;
                }
                2 => {
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(NDFlags::DesperateMerchantTalk2, true))?;
                    ctx.say(131, "This is a 'Blazing Walking Dragon'$R;$PGourdou named it after a legendary creature$R from records of the Mechanical Age$R;")?;
                }
                _ => {}
            }
            let both = ctx.pc_mut(|pc| {
                pc.c_mask.test_flag(NDFlags::DesperateMerchantTalk1)
                    && pc.c_mask.test_flag(NDFlags::DesperateMerchantTalk2)
            })?;
            if both {
                ctx.say(
                    131,
                    "Talking with you has helped a lot$R;$RIt's a long story, want to hear it?$R;",
                )?;
                match ctx
                    .select("What now?", "", &["Listen", "Don't listen"])
                    .await?
                {
                    1 => merchant_story(ctx)?,
                    2 => ctx.say(
                        131,
                        "I see?$R;$RThat's fine, I'm the one who insisted, don't worry$R;",
                    )?,
                    _ => {}
                }
            }
        }
    })
}

/// The merchant's long story; hearing it ends his talk for good.
fn merchant_story(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(NDFlags::DesperateMerchantDone, true))?;
    ctx.say(131, "Thank you$R;$RIt happened when our guild merchants$R got into trouble in northern Norton.$R;")?;
    ctx.say(131, "Those merchants were heading to northern Norton$R to find a new trading group$R;$RAt the 'Eternal Northern Border'$R they were attacked by monsters$R;$PGourdou, me, and the Resurrection Warrior rescue team$R got the news and headed to the disaster site$R;$RFortunately we managed to rescue everyone,$R but the monsters had taken all their cargo$R;")?;
    ctx.say(131, "Among the leftover cargo,$R there were several huge eggs no one had ever seen$R;$RThe merchants said the eggs were found on the frozen ground,$R from a stratum even older than the Mechanical Age.$R;$PGourdou took an egg and produced something peach-shaped,$R said it was an excavated item or something?$R An ultrasonic injection$R;$Rinjected into that egg$R;")?;
    ctx.say(131, "A few days later, what came out of that egg$R was the 'Blazing Walking Dragon'$R;$RIt grew huge in an instant,$R reaching its current size by now.$R;$PGourdou said he'd go get the peach-thing to inject into the other eggs$R, then disappeared$R;$RGenetics, derivatives...?$R Those are the main components of Mechanical Age excavated drugs.$R I don't really know what it means either...$R;$PMaking us look after the dragon here...$R then waiting for him to return...$R is just too much$R;")?;
    ctx.say(131, "I've gone on for so long. Sorry$R;$RSo I have no choice but to wait here for Gourdou to return$R;")
}

// ---- Northern Promenade: Dreaming Hallelujah (11001984) -----------------------------------------------------------

const HALLELUJAH: u32 = 11001973;
const HALLELUJAH_TITLE: &str = "Hallelujah of Dreams";

/// Dreaming Hallelujah (11001984), Northern Promenade (map 10065000): opens EX blank Iris cards into random cards.
pub const DREAMING_HALLELUJAH: EventDef = event_def(
    11001984,
    "Script.M10065000.S11001984",
    EventKind::Npc,
    dreaming_hallelujah,
);

fn dreaming_hallelujah(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let name = ctx.pc_mut(|pc| pc.name.clone())?;
        ctx.say_npc_t(
            HALLELUJAH,
            131,
            &format!("Good day,$R;{name} m'lady.$R;Is there something you require of me?$R;"),
            HALLELUJAH_TITLE,
        )?;
        match ctx
            .select(
                "What will you do?",
                "",
                &["Nothing in particular", "Exchange EX Cards", "Who are you?"],
            )
            .await?
        {
            1 => ctx.say_npc_t(HALLELUJAH, 131, "Very well then.$R;", HALLELUJAH_TITLE),
            2 => {
                let opts = ["EX Blank Iris Card x5", "EX Blank Iris Card x10", "Cancel"];
                let (card, draws) = match ctx
                    .select("Which would you like to exchange?", "", &opts)
                    .await?
                {
                    1 => (16003300, 5),
                    2 => (16003310, 10),
                    _ => return Ok(()),
                };
                if ctx.count_item(card)? < 1 {
                    return Ok(());
                }
                ctx.say_npc_t(
                    HALLELUJAH,
                    131,
                    "Then, with my right hand or my left,$R;in which shall I pour my feelings?$R;Or perhaps it would be better$R;to use both hands?$R;",
                    HALLELUJAH_TITLE,
                )?;
                let hands = ["Right hand", "Left hand", "Both hands", "Cancel after all"];
                if ctx.select("Which hand will you use?", "", &hands).await? == 4 {
                    return Ok(());
                }
                // security: the card is taken after the menu and before the draws, so a card dropped during the menu
                // ends the talk without a reward
                ctx.take_item(card, 1)?;
                for _ in 0..draws {
                    ctx.give_random_treasure("Iris2")?;
                }
                Ok(())
            }
            _ => Ok(()),
        }
    })
}

// ---- Northern Promenade: monks and guards -------------------------------------------------------------------------

/// Female Monk (11000236), Northern Promenade (map 10065000): guards the female monk headquarters.
pub const FEMALE_MONK_1: EventDef = event_def(
    11000236,
    "Script.M10065000.S11000236",
    EventKind::Npc,
    female_monk_1,
);

fn female_monk_1(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.gender)? == PcGender::Male {
            return ctx.say(
                131,
                "This is the Norton Kingdom Army$R;Female Monk Headquarters$R;$RWelcome$R;",
            );
        }
        ctx.say(131, "This is the Norton Kingdom Army$R;Female Monk Headquarters$R;$RGentlemen, please leave$R;")
    })
}

/// Female Monk (11000244), Northern Promenade (map 10065000): town guide with arrows to the palace and the Magic
/// Guild.
pub const FEMALE_MONK_2: EventDef = event_def(
    11000244,
    "Script.M10065000.S11000244",
    EventKind::Npc,
    female_monk_2,
);

fn female_monk_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.navigate_cancel()?;
        ctx.say(
            131,
            "Welcome$R;$RThis is the magic city 'Norton City',$R;ruled by Her Majesty the Queen$R;",
        )?;
        let opts = [
            "Palace",
            "Magic Guild Headquarters",
            "Merchant District",
            "Citizens' Street",
            "No thanks",
        ];
        match ctx.select("Need a guide?", "", &opts).await? {
            1 => {
                ctx.say(131, "Her Majesty's residence, the palace, is at$R;the very end of this seaside promenade$R;the gleaming white, beautiful palace$R;$RFollow the arrow$R;")?;
                ctx.navigate(51, 20)
            }
            2 => {
                ctx.say(131, "The Magic Guild Headquarters is a$R;luxurious building decorated in deep blue and gold$R;It has 4 entrances, all of which can be used$R;$RFollow the arrow$R;")?;
                ctx.navigate(42, 77)
            }
            3 => ctx.say(131, "The merchant district is$R;the streets around the big staircase ahead$R;Weapon shops, gem shops, and many other$R;shops are lined up$R;$RYou shouldn't need an arrow for that, right?$R;"),
            4 => ctx.say(131, "Aside from the 'Norton Natives',$R;if you're not a born-and-raised$R;Norton citizen, you can't get in$R;"),
            _ => Ok(()),
        }
    })
}

/// Female Monk (11000902), Northern Promenade (map 10065000): recruits for the ruins investigation team.
pub const FEMALE_MONK_3: EventDef = event_def(
    11000902,
    "Script.M10065000.S11000902",
    EventKind::Npc,
    female_monk_3,
);

fn female_monk_3(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (fame, joined) = ctx.pc_mut(|pc| {
            (
                pc.fame(),
                pc.c_mask.test_flag(NDFlags::AgreedToHelp)
                    && pc.c_mask.test_flag(NDFlags::HeardRuins),
            )
        })?;
        if fame < 10 {
            return ctx.say(131, "To investigate recently discovered ruins,$R;Norton is recruiting an investigation team$R;$RFor you, this matter would be a bit difficult$R;$PIf you want to join the team,$R;come back after building up your strength.$R;");
        }
        if joined {
            return ctx.say(131, "The investigation will take a long time$R;During that period this place will be open,$R;please assist us with the investigation.$R;");
        }
        ctx.say(131, "Norton is recruiting an investigation team$R;to explore recently discovered ruins$R;$RIf you don't fear danger,$R;please join us.$R;")?;
        if ctx.select("Join?", "", &["Don't join", "Ruins?"]).await? != 2 {
            return Ok(());
        }
        ctx.pc_mut(|pc| pc.c_mask.set_flag(NDFlags::HeardRuins, true))?;
        ctx.say(131, "These are massive ruins$R;Various countries are competing to investigate them,$R;and several investigation teams$R;are already exploring inside$R;$PWe weren't keen on it,$R;but we've been assigned to investigate alongside the men$R;If you're interested, join our team and assist us$R;")?;
        if ctx.select("What now?", "", &["Assist", "Refuse"]).await? == 1 {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(NDFlags::AgreedToHelp, true))?;
            ctx.say(131, "Once you're prepared, come to this room$R;I'll use a teleportation spell$R;$Rto send you to the ruins entrance.$R;")?;
        }
        Ok(())
    })
}

/// Fiery Dragu (11000791), Northern Promenade (map 10065000): silent.
pub const FIERY_DRAGU: EventDef = event_def(
    11000791,
    "Script.M10065000.S11000791",
    EventKind::Npc,
    fiery_dragu,
);

fn fiery_dragu(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "…$R;") })
}

/// Male Warrior Monk (20010031), Northern Promenade (map 10065000): blocks the way.
pub const MALE_WARRIOR_MONK: EventDef = event_def(
    20010031,
    "Script.M10065000.S20010031",
    EventKind::Npc,
    male_warrior_monk,
);

fn male_warrior_monk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_t(131, "No entry beyond this point$R;", "Male Monk Soldier") })
}

/// Mercenary (11001671), Northern Promenade (map 10065000): nothing to say.
pub const MERCENARY: EventDef = event_def(
    11001671,
    "Script.M10065000.S11001671",
    EventKind::Npc,
    nothing,
);

/// Monk (11000237), Northern Promenade (map 10065000): guards the male monk headquarters.
pub const MONK_1: EventDef = event_def(
    11000237,
    "Script.M10065000.S11000237",
    EventKind::Npc,
    monk_1,
);

fn monk_1(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.gender)? == PcGender::Female {
            return ctx.say(
                131,
                "This is the Norton Kingdom Army$R;Male Monk Headquarters$R;$RWelcome$R;",
            );
        }
        ctx.say(
            131,
            "This is the Norton Kingdom Army$R;Male Monk Headquarters$R;$RLadies, please leave$R;",
        )
    })
}

/// Monk (11000245), Northern Promenade (map 10065000): sneezes fire.
pub const MONK_2: EventDef = event_def(
    11000245,
    "Script.M10065000.S11000245",
    EventKind::Npc,
    monk_2,
);

fn monk_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.show_effect(4091)?;
        ctx.play_sound(3011, false, 100, 50)?;
        ctx.say(111, "Achoo!$R;")?;
        ctx.say(131, "Ah! Sorry$R;Fire-element magic flares out with my sneeze...$R;$RHaha...$R;Standing guard at the gate is too cold, I don't like it,$R;I need to learn a heating spell quickly$R;")
    })
}

const PALACE_SIGN: &str = "This is the residence of Her Majesty the Queen$R;'Norton Palace'$R;";

/// Norton Female Monk (11000212), Northern Promenade (map 10065000): names the palace.
pub const NORTON_FEMALE_MONK: EventDef = event_def(
    11000212,
    "Script.M10065000.S11000212",
    EventKind::Npc,
    palace_sign,
);
/// Norton Monk (11000213), Northern Promenade (map 10065000): names the palace.
pub const NORTON_MONK: EventDef = event_def(
    11000213,
    "Script.M10065000.S11000213",
    EventKind::Npc,
    palace_sign,
);

fn palace_sign(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, PALACE_SIGN) })
}

// ---- Northern Promenade: Recycle Device (11003350) ----------------------------------------------------------------

/// Recycle Device (11003350), Northern Promenade (map 10065000): recycle delivery, ECO Medal exchange, the world
/// gauge and the trip to the Secret Place.
pub const RECYCLE_DEVICE: EventDef = event_def(
    11003350,
    "Script.M10065000.S11003350",
    EventKind::Npc,
    RECYCLE.on_event,
);

// ---- Northern Promenade: Revival Warrior (11000258) ---------------------------------------------------------------

/// Revival Warrior (11000258), Northern Promenade (map 10065000): sets the save point and registers a Warp Key E
/// destination.
pub const REVIVAL_WARRIOR: EventDef = event_def(
    11000258,
    "Script.M10065000.S11000258",
    EventKind::Npc,
    revival_warrior_promenade,
);

/// The warrior's save spot, drawn once per server run from x 44..=45, y 120..=121.
static WARRIOR_SPOT: OnceLock<(u8, u8)> = OnceLock::new();

fn revival_warrior_promenade(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (x, y) = match WARRIOR_SPOT.get() {
            Some(&spot) => spot,
            None => {
                let spot = (ctx.random(44, 45)? as u8, ctx.random(120, 121)? as u8);
                *WARRIOR_SPOT.get_or_init(|| spot)
            }
        };
        revival_warrior(ctx, PROMENADE_MAP, x, y).await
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
    let s: Vec<String> = list
        .iter()
        .map(|(m, x, y)| format!("{m}:{x}:{y}"))
        .collect();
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
    let (saved_here, registered) = ctx.pc_mut(|pc| {
        (
            pc.save_map == map,
            warp_key_points(pc).iter().any(|p| p.0 == map),
        )
    })?;
    let op_save = if saved_here {
        "Already saved here".to_string()
    } else {
        format!("Save here ('{new_save}')")
    };
    let op_warp = if registered {
        "Already a Warp Key E point"
    } else {
        "Register as Warp Key E point"
    };
    ctx.say_t(
        131,
        &format!("Your current save point is$R;'{old_save}'.$R;$PWhat would you like to do here at$R;'{new_save}'?$R;"),
        TITLE,
    )?;
    match ctx
        .select(
            &format!("What to do at '{new_save}'?"),
            "",
            &[&op_save, op_warp, "Nothing"],
        )
        .await?
    {
        1 if !saved_here => {
            ctx.set_home_point(map, x, y)?;
            ctx.say_t(131, &format!("Save point set to$R;'{new_save}'!$R;"), TITLE)
        }
        2 if !registered => {
            ctx.pc_mut(|pc| register_warp_key_point(pc, map, x, y))?;
            ctx.say_t(
                131,
                "Registered!$R;You can now warp here with Warp Key E.",
                TITLE,
            )
        }
        _ => Ok(()),
    }
}

pub static EVENTS: &[EventDef] = &[
    YEPDE_TREASURE_BOX,
    FEMALE_GUARD_1,
    FEMALE_GUARD_2,
    FEMALE_GUARD_3,
    FEMALE_GUARD_4,
    GUARD_1,
    GUARD_2,
    GUARD_3,
    GUARD_4,
    BABY,
    COOL_BIKE,
    DESPERATE_MERCHANT,
    DREAMING_HALLELUJAH,
    FEMALE_MONK_1,
    FEMALE_MONK_2,
    FEMALE_MONK_3,
    FIERY_DRAGU,
    MALE_WARRIOR_MONK,
    MERCENARY,
    MONK_1,
    MONK_2,
    NORTON_FEMALE_MONK,
    NORTON_MONK,
    RECYCLE_DEVICE,
    REVIVAL_WARRIOR,
];
