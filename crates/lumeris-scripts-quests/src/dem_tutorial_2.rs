//! DEM Tutorial 2: Lavietta in Downtown and Uptown, Louran's Acropolis City Pass, Sayla's lost-item quest at the
//! Downtown tavern and the EP Increase 100. Lines, menus and gifts: the 2013 recording
//! (docs/trace/race-start-2026-12/dem-tutorial-2.md), translated from its Japanese text.

use futures::future::BoxFuture;
use lumeris_db::global::PcRace;
use lumeris_db::quest::{QUEST_TYPE_TRANSPORT, QuestDb, QuestInfo};
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};

/// Progress of the tutorial in `c_int`: 0 not started, then the values below.
pub const STAGE: &str = "DEM_Tutorial2";
/// Started by Dr. Quark at the end of DEM Tutorial 1.
pub const STARTED: i32 = 1;
/// Lavietta beside the refined lady done: the PC holds the pass.
const GOT_PASS: i32 = 2;
/// Lavietta beside Sayla done: the PC is sent to the tavern quest.
const TO_TAVERN: i32 = 3;
/// Lavietta in Uptown done.
const MET_UPTOWN: i32 = 4;
/// Lavietta beside Sayla again: the tutorial is over.
pub const DONE: i32 = 5;

/// First step of the event navi "DEM Tutorial 2"; step `n` is `NAVI + 10 * (n - 1)`, 4 steps.
pub const NAVI: u32 = 10201340;

/// "[EP] Deliver the Lost Item..." at the Downtown tavern: Sayla's pouch to Grandpa's Child in Uptown.
pub const LOST_ITEM_QUEST: u32 = 14000900;
/// Stand-in for the lost pouch: the 2013 quest item is in no item table this server has.
const LOST_ITEM: u32 = 10025060;
const SAYLA_ID: u32 = 11000078;
const GRANDPAS_CHILD_ID: u32 = 11000081;
/// The Downtown tavern's quest counter group.
const TAVERN_GROUP: u32 = 6;

const ACROPOLIS_PASS: u32 = 10042800;
const EP_INCREASE_100: u32 = 16006201;

const LAVIETTA: &str = "Lavietta";
const UNKNOWN: &str = "???";
const LADY: &str = "Refined Lady from the Lower Town";
const LOURAN: &str = "Louran";
const SAYLA: &str = "Sayla";

/// Adds the tavern quest. EXP, job EXP and gold: the 2013 report (2002, 2002, 33000); EP: 30, as for every EP quest.
pub fn add_quests(quests: &mut QuestDb) {
    let mut q = QuestInfo {
        group_id: TAVERN_GROUP,
        id: LOST_ITEM_QUEST,
        name: "[EP] Deliver the Lost Item...".into(),
        quest_type: QUEST_TYPE_TRANSPORT,
        time_limit: 10,
        required_quest_point: 1,
        min_level: 1,
        max_level: 30,
        race: PcRace::Dem as i32,
        exp: 2002,
        jexp: 2002,
        gold: 33000,
        npc_source: SAYLA_ID,
        npc_destination: GRANDPAS_CHILD_ID,
        ep: 30,
        ..QuestInfo::default()
    };
    q.object_id[0] = LOST_ITEM;
    q.count[0] = 1;
    quests.0.insert(LOST_ITEM_QUEST, q, lumeris_db::data::Dup::LastWins);
}

/// The texts of Sayla and Grandpa's Child for the lost-item quest (2013).
pub const SAYLA_GIVES: &str = "You'll deliver it for me?$R;Thank you very much.$R;";
pub const SAYLA_AFTER: &str = "May everyone be happy...$R;That is what I always wish for.$R;";
pub const CHILD_TAKES: &str = "I've been looking for it$R;all this time. Thank you!$R;";

fn stage(ctx: &mut ScriptCtx) -> Result<i32, ScriptError> {
    ctx.pc_mut(|pc| pc.c_int[STAGE])
}

/// Finishes navi step `done` (1-4) and shows the next one.
fn navi_next(ctx: &mut ScriptCtx, done: u32) -> ScriptResult {
    ctx.navi_quest_completed_up(NAVI + 10 * (done - 1))?;
    if done < 4 {
        ctx.navi_quest_mark_up(NAVI + 10 * done)?;
    }
    Ok(())
}

/// Starts the event navi "DEM Tutorial 2" at its first step (Dr. Quark, end of DEM Tutorial 1).
pub fn start(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.open_navi(NAVI, 1)?;
    ctx.navi_quest_mark_up(NAVI)?;
    ctx.pc_mut(|pc| {
        if pc.c_int[STAGE] == 0 {
            pc.c_int[STAGE] = STARTED;
        }
    })
}

