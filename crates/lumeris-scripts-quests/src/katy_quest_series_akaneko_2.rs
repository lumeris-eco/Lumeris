//! Katy quest series: Hallelujah's Sky Garden (the Akaneko farewell), the Anzu part (Miranda's House jars, the Tania
//! teleport room, Marsha's Flying Garden) and the sleeping green of Awakened Fresh Green.

use futures::future::BoxFuture;
use lumeris_db::item::{EquipSlot, SearchType};
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::{Neko_01, Neko_02, Neko_03, Neko_04, Neko_05, Neko_06};

/// A private map instance: template, exit map, exit tile.
type Instance = (i32, u32, u8, u8);

/// Creates the instance, stores its id under `key` and warps the PC to tile `(x, y)` inside.
fn enter_instance(ctx: &mut ScriptCtx, inst: Instance, key: &str, x: u8, y: u8) -> ScriptResult {
    let (template, exit, ex, ey) = inst;
    let map = lumeris_scripts::bases::renew_instance(ctx, key, template, exit, ex, ey)?;
    ctx.warp(map as u32, x, y)
}

/// Whether the PC carries (first stack) or wears as pet the item `id`.
fn pet(ctx: &mut ScriptCtx, id: u32) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| {
        pc.inventory.get_item_by(id, SearchType::ItemId).is_some_and(|i| i.stack >= 1)
            || pc.inventory.equipment(EquipSlot::Pet).is_some_and(|i| i.id == id)
    })
}

/// A line without an NPC face, motion 131.
fn line(ctx: &mut ScriptCtx, msg: &str, title: &str) -> ScriptResult {
    ctx.say_npc_t(0, 131, msg, title)
}

// ---- Hallelujah's Sky Garden (50019000): Rita and Hallelujah --------------------------------------------------------

const RITA: u32 = 11001233;
const HALLELUJAH: u32 = 11001229;
const AKANE: &str = "Cat Spirit (Akane)";
/// The cat spirit room on Tonka Island.
const AKANEKO_ROOM: Instance = (50016000, 10062000, 110, 87);

/// Rita (11001233), Hallelujah's Sky Garden (map 50019000): the farewell to Hallelujah in the Akaneko quest.
pub const RITA_EVENT: EventDef = event_def(RITA, "Script.M50019000.S11001233", EventKind::Npc, sky_garden);

/// Rita's Hallelujah (11001229), Hallelujah's Sky Garden (map 50019000): the same farewell as Rita.
pub const HALLELUJAH_EVENT: EventDef = event_def(HALLELUJAH, "Script.M50019000.S11001229", EventKind::Npc, sky_garden);

