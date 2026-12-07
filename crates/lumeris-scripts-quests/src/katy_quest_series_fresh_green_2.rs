//! Katy quest series: the Fresh Green cardboard box and teleport point, the Momoko transfer room (Tido, Tita) and the
//! Sumireko merchant's shop (Guild Merchant, Mr. Liji, Martha) plus Martha in the commander's office.

use futures::future::BoxFuture;
use lumeris_db::global::PcJob;
use lumeris_db::item::EquipSlot;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::{Job2X_07, Neko_01, Neko_03, Neko_09};

// ---- Island of the Tower Reaching the Heavens (50063000): Cardboard Box (12002102) --------------------------------

const BOX_ID: u32 = 12002102;
const DEM_ID: u32 = 11001686;
const BLACK_CHALICE: u32 = 10002002;
const MANAS_PROTECTION: u32 = 10065200;
const RYOKU: &str = "Cat Spirit (Ryoku)";
const CAT: &str = "Cat Spirit";

/// One cat spirit pet that can wake Ryoku: the pet item, its lines (text, speaker) and Ryoku's question.
struct Sister {
    pet: u32,
    greet: (&'static str, &'static str),
    ask: &'static str,
    worry: (&'static str, &'static str),
    shock: (&'static str, &'static str),
    after: &'static [(&'static str, &'static str)],
}

const MOMOKO: &str = "Cat Spirit (Momoko)";
const AIKO: &str = "Cat Spirit (Aiko)";
const YAMABUKI: &str = "Cat Spirit (Yamabuki)";
const SUMIKO: &str = "Cat Spirit (Sumiko)";
const AKANE: &str = "Cat Spirit (Akane)";
const KYOUKO: &str = "Cat Spirit (Kyouko)";
const SORA: &str = "Cat Spirit (Sora)";
const KURUMI: &str = "Cat Spirit (Kurumi)";
const WAKANA: &str = "Cat Spirit (Wakana)";

