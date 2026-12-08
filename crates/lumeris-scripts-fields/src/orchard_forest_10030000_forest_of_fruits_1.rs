//! Forest of Fruits: the Broken Circuit Machine of the Nekomata Ai quest, the signpost and the Tailor Butterfly;
//! Far East Highway: the Farm Manager and the Cultivation Club.

use futures::future::BoxFuture;
use lumeris_db::actor::{Actor, ActorPc};
use lumeris_db::global::PcJob;
use lumeris_db::item::EquipSlot;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::{Neko_02, Neko_06, PSTJDFlags, Puppet_02};

// ---- Forest of Fruits: Broken Circuit Machine (11000700) ------------------------------------------------------------

const MACHINE: u32 = 11000700;
/// Cat Spirit (Momo) pet item.
const MOMO: u32 = 10017900;
/// Cat Spirit (Midori) pet item.
const MIDORI: u32 = 10017902;
/// Cat Spirit (Ai) pet item, the quest reward.
const AI: u32 = 10017903;
/// Tailor Auntie's Bandana, handed over for Ai.
const BANDANA: u32 = 10017904;
/// Tin Body, Tin Heart and the four fine crystals installed on the machine.
const REPAIR_PARTS: [u32; 6] = [10030003, 10047200, 90000043, 90000044, 90000045, 90000046];

const MOMO_T: &str = "Cat Spirit (Momo)";
const MIDORI_T: &str = "Cat Spirit (Midori)";
const AI_T: &str = "Cat Spirit (Ai)";
const PLUG_PULLED: &str = "Pulled out the yellow plug of the 'Prototype'!!$R;";
const WHIRR: &str = "Whirr~ whirr... whirr~ whirr...$R;$R......$R;";
const DESTROY: &str = "...de... stroy... let's destroy...$R;";
const NOT_UNDERSTOOD: &str = "Really...$R;I don't know what it's saying$R;If only I could understand the cat spirit...$R;";
const SLEEPING: &str = "The 'Prototype' is sleeping quietly...$R;";

/// The cat spirit that speaks up: the equipped pet first, then one carried in the inventory.
#[derive(Clone, Copy)]
enum Cat {
    Momo,
    Midori,
}

fn equipped_pet(pc: &ActorPc) -> Option<u32> {
    pc.inventory.equipment(EquipSlot::Pet).map(|i| i.id)
}

fn cat_spirit(ctx: &mut ScriptCtx) -> Result<Option<Cat>, ScriptError> {
    Ok(match ctx.pc_mut(|pc| equipped_pet(pc))? {
        Some(MOMO) => Some(Cat::Momo),
        Some(MIDORI) => Some(Cat::Midori),
        _ if ctx.count_item(MOMO)? >= 1 => Some(Cat::Momo),
        _ if ctx.count_item(MIDORI)? >= 1 => Some(Cat::Midori),
        _ => None,
    })
}

/// Broken Circuit Machine (11000700), Forest of Fruits (map 10030000): the Nekomata Ai quest; repairing the
/// 'Prototype', stopping it and trading the bandana for Cat Spirit (Ai), and Ai's heart in the Anzu quest.
pub const BROKEN_CIRCUIT_MACHINE: EventDef =
    event_def(MACHINE, "Script.M10030000.S11000700", EventKind::Npc, broken_circuit_machine);