fn sky_garden(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        use Neko_05::*;
        let (started, rom_given, done, got) = ctx.pc_mut(|pc| {
            (
                pc.a_mask.test_flag(AkanekoQuestStarted),
                pc.c_mask.test_flag(GaveRomToHarleleri),
                pc.c_mask.test_flag(FlyingGardenDone),
                pc.c_mask.test_flag(GotAkaneko),
            )
        })?;
        if started && done && !got {
            return enter_instance(ctx, AKANEKO_ROOM, "Neko_05_Map_06", 8, 4);
        }
        if started && rom_given && !done {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(FlyingGardenDone, true))?;
            ctx.say_npc(HALLELUJAH, 131, "With the 'Computer ROM' that the 'guest' gave me,$RI finally completed my airship garden♪$R;$RIt's all thanks to the 'guest'!$R;")?;
            ctx.say_npc(RITA, 131, "Halleluya......$R;")?;
            ctx.say_npc(HALLELUJAH, 131, "Hmm? Mother? What's wrong?$R;$RDidn't you say there was something important to discuss!?$R;")?;
            ctx.say_npc(RITA, 131, "......$R;$PHalleluya...$R;$RYour life... is about to...$R;")?;
            ctx.say_npc(RITA, 131, "Artificially created stone statues... have very short lives......$R;$REven a master marionette maker like me$Rwho has put in countless efforts,$Rstill cannot overcome the lifespan limit of stone statues...$R;$PSo don't make airship gardens anymore, spend more time with mother$R;$RMother will do her best$Rto let our Halleluya live one more day$R;")?;
            line(ctx, "......!!$R;", AKANE)?;
            ctx.say_npc(HALLELUJAH, 131, "......$R;$RActually I sensed it too$R;$RLately mother has been especially worried about my health...$R;$RThat's why I wanted to quickly complete my airship garden$R;$PMother! How much time do I have left?$R;")?;
            ctx.say_npc(RITA, 131, "I don't know! I really don't know! *sob*......$R;$RI never thought it would be so soon...$RI only know not much time is left...$R;$PI'm truly sorry! Halleluya!$RMother is sorry to you!!$R;")?;
            ctx.say_npc(HALLELUJAH, 131, "Mother, no...$RI already feel very fortunate to have come into this world$R;$RTruly thank you for creating me$RMother, thank you!$R;")?;
            ctx.say_npc(RITA, 131, "Halleluya...$R;$RI feel... Halleluya...$Rand Akane too, are both so pitiful...$R;")?;
            ctx.say_npc(HALLELUJAH, 131, "......$R;$PFrom now on, I can ride the airship garden$Rto adventure to every corner of the world$RIt will be a long journey♪$R;")?;
            line(ctx, "What...!?$R;", "Cat Spirits (everyone)")?;
            line(ctx, "Wa... wait a moment!!$R;$RDon't act on your own!!$R;$PBut... there's really no other way$R;$RIf Halleluya must go,$Rthen I can only go with you...$R;", AKANE)?;
            ctx.say_npc(HALLELUJAH, 131, "No... I'll go alone$R;")?;
            line(ctx, "What...?$R;", AKANE)?;
            ctx.say_npc(HALLELUJAH, 131, "It might be... a very long... very long journey$R;$RI want to go to a certain place,$Rthe 'Tower Leading to the Sky' over there$R;$PI want to go to the Tetania world$Rconnected with the surviving science and tower of the mechanical age$R;$RPerhaps... there might be a way to extend our marionette stone statues'$Rshort lives$R;$PAs for Akane...$R;$RIt's better for her to be with the 'guest'...$Rand with her other sisters$R;")?;
            line(ctx, "......$R;$RWhy...?$RHalleluya... why on earth......?$R;", AKANE)?;
            ctx.say_npc(HALLELUJAH, 131, "Ahh! Akane! Akane!$R;$RDon't cry... although I... can't shed tears$R;$RBut having to part with Akane is also painful$R;$P'Guest'...$R;$RPlease take good care of Akane! I'm counting on you!$R;$PMother! And 'guest'!$R;$RTruly! Thank you so much!$R;$RAkane... stay healthy!$R;")?;
            line(ctx, "Whoo whoo! Halleluya! I'll wait for you...$R;$RHalleluya...!!!$R;", AKANE)?;
            ctx.wait(1000)?;
            ctx.show_effect_on(0, 4023)?;
            ctx.show_effect_on(RITA, 4023)?;
            ctx.wait(1666)?;
            return enter_instance(ctx, AKANEKO_ROOM, "Neko_05_Map_06", 8, 4);
        }
        ctx.say_npc(HALLELUJAH, 131, "My airship garden is complete♪$R;")
    })
}

// ---- Miranda's House (50035000, 50036000): the jars and Kyou -------------------------------------------------------

const BOTTLE_ID: u32 = 11001340;
/// Apricot-Colored Triangular Bandana
const BANDANA: u32 = 10017909;
/// Carrying Demon - Nekomata (Kyou)
const KYOU_PET: u32 = 10017908;
const MOMO_PET: u32 = 10017900;
const MIDORI_PET: u32 = 10017902;
const AI_PET: u32 = 10017903;
const YAMABUKI_PET: u32 = 10017905;
const SUMIRE_PET: u32 = 10017906;
const AKANE_PET: u32 = 10017907;
/// Icy Prism
const ICY_PRISM: u32 = 10011002;
const KYOU: &str = "Nekomata (Kyou)";
const MOMO: &str = "Nekomata (Momo)";
const SUMIRE: &str = "Nekomata (Sumire)";
const MIDORI: &str = "Nekomata (Midori)";
const AI: &str = "Nekomata (Ai)";
const YAMABUKI: &str = "Nekomata (Yamabuki)";
const AKANE_CAT: &str = "Nekomata (Akane)";
const SPIRIT: &str = "Cat Spirit??";
/// Miranda's flower room with the jar, and the same room seen through Kyou.
const MIRANDA_ROOM: Instance = (50035000, 10062000, 130, 180);
const KYOU_ROOM: Instance = (50036000, 10062000, 130, 180);
/// The Anzu quest steps cleared once Kyou is found.
const ANZU_STEPS: [Neko_06; 17] = [
    Neko_06::BodyRestored,
    Neko_06::GotSumirekoShard,
    Neko_06::GotAkanekoShard,
    Neko_06::GotAokoShard,
    Neko_06::GotYamabukiShard,
    Neko_06::GotMomokoShard,
    Neko_06::LearnedRecoveryMethod,
    Neko_06::CheckedBottle,
    Neko_06::AnzuQuestStarted,
    Neko_06::SearchAis,
    Neko_06::AskedTailorAunt,
    Neko_06::AskedTaniaRep,
    Neko_06::TalkedToMiranda,
    Neko_06::TalkedToEmil,
    Neko_06::TalkedToMarsha,
    Neko_06::TalkedToTito,
    Neko_06::TalkedToAnzu,
];