const SISTERS: [Sister; 8] = [
    Sister {
        pet: 10017900,
        greet: ("Ryoku-chan!!!$R;$RThank goodness~~~~!!!!$R;How are you, does anywhere hurt?$R;", MOMOKO),
        ask: "......Momoko, sister?$R;$P......why is Momoko-neesan here?$R;",
        worry: ("Ryoku-chan, you were about to disappear!$R;Geez, I was so worried!$R;", MOMOKO),
        shock: ("Eh, Ryoku-chan, Battleship Island!?$R;", MOMOKO),
        after: &[("Ryoku-chan, Ryoku-chan!?$R;$P......$R;$P......it's okay. She just seems to be sleeping.$R;", MOMOKO)],
    },
    Sister {
        pet: 10017903,
        greet: ("Ryoku-neesama!!!$R;$RThank goodness~~~~!!!!$R;How are you feeling?$R;", AIKO),
        ask: "......Aiko?$R;$P......why is Aiko here?$R;",
        worry: ("Ryoku-neesama, you were about to disappear!$R;Truly, I was so worried......$R;", AIKO),
        shock: ("Eh, Ryoku-neesama, Battleship Island!?$R;", AIKO),
        after: &[(
            "Ryoku-neesama, Ryoku-neesama!?$R;$P......$R;$P......it's alright. She seems to have just fallen asleep.$R;",
            AIKO,
        )],
    },
    Sister {
        pet: 10017905,
        greet: ("Ryoku-neesama!!!$R;$RThank goodness~~~~!!!!$R;How're ya, ya not in pain are ya?$R;", YAMABUKI),
        ask: "......Yamabuki?$R;$P......why is Yamabuki here?$R;",
        worry: ("Ryoku-neechan, ya were almost dyin'!$R;So, I was just so worried......$R;", YAMABUKI),
        shock: ("Eh, Ryoku-neechan, Battleship Island!?$R;", YAMABUKI),
        after: &[(
            "Neechan, Ryoku-neechan!?$R;$P......$R;$P......it's alright. Looks like she just fell asleep.$R;",
            YAMABUKI,
        )],
    },
    Sister {
        pet: 10017906,
        greet: ("Ryoku!!!$R;$RThank goodness~~~~!!!!$R;How are you, does anywhere hurt?$R;", SUMIKO),
        ask: "......Sumiko, sister?$R;$P......why is Sumiko-neesan here?$R;",
        worry: ("Ryoku, you were about to disappear!?$R;Geez, truly thank goodness......!$R;", SUMIKO),
        shock: ("Eh, Ryoku, Battleship Island!?$R;", SUMIKO),
        after: &[("Ryoku, Ryoku!?$R;$P......$R;$P......it's alright. Seems she just fell asleep.$R;", SUMIKO)],
    },
    Sister {
        pet: 10017907,
        greet: ("Ryoku-neesan!$R;$RThank goodness......$R;It's okay now......neesan!!$R;", AKANE),
        ask: "......Akane?$R;$P......why is Akane here?$R;",
        worry: ("Ryoku-neesan, you were almost dying!$R;So, I was so worried......$R;", AKANE),
        shock: ("Eh, Ryoku-neesan, Battleship Island!?$R;", AKANE),
        after: &[(
            "Neesan, Ryoku-neesan!?$R;$P......$R;$P......it's alright. Seems she just fell asleep.$R;$P\u{3000}Geez, neesan, you......idiot!$R:$PDon't scare me like that......$R:",
            AKANE,
        )],
    },
    Sister {
        pet: 10017908,
        greet: ("Ryoku-oneechan!$R;$RThank goodness......$R;I was so worried!$R;", KYOUKO),
        ask: "......Kyouko?$R;$P......why is Kyouko here?$R;",
        worry: ("Ryoku-oneechan, you collapsed...!$R;So...I was worried......$R;", KYOUKO),
        shock: ("Eh, Ryoku-oneechan, Battleship Island!?$R;", KYOUKO),
        after: &[("Oneechan, Ryoku-oneechan!?$R;$P......$R;$P......it's okay. She seems to be sleeping.$R;", KYOUKO)],
    },
    Sister {
        pet: 10017910,
        greet: ("Thank goodness......$R;How are you, anywhere hurting?$R;", SORA),
        ask: "......Sora-neesan?$R;$P......why is Sora-neesan here?$R;",
        worry: ("You were about to disappear, you know!$R;Don't worry, I'll always be by your side......$R;", SORA),
        shock: ("Hey, Ryoku, Battleship Island!?$R;", SORA),
        after: &[(
            "Ryoku, Ryoku, hey!?$R;$P......$R;$P......what, she just fell asleep.$R;$PYou scared me......$R:",
            SORA,
        )],
    },
    Sister {
        pet: 10017912,
        greet: ("Midori-oneesan!!!$R;Thank goodness......$R;How are you? Does it hurt?$R:", KURUMI),
        ask: "Kurumi, and Wakana?$R;$P......why are you two here?$R;",
        worry: ("Mm......Ryoku-oneechan$R;you were almost.$R;going to disappear, you know.$R:", WAKANA),
        shock: ("Eh, Ryoku-oneesan, Battleship Island!?$R;", KURUMI),
        after: &[
            ("Waaah!!!$R;$PWe finally met, oneesan!$R;$PHic...hic......!!!$R;", KURUMI),
            ("Kurumi-chan......$R:Oneechan, she seems to be sleeping.$R:She's okay......right?$R:", WAKANA),
            ("Ah, ahhhhh......$R:It's true......?$R:", KURUMI),
        ],
    },
];

/// The cat spirit pet the PC wears, when it is one of [`SISTERS`].
fn worn_sister(ctx: &mut ScriptCtx) -> Result<Option<&'static Sister>, lumeris_map_core::script::ScriptError> {
    let pet = ctx.pc_mut(|pc| pc.inventory.equipment(EquipSlot::Pet).map(|i| i.id))?;
    Ok(SISTERS.iter().find(|s| Some(s.pet) == pet))
}