fn broken_circuit_machine(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (a, c, pet, fame, level) =
            ctx.pc_mut(|pc| (pc.a_mask.clone(), pc.c_mask.clone(), equipped_pet(pc), pc.fame(), pc.level()))?;
        let done = a.test_flag(Neko_02::AokoQuestDone);
        if a.test_flag(Neko_06::AnzuQuestStarted)
            && !a.test_flag(Neko_06::GotAnzu)
            && done
            && c.test_flag(Neko_06::LearnedRecoveryMethod)
            && !c.test_flag(Neko_06::GotAokoShard)
        {
            ctx.wait(990)?;
            ctx.show_effect_at(234, 131, 5054)?;
            ctx.wait(990)?;
            ctx.show_effect_at(234, 131, 5179)?;
            ctx.wait(1980)?;
            ctx.say_npc_t(0, 131, "(...... ah$R;$RSomehow there's a familiar presence...?$R;$RThis presence is......... Ai!)$R;", " ")?;
            ctx.say_npc_t(0, 131, "Meow~~~n!$R;", " ")?;
            ctx.wait(990)?;
            ctx.play_sound(4012, false, 100, 50)?;
            ctx.show_effect(4131)?;
            ctx.wait(5940)?;
            ctx.say_npc_t(0, 131, "Recovered the heart of$R'Carrying Demon - Nekomata (Ai)'!$R;", " ")?;
            ctx.say_npc_t(0, 131, "Big sister!$R;", "Nekomata (An)")?;
            ctx.say_npc_t(0, 131, "Oh my, An!?$R;$R...I...$R;$RWhy am I here......?$R;", "Nekomata (Ai)")?;
            ctx.say_npc_t(0, 131, "(Phew...$RIt was here after all...... thank goodness.)$R;", " ")?;
            return ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_06::GotAokoShard, true));
        }
        if done && pet == Some(AI) {
            ctx.say_npc_t(0, 131, "Master...? Have you come to mourn?$R;$RAi... is so happy$R;", AI_T)?;
            return ctx.say_npc_t(0, 131, "Master! I really like you!$R;", AI_T);
        }
        let origin = !done && c.test_flag(Neko_02::LearnedOrigin) && !c.test_flag(Neko_02::GotAoko);
        if origin && ctx.count_item(BANDANA)? == 0 {
            ctx.say_npc(0, 131, "The 'Prototype' woke up!$R;")?;
            ctx.say(363, "Destroy destroy destroy...?!!$R;")?;
            if ctx.select("What do you want to do?", "", &["Stop the 'Prototype'", "Don't stop"]).await? == 1 {
                return stop_without_bandana(ctx);
            }
            return Ok(());
        }
        if origin {
            return cat_warns(ctx).await;
        }
        if !done && c.test_flag(Neko_02::LearnedRepairMethod) && !c.test_flag(Neko_02::StartedRepair) {
            let mut parts = true;
            for id in REPAIR_PARTS {
                parts &= ctx.count_item(id)? >= 1;
            }
            if parts {
                for id in REPAIR_PARTS {
                    ctx.take_item(id, 1)?;
                }
                ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_02::StartedRepair, true))?;
                ctx.say_npc(0, 131, "Installed 'Tin Body' and 'Tin Heart'$Ron the circuit machine body$R;")?;
                ctx.say(363, "Click click...$R;")?;
                ctx.say_npc(0, 131, "Installed 4 fine crystals on the circuit machine body$R;")?;
                ctx.wait(2000)?;
                ctx.show_effect_on(MACHINE, 5049)?;
                ctx.wait(2000)?;
                ctx.say_npc(0, 363, "...cha ah... cha ga... cha ga ah...$R;$PThe circuit machine started restoring automatically$R;")?;
                ctx.say_npc_t(0, 131, "Meow... meow meow$R;", MOMO_T)?;
                return cat_hears_voice(ctx);
            }
        }
        if !done
            && (c.test_flag(Neko_02::HeardAdvice) && !c.test_flag(Neko_02::LearnedOrigin)
                || c.test_flag(Neko_02::StartedRepair) && !c.test_flag(Neko_02::HeardAdvice))
        {
            return cat_hears_voice(ctx);
        }
        if !c.test_flag(Neko_02::AokoQuestStarted)
            && !c.test_flag(Neko_02::GotBandana)
            && !c.test_flag(Neko_02::AokoQuestFailed)
            && !done
            && fame > 19
            && level > 29
            && matches!(pet, Some(MOMO | MIDORI))
        {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_02::AokoQuestStarted, true))?;
            ctx.say(131, "!?$R;$PMeow!?$R;$PMeow~!! Meow!!$RMeow...$R;")?;
            return cat_recognises_ai(ctx, pet);
        }
        if c.test_flag(Neko_02::AokoQuestFailed) || done {
            return ctx.say(131, SLEEPING);
        }
        ctx.say(131, "!?$R;$RLooks like a broken marionette...$R;")
    })
}