/// Bottle (11001340), Miranda's House (map 50035000): the jar that holds Kyou; back in the PC's body the bandana turns
/// into Kyou.
pub const BOTTLE: EventDef = event_def(BOTTLE_ID, "Script.M50035000.S11001340", EventKind::Npc, bottle);

fn bottle(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        use Neko_06::*;
        let (open, restored, checked, bandana) = ctx.pc_mut(|pc| {
            (
                pc.a_mask.test_flag(AnzuQuestStarted) && !pc.a_mask.test_flag(GotAnzu),
                pc.c_mask.test_flag(BodyRestored),
                pc.c_mask.test_flag(CheckedBottle),
                pc.inventory.get_item_by(BANDANA, SearchType::ItemId).map_or(0, |i| i.stack),
            )
        })?;
        if open && restored && bandana > 0 {
            line(ctx, "Meow~~~!!$R;", " ")?;
            ctx.wait(990)?;
            ctx.play_sound(4012, false, 100, 50)?;
            ctx.show_effect(4131)?;
            ctx.wait(5940)?;
            // security: the bandana becomes Kyou in one step; a full bag changes nothing and sets no flag
            if !ctx.exchange(&[(BANDANA, 1)], &[(KYOU_PET, 1)])? {
                return Ok(());
            }
            ctx.pc_mut(|pc| {
                pc.a_mask.set_flag(GotAnzu, true);
                for f in ANZU_STEPS {
                    pc.c_mask.set_flag(f, false);
                }
            })?;
            line(ctx, "Lost the 'Apricot-Colored Triangular Bandana'!$R;$PObtained 'Carrying Demon - Nekomata (Kyou)'!$R;", " ")?;
            if pet(ctx, SUMIRE_PET)? {
                line(ctx, "...Phew.$RGlad everyone returned safely.$R;$RHmm? Momo, what's wrong?$RYou look a bit down.$R;", SUMIRE)?;
            }
            line(ctx, "...I, I, I just...$R;$R...got nervous and$Rcouldn't tell Master what I wanted to say...$R;$R...The things I felt... everyone's feelings...$R;$PEven though everyone gave me the time...$R;", MOMO)?;
            if pet(ctx, MIDORI_PET)? {
                line(ctx, "That's not true.$R;", MIDORI)?;
                if pet(ctx, SUMIRE_PET)? {
                    line(ctx, "Yes, Midori is right.$R;$RMomo, you conveyed our sisterly feelings$Rto Master perfectly.$R;", SUMIRE)?;
                }
            } else if pet(ctx, SUMIRE_PET)? {
                line(ctx, "That's not true.$R;$RMomo, you conveyed our sisterly feelings$Rto Master perfectly.$R;", SUMIRE)?;
            }
            if pet(ctx, AI_PET)? {
                line(ctx, "That's right, big sister Momo.$R;", AI)?;
            }
            if pet(ctx, YAMABUKI_PET)? {
                line(ctx, "I think you did great, sis Momo.$R;Cheer up~ya♪$R;", YAMABUKI)?;
            }
            if pet(ctx, AKANE_PET)? {
                line(ctx, "Well,$R;I think you did pretty well.$R;", AKANE_CAT)?;
            }
            line(ctx, "...Really...?$R;$R...Thank you.$R;", MOMO)?;
            if pet(ctx, SUMIRE_PET)? {
                line(ctx, "Now then, ......Kyou.$R;", SUMIRE)?;
            }
            line(ctx, "W-what now?$R;", KYOU)?;
            if pet(ctx, SUMIRE_PET)? {
                line(ctx, "Apologize, Kyou!$RYou even troubled Master!$R;$RYou're a girl, so you need to$Rbe a bit more ladylike...$R;", SUMIRE)?;
            }
            line(ctx, "I'm a boy!!!$R;$RWhy do you treat me like a girl!!$R;", KYOU)?;
            line(ctx, "Because you're so cute♪$R;", MOMO)?;
            if pet(ctx, SUMIRE_PET)? {
                line(ctx, "Because you're the smallest among us.$R;", SUMIRE)?;
            }
            if pet(ctx, YAMABUKI_PET)? {
                line(ctx, "It's fine being a girl, isn't it?$R;", YAMABUKI)?;
            }
            if pet(ctx, AKANE_PET)? {
                line(ctx, "Hmm, you'll need to be more manly$Rbefore we can recognize you as a boy.$R;", AKANE_CAT)?;
            }
            if pet(ctx, MIDORI_PET)? {
                line(ctx, "......Because it's funny.$R;", MIDORI)?;
            }
            line(ctx, "Meow meow meow meow meow$R;$RMeow meow meow meow!$R;", " ")?;
            return line(ctx, "...Things have gotten even noisier...$R;$R...Ah well, it's Kyou after all.$R;", " ");
        }
        if open && !checked {
            line(ctx, "Could it be this jar......?$R;", " ")?;
            line(ctx, "Meow! Meowww!!$R;$RMeow~......$R;", SPIRIT)?;
            line(ctx, "...It seems to be this jar.$R;", " ")?;
            if ctx.select("What will you do?", "", &["Pick up the jar", "Leave it"]).await? == 1 {
                if pet(ctx, SUMIRE_PET)? {
                    line(ctx, "Meow, meowww!$R;", SUMIRE)?;
                }
                if pet(ctx, MOMO_PET)? {
                    line(ctx, "Meow! Meow meow♪$R;", MOMO)?;
                }
                if pet(ctx, AKANE_PET)? {
                    line(ctx, "Me-meow meow!$R;", AKANE_CAT)?;
                }
                if pet(ctx, YAMABUKI_PET)? {
                    line(ctx, "Meow meow, meow meow~$R;", YAMABUKI)?;
                }
                if pet(ctx, AI_PET)? {
                    line(ctx, "Meow~, meow meow~$R;", AI)?;
                }
                if pet(ctx, MIDORI_PET)? {
                    line(ctx, "Meow,$R;", MIDORI)?;
                }
                line(ctx, "Meow...,$RMeow! Meow meow meow!!$R;", SPIRIT)?;
                line(ctx, "Whoa,$R;$R...The Nekomata are even noisier$Rthan usual...$R;", " ")?;
                line(ctx, "Looks heavy...$R;$R...Heave-ho.$R;", " ")?;
                line(ctx, "Meowww!!!$R;", SPIRIT)?;
                ctx.wait(660)?;
                ctx.show_effect_on(BOTTLE_ID, 8014)?;
                ctx.show_effect(8013)?;
                ctx.play_sound(2430, false, 100, 50)?;
                ctx.wait(990)?;
                line(ctx, "Something flew out from inside the jar!!$R;", " ")?;
                ctx.show_effect_at(2, 5, 9605)?;
                ctx.pc_mut(|pc| pc.c_mask.set_flag(CheckedBottle, true))?;
                ctx.wait(5940)?;
                enter_instance(ctx, KYOU_ROOM, "Neko_06_Map_02", 6, 4)?;
            }
            return Ok(());
        }
        line(ctx, "!!!$R;", "")
    })
}