/// Cardboard Box (12002102), Island of the Tower Reaching the Heavens (map 50063000): the DEM meeting, then the
/// Black Chalice wakes Ryoku and gives Mana's Protection.
pub const CARDBOARD_BOX: EventDef =
    event_def(BOX_ID, "Script.M50063000.S12002102", EventKind::Npc, cardboard_box);

fn cardboard_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(Neko_09::GoToBattleshipIsland))? {
            return ctx.say_npc_t(0, 131, "There's no sign of the Cat Spirit......$R;", " ");
        }
        if worn_sister(ctx)?.is_some() {
            return box_talk(ctx).await;
        }
        Ok(())
    })
}

async fn box_talk(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.pc_mut(|pc| pc.c_mask.test_flag(Neko_09::DemVanished))? && ctx.count_item(BLACK_CHALICE)? > 0 {
        if ctx.select("Use the Black Chalice?", "", &["No", "Yes"]).await? != 2 {
            return Ok(());
        }
        // security: the quest state, the worn pet and the chalice are checked again after the menu, so the chalice
        // is never taken without the reward
        let done = ctx.pc_mut(|pc| pc.c_mask.test_flag(Neko_09::GoToBattleshipIsland))?;
        let Some(sister) = worn_sister(ctx)? else { return Ok(()) };
        if done || ctx.count_item(BLACK_CHALICE)? < 1 {
            return Ok(());
        }
        ctx.show_effect(5019)?;
        ctx.wait(2970)?;
        ctx.show_effect_on(BOX_ID, 4145)?;
        ctx.wait(990)?;
        ctx.show_effect_on(BOX_ID, 4145)?;
        ctx.wait(990)?;
        ctx.show_effect_on(BOX_ID, 4145)?;
        ctx.wait(1980)?;
        ctx.show_effect_on(BOX_ID, 5013)?;
        ctx.wait(660)?;
        ctx.take_item(BLACK_CHALICE, 1)?;

        ctx.npc_change_view(BOX_ID, 11001687)?;
        ctx.wait(1980)?;
        ctx.say_t(131, "......mm......Master,......morning?$R;", RYOKU)?;
        ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_09::GoToBattleshipIsland, true))?;

        ctx.say_npc_t(0, 131, sister.greet.0, sister.greet.1)?;
        ctx.say_t(131, sister.ask, RYOKU)?;
        ctx.say_npc_t(0, 131, sister.worry.0, sister.worry.1)?;
        ctx.say_t(
            131,
            "......ah, I......$R;$P......$R;$PPlease......there's something I want to confirm.$R;$PTake me to......Battleship Island.$R;",
            RYOKU,
        )?;
        ctx.say_npc_t(0, 131, sister.shock.0, sister.shock.1)?;
        ctx.say_t(131, "Below......the cliff......it should be there......$R;", RYOKU)?;
        ctx.show_effect_on(BOX_ID, 5015)?;
        ctx.show_effect(5013)?;
        ctx.wait(330)?;

        ctx.npc_change_view(BOX_ID, 12002101)?;
        ctx.wait(1980)?;

        ctx.say_npc_t(0, 131, "It seems something has dwelled in the green bandana......$R;", " ")?;
        for &(text, speaker) in sister.after {
            ctx.say_npc_t(0, 131, text, speaker)?;
        }
        ctx.show_effect_on(BOX_ID, 5016)?;

        ctx.say_npc_t(0, 131, "Something fell where Ryoku was......$R;", " ")?;
        ctx.play_sound(2040, false, 100, 50)?;
        ctx.give_item(MANAS_PROTECTION, 1, 0, 0)?;
        return ctx.say_npc_t(0, 131, "Obtained 'Mana's Protection'.$R;", " ");
    }
    ctx.say_npc_t(0, 131, "Mrowr!?$R;", CAT)?;

    ctx.say_npc_t(0, 131, "(That's......a DEM race!?)$R;", " ")?;
    ctx.wait(1980)?;

    ctx.say_npc_t(DEM_ID, 65535, "......$R;$PKamio......Jiro?$R;", "")?;
    ctx.say_npc_t(0, 131, "Fnyaaa!!!$R;", CAT)?;
    ctx.say_npc_t(DEM_ID, 65535, "......$R;$PYou......who?$R;", "")?;
    ctx.say_npc_t(0, 131, "Hsss, hsss!!$R;", CAT)?;
    ctx.say_npc_t(
        DEM_ID,
        65535,
        "......don't be so afraid.$R;$PI not attack.$R;$RMama not tell me to,$R;fighting...I don't want.$R;",
        "",
    )?;
    ctx.say_npc_t(0, 131, "Hsss!!!$R;", CAT)?;
    ctx.say_npc_t(DEM_ID, 65535, "More than that, I have something to ask.$R;$RA cat that was here, do you know?$R;", "")?;
    ctx.say_npc_t(0, 131, "Hsss......nya?$R;", CAT)?;
    ctx.say_npc_t(DEM_ID, 65535, "Looks like you.$R;", "")?;
    ctx.say_npc_t(0, 131, "Nya nya nyan???$R;", CAT)?;
    ctx.say_npc_t(
        DEM_ID,
        65535,
        "Before, Mama told me to$R;check on all of you$R;and when I came, I found her.$R;$RVery, very weak.$R;$PYou all,$R;no one noticed......$R;$PI was worried,$R;I came here without telling Mama.$R;",
        "",
    )?;
    ctx.say_npc_t(0, 131, "......nya nya~?$R;", CAT)?;
    ctx.say_npc_t(DEM_ID, 65535, "......did she die?$R;", "")?;
    ctx.say_npc_t(0, 131, "Nya!$PNyan nya nya nya!$R;$RNyaon, nyan nyan!$R;Nya~n, nya nya nyan nya!$R;", CAT)?;
    ctx.wait(1485)?;

    ctx.say_npc_t(DEM_ID, 65535, "......I see, she'll be saved.$R;$RThen, that's good......$R;", "")?;
    ctx.npc_motion_ex(DEM_ID, 342, false, 10)?;
    ctx.show_effect_on(DEM_ID, 8016)?;
    ctx.wait(825)?;
    ctx.show_effect_on(DEM_ID, 5045)?;
    ctx.wait(330)?;

    ctx.npc_change_view(DEM_ID, 10770000)?;

    ctx.say_npc_t(0, 131, "Nya?$R;", CAT)?;
    ctx.say_npc_t(0, 131, "The DEM has vanished......$R;", " ")?;
    ctx.wait(1980)?;

    ctx.say_npc_t(0, 131, "Nya!!$R;Nya~, nya~, nya!!!$R;", CAT)?;
    ctx.say_npc_t(0, 131, "That's right, the Black Chalice!!$R;", " ")?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_09::DemVanished, true))
}