/// The equipped cat spirit recognises Ai inside the machine.
fn cat_recognises_ai(ctx: &mut ScriptCtx, pet: Option<u32>) -> ScriptResult {
    ctx.say(131, "...?$R;$RThe cat spirit seems a bit strange...?$R;")?;
    match pet {
        Some(MOMO) => {
            ctx.say_npc_t(0, 131, "Ai! It's Ai!$RThere's no mistaking it!$R;", MOMO_T)?;
            ctx.say_npc(0, 131, "Ai?$R;")?;
            ctx.say_npc_t(0, 131, "Meow~~ meow~~$R;", MOMO_T)?;
            ctx.say_npc(0, 131, NOT_UNDERSTOOD)
        }
        Some(MIDORI) => {
            ctx.say_npc_t(0, 131, "Ai? ...is that Ai?$R;", MIDORI_T)?;
            ctx.say_npc(0, 131, "Ai?$R;")?;
            ctx.say_npc_t(0, 131, "Meow meow~~~~$R;", MIDORI_T)?;
            ctx.say_npc(0, 131, NOT_UNDERSTOOD)
        }
        _ => Ok(()),
    }
}

/// The machine mutters while it repairs itself; a cat spirit notices.
fn cat_hears_voice(ctx: &mut ScriptCtx) -> ScriptResult {
    match cat_spirit(ctx)? {
        Some(Cat::Momo) => {
            ctx.say_npc_t(0, 131, "Mm~ Ai is so happy!$R;$P...??$R;$RThe marionette... didn't it just say something?$R;", MOMO_T)?;
            ctx.say(363, DESTROY)?;
            ctx.say_npc_t(0, 131, "It really seems to be saying something...$R;$RThis marionette... seems a bit strange...$R;", MOMO_T)
        }
        Some(Cat::Midori) => {
            ctx.say_npc_t(0, 131, "...?$R...so happy!$R;$P...The marionette... didn't it just say something?$R;", MIDORI_T)?;
            ctx.say(363, DESTROY)?;
            ctx.say_npc_t(0, 131, "It really seems to be saying something...$RA bit strange...$R;", MIDORI_T)
        }
        None => {
            ctx.say(363, DESTROY)?;
            ctx.say_npc(0, 131, "Hm??? Did the marionette say something?$R;")
        }
    }
}

/// The 'Prototype' turns hostile; with a cat spirit present the PC may stop it.
async fn cat_warns(ctx: &mut ScriptCtx) -> ScriptResult {
    let Some(cat) = cat_spirit(ctx)? else { return Ok(()) };
    ctx.say(363, "...destroy destroy destroy destroy......$R;")?;
    match cat {
        Cat::Momo => ctx.say_npc_t(0, 131, "Ah ah... the circuit machine......!$R;", MOMO_T)?,
        Cat::Midori => ctx.say_npc_t(0, 131, "...eh... the circuit machine......?$R;", MIDORI_T)?,
    }
    if ctx.select("What do you want to do?", "", &["Stop", "Don't stop"]).await? != 1 {
        return Ok(());
    }
    ctx.say_npc(0, 131, "The 'Prototype' woke up!$R;")?;
    ctx.say(363, "Destroy destroy destroy...$RLet's destroy it!!$R;")?;
    stop_prototype(ctx)
}

/// Pulling the plug with the bandana at hand: Ai escapes into it.
fn stop_prototype(ctx: &mut ScriptCtx) -> ScriptResult {
    let Some(cat) = cat_spirit(ctx)? else { return Ok(()) };
    match cat {
        Cat::Momo => {
            ctx.say_npc_t(0, 131, "Ai! Run away!!$RHurry!!$R;", MOMO_T)?;
            ctx.say_npc_t(0, 131, "Meow~~~ meow ah ah!!$R;", MOMO_T)?;
            ctx.say_npc(0, 363, PLUG_PULLED)?;
        }
        Cat::Midori => {
            ctx.say_npc_t(0, 131, "Ai...! Run away!$R;", MIDORI_T)?;
            ctx.say_npc(0, 131, PLUG_PULLED)?;
        }
    }
    ctx.wait(1000)?;
    ctx.show_effect_on(MACHINE, 5146)?;
    ctx.wait(1000)?;
    ctx.say(363, WHIRR)?;
    match cat {
        Cat::Momo => {
            ctx.say_npc(0, 131, "...The 'Prototype' has stopped...$R;")?;
            ctx.say_npc_t(0, 131, "Ai...? Ai!?$RAi!! ...no!!$R;", MOMO_T)?;
        }
        Cat::Midori => {
            ctx.say_npc(0, 131, "The 'Prototype' has stopped...$R;")?;
            ctx.say_npc_t(0, 131, "Ai...?! Ai!!$R;", MIDORI_T)?;
        }
    }
    got_ai(ctx, cat)
}