/// ...! (11001342), Miranda's House as Kyou (map 50036000): the PC wakes inside Kyou; the Icy Prism with every
/// heart shard restores the PC's body.
pub const KYOU_BODY: EventDef = event_def(11001342, "Script.M50036000.S11001342", EventKind::Npc, kyou_body);

fn kyou_body(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        use Neko_06::*;
        let (a, c, prism) = ctx.pc_mut(|pc| {
            (
                pc.a_mask.clone(),
                pc.c_mask.clone(),
                pc.inventory.get_item_by(ICY_PRISM, SearchType::ItemId).map_or(0, |i| i.stack),
            )
        })?;
        let open = a.test_flag(AnzuQuestStarted) && !a.test_flag(GotAnzu);
        if open && c.test_flag(LearnedRecoveryMethod) && prism > 0 {
            line(ctx, "(...Alright, with this$Rthe Nekomata's hearts should be complete.$R;$RShould I try using the$R'Icy Prism' now...?)$R;", " ")?;
            if ctx.select("What will you do?", "", &["Use the 'Icy Prism'", "Not yet"]).await? == 1 {
                // each finished sister quest needs that sister's shard
                let shards = [
                    !a.test_flag(Neko_01::MomokoQuestDone) || c.test_flag(GotMomokoShard),
                    !a.test_flag(Neko_02::AokoQuestDone) || c.test_flag(GotAokoShard),
                    !a.test_flag(Neko_03::SumirekoQuestDone) || c.test_flag(GotSumirekoShard),
                    !a.test_flag(Neko_04::QuestDone) || c.test_flag(GotYamabukiShard),
                    !a.test_flag(Neko_05::AkanekoQuestDone) || c.test_flag(GotAkanekoShard),
                ];
                if shards.iter().all(|&s| s) {
                    restore_body(ctx).await?;
                } else {
                    line(ctx, "......???$R;No effect.$R;", " ")?;
                }
            }
            return Ok(());
        }
        if open && c.test_flag(TalkedToAnzu) {
            return line(ctx, "(...This has become quite a mess.$R;$RW-what should I do...)$R;$P(F-for now, let's go back to$RAcropolis City and consult$Rthat person...$R;$RHe knows a lot about cat spirits,$Rmaybe he'll know something.)$R;", " ");
        }
        if open && c.test_flag(CheckedBottle) && !c.test_flag(TalkedToAnzu) {
            line(ctx, "......$R;$P......!!!$R;$PKyaaaaah!!$R;$RA-ah-ah, that's me over there!!?$R;", " ")?;
            line(ctx, "...Who are you?$R;", "???")?;
            line(ctx, "Whoa!$R;$RA voice from inside my head!?$R;", " ")?;
            let opts = ["Where are you talking from?", "Ignore"];
            let mut sel = ctx.select("Reply?", "", &opts).await?;
            while sel == 2 {
                line(ctx, "(...L-let's just see what happens for now...)$R;", " ")?;
                line(ctx, "Hey, who are you?$R;$RDon't just go inside me without asking!$R;", "???")?;
                sel = ctx.select("Reply?", "", &opts).await?;
            }
            let name = ctx.pc_mut(|pc| pc.name.clone())?;
            line(ctx, &format!("...Um,$R;I'm {name}.$R;"), " ")?;
            line(ctx, "Eh, get out.$R;", "???")?;
            line(ctx, "No, I can't just leave when you say that...$R;$R...Who are you?$R;", " ")?;
            line(ctx, "Me?$R;$RI'm Anzu.$R;", "???")?;
            line(ctx, "...Anzu... so it's Kyou...$R;$R(So she's a sister of the Nekomata...?)$R;$P(It seems when the cat spirit$Rflew out of the jar$Rsomething happened...$R;$Rand I ended up$Rpossessing the cat spirit instead...)$R;$P(I never thought something like this could happen...)$R;", " ")?;
            line(ctx, "So your name is Kyou.$R;$RAre you the youngest sister?$R;", " ")?;
            line(ctx, "I'm a boy!!$R;", KYOU)?;
            line(ctx, "Eeeh!!$R;$RW-what!?$R;$P......$R;$RWhoooaaaa$R;$R...You're right.$R;", " ")?;
            line(ctx, "Hey,$RDon't touch weird places!$R;", KYOU)?;
            line(ctx, "Oh, ah, s-sorry...$R;$R(...Ugh,$Rt-this has become a real mess.$R;$RWhat do I do...)$R;", " ")?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(TalkedToAnzu, true))?;
        }
        Ok(())
    })
}