/// Teleport Point (10000294), Island of the Tower Reaching the Heavens (map 50063000): warps to map 12058000.
pub const TELEPORT_POINT: EventDef =
    event_def(10000294, "Script.M50063000.S10000294", EventKind::Npc, teleport_point);

fn teleport_point(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.warp(12058000, 122, 236)?;
        ctx.npc_hide(11001999)
    })
}

// ---- Titania Transfer Room (30140003): Tido (11000597), Tita (11000598) ------------------------------------------

const TIDO_ID: u32 = 11000597;
const TITA_ID: u32 = 11000598;
const TAILOR_BANDANA: u32 = 10017904;
const UNKNOWN_WHISKERS: u32 = 10035610;
const MOMOKO_PET: u32 = 10017900;
const GRATEFUL: &str = "Thank you! I will not forget you.$R;";
const HEART: &str =
    "It's fine to tell you......$RMy sister's heart turned into crystals$Rand was scattered across the world.$R;";
const LOST_BANDANA: &str = "Lost the 'Seamstress Auntie's Triangular Bandana'.$R;";

/// Tido (11000597), Titania Transfer Room (map 30140003): the Momoko cat spirit choice and the Vates priest brand.
pub const TIDO: EventDef = event_def(TIDO_ID, "Script.M30140003.S11000597", EventKind::Npc, tido);