/// The bandana turns into Cat Spirit (Ai) and the quest ends.
fn got_ai(ctx: &mut ScriptCtx, cat: Cat) -> ScriptResult {
    // security: the quest state is read again after the menu, so a finished quest pays out once.
    let open = ctx.pc_mut(|pc| {
        !pc.a_mask.test_flag(Neko_02::AokoQuestDone)
            && pc.c_mask.test_flag(Neko_02::LearnedOrigin)
            && !pc.c_mask.test_flag(Neko_02::GotAoko)
    })?;
    // security: the bandana and Ai change hands in one step; a missing bandana or a full bag gives nothing.
    if !open || !ctx.exchange(&[(BANDANA, 1)], &[(AI, 1)])? {
        return Ok(());
    }
    ctx.pc_mut(|pc| {
        pc.c_mask.set_flag(Neko_02::GotAoko, true);
        pc.a_mask.set_flag(Neko_02::AokoQuestDone, true);
        for f in [
            Neko_02::AokoQuestStarted,
            Neko_02::FirstTalkTailorAunt,
            Neko_02::LearnedRepairMethod,
            Neko_02::StartedRepair,
            Neko_02::HeardAdvice,
            Neko_02::LearnedOrigin,
        ] {
            pc.c_mask.set_flag(f, false);
        }
    })?;
    ctx.say_npc(0, 131, "Meow~~!!$R;")?;
    ctx.say_npc(0, 131, "'Tailor Auntie's Bandana' has disappeared$R;")?;
    ctx.wait(1000)?;
    ctx.show_effect(5116)?;
    ctx.wait(2000)?;
    ctx.say_npc(0, 131, "Got 'Cat Spirit (Ai)'!$R;")?;
    match cat {
        Cat::Momo => {
            ctx.say_npc_t(0, 131, "Ai...$RThat was a close call just now...$R;", MOMO_T)?;
            ctx.say_npc_t(0, 131, "Really...?...??$R!!$RMaster master...!!$R;", AI_T)?;
            ctx.say_npc_t(0, 131, "...?$R;", "Broken Circuit Machine")?;
            ctx.say_npc_t(0, 131, "Ai...? You mean master...$RMaster has gone...$R;", MOMO_T)?;
            ctx.say_npc_t(0, 131, "Master...$R;", AI_T)?;
            ctx.say_npc_t(0, 131, "Ai, look here!$R;$RThis person saved you$Rso he is your new master$R;", MOMO_T)?;
            ctx.say_npc_t(0, 131, "...? New... master?$R;", AI_T)?;
            ctx.say_npc_t(0, 131, "Yes! Say hello to your new master$R;", MOMO_T)?;
        }
        Cat::Midori => {
            ctx.say_npc_t(0, 131, "Ai...$RThat was a close call just now...$R;", MIDORI_T)?;
            ctx.say_npc_t(0, 131, "Really...?...??$R!!$RMaster!! Master...!!$R;", AI_T)?;
            ctx.say_npc_t(0, 131, "......?$R;", "Broken Circuit Machine")?;
            ctx.say_npc_t(0, 131, "Ai...! Master... has gone$R;", MIDORI_T)?;
            ctx.say_npc_t(0, 131, "Master...$R;", AI_T)?;
            ctx.say_npc_t(0, 131, "Ai, look here!$R;$RThis person saved you$Rso he is your new master$R;", MIDORI_T)?;
            ctx.say_npc_t(0, 131, "...? New... master?$R;", AI_T)?;
            ctx.say_npc_t(0, 131, "Yes$R;", MIDORI_T)?;
        }
    }
    ctx.say_npc_t(0, 131, "...?$R;$P...My name is... Ai... pleased to meet you...$R;", AI_T)
}