/// The Icy Prism scene: the prism is spent, the sisters speak to the PC and the PC wakes in its own body.
async fn restore_body(ctx: &mut ScriptCtx) -> ScriptResult {
    let name = ctx.pc_mut(|pc| pc.name.clone())?;
    if pet(ctx, MIDORI_PET)? {
        ctx.wait(990)?;
        ctx.show_effect(5058)?;
        ctx.wait(990)?;
        ctx.show_effect(5179)?;
        ctx.wait(1980)?;
        line(ctx, &format!("{name}, wait!$R;Sis Midori isn't here yet!?$R;"), KYOU)?;
        line(ctx, "(Midori!$R;$RMidori, where...$R;...where could she be...?)$R;$R(...the something glows green)$R;", " ")?;
        line(ctx, "...Huh? ...Ah!!$R;Sis Midori!? You were here!$R;", KYOU)?;
        line(ctx, "...Kyou?$R;...Where am I...?$R;...Ah, ...Master...$R;", MIDORI)?;
        ctx.wait(990)?;
        ctx.play_sound(4012, false, 100, 50)?;
        ctx.show_effect(4131)?;
        ctx.wait(5940)?;
        line(ctx, "Recovered the heart of$R'Carrying Demon - Nekomata (Midori)'!$R;", " ")?;
        line(ctx, "(Phew...$R;So she was here... thank goodness.)$R;", " ")?;
    }
    // security: the prism is taken after the menu, so a prism dropped while it was open ends the run here and the
    // body is not restored
    ctx.take_item(ICY_PRISM, 1)?;
    line(ctx, "Took out the 'Icy Prism'!$R;$PA dazzling light enveloped my body!$R;", " ")?;
    ctx.wait(990)?;
    ctx.show_effect(5263)?;
    ctx.wait(990)?;
    ctx.show_effect(5216)?;
    ctx.wait(495)?;
    sparkles(ctx)?;
    ctx.wait(990)?;
    ctx.show_effect(5232)?;
    ctx.wait(990)?;
    line(ctx, "Hey, hey, Kyou.$R;$RMaster will return to normal, right?$R;", MOMO)?;
    line(ctx, &format!("Master? ......$R;You mean {name}?$R;$RYeah,$Rthe ice lady said so.$R;$R...What's wrong, sis Momo?$R;"), KYOU)?;
    line(ctx, "Nothing.$R;$R...Master,$Ryou're inside Kyou's body right now, right?$R;$PI was thinking, if our words could reach you,$R;$Rwe could finally have a conversation.$R;$RTalking with Master...$Rhas been my dream for so, so long.$R;", MOMO)?;
    line(ctx, &format!("? ...You can talk to me...?$R;$RRight♪$R;{name}$R;"), KYOU)?;
    line(ctx, "!!! ...Eeeeehh!?$R;$R...Master...? ...Really...?$R;", MOMO)?;
    line(ctx, "Y-yeah.$R;", " ")?;
    line(ctx, "!!!!!$R;", MOMO)?;
    if pet(ctx, SUMIRE_PET)? {
        line(ctx, "My, my!?$R;$ROh dear. I hope I haven't$Rbeen saying anything unladylike...$R;$P...Master, I am Sumire.$R;$RWe sisters are forever in$Ryour care. Truly, my heart is full of gratitude.$R;$PThis time, our Kyou caused$Ryou great trouble,$Rand for that I sincerely apologize.$R;$PYou see,$RI was firm with toilet training,$Rbut$Rbefore I could properly discipline her,$Rwe sisters all passed away together.$R;$RIt's truly embarrassing to say.$ROhohohoho$R;", SUMIRE)?;
    }
    if pet(ctx, YAMABUKI_PET)? {
        line(ctx, "Sis Sumire, you sound like a neighborhood auntie.$R;More importantly, Master, Master?$R;$RAbout your teeth-grinding while sleeping...$R;", YAMABUKI)?;
    }
    if pet(ctx, AKANE_PET)? {
        line(ctx, "What are you talking about at a time like this!!$R;$RHey~Master,$R;About that tower that reaches the heavens...$R;", AKANE_CAT)?;
    }
    if pet(ctx, AI_PET)? {
        line(ctx, "Um, well, that, uh,$R;$RMaster? I'm Ai.$R;$PCan you really understand my words?$R;$R...I'm so happy...$R;", AI)?;
    }
    line(ctx, "Master! Really, truly!?$R;$RI've, I've always, always...$R;", MOMO)?;
    sparkles(ctx)?;
    ctx.wait(495)?;
    ctx.show_effect(5235)?;
    ctx.wait(495)?;
    ctx.show_effect(5241)?;
    ctx.wait(1980)?;
    if pet(ctx, YAMABUKI_PET)? {
        line(ctx, "Ahh, Master!$R;Are you going back already!?$R;", YAMABUKI)?;
    } else {
        line(ctx, "Ahh!$R;Master is returning to his original body!?$R;$RBut I want to talk more, more...!$R;", MOMO)?;
    }
    if pet(ctx, MIDORI_PET)? {
        line(ctx, "...There's no time...$R;$RSis Momo.$R;", MIDORI)?;
    }
    if pet(ctx, SUMIRE_PET)? {
        line(ctx, "...That's right.$R;$RMomo, you do the talking.$R;$RFor all of us.$R;", SUMIRE)?;
    }
    if pet(ctx, YAMABUKI_PET)? {
        line(ctx, "Sis Momo! It's all on you!$R;$RSpeak to Master for all of us.$R;", YAMABUKI)?;
    }
    line(ctx, "Eeeehh!?$R;$RNo way...,$RIf it's all on me, I'll get nervous...!$R;$RUm, well, that, uh,$R;$P......$R;$P...I love you...$R;$RMaster... I love you! I really love you!$RI lo......$R;$R......$R;", MOMO)?;
    ctx.show_effect_at(2, 5, 9605)?;
    ctx.wait(4950)?;
    enter_instance(ctx, MIRANDA_ROOM, "Neko_06_Map_01", 4, 7)?;
    line(ctx, "......Meowww...meowww...meowww$R;$RMeowww...meowww!$R;", "Nekomata")?;
    line(ctx, "......$R;$P...Ah!$R;$RI'm back in my original body...!$R;$P......$R;$RHuh? ...Where's Kyou? Where did Kyou go?$R;", " ")?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_06::BodyRestored, true))
}