/// True while the Momoko cat spirit choice is open: quest not done, bandana flag and bandana held, no Momoko yet.
fn momoko_open(ctx: &mut ScriptCtx) -> Result<bool, lumeris_map_core::script::ScriptError> {
    let open = ctx.pc_mut(|pc| {
        !pc.a_mask.test_flag(Neko_01::MomokoQuestDone)
            && pc.c_mask.test_flag(Neko_01::GotTailorBandana)
            && !pc.c_mask.test_flag(Neko_01::GotMomoko)
    })?;
    Ok(open && ctx.count_item(TAILOR_BANDANA)? >= 1)
}

fn tido(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (done, got, brand, vates, started) = ctx.pc_mut(|pc| {
            (
                pc.a_mask.test_flag(Neko_01::MomokoQuestDone),
                pc.c_mask.test_flag(Neko_01::GotMomoko),
                pc.c_mask.test_flag(Job2X_07::GotPriestBrand),
                pc.job == PcJob::VATES,
                pc.c_mask.test_flag(Job2X_07::JobChangeStarted),
            )
        })?;
        if done && got {
            ctx.say(
                131,
                "Your decision to live with that cat spirit$Rmust have been the miracle that came from your resolve!$R;$PWell then!$RReturn to your world.$R;",
            )?;
            return ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_01::GotMomoko, false));
        }
        if momoko_open(ctx)? {
            ctx.say(131, "Ah!!$RHow did you get here?$R;")?;
            ctx.say_npc_t(0, 131, "Meow~~$R;", "")?;
            ctx.say(131, "Ah, it seems a cat spirit has attached itself to you.$R;$RIts soul guided you here.$R;")?;
            ctx.say(
                131,
                "......?$RDo you want to drive its soul away?$R;$RI can drive it away,$R;$Rbut it seems to be quite fond of you.$R;$PIt's a good child,$Rhow about living together with it?$R;",
            )?;
            ctx.say(
                131,
                "Also...... 'banishing a soul' is rather dangerous.$R;$PIf a soul attached to this world is forcibly driven away$Rand the attempt fails......$Rthat soul will fall into darkness,$Rnever to find peace.$R;$PSo, do you still wish to drive it away?$R;",
            )?;
            return momoko_choice(ctx).await;
        }

        if brand {
            return ctx.say(131, GRATEFUL);
        }
        if !vates || !started {
            return ctx.say(131, HEART);
        }
        ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_07::GotPriestBrand, true))?;
        ctx.say(
            131,
            "You found the 'Heart Fragment'?$RThat is my sister Teeta's heart$Rcrystallized and scattered across the world.$R;$PMy name is Teeto,$RI'm the great angel of Tetania's third tribe.$RAnd over there...... that is Teeta of Tetania,$R;$RShe is my sister.$R;$PI'm truly grateful that$Ryou helped me find that fragment.$R;I'm collecting my sister's heart fragments$Rone by one,$Rdetermined to recover her heart.$R;",
        )?;
        ctx.say(
            131,
            "My sister is truly a fool.$R;$RSo you're a Vates,$Rthen you should know.$R;$PEven though Vates can heal deep wounds,$R;$Rlost lives cannot be brought back.$R;$PMy sister sacrificed her own heart$Rto save the boy Emir,$R;$Rbecause she firmly believed$Rthat it was the$R'Trial of Tetania' bestowed upon her.$R;",
        )?;
        ctx.say(131, "......!?$R;")?;
        ctx.say_npc(TITA_ID, 131, "......B-brother$R;")?;
        ctx.say(131, "!!!$RTeeta!?$R;")?;
        ctx.say_npc(TITA_ID, 131, "......$R;")?;
        ctx.play_sound(3087, false, 100, 50)?;
        ctx.show_effect(4131)?;
        ctx.wait(4000)?;
        ctx.say(
            131,
            "Ah... no, you have$Rthe 'Mark of the Priest' on you.$R;$RMy sister... Teeta...$Rseems to recognize you as a priest.$R;$PPerhaps the fragment you gave my sister$Rallowed her consciousness to return briefly.$R;$RThank you......$R;",
        )?;
        ctx.say(
            131,
            "The destination of the teleporter$Ris the White Sanctuary of Acropolis.$R;$PShow your 'Mark of the Priest'$Rto the head priest.$R;$PFor my sister, I shall remain here.$R;$RThis might be...$Rthe 'Trial of Tetania' given to me.$R;",
        )
    })
}