/// A get-message window without a speaker.
fn got(ctx: &mut ScriptCtx, text: &str) -> ScriptResult {
    ctx.say_npc_t(0, 65535, text, " ")
}

/// Lavietta (18001045), Downtown (map 10024000): the first stop, with the refined lady and Louran.
pub const LAVIETTA_LADY: EventDef =
    event_def(18001045, "Script.M10024000.S18001045", EventKind::Npc, lavietta_lady);
/// Lavietta (18001046), Downtown (map 10024000): the second and the last stop, beside Sayla.
pub const LAVIETTA_SAYLA: EventDef =
    event_def(18001046, "Script.M10024000.S18001046", EventKind::Npc, lavietta_sayla);
/// Lavietta (18001048), Uptown (map 10023000): the third stop.
pub const LAVIETTA_UPTOWN: EventDef =
    event_def(18001048, "Script.M10023000.S18001048", EventKind::Npc, lavietta_uptown);

pub static EVENTS: &[EventDef] = &[LAVIETTA_LADY, LAVIETTA_SAYLA, LAVIETTA_UPTOWN];

fn lavietta_lady(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match stage(ctx)? {
            STARTED => {}
            // not seen in 2013: the last line of her step
            GOT_PASS.. => return ctx.say_t(0, "I'll introduce you,$R;so talk to me first!$R;", LAVIETTA),
            // not seen in 2013: what she says to the lady
            _ => {
                return ctx.say_t(
                    0,
                    "Hey, auntie, isn't there$R;anything I can help with?$R;My free time is overflowing,$R;I'm sooo bored.$R;",
                    UNKNOWN,
                );
            }
        }
        let name = ctx.pc_mut(|pc| pc.name.clone())?;
        ctx.say_t(
            0,
            "Hey, auntie, isn't there$R;anything I can help with?$R;My free time is overflowing,$R;I'm sooo bored.$R;",
            UNKNOWN,
        )?;
        ctx.say_t(
            0,
            "Goodness, what a troublesome girl.$R;You've already done everything$R;I needed help with.$R;",
            LADY,
        )?;
        if ctx.select("Call out?", "", &["Yes", "No"]).await? != 1 {
            return Ok(());
        }
        ctx.say_t(0, "...Oh, Lavietta.$R;Looks like you have a visitor?$R;", LADY)?;
        ctx.say_t(
            0,
            "Hm?$R;Ahh! You're my kind!?$R;How rare!$R;Where did you come from!?$R;$PEh, Dr. Quark sent you?$R;Picked up underground?$R;No way, seriously!?$R;$PAn excavated ancient super-$R;weapon... though you seem$R;just like me?$R;$PAre you a latest model like me,$R;called an \"irregular\"$R;and ran away?$R;",
            UNKNOWN,
        )?;
        ctx.say_t(
            0,
            &format!(
                "Oh, I'm Lavietta.$R;Nice name, right?$R;$PA friend I made here$R;gave it to me!$R;$PAnd your name is...$R;{name}$R;...is it?$R;Nice name!$R;$PHey, hey, auntie!$R;Could you issue a pass$R;to this one too?$R;"
            ),
            LAVIETTA,
        )?;
        ctx.select("", "", &["A pass?"]).await?;
        ctx.say_t(
            0,
            "Oh!$R;Right, sorry~.$R;You just got to this town,$R;so you don't know its layout.$R;$PThis is Acropolis City.$R;The town is split into two$R;layers, underground and above.$R;$PUnderground is \"Downtown\"...$R;that is, right here.$R;$PAbove ground is called$R;\"Uptown\"!$R;$PBut you know,$R;to enter Uptown$R;you need a pass.$R;",
            LAVIETTA,
        )?;
        ctx.say_t(
            0,
            "Lavietta, a pass is normally$R;only issued to people$R;who can be trusted.$R;$PYou had a hard time at the$R;tavern to get yours too, didn't you?$R;$PPhilip at the tavern said with$R;a wry smile, \"Well, she's not a bad$R; kid... It's just that she has$R; no sense of direction.\"$R;",
            LADY,
        )?;
        ctx.say_t(
            0,
            "What!?$R;Ugh, come on!$R;I told Philip to keep my$R;getting lost a secret!$R;",
            LAVIETTA,
        )?;
        ctx.say_t(
            0,
            &format!(
                "Hehe, even so, he$R;praised you, you know?$R;That's exactly why I$R;gave you a pass.$R;$P...Now, you.$R;Your name is$R;{name},$R;is that right?$R;$PIf Dr. Quark introduced you,$R;she vouches for who you are$R;to a degree.$R;I trust her, so I will$R;trust you too.$R;$PBut be very careful never to$R;betray her hopes$R;and make her sad.$R;$PWell, it's rude that I alone$R;haven't given my name.$R;"
            ),
            LADY,
        )?;
        ctx.say_t(
            0,
            "My name is Louran.$R;$RI chair the \"Guild Council\"$R;that governs Acropolis City.$R;$PThis town has many adventurers.$R;You too will live$R;as one of them.$R;There is something important for that.$R;$PEarning the trust of$R;the townspeople$R;is very important.$R;$PAcropolis City is a town$R;built on you adventurers.$R;$RBefore I hand you the pass,$R;there is one condition.$R;$PDo not cause trouble$R;in the town.$R;$RKeep to this at least.$R;$PUnderstood?$R;$RThis is the \"Acropolis Pass\".$R;Take good care of it.$R;",
            LOURAN,
        )?;
        ctx.pc_mut(|pc| pc.c_int[STAGE] = GOT_PASS)?;
        // gift: the pass, once; the stage moved on in the line above
        ctx.give_item(ACROPOLIS_PASS, 1, 0, 0)?;
        got(ctx, "(Got the \"Acropolis Pass\"!)$R;")?;
        navi_next(ctx, 1)?;
        ctx.say_t(
            0,
            "Oh, right!$R;Perfect timing!$R;$PThere's a job that earns the$R;townspeople's trust and the$R;money to live on, too.$R;Want to give it a try?$R;$PIt's the kind of job I'm...$R;not so good at myself.$R;$PThere's a girl called Sayla$R;over there. My friend!$R;I'll introduce Sayla along with$R;the job, so follow me!$R;$PI'll introduce you,$R;so talk to me first!$R;",
            LAVIETTA,
        )
    })
}