/// The four sparkles around the PC, 495 ms apart (no wait after the last one).
fn sparkles(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.show_effect_at(7, 6, 5277)?;
    ctx.wait(495)?;
    ctx.show_effect_at(6, 3, 5277)?;
    ctx.wait(495)?;
    ctx.show_effect_at(7, 4, 5277)?;
    ctx.wait(495)?;
    ctx.show_effect_at(5, 5, 5277)
}

/// Bottle (11001341), Miranda's House as Kyou (map 50036000): an empty jar.
pub const EMPTY_BOTTLE: EventDef = event_def(11001341, "Script.M50036000.S11001341", EventKind::Npc, empty_bottle);

fn empty_bottle(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { line(ctx, "There's nothing inside...$R;", " ") })
}

// ---- Tania Teleport Room (50037000): Teeto and Teeta ----------------------------------------------------------------

const TEETO: u32 = 11001343;
/// Crystal of Teeto
const TEETO_CRYSTAL: u32 = 10011001;
/// Marsha's Flying Garden on its way to Northern.
const MARSHA_DECK: Instance = (50038000, 10023000, 135, 64);
const TRANSPORT_TEXT: &str = "Good timing. There happens to be$Ran airship garden heading to Northern$Rright now...$R;$RI'll transport you to that garden.$RYou should be able to hitch a ride.$R;$PWhen you're ready, talk to me again$Rand I'll send you over.$R;";