/// Clears the Momoko quest progress flags shared by both choices.
fn clear_momoko_progress(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| {
        for f in [
            Neko_01::TalkedToMaos,
            Neko_01::TalkedToRemia,
            Neko_01::TalkedToPriest,
            Neko_01::TalkedToLightSpirit,
            Neko_01::TalkedToPriestAgain,
            Neko_01::GotTailorBandana,
        ] {
            pc.c_mask.set_flag(f, false);
        }
    })
}

/// Banish or keep the cat spirit; "Reconsider" asks again.
async fn momoko_choice(ctx: &mut ScriptCtx) -> ScriptResult {
    loop {
        match ctx.select("What will you do?", "", &["Banish it", "Live together"]).await? {
            1 => {
                ctx.say(131, "Are you really sure?$R;")?;
                match ctx.select("What will you do?", "", &["Banish it", "Reconsider"]).await? {
                    1 => {}
                    2 => continue,
                    _ => return Ok(()),
                }
                // security: the quest state and the bandana are checked again after the menu
                if !momoko_open(ctx)? {
                    return Ok(());
                }
                // the whiskers are taken only when held
                let whiskers = ctx.count_item(UNKNOWN_WHISKERS)? > 0;
                ctx.take_item(TAILOR_BANDANA, 1)?;
                if whiskers {
                    ctx.take_item(UNKNOWN_WHISKERS, 1)?;
                }
                clear_momoko_progress(ctx)?;
                ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_01::UsedUnknownWhiskers, false))?;
                ctx.say(131, "Understood, let us begin.$R;$RClose your eyes......$R;")?;
                ctx.say_npc(0, 131, "Meow~~~$R;")?;
                ctx.say(131, "Hm?$R;$RIt feels...... like it has vanished?$R;")?;
                ctx.say(
                    131,
                    "It seems it sensed I was about to drive it away,$Rso it ran off.$R;$RWell, that solves the problem.$R;",
                )?;
                return ctx.say_npc(0, 131, LOST_BANDANA);
            }
            2 => {
                // security: the quest state and the bandana are checked again after the menu
                if !momoko_open(ctx)? {
                    return Ok(());
                }
                // the whiskers are taken only when held
                let take: &[(u32, u16)] = if ctx.count_item(UNKNOWN_WHISKERS)? > 0 {
                    &[(TAILOR_BANDANA, 1), (UNKNOWN_WHISKERS, 1)]
                } else {
                    &[(TAILOR_BANDANA, 1)]
                };
                // security: the bandana and the cat spirit change hands in one step; a full bag keeps the bandana
                if !ctx.exchange(take, &[(MOMOKO_PET, 1)])? {
                    return Ok(());
                }
                clear_momoko_progress(ctx)?;
                ctx.pc_mut(|pc| {
                    pc.a_mask.set_flag(Neko_01::MomokoQuestDone, true);
                    pc.c_mask.set_flag(Neko_01::GotMomoko, true);
                })?;
                ctx.say_npc(0, 131, "Meow~$R;")?;
                ctx.say_npc(0, 131, LOST_BANDANA)?;
                ctx.say_npc(0, 131, "Obtained 'Cat Spirit'.$R;")?;
                ctx.say(131, "Ah?$R;$RThere was actually a cat spirit attached to the bandana.$R;")?;
                ctx.say_npc(0, 131, "Meow~$R;")?;
                return ctx.say(131, "Perhaps...... this is a miracle......$R;$RIt revived itself?$R;");
            }
            _ => return Ok(()),
        }
    }
}

/// Tita (11000598), Titania Transfer Room (map 30140003): Tido speaks for his sister.
pub const TITA: EventDef = event_def(TITA_ID, "Script.M30140003.S11000598", EventKind::Npc, tita);