fn lavietta_sayla(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match stage(ctx)? {
            GOT_PASS => step2(ctx).await,
            MET_UPTOWN => step4(ctx),
            // not seen in 2013: her last lines of the second and the last stop
            TO_TAVERN => ctx.say_t(0, "I've got business, so$R;I'll be in Uptown!$R;See you♪$R;", LAVIETTA),
            DONE => ctx.say_t(0, "I'm off to the lab!$R;See you again♪$R;", LAVIETTA),
            _ => ctx.say_t(0, "See you later!$R;", LAVIETTA),
        }
    })
}

async fn step2(ctx: &mut ScriptCtx) -> ScriptResult {
    let name = ctx.pc_mut(|pc| pc.name.clone())?;
    ctx.say_t(0, &format!("Oh, here you are!$R;Sayla, meet$R;{name},$R;my new friend!$R;"), LAVIETTA)?;
    ctx.say_t(
        0,
        "Oh, hello.$R;My name is Sayla.$R;Are you an adventurer too?$R;$PThis is a good town.$R;Of course it isn't only good,$R;but it is generous enough to embrace$R;people with all kinds of pasts.$R;$PI hope this becomes a place$R;of peace for you too.$R;",
        SAYLA,
    )?;
    ctx.say_t(
        0,
        &format!(
            "Seriously, Sayla, you're so stiff!$R;Well, that's your good point!$R;$P...Oh, right!$R;That thing you were worried about,$R;I think we can ask$R;{name}!$R;"
        ),
        LAVIETTA,
    )?;
    ctx.say_t(
        0,
        "Ah, that's true...$R;I can't ask Lavietta$R;for that job.$R;$PExcuse me, do you have time?$R;The other day I picked up$R;something someone dropped, and I'd$R;like you to deliver it to its owner.$R;",
        SAYLA,
    )?;
    ctx.say_t(
        0,
        &format!(
            "{name}$R;just got to this town$R;so you may not know yet, but$R;adventurers can take \"quests\"$R;at the tavern!$R;$PAnd the request Sayla just made$R;is registered as a \"quest\"$R;at the tavern in east Downtown.$R;$PSo don't take it here directly;$R;it's one more step, but could you$R;take the quest at the tavern?$R;$PThe one called$R;\"[EP] Deliver the Lost Item...\"!$R;$PIn the end you'll come back here$R;to pick up the parcel anyway♪$R;But, but, doing it that way$R;you get a reward afterwards,$R;so it's a good deal♪$R;$PWant to try this quest?$R;"
        ),
        LAVIETTA,
    )?;
    if ctx.select("What to do?", "", &["I'll give it a try", "I won't"]).await? != 1 {
        return Ok(());
    }
    ctx.pc_mut(|pc| pc.c_int[STAGE] = TO_TAVERN)?;
    navi_next(ctx, 2)?;
    ctx.say_t(
        0,
        "Oh, that's a big help♪$R;My friend was in trouble,$R;but I couldn't do anything.$R;$PWhatever else, just try it first!$R;I think that spirit is fine.$R;$PIn this world you can start over$R;pretty easily, after all♪$R;...Unlike over there.$R;$PThen talk to Philip at the$R;tavern... I mean, the tavern$R;master, choose \"Quest Counter\"$R;and you'll be able to$R;take the quest!$R;$POh, but be careful about one thing!$R;If \"Quests Remaining\" is 0$R;you can't take quests.$R;$PQuests Remaining recovers$R;by 1 every 24 hours!$R;$PIf Quests Remaining is 0,$R;take the quest another day.$R;$PI've got business, so$R;I'll be in Uptown!$R;See you♪$R;",
        LAVIETTA,
    )?;
    ctx.select("", "", &["Uptown?"]).await?;
    ctx.say_t(
        0,
        "Oh, right!$R;You don't really know it yet.$R;$PYou can go up to Uptown$R;by the stairs in the north,$R;south, east and west!$R;$PSee you then!$R;",
        LAVIETTA,
    )
}