/// Pulling the plug without the bandana: Ai is lost and the quest fails.
fn stop_without_bandana(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| {
        for f in [
            Neko_02::AokoQuestStarted,
            Neko_02::FirstTalkTailorAunt,
            Neko_02::LearnedRepairMethod,
            Neko_02::StartedRepair,
            Neko_02::HeardAdvice,
            Neko_02::LearnedOrigin,
        ] {
            pc.c_mask.set_flag(f, false);
        }
        pc.c_mask.set_flag(Neko_02::AokoQuestFailed, true);
    })?;
    let cat = cat_spirit(ctx)?;
    ctx.say_npc(0, 131, PLUG_PULLED)?;
    ctx.wait(1000)?;
    ctx.show_effect_on(MACHINE, 5146)?;
    ctx.wait(1000)?;
    if cat.is_none() {
        ctx.say(363, "Bang!!$RWhirr...? Whirr...?$R;$R...$R;")?;
    } else {
        ctx.say(363, WHIRR)?;
    }
    ctx.say_npc(0, 131, "...The 'Prototype' has stopped...$R;")?;
    match cat {
        Some(Cat::Momo) => ctx.say_npc_t(
            0,
            131,
            "Ai...? Ai!?$RAi!! ...no!!$R;$PThere's no trace of Ai$R;$PHow cruel!! Master is really cruel!!$R;",
            MOMO_T,
        ),
        Some(Cat::Midori) => ctx.say_npc_t(
            0,
            131,
            "Ai...? Ai!?$R;$PThere's no trace of Ai$R;$P...That's just too cruel!$R;",
            MIDORI_T,
        ),
        None => {
            ctx.say_npc_t(0, 131, "Meow ah meow...$R;......?$R;", MOMO_T)?;
            ctx.say_npc(0, 131, "I hear... the cat spirit's voice...$R;")
        }
    }
}

// ---- Forest of Fruits: Signpost (12002021) --------------------------------------------------------------------------

/// Signpost (12002021), Forest of Fruits (map 10030000): names the forest.
pub const SIGNPOST: EventDef = event_def(12002021, "Script.M10030000.S12002021", EventKind::Npc, signpost);

fn signpost(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "Fruit Forest$R;") })
}

// ---- Forest of Fruits: Tailor Butterfly (11000152) ------------------------------------------------------------------

const NEEDLE: u32 = 10019700;
const NIGHT_NEEDLE: u32 = 10019703;

/// Tailor Butterfly (11000152), Forest of Fruits (map 10030000): turns the Needle into the Night Needle for the teddy
/// request.
pub const TAILOR_BUTTERFLY: EventDef =
    event_def(11000152, "Script.M10030000.S11000152", EventKind::Npc, tailor_butterfly);

fn tailor_butterfly(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(NEEDLE)? >= 1 && ctx.pc_mut(|pc| pc.c_mask.test_flag(Puppet_02::AskedToMakeTeddy))? {
            ctx.show_effect_on(11000150, 4112)?;
            ctx.play_sound(3140, false, 100, 50)?;
            ctx.wait(3000)?;
            // security: the needles change hands in one step; a full bag keeps the Needle.
            if !ctx.exchange(&[(NEEDLE, 1)], &[(NIGHT_NEEDLE, 1)])? {
                return Ok(());
            }
            return ctx.say(131, "'Needle' turned into 'Night Needle'!$R;");
        }
        ctx.say(131, "......$R;")
    })
}

// ---- Far East Highway: Farm Manager (11000536) ----------------------------------------------------------------------

/// Mandragora carrot pet.
const CARROT_PET: u32 = 10580000;
const GIANT_WHEAT: u32 = 10005900;
const SECRET_PLACE: u32 = 10017001;
const CLUB_TITLE: &str = "Welcome to the Cultivation Club";
const NOT_FREE: &str = "It's free!?$RAh ah......$R;";
/// Production-class jobs that may join the Cultivation Club.
const CRAFT_JOBS: [PcJob; 12] = [
    PcJob::TATARABE,
    PcJob::BLACKSMITH,
    PcJob::MACHINERY,
    PcJob::FARMASIST,
    PcJob::ALCHEMIST,
    PcJob::MARIONEST,
    PcJob::RANGER,
    PcJob::EXPLORER,
    PcJob::TREASUREHUNTER,
    PcJob::MERCHANT,
    PcJob::TRADER,
    PcJob::GAMBLER,
];

/// Farm Manager (11000536), Far East Highway (map 10017000): talks to Mandragora carrot owners, runs the Cultivation
/// Club (20 Giant Wheat to join) and guides members to the secret field.
pub const FARM_MANAGER: EventDef = event_def(11000536, "Script.M10017000.S11000536", EventKind::Npc, farm_manager);