fn tita(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(Job2X_07::GotPriestBrand))? {
            return ctx.say_npc(TIDO_ID, 131, GRATEFUL);
        }
        ctx.say(131, "......$R;")?;
        ctx.say_npc(TIDO_ID, 131, HEART)
    })
}

// ---- Merchant's Shop (30060009): Guild Merchant (11001086), Mr. Liji (11001087), Martha (11001088) ----------------

const GUILD_MERCHANT_ID: u32 = 11001086;
const LIJI_ID: u32 = 11001087;
const MARTHA_ID: u32 = 11001088;

/// True while the Sumireko quest runs and Martha has been met at the merchant's house.
fn met_martha(ctx: &mut ScriptCtx) -> Result<bool, lumeris_map_core::script::ScriptError> {
    ctx.pc_mut(|pc| {
        pc.a_mask.test_flag(Neko_03::SumirekoQuestStarted)
            && !pc.a_mask.test_flag(Neko_03::SumirekoQuestDone)
            && pc.c_mask.test_flag(Neko_03::TalkedToMarshaAtMerchantHouse)
    })
}

/// Guild Merchant (11001086), Merchant's Shop (map 30060009): Sumireko quest dialog.
pub const GUILD_MERCHANT: EventDef =
    event_def(GUILD_MERCHANT_ID, "Script.M30060009.S11001086", EventKind::Npc, guild_merchant);

fn guild_merchant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if met_martha(ctx)? {
            return ctx.say_npc(
                GUILD_MERCHANT_ID,
                131,
                "It really nearly scared me to death$R;$RMartha brought that child$Rhere$R;$RWithout any explanation$R...she just said to hide this child$R;",
            );
        }
        ctx.say_npc(GUILD_MERCHANT_ID, 131, "...Ah! Welcome...$R;")
    })
}

/// Mr. Liji (11001087), Merchant's Shop (map 30060009): Sumireko quest dialog.
pub const MR_LIJI: EventDef = event_def(LIJI_ID, "Script.M30060009.S11001087", EventKind::Npc, mr_liji);

fn mr_liji(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if met_martha(ctx)? {
            return ctx.say_npc(
                LIJI_ID,
                131,
                "That child wants to become an adventurer in the future$Rand roam freely through Acropolis$R;$RHe always asks me to tell him more stories!$RTruly grand ambitions, isn't it?$R;$RI keep wondering how I can help him$R;",
            );
        }
        ctx.say_npc(LIJI_ID, 131, "...Mm... so...$R;")
    })
}

/// Martha (11001088), Merchant's Shop (map 30060009): Sumireko quest, takes the PC to her Airship Garden instance.
pub const MARTHA: EventDef = event_def(MARTHA_ID, "Script.M30060009.S11001088", EventKind::Npc, martha);