fn step4(ctx: &mut ScriptCtx) -> ScriptResult {
    // security: the stage moves on before the gifts, so they come once
    ctx.pc_mut(|pc| pc.c_int[STAGE] = DONE)?;
    navi_next(ctx, 4)?;
    ctx.say_t(0, "So, that old man$R;forgot something again...$R;$P...Oh, long time no see!$R;Did Sayla's lost item$R;get delivered safely?$R;", LAVIETTA)?;
    ctx.say_t(0, "Thank you for taking$R;the quest. It was a great help,$R;really.$R;", SAYLA)?;
    ctx.say_t(0, "...?$R;Sayla, what do you mean$R;\"it was\"?$R;", LAVIETTA)?;
    ctx.say_t(
        0,
        "Just now I picked up$R;another lost item,$R;and took it to the tavern...$R;",
        SAYLA,
    )?;
    ctx.say_t(
        0,
        "...Ahh.$R;Well, Downtown has lots of people,$R;so that happens, right!?$R;$PIf you feel like it,$R;why not try it again?$R;$PThe tavern has all kinds of$R;other quests too, so you$R;might want to try them!$R;$POh, right!$R;Take this!$R;",
        LAVIETTA,
    )?;
    // gift: the EP Increase 100 and 1000 gold, once; the stage moved on above
    ctx.give_item(EP_INCREASE_100, 1, 0, 0)?;
    ctx.pc_mut(|pc| pc.set_gold(pc.gold() + 1000))?;
    got(ctx, "(Got the \"EP Increase 100\"!)$R;")?;
    ctx.say_t(
        0,
        "Using it increases the EP$R;you get when you$R;complete a quest!$R;$PWhen your EP builds up,$R;raising your Cost Limit$R;is a good idea♪$R;$PIt seems greetings and such can$R;raise it too, so I recommend$R;that as well.$R;$PThe most efficient way$R;to save up EP is doing$R;quests marked$R;\"[EP]\"!$R;$PMaybe I should raise my$R;Cost Limit soon too...?$R;$POh, right!$R;Aren't you interested in upgrading$R;Arm Parts and Body Parts?$R;$PIf you are, try$R;\"Try Upgrading and Fusion\"$R;in the event navigation♪$R;$PWell, I'm off to the lab!$R;See you again♪$R;",
        LAVIETTA,
    )
}

fn lavietta_uptown(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match stage(ctx)? {
            TO_TAVERN => {}
            // not seen in 2013: her last line of the step
            MET_UPTOWN.. => {
                return ctx.say_t(0, "Well, my business is done,$R;so I'm heading back to Downtown♪$R;", LAVIETTA);
            }
            _ => return ctx.say_t(0, "Oh, what's up!?$R;You came over here.$R;", LAVIETTA),
        }
        ctx.pc_mut(|pc| pc.c_int[STAGE] = MET_UPTOWN)?;
        navi_next(ctx, 3)?;
        ctx.say_t(
            0,
            "Oh, what's up!?$R;You came over here.$R;$PBy the way, did you find$R;the one Sayla wanted$R;the lost item delivered to?$R;$PEh?$R;Grandpa's child?$R;...Ahahaha, I know them.$R;The kid right there,$R;that's the one, see?$R;$PDarn it!$R;Then I could've gone myself!$R;Tehehe, my mistake♪$R;$POnce you finish a quest, make sure$R;to report at the Quest Counter.$R;Otherwise you get no reward!$R;$PYou need money when Dr. Quark$R;makes you new parts, and if you$R;save up EXP and job EXP, Dr. Quark$R;can make you new chips!$R;$PAnd also,$R;finishing quests marked \"[EP]\"$R;increases your EP♪$R;$PIn my old unit I heard it rises$R;a little by piling up lots of combat$R;experience, but it's weird that$R;helping people works better, huh!$R;$PWell, my business is done,$R;so I'm heading back to Downtown♪$R;",
            LAVIETTA,
        )
    })
}