fn farm_manager(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let pet = ctx.with(|w, h| {
            let k = w.pc(h.pc).ok()?.pet?;
            match w.actor(k).ok()? {
                Actor::Pet(p) => p.base.base_data.as_ref().map(|d| d.id),
                _ => None,
            }
        })?;
        if pet == Some(CARROT_PET) {
            return carrot_promotion(ctx).await;
        }
        let (member, job) = ctx.pc_mut(|pc| (pc.c_mask.test_flag(PSTJDFlags::JoinedGardeningClub), pc.job))?;
        if member {
            return guide_to_secret_place(ctx).await;
        }
        if !CRAFT_JOBS.contains(&job) {
            return ctx.say(131, "Hello!! Nice weather!$R;$RThe sun is smiling, and the crops are growing well!$R;");
        }
        ctx.say(131, "A gathering of those who love 'cultivation'$R;The 'Cultivation Club' for production-class jobs only$R;Would you like to join too?$R;$RMembership fee is just 20 'Giant Wheat'!$R;$PThe condition for joining the Cultivation Club$R;is being 'someone who loves cultivation'!$R;$RI'll tell you about a secret place$Rperfect for cultivation$R;")?;
        if ctx.select("Want to join?", "", &["Don't join", "Join!"]).await? != 2 {
            return Ok(());
        }
        if ctx.count_item(GIANT_WHEAT)? >= 20 {
            ctx.take_item(GIANT_WHEAT, 20)?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(PSTJDFlags::JoinedGardeningClub, true))?;
            ctx.say(131, "Thank you~!!$R;$RFrom now on, just talk to me$R;and I'll guide you to the secret place right away!$R;")?;
            return guide_to_secret_place(ctx).await;
        }
        ctx.say(131, "Membership fee is 20 'Giant Wheat'$R;$RApplications are accepted anytime$R;so come whenever you like$R;")
    })
}

/// Offers the warp to a random tile of the secret field.
async fn guide_to_secret_place(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.select(CLUB_TITLE, "", &["Take me to the secret place!", "Not now"]).await? == 1 {
        let x = ctx.random(133, 136)? as u8;
        let y = ctx.random(67, 70)? as u8;
        ctx.warp(SECRET_PLACE, x, y)?;
    }
    Ok(())
}

/// The nutrient promotion for a summoned Mandragora carrot; it ends in a joke and changes nothing.
async fn carrot_promotion(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say(131, "Hello!$R;$RIs that carrot you're carrying healthy?$R;$PIt was specially made at our farm!!$R;$RWe're holding a special nutrient promotion$Rfor produce safely cultivated$Rwithout pesticides!$R;$ROf course, it's free!$R;")?;
    match ctx.select("Want to try it?", "", &["Use it", "Forget it"]).await? {
        1 => {}
        2 => return ctx.say(131, NOT_FREE),
        _ => return Ok(()),
    }
    ctx.play_sound(2030, false, 100, 50)?;
    ctx.say(131, "When pets grow up, their appearance changes too!$R;$RYou know that, right?$R;")?;
    match ctx.select("Want to try it?", "", &["Use it", "Forget it"]).await? {
        1 => {
            ctx.say(131, "Then!!$R;$RFirst, gently bury the Mandragora carrot$Rin the ground$R;$PThen plant the nutrient enhancer beside it$R;$RAfter the nutrient is absorbed by the soil,$Rwait a moment!$R;")?;
            ctx.say(131, "...Wait a moment!$R;")?;
            ctx.say(131, "......Wait a moment!$R;")?;
            ctx.say(131, "...Is it ready now?$R;$RNow grab the leaves of the Mandragora carrot$Rand gently pull...$R;$RHmm hmm......?$R;$PAh...ah! Why...won't it come out......!$RHnng! Hnng! Hnng......$R;$RDamn it......$R;$PAaaaaaah!!!$R;")?;
            ctx.play_sound(4001, false, 100, 50)?;
            ctx.wait(2000)?;
            ctx.play_sound(2220, false, 100, 50)?;
            ctx.play_sound(2766, false, 100, 50)?;
            ctx.play_sound(2445, false, 50, 50)?;
            ctx.wait(2000)?;
            ctx.say(131, "Phew phew......$R;$RPulled it out gently, yes...just like that!$RTaking such a healthy carrot......$R;$PAh ah ah......?$R;$RThe carrot...turned into a radish...$R;$PAh! It failed?$RSeems there was a small genetic$Rmix-up somewhere!$R;$RHehehe?$R;")?;
            ctx.say(131, "Aaaaaah!?$R;$RWasn't there supposed to be safe and reliable ingredients...$R;")
        }
        2 => ctx.say(131, NOT_FREE),
        _ => Ok(()),
    }
}

pub static EVENTS: &[EventDef] = &[BROKEN_CIRCUIT_MACHINE, SIGNPOST, TAILOR_BUTTERFLY, FARM_MANAGER];