fn martha(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (running, teacher, met, momoko) = ctx.pc_mut(|pc| {
            (
                pc.a_mask.test_flag(Neko_03::SumirekoQuestStarted) && !pc.a_mask.test_flag(Neko_03::SumirekoQuestDone),
                pc.c_mask.test_flag(Neko_03::TalkedToNoviceTeacher),
                pc.c_mask.test_flag(Neko_03::TalkedToMarshaAtMerchantHouse),
                pc.c_mask.test_flag(Neko_03::TalkedToMomokoOnAirship),
            )
        })?;
        if running && met && !momoko {
            ctx.say_npc(
                MARTHA_ID,
                131,
                "??$RWhy are you doing this?$R;$RDon't tell me... you've changed your mind?$RYou won't help us?$R;",
            )?;
        } else if running && teacher && !met {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_03::TalkedToMarshaAtMerchantHouse, true))?;
            ctx.say_npc(
                MARTHA_ID,
                131,
                "??$R;$RAre you also chasing Riro?$R;$P......!!$RDon't tell me you're already$Ra member of the Hybrid City Knights Order!?$R;",
            )?;
            ctx.say_npc(
                GUILD_MERCHANT_ID,
                131,
                "Martha, please calm down$RThe Acropolis$RGuild Council$Rjust contacted us$R;$RThey came here$Rat Roran's request$R;",
            )?;
            ctx.say_npc(MARTHA_ID, 131, "Eh! So Grandma asked them...$R;$RThank goodness...$R;")?;
            ctx.say_npc(0, 131, "Martha??$R;$RGrandma??$R;")?;
            ctx.say_npc(GUILD_MERCHANT_ID, 131, "Martha is the granddaughter of Roran, the Council President$R;")?;
            ctx.say_npc(0, 131, "!!!$R;")?;
            ctx.say_npc(
                MARTHA_ID,
                131,
                "That child is hiding in my Airship Garden right now$R;$Rto escape from the Hybrid City Knights Order$R;$PHis name is 'Riro'$R;$P...He apparently saw something$Rat the cargo yard$R;$Rwhich is why they're after him now$R;",
            )?;
            ctx.say_npc(
                GUILD_MERCHANT_ID,
                131,
                "Although they probably aren't trying to silence him by killing...$R;$RIt could be that Riro saw$Rsomething they wanted to hide...$R;$P...Martha$RThat's enough...$R;",
            )?;
            ctx.say_npc(
                MARTHA_ID,
                131,
                "Mm!... Alright!$R;$PI want to use the Airship Garden$Rto take that child to the city$R;$RTaking the Airship Garden$Rmeans the Hybrid City Knights Order shouldn't notice$R;$POh right$R;$RCould you help us out?$R;$PI'm a bit worried about taking him alone$Rbut Emir is nowhere to be found$R;$RHe disappeared at the worst possible time... squeak squeak...$R;",
            )?;
        } else {
            return ctx.say_npc(MARTHA_ID, 131, "...You scared me half to death!$R;$RAh! Welcome$R;");
        }
        match ctx.select("What to do?", "", &["Help out!", "Don't help!"]).await? {
            1 => {
                ctx.say_npc(MARTHA_ID, 131, "Thank you so much ♪$R;$RThen let's set off right away!$RAre you ready?$R;")?;
                match ctx.select("Are you ready?", "", &["Ready", "Not yet"]).await? {
                    1 => {
                        if ctx.possessioned_count()? != 0 {
                            ctx.say_npc(
                                MARTHA_ID,
                                131,
                                "Eh! You have someone possessing you, right?$R;$RNo good! You'll have to board on your own!$R;",
                            )?;
                            return ctx.say_npc(MARTHA_ID, 131, "Well then, come back once you're all ready ♪$R;");
                        }
                        ctx.say_npc(MARTHA_ID, 131, "Alright!$RThen let's set off!! ♪$R;")?;
                        let map = lumeris_scripts::bases::renew_instance(ctx, "Neko_03_Map1", 50006000, 10018100, 220, 66)?;
                        ctx.warp(map as u32, 7, 12)
                    }
                    2 => ctx.say_npc(
                        MARTHA_ID,
                        131,
                        "Well then, come back once you're all set, and we'll set off ♪$R;",
                    ),
                    _ => Ok(()),
                }
            }
            2 => ctx.say_npc(
                MARTHA_ID,
                131,
                "Is that so? Can't be helped!$R;$RHaa! This needs to be kept secret$R;$RPlease$R;",
            ),
            _ => Ok(()),
        }
    })
}

// ---- Southern Army Mansion Commander's Office (30102001): Martha (11001090) ----------------------------------------

/// Martha (11001090), Southern Army Mansion Commander's Office (map 30102001): thanks the PC.
pub const MARTHA_OFFICE: EventDef =
    event_def(11001090, "Script.M30102001.S11001090", EventKind::Npc, martha_office);

fn martha_office(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc(11001090, 131, "Thank you$R;$RThe two families (?) being reunited is all thanks to you$R;")
    })
}

pub static EVENTS: &[EventDef] =
    &[CARDBOARD_BOX, TELEPORT_POINT, TIDO, TITA, GUILD_MERCHANT, MARTHA, MR_LIJI, MARTHA_OFFICE];