/// The transport menu to Marsha's Flying Garden.
async fn transport(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.select("What will you do?", "", &["Ask for transport", "Not yet"]).await? == 1 {
        ctx.show_effect(4023)?;
        ctx.wait(1980)?;
        enter_instance(ctx, MARSHA_DECK, "Neko_06_Map_04", 7, 10)?;
    }
    Ok(())
}

/// Tido (11001343), Tania Teleport Room (map 50037000): gives the Crystal of Teeto once and sends Kyou to Marsha's
/// Flying Garden.
pub const TIDO: EventDef = event_def(TEETO, "Script.M50037000.S11001343", EventKind::Npc, tido);

fn tido(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        use Neko_06::*;
        let (open, tito, search, tania, name) = ctx.pc_mut(|pc| {
            (
                pc.a_mask.test_flag(AnzuQuestStarted) && !pc.a_mask.test_flag(GotAnzu),
                pc.c_mask.test_flag(TalkedToTito),
                pc.c_mask.test_flag(SearchAis),
                pc.c_mask.test_flag(AskedTaniaRep),
                pc.name.clone(),
            )
        })?;
        if open && tito && !search {
            ctx.say_t(111, TRANSPORT_TEXT, "Teeto")?;
            transport(ctx).await?;
        } else if open && tania && !tito {
            ctx.say_t(131, &format!("What's this?$R;$RA cat spirit... a Nekomata...?$R...No, that's not it.$R;$P......!!$R;$RThis is...$RA cat spirit and a human soul are fused together...!$R;$RFascinating, I've never seen this before.$R;$PWhose human soul is it...$R;{name}?$R;$ROh, it's you.$R;"), "Teeto")?;
            ctx.say_npc_t(0, 111, "I told Teeto$Reverything that has happened.$R;", " ")?;
            ctx.say_t(131, "...I see, a way to return to normal.$R;$R...It's not impossible.$R;", "Teeto")?;
            ctx.play_sound(2040, false, 100, 50)?;
            ctx.say_npc_t(0, 111, "Received the 'Crystal of Teeto'!$R;", " ")?;
            // gift: quest item, once; `TalkedToTito` is set below in the same segment and closes this branch
            ctx.give_item(TEETO_CRYSTAL, 1, 0, 0)?;
            ctx.say_t(111, "Take this and travel to Icy Island$Rin Northern.$R;$RThere, have the Icy people apply$Ra special prism processing to it.$R;$PThe Icy people use the prism effect of crystals$Rto project half of their own life into the crystal,$Rcreating life for new companions.$R;$RUsing the same effect should allow you$Rto separate from the cat spirit.$R;", "Teeto")?;
            ctx.say_t(111, TRANSPORT_TEXT, "Teeto")?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(TalkedToTito, true))?;
            transport(ctx).await?;
        }
        Ok(())
    })
}

/// Weiwei (11001344), Tania Teleport Room (map 50037000): Teeta's body, where Kyou blurts out about Teeto; also
/// offers the transport.
pub const WEIWEI: EventDef = event_def(11001344, "Script.M50037000.S11001344", EventKind::Npc, weiwei);

fn weiwei(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        use Neko_06::*;
        let (open, tito, search, tania) = ctx.pc_mut(|pc| {
            (
                pc.a_mask.test_flag(AnzuQuestStarted) && !pc.a_mask.test_flag(GotAnzu),
                pc.c_mask.test_flag(TalkedToTito),
                pc.c_mask.test_flag(SearchAis),
                pc.c_mask.test_flag(AskedTaniaRep),
            )
        })?;
        if open && tito && !search {
            ctx.say_t(111, "......$R;", "Teeta")?;
            line(ctx, "Teeta will be revived$Rbefore long...$R;$PIt's all thanks to the adventurers$Rwho gathered the 'Heart Fragments'.$R;$RThank you, I'm truly grateful.$R;", "Teeto")?;
            line(ctx, "(......Huh?$R;$R...He doesn't seem that happy...?)$R;$P(Ah, Teeto seems like a worrier.$R;$RHe's glad Teeta is being revived,$Rbut his feelings must be complicated...)$R;$P(...... Could it be that Teeto is actually...$R;$Ra sis...)$R;", " ")?;
            line(ctx, "Teeto has a sister complex!$R;", KYOU)?;
            line(ctx, "Whoa! Out loud!$R;$RAlso, where did you even learn that word!?$R;", " ")?;
            line(ctx, "My big sisters$Ralways used to say it.$R;$RThey said Kyou has a sister complex.$R;$PTeeto has a sister complex?$RTeeto has one too?$RTeeto also has a sister complex~~.$R;$R...What's a sister complex?$R;", KYOU)?;
            line(ctx, "I told you not to say it out loud!$R;$R...Those girls...$Rteaching weird words to my brother...$R;$P(Is Teeto angry...?)$RGlance$R;", " ")?;
            ctx.say_npc_t(TEETO, 131, "......$R;$R...You should hurry along.$R;", "Teeto")?;
            line(ctx, "Y-yes...$R;", " ")?;
            transport(ctx).await?;
        } else if open && tania && !tito {
            line(ctx, "......?$R;$RThis lady's body is see-through...?$R;", "(Kyou)")?;
        }
        Ok(())
    })
}

// ---- Marsha's Flying Garden (50038000, 50039000) --------------------------------------------------------------------

/// Marsha's house aboard the garden.
const MARSHA_HOUSE: Instance = (50039000, 10023000, 135, 64);

/// Teleport Point (10001029), Marsha's Flying Garden (map 50038000): the door into Marsha's house.
pub const TELEPORT_POINT: EventDef = event_def(10001029, "Script.M50038000.S10001029", EventKind::Npc, teleport_point);

fn teleport_point(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { enter_instance(ctx, MARSHA_HOUSE, "Neko_06_Map_05", 9, 14) })
}

/// Martha (11001347), Marsha's Flying Garden house (map 50039000): hugs Kyou, who falls asleep.
pub const MARTHA: EventDef = event_def(11001347, "Script.M50039000.S11001347", EventKind::Npc, martha);

fn martha(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        use Neko_06::*;
        let (open, marsha, tito) = ctx.pc_mut(|pc| {
            (
                pc.a_mask.test_flag(AnzuQuestStarted) && !pc.a_mask.test_flag(GotAnzu),
                pc.c_mask.test_flag(TalkedToMarsha),
                pc.c_mask.test_flag(TalkedToTito),
            )
        })?;
        if open && marsha {
            ctx.say_t(135, "......$R;", "Martha")?;
        } else if open && tito && !marsha {
            ctx.say_t(135, "...Huh?$R;$ROh my, a little Nekomata.$R;$RWhat's wrong? Is your master still outside?$R;", "Martha")?;
            ctx.say_npc_t(0, 111, "(...She thinks I'm a Nekomata...)$R;", " ")?;
            ctx.say_t(135, "How cute♪$R;$RKitty, come closer.$R;$P...Did Emir bring a friend on board?$R;$R...Another girl, I wonder...$R;$P......$R;$P...Kitty.$R;$RYou know, I love being together with Emir,$R;$Rbut I really hate$R;$Rthe person I become when I'm with him.$R;", "Martha")?;
            ctx.say_npc_t(0, 111, "Squeeze!$R;", " ")?;
            ctx.say_npc_t(0, 111, "(I'm being hugged!?)$R;$P..................$R;..................$R;$P..................$R;Whoaaaaa.........$R;$P..................$R;Hmmmm.........$R;$P.........Ah!$R;$R(Kyou! D-don't talk!$R;Ky...ou...?)$R;", " ")?;
            ctx.say_npc_t(0, 111, "(...Zzz...)$R;", KYOU)?;
            ctx.say_npc_t(0, 111, "(...Kyou is... fast asleep...)$R;", " ")?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(TalkedToMarsha, true))?;
        }
        Ok(())
    })
}

/// Moomoo (11001348), Marsha's Flying Garden house (map 50039000): silent.
pub const MOOMOO: EventDef = event_def(11001348, "Script.M50039000.S11001348", EventKind::Npc, moomoo);

fn moomoo(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_t(111, "......$R;", "Momo") })
}

// ---- Awakened Fresh Green (60902000) --------------------------------------------------------------------------------

/// Sleeping Green (11001706), Awakened Fresh Green (map 60902000): no dialog.
pub const SLEEPING_GREEN: EventDef = event_def(11001706, "Script.M60902000.S11001706", EventKind::Npc, sleeping_green);

fn sleeping_green(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { Ok(()) })
}

pub static EVENTS: &[EventDef] = &[
    RITA_EVENT,
    HALLELUJAH_EVENT,
    BOTTLE,
    KYOU_BODY,
    EMPTY_BOTTLE,
    TIDO,
    WEIWEI,
    TELEPORT_POINT,
    MARTHA,
    MOOMOO,
    SLEEPING_GREEN,
];
