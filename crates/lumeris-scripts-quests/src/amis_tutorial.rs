//! Amis' tutorial: twelve lessons that start and end with Amis on her airship (map 20081002). The lessons, their
//! NPCs, maps and order follow the game's tutorial; the lines are written for this server.
//!
//! Progress lives in the PC's `Tutorial_Step` flags (one per finished lesson) and `Tutorial_SubStep`: 0 = the
//! current lesson is not started, `n` = stop `n` of the lesson is next, past the last stop = back to Amis. The
//! lesson NPCs are hidden in the NPC data and shown per PC by [`npc_visible`], so they appear only while their stop
//! is next (and some move onto the airship once their lesson is done).

use futures::future::BoxFuture;
use lumeris_db::actor::ActorPc;
use lumeris_db::navi::{NaviDb, StepRef};
use lumeris_db::quest::{QUEST_STATUS_COMPLETED, QUEST_TYPE_GATHER, QUEST_TYPE_HUNT, QuestDb, QuestInfo};
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::TutorialStep;

const SUB_STEP: &str = "Tutorial_SubStep";
/// Bit `i` set once lesson `i`'s Alma gave her reward.
const GIFTS: &str = "Tutorial_Gifts";
/// The event navigation entries of the lessons: category 1, events 6 (lesson 1) to 17 (lesson 12).
const NAVI_CATEGORY: u32 = 1;
const NAVI_FIRST_EVENT: u32 = 6;
const AMIS_ID: u32 = 18001619;
const AMIS: &str = "Amis";
const AIRSHIP: (u32, u8, u8) = (20081002, 13, 20);
const UPTOWN_LANDING: (u32, u8, u8) = (10023000, 94, 137);
const DREAM: (u32, u8, u8) = (50229000, 15, 22);

/// Bawoo Stamp (Event) and the Monster Stamp Collection book.
const BAU_STAMP: u32 = 10051008;
const STAMP_BOOK: u32 = 10029387;
const WARP_KEY_E: u32 = 16000300;
const MILK: u32 = 10002200;
const KITIN: u32 = 10007500;
const HEAL_POTION: u32 = 10000103;
const MAGIC_POTION: u32 = 10000102;
const STAMINA_POTION: u32 = 10000108;
const TINY_ZERO: u32 = 10156400;
const TINY_ZERO_ALMA: u32 = 10156500;
/// Hunt targets.
const CRAWLER: u32 = 10050000;
const MILK_PITCHER: u32 = 10000400;
const KILLER_BEE: u32 = 10040000;
const SAND_CRAWLER: u32 = 10050800;
/// Partner ids of Tiny Zero and its Alma form.
const TINY_ZERO_PARTNERS: [u32; 2] = [20250000, 17460000];

/// The Lv35 job armors of the armor shops opened by the Lv35 armor quest.
const LV35_JOB_ARMOR: [u32; 29] = [
    60001600, 60002300, 60001400, 60002400, 60001500, 60001300, 60000050, 50005500, 50003850,
    50006900, 50012600, 50004100, 50006800, 50007500, 50004600, 50004301, 50007601, 50007700,
    50004700, 50005300, 50005200, 50007000, 50003900, 50007100, 50004000, 50004400, 50007200,
    50007300, 50004500,
];

/// What a stop needs or does besides its lines.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Act {
    Talk,
    /// Gives `n` of an item.
    Give(u32, u16),
    /// Needs one of the Lv35 job armors in the bag.
    Lv35Armor,
    /// Needs Tiny Zero summoned at level 50 or higher.
    TinyZero50,
    /// A hunt quest from [`HUNTS`]: the first talk gives it (the quest window counts the kills), the stop advances
    /// once it is completed and pays its reward.
    Kill(u32),
    /// Advances, then warps the PC.
    Warp(u32, u8, u8),
    /// Gather quest `quest` from [`HUNTS`]: offered first, then takes `n` of an item through the NPC trade window and
    /// pays the quest's reward.
    Trade(u32, u16, u32),
    /// Needs a partner summoned (lesson 3: Tiny Zero, before the Quest Counter lady talks).
    Summoned,
}

struct Stop {
    npc: u32,
    name: &'static str,
    /// Shown with `npc` while this stop is next.
    with: &'static [u32],
    lines: &'static [&'static str],
    act: Act,
    /// Said when the act's need is not met.
    not_yet: &'static str,
}

struct Lesson {
    step: TutorialStep,
    /// The PC level the lesson starts at.
    min_lv: u8,
    /// The navigation step (`naviinfo.csv`) each stop points at, then the one back to Amis once the stops are done.
    navi: &'static [u32],
    /// Amis' lines when the lesson starts.
    intro: &'static [&'static str],
    /// Given once when the lesson starts.
    gift: Option<(u32, u16)>,
    /// Where the PC goes when the lesson starts.
    go: Option<(u32, u8, u8)>,
    stops: &'static [Stop],
    /// Amis' line when the lesson is closed.
    done: &'static str,
    /// Shown on the airship once the lesson is done.
    home: &'static [u32],
    /// The lesson's Alma on the airship and the item she gives once the lesson is done.
    reward: (u32, u32),
}

const fn talk(
    npc: u32,
    name: &'static str,
    with: &'static [u32],
    lines: &'static [&'static str],
) -> Stop {
    Stop {
        npc,
        name,
        with,
        lines,
        act: Act::Talk,
        not_yet: "",
    }
}

/// A hunt stop: `ask` gives the request, `lines` are said once the targets are reached.
const fn hunt(
    npc: u32,
    name: &'static str,
    with: &'static [u32],
    quest: u32,
    ask: &'static str,
    lines: &'static [&'static str],
) -> Stop {
    Stop {
        npc,
        name,
        with,
        lines,
        act: Act::Kill(quest),
        not_yet: ask,
    }
}

/// A hunt quest of the tutorial. The client's quest table (`data/xls/table.dat`, quest.csv) holds them with these
/// ids and names (one flag column per quest); the server's quest data has none, so they are added at start. The client
/// shows a quest by its id, so the ids must match it. EXP and gold are the 2014 screenshot values divided by the
/// 2.25 boost the player had running.
struct Hunt {
    id: u32,
    name: &'static str,
    /// `QUEST_TYPE_HUNT`, or `QUEST_TYPE_GATHER` for an item handed over by trade.
    kind: u8,
    targets: &'static [(u32, i32)],
    min_lv: u8,
    exp: u32,
    jexp: u32,
    gold: u32,
}

const DARK_FEATHER_REQUEST: u32 = 10032037;
const BAU_REQUEST: u32 = 10032038;
const PROTECT_FOREST: u32 = 10032039;
const GET_MY_BAG: u32 = 10032041;
const COLLECTOR_REQUEST: u32 = 10032045;
const FEATHER_FORTUNE: u32 = 12040013;
const MOMO_REQUEST: u32 = 12040014;

static HUNTS: [Hunt; 7] = [
    Hunt {
        id: DARK_FEATHER_REQUEST,
        kind: QUEST_TYPE_HUNT,
        name: "Permintaan Dark Feather",
        targets: &[(CRAWLER, 5)],
        min_lv: 1,
        exp: 1320,
        jexp: 1320,
        gold: 0,
    },
    Hunt {
        id: BAU_REQUEST,
        kind: QUEST_TYPE_HUNT,
        name: "Permintaan Bawoo",
        targets: &[(MILK_PITCHER, 10)],
        min_lv: 1,
        exp: 820,
        jexp: 1093,
        gold: 0,
    },
    Hunt {
        id: PROTECT_FOREST,
        kind: QUEST_TYPE_HUNT,
        name: "Jaga kedamaian di Acronia Forest!",
        targets: &[(CRAWLER, 10), (MILK_PITCHER, 10)],
        min_lv: 1,
        exp: 2111,
        jexp: 2111,
        gold: 1728,
    },
    Hunt {
        id: GET_MY_BAG,
        kind: QUEST_TYPE_HUNT,
        name: "Ambil Tasku!",
        targets: &[(KILLER_BEE, 10)],
        min_lv: 10,
        exp: 1980,
        jexp: 1980,
        gold: 0,
    },
    Hunt {
        id: COLLECTOR_REQUEST,
        kind: QUEST_TYPE_HUNT,
        name: "Pembasmian Sand Crawler!",
        targets: &[(SAND_CRAWLER, 10)],
        min_lv: 15,
        exp: 3522,
        jexp: 3522,
        gold: 0,
    },
    Hunt {
        id: FEATHER_FORTUNE,
        kind: QUEST_TYPE_GATHER,
        name: "Untuk ramalan Dark Feather",
        targets: &[(KITIN, 1)],
        min_lv: 1,
        exp: 67,
        jexp: 67,
        gold: 0,
    },
    // Limit: the 2017 recording shows 5134 EXP for this quest against 12915 for Bawoo's; scaled to BAU_REQUEST's
    // values by that ratio, no 2014 screenshot shows it
    Hunt {
        id: MOMO_REQUEST,
        kind: QUEST_TYPE_GATHER,
        name: "Permintaan Momo",
        targets: &[(MILK, 1)],
        min_lv: 1,
        exp: 326,
        jexp: 434,
        gold: 0,
    },
];

/// Adds the tutorial's hunt quests to the quest table (see [`Hunt`]). No time limit, no quest point.
pub fn add_quests(quests: &mut QuestDb) {
    for h in &HUNTS {
        let mut q = QuestInfo {
            id: h.id,
            name: h.name.into(),
            quest_type: h.kind,
            time_limit: -1,
            min_level: h.min_lv,
            max_level: 255,
            exp: h.exp,
            jexp: h.jexp,
            gold: h.gold,
            // no source/destination NPC: the transport check runs before every NPC script and would answer
            // for the tutorial NPC; the client shows the quest from its own table anyway
            ..QuestInfo::default()
        };
        for (i, &(mob, n)) in h.targets.iter().enumerate() {
            q.object_id[i] = mob;
            q.count[i] = n;
        }
        quests.0.insert(h.id, q, lumeris_db::data::Dup::LastWins);
    }
}

static LESSONS: [Lesson; 12] = [
    // 1. First Time Job (はじめてのおつかい). Lines and staging: the 2017 recording (docs/trace/amis-tutorial-2017/
    // aster-l01.md), translated from its Japanese text.
    Lesson {
        step: TutorialStep::Step1Done,
        min_lv: 1,
        reward: (18001620, 60089900),
        navi: &[2, 5, 6, 7, 8],
        intro: &[
            "Ah... you're finally awake?$R;$PIf you doze off because the$R;lessons are boring, you won't$R;become a fine adventurer.$R;$PWell, I'm bad at the lessons$R;where you move your body,$R;so I can't blame you...$R;",
            "Oh? Where did you get that$R;weapon? ...Mm, it suits you.$R;$PYou may want to swing it around,$R;but first let's review the basics$R;once more... No, it seems you$R;just can't wait to move.$R;$PYour grades are good, so maybe$R;it's time you tried an$R;adventurer's job.$R;$PNot long ago, only people the$R;town trusted could enter the$R;upper area of Acropolis...$R;Uptown.$R;$PAll the adventurers before you$R;came up to Uptown that way.$R;You came at a time when you can$R;enter Uptown from the start.$R;$PThis school for apprentice$R;adventurers floating in the sky$R;was only just built. It used to$R;be a school for some rather$R;unusual children: the Almas.$R;$PYou'll meet the Almas later.$R;I'd be happy if you treated$R;them as friends, not as$R;seniors or juniors~$R;$PTheir ages vary, but they're$R;all a little younger than you.$R;Some are about your age, too.$R;",
            "I sent a girl on an errand to$R;the tavern on the east side of$R;Downtown, but she may have lost$R;her way on the [Acropolis East$R;Bridge]. ...I'm a little worried.$R;\nWould you show her the way$R;for me?$R;",
            "@show 11004762 14 20 1",
            "Primula|{0}You're an adventurer too?$R;What's your name? Hmm...$R;That's a nice name~$R;",
            "Primula|{0}Amis has no sense of direction,$R;right? Getting lost with a$R;friend wasn't just once or$R;twice, was it?$R;\nPrimula|{0}Ahaha, I know, I know.$R;So, where should I guide you?$R;",
            "I asked Dark Feather to run an$R;errand, but she may be lost$R;somewhere. Please guide this$R;child to Dark Feather.$R;$PThis child doesn't know the town$R;yet. I need your help, Primula.$R;",
            "Primula|{0}Dark Feather is the blonde girl$R;in the black dress who's always$R;hugging something like a$R;stuffed doll, right?$R;$POkay! Leave it to me!$R;I'll gather the rumours and$R;find out where she is~$R;",
            "@ask Hear about Event Navigation?|Listen|Don't listen",
            "One Point|Event Navigation can be started$R;from [Event Navi] in$R;[Quest Navi Info] in the menu.$R;$PGo down to [Uptown] with the$R;[Steering Wheel] near Amis, then$R;press [Autorun] in Navigation$R;Info to look for Dark Feather.$R;",
            "@hide 11004762",
        ],
        gift: None,
        go: None,
        stops: &[
            hunt(
                18001641,
                "Dark Feather",
                &[18001642],
                DARK_FEATHER_REQUEST,
                "Now, will you tell me your name?$R;\nAngel Feather|Nice to meet you, I'm Angel.$R;My real name is Angel Feather,$R;but please call me Angel~$R;\n...Oh? You're the adventurer who$R;came to the school the other$R;day? So it was you.$R;$PNice to meet you, let's be$R;friends. I was taught that$R;greetings are important.$R;\nDid Teacher Amis tell you to$R;come looking for me?$R;$PShe always treats me like a$R;child... I can run an errand$R;on my own.$R;\nBut I'm glad you came.$R;At times like this you say$R;'thank you', right?$R;\nAngel Feather|Um, Dark Feather is helping$R;Angel look for the pass$R;Angel lost.$R;\nThat's right, perfect timing.$R;Let's have you help us look$R;for the pass.$R;\nAngel Feather|Yes... Actually, Angel was asked$R;to deliver something to Far East$R;and was about to set out.$R;$PAngel greeted lots of people in$R;Downtown and came here... to the$R;[Acropolis East Bridge].$R;$PWithout the [Pass] Angel can't$R;get through the checkpoint to$R;Far East. Angel checked to be$R;sure, and it wasn't in Angel's$R;pocket...$R;$PThat [Pass] was made for Angel$R;by the lady at the Quest$R;Counter.$R;\nI know. Adventurers help people$R;who are in trouble.$R;$PRight, Willy Doo?$R;\nSo I'd like you to help us$R;help Angel.$R;$PI'll find the lost item with my$R;fortune-telling.$R;\nBut I'm hungry right now and I$R;don't think I can tell fortunes.$R;Hey, go and get me some Kitin.$R;$PKitin comes from the Crawlers on$R;the Acronia Eastern Plains.$R;You'll be fine, right?$R;\n@accept\nThank you. Saying 'thank you'$R;feels nice.$R;\nOh, that's right. You're an$R;adventurer, so I have to ask$R;you properly.$R;\nAngel Feather|Angel learned that the other day$R;too. When you ask an adventurer$R;for something, you ask in the$R;form of a [Quest], right?$R;\nYes... um... I'll ask you now.$R;$PPlease bonk about five$R;Crawlers for me.$R;$PIf you bonk them, you should$R;get some [Kitin].$R;$POne [Kitin] is enough,$R;so bring it to me.$R;\nAngel Feather|Against Crawlers you'll be fine,$R;but you should get ready just$R;in case...$R;$POh, that reminds me, Teacher$R;Amis asked Angel to pick up a$R;package for you.$R;\nAngel Feather|Angel will pray for your$R;success~$R;\nOne Point|Once the quest is complete,$R;go back to Dark Feather to$R;report.$R;$PPress [Autorun] in the Quest$R;window to move to the target$R;map automatically.$R;\nOne Point|Don't forget to equip the$R;equipment you received!$R;",
                &[
                    "Welcome back. How did it go?$R;...As expected!$R;\nAh, right. You're an adventurer.$R;I have to ask properly.$R;$PUm, besides [Hunt Quests] where$R;you bonk monsters, there are$R;[Gather Quests] where you bring$R;what you're asked for. I learned$R;that at school.$R;\nAngel Feather|Yes, Angel learned it too~$R;$PTeacher Amis also said there are$R;[Transport Quests] where you$R;deliver things.$R;$PSo, um, asking you for one$R;[Kitin] now would be...$R;a [Gather Quest]... right?$R;\n...Probably... I think so.$R;Then I'd like to make a new$R;request right away. May I?$R;",
                ],
            ),
            Stop {
                npc: 18001641,
                name: "Dark Feather",
                with: &[18001642],
                lines: &[
                    "Thank you~ Now I can do my$R;feather fortune!$R;$P...munch, munch. Mm, I'm full.$R;\n...'Thank you' is a lovely word.$R;I love it.$R;\nWait a moment. I'll find out$R;where the pass Angel dropped is.$R;\n{326}Feathers... As you grasp the air,$R;catch that one's thoughts$R;for me...$R;\nI saw a man with blue hair$R;wearing red clothes.$R;...Downtown, maybe. I saw a$R;tavern, so surely the east side.$R;\nAngel Feather|Oh, that's right. Is your$R;luggage alright?$R;\nAngel Feather|We'll wait in Downtown, so come$R;once you've sorted your luggage.$R;Angel will be waiting~$R;\n@fade out\nOne Point|Put items you don't use into$R;storage often. If you carry more$R;than your weight or capacity,$R;you can't move.$R;\n@fade in",
                ],
                act: Act::Trade(KITIN, 1, FEATHER_FORTUNE),
                not_yet: "Bring me one [Kitin], okay?$R;Crawlers sometimes drop it.$R;",
            },
            talk(
                18001644,
                "Dark Feather",
                &[18001645],
                &[
                    "According to my fortune, this$R;person should have it...$R;\nJoker's Older Brother|Haa~~... I'm so bored~~...$R;I wish a pretty girl would just$R;fall from the sky...$R;\nJoker's Older Brother|That thing I picked up and ate$R;earlier... maybe it was past$R;its date or something.$R;Uooh, hang in there, stomach...!$R;\nAngel Feather|Mister, what's wrong?$R;Does your tummy hurt?$R;Pain, pain, fly away~$R;\nJoker's Older Brother|Ugh, if that made the pain go$R;away I wouldn't be suffering...$R;Whaaaat!?$R;$POh, oh! Cute girls!$R;One, two...$R;$PThree... one's a guy, huh. Tch,$R;even the guardian is a looker.$R;An unexpected rival...!?$R;\nAre you stupid? I don't really$R;understand what you're saying.$R;$PAnd it's not three of us, it's$R;four. Right, Willy Doo?$R;\nAngel Feather|Is your tummy better now?$R;Um...$R;\nJoker's Older Brother|Ah, pardon me. Someone like me,$R;losing his cool like that.$R;You can call me Joker's Older$R;Brother.$R;$P...Nailed it. I nailed a cool$R;greeting.$R;\nHave you seen a pass to Far East$R;around here? It belongs to this$R;girl. She lost it and she's in$R;trouble.$R;\nJoker's Older Brother|You there, you're helping look$R;for her lost item too?$R;You've got promise!$R;$PYour reliable big brother will$R;help... wait, a pass? Come to$R;think of it, earlier I picked up$R;something like a flyer...$R;$PThis? It's this! There, solved!$R;Congrats! I was going to hand it$R;in later, but I'm glad the owner$R;turned up!$R;\nHe doesn't seem like a bad$R;person. Thank you, you saved us.$R;\nJoker's Older Brother|Well, it was nothing... well,$R;maybe something, but I don't$R;need thanks! Those sparkling$R;eyes full of praise are the$R;best reward!$R;\nAngel Feather|Amazing, Angel admires you.$R;Joker's Older Brother, what$R;kind of work do you do?$R;\nJoker's Older Brother|Well, um, how to put it. Un...$R;I mean, I'm a hero of justice$R;for all of you!$R;$PWhen you're a veteran like me,$R;you get to live freely in this$R;world.$R;$PYou can look up to me! Yes, you$R;too, the one who looks like an$R;apprentice adventurer.$R;\nAngel Feather|Now Angel can go to Far East.$R;Thank you so much, everyone~$R;\nTake care, Angel.$R;\n@hide 18001645\n...Now, let's finish the errand.$R;We'll shop at the tavern right$R;there and hand over the letter.$R;\nJoker's Older Brother|Yeah, off you go.$R;$P...Work, huh. Right...$R;everyone's busy, huh...$R;",
                ],
            ),
            Stop {
                npc: 18001646,
                name: "Dark Feather",
                with: &[],
                lines: &[
                    "Hello. Teacher Amis asked me$R;to hand over a letter... Is there$R;someone called [Philip] here?$R;\nTavern Master|Ah, welcome. Philip is me.$R;Ah, Amis from the school.$R;...So you're her students?$R;$PThat girl too... no, she's a$R;proper teacher now, saying that$R;would be rude.$R;$PWell, Amis said from the start$R;she wanted to be a teacher,$R;not an adventurer...$R;$PAnyway, chit-chat aside, let me$R;take that letter.$R;\nOne more thing. I was asked to$R;buy sandwiches here. This is the$R;shopping list, and the money$R;for it.$R;\nTavern Master|Oh, that too? Got it, I'll get$R;them ready. Have some tea while$R;you wait.$R;\nI love the food Teacher Amis$R;makes too, but the sandwiches$R;here might be a little better?$R;\nTavern Master|Hey now, don't flatter me.$R;I can't give you much of a$R;discount, you know?$R;$PThat school has plenty of good$R;cooks anyway. I'd like to hire$R;them part-time.$R;...And, sandwiches, here you go.$R;$PBy the way, you there. If you're$R;an adventurer, you might come$R;here again.$R;$PNo need to push yourself, but$R;this place introduces all kinds$R;of quests to adventurers.$R;$POnce Teacher Amis allows it,$R;drop by now and then.$R;\nOne, two... yes, it's all here.$R;Thank you! Now, shall we go back$R;to Teacher Amis?$R;\nTavern Master|Thanks, come again.$R;",
                ],
                act: Act::Warp(AIRSHIP.0, AIRSHIP.1, AIRSHIP.2),
                not_yet: "",
            },
        ],
        done: "You two, welcome back.$R;Thank you for the errand~$R;\nDark Feather|I'm back, Teacher Amis.$R;I bought the sandwiches all$R;by myself.$R;$POn the way, Angel lost her pass$R;and was in trouble.$R;$PWe were looking for the pass$R;with Angel, so I'm a little late.$R;$PThe two of us helped her,$R;you know?$R;$PAngel said she was going to$R;Far East, but what job is it?$R;\nI asked Angel Feather to deliver$R;a letter too.$R;$PI gave her a Space-Time Key, so$R;coming back should be quick, but$R;by the sound of it, it might$R;take a little longer...?$R;\n@show 18001642 12 19 1\nAngel Feather|{0}Teacher Amis, I'm back.$R;Angel has returned~$R;\nWelcome back, Angel Feather~$R;\nDark Feather|Welcome back, Angel.$R;That was quick, wasn't it?$R;\nAngel Feather|{0}With the Space-Time Key you$R;gave me, coming back was over$R;in a flash~$R;\nBy the way, did you two make$R;friends with our new student?$R;\nAngel Feather|{0}Yes! They helped us when we$R;were in trouble~ They're very$R;dependable.$R;\nDark Feather|That's it, I had a good idea.$R;$PTo celebrate becoming friends,$R;I'll give you this. Let's keep$R;getting along, okay?$R;$PIt's a stuffed doll that looks$R;just like Willy Doo.$R;\nAngel Feather|{0}Um, please be friends with$R;Angel too.$R;$PWell then, Teacher Amis. Angel$R;still has to help the lady at$R;the counter, so Angel is heading$R;out again~$R;\n@hide 18001642\nNow, shall we grade your first$R;adventure? Hehe, there's no need$R;to be nervous.$R;$PYour score is... 100 out of 100~$R;$PIt seems you've taken your first$R;step as an adventurer safely.$R;$PThis time you helped Dark Feather$R;and the others. I'm so happy~$R;$PNot just Dark Feather: when$R;people in town are in trouble,$R;helping them is an adventurer's$R;job.$R;\n@fade out\nOne Point|Start [Event Navi] from Quest$R;Navi Info in the menu to get$R;navigation to your destination.$R;\n@fade in",
        home: &[18001620],
    },
    // 2. Nice Gift (すてきなおくりもの). Lines and staging: the 2017 recording (docs/trace/amis-tutorial-2017/
    // aster-l02.md), translated from its Japanese text.
    Lesson {
        step: TutorialStep::Step2Done,
        min_lv: 1,
        reward: (18001621, 60045100),
        navi: &[2, 5, 6, 7, 8, 9, 10],
        intro: &[
            "Then, let's begin the lesson~$R;\nToday let's study the 'Airship',$R;which you often see floating in$R;the sky over Acropolis, and which$R;this school uses too.$R;\nAn 'Airship' is, just as the name$R;says, a garden floating in$R;the sky.$R;\nThe roots of the baobab trees$R;that grow on Maimai Island start$R;to float up into the sky after$R;many long years.$R;\nThat is where every Airship$R;comes from.$R;\nMaking them stop at a set height$R;and able to hold a house on top:$R;that's the work of airship$R;craftsmen.$R;",
            "Dark Feather|Why do the baobab tree's roots$R;start to fly?$R;\nGood question, Dark Feather.$R;...But nobody knows yet why$R;they start to fly.$R;\nSomeday, once the research moves$R;on, we may find out why$R;they fly.$R;",
            "@show 18001785 12 22 1\nOh...? It seems someone$R;has come back.$R;\n???|{0}Sniff sniff, a smell I don't$R;know. Who are you?$R;\nWelcome back, Bawoo.$R;This is our new student.$R;\nBawoo, please be good friends$R;with our new student~$R;\nBawoo|{0}Woof! I'm Bawoo.$R;\nBawoo|{0}Are you an adventurer?$R;Are you Teacher Amis' student?$R;\nBawoo|{0}I'm Teacher Amis' student too!$R;We're friends now, please get$R;along with me!$R;\nHehe, Bawoo seems to like you$R;quite a lot.$R;",
            "Oh, that's right, perfect timing.$R;For today's lesson, let's have$R;Bawoo show you the way~$R;\nThere's an airship craftsman on$R;Fareast Main Street. I'd like$R;you to deliver a package to him.$R;\nBawoo|{0}Huh? Wasn't Momo supposed to$R;take the airship craftsman's$R;lunch...?$R;\nThat was the plan... but Momo$R;left before I handed her the$R;sandwiches, and I couldn't$R;catch up with her.$R;\nI was thinking of asking you$R;once you got back, Bawoo.$R;\nI was just teaching about$R;Airships, so would you take our$R;new student along to the$R;airship craftsman?$R;\nBawoo|{0}I know the airship craftsman!$R;\nBawoo|{0}I'm going together with you,$R;right? Nice to be with you!$R;\nOkay then, Bawoo, you hold$R;these sandwiches.$R;\nMomo might be in trouble$R;somewhere on the way. If she is,$R;go along with her.$R;I'm counting on you~$R;",
            "I recommend calling Primula with$R;Event Navigation now.$R;$PYou can also do it after going$R;down to Uptown, but keeping her$R;with you for a while might be$R;a good idea too.$R;",
            "@fade out\n@hide 18001785\nOne Point|The event 'Nice Gift'$R;has started.$R;\nOne Point|Start [Event Navi] from [Quest$R;Navi Info] in the menu to get$R;navigation to your destination.$R;\nOne Point|Open [Event Navi] from [Quest$R;Navi Info] and try starting the$R;navigation for 'Nice Gift'.$R;\nOne Point|Click the navigation's$R;[Autorun] button to start moving$R;to the destination by itself.$R;Go down to Uptown and try it.$R;\n@fade in",
        ],
        gift: None,
        go: None,
        stops: &[
            hunt(
                18001784,
                "Momo",
                &[],
                BAU_REQUEST,
                "???|Hmm, maybe I have to go back$R;once after all...$R;\n???|Ma, mah clumsiness ain't$R;cured yet...$R;\n???|Huh? Who might you...$R;\n@show 18001785 204 242 1\nBawoo|{0}I found Momo~!$R;\nAh... Hello, Bawoo...$R;Ahaha...$R;\nBawoo|{0}Huh, Momo, what's wrong?$R;\nBawoo|{0}Awoo... Momo, and you...$R;I'm a silly Bawoo...$R;\nBawoo|{0}When I jumped on Momo,$R;I made her spill the milk...$R;\nIt's alright, Bawoo. We can just$R;collect milk again, and anyway,$R;Ah went and forgot the$R;sandwiches...$R;\nAh, um, nice to meet you.$R;Ah'm-... no, I mean,$R;I'm called Momo.$R;\nBawoo|{0}Uuu, I did it again. I just$R;can't fix my habit of jumping$R;on people...$R;\nBawoo|{0}Momo, I'm sorry I spilled the$R;milk you were supposed to take$R;to the airship craftsman.$R;\nBawoo|{0}But if I go all the way back$R;to Acropolis for more milk, the$R;hungry craftsman will be in$R;trouble. That's no good.$R;\nBawoo|{0}Um, so... I'd like you two to$R;help me collect milk.$R;...Is that no good?$R;\nNo, no, if it's that kind of$R;work, leave it to me!$R;Of course I'll help~$R;\nCome to think of it, this is the$R;first time we've met~ I study$R;at the school too.$R;\nYou came to the school to study$R;to be an adventurer, right?$R;\nI help out a little too, with$R;the work of handing quests to$R;adventurers!$R;\n...Well, the real work was asked$R;of someone else. I just wanted$R;to try copying it a bit.$R;\nUm, the round white things$R;around here are called$R;'Milk Pitchers'...$R;\nIf you smack Milk Pitchers, they$R;often drop [Milk].$R;\nIf you smack about ten of them,$R;you should collect about one$R;[Milk].$R;\nIf the three of us, me, Bawoo$R;and you, split up and each get$R;one [Milk], it should be enough~$R;\nSo then, first I'll ask you$R;properly: please smack about$R;ten 'Milk Pitchers' for me.$R;\n@accept\nSmack ten Milk Pitchers to$R;collect one [Milk]~$R;\nDon't forget to collect one$R;[Milk], okay? ...Says Ah-...$R;I mean, I mustn't forget$R;either.$R;\nBawoo|{0}Smack ten 'Milk Pitchers', get$R;one [Milk], then call Momo.$R;Got it!$R;\nOne Point|When monsters attack you, your$R;HP goes down. If your HP hits 0,$R;your character collapses and$R;goes back to the save point.$R;\nOne Point|In battle, sit down often to$R;recover so your HP doesn't hit$R;0. Press [Insert] to sit.$R;\nOne Point|You can also recover HP by$R;drinking the [Jerico Potion]$R;that Pururu drop.$R;\nOne Point|After defeating ten Milk$R;Pitchers, talk to Momo. If you$R;report the quest at the Quest$R;Counter, the event won't go on,$R;so be careful.$R;",
                &[
                    "@fade out\n@show 18001785 204 242 1\n@fade in\nPhew, I can finally catch my$R;breath.$R;\nOh right, I should practice my$R;poses and my accent so I don't$R;look like a country girl...$R;$PI keep calling myself 'Ah'.$R;Not 'Ah', 'I'... 'I'...$R;\nThis pose is the most$R;comfortable after all~$R;\nAh, ah, have you collected$R;the milk?$R;\nUm, um... First I have to thank$R;you for smacking ten Milk$R;Pitchers for me!$R;\nGood work~ So then, I'd like to$R;take the [Milk] right away...$R;\nSince we're at it, let me ask$R;this one properly too, as a$R;request to an adventurer~$R;",
                ],
            ),
            Stop {
                npc: 18001784,
                name: "Momo",
                with: &[],
                lines: &[
                    "Okay, good work!$R;I've got it safe and sound!$R;\nBawoo|{0}I collected milk too!$R;Sharing makes it quick~$R;Thank you, both of you!$R;\nThen, milk spills easily,$R;so I'll carry it.$R;\nCould you carry the$R;sandwiches, Bawoo?$R;\nWe're all ready, so let's go$R;together.$R;\nBawoo|{0}All three together! Fareast$R;Main Street is right next door,$R;so we'll be there in no time~$R;\nBawoo|{0}The airship craftsman must be$R;waiting hungry. I'm a Bawoo$R;in a hurry!$R;\n@fade out\n@hide 18001785\n@fade in",
                ],
                act: Act::Trade(MILK, 1, MOMO_REQUEST),
                not_yet: "Then, may I have the [Milk]?$R;Milk Pitchers often drop it.$R;",
            },
            talk(
                18001785,
                "Bawoo",
                &[18001786],
                &[
                    "From here on, watch out for$R;Cockatrices!$R;\nThey're kind of rough birds.$R;If you meet their eyes, they$R;come and peck you.$R;\nMomo|It hurts quite a lot if you get$R;surrounded, so let's be careful$R;as we go.$R;\n@fade out\nOne Point|From here on there are many$R;active monsters that attack you$R;even if you do nothing.$R;$PDefeat the Cockatrices as you go$R;so you don't get surrounded.$R;\n@fade in",
                ],
            ),
            Stop {
                npc: 18001789,
                name: "Bawoo",
                with: &[18001790],
                lines: &[
                    "That's the airship craftsman$R;over there!$R;\nMomo|Sorry to keep you waiting~!$R;Sorry we're late.$R;\nAirship Engineer|Perfect timing. I was just$R;starting to think I was getting$R;hungry.$R;\nAirship Engineer|...Hm? You all look pretty$R;tired. Did the Cockatrices$R;chase you?$R;\nAirship Engineer|Looks like you went through a$R;lot of trouble to bring it.$R;Thank you.$R;\nAirship Engineer|You there, I don't think we've$R;met? A student from Miss Amis'$R;place...$R;\nAirship Engineer|...Ah, an apprentice adventurer$R;student. I see.$R;\nThat's right! This is my$R;new friend!$R;\nMomo|I'll put the milk and the$R;sandwiches in the usual place~$R;\nAirship Engineer|I always put you to a lot of$R;trouble, Momo.$R;\nMomo|Oh, Mr. Walton, you promised$R;not to say that~$R;\nAirship Engineer|Oops, I'm late introducing$R;myself. I'm Walton, an airship$R;craftsman from Tonka.$R;\nMomo|In Tonka, Mr. Walton is called$R;'Gardener', the highest title$R;of the Tonka Meisters.$R;\nTeacher Amis said her dad is an$R;airship craftsman too!$R;\nAirship Engineer|That's right, Miss Amis' father$R;is something like a master$R;to me.$R;\nAirship Engineer|When I got in touch for old$R;times' sake, he started helping$R;out my diet, which was in a$R;bit of a sad state.$R;\nAirship Engineer|By the way, Momo... where's$R;my lunch...?$R;\nMomo|It's in the usual place~$R;Geez, you have to remember it$R;properly. Tsk!$R;\nHuh? Come to think of it, why$R;are you always here,$R;Mr. Walton?$R;\nAirship Engineer|Well, it's embarrassing, but my$R;airship crashed on the way from$R;Tonka to Northern. I shouldn't$R;have pushed it so hard.$R;\nAirship Engineer|In the blink of an eye!!! The$R;materials were all gathered,$R;which made me glad, but then I$R;promised to build 'Airships'$R;in thanks...$R;\nAirship Engineer|As you can see, right now I'm$R;terribly busy building$R;everyone's 'Airships'.$R;\nSo that's why you're always$R;here. Got it!$R;\nAirship Engineer|Oh right, an adventurer who$R;gathered materials for me gave$R;me this too, but I'll never use$R;it, so I'll give it to you.$R;\n|(You received the [Bawoo Stamp]$R;from Walton!)$R;\nIt's a stamp of my face!$R;What is it?$R;\nMomo|Hmm, what could it be? Isn't it$R;best if you hold it? You're an$R;adventurer, after all.$R;\nAirship Engineer|Trying it is quicker than$R;explaining. Go ahead, give it$R;a try.$R;\nOne Point|You can only get the [Bawoo$R;Stamp] once, so be careful not$R;to throw it away by mistake.$R;\nOne Point|Double-click the item to use$R;the [Bawoo Stamp].$R;\nOne Point|After using the Bawoo Stamp,$R;talk to Momo.$R;",
                ],
                act: Act::Give(BAU_STAMP, 1),
                not_yet: "",
            },
            // the recording loads straight into Uptown at the Stamp Counter after these lines
            Stop {
                npc: 18001790,
                name: "Momo",
                with: &[18001789],
                lines: &[
                    "Something got stamped somewhere.$R;The 'Monster Stamp$R;Collection'...?$R;\nBawoo|The stamp went stomp! There are$R;lots of places to stamp, but the$R;stamp from just now is gone...?$R;\nAirship Engineer|That's called a Monster Stamp,$R;a rare item monsters drop once$R;in a while when you defeat$R;them.$R;\nAirship Engineer|It's used up when you use it,$R;but the matching monster's stamp$R;gets stamped into the stamp$R;book adventurers carry.$R;\nAirship Engineer|They say that if you fill this$R;stamp book with stamps, you can$R;get something nice...$R;\nAirship Engineer|For details, I think you should$R;ask at the Stamp Counter in$R;Uptown.$R;\nThere are quite a lot of them.$R;Can you really collect them$R;all...?$R;\nBawoo|There are small groups too.$R;Hmm, I don't really get it.$R;\nBawoo|When you don't know, you just$R;ask someone who knows. Let's go$R;to the Stamp Counter!$R;",
                ],
                act: Act::Warp(10023000, 151, 162),
                not_yet: "",
            },
            Stop {
                npc: 18001787,
                name: "Bawoo",
                with: &[18001788],
                lines: &[
                    "This is the Stamp Counter. It's$R;pretty close to Teacher Amis'$R;school, so I knew where it was!$R;Ahem!$R;\nMomo|I didn't know... Do you know$R;where all the shops in Uptown$R;and Downtown are?$R;\nMomo|I've somehow gotten used to$R;Downtown, but I still get lost$R;in Uptown...$R;\nLet's have the person at the$R;Stamp Counter explain right$R;away! It's best if you're the$R;one who asks.$R;\nHuh? Something seems to have$R;been dropped.$R;\nCafe Stamp Manager|Ah~, sorry about that.$R;Thank you for picking it up.$R;\nCafe Stamp Manager|I meant to pick it up later, but$R;it fell outside the counter, so$R;I just couldn't be bothered...$R;Ufufu!$R;\nCafe Stamp Manager|This is a handy card for the$R;'Monster Stamp Collecting' the$R;tavern just started.$R;\nCafe Stamp Manager|Hehe... let me explain it just$R;a little~$R;\nCafe Stamp Manager|Here I exchange stamp books$R;for prizes~$R;$PCan you see the parts of the$R;'Monster Stamp Collection' that$R;are colored red, yellow and$R;so on?$R;\nCafe Stamp Manager|For example, if you collect all$R;the stamps in the purple part of$R;the stamp book, I can exchange$R;it for a prize.$R;\nOne Point|You can get a Monster Stamp at$R;a set chance by defeating the$R;matching monster.$R;\nOne Point|Collecting stamps gets you cute$R;outfits, furniture and more,$R;so be sure to give it a try.$R;\nCafe Stamp Manager|For beginners at Monster Stamp$R;collecting, I recommend the$R;Plains Stamps. Why not fill the$R;purple part of the stamp book~$R;\nI'll collect lots too!$R;...Ah, isn't it about time$R;Teacher Amis starts to worry?$R;\nMomo|Let's hurry back before we're$R;late and Teacher Amis starts$R;to worry.$R;",
                ],
                act: Act::Warp(AIRSHIP.0, AIRSHIP.1, AIRSHIP.2),
                not_yet: "",
            },
        ],
        done: "@fade out\n@show 18001786 12 21 1\n@fade in\nWelcome back, everyone.$R;...You were late, so I was$R;worried, you know? It seems the$R;job I asked for went safely.$R;\nMomo|{0}I'm sorry. If only I'd noticed$R;sooner that I didn't have the$R;sandwiches...$R;\nIt's fine. I was careless too,$R;so let's both be careful$R;next time.$R;\nBesides, you made the delivery$R;together with Bawoo and our new$R;student, didn't you?$R;\nMomo|{0}Yes!$R;\nMomo|{0}Oh, that's right... Teacher$R;Amis, the airship craftsman$R;gave us a stamp earlier.$R;\nBawoo|{0}The lady at the Stamp Counter$R;taught us about the 'Monster$R;Stamp Collection'!$R;\nHehe, so she taught you about$R;Monster Stamps~$R;\nHave you tried opening the$R;'Monster Stamp Collection'?$R;\nOne Point|Select [Character] in the menu$R;and open it from [Monster Stamp$R;Collection].$R;\nOne Point|Put the cursor on a square and$R;right-click to see which monster$R;drops it.$R;* Secret stamps are not shown.$R;\nLet me see... You should be able$R;to beat Cockatrices and Killer$R;Bees...$R;\nSo how about making it your goal$R;to collect all the 'Plains$R;Stamps' first~$R;\nOnce you've collected the$R;'Plains Stamps', take them to$R;the Stamp Counter and you'll get$R;something nice, I hear.$R;\nMomo|{0}Is that so... Ah didn't know$R;until just now that the Stamp$R;Counter was right next to$R;the school...$R;\nBawoo|{0}Today my clumsiness caused$R;you trouble.$R;\nBawoo|{0}I'm an unskilled Bawoo...$R;But I want to thank you for$R;helping me.$R;\nBawoo|{0}Um... hmm... This is all I can$R;give you as thanks, but please$R;take it!$R;\nBawoo|{0}I brought it with me before I$R;came here, without really$R;knowing what it was.$R;\nBawoo|{0}I still have one more, so that$R;one is yours~$R;\nBawoo|{0}A long time ago, I was a silly$R;Bawoo who didn't know what was$R;good and what was bad.$R;\nBawoo|{0}But Teacher Amis and everyone$R;taught me lots of things, and$R;more people in town say$R;'thank you' to me now.$R;\nBawoo|{0}Dark Feather taught me too:$R;saying 'thank you' and hearing$R;it both make you happy.$R;\nBawoo|{0}Thank you for helping me!$R;I'll become a Bawoo who tries$R;even harder!$R;\nMomo|{0}Bawoo is so positive...$R;Ah'm still always shrinking$R;back.$R;\nMomo|{0}Feelings don't get across$R;unless you put them into words,$R;do they.$R;\nMomo|{0}Well then, I'm off~$R;\n@hide 18001786\n@fade out\nOne Point|The event 'A Big Deal' can$R;now be started.$R;\nOne Point|Open [Event Navi] from [Quest$R;Navi Info] and try starting the$R;navigation for 'A Big Deal'.$R;\n@fade in",
        home: &[18001621],
    },
    // 3. A Big Deal (だいじなおしごと). Lines and staging: the 2017 recording (docs/trace/amis-tutorial-2017/
    // aster-l03.md), translated from its Japanese text. The job-explanation menu loop is read out as one pass over
    // the three job groups.
    Lesson {
        step: TutorialStep::Step3Done,
        min_lv: 1,
        reward: (18001622, 50119600),
        navi: &[2, 3, 4, 5, 6, 7],
        intro: &[
            "Welcome back.$R;\nTo sort out your belongings,$R;ask the [Guild Merchant] on$R;each of the four drawbridges,$R;north, south, east and west,$R;and use the storage.$R;\nWell then, I think it's about$R;time I taught you something new.$R;May I start the lesson?$R;",
            "@fade out\n@show 18001781 14 21 1\n@show 18001782 12 22 1\n@fade in",
            "Then, let's start the lesson.$R;Today Shabotan and Necro Armor$R;will take the lesson with you.$R;\nShabotan, Necro Armor, is this$R;the first time you've met$R;this child?$R;",
            "Shabotan|{0}Um, n-nice to meet you.$R;I'm Shabotan.$R;P-please treat me well.$R;\nNecro Armor|{0}I'm Necro Armor. I'm studying$R;here, aiming to become a knight.$R;I'm counting on you.$R;\nNecro Armor|{0}...Hm, by any chance, are there$R;so many windows open that it's$R;hard for you to see?$R;$PIf so, grab the top edge of a$R;window and move it away. If you$R;don't need one right now, press$R;the round button at its top$R;right and close it.$R;",
            "You're aiming to be an$R;adventurer, so you're just a$R;little junior to Shabotan$R;and Necro Armor.$R;\nThis child isn't used to this$R;place yet, so as seniors,$R;please teach them all sorts$R;of things, okay?$R;",
            "Necro Armor|{0}Guiding people is also a$R;knight's duty. Above all, if$R;Teacher Amis asks, I can't$R;refuse.$R;\nNecro Armor|{0}You may feel grateful for this,$R;you know? But thank the teacher,$R;not me.$R;\nShabotan|{0}What a nice name...$R;I'd be happy if we could be$R;friends~$R;\nShabotan|{0}You may know already, but let$R;me teach you one thing too.$R;If you're ever stuck, type$R;'/help' where you chat and you$R;can look up all sorts of things~$R;",
            "Today's study is about work.$R;\nFor an adventurer, deciding on$R;a job is very important.$R;\nShabotan|{0}A job...? Do you mean things$R;like teachers, or bakers, or$R;tailors?$R;\nNecro Armor|{0}When it comes to jobs, it's$R;the knight. You serve a worthy$R;lord and offer your sword.$R;\nNecro Armor|{0}Protecting the powerless people$R;and earning respect is a$R;knight's duty and glory.$R;Nothing else is in my sights.$R;",
            "What you both say isn't wrong,$R;Shabotan, Necro Armor, but$R;that isn't all of it.$R;\nAdventurers in particular have$R;a few set jobs. You could also$R;call them names for roles that$R;show what you do, I suppose?$R;\nThe easiest way to see it: are$R;you good with weapons like$R;swords and axes, good at magic,$R;or good at making and growing$R;things?$R;\nNecro Armor|{0}What? There are adventurers$R;who aren't good at fighting!?$R;",
            "Being an adventurer isn't all$R;about fighting.$R;\nOf course they can still fight,$R;just a little less well than$R;those who are good at combat.$R;\nAdventurers who aren't so good$R;at fighting trade items, raise$R;animals and plants, and make$R;weapons and armor.$R;\nAdventurers who mainly do$R;these things are called$R;'Backpackers'.$R;\nShabotan|{0}Growing plants sounds a little$R;nice. I'm a Shabotan, so I love$R;talking with plants...$R;",
            "Adventurers who use their bodies$R;are called 'Fighters',$R;$Rand those who use magic are$R;called 'Spell Users'.$R;\nNecro Armor|{0}Ugh, magic...$R;I'm not so good with those guys.$R;\nNecro Armor|{0}No, it's not that I hate them,$R;it's just... shooting from far$R;away is, well, fine, but...$R;\nSome Fighters fight with bows$R;and arrows, too. And some magic$R;users equip a shield and fight$R;with a dagger.$R;",
            "This is a good chance, so you$R;should go and change jobs.$R;\nShabotan, Necro Armor, would$R;you guide this child to the$R;Guild Palace?$R;\nWhile you're at it, go and look$R;at all sorts of work together~$R;\nHere, I've made a handout for$R;the social studies field trip.$R;Look at it and explain all$R;sorts of things, okay?$R;\nShabotan|{0}Y-yes! I'll do my best!$R;\nNecro Armor|{0}Oh, fine... Alright, follow me.$R;I'll show you the way!$R;",
            "@fade out\n@hide 18001781\n@hide 18001782\n@fade in",
            "One Point|The event [A Big Deal]$R;is in progress.$R;\nOne Point|Open [Event Navi] from$R;[Quest Navi Info] and start$R;the navigation for$R;[A Big Deal].$R;",
        ],
        gift: None,
        go: None,
        stops: &[
            talk(
                18001781,
                "Shabotan",
                &[18001782],
                &[
                    "This is called the Guild Palace.$R;They say it's where the people$R;who lead each job are.$R;\nNecro Armor|I'm looking at the handout$R;Teacher Amis gave us, but...$R;\nNecro Armor|Hmm... Teacher Amis worries too$R;much. When it's written in this$R;much detail, I lose any wish$R;to read it.$R;\nNecro Armor, you mustn't...$R;If you don't do it properly,$R;you'll be in trouble later,$R;you know?$R;\nNecro Armor|I have no interest in anything$R;but knights... ah, honestly,$R;it can't be helped.$R;\nNecro Armor|I'll listen seriously, so$R;Shabotan, would you explain it$R;to our new classmate?$R;",
                    "Um, wait a moment. It includes$R;what Teacher Amis said earlier,$R;but...$R;\n'An adventurer's job falls$R;roughly into three groups: the$R;Fighter, Spell User and$R;Backpacker types...'$R;I see, I see.$R;\nNecro Armor|Reading all of it is a pain.$R;Let's explain only the parts$R;that matter.$R;",
                    "Necro Armor|I'll take charge of the$R;Fighters. Listen properly,$R;okay?$R;\nNecro Armor|'Fighters are jobs that fight$R;mainly with skills rather than$R;magic.'$R;\nNecro Armor|'There are four Fighter jobs:$R;the Swordsman with high attack,$R;the Fencer with high defense,$R;the light, nimble Scout and the$R;Archer who attacks from afar.'$R;\nNecro Armor|By the way, I've heard that the$R;Fencer has an advanced job$R;called Knight.$R;\nNecro Armor|If I were to aim for one, it'd$R;be the Fencer. That gets me$R;excited.$R;",
                    "Spell Users, then. I'll read it$R;properly, so listen, okay?$R;...I hope there are no words I$R;can't read.$R;\n'There are four Spell User$R;jobs: the Vates who heals$R;wounds with magic, the Warlock$R;who uses magic and skills,$R;$Pthe Shaman who fights by$R;borrowing the spirits' power,$R;and the Wizard who fights with$R;Neo Magic.'$R;\nThey say Neo Magic is a$R;completely new magic that$R;doesn't borrow the spirits'$R;power and has no element.$R;",
                    "Backpackers, then. I'll read$R;it properly, so listen, okay?$R;\n'There are four Backpacker$R;jobs: the Farmer who grows$R;plants, the Blacksmith who$R;collects ore, the Merchant who$R;does business,$R;$Pand the Ranger who travels$R;the world.'$R;\nNecro Armor|What!? Backpackers aren't good$R;at fighting, are they?$R;\nI think peaceful is nice,$R;though...$R;",
                    "Necro Armor|Ask the Guild Palace guide and$R;they'll tell you where each$R;guild is.$R;\nIf you're going to change jobs,$R;go ahead. We'll wait here until$R;you're done~$R;",
                ],
            ),
            Stop {
                npc: 18001782,
                name: "Necro Armor",
                with: &[18001781],
                // the recording asks どうする？ 転職する / 転職しない; changing jobs leaves the two waiting here
                lines: &[
                    "@ask What will you do?|Change jobs|Don't change jobs",
                    "Shabotan|Then go ahead. We'll wait$R;here until you're done~$R;\n@wait",
                    "Shabotan|Eh, but... Teacher Amis said$R;changing jobs would be better...$R;\nShabotan|I think changing jobs is better,$R;but if you say so...$R;Let's go back to the school$R;for now.$R;",
                ],
                act: Act::Warp(AIRSHIP.0, AIRSHIP.1, AIRSHIP.2),
                not_yet: "",
            },
            Stop {
                npc: AMIS_ID,
                name: AMIS,
                with: &[18001783],
                lines: &[
                    "Welcome back. Did you get to$R;see all sorts of work?$R;\nOh, maybe you didn't change$R;jobs?$R;\nAs your teacher, I think$R;changing jobs is better: you$R;can learn all sorts of skills$R;and magic...$R;\nBut there's no need to hurry~$R;Once you find what you want to$R;do, you can change jobs then.$R;",
                    "@fade out\n@show 18001782 11 21 1\n@show 18001781 14 21 1\n@fade in",
                    "Even if you change jobs, it$R;doesn't mean you can use all$R;sorts of skills and magic$R;right away.$R;\nOne Point|The techniques and magic each$R;job can use are called 'Skills'.$R;$RYou learn Skills by spending$R;Skill Points.$R;$PSkill Points increase through$R;certain events and when your$R;job level goes up.$R;$PWhen your job level goes up,$R;learn all sorts of Skills and$R;try them out.$R;$PSkills can be reset with a$R;'Skill Forget Drink'. It's in$R;the 'Lv30 and under free$R;support items' lineup of the$R;ECO Shop.$R;",
                    "So, as your teacher, I'd like$R;you to build up lots of job$R;experience~ I thought...$R;\nI asked Philip at the tavern,$R;and he's going to set up a$R;Beginner Quest Counter for new$R;adventurers here at the school~$R;\nNow, may we have a word of$R;greeting from the lady of the$R;Beginner Quest Counter?$R;",
                    "Beginner Quest Counter|And so... as introduced, I'm$R;the lady of the Beginner Quest$R;Counter. Nice to meet you~$R;\nBeginner Quest Counter|...Huh, everyone's reaction$R;seems kind of lukewarm?$R;\nUm... the child next to you,$R;is that an assistant or$R;something?$R;\n??????|{0}I want to go adventuring too,$R;so I followed you here to get$R;some work at the Quest Counter~$R;",
                    "...Um, may I have a moment?$R;I'm Amis, the teacher of this$R;school.$R;\nThose two are Shabotan and$R;Necro Armor, and this is our$R;adventurer.$R;\nBeginner Quest Counter|Hmmm... sorry, but I can't give$R;work to a child when I don't$R;know who they are or where$R;they're from...$R;\nTiny Zero|{0}Whaaat!? That's not fair!$R;It's not cabbage, it's$R;discrimination! I'm motivated!$R;I'm so motivated I could burst!$R;",
                    "Necro Armor|{0}...What is with this kid?$R;Throwing them out would feel$R;kind of mean, though...$R;\nShabotan|{0}I think wanting to go on an$R;adventure is real...$R;Teacher Amis, can't we do$R;something for them?$R;\nBeginner Quest Counter|...W-why is everyone so calm$R;when a child suddenly turned$R;into a stuffed doll!?$R;\nTiny Zero|{0}Aaah! I finally managed to$R;turn into an adventurer and I$R;changed back!? Um, uh, like$R;this? Hyah!$R;",
                    "I did explain about the Alma$R;children to the Quest Counter$R;lady beforehand, but...$R;\nBeginner Quest Counter|Um, something about having a$R;heart... Oh! So that's what you$R;meant!?$R;\nBeginner Quest Counter|I thought you were talking about$R;kids who are a little naughty,$R;like monsters...$R;\nTiny Zero|{0}I'll be a good kid! Because I$R;want to be an adventurer!$R;",
                    "The children studying at this$R;school who aren't adventurers$R;are called Almas.$R;\nThey originally had a different$R;form... but each of them came to$R;hold feelings and a heart, and$R;became able to take human form.$R;\nTiny Zero|{0}Me, I was always hearing$R;exciting, fidgety stories from$R;adventurers who happily set off$R;on adventures~$R;\nTiny Zero|{0}I can't stay in this form very$R;long yet, but that's no problem$R;for adventuring, right!$R;",
                    "Tiny Zero, you can't stay in$R;that form for long, can you?$R;But you want to adventure?$R;\nThen, just a small suggestion$R;from me. Tiny Zero, and you$R;too, listen carefully.$R;\nWhat I think is... the reason$R;Tiny Zero can't stay in human$R;form is that you don't really$R;understand what an adventurer$R;is yet.$R;\nSo I think Tiny Zero should$R;study what adventurers are.$R;\nTiny Zero|{0}Huh?$R;",
                    "If Tiny Zero is together with$R;this adventurer, you can go on$R;lots of adventures, and even$R;do work.$R;\nNecro Armor|{0}...Ah, I see.$R;\nBeginner Quest Counter|If it's together with a proper$R;adventurer... then I can give$R;work too.$R;\nSo... would you go adventuring$R;with this child for a while?$R;",
                    "Ah, wait, Tiny Zero. Before$R;that, I want you to make one$R;promise with me.$R;\nYes, a very important promise.$R;You see, Tiny Zero, you're at a$R;very unstable time right now.$R;\nYou may not feel it, but I$R;think it's better not to take$R;human form too often for now.$R;\nIf you go on lots of adventures$R;and learn all sorts of things...$R;you'll naturally be able to$R;stay in human form.$R;\nSo promise me. Until you can$R;naturally stay in human form,$R;please stay in your original$R;form.$R;",
                    "Tiny Zero|{0}Then, starting over... into$R;your belongings... hup!$R;\n|(Tiny Zero jumped into your$R;belongings! ...It feels a little$R;heavier.)$R;\nOne Point|You got Tiny Zero. Summon it$R;as your partner right away.$R;$PTo summon a partner,$R;double-click Tiny Zero in$R;your inventory.$R;$PYou can't summon it while a$R;conversation window is open.$R;$PYou can only get Tiny Zero$R;once. If you throw it away,$R;the tutorial can't go on,$R;so be careful.$R;",
                    "Shabotan|{0}From now on you two adventure$R;together, huh? I'm a little$R;jealous.$R;\nBeginner Quest Counter|Well then, the Beginner Quest$R;Counter is now open for$R;business!$R;$PSummon that child first, then$R;talk to me~$R;\n@fade out\nOne Point|Double-click Tiny Zero in your$R;inventory to summon it, then$R;talk to the Beginner Quest$R;Counter lady.$R;\n@fade in",
                ],
                act: Act::Give(TINY_ZERO, 1),
                not_yet: "",
            },
            // the recording: summon Tiny Zero first, then talk to the counter lady
            Stop {
                npc: 18001783,
                name: "Beginner Quest Counter",
                with: &[],
                lines: &[
                    "Oh, right. To celebrate your$R;debut as an adventurer, I'll$R;give you this~$R;\n|(You received 'Fun BOX 2 (LV 5)'$R;from the Beginner Quest Counter$R;lady!)$R;\nOne Point|If you use the 'snacks' inside$R;Fun BOX 2 (LV 5) while Tiny$R;Zero is summoned, your$R;partner's rank goes up.$R;$PWhen the partner rank goes up,$R;you get 'Growth Points'.$R;$PYour partner gets stronger when$R;you assign these Growth Points.$R;Choose 'Partner' under Character$R;in the menu and check your$R;partner's status.$R;\nI'm sure it has things in it$R;that will help your adventure~$R;",
                ],
                act: Act::Summoned,
                not_yet: "Summon that child first, then$R;talk to me~$R;\nOne Point|Double-click Tiny Zero in your$R;belongings to summon it.$R;",
            },
            hunt(
                18001783,
                "Beginner Quest Counter",
                &[],
                PROTECT_FOREST,
                "To do the work (quests) the$R;Quest Counter hands out, you$R;need Quest Points.$R;\nOne Point|To have a Quest Counter give$R;you a quest, you need Quest$R;Points.$R;$PQuest Points go up by 1 every$R;24 hours, and you can store up$R;to 15.$R;\nI'd like you to take a request$R;to defeat 10 Crawlers and 10$R;Milk Pitchers~$R;\n@accept\nIt seems Crawlers and Milk$R;Pitchers are blocking the road$R;in Acronia Forest and causing$R;trouble... that's the request.$R;\nI'm asking you because I$R;believe you can surely do it~$R;\nIf you report it at another$R;Quest Counter, I'll make you$R;do it over!$R;\nOne Point|Besides following you around,$R;a partner can support you in$R;battle in many ways once you set$R;its 'Easy AI Settings'.$R;$PThe battle policy set in 'Easy$R;AI Settings' turns to 'Follow'$R;automatically when your$R;character is left idle for a$R;while.$R;",
                &[
                    "Good work~ ...Yes, I've$R;confirmed the quest is safely$R;done. Well done! Then, this is$R;your reward.$R;\nAmis|Of course that's not all an$R;adventurer is, but doing quests$R;is the usual way adventurers$R;live, I suppose.$R;\nNow, I've got plenty more work$R;I'd like done, so solve them one$R;after another~$R;",
                ],
            ),
        ],
        done: "@show 18001782 11 21 1\nShabotan|Wow, that's amazing. I see,$R;so that's what working in the$R;human world means.$R;\nShabotan|All I ever did was think about$R;the sun, the wind and the rain$R;and laze around, so it feels$R;amazing to me.$R;\nNecro Armor|{0}Ah, come to think of it, that's$R;right. I'm a knight, so I knew$R;some of it, but I never thought$R;of anything but serving my lord.$R;$PThe human world sure is$R;complicated.$R;\nNecro Armor|{0}Oops, look at the time. I have$R;to study elsewhere too to become$R;a knight. Sorry, but I'll take$R;my leave.$R;\n@hide 18001782\nFor a while, how about trying$R;all sorts of work at the Quest$R;Counter?$R;\nShabotan|U-um... Watching you, I feel$R;like I somehow understand a$R;little about work.$R;\nShabotan|So, as thanks, this. It matches$R;mine, but... will you take it?$R;",
        home: &[18001783, 18001622],
    },
    // 4. Fun Friend (たのしいなかま). Lines and staging: the 2017 recording (docs/trace/amis-tutorial-2017/
    // aster-l04.md), translated from its Japanese text.
    Lesson {
        step: TutorialStep::Step4Done,
        min_lv: 10,
        reward: (18001623, 61022200),
        navi: &[2, 3, 4, 5, 5, 7],
        intro: &[
            "Good work out there.$R;$PDid you open the [Fun BOX 2]$R;you got from the lady at the$R;Beginner Quest Counter?$R;$PIt's full of useful items, so$R;be sure to open it in front of$R;the [Guild Merchant].$R;$PIf your bags get too full, you$R;may not be able to move, so$R;sort out your things often~$R;$PWell then, I'd like to teach$R;you something new.$R;May I start the lesson?$R;",
            "@fade out\n@fade in",
            "You, and Tiny Zero too,$R;do you have a moment?$R;$PNow that the school has its own$R;Quest Counter, you've started$R;doing adventurers' jobs, right?$R;$PSo I think it's about time you$R;learned about [Soul Storage]~$R;",
            "|{0}Soul Storage?$R;Do you know what that is?$R;",
            "@show 18001777 12 20 1",
            "????|{0}I have returned~!$R;",
            "????|{0}Oho, we kept passing each other$R;until now, but you must be the$R;adventurer... I see...$R;hmm... hmm.$R;",
            "Welcome back, Loki~$R;This is the first time you two$R;have actually met, isn't it?$R;",
            "This is Loki.$R;Please be good friends with her,$R;okay?$R;",
            "????|{0}I smell something nostalgic,$R;something happy...$R;Mm, it seems you have a$R;kind heart.$R;",
            "Loki|{0}I am Loki. A pleasure to$R;make your acquaintance~$R;",
            "Loki|{0}Mm, the pleasure is all mine~$R;",
            "Hehe... it's rare for Loki to$R;warm up to someone like that~$R;",
            "Oh, I know~$R;Loki, why don't you study$R;[Soul Storage] with us too?$R;",
            "Loki|{0}Mm, I shall study~$R;",
            "[Soul Storage] means borrowing$R;other people's hearts.$R;$PWhen your heart is about to give$R;in, thinking 'I can't do this$R;alone' or 'being alone is hard',$R;feeling other people's hearts...$R;$P...can let you bring out power$R;beyond your own strength.$R;",
            "Loki|{0}Hmmm... I don't quite get it.$R;So borrowing other people's$R;hearts makes you stronger...?$R;",
            "Loki|{0}Oh, come to think of it!$R;I think I heard such talk at the$R;Downtown shop where I delivered$R;a package for the teacher~$R;",
            "Hehe, I'm sure trying it for$R;real will help you understand$R;faster~$R;",
            "Loki, I have a favor to ask.$R;Could you take them to the$R;[Soul Storage] shop?$R;",
            "Loki|{0}Mm, leave it to me~$R;Come, this way. We're going$R;down to Downtown, so don't get$R;lost~$R;",
        ],
        gift: None,
        go: Some((10024000, 122, 50)),
        stops: &[
            talk(
                18001777,
                "Loki",
                &[],
                &[
                    "This is the [Soul Storage]~$R;...That said, I've never tried$R;it myself, so I don't know the$R;details.$R;\n|{0}Hmm, I see. So the secret is$R;further inside!$R;Let's go in right away!$R;",
                ],
            ),
            Stop {
                npc: 18001778,
                name: "Loki",
                with: &[],
                lines: &[
                    "I am Loki, who delivered$R;Teacher Amis' package the other$R;day.$R;\nEntora|Welcome, you're the girl from$R;the other day. And you there,$R;a new adventurer, I take it?$R;Have you come for Soul Storage?$R;\nMm, Teacher Amis told me about$R;it, but it didn't quite click.$R;\nEntora|Then trying it is best. First,$R;I'll [register your heart].$R;Look into this crystal ball.$R;You over there, too.$R;\n|(Entora registered your$R;[Heart]!)$R;\nEntora|Now your [Heart] can lend$R;strength to other people.$R;$PNext I'll call up the [Hearts]$R;you can borrow... but for that$R;I take a fee: [100 G].$R;\nTell me how it feels once$R;you've tried it~$R;\nOho... indeed, I sense someone$R;else here with you...$R;So this is a heart...$R;\n|{0}Borrowing someone's heart feels$R;kind of floaty and warm!$R;I feel like I can do anything!$R;\nOne Point|When a heart you lent through$R;[Soul Storage] is borrowed by$R;someone, you get base EXP and$R;job EXP.$R;$PYou receive this EXP the first$R;time you log in after 5 AM the$R;next morning.$R;$PWhen you borrow a heart through$R;[Soul Storage], your character's$R;stats go up. Which stats rise$R;depends on the heart owner's$R;job.$R;$PThe closer its level is to$R;yours, the bigger the effect,$R;so borrow hearts and make good$R;use of them.$R;",
                    "@show 18001780 46 75 7\n?????|{0}Ahh, you're still here$R;after all!$R;\n?????|{0}Loki, you're late! How long$R;do you plan to keep the great$R;Umbrella waiting?$R;\nOh!? Oh dear, it seems I took$R;far more time than I meant to.$R;Sorry, Umbrella.$R;\n?????|{0}As long as you get it. I know$R;Teacher Amis asked you, and$R;it's not like I'm angry or$R;anything.$R;\nYet you're pouting... oh!$R;Sorry, sorry. You seemed curious$R;about this one too, so I should$R;have invited you along~$R;\n?????|{0}Wh-whatever! What are you$R;saying! I have other things to$R;do, so don't tease me...$R;geez...$R;\nUmbrella|{0}U-um... so you're the new one?$R;Nice to meet you, I'm Umbrella.$R;Let's get along.$R;\nUmbrella|{0}...It's rude to chat here too$R;long. Let's head back to$R;school.$R;\nBesides, I feel I sort of$R;understand what Soul Storage$R;is now~$R;\n|{0}Me too, me too! It feels like$R;you got all whoosh, way$R;stronger, right?$R;\nUmbrella|{0}Hmm... Soul Storage, huh.$R;Cute hearts, I'd love to collect$R;them... Wait, you borrow them?$R;That's not quite what I$R;pictured.$R;\nUmbrella|{0}Oops, no time for that.$R;Come on, we're going back!$R;",
                ],
                act: Act::Warp(AIRSHIP.0, AIRSHIP.1, AIRSHIP.2),
                not_yet: "",
            },
            talk(
                AMIS_ID,
                AMIS,
                &[],
                &[
                    "@show 18001777 12 20 1\n@show 18001780 14 20 7\nUmbrella went looking for you$R;not long ago... that was quick,$R;wasn't it?$R;\nUmbrella|{0}When the great Umbrella gets$R;serious, it's over in a flash~$R;\nUmbrella|{0}...So, now for the main topic.$R;$PJust now, in west Downtown,$R;there was some guy from the$R;[Allied Knights] moping around.$R;$PI asked him a bit, and he said$R;he had an awful time at a place$R;called [Bee Village].$R;\nLoki|{0}The Allied Knights... you mean$R;those folk in uniforms of$R;different colors?$R;\nThe [Allied Knights] are...$R;$P...soldiers sent by the nations$R;to the north, south, east and$R;west of Acronia to keep the$R;peace in this town.$R;$PLet's see... the ones you see$R;most often are probably the$R;guards protecting the gates to$R;the north, south, east and west.$R;",
                    "Umbrella|{0}Yeah, so that guy went on a job$R;to wipe out the bees in$R;[Bee Village], but it seems he$R;was totally hopeless!$R;How pathetic.$R;\n[Bee Village]... that's the cave$R;full of bees on [Killer Bee$R;Hill] to the west.$R;$PI hear it's also used as a$R;training ground for young$R;adventurers... Maybe that$R;person is just really bad$R;with bees?$R;\nUmbrella|{0}That's pretty pathetic too,$R;but...$R;$P'Why not talk to Philip at the$R;tavern?' ...is what I told him.$R;\nTavern Clerk|{0}Oh? I got that request just$R;now. What good timing~$R;\nHmm, let me think a little.$R;You can use Soul Storage now,$R;and you've grown stronger.$R;Maybe you'd be all right$R;now...?$R;\nTavern Clerk|{0}I think you're strong enough.$R;I'd like to ask you myself.$R;\nI see. When it comes to things$R;like this, I can't always judge,$R;so your advice is a big help.$R;",
                    "I thought about it a bit...$R;but I'd like you and Tiny Zero$R;to take this job.$R;$PAs you are now, by borrowing$R;others' strength through Soul$R;Storage, you should have what$R;it takes to settle this job.$R;\n|{0}Heh heh heh... Leave it to us,$R;Teacher Amis! The two of us$R;will settle it in a snap!$R;\nHehe~ Tiny Zero, please help$R;your partner, okay?$R;\nAnd, Loki.$R;\nUmbrella.$R;\nOnly adventurers and their$R;partners may go out on$R;adventures.$R;\nLoki|{0}Ugh... I understand.$R;But will they be all right...?$R;\nUmbrella|{0}As long as we don't go into$R;the dungeon, watching how the$R;new one works is fine, right?$R;\n|{0}All right, my blood's boiling!$R;Tonight's moon feels dangerous$R;and violent, huh?$R;\nUmbrella|{0}[Bee Village] is a cave, so I$R;don't think you'll see the moon.$R;\nTavern Clerk|{0}Well then, let me make the$R;request official~ This is the$R;job I'm asking of you.$R;\nUmbrella|{0}The great Umbrella will show$R;you the way!$R;\n@fade out\n@hide 18001777\n@hide 18001780\nOne Point|Go down to Downtown from one of$R;the drawbridges in the four$R;directions, and talk to the$R;[Troubled West Faction Soldier]$R;in central west Downtown.$R;\n@fade in",
                ],
            ),
            talk(
                18000396,
                "Troubled West Faction Soldier",
                &[18001779, 18001780],
                &[
                    "Umbrella|Hey, you! The adventurer who$R;took your request is here!$R;\n|{0}Hmph-hmm~ Feel as safe as if$R;you rode a giant apple, and$R;leave it all to us~!$R;\n...Uh, h-hi... hello.$R;Haha... sigh~...$R;\nWe got orders to wipe out the$R;bees swarming in [Bee Village],$R;so a few of us went.$R;$PMy seniors said 'It's easy,$R;you'll be fine!' and I'd just$R;joined the West army, so I$R;wanted to impress them.$R;$PSure, I was scared stiff at$R;first, but the mission was$R;going well, you know?$R;And then...!!$R;",
                    "Suddenly a big blue bee showed$R;up, see? ...Look, right here!$R;$P...Ah, no, I can't show you...$R;but it swelled up thiiis big!$R;$PMy buddies laughed that my butt$R;had turned into three...$R;Boo hoo...$R;\nI'm glad you'll take my request,$R;but... if you see a big blue$R;bee too, don't fight alone.$R;Join forces with your friends.$R;\nHuh, the stuffed toy talks?$R;Marionettes these days are$R;amazing.$R;\nWell, it's better than being$R;alone, I guess.$R;\n...Oh, I know! As thanks for$R;taking my request, I'll give$R;you these.$R;\n|(You received from the Troubled$R;West Faction Soldier: 10 [Heal$R;Potion], 10 [Stamina Potion],$R;10 [Magic Potion] and 3 [Space$R;Time Key]!)$R;",
                ],
            ),
            hunt(
                18000396,
                "Troubled West Faction Soldier",
                &[18001779, 18001780],
                GET_MY_BAG,
                "Heal Potions restore HP, Stamina$R;Potions restore SP, and Magic$R;Potions restore MP. They don't$R;taste great, though.$R;$PUse a Space Time Key when you$R;come back from [Bee Village].$R;\nOne Point|Before going to [Bee Village],$R;check your equipment and$R;whether you've assigned your$R;stat points.$R;$PYou can reset your stats with a$R;[Status Forget Drink] or at the$R;[Fortune Teller] in north$R;Downtown.$R;$PYou can get the [Status Forget$R;Drink] free from the [Free$R;support items for Lv30 and$R;under] in the ECO SHOP.$R;$PTry out various stats and assign$R;the ones that suit you~$R;\n@accept\nLoki|Good luck, I'm cheering for$R;you~ With Soul Storage, many$R;people's hearts will help you!$R;\nUmbrella|Be careful, okay?$R;\nDid you take the [Potions] and$R;the [Space Time Keys]? Coming$R;back, use a [Space Time Key]$R;to return.$R;\nOne Point|In the [Bee Village] dungeon,$R;besides [Killer Bees] there are$R;monsters called [Chibee] and$R;[Wasp], and a dungeon boss$R;called [Stinger]. Be careful.$R;$PIf your HP, SP or MP runs low$R;in the dungeon, use a potion$R;without hesitation.$R;If your HP hits 0 and you fall,$R;you go back to your save point.$R;$PIf you run short of potions, the$R;[North Stall Clerk], north of$R;the stalls in central Downtown,$R;sells them.$R;",
                &["Tavern Clerk|{0}So you finished the job safely.$R;Good work~ Now, take your$R;reward.$R;"],
            ),
        ],
        done: "Welcome back. I heard you$R;settled the job at$R;[Bee Village].$R;$PYou've gotten quite strong~$R;It hasn't been long since you$R;came to this school, yet you$R;keep growing tougher and$R;tougher.$R;$PAs a teacher I'm happy... but$R;thinking it brings your$R;graduation closer makes me$R;a little lonely.$R;\n@show 18001780 17 14 6\nDark Feather|Teacher Amis, I'm back~$R;And to you it's 'welcome$R;back', I suppose?$R;\nBawoo|Tiny Zero and Loki are here$R;too! Come play with us~!$R;\nShabotan|...Welcome back, everyone.$R;What kind of adventure did$R;you have this time?$R;\n|{0}Heh heh~ I wish you could've$R;seen it! The big triumph of$R;my partner and me~$R;\nLoki|Mm-hm. I didn't actually see$R;the fighting myself, but being$R;able to borrow other people's$R;hearts is amazing~$R;\nDark Feather|Hey, Tiny Zero. Did you fight$R;too? Weren't you scared?$R;\nShabotan|Yes... that's amazing.$R;My legs would freeze up$R;from fear.$R;\n|{0}Oh, it was nothing...$R;well, maybe a little?$R;But it's not just me, my$R;partner is amazing too.$R;It really surprised me!$R;\nUmbrella|{0}Sure, I think they're pretty$R;good and all... Wh-what,$R;Loki?$R;\nLoki|Heh heh, nothing at all~$R;Just, to be a little nosy:$R;Umbrella, you could praise$R;others a bit more honestly~$R;\nUmbrella|{0}I, I...! I have other things$R;to do! See you later!$R;\n@hide 18001780\nNow, everyone.$R;\nThat's all for today's lesson.$R;Let's take a little break.$R;$PBy the way, I've heard there are$R;still lots of monsters in [Bee$R;Village], and it's a good place$R;for new adventurers to gain$R;experience.$R;$PThere seem to be requests too,$R;so exploring [Bee Village] for a$R;while might be a good idea~$R;\nTavern Clerk|{0}That's right, a few new quests$R;have come in too, so get to$R;work on them! I'm counting on$R;you all~$R;\nLoki|Mm, someday I too want to go$R;on adventures like that...$R;$PAh, it's not really to mark$R;seeing something wonderful, but$R;as a token of our friendship,$R;please accept this~$R;",
        home: &[18001623],
    },
    // 5. Exciting Trip (わくわくとたびだち). Lines and staging: the 2017 recording (docs/trace/amis-tutorial-2017/
    // aster-l05.md), translated from its Japanese text.
    Lesson {
        step: TutorialStep::Step5Done,
        min_lv: 15,
        reward: (18001624, 60045400),
        navi: &[2, 3, 4, 5, 7, 7],
        intro: &[
            "Well then, I thought it's about$R;time I taught you something new.$R;May we start the lesson?$R;",
            "@fade out",
            "So, the baobab tree that is a$R;hundred years old...$R;",
            "@show 18001624 12 20 1",
            "@show 18001776 14 20 1",
            "@fade in",
            "Oh, welcome back, dear.$R;Is this your first time meeting$R;Balulu and Cockko?$R;\nOur friend here is studying at$R;this school as an adventurer.$R;",
            "? ? ?|{0}Oh, hey there.$R;\nBalulu|{0}I'm Balulu.$R;Well, introducing myself all$R;over again is kinda awkward.$R;$PI've heard about you from$R;Loki.$R;\nCockko|{0}Um... so... Pii's name is$R;Cockko.$R;Um... nice to meet you.$R;",
            "Balulu is from Maimai Island,$R;and she's seen the baobab trees$R;that airships are made from with$R;her own eyes.$R;$P...I went there once too, on a$R;home visit, you know?$R;\nBalulu|{0}W-what's my mom got to do with$R;anything!?$R;Ugh... embarrassed right off$R;the bat.$R;",
            "Cockko may be a little bit of a$R;baby, but she's a very kind$R;girl. Don't scare her too much,$R;okay?$R;\nBalulu|{0}Yeah. Cockko gets way too scared$R;of stuff. ...Well, everybody's$R;scared of something, yeah,$R;all kinds of things...$R;\nCockko|{0}Big sis Balulu doesn't tell$R;scary stories, so Pii loves her~$R;\nBalulu|{0}Ah, yeah.$R;Um, shouldn't we be getting back$R;to the lesson, Teacher Amis?$R;\nRight... I'm not very good with$R;scary stories either, I guess.$R;",
            "Now then, shall we get back to$R;the lesson~$R;You study with us too, okay?$R;\nAs I taught you before, an$R;airship garden is, just as it$R;says, a garden that flies in$R;the sky.$R;$PYou can even build a house in$R;the garden. Some decorate it$R;beautifully, and some seem to$R;use it as a place to keep their$R;things.$R;\nCockko|{0}A house...$R;Pii wants to decorate the inside$R;of the room with dolls, flowers,$R;and lots of stickers...$R;\nBalulu|{0}Hmm, I'm not great at fiddly$R;decorating, but remodeling the$R;garden, or putting a kitchen$R;outside and having a barbecue$R;sounds kinda fun.$R;",
            "Compared to when I was a child,$R;the craft of making airships has$R;advanced, and there are more$R;airship craftsmen now...$R;$PSo nowadays, most adventurers$R;have an airship of their own.$R;\nHehe, actually, I have a little$R;present for you.$R;\nI thought it was about time you$R;had an airship of your own...$R;$PSo I asked Mr. Wharton to make$R;an airship for adventurers~$R;\n...Do you remember delivering a$R;lunch box to Mr. Wharton, the$R;airship craftsman on Fareast$R;Main Street?$R;$PHe got in touch to say your$R;airship is ready, and asked me$R;to tell you to come pick it up.$R;",
            "Cockko|{0}Airship~ airship~$R;Pii wants to see it too...$R;\nBalulu|{0}Huh... come to think of it,$R;didn't you say your family runs$R;an airship engineer's workshop$R;or something, Teacher Amis?$R;\nNormally, to make an airship$R;you need to gather all kinds of$R;materials, but...$R;$PWhen I consulted the furniture$R;merchant who helped us furnish$R;the school, he said, 'I want$R;adventurers to have airships.'$R;$PHe kindly offered all sorts of$R;support, and thanks to that I$R;can give you an airship as a$R;present~$R;",
            "So, this is a favor I'd like to$R;ask: when you go to pick up the$R;airship, would you take Balulu$R;and Cockko along with you?$R;\nThe two of them... Cockko most$R;of all, seem interested in$R;airships...$R;\nI'd like you to take them on a$R;field trip~ Could you do that$R;for me?$R;\nBalulu|{0}Oh, is that okay?$R;Well, Fareast Main Street$R;should be safe enough...$R;\nCockko|{0}The bros around there are$R;rough... be careful.$R;",
            "Then, could you hand this$R;letter to the airship craftsman$R;for me?$R;\nCockko|{0}A letter!$R;Pii wants to carry it.$R;\nThen I'll leave the letter with$R;Cockko, okay?$R;Be careful not to lose it.$R;\nBalulu|{0}Cockko, hold my hand tight so$R;you don't get lost, okay?$R;\nCockko|{0}Okay!$R;",
            "One Point|The event 'Exciting Trip'$R;has started.$R;$PYou can get navigation to your$R;destination by starting it from$R;[Event Navi] in Quest Navi Info$R;in the menu.$R;$POpen [Event Navi] from$R;[Quest Navi Info] and start the$R;navigation for 'Exciting Trip'.$R;",
        ],
        gift: None,
        go: Some(UPTOWN_LANDING),
        stops: &[
            talk(
                18001769,
                "Cockko",
                &[18001768, 18001767],
                &[
                    "Balulu|...I can hear someone crying.$R;Ghosts in broad daylight...$R;Nah, no way.$R;Must be my imagination...$R;\nAh... over there.$R;A girl is crying.$R;\n...What's wrong?$R;Come over here.$R;\nCrying Girl|{0}Uu... waaaaaah.$R;Mommy, mommyyy...$R;\nWhat's wrong?$R;Does it hurt?$R;Where's your mommy?$R;\nCrying Girl|{0}Waaaah...$R;Waaaaah!$R;\nU-um...$R;Please don't cry... if you cry$R;that much, Pii is going to...$R;",
                    "@fade out\nBalulu|...Ah, geez.$R;If you start crying too,$R;Cockko, we'll get nowhere.$R;Hey you, wait here a sec.$R;\n@fade in",
                    "Balulu|Hey kiddo, what's wrong?$R;Did you lose your mom?$R;\nBalulu|Come on, with your nose all$R;runny like that, you're ruining$R;that cute face.$R;\nBalulu|If you just keep crying, your$R;mom won't know it's you even if$R;she comes looking, y'know?$R;\nBalulu|...There, there. You're a pretty$R;tough kid, huh?$R;So, what happened?$R;\nBalulu|......Mm.$R;Mm, ...I see, I see.$R;$P...You found some pretty$R;flowers and were picking them$R;to give to your mom.$R;\nBalulu|Kiddo, that's really good of$R;you. You love your mom, huh?$R;",
                    "Big sis Balulu, amazing...$R;She stopped crying.$R;\nBalulu|It's no big deal.$R;I've got little ones at home,$R;so I'm used to looking after$R;kids.$R;\nBalulu|Oh, you've got a whole bunch!$R;Bring those to your mom and$R;I bet she'll be real happy!$R;$PSo, where's your home?$R;Ah, over by East Cape, huh.$R;\nBalulu|Looks like this kid got$R;separated from her parents and$R;got lost. She says she lives on$R;East Cape, so it's a bit of a$R;detour, but...$R;\nCan we take her home?$R;Pii can't just leave her like$R;this...$R;\nBalulu|You didn't even flinch.$R;I thought you'd complain at$R;least once, but you're quite$R;something. Just like Loki said.$R;",
                    "@fade out\nThank you...$R;She gets to go home. I'm so$R;glad~$R;\nOne Point|[East Cape] lies further east$R;along Fareast Main Street.$R;$PYou can get navigation to your$R;destination by starting it from$R;[Event Navi] in Quest Navi Info$R;in the menu.$R;$POpen [Event Navi] from$R;[Quest Navi Info], start the$R;navigation for 'Exciting Trip'$R;and try [Autorun].$R;\n@fade in",
                ],
            ),
            talk(
                18001771,
                "Balulu",
                &[18001772],
                &[
                    "@show 18001767 195 66 2\nSo this is the village on$R;East Cape.$R;\nCockko|Big sis Balulu, over there...$R;\n? ? ?|{0}Ah......$R;She's not back here either...$R;It's because I took my eyes$R;off her...!$R;\nCockko|U-um...$R;This girl's...$R;",
                    "@show 18001770 194 65 2\nCrying Girl|{0}Mommyyy!$R;Waaaaaaah!$R;\nGirl's Mother|{0}...!!$R;You're safe!$R;You came back to me...$R;$PYou... did you all bring my$R;daughter here?$R;Thank you, thank you so much...!$R;\nCockko|I'm so glad...$R;\nIt's a good thing the one who$R;found her was an adventurer like$R;this one, but you shouldn't take$R;your eyes off a kid, y'know.$R;$PWell, kids usually just run off$R;somewhere on their own...$R;",
                    "Crying Girl|{0}*sniff*... Um, Mommy.$R;This... is for you...$R;\nGirl's Mother|{0}...!$R;What pretty flowers.$R;Thank you... but what makes me$R;happiest is that you came home$R;safe.$R;$PAdventurer, everyone, thank you$R;so very much.$R;\nGirl's Mother|{0}If it's no trouble, I'd like$R;you to accept a small token of$R;my thanks.$R;\nEh, no, it really wasn't a big$R;deal...$R;\nCockko|...I wonder if mommy is$R;doing okay...$R;\nI don't get to see my mom much$R;either... wait, now's not the$R;time to get all sentimental.$R;\nPlease give the reward to this$R;adventurer here, not to us.$R;",
                    "|(From the girl's mother you$R;received 10 [Heal Potion],$R;10 [Magic Potion] and$R;10 [Stamina Potion]!)$R;\nGirl's Mother|{0}Please take these too.$R;My husband is an adventurer$R;and collected them, so I'm sure$R;they'll be useful.$R;$PDouble-click a potion to recover$R;HP, MP or SP. Use them if you$R;get into danger on your$R;adventures.$R;\n|(From the girl's mother you$R;received 10 [Spider Wine] and$R;1 [Earth Spider Stamp (Event)]!)$R;",
                    "Girl's Mother|{0}I don't really know how stamps$R;are used, but Spider Wine can$R;be used at a Quest Counter.$R;\nGirl's Mother|{0}You can use a Quest Counter$R;through the liquor store clerk$R;who's visiting over there on$R;business.$R;$PI've given you a lot of thanks,$R;but can you carry it all?$R;If your weight or capacity is$R;full you won't be able to move,$R;so sort your bag often.$R;$PI hear the [Guild Merchant] in$R;each town will keep your things$R;for you.$R;\nGirl's Mother|{0}This is all the thanks I can$R;offer, but thank you, truly.$R;\nGirl's Mother|{0}Now, don't wander away from$R;mommy's side on your own, okay?$R;...Come, let's go home.$R;Let's have stew tonight~$R;\n@hide 18001770\n@hide 18001767",
                    "Phew, first off, the kiddo got$R;home. That's a relief.$R;So, shall we go see the airship$R;craftsman?$R;\nOne Point|At the [Business Trip Cafe]$R;you can use the Quest Counter.$R;$PTake the gather quest 'Spider$R;Wine Gathering', deliver$R;[Spider Wine], and try out the$R;[Business Trip Cafe].$R;",
                ],
            ),
            talk(
                18001773,
                "Balulu",
                &[18001774],
                &[
                    "This is the place.$R;Most of our students have come$R;here a few times to deliver$R;lunch boxes.$R;\nCockko|Hello, airship bro~!$R;\nAirship Craftsman|Oh, Ms. Amis' kids.$R;And you're the new adventurer$R;who came by the other day.$R;\nCockko|Airship bro, um, um.$R;A letter from Teacher Amis...$R;\nAirship Craftsman|Ah, that must be it.$R;Thanks, let's see... yeah,$R;good timing.$R;\nAirship Craftsman|Your airship is ready. Here's$R;the [Airship Key] that starts$R;it. Take good care of it.$R;",
                    "Airship Craftsman|Oh, that's right!$R;The [Big Collector Merchant] is$R;visiting the Acronia Eastern$R;Plains. If you've got no plans,$R;why not go say hello?$R;$PIt's thanks to him that$R;adventurers can get airships$R;more easily now.$R;\nCockko|A little old man?$R;Pii has seen him!$R;\nAh, that easygoing guy who's$R;like a hobby with legs.$R;I think I know who you mean.$R;\nCockko|Then let's go see him!$R;Thank you!$R;\nAirship Craftsman|Yeah, give my regards to Miss$R;Amis. And... to the airship's$R;new owner: make your garden$R;pretty and fun!$R;",
                ],
            ),
            hunt(
                18000395,
                "Big Collector Merchant",
                &[18001775, 18001776],
                COLLECTOR_REQUEST,
                "Balulu|This is the guy.$R;\nCockko|Hello!$R;\nHo ho, hello there.$R;Are you kids adventurers?$R;\nOh, you there... your name?$R;...I see. A fine name, isn't it?$R;$PThe airship craftsman sent you?$R;...Wharton, eh.$R;$PWell, fine... I see promise in$R;you as an adventurer. It's not$R;urgent, but there's something$R;I'd like to ask of you, my boy.$R;$PWhat do you say, will you take$R;it on?$R;\n|I'm all set and ready to go!$R;Set, get, bright and right!$R;Let's do our best, partner!$R;\nBalulu|What'll you do? He said it's$R;not urgent, so going to sort$R;your bag first is an option$R;too, I think.$R;\nReady now, my boy?$R;...Then let me explain the job.$R;$PIf you head south from here,$R;there's a place called [Lake$R;Utena]. Actually, I'd like to$R;do business in the [South Utena$R;Settlement] past Lake Utena.$R;$PBut at Lake Utena there are$R;lots of Coccors that nibble my$R;wares, and Sand Crawlers that$R;tangle my carriage wheels.$R;$PI've asked another adventurer to$R;take care of the Coccors, so I'd$R;like you to deal with the Sand$R;Crawlers. Will you take it on?$R;\n@accept\nThen I'm counting on you.$R;\nBalulu|Alright, my bat's gonna roar!$R;Gotta show off a little...$R;\nAh, wait a moment. Balulu and$R;Cockko there, you two stay$R;behind.$R;\nBalulu|Whaaat!?$R;C-come on, that's not fair!$R;\nCockko|Pii wants to help too...$R;\nNo, no, you two. Teacher Amis$R;asked me not to let you do$R;anything dangerous.$R;\nBalulu|Haa, can't be helped.$R;Guess we'll have to leave it$R;to you.$R;\nSorry, but I'm counting on you.$R;I'm in no hurry, so if it seems$R;hard, another day is fine too.$R;More haste, less speed, eh?$R;$PAnd don't forget: report the$R;finished job to ME, my boy!$R;\nOne Point|[Lake Utena] lies south of the$R;Acronia Eastern Plains.$R;Before you go to beat the Sand$R;Crawlers, check your partner's$R;[Easy AI Settings].$R;$P[Easy AI Settings] opens by$R;choosing [Partner] from$R;[Character] in the menu.$R;Set it to [Master Priority].$R;$POpen the [Fun BOX 2 (LV 15)] and$R;you'll find a [Talisman of$R;Attack +1] and a [Talisman of$R;Defense +1] for your partner.$R;$PWith Tiny Zero summoned, double-$R;click both talismans to equip$R;them on Tiny Zero.$R;",
                &[
                    "Oh, splendid work, my boy!$R;Now things will be easier to$R;get around for a while.$R;\nGive it a while and the Sand$R;Crawlers will multiply again,$R;but then I'll just ask another$R;adventurer.$R;$PWell, this was a sudden request,$R;not even a proper quest. I can't$R;thank you with money, so let me$R;give you this instead.$R;You got an airship, didn't you?$R;",
                    "|(You received a [Drawer] from$R;the Big Collector Merchant!)$R;\n|(...Hm? There was a stamp inside$R;the drawer! You got 1$R;[Giant Crawler Stamp (Event)]!)$R;",
                    "Put a drawer in your airship$R;and you can store your things$R;in it. Quite the handy item.$R;$PIt's separate from the Guild$R;Merchant's storage: your very$R;own secret box, my boy!$R;\nBy the way, does your airship$R;have a house? Talk to any$R;[Furniture Craftsman] and you'll$R;get a [Small House], so$R;remember that!$R;$PAnd can you carry all your$R;things? If your weight or$R;capacity fills up, you can't$R;move.$R;$PThe [Guild Merchant] in every$R;town keeps your things for you,$R;so when your bag gets heavy,$R;talk to a [Guild Merchant].$R;\nOh yes, I've left a few jobs for$R;new adventurers at the Quest$R;Counter. I'd be glad if you did$R;them when you have time, my boy!$R;",
                ],
            ),
            Stop {
                npc: 18000395,
                name: "Big Collector Merchant",
                with: &[18001775, 18001776],
                lines: &[
                    "Cockko|Good work~!$R;Shall we go back to school...?$R;\nBalulu|Not bad at all.$R;Dang, I wanted to go wild a bit$R;too. Still, I can't go breaking$R;Teacher Amis' rules.$R;$PAnyway, let's head back to$R;school and report to Teacher.$R;...Good work out there.$R;",
                ],
                act: Act::Warp(AIRSHIP.0, AIRSHIP.1, AIRSHIP.2),
                not_yet: "",
            },
        ],
        done: "@show 18001776 14 20 1\nWelcome back, dear.$R;Welcome back, everyone.$R;Did you get your Airship Key?$R;\nCockko|{0}Um, Teacher.$R;Before we got the airship,$R;actually...$R;\nSo that's what happened.$R;You're all so good~$R;\nCockko|{0}But Pii couldn't do anything.$R;Pii couldn't even make the$R;crying girl stop crying...$R;\nOh, is that really so?$R;From what I heard just now,$R;I don't think so at all.$R;\nWhat do you think, you and$R;Balulu?$R;\nBalulu|What's there to think? It was$R;Cockko who found the crying kid.$R;And she's the one who said she$R;wanted to help.$R;$POn my own I wouldn't have$R;noticed and would've walked$R;right past. Don't you think so$R;too?$R;\nCockko|{0}Big sis Balulu...$R;\n|That's right!$R;Everyone's good at different$R;things, so if you can help with$R;what you're good at, that's$R;plenty, right?$R;$POn that point, I'm always$R;striking cute poses to cheer you$R;up, and doing great in battle~$R;\nCockko|{0}Thank you...$R;You're amazing too~$R;\nBalulu|Hmm... the first half was nice,$R;but that one sure is a smooth$R;talker.$R;$PCan't hate it, though, so it's$R;no problem, but...$R;\nOh, class is almost over.$R;Cockko, you're helping out in$R;Downtown, aren't you?$R;Don't be late.$R;\nCockko|{0}Oh, that's right!$R;Pii's off~!$R;\n@hide 18001776\nBalulu|Still, there sure are odd folks$R;out on the plains nearby.$R;$PSay, Teacher Amis, do you know$R;that tiny merchant on the East$R;Plains?$R;\nAh, the little big merchant...$R;I mean, the Big Collector$R;Merchant.$R;$PHe's the big-shot furniture$R;merchant who's trying to spread$R;airships among adventurers.$R;$PThough he leaves all his work to$R;his staff and his children, and$R;says he now supports adventurers$R;just as a hobby...$R;\nBalulu|Huh... I guess it's really true$R;you can't judge people by how$R;they look.$R;\nHe gives young adventurers all$R;kinds of support. He's sent us$R;job requests this time too.$R;$PWhen you have a free moment, try$R;taking requests from the lady at$R;the Quest Counter.$R;\nNow, with that, you're more or$R;less ready as an adventurer,$R;I'd say?$R;$PWhen you go down to Uptown, it's$R;a good idea to take a look at$R;your own garden once.$R;\nBalulu|Yeah, I'm a little jealous.$R;Someday I want my own airship$R;too, so I can give my mom and$R;little sisters a ride...$R;\nOh, the wind's picking up.$R;Well, that's all for today's$R;lesson. Good work~$R;\nBalulu|Good work out there.$R;$PYou'll probably keep getting$R;stronger and leave this school$R;someday. Thinking about that$R;makes me kinda lonely.$R;$P...Come visit, okay?$R;\nBalulu|Oh, right. Dunno if it'll be any$R;use on adventures, but I'd like$R;you to take this.$R;$PIf it gets in the way, just put$R;it in the drawer on your airship$R;or something...$R;",
        home: &[18001624],
    },
    // 6. Wishes & Feelings (ねがいとおもい). Lines and staging: the 2017 recording (docs/trace/amis-tutorial-2017/
    // aster-l06.md), translated from its Japanese text.
    Lesson {
        step: TutorialStep::Step6Done,
        min_lv: 20,
        reward: (18001625, 60062700),
        navi: &[2, 3, 4, 4, 5],
        intro: &[
            "Welcome back.$R;\nAre you adventuring together$R;with Tiny Zero? Tiny Zero has$R;'HP', 'SP' and 'MP' too.$R;\nWhen its 'HP' reaches '0', it$R;goes back into your bag...$R;and its 'Mood' drops at the$R;same time.$R;\nIf its 'Mood' reaches '0', you$R;can't summon it anymore, so heal$R;it often with [Heal Snack].$R;$P[Heal Snack] comes in the$R;[Fun BOX]~$R;\nTo check your partner's 'HP',$R;right-click your partner and$R;choose [Show Info].$R;\nAnd tidy up your bags often!$R;If you carry too many items and$R;can't move, you'll have to throw$R;something away.$R;\nNow then, I'd like to teach you$R;something new. Shall we start$R;the lesson?$R;",
            "@fade out\n@fade in",
            "...Hehe, that child.$R;\nOh?$R;\nAh, I'm sorry, you were here.$R;I got caught up reading$R;a letter.$R;\nYes, a letter from a graduate.$R;My very first student, and my$R;best friend, sent me a letter.$R;\nYou might even have met them$R;somewhere yourself.$R;\nI'm glad an [IRIS Card] full of$R;feelings came with the letter,$R;but...$R;",
            "@fade out\nSeveral Voices|{0}Teacher Amis, we're back!$R;\n@show 18001722 12 20 1\n@show 18001721 14 20 1\n@fade in",
            "?????|{0}Oh my?$R;Teacher Amis, who might this$R;person be?$R;\n?????|{0}If you don't mind, would you$R;introduce us?$R;\n??????|{0}Seahorse, I think this person$R;is probably studying to be an$R;adventurer with Teacher Amis...$R;Um, am I right?$R;",
            "Oh, Seahorse and Tarantula,$R;welcome back. It looks like your$R;errand went well~$R;\nAh, have you two not met yet?$R;Both of you, please introduce$R;yourselves.$R;",
            "Seahorse|{0}How do you do.$R;My name is Seahorse.$R;\nTarantula|{0}Ah, yes!$R;I'm Tarantula.$R;Nice to meet you.$R;\nSeahorse|{0}...Oh my?$R;That card is...$R;\nTarantula|{0}Teacher, where did that card$R;come from?$R;\nActually...$R;\nTarantula|{0}I see...$R;It's nice to get a letter~$R;\nSeahorse|{0}But if I remember right,$R;in Teacher Amis' room...$R;\nThat's right, there's no frame$R;to hang the picture in...$R;What shall I do?$R;\nTarantula|{0}Then I think you should buy$R;a frame. If you like, I can go$R;and buy one for you?$R;\nSeahorse|{0}W-well... Lady Tarantula, if you$R;go, let's go together, shall we?$R;With two of us, we surely$R;won't get lost...$R;",
            "A frame... then it's that place.$R;Mm, Zeenya is fine, but$R;Bakia is... well, yes.$R;\nDo you have a moment?$R;\nCould you go and buy a frame$R;together with Seahorse and$R;Tarantula?$R;\nFrames are sold at the [Card$R;Institute], and I'm sure it's a$R;place you'll need one day on$R;your adventures.$R;\nI thought it'd be good for you$R;to learn where it is now~$R;",
            "Tarantula|{0}With an adventurer...$R;$PUm, nice to work with you!$R;\nSeahorse|{0}I look forward to working$R;with you, too.$R;",
            "Do you know where the [Card$R;Institute] is?$R;\nGo down from this school and$R;take the stairs on the west side$R;behind the Black Cathedral down$R;to Downtown.$R;$P[Bakia] and [Koltika] are there,$R;so ask them to show you$R;the way~$R;",
            "Seahorse|{0}Oh my, that's close by~$R;Then there's no way we can$R;get lost~$R;\nTarantula|{0}Ah... around there. It's near$R;a place I often go, so I know$R;where it is.$R;\nTarantula|{0}Bakia... I feel like he's$R;someone who always seems to be$R;in some kind of trouble...$R;",
            "Well then, I'll leave the money$R;with Seahorse. I'm counting$R;on you~$R;",
            "One Point|The event 'Wishes & Feelings'$R;has started.$R;\nOne Point|Start [Event Navi] from [Quest$R;Navi Info] in the menu to be$R;guided to your destination.$R;\nOne Point|Open [Event Navi] in [Quest$R;Navi Info] and start the$R;navigation for 'Wishes &$R;Feelings'.$R;",
        ],
        gift: None,
        go: Some(UPTOWN_LANDING),
        stops: &[
            Stop {
                npc: 18001721,
                name: "Seahorse",
                with: &[18001722],
                lines: &[
                    "Wrecker Bakia|{138}Go! One more time!$R;This'll work!$R;It'll definitely work!$R;\nKoltika of Ash|Here goes!$R;The risk is high, but here goes!$R;There's no turning back now!$R;\nWrecker Bakia|{158}Aaaargh!$R;M-my borrowed Stun Blade...$R;Back to being penniless again~!$R;\nThose people...$R;what might they be doing?$R;\nTarantula|The weapon broke...$R;\nWrecker Bakia|Hm?$R;You need something from us?$R;\nNo, it isn't that...$R;",
                    "Koltika of Ash|Bakia.$R;It's because you're making$R;a racket.$R;\nWrecker Bakia|Ah, right. Sorry, sorry.$R;I just got a bit worked up~$R;\nWrecker Bakia|How should I put it...$R;If you're a man, there are times$R;you have to take on a challenge,$R;even knowing it's dangerous--$R;\nKoltika of Ash|What are you saying, Bakia?$R;Yours is just gambling.$R;$PI told you before you started$R;that the chance of success$R;was low.$R;\nKoltika of Ash|I keep telling you to quit, and$R;you've failed again and again.$R;Just how confident are you$R;in your luck?$R;\nWrecker Bakia|...Not that much.$R;\nKoltika of Ash|...Well, it's your own$R;responsibility, so even if you$R;go broke, I won't stop you.$R;",
                    "Koltika of Ash|...Oh, sorry.$R;We left you out of the talk.$R;I'm Koltika.$R;That red-haired idiot is Bakia.$R;\nWrecker Bakia|Eh, what were we doing?$R;...Well, I guess it's fine$R;to tell you.$R;\nWrecker Bakia|You're that adventurer, right?$R;I know your name, at least.$R;\nOh my, how wonderful.$R;You're already quite famous$R;as an adventurer~$R;\nKoltika of Ash|That aside... what's up?$R;A frame? Ah, go inside and$R;talk to the Frame Merchant.$R;\nWrecker Bakia|Hey, you're ignoring my grief to$R;see to visitors!? You're not$R;wrong, but still! Get it!$R;\nKoltika of Ash|I ignore it because I get it.$R;You're the one who should get it$R;by now, Bakia.$R;\nKoltika of Ash|...Honestly, it's about time you$R;learned that slot expansion$R;comes with risks!$R;",
                    "Wrecker Bakia|Ugh... oh, right. You lot don't$R;know what slot expansion is,$R;do you?$R;\nWrecker Bakia|Know about IRIS Cards?$R;Apparently they're 'the power of$R;feelings' for someone or$R;something, turned into a card.$R;\nWrecker Bakia|I don't get the details, but$R;first you process a weapon or$R;armor so a card can be$R;attached to it.$R;\nWrecker Bakia|Then when you attach a card,$R;the equipment gets stronger$R;with a mysterious power.$R;\nA mysterious... power?$R;\nKoltika of Ash|For how it actually works,$R;better ask the doctor.$R;\nWrecker Bakia|Y-yeah, well, see... Rather$R;than us telling you, it's best$R;to leave it to the expert.$R;$PFor a frame, just ask the Frame$R;Merchant inside. That's fastest.$R;\nKoltika of Ash|The place is a secret, so I'll$R;show you the way. ...Just keep$R;it quiet from the Mixed Knights,$R;okay?$R;",
                ],
                act: Act::Warp(30166000, 9, 16),
                not_yet: "",
            },
            Stop {
                npc: 18001723,
                name: "Seahorse",
                with: &[18001724],
                lines: &[
                    "Wrecker Bakia|Welcome to our secret hideout!$R;...Or something like that.$R;\nKoltika of Ash|The girl at the back of the room$R;is Dr. Zeenya, the chief$R;researcher here. The marionette$R;over there is her butler.$R;\nWrecker Bakia|Well, go and say hi to Zeenya$R;first. She's shy and nervous$R;around strangers, but she gets$R;lonely easily...$R;\nKoltika of Ash|Bakia, you don't have to say$R;things nobody asked for!$R;\nKoltika of Ash|That girl is smart, but she's$R;still young. Seems she has a$R;lot to deal with. So be her$R;friend too, okay?$R;\nWrecker Bakia|Oh, right. You can leave through$R;the entrance too, but when you$R;go out, it'd help if you left$R;from the back of the room.$R;",
                    "Dr. Zeenya|Ah...$R;Are you... an adventurer...?$R;\nDr. Zeenya|Ah, um. I'm sorry.$R;You were suddenly... brought to$R;a place like this... I'm not$R;sure where to begin...$R;\nDr. Zeenya|First, this is a laboratory...$R;that researches IRIS Cards.$R;\n|{0}IRIS Cards?$R;\nDr. Zeenya|Yes... It may be an unfamiliar$R;word... Please give me a little$R;of your time...$R;\nDr. Zeenya|First... this laboratory...$R;is currently run so that bodies$R;tied to the state, such as the$R;Mixed Knights, don't know$R;about it.$R;\n|{0}Eh, is it doing something bad?$R;\nDr. Zeenya|Ah... I'm sorry.$R;Well... because it would be$R;used by the military...$R;\n|{0}Used by the military!?$R;",
                    "Dreaming Hallelujah|...Forgive my presumption, but$R;may I explain in her place?$R;\n|{0}(Huh, where's that voice$R;coming from?)$R;\nDr. Zeenya|It's the voice of Hallelujah...$R;at the edge of the room. Right$R;now he's... helping me with$R;my work.$R;\nDr. Zeenya|He seems to have mysterious$R;powers... but he's a good$R;person...$R;\nDreaming Hallelujah|My apologies for interrupting.$R;First, this laboratory is run$R;with the support of Lord Lulan,$R;guild master of the Guild$R;Palace.$R;\n|{0}The Guild Palace?$R;\nDreaming Hallelujah|Indeed. Like the underground$R;research lab... the so-called$R;Electell Laboratory, what this$R;research produces could likely$R;be used by the military.$R;$PSo, to keep any single nation$R;from monopolizing it...$R;",
                    "Dr. Zeenya|I'll take it from there...$R;This laboratory studies the$R;power of feelings. The fruit of$R;that research is the$R;IRIS Card.$R;\nDr. Zeenya|We gather the power of feelings$R;that fills the world and$R;crystallize it into the shape$R;of a card... would that be easy$R;to understand?$R;$PThat crystal of the power of$R;feelings is called an IRIS Card.$R;\nDr. Zeenya|On its own, an IRIS Card is$R;nothing more than a card.$R;Equipment is processed with a$R;certain method so that IRIS$R;Cards can be attached to it.$R;\nDr. Zeenya|This certain method is... like$R;letting the equipment share$R;hearts with you, or giving the$R;equipment a heart of its own.$R;$PI can explain later if needed,$R;but Koltika knows how to do it.$R;\nDr. Zeenya|Once a card can be attached,$R;you insert an IRIS Card there.$R;That's all it takes to use one.$R;",
                    "Dr. Zeenya|There are many kinds of power$R;of feelings. If you add more$R;cards with a similar direction,$R;their power should overlap and$R;grow even greater.$R;\nDr. Zeenya|This research and technology are$R;still unfinished, and not yet$R;stable. Even so, I think it will$R;surely help you on your$R;adventures.$R;\nDr. Zeenya|Now, that ends my explanation$R;for the moment.$R;$PFor giving equipment card slots,$R;ask Koltika. As for getting$R;IRIS Cards... Bakia seems to get$R;them often, so it might be good$R;to ask him.$R;\nDr. Zeenya|I manage the materials needed to$R;process equipment... so I'll$R;share them as needed...$R;\nDr. Zeenya|Ah, um... I talked for so$R;long... I'm sorry...$R;",
                    "Dreaming Hallelujah|Good day to you.$R;Is there something I can do$R;for you?$R;\n|{0}Who are you?$R;\nDreaming Hallelujah|Me, you ask?$R;I serve as Dr. Zeenya's butler.$R;\nDreaming Hallelujah|My name? It is very hard to say,$R;easy to mistake and hard to$R;remember, so please pay it no$R;mind and simply call me$R;Hallelujah.$R;\nDreaming Hallelujah|If you find me easy to confuse$R;with the other Hallelujahs, I'd$R;be delighted if you called me$R;Dreaming Hallelujah.$R;\n|{0}Nothing in particular.$R;\nDreaming Hallelujah|I see.$R;",
                    "Frame Merchant|I sell mysterious frames that$R;can show the picture of an$R;IRIS Card.$R;\nFrame Merchant|Haven't seen your face before.$R;Here, a memento. I'll give you$R;two kinds of frame, special.$R;\n|{0}(You received 'IRIS Picture$R;Frame (L)' and 'IRIS Picture$R;Frame (S)'!)$R;\nFrame Merchant|Careful: you can't put a picture$R;in that frame without an$R;IRIS Card.$R;\nFrame Merchant|And an IRIS Card you put in$R;vanishes for a while, so$R;remember that well.$R;\nFrame Merchant|Now, don't worry.$R;$PTake it out of the frame again$R;and the IRIS Card comes right$R;back to you.$R;$PWell, if there's anything you$R;don't get, ask me any time.$R;",
                    "Frame Merchant|So, what brings you here today?$R;...Ah, those kids over there$R;want a frame.$R;\nTarantula|Yes, we came to buy a frame.$R;Is 1000G enough?$R;\nFrame Merchant|Yeah, that's enough. There's an$R;L size and an S size. Which one$R;do you want?$R;\nCould we have one L size$R;frame, please?$R;\nFrame Merchant|Sure thing, thanks for your$R;business.$R;\nTarantula|Well, now that the shopping's$R;done, shall we go back to$R;the school?$R;",
                ],
                act: Act::Warp(AIRSHIP.0, AIRSHIP.1, AIRSHIP.2),
                not_yet: "",
            },
            Stop {
                npc: AMIS_ID,
                name: AMIS,
                with: &[],
                lines: &[
                    "@show 18001722 12 20 1\n@show 18001721 14 20 1",
                    "Welcome back~ Did your shopping$R;go well?$R;\nTarantula|{0}...I feel like I just saw$R;someone amazing...$R;\nSeahorse|{0}Yes, here is the frame~$R;The letter is surely... from$R;that person, isn't it?$R;\nYes, that's right.$R;\nThey graduated before Tarantula$R;came, so only about half of the$R;children here studied$R;with them...$R;\nNext time they come back, I'll$R;have to introduce them to$R;everyone.$R;\nNow, shall we go to my room?$R;To hang the card, inside the$R;room would be better, right~$R;",
                ],
                act: Act::Warp(50214000, 9, 13),
                not_yet: "",
            },
            Stop {
                npc: 18001725,
                name: AMIS,
                with: &[],
                lines: &[
                    "@fade out\n@show 18001722 9 8 0\n@show 18001721 11 8 0\n@fade in",
                    "Now, I'll hang the card.$R;\nHehe.$R;When did we take this picture,$R;I wonder...$R;\nNot that much time has passed,$R;yet it feels like long ago.$R;I wonder where that child is$R;adventuring right now...$R;\nSeahorse|{0}Hehe... Perhaps they've gone$R;somewhere we couldn't even$R;imagine, don't you think?$R;\nTarantula|{0}...Teacher Amis looks happy.$R;Seahorse too... I'm glad we$R;bought the frame. Thank you$R;so much.$R;\nTarantula|{0}Oh, right... Teacher Amis,$R;actually, this adventurer$R;has frames too...$R;",
                    "Oh, is that so? Then I'll give$R;you this. Why not try hanging it$R;in your garden or your house?$R;\n|{0}(You received 'Teacher Amis'$R;Classroom' from Amis!)$R;\nYou might know already, but$R;cards filled with feelings like$R;this are called 'IRIS Cards'.$R;\nYou may have heard about it at$R;Dr. Zeenya's, but I've asked$R;Dreaming Hallelujah, who$R;exchanges IRIS Cards, to come$R;to this school as well.$R;\nI think he'll come soon, so$R;when he does, try out all$R;sorts of things.$R;",
                ],
                act: Act::Warp(AIRSHIP.0, AIRSHIP.1, AIRSHIP.2),
                not_yet: "",
            },
        ],
        done: "As I told you before, Dreaming$R;Hallelujah is coming to this$R;school~$R;\nHe said he'd come today, so$R;probably any moment now...$R;Oh?$R;\n...You're already here!?$R;\nDreaming Hallelujah|Indeed, I arrived only just now.$R;I seem to have startled you.$R;My apologies.$R;\nDreaming Hallelujah|You must be the adventurer.$R;I am Dreaming Hallelujah. Well,$R;I have companions all over, but$R;you may call us all by the$R;same name.$R;\nDreaming Hallelujah|I look forward to working$R;with you.$R;\nDo you know about the plain card$R;called a [Blank Iris Card]?$R;\nIf you give Dreaming Hallelujah$R;a [Blank Iris Card], he'll$R;crystallize the power of$R;feelings into it.$R;\n[Fun BOX 2 (LV 20)] seems to$R;have [Blank Iris Card] inside$R;too, so open one if you're$R;curious.$R;\nBut watch your load when you$R;open it. If your weight or$R;capacity is full, you can't$R;move.$R;$PTalk to a [Guild Merchant] in$R;each town and tidy up your$R;bags often.$R;\n@show 18001722 12 20 1\nTarantula|{0}Come to think of it, if you$R;break the wooden boxes lying on$R;the plains and such, you$R;sometimes pick up IRIS Cards.$R;\nSeahorse|{0}Oh my, then bonking lots of$R;wooden boxes might be a good$R;idea~$R;\nTarantula|{0}Well, it's almost time for work,$R;so I'll head back to Downtown!$R;\nTarantula|{0}Um, I hope we meet again.$R;Seahorse, Teacher, see you$R;later!$R;\n@hide 18001722\nSeahorse|{0}Off you go, Tarantula~$R;...Ah, I've had a good idea.$R;\nSeahorse|{0}Since we've had the chance to$R;meet, please take this.$R;\nSeahorse|{0}...Bakia said he's broken many$R;weapons, so please keep this as$R;a spare, just in case~$R;\nWell then... that's all for$R;today's lesson~$R;\nSpeaking of broken weapons, that$R;reminds me... have you been$R;updating your equipment?$R;\nYes, I think the next lesson$R;will be about equipment.$R;\n@fade out\nOne Point|IRIS Cards can be put in frames$R;and displayed in your airship$R;garden.$R;$PSome IRIS Cards are exchanged$R;for a [Blank Iris Card] with$R;Dreaming Hallelujah, and some$R;are dropped.$R;\nOne Point|If you find a wooden box in a$R;field, try hitting it. You may$R;get an IRIS Card.$R;\nOne Point|Rarely, hitting treasure boxes$R;or wooden boxes gives you a$R;[Treasure Box] or [Wooden Box].$R;\nOne Point|If you get a [Treasure Box] or$R;[Wooden Box], take it to [Item$R;Refining] on the East Acronia$R;Plains to have it opened.$R;\n@fade in",
        home: &[18001625, 18001726],
    },
    // 7. Pleasant Souvenir (たのしいおかいもの). Lines and staging: the 2017 recording (docs/trace/amis-tutorial-2017/
    // aster-l07.md), translated from its Japanese text.
    Lesson {
        step: TutorialStep::Step7Done,
        min_lv: 25,
        reward: (18001626, 50120500),
        navi: &[2, 2, 3, 3, 4, 5, 6, 7],
        intro: &[
            "Welcome back.$R;Have you been sorting out your$R;luggage properly?$R;$PIf your bags get too heavy or$R;too full, you won't be able to$R;move, so sort them often.$R;",
            "Once you've sorted your luggage,$R;I thought I'd teach you$R;something new.$R;May I start the lesson?$R;",
            "@fade out\n@show 18001711 14 20 1\n@show 18001712 12 20 1\n@fade in",
            "???|{0}Teacher Amis, Pepen is home!$R;Pepen is hungry!$R;",
            "??|{0}I'm back too, you know!$R;And I'm hungry too!$R;",
            "??|{0}Oh?$R;$PSniff, sniff... I smell someone$R;I don't know!$R;",
            "???|{0}Pepen can't tell the smell$R;Bear means, but this person$R;seems kind, Pepen thinks.$R;",
            "???|{0}Teacher Amis, is the one next$R;to you one of our friends?$R;Pepen is curious.$R;",
            "??|{0}Yeah, yeah! I'm curious!$R;And it's snack time!$R;",
            "Pepen, Bear, welcome back~$R;That's right, a new friend.$R;$PWait a little for your snacks.$R;Today I'm telling our new$R;student why equipment matters.$R;",
            "Well then, let's properly start$R;the next lesson~$R;$PEquipment you use every day,$R;like weapons and armor, has$R;something called [Durability].$R;$PWhen durability drops... that$R;is, when a piece of equipment$R;is about to break, repairing$R;it makes it usable again.$R;",
            "You could repair what you have$R;now and keep using it, but I$R;think it's about time to switch$R;to new equipment.$R;",
            "And so...$R;$PPepen, Bear. Our new student$R;is going shopping now. Would$R;you show the way?$R;",
            "Pepen|{0}Nice to meet you, I'm Pepen!$R;",
            "Pepen|{0}Seahorse told Pepen all sorts$R;of things about you.$R;$PIs it true you can walk around$R;town without getting lost?$R;",
            "Bear|{0}I'm Bear!$R;$PI heard all sorts from Tarantula$R;too! You always help Teacher$R;Amis, right?$R;",
            "|{0}Mmm! Why is everyone only$R;talking about you!$R;$PI'm pretty great too, you know!$R;Swoosh! and Shing! and all!$R;",
            "Bear|{0}Hey, you smell kind of like$R;me? But also a little$R;different...$R;",
            "Pepen|{0}Then, want to swap with Pepen?$R;Pepen thinks going on$R;adventures sounds fun too!$R;",
            "No quarrelling, now.$R;Everyone get along, okay?$R;",
            "Everyone|{0}Okaaay!$R;",
            "First, you should go to the$R;weapon shop in the south of$R;Downtown.$R;$PI wrote a letter. Pepen, would$R;you take it for me?$R;",
            "Pepen|{0}Yes! Pepen got the letter, so$R;Pepen will deliver it to the$R;weapon shop!$R;",
            "Pepen|{0}When you get to the weapon$R;shop, please talk to Pepen$R;first. Ahem!$R;",
            "Bear|{0}Alright, let's go together!$R;",
        ],
        gift: None,
        go: Some((30012000, 3, 5)),
        stops: &[
            Stop {
                npc: 18001711,
                name: "Pepen",
                with: &[18001712],
                lines: &[
                    "This is the weapon shop!$R;It's not as hot as the junk$R;shop, so even Pepen, who hates$R;the heat, is fine!$R;\nTeacher's letter for the weapon$R;shop... the letter... the$R;letter...$R;$R;Oh!$R;\nFound it~! That gave Pepen a$R;scare, but here you go!$R;\nBear|Wh-whoa. For a second I thought$R;a big adventure was starting.$R;\nBear|Anyway, this place is fun!$R;All sparkly and shiny!$R;\nBear|The clerk's got no shirt on!?$R;Why?$R;\nWeapon Shop Clerk|Welcome. One of Amis' students,$R;eh? No shirt is my personal$R;policy.$R;$PYoung lady there, I'm sure many$R;weapons catch your eye, but each$R;weapon has jobs that can$R;handle it.$R;$PBuying a weapon you can't handle$R;now just because it looks strong$R;won't do you much good.$R;$PEven with the right job, if your$R;skill isn't up to it, it's the$R;same thing.$R;\nOne Point|Equipment such as weapons and$R;armor has job and level$R;restrictions.$R;$PWhen buying equipment,$R;right-click the item and check$R;the equippable jobs written in$R;the item info.$R;\n|{0}Hehe~! I like what I have now$R;best, so this will do for a$R;while.$R;$PSo first it's your turn!$R;\nI thought he might be a little$R;scary, but he may be a nice$R;person after all.$R;$PUm, well. Actually, we came$R;shopping to get new equipment$R;for our new friend.$R;\nBear|Let's buy something awesome!$R;Something huge, or something$R;strong-looking!$R;\nWeapon Shop Clerk|I see, let's have a look...$R;Hmm. It says so in the letter,$R;all right.$R;$PWhich means you must be the new$R;student? About ready to stop$R;being a rookie, eh.$R;\nWeapon Shop Clerk|Tell you what, I'll give you a$R;weapon to mark it.$R;\nBear|Really!? Amazing!!$R;\nHe's a really nice person...!!$R;Pepen is moved!$R;\nWeapon Shop Clerk|Well, since it should be easy to$R;handle, I'll have you pick from$R;the ones any job can equip.$R;Next time, buy it yourself, eh?$R;",
                ],
                act: Act::Talk,
                not_yet: "",
            },
            talk(
                18001711,
                "Pepen",
                &[18001712],
                &[
                    "|(The Weapon Shop Clerk gave you$R;a Reborn Halberd!)$R;\nWeapon Shop Clerk|I'm sure you know this, but a$R;weapon means nothing unless$R;you equip it. Don't forget to$R;check your gear before heading$R;out on an adventure.$R;$POh, right. Let me plug the shop$R;too. We mostly carry weapons$R;for the Fighter-type jobs.$R;If you need anything, come$R;again.$R;\nWeapon Shop Clerk|Going to buy armor next? Then I$R;recommend the stall on the south$R;side of the plaza in the middle$R;of Downtown.$R;$PLeave this shop and go straight$R;ahead, and you'll be there in$R;no time.$R;\nOne Point|Equipment does nothing until$R;you equip it.$R;$PEquip the weapon you just got$R;right away.$R;",
                ],
            ),
            Stop {
                npc: 18001713,
                name: "Pepen",
                with: &[18001714],
                lines: &[
                    "This is the stall everyone talks$R;about! The Downtown plaza is$R;full of stalls!$R;$POn the drawbridges outside,$R;adventurers sometimes set up$R;stalls too!$R;\n|{0}Hehe~, anything stylish that$R;would suit me? Still, today$R;it's your turn before mine!$R;\nBear|Hello in there! We want armor,$R;y'know?$R;\nSouth Side Stall Clerk|Welcome. My, what adorable$R;customers. Take a look at$R;whatever you like.$R;\nBear|Hey, hey, we went to the weapon$R;shop just now, and he said some$R;weapons are good and some are$R;bad depending on your job?$R;\nHe also said that, depending on$R;a person's skill, there are$R;things they can wear but can't$R;use. It's confusing!?$R;\nBear|Oh yeah! So how does that$R;stuff work?$R;\nPepen wants to know!$R;$PToday we're on an errand for$R;Teacher Amis, buying new armor$R;for our new friend, but Pepen$R;has so many questions it's all$R;tangled up!?$R;\n|{0}Heh-heh, I know! Um, so...!$R;...$R;$R;Just ask the lady at the shop!$R;See, easy!$R;\nSouth Side Stall Clerk|Just like weapons, some armor$R;can't be worn unless your level$R;is high enough.$R;$PFor example, the Round Shield$R;we sell, a round shield, can be$R;equipped by people with no job,$R;Fighter-type jobs, and the$R;Spell User job Warlock.$R;$PBut even with those jobs, you$R;may not be able to equip it$R;without some experience.$R;\nOoh, that's easy to follow!$R;First the job tells you what$R;you can use, and even then, if$R;you lack training, you can't$R;master it yet!$R;$PIf you lack training, you do$R;lots of quests and fight$R;monsters to raise your level!$R;\nSouth Side Stall Clerk|That's right, correct.$R;Hm, you girls are students at$R;Teacher Amis' school, aren't$R;you? ...What, a letter?$R;$P...Hm hm, I see. So you're the$R;new student?$R;$R;I see. I'm counting on you~$R;$PThen, hoping you'll be a$R;customer from next time on,$R;I'll give you one piece of armor$R;this time.$R;$PThere are Long Boots and Short$R;Boots. Which would you prefer?$R;$PLong Boots are armor that covers$R;much of the lower body, made as$R;one piece with the lower-body$R;clothes.$R;$PShort Boots, just picture them$R;as shoes up to about the knee.$R;$PFor now I don't think you need$R;to worry much, so you could$R;just pick on a whim.$R;$PAnd these can be equipped by$R;any job, so rest easy.$R;",
                ],
                act: Act::Talk,
                not_yet: "",
            },
            talk(
                18001713,
                "Pepen",
                &[18001714],
                &[
                    "|(The South Side Stall Clerk$R;gave you a pair of Young Green$R;Boots!)$R;\nSouth Side Stall Clerk|Here you go~ We also have armor$R;you can use, so have a look at$R;what we carry later.$R;Well then, come again.$R;\n|{0}Yeah, this feels good. With a$R;weapon and armor, you feel one$R;step stronger as an adventurer,$R;right?$R;$POh, are you stocked on supplies?$R;Potions, or potions... um,$R;potions!$R;\nTeacher Amis' letter says so$R;too. What's left is potions and$R;accessories... um, where was$R;that again?$R;\nOne Point|Equipment does nothing until$R;you equip it.$R;$PEquip the shoes you just got$R;right away.$R;",
                ],
            ),
            talk(
                18001715,
                "Pepen",
                &[18001716],
                &[
                    "Clerk, Pepen would like a tasty$R;drink, please!$R;\nNorth Side Stall Clerk|Welcome! ...That's sudden,$R;little miss. A drink today?$R;\nBear|We want potions, y'know?$R;\nNorth Side Stall Clerk|Potions, huh... Some people$R;might find them tasty. Want$R;to try one?$R;\nThanks for the drink~!$R;...Mm, mmmm. This is... thick$R;and not refreshing at all...$R;Put simply, it's not tasty...$R;\nBear|Let's see... Yep, it's gross.$R;I don't get people who say it's$R;tasty and drink it?$R;\nNorth Side Stall Clerk|Well, it is medicine.$R;\n|{0}Glug, glug... Huh? I think it$R;tastes pretty good, though?$R;\nNorth Side Stall Clerk|What, showing a rookie$R;adventurer around? ...Well, you$R;don't look like that much of a$R;rookie, but not a veteran$R;either.$R;$PAlright, I'll share a few$R;potions to mark the occasion.$R;$PIf your bags get full, leave$R;things with the guy in green$R;beside the passage on my front$R;left, the one heading north.$R;$PHe's called a Guild Merchant,$R;from the Merchant Guild.$R;$R;Ask to use the storage, and$R;he'll gladly let you.$R;$PBut storage has its limits too,$R;so you can't just shove$R;everything in.$R;\nPepen didn't know...! The$R;yellowtail Pepen always$R;carries...! No, maybe it's$R;better to keep it just in case.$R;\nBear|Alright, my candy was about to$R;spill out, so I'll put about$R;half in storage! Mister,$R;we're using the storage!$R;\nGuild Merchant|Hello, lively young ladies.$R;\nGuild Merchant|You may know this already, but$R;allow me to explain once more,$R;as a greeting.$R;$PWe are sent by the Merchant$R;Guild and work in many ways to$R;support adventurers. Of course,$R;we also do business.$R;$PLeave the storage to us. We'll$R;look after it without losing a$R;thing. But do take care not to$R;forget which storage you put$R;things in.$R;\nBear|Oh, that happens, y'know.$R;The cookies I put somewhere in$R;my room, I can't find them$R;anymore...$R;\nYou didn't just eat them...?$R;\n|(The Guild Merchant gave you$R;a Young Green Pouch!$R;...Something is inside.)$R;$P(You got 10 Heal Potions,$R;10 Stamina Potions and$R;10 Magic Potions!)$R;\nGuild Merchant|By the way, have you already$R;dropped by the jewelry shop?$R;\nOh. Come to think of it, the$R;jewelry shop is the one that$R;handles accessories!$R;\nBear|The jewelry shop! Jew-el-ry$R;shop! All sparkly and shiny!$R;Alright, let's go, let's go!$R;I'll give Pepen candy, so let's$R;go!$R;\nPepen might like candy more$R;than jewels... But we're going?$R;\nBear|Okay, I'll lead the way! The$R;jewelry shop is next door to$R;the White Cathedral! Back to$R;Uptown we go!$R;\nOne Point|The [Guild Merchant] is on each$R;of the north, south, east and$R;west drawbridges, in north$R;Uptown, and around the lower$R;middle of Uptown.$R;$PSort your items often so your$R;bags don't fill up.$R;",
                ],
            ),
            talk(
                18001717,
                "Pepen",
                &[18001718],
                &[
                    "|{0}So shiiiny!!$R;Amaaazing!$R;\nJeweler|Hehe, take your time looking.$R;And you, adventurer, looking$R;for anything today?$R;$PWe don't just sell here, we$R;also craft accessories, you$R;know?$R;\nJeweler|Oh, from Amis at the school?$R;...Hm hm, I see. Good job$R;running the errand~$R;\nBear|Sparkly things are very$R;tempting, but I don't want$R;any... I want sparkly things...?$R;\nJeweler|Then next time you run an$R;errand for me, I'll make cute$R;pendants just for you two.$R;And today it's accessories for$R;the adventurer, is it~$R;$PLet's see. For an adventurer$R;about to leave the rookie stage$R;and do great things, I think$R;I'll give these.$R;$PIf you adventure wearing these,$R;it advertises my shop too, so$R;this time they're free.$R;\n|(The Jeweler gave you a$R;Young Green Hair Ornament and$R;Young Green Glasses!)$R;\n|{0}I'm a little jealous...$R;maybe.$R;\nWow, they're pretty...!$R;\nJeweler|I'm glad you like them. By the$R;way, have you been to the Sewing$R;Auntie's place?$R;$PShe's good friends with Amis$R;too. If you're into fashion,$R;it won't hurt to meet her.$R;\nHmph! Fashion, you say! Now$R;Pepen is all fired up! Pepen$R;will do her best!$R;\nBear|I know the Sewing Auntie! Her$R;house is right near the school,$R;north of the Black Cathedral!$R;\nAlright, let's go see her!$R;Hurry, hurry!$R;\nOne Point|Equipment does nothing until$R;you equip it.$R;$PEquip the accessories you just$R;got right away.$R;",
                ],
            ),
            Stop {
                npc: 18001719,
                name: "Pepen",
                with: &[18001720],
                lines: &[
                    "Hello! Pepen heard coming here$R;makes you fashionable, so over$R;seas and mountains... Pepen is$R;exaggerating a bit, but here$R;we are!$R;\nBear|Hello! I wanna be fashionable!$R;Sparkly and fluffy!$R;\n|{0}Fashion, fashion~!$R;Fash-fash~$R;Sha-la-la-la-la~$R;\nSewing Auntie|My, aren't you lively. You're$R;students at Amis' school,$R;aren't you?$R;$PAnd you there, a guardian...$R;you're a bit young for that.$R;$PI bet you're the new adventurer$R;who joined Amis' school. Seems$R;you're working hard.$R;\n|{0}Me too, me too! I'm your$R;partner, so I'm a guardian too!$R;\nSewing Auntie|Yes, yes, I get it. You two$R;there... and you, the new$R;student, right?$R;$PYou two may not know it well,$R;but the kids at Amis' school$R;help me out here now and then.$R;$PWell, sewing work I can only$R;leave to a few of them so far,$R;but things like looking after$R;the vegetable garden.$R;$PNow, fashion, is it...$R;Then how about something like$R;this?$R;\n|(The Sewing Auntie gave you a$R;Young Green Long Scarf!)$R;\nIt's green! A scarf!?$R;Thank you!$R;\nSewing Auntie|Take some for everyone else too.$R;Call it pocket money for all$R;the school kids who always help$R;me out.$R;\nBear|Th-th-thank you!$R;\nSewing Auntie|Hehe, nice answers, all of you.$R;Come and visit again.$R;$P...As an adventurer, I may ask$R;you for all sorts of things,$R;and you look like someone who$R;gets dragged into trouble.$R;If anything happens, come by.$R;\nLet's hurry back to school and$R;show Teacher Amis!$R;\nOne Point|Equipment does nothing until$R;you equip it.$R;$PEquip the Young Green Long Scarf$R;right away.$R;",
                ],
                act: Act::Warp(AIRSHIP.0, AIRSHIP.1, AIRSHIP.2),
                not_yet: "",
            },
        ],
        done: "@show 18001712 12 20 1\nPepen|{0}We're home~! The Sewing Auntie$R;gave us souvenirs for$R;everyone!$R;\nWelcome back, everyone~$R;Oh, how nice. Did you say$R;thank you properly?$R;\nBear|{0}Teacher Amis, listen! Weapons$R;and armor, what you can use$R;depends on your job!$R;$PAnd sometimes you should be$R;able to use it but can't, and$R;then it means your training$R;isn't enough!$R;\nPepen|{0}Pepen bought potions! The shop$R;let Pepen drink a little, but$R;it wasn't... very tasty...$R;\n|{0}You think so? I think it's$R;pretty good, though...$R;\nYes, yes, it seems you all$R;learned lots of things to study.$R;And you, were you able to get$R;your new equipment together?$R;$PYes, very nice. It suits you$R;so well~$R;$PAs you grow from here, you'll$R;need to switch again to gear$R;that suits you.$R;$PIf by then you really love how$R;your current gear looks... we'll$R;study that another time~$R;$POh, that's right. Bear, Death$R;was looking for you. Any idea$R;why?$R;\nBear|{0}Hmm? Not really? The other day$R;she said there was a job, but I$R;didn't hear when, so I'm$R;waiting for her to come get me.$R;$POh, so that's why she came for$R;me! Alright, I'm off!$R;See ya!$R;\n@fade out\n@hide 18001712\n@fade in\nPepen|{0}See you~!$R;$R;Oh right, about fashion, Pepen$R;wanted to give you a present.$R;$PBear and Pepen are actually hat$R;buddies. Pepen wants us to$R;match, so Pepen will give you$R;this!$R;$PIf you like, Pepen wants to play$R;in matching hats!$R;\nHehehe... How nice for you~$R;Actually, I have a present for$R;you too.$R;\n|(Amis gave you a Young Green$R;Robe!)$R;\nI wanted to surprise you, so I$R;got it ready in secret. I hope$R;you like it?$R;$PHehe... well then, that's all$R;for today's lesson.$R;$PThe lady at the Quest Counter$R;said new jobs have come in, so$R;try them when you have time.$R;",
        home: &[18001626],
    },
    // 8. Gloomy Adventure (くらやみのぼうけん). Lines and staging: the 2017 recording (docs/trace/amis-tutorial-2017/
    // aster-l08.md), translated from its Japanese text.
    Lesson {
        step: TutorialStep::Step8Done,
        min_lv: 25,
        reward: (18001627, 50120900),
        navi: &[2, 3, 4, 5, 6],
        intro: &[
            "Welcome back.$R;I think it's about time I taught$R;you something new.$R;",
            "Then, let's begin the lesson.$R;",
            "...Oh, it seems someone has$R;come back.$R;",
            "@fade out",
            "?????|{0}I'm hoooome!$R;Oh, a face I've never seen!$R;",
            "???????|{0}We're home~!$R;We got some souvenirs.$R;Let's all eat them together~$R;",
            "@show 18001704 14 20 1",
            "@show 18001705 12 20 1",
            "@fade in",
            "Welcome back, you two~$R;If I remember right, this is the$R;first time you two have met our$R;new student, isn't it?$R;$PPlease introduce yourselves,$R;Salamander, Flyfish.$R;",
            "Salamander|{0}Yo! I'm Salamander!$R;You're, um, that one, right?$R;The new apprentice adventurer!$R;We kept missing each other,$R;but I always wanted to meet you~$R;",
            "Flyfish|{0}You're an adventurer!?$R;That's kinda cool~$R;$POh, nice to meet you.$R;Fish is Flyfish.$R;Let's get along from now on~$R;",
            "Yes, very well done~$R;",
            "This is our new adventurer, who$R;only recently became a friend$R;of this school.$R;Everyone, get along, okay~$R;",
            "Flyfish|{0}Okay~ You're an adventurer and$R;taller than Fish, but Fish is$R;your senior~$R;That makes Fish a little happy~$R;",
            "Salamander|{0}I see, so I'm a senior...$R;Th-that makes me kinda nervous.$R;Um, well...$R;Ah, acting like some big shot$R;just isn't my thing.$R;",
            "Flyfish|{0}Being a senior doesn't make you$R;a big shot. Don't worry about it$R;and let's play together~$R;",
            "Salamander|{0}I guess that's true... right?$R;What about you, boss? Eh, it's$R;fine? Yeah, yeah, that's a load$R;off my mind! Nice to meet you!$R;",
            "Hehehe...~$R;You don't have to force yourself$R;to act like a senior. Before$R;long it will come naturally.$R;And besides... oh, a guest?$R;",
            "@fade out",
            "@show 18000553 11 20 1",
            "@fade in",
            "Rudel|{0}Nice to meet you, Ms. Amis.$R;My name is Rudel.$R;$PActually, I went to Mr. Philip$R;to make a quest request, and he$R;told me there's a promising new$R;adventurer here, so I should$R;come and see...$R;",
            "Flyfish|{0}You're amaaazing!$R;",
            "|Wait, wait, it might be me!$R;It's not fair that it's always$R;about you!$R;",
            "Salamander|{0}Ahaha, you two are always$R;together, so it kinda feels like$R;you get treated as one. Don't$R;sweat the details. After all,$R;you're partners~$R;",
            "|...Well, yeah. You'd be hopeless$R;without me, after all. Ahem.$R;$PSo, what's the request?$R;What kind of adventure is it?$R;",
            "Rudel|{0}Um~......?$R;",
            "Nice to meet you, Mr. Rudel.$R;Please tell us your request.$R;The adventurer right there will$R;surely be a help to you.$R;",
            "Isn't that right~?$R;",
            "Rudel|{0}I see, understood.$R;",
            "Rudel|{0}Actually, recently I saw a$R;wounded Bawoo I'd never seen$R;before. I'm an animal breeder,$R;so I can't help worrying. I want$R;to protect it and treat it.$R;",
            "Flyfish|{0}Poor thing...$R;",
            "Rudel|{0}It might be someone's partner,$R;but if it's left like this, I$R;think it'll be in danger.$R;$PI want to protect it somehow,$R;and at least treat its wounds.$R;$PBut...$R;$PI'm not yet strong enough to$R;protect a Bawoo that ran off$R;onto the Acronia Beach...$R;$PSo I talked to Mr. Philip at the$R;tavern in Downtown, and he said$R;Ms. Amis' school has a good$R;adventurer...$R;",
            "|Hmhm~ Leave it to us!$R;Foes and friends alike, we'll$R;go ka-blam-blam-blam and$R;solve it!$R;",
            "Flyfish|{0}That blows up the friends too.$R;",
            "Salamander|{0}Oh, you're right.$R;",
            "Rudel|{0}No, you're a big help.$R;I want to protect it, but on my$R;own there's nothing I can do.$R;",
            "The Acronia Beach is to the east$R;of here.$R;$PHave you assigned your stats?$R;Sort your luggage, or you'll be$R;in trouble. Don't forget your$R;recovery items. Always prepare$R;before you set out, okay?$R;$PSalamander, Flyfish, it's$R;dangerous, so you two must not$R;go along, okay?$R;$PI'll go to the classroom for a$R;while to prepare the next$R;lesson. Call me if anything$R;happens.$R;",
            "Rudel|{0}Well then, I'm counting on you$R;to protect the wounded Bawoo.$R;",
            "@fade out",
            "@hide 18000553",
            "@fade in",
            "Salamander|{0}...Hey, hey, boss.$R;Can we go with you too?$R;We'd kinda like to help.$R;",
            "Flyfish|{0}Sala, is that okay?$R;Your homework isn't done yet.$R;",
            "Salamander|{0}But hey, Flyfish, you're worried$R;about that Bawoo too, right?$R;",
            "Flyfish|{0}Uu... Fish is worried...$R;But the teacher said no.$R;Sala, you're good friends with$R;Bawoo, so you worry about other$R;Bawoos too?$R;",
            "Salamander|{0}Ah, come to think of it, the$R;doggy is a Bawoo too. Yeah,$R;let's go. I can't leave it be.$R;Right? Right? We won't get in$R;the way, so can we come along?$R;",
            "Salamander|{0}Yay! That's our boss, a real$R;adventurer!$R;",
            "Flyfish|{0}Fish will at least make lunch.$R;It's quite far to the beach.$R;...Geez, it can't be helped.$R;",
            "One Point|Let's go to Acronia Eastern$R;Beach to look for the wounded$R;Bawoo.$R;$PStart a navigation from Quest$R;Navi Info in the menu to be$R;guided to your destination.$R;$PStart the navigation of$R;'Gloomy Adventure' from Event$R;Navigation.$R;",
        ],
        gift: None,
        go: Some(UPTOWN_LANDING),
        stops: &[
            talk(
                18001706,
                "Salamander",
                &[18001707],
                &[
                    "|Alright, we're at the scene!$R;Back to the scene, a hundred$R;times over!$R;",
                    "Pen-peeen!$R;",
                    "Flyfish|Pepen didn't come today~!?$R;Is this a game of telephone?$R;",
                    "|No worries!$R;I'm here, so it's all good!$R;And you're here too, after all!$R;",
                    "Right, right, I just got caught$R;up in the moment... hehe~$R;Um, what were we doing again?$R;",
                    "Flyfish|It was you, Sala, who said we$R;should all go, because they said$R;a wounded Bawoo was around here.$R;",
                    "Flyfish|Really, it's not Fish's job,$R;it's the adventurer's job.$R;$PFish thinks we should find it$R;fast and go home before the$R;teacher gets angry~?$R;",
                    "Now, now. But Acronia Beach is$R;big. Searching it with just the$R;two of them would be tough, no$R;matter what, right?$R;",
                    "Flyfish|That's true, but...$R;Geez, it can't be helped.$R;",
                    "Alright! Then we'll search the$R;seaside, so can you two search$R;the high ground?$R;$PHuh? I-it's not like I want to$R;play in the sea for a bit or$R;anything, okay? I-I mean it!$R;$P...Well, maybe just a little...$R;",
                    "One Point|Check your status and skills,$R;get your potions ready, then go$R;look for the 'Wounded Bawoo'.$R;$PYou can get back to the$R;'Continental Cave' right away$R;by using a [Warp Key E].$R;$PThe 'Continental Cave' has many$R;active monsters that attack$R;without being provoked. Watch$R;out not to get surrounded and$R;advance carefully.$R;",
                    "@fade out",
                    "@hide 18001706",
                    "@hide 18001707",
                    "@fade in",
                ],
            ),
            talk(
                18001708,
                "Wounded Bawoo",
                &[],
                &[
                    "Gr... grrr...$R;",
                    "|Whoa, it's covered in wounds...$R;Maybe it got hurt in the$R;dungeon?$R;",
                    "Uu...$R;",
                    "|Is it wary of us...?$R;$PCome on~ I'm not scary~... ah!$R;",
                    "|Ow, ow...$R;N-no, it doesn't hurt at all!?$R;",
                    "Kuun...?$R;",
                    "|Oh? Are you worried about me?$R;This guy's a good one~$R;",
                    "@show 18001706 33 49 1",
                    "@show 18001707 33 51 1",
                    "Salamander|Heeey, boss!$R;Oh, did you find it?$R;",
                    "Flyfish|It really is covered in$R;wounds...$R;",
                    "Salamander|It's fine, we're not scary!$R;Come on, come on~$R;",
                    "Gr... grrr...$R;",
                    "Flyfish|Even if we can't catch it, we$R;have to heal its wounds first.$R;Hya!$R;",
                    "Grr...?$R;$PWoof!$R;",
                    "@hide 18001708",
                    "|It jumped into the dungeon!?$R;",
                    "Salamander|What's with that guy...$R;Could it be that all those$R;wounds are...?$R;",
                    "Flyfish|But why...? Its wounds healed$R;a little, so why would it jump$R;into the dungeon? Fish doesn't$R;get it at all~!?$R;",
                    "Salamander|Hmm... I don't really get it$R;either, but... that Bawoo had$R;wounds on its face and sides,$R;but hardly any on its back or$R;rear.$R;$PIt must be after something in$R;the dungeon. ...Going into the$R;dungeon ourselves would be$R;reckless, though.$R;",
                    "Flyfish|But if we don't stop it, it'll$R;get hurt again!$R;",
                    "Salamander|Hmm, I really think we'd better$R;not. I'm curious too, but$R;charging in without getting$R;ready is a no-go.$R;$PAnyway, let's go back to the$R;school once and talk it over$R;with a grown-up.$R;",
                    "Flyfish|...Sala is right.$R;Let's do that.$R;$POh, right~ I heard there's a$R;blue butterfly at the dungeon$R;entrance.$R;",
                    "Flyfish|...There it is!$R;$PIf you talk to this butterfly,$R;you can come right back here$R;with some amazing key. The$R;teacher told us that before.$R;",
                    "Salamander|Alright, then there's no point$R;staying here any longer. Let's$R;go back to the school!$R;",
                    "@fade out",
                    "@hide 18001706",
                    "@hide 18001707",
                    "@fade in",
                ],
            ),
            Stop {
                npc: AMIS_ID,
                name: AMIS,
                with: &[18001704, 18001705],
                lines: &[
                    "So Salamander and Flyfish went$R;along with you after all?$R;",
                    "Flyfish|Teacher! We want to go into the$R;Continental Cave~!$R;",
                    "W-what happened?$R;",
                    "|(You explained that the wounded$R;Bawoo dove into the Continental$R;Cave.)$R;",
                    "...So that's what happened.$R;It might be a little tough, but$R;could you go into the$R;Continental Cave and see how$R;that Bawoo is doing?$R;",
                    "I believed you'd surely say$R;that~$R;",
                    "Flyfish|You know, teacher, we made a$R;contract with the blue$R;butterfly.$R;",
                    "Then you can use a Warp Key~$R;",
                    "Here, please use these.$R;",
                    "|(You received 5 [Warp Key E]$R;from Amis!)$R;",
                    "With a Warp Key E you can fly to$R;the place you made a contract$R;with.$R;$PThe Continental Cave is full of$R;very aggressive monsters, so$R;take plenty of recovery items.$R;Once you're ready, use that key.$R;",
                    "Flyfish|Teacher, you know... Fish wants$R;to go too. Fish is worried about$R;that Bawoo. ...Can't I?$R;",
                    "Wanting to help someone is a$R;very important feeling. But when$R;I think something might happen$R;to you, Flyfish, I get very$R;worried.$R;$PThis feeling is the same as you$R;worrying about the wounded$R;Bawoo, Flyfish.$R;$PSo, let's trust our adventurer$R;and wait here with me, okay?$R;",
                    "Salamander|It's bad to make the teacher$R;worry, so this time let's wait$R;here. Okay?$R;",
                    "Flyfish|Mm... okay.$R;Please. Fish wants you to help$R;it.$R;",
                    "Salamander|Then we'll cheer you on from$R;here, so you'll solve it in a$R;flash and come back, right?$R;",
                    "Once you're ready for the$R;adventure, use the [Warp Key E].$R;Be careful not to get hurt,$R;okay?$R;",
                    "One Point|A Warp Key E is an item that$R;takes you to a remembered place.$R;Talk to a Warrior of$R;Resurrection or a Magical$R;Butterfly to remember a place.$R;$PGo down to Uptown, use a$R;[Warp Key E] to move in front of$R;the Continental Cave, and look$R;for the wounded Bawoo inside the$R;Continental Cave dungeon.$R;",
                ],
                act: Act::Give(WARP_KEY_E, 5),
                not_yet: "",
            },
            Stop {
                npc: 18001709,
                name: "Wounded Bawoo",
                with: &[18001710],
                lines: &[
                    "Kuun, kuun...$R;$PWoof! Woof!$R;",
                    "Wounded Adventurer|Ugh... uuh...$R;Wh-who are you...?$R;$PThis guy went and called for$R;help for me...$R;Thank you...$R;",
                    "|(Taking the wounded adventurer$R;and the Bawoo, you hurried out$R;of the cave.)$R;",
                ],
                act: Act::Warp(AIRSHIP.0, AIRSHIP.1, AIRSHIP.2),
                not_yet: "",
            },
        ],
        done: "@show 18000553 11 20 1\nGood work, you two.$R;That was tough this time,$R;wasn't it?$R;$P...You were the ones who saved$R;them.$R;\nRudel|{0}That young apprentice adventurer$R;and his brave partner Bawoo are$R;recovering now. They say they'll$R;be well again before long.$R;\nFlyfish|Phew... I'm so glad~$R;You did great! Fish will praise$R;you!$R;\nRudel|{0}Still, to fight that hard to$R;protect its wounded master...$R;That Bawoo and the apprentice$R;must have grown a very strong$R;bond... yes, a bond of trust.$R;$PBy the way, have you ever seen$R;this?$R;\nSalamander|Huh~? What's that?$R;It looks kinda fun!?$R;\nRudel|{0}Let's see...$R;I'll give this to you.$R;$PThis is called an Act Cube.$R;It lets your partner learn an$R;attack skill. Go ahead, use it.$R;\nOne Point|With Tiny Zero equipped, use$R;[That's Right!] to learn the new$R;skill 'That's Right!'.$R;$PThere are many other kinds of$R;Act Cubes too.$R;$PYou can easily buy them from the$R;Act Cube Machines next to$R;'Zanaf' and 'Marc' on the$R;Acronia Southern Plains, so$R;give them a try.$R;$PYou can reach the Acronia$R;Southern Plains from the south$R;of Uptown, through the$R;Acropolis South Bridge.$R;\nSalamander|Umm...$R;Well, I get that it makes you$R;stronger!$R;\n???|{0}Sorry, is Flyfish here...$R;Ah, there you are. I came to$R;find you. As usual, a request$R;came in asking for a huge batch$R;of sweets.$R;\nOh, welcome.$R;Is your work going well?$R;\n@show 18001519 10 19 1\nReceptionist|{0}Of course it is going well.$R;\nReceptionist|{0}I believe this is our first$R;meeting. Call me... yes, the$R;Receptionist.$R;$P...So you're the new adventurer.$R;You have good eyes. Tasty...$R;no, a fine radiance of the soul.$R;As Amis' pupil, your future$R;is bright.$R;\nSalamander|Oh, Sis, long time no see~!$R;Is it that sweets-lover again?$R;\nFlyfish|Geez, Fish taught them how to$R;make them the other day, and$R;still. But Fish's sweets are$R;sooo tasty, so Fish forgives$R;them~$R;$POkay, Fish is off!$R;See you later too!$R;\n@hide 18001705\nReceptionist|{0}Good to see Salamander and Amis$R;in fine health. And you two over$R;there as well.$R;\n|Yup, yup, you get it~$R;You and me are pretty much$R;one body and soul now, right?$R;\nReceptionist|{0}You two as well: if you feel$R;like it, come and visit me in$R;Downtown.$R;\nOh, that's right. Your work$R;seems hard, so I won't force$R;you, but I'd like you to show$R;up to class now and then.$R;\nReceptionist|{0}Hehehe...$R;With that, farewell!$R;\n@hide 18001519\nSalamander|Ahaha, even Sis is no match for$R;Teacher Amis. Having a habit of$R;skipping is rough. ...Oh, I'm$R;fine. My homework is almost$R;done.$R;$PAnyway, I'm glad that adventurer$R;and the doggy are safe. You two$R;too, of course! As expected of$R;you!$R;$PSomeday, when I can go along on$R;adventures too, take me with$R;you, okay!$R;\nHehe, I look forward to the$R;future.$R;$PStill, to think you can already$R;take on the Continental Cave...$R;time flies, doesn't it...~$R;$PThe Quest Counter has jobs about$R;the Continental Cave coming in$R;too, so try various ones to test$R;your skills. But don't overdo$R;it.$R;$P...The Glacial Tunnel in$R;particular is a difficult job,$R;so please be very careful.$R;\n@fade out\n@hide 18000553\n@fade in\nSalamander|Um, it's not exactly a down$R;payment or anything, but this.$R;I'd like you to keep it~$R;",
        home: &[18001704, 18001705, 18001627],
    },
    // 9. Fashionable (おしゃれとじつよう). Lines and staging: the 2017 recording (docs/trace/amis-tutorial-2017/
    // aster-l09.md), translated from its Japanese text.
    Lesson {
        step: TutorialStep::Step9Done,
        min_lv: 30,
        reward: (18001628, 50121100),
        navi: &[2, 3, 4],
        intro: &[
            "Welcome back.$R;You're getting close to the time$R;when you can change to a second$R;job, but as your teacher, I won't$R;recommend it just yet.$R;$PIf you want to get strong fast,$R;a second job learns new skills$R;easily, it's true. But first jobs$R;often end with strong skills,$R;and minding the basics pays off.$R;$PI won't force you. It's your$R;choice what to do... but that's$R;what I'll teach you, as your$R;teacher.$R;$PNow, I'd like to teach you$R;something new. May I start$R;today's lesson?$R;",
            "@ask Start the lesson?|Yes|No",
            // the server cannot cancel a lesson start: "No" only skips this no-op line
            "@nop",
            "@fade out\n@fade in\n@show 18001694 12 18 0",
            "Minnie Du|{0}Teacher Amis, I'm back~!$R;Minnie is full of energy today$R;too! Hey, Teacher Amis, were you$R;just talking about some lovely$R;clothes?$R;",
            "Minnie Du|{0}Whoa... a guest!?$R;$PEh, not a guest? A student?$R;Oh! The adventurer we've heard$R;so much about... that's you!?$R;",
            "Minnie Du|{0}I'm Minnie Du~$R;I'm studying here to become$R;a fine lady.$R;",
            "Your greeting is full of energy,$R;Minnie. That's lovely~$R;Since you seem interested,$R;let's study together.$R;",
            "Minnie Du|{0}Of course!$R;So, it was about clothes and$R;fashion, right? What kind of$R;talk was it? Minnie is sooo$R;curious!$R;",
            "Hmm, I'm not sure it's 'fashion'$R;the way you mean it, Minnie...$R;but we were talking about the$R;clothes made for each job.$R;",
            "Minnie Du|{0}Where can you get those$R;job clothes?$R;",
            "Some of them are sold by the$R;guild merchants in Northern$R;and Iron South...$R;",
            "But in this student's case,$R;you need to visit a certain$R;tavern in Northern.$R;",
            "Minnie Du|{0}Huh?$R;You can buy clothes at$R;a tavern?$R;",
            "Yes, that's right.$R;A girl named Valeria runs the$R;tavern, and her helper, a man$R;called Kumataro, will sell you$R;the clothes.$R;",
            "Minnie Du|{0}Minnie is curious... why is it$R;so much work just to buy$R;clothes? Helping out with this$R;and that, going on adventures...?$R;",
            "I'm no expert, so I don't know$R;the details... but long ago,$R;'who sells the job clothes'$R;was a secret, they say.$R;",
            "Minnie Du|{0}Why was it a secret?$R;Minnie doesn't get it at all.$R;",
            "...Hmm, let me see.$R;This is only my guess, but$R;maybe searching for who sells$R;the job clothes was itself$R;an 'adventure'.$R;",
            "Minnie Du|{0}Hmm... so, if you're an$R;adventurer, go adventure and$R;find it yourself... is that it?$R;",
            "Minnie Du|{0}............Minnie will now$R;go back home to the countryside.$R;",
            "Minnie Du|{0}I can't do it!$R;Minnie isn't that strong,$R;I could never collect them all!$R;",
            "Um... Minnie?$R;Collecting every job's clothes$R;is unreasonable to begin with.$R;$PAnd this time we're talking$R;about this student's equipment,$R;not yours, Minnie.$R;",
            "Minnie Du|{0}Oh, right~$R;Then Minnie will cheer for you$R;with all her might!$R;$PSo get some cuuute clothes$R;and come show them to Minnie,$R;okay!?$R;",
            "Let me see... they may not match$R;your job, but someday you'll need$R;to leave this continent for your$R;adventures anyway.$R;$PDo you feel like visiting$R;Fareast or Northern soon?$R;$PNorthern is a cold place and its$R;monsters are still strong, so be$R;careful. But just going to the$R;Northern Promenade might be$R;manageable.$R;$PUp to Fareast should be no$R;problem, but the dungeon deep$R;in Fareast City is very$R;dangerous. Better not go in$R;there yet.$R;",
            "Minnie Du|{0}Northern is sooo cold!$R;You have to bundle up nice and$R;warm, so be careful!$R;",
            "You don't need to force a trip$R;to Northern now, but you've been$R;near Fareast with Baruru and the$R;others, haven't you?$R;$PThis is free time, but going to$R;Fareast City at least once isn't$R;a bad idea.$R;...Just don't do anything$R;reckless, okay?$R;",
            "@ask Can you promise?|Yes|I'll be careful",
            // both answers go on to the same page
            "@nop",
            "Then take this with you.$R;You hand an entry pass to the$R;officer when you cross a border.$R;$P...As for passes to the other$R;countries, find out yourself$R;how to get them~$R;",
            "@fade out\n@hide 18001694",
            "One Point|You advance the event by getting$R;the Lv35 equipment made for$R;your job.$R;$PGet your job's equipment and$R;show it to Minnie Du.$R;$PTo get the Lv35 job clothes,$R;start the [Job Clothes Event]$R;navi from [Event Navi] in$R;[Quest Navi Info] in the menu$R;to be guided to the destination.$R;$PTo reach the destination, use$R;[Autorun] in Event Navigation:$R;your character starts moving to$R;the destination on its own.$R;",
            "@fade in",
        ],
        gift: Some((10041800, 1)),
        go: None,
        stops: &[
            Stop {
                npc: 18001694,
                name: "Minnie Du",
                with: &[],
                lines: &[
                    "Amis|Good work.$R;Did you get the clothes made$R;for your job?$R;$POh? Could it be...$R;$R;You got your job clothes,$R;didn't you! Congratulations~$R;\nLet me see, let me see!?$R;This one? Hoho~!?$R;\n............Hmm.$R;It's different from what I$R;imagined. Maybe it's strong as$R;armor, but...$R;$PFor Minnie, I was hoping for$R;something frillier, sparklier,$R;you know, cuter.$R;\nAmis|Favourite clothes and practical$R;equipment aren't always the$R;same thing, are they.$R;$R;So...$R;\nFashion or practicality...$R;what a tough choice!?$R;\n? ? ? ? ?|{0}I'm back~$R;Teacher, how are you?$R;\n? ? ? ? ?|{0}Minnie's the same as always...$R;wait, is something bothering$R;you?$R;\nTentacle|{0}Oh, nice to meet you.$R;Are you the new adventurer?$R;$R;I'm Tentacle.$R;Pleased to meet you~$R;\nAmis|Welcome back, Tentacle~$R;Is this your first time meeting?$R;This is our student, who is$R;studying to be an adventurer.$R;$PThis is Tentacle.$R;She's a wonderful cook. I can do$R;the housework too, but as a cook$R;I'm no match for her at all~$R;\nTentacle|{0}Teacher Amis, could I ask you$R;to taste my new dish next time?$R;$POh, but never come into the$R;kitchen while I'm cooking,$R;okay? If you do... ufufu.$R;\nTentacle|{0}By the way, what were you all$R;talking about? Minnie looks$R;rather crestfallen...$R;$P...Eh? You can't decide between$R;fashion and practicality?$R;...That's easy, you know?$R;\nEh!?$R;Wh-wh-what do you mean!?$R;\nAmis|I was just about to teach that.$R;But I missed my chance to$R;bring it up...$R;$PSince we're here, as a review,$R;Tentacle, could you teach Minnie$R;and our student about it?$R;\nTentacle|{0}There aren't many craftsmen$R;left now, but there's said to be$R;a technique called$R;[Weapon Fusion].$R;$PYou fuse gear you like the look$R;of into gear you use every day,$R;making them one item you can$R;use... was that it?$R;\nAmis|If you want to enjoy fashion,$R;[Weapon Fusion] is good to know$R;about.$R;$PIf you see an item with a star$R;mark on its icon at a golem stall$R;in town, its look was changed by$R;Weapon Fusion.$R;$PThe Weapon Fusion technique was$R;handed down by people called$R;fashion artisans, but those$R;artisans have become rare...$R;\nAmis|Honestly, I'd like the students$R;here to feel closer to Weapon$R;Fusion too, but it's hard to find$R;a teacher for it.$R;\nTentacle|{0}Come to think of it, I heard a$R;fashion artisan has come to the$R;Sewing Auntie's place.$R;\nAmis|My, is that true?$R;Then it's a chance to have a$R;fashion artisan do Weapon Fusion$R;for you.$R;\nAmis|Chances to ask one don't come$R;often, so as your teacher I'd$R;like you to try it this time...$R;that's what I think.$R;$PTentacle, could you take Minnie$R;and our student to the fashion$R;artisan?$R;\nTentacle|{0}Yes, of course~$R;",
                ],
                act: Act::Lv35Armor,
                not_yet: "Did you get your job clothes?$R;Come and show them to Minnie$R;once you have them!$R;\nOne Point|Get the Lv35 equipment made$R;for your job and show it to$R;Minnie Du.$R;",
            },
            Stop {
                npc: 18001696,
                name: "Minnie Du",
                with: &[18001695, 18001697],
                lines: &[
                    "@show 11000149 87 98 3\nAuntie~, hello!$R;Where's the fashionable$R;artisan!?$R;\nWh-what's going on!?$R;\n? ? ?|There was no work for me here$R;either... Thank you very much.$R;I'll try... somewhere... else...$R;I'll... uu... uuu, uuu...$R;\nTentacle|Um... I don't know what's going$R;on, so if you don't mind, could$R;you tell us about it?$R;\n? ? ?|First of all, I have no!$R;Uniqueness! No originality!$R;Nothing in the world only I can$R;do! I can't do any of that!$R;$PI can copy things I think are$R;good, but arranging, remaking,$R;thinking up coordination...$R;im-pos-si-ble!$R;\nTentacle|...So you're not a fashion$R;artisan, but a suspicious person$R;who's good at copying?$R;\nSuspicious Person?|I'm not suspicious! Not$R;suspicious at all, okay!?$R;\nSuspicious Person?|Uuuuu...$R;I just love beautiful things and$R;want to spread fashion to the$R;world. I'm just a fashion$R;artisan...$R;$PAh, do you know what a fashion$R;artisan is?$R;\nOf course I do!$R;No way, no way, are you a$R;fashion artisan!?$R;You are? Sooo amazing!$R;\nSuspicious Person?|But in the end, this world is$R;full of buy-once, throw-away$R;gear. A fashion artisan who keeps$R;your favourite outfit in use$R;doesn't get much work... sigh.$R;\nTentacle|Hmm... I've heard adventurers do$R;need it, though...$R;Do you have any good ideas?$R;\nOh, I know! Hey, hey, why don't$R;we talk to Teacher Amis about$R;it?$R;\nTentacle|Yes, that's best.$R;She may be young, but Teacher$R;Amis is a proper grown-up.$R;\nSuspicious Person?|Could it be... there's a job$R;for me!?$R;",
                ],
                act: Act::Warp(AIRSHIP.0, AIRSHIP.1, AIRSHIP.2),
                not_yet: "",
            },
        ],
        done: "@show 18001695 14 20 1\nEveryone, what's wrong?$R;You're all out of breath...$R;And who might this be...?$R;\nMinnie Du|{0}Listen, listen!$R;Teacher, actually...$R;\nTentacle|{0}...and that's what happened.$R;Can anything be done?$R;\nI see.$R;Then I have a great idea~$R;\nIf you like, would you try$R;being a teacher at this school?$R;$PI've long wanted to invite a$R;fashion artisan here, so the new$R;adventurers studying here could$R;feel closer to Weapon Fusion.$R;\nSuspicious Person?|Really!? Me!!?$R;I can work here!?$R;\nYes, by all means~$R;I can teach cooking myself, but$R;this school has had no teacher$R;who can give sewing lessons.$R;$PThe children here are full of$R;personality, so first I'd like$R;them taught to do ordinary$R;things well.$R;\nSarto|Of course my answer is 'yes'!$R;Please let me work here!$R;My name is Sarto!$R;\nSarto|By the way, Weapon Fusion costs$R;a fee. The higher the required$R;level of the gear you fuse, the$R;more work it takes and the higher$R;the fee, so be care...$R;\nMinnie Du|{0}Me, me, me, me!$R;Um, so, I want you to snap$R;Minnie's favourite look onto$R;this armor! This... and this!$R;$PDon't worry!$R;Minnie's been saving her$R;allowance! Come on, come on!$R;Let's go-go-go!$R;\nSarto|R-right.$R;Here goes, then.$R;\nSarto|Ah... well.$R;I'm not always perfect either.$R;Weapon Fusion can always fail,$R;you know.$R;\nMinnie Du|{0}Minnie's... Minnie's clothes...$R;are they okay!?$R;Oh, they're fine! Phew!$R;\nSarto|Fusion that attaches a look$R;never loses the look gear or the$R;stat gear, even if it fails.$R;So feel free to try...$R;$P...but the fee doesn't come$R;back, so watch out.$R;\nMinnie Du|{0}Uuuu, Minnie's allowance is$R;getting close to a pinch.$R;What if it fails again...$R;\nTavern Clerk|{0}Good news for you!$R;If you want to earn money,$R;transport quests are the thing$R;lately!$R;$PWell, we don't handle them here,$R;so you'll have to go to another$R;quest counter.$R;$PThey pay a bit more than hunt$R;or gather quests. If you're$R;curious, try the Downtown tavern$R;or the plains to the north,$R;south, east and west.$R;$P...Oh, that kid isn't an$R;adventurer. Too bad.$R;\nSarto|Um, if I remember right, you're$R;the new adventurer. If you do$R;Weapon Fusion, by all means use$R;them like crazy!$R;$PSo earn loads of money and do$R;loads of Weapon Fusion with me.$R;That'd be great!$R;\nTentacle|{0}Well then, I'll go to the$R;kitchen... I mean, I'll go back$R;to Downtown~$R;See you again~$R;\nMinnie Du|{0}Uuuu, Minnie won't lose!$R;I'll save my allowance and make$R;clothes fit for a strong, cute$R;lady!$R;\nMinnie Du|{0}Um, I asked you to show me your$R;job clothes and you did, so I'll$R;give you this as a present~$R;$PIt's a crown handed down in the$R;Du clan! You don't have to be a$R;king to wear it, but it's a$R;splendid crown. If you take it...$R;I might be a little happy?$R;\nHehe, well then, let's end$R;today's lesson here.$R;Good work~$R;\n@fade out\n@hide 18001695\n@fade in\nOh? A letter has arrived$R;addressed to you.$R;$PMaybe someone has finally sent$R;a job request naming you.$R;$PYes, that's right. When the$R;people in town trust you more,$R;you'll hear worries and requests$R;they never told you before.$R;$PThe letter is addressed to you,$R;so open it yourself.$R;$PIf there's anything you don't$R;understand, you can ask me.$R;",
        home: &[18001628, 18001698],
    },
    // 10. Conveyed Warmth (つたえたいつよさ). Lines and staging: the 2017 recording (docs/trace/amis-tutorial-2017/
    // aster-l10.md), translated from its Japanese text.
    Lesson {
        step: TutorialStep::Step10Done,
        min_lv: 35,
        reward: (18001629, 50122000),
        navi: &[2, 3, 4, 4],
        intro: &[
            "@fade out",
            "@show 18001689 18 16 2",
            "@show 18001690 17 17 3",
            "@fade in",
            "Well then, let's start the$R;lesson. This is your first time$R;meeting White Familiar and$R;Mummy, isn't it?$R;",
            "? ? ? ? ?|{0}Ah......$R;......no......, ha......$R;",
            "? ? ?|{0}Familiar, your voice is so$R;small nobody can hear a thing.$R;Even Mami knows that much.$R;$PHey, adventurer. Familiar is$R;going to say hello, so listen$R;properly.$R;",
            "White Familiar|Ah... I'm sorry. It seems my$R;voice was too quiet......$R;$PUm, my name is White Familiar.$R;The one with me is Mummy.$R;",
            "Mummy|Mami is Mami, got it?$R;You, what's your name?$R;......Hmm hmm, I see.$R;$P......$R;Hey, you. Do what Mami says.$R;Absolutely. ...What is it?$R;$PDon't get full of yourself just$R;because Mami likes you a bit.$R;",
            "Mummy, if you aren't gentle,$R;you'll scare them, you know?$R;",
            "Mummy|Gentle......?$R;Hey, you. Here, your hand.$R;Hold it out, quick.$R;$P......Mami's snack.$R;Half each, okay.$R;",
            "White Familiar|Um......$R;It seems Mummy has taken a$R;great liking to you.$R;Mummy likes people who seem$R;kind, so......$R;",
            "Mummy|Familiar, don't say extra stuff.$R;Mami'll give you candy, so$R;be quiet.$R;",
            "White Familiar|Hehe......$R;Then Mummy will tell you what$R;we were going to ask, right?$R;",
            "......Oh, you want someone to$R;read you a book? Well then, why$R;not ask our new student after$R;the lesson?$R;",
            "Mummy|......Hey. You.$R;Book...... read this.$R;And hold Mami and Familiar$R;in your arms. We read together.$R;",
            "Someone's Voice|{0}Excuse meeeee!$R;",
            "Oh, a visitor?$R;Yes, I'll lower the rope, so$R;please come on up~$R;",
            "@fade out",
            "@show 18001691 16 15 0",
            "@fade in",
            "Schmied|I am called Schmied, an$R;apprentice blacksmith wandering$R;the many lands, at your service!$R;$PI heard the other day that my$R;younger brother is in the care$R;of this school, and so I have$R;come, hoping that I too might$R;be allowed to work here!$R;",
            "White Familiar|A blacksmith...... sir?$R;",
            "Mummy|Are you stupid? This is a$R;school, you know? A place where$R;you go clang-clang is called a$R;'workshop'. Mami knows.$R;",
            "Um...... who might you be,$R;exactly?$R;$POh, could it be......$R;",
            "Sarto|{0}Brother!!$R;",
            "@show 18001698 14 15 0",
            "Sarto|Schmied is my older brother!$R;I can vouch for who he is!$R;",
            "Schmied|Indeed, I am Sarto's older$R;brother. As you can see, our$R;faces are two peas in a pod.$R;$PThe other day my brother wrote$R;that he'd 'become a teacher',$R;and I resolved, apprentice$R;though I am, to teach the$R;students something as well.$R;$PAlso, I heard that here in$R;Acropolis an apprentice smith$R;is working hard to rebuild his$R;own workshop, and I thought I$R;must do my best as well......$R;",
            "My, is that so?$R;A blacksmith... then could you$R;perhaps do things like$R;'weapon enhancement'?$R;",
            "Schmied|......O-of course.$R;Apprentice though I am, weapon$R;enhancement and such is a$R;piece of cake.$R;",
            "Really!? Then I should be the$R;one asking you.$R;$PIf you work here, Schmied, our$R;students can get to know weapon$R;enhancement much more closely.$R;",
            "Then, would you listen to the$R;rest from our technique teacher?$R;Learning from a real blacksmith$R;should help you more than$R;learning from me~$R;",
            "@fade out",
            "Schmied, I'll go hand in an$R;application at the city office,$R;so I'll be away for a little$R;while. Please look after the$R;students~$R;",
            "@hide 18001619",
            "@fade in",
        ],
        gift: None,
        go: None,
        stops: &[
            Stop {
                npc: 18001691,
                name: "Schmied",
                with: &[18001689, 18001690, 18001698],
                lines: &[
                    "Sarto|But that's amazing, Brother!$R;When did you learn to do$R;something as advanced as$R;'weapon enhancement'?$R;\nSarto|Wh-what's wrong?$R;Brother?$R;\nSarto|......D-don't tell me!?$R;\nWhite Familiar|Oh......? That gentleman seems$R;to be sweating somehow.$R;What could be wrong......?$R;\nMummy|Dunno. But Mami's curious.$R;$PHey, you. What's 'weppun$R;enhansment'? Teach Mami.$R;\nAh, yes!$R;Weapon enhancement is just as$R;it sounds: strengthening weapons$R;and armor.$R;$PIt is said to be a technique$R;developed in Iron South, where$R;I trained, and its true home is$R;surely Iron South.$R;$PBy enhancing, you can forge a$R;weapon or armor beyond its$R;original performance.$R;$PThe stat raised at that time$R;depends on the catalyst used.$R;\nWhite Familiar|I see, so weapon enhancement$R;has four aims...... is that$R;right?$R;\nPrecisely so.$R;\nIf I may explain the catalysts$R;a little further: there are the$R;'Life Crystal' that protects its$R;user, the 'Strength Crystal'$R;that raises attack,$R;$Pthe 'Magic Crystal' that raises$R;magic power, the 'Critical$R;Crystal' for sharp strikes, and$R;so on.$R;$PEach enhancement can use only$R;one kind of catalyst, but over$R;the up to 30 tries an item can$R;take, you may combine catalysts$R;however you like.$R;\nWhite Familiar|Um, in other words......$R;even if you use a 'Life Crystal'$R;for the first enhancement, you$R;can use a 'Strength Crystal'$R;for the second. Is that right?$R;\nMummy|Too hard! Just listening, Mami$R;doesn't get it. So try it!$R;Show Mami!$R;\nWhite Familiar|That's right. Seeing an actual$R;enhancement would be quicker to$R;understand, and I think it would$R;help you too, since you are the$R;one who goes on adventures.$R;\nSarto|Wh-what's the matter, Brother!?$R;\n............I haven't......$R;\nSarto|Huh?$R;\nT-truth be told!$R;I have never once succeeded$R;at a weapon enhancement!!$R;\nWhite Familiar|......Eh, that means......$R;you misrepresented yourself?$R;Even being a blacksmith?$R;\nMummy|You're a liar?$R;You lied to Amis?$R;\nSarto|W-wait! It's true my brother$R;is a blacksmith! He really$R;trained at the great factory$R;in Iron South!$R;\n......I, Schmied, have never,$R;never once told a lie!$R;$PRepairing and making weapons,$R;I take pride that I can do$R;fairly well. But enhancement...$R;enhancement alone......!$R;\nI strike and it breaks, I strike$R;and it breaks...... Weapons and$R;armor someone treasured, broken$R;by my own hands... it was$R;frightening... so frightening.$R;$PI prayed to the sun, to the$R;moon, that this time the$R;cherished weapon or armor would$R;not break, and swung my hammer$R;with all my heart......$R;$Pbut as if laughing at my fear,$R;the enhancement failed again$R;and again......$R;$PMy master and my seniors all$R;consoled me, but I could not$R;bear breaking what others$R;cherished, and the other day I$R;ran away from the workshop......$R;\nSarto|Brother...... poor thing......$R;\nWhite Familiar|Is there no way we can help$R;this gentleman get his$R;confidence back?$R;\nMummy|He still lied, that doesn't$R;change. ......But if it stops$R;being a lie, Mami will forgive$R;him.$R;\nMummy|Hey, this. Mami wanted you to$R;read this book, and it says$R;something about weapon stuff.$R;Mami can't read hard words.$R;\n|(The book Mummy handed you$R;seems to be a magazine for$R;adventurers. Inside the cover$R;is an article:$R;$P'Success! A catalyst with a high$R;success rate for beginners at$R;weapon enhancement!')$R;\nWhite Familiar|Perhaps, if we could get the$R;catalyst written about there,$R;Schmied could regain his$R;confidence.$R;$PIf only Schmied succeeds at an$R;enhancement, he can at least be$R;a teacher at this school, and$R;what he told Teacher Amis would$R;no longer be a lie, I think.$R;\nSarto|I'm asking you too, for my$R;brother! I heard Econa in$R;Uptown trades catalysts like$R;that for ECO Tickets!$R;\nMummy|......Let's go get it.$R;You, go with Mami.$R;That's an order.$R;\nWhite Familiar|Econa...... ah, the ECO Ticket$R;Collector, right? I often see$R;her near the Furniture$R;Craftsman in south central$R;Uptown...... Shall we go?$R;",
                ],
                act: Act::Warp(UPTOWN_LANDING.0, UPTOWN_LANDING.1, UPTOWN_LANDING.2),
                not_yet: "",
            },
            talk(
                18001693,
                "Mummy",
                &[18001692],
                &[
                    "Hey, gimme an enhancement$R;crystal.$R;\nWhite Familiar|Mummy, asking someone you've$R;just met like that is rather$R;rude. Greetings first......$R;\nECO Ticket Collector|Oh, you'd like an enhancement$R;crystal? If it's in exchange for$R;ECO Tickets......$R;\nECO Ticket Collector|Do you know about 'ECO Tickets'?$R;They're tickets issued by the$R;Guild Council and handed out to$R;adventurers who've helped keep$R;the town clean.$R;$PHere in Acropolis City, why not$R;help out Day and Lee?$R;\nWhite Familiar|Ah...... um, the adventurer here$R;only came along with us......$R;\nECO Ticket Collector|Ah, the adventurer who's made$R;a name lately. ...Surprised?$R;The names of adventurers who$R;work steadily are well known,$R;you know?$R;$PIf you're here with them, there$R;must be some reason behind it?$R;\n@fade out\n@fade in\nECO Ticket Collector|I see...... I understand now.$R;I thought I'd seen you two$R;somewhere before. You're$R;students at Amis' school.$R;\nWhite Familiar|You know Teacher Amis?$R;\nECO Ticket Collector|We live in the same town, and$R;she's an odd one who founded a$R;school so young. ......Now and$R;then I see her lost in$R;Downtown.$R;$PThat aside, your teacher is$R;trusted by the people of this$R;town, more than a little.$R;$PThe townspeople judge that an$R;adventurer with a real record,$R;like you, is someone they can$R;trust.$R;$P...Since I've heard the story,$R;and to save face for you and$R;Amis, just this once I'll give$R;you one enhancement crystal.$R;\n|(You received one$R;'~Enhanced Life Crystal'$R;from Econa!)$R;\n............Thanks.$R;Mami can say thank you, see.$R;\nWhite Familiar|Is this really alright? It must$R;be rather costly...... No, this$R;is proof that Teacher Amis and$R;you are trusted by the people.$R;\nECO Ticket Collector|As I said before, this time is$R;special. Don't forget that.$R;\nHey, let's go back to school.$R;",
                ],
            ),
            talk(
                18001689,
                "White Familiar",
                &[18001690, 18001691, 18001698],
                &[
                    "We're back, Schmied.$R;We got the catalyst from the$R;book, too.$R;\nSarto|Thank you, thank you!$R;Now my brother can get his$R;confidence back! Come on,$R;Brother! Try an enhancement!$R;\nSchmied|Ugh...... uuugh......$R;When I think I might fail even$R;with the catalyst the first$R;students I've ever taken on$R;prepared for me......$R;\nMummy|Nobody asked what you think.$R;Just do it.$R;$P......Familiar and Mami and this$R;one here went and got that$R;crystal.$R;$PAnd the home economics teacher$R;there introduced you to Amis.$R;You gonna throw it all away?$R;\nIt's scary...... isn't it?$R;Trying once more at something$R;you could never do before.$R;$PBut the regret of not doing it$R;hurts much...... much more than$R;the regret of failing. It$R;doesn't heal easily.$R;\nSchmied|Uuugh, I, I......!$R;Cheered on this much by the$R;students, can I back down?!$R;No, never!$R;\nSchmied|Ah......$R;\nSarto|Brother! Look closely!$R;It worked! It's a success!?$R;\nA success...... it is.$R;Congratulations.$R;\nMummy|......You're not a liar anymore.$R;Yeah, Mami's right.$R;\nSchmied|It worked...... For the first$R;time, a weapon enhancement$R;succeeded......!$R;\n@fade out\nAmis|Everyone, I'm back~$R;\n@fade in\nAmis|How's the lesson going? I handed$R;in the application papers, so$R;Schmied is now officially a$R;teacher at this school~$R;\nSchmied|Y-yes!$R;For Amis, for the students!$R;I shall give it my all!$R;\nAmis|Likewise~$R;I look forward to working with$R;you.$R;\nAmis|...Oh, right. When I stopped by$R;the tavern in Downtown on$R;another errand, I met a$R;blacksmith from Iron South.$R;$PTalking with him, it turned out$R;he's the master of the workshop$R;where Schmied trained~$R;$PWhen I told him about Schmied he$R;was a little surprised, but he$R;said, 'He'll be fine.' He gave$R;you his seal of approval.$R;\nAmis|It seems he came to Acropolis$R;looking for someone, but since$R;he'd found them, he went home$R;just a little while ago.$R;$PI invited him to the school, but$R;he's busy, so maybe another$R;time, he said.$R;\nWhat a wonderful master.$R;\nMummy|Hmph, what an impatient guy.$R;He should've brought souvenirs.$R;......Hm? Souvenirs?$R;\nMummy|The receptionist told Mami to$R;come to Downtown 'cause she has$R;souvenirs. Mami's going back to$R;Downtown. See ya.$R;\n@hide 18001690\nThank you so much for today.$R;Mummy and I could never have$R;solved it on our own.$R;$PAnd besides......$R;$PFor a little while, I was able$R;to feel somehow nostalgic.$R;$P......So, um, as thanks for$R;your help, if you'd like,$R;please take this......$R;",
                ],
            ),
        ],
        done: "Schmied|If you ever need advice on$R;weapon enhancement, I shall take$R;it on any time, so do not$R;hesitate to ask!$R;\nWell then, that's the end of$R;today's lesson~$R;\nI can't call you a newbie$R;anymore. It's a little lonely,$R;but soon you'll be graduating$R;from this school......$R;$PBut your real adventure begins$R;after you graduate. I'm sure a$R;great adventure awaits you~$R;\n@fade out\n@fade in\nOh? A letter has arrived$R;addressed to you.$R;$PIt's addressed to you, so open$R;it yourself.$R;$PIf there's anything you don't$R;understand, you can always ask$R;me, though.$R;",
        home: &[18001691, 18001698, 18001690, 18001689, 18001629],
    },
    // 11. Where's The Heart (こころざしのありか). Lines and staging: the 2017 recording (docs/trace/amis-tutorial-2017/
    // aster-l11.md), translated from its Japanese text.
    Lesson {
        step: TutorialStep::Step11Done,
        min_lv: 40,
        reward: (18001630, 50122600),
        navi: &[2, 3, 4, 5, 6],
        intro: &[
            "Welcome back.$R;I think it's about time I taught$R;you something new.$R;Shall we start the lesson?$R;",
            "@show 11001972 18 9 0",
            "Today we'll study history...$R;and IRIS cards. For that, I've$R;invited an expert:$R;Professor Zinnia~$R;",
            "|{0}Ooh, a guest, a guest!$R;",
            "Professor Zinnia|{0}U-um...$R;I'm... researching IRIS cards.$R;My name is... Zinnia.$R;$R;Pleased to... meet you, okay?$R;$PUm, well... I'm sorry.$R;I'm not very... used to$R;talking with people...$R;Um, IRIS cards... that's$R;the topic... isn't it.$R;$PFirst, long, long ago...$R;back then... in this world,$R;over limited resources...$R;wars broke out... in many$R;countries...$R;$PAcronia once had a nation$R;called the Kingdom of Acronia,$R;and... ah, I'm drifting a$R;little off topic...$R;",
            "No, it's a fascinating story~$R;...Still, this time, could you$R;make IRIS cards the main$R;subject of the lesson?$R;",
            "Professor Zinnia|{0}Y-yes...! Understood...$R;Um, I'll continue... okay?$R;$PAn IRIS card is... the 'power$R;of feelings' scattered across$R;the world, set into the shape$R;of a thin plate... that's the$R;closest way to put it, I think.$R;$POriginally... in this world,$R;the 'power of feelings' can$R;become matter... that does$R;happen. Though it's quite$R;rare...$R;$PAcropolis has... a fairy tale$R;that says... dear people and$R;precious... memories someday$R;become beautiful stars...$R;and... come back...$R;$PLike this... a 'heart that$R;thinks of someone', normally$R;unseen, truly taking shape...$R;unproven, but it lives on...$R;in rumours... and fairy tales.$R;$PIRIS cards are... that 'power$R;of feelings', crystallized...$R;please think of them... that$R;way...$R;$PThat said... they're still$R;in an unstable state...$R;",
            "|{0}Hey... I think I'm in trouble.$R;The sleepiness is...$R;",
            "|{0}(...I'm getting sleepy.)$R;",
            "@ask What will you do?|Just give in to sleep...|I can't fall asleep in class!",
        ],
        gift: None,
        go: Some(DREAM),
        stops: &[
            Stop {
                npc: 18001791,
                name: "Picture Showhouse",
                with: &[],
                lines: &[
                    "Welcome. A guest here...$R;it feels like it's been ages,$R;and yet also like someone$R;came just recently.$R;$P...Wait, you actually came$R;here the other day, didn't you?$R;$PComing here twice... what an$R;unusual person you are...$R;Perhaps my feelings and yours$R;are connected somewhere,$R;in some way.$R;",
                    "So, why are you here?$R;",
                    "...Hmm hmm, I see. Dozing off$R;in class... Still, that's an$R;interesting story.$R;$PIt seems those cards can be$R;attached to weapons and armor$R;to give all sorts of effects~$R;$PLet's see... hmm. Each card$R;holds feelings with its own$R;direction... an ability vector,$R;and that decides which effect$R;comes out.$R;",
                    "For example, letting you carry$R;lots of luggage, or making you$R;take less damage.$R;$PI see~ A technique that gives$R;such limited effects, and those$R;effects tied to someone's$R;feelings or to stories...$R;",
                    "Well, that's unexpected, but$R;it's fun~$R;$PAnd depending on the strength$R;of this vector, the effect$R;comes in stages...$R;$R;Huh, asleep again?$R;$PDozing off while dozing off...$R;how very skilful...$R;",
                ],
                act: Act::Warp(AIRSHIP.0, AIRSHIP.1, AIRSHIP.2),
                not_yet: "",
            },
            Stop {
                npc: AMIS_ID,
                name: AMIS,
                with: &[],
                lines: &[
                    "@show 18001687 12 21 1",
                    "@show 18001630 14 21 7",
                    "?????|{0}I'm back... desu.$R;Teacher Amis, who is this...?$R;",
                    "???????|{0}...Merging the info I've heard$R;and matching it to that$R;adventurer: high probability$R;it's the adventurer student who$R;joined this school. Correct?$R;",
                    "Correct, Automedic~$R;Let me introduce them to you.$R;$PThe one who just guessed who$R;you are is Automedic. She does$R;something like health committee$R;work at this school.$R;",
                    "Automedic|{0}...Nice to meet you.$R;",
                    "Next to her is Draki.$R;",
                    "Draki, I think you've heard$R;about it from the other kids:$R;this is the adventurer studying$R;at this school. You two, be$R;good friends, okay?$R;",
                    "Draki|{0}Yes, nice to meet you...$R;desu.$R;",
                    "Automedic|{0}By the way, what were you$R;talking about just now?$R;IRIS... cards?$R;",
                    "Draki|{0}...That the power of thinking$R;of someone, of something, can$R;dwell in such a small card...$R;this one is moved...!$R;",
                    "Automedic|{0}...Mm. I understand what's$R;being said, but somehow it$R;doesn't feel real.$R;$PIn the first place, what is a$R;'heart'? Even when I think I$R;understand, sometimes I get$R;terribly anxious...$R;$PDoes this card have a heart?$R;Does part of a heart dwell in$R;it? Can it be quantified? Can$R;it be seen as numbers?$R;...Teacher, which is it?$R;",
                    "Draki|{0}This one just took it as it$R;is, but Automedic is a$R;worrier... Have you already$R;been making use of IRIS cards,$R;desu?$R;",
                    "Let me see... actually trying$R;it is the best way to deepen$R;your understanding...$R;$P...Yes, that's it, let's do$R;that~ How about going to see$R;Professor Zinnia right now?$R;",
                    "Automedic|{0}I want to go.$R;I want to know. What a 'heart'$R;is. What feelings are like.$R;",
                    "Would you take Automedic and$R;Draki to Professor Zinnia$R;for me? I'm counting on you~$R;",
                ],
                act: Act::Warp(UPTOWN_LANDING.0, UPTOWN_LANDING.1, UPTOWN_LANDING.2),
                not_yet: "",
            },
            talk(
                18001687,
                "Draki",
                &[18001686],
                &[
                    "Automedic|...Teach me about the power$R;of feelings.$R;",
                    "Professor Zinnia|Eh?$R;Ah, um...$R;It's you... and from the$R;school...$R;",
                    "Excuse us. We were let in by$R;the person at the entrance, but$R;you seemed to be thinking about$R;something, so...$R;",
                    "Professor Zinnia|Ah...$R;I-I'm sorry.$R;I was lost in thought...$R;Um, today is...$R;$PAh... yes. Teacher Amis$R;contacted me... A field trip,$R;right. First, a little theory...$R;um, I'll teach you what you$R;should know before trying it.$R;$PIRIS cards were... made by$R;taking over... the research in$R;a book called the 'IRIS Report',$R;dug up from... war-era ruins$R;under... Acropolis.$R;",
                    "Professor Zinnia|These 'IRIS cards' hold...$R;a small... amount of the$R;'power of feelings'...$R;$PBut the 'power of feelings'...$R;is unstable... so if it isn't$R;protected... it can slip away$R;before you know it...$R;$PFor you adventurers... to use$R;them, you attach... an 'IRIS$R;card' to a slot... on a weapon,$R;armor or chest accessory... and$R;gain that card's ability.$R;",
                    "Um... how do we attach that$R;card to this one's weapons and$R;armor...?$R;",
                    "Professor Zinnia|To attach... an IRIS card...$R;that equipment needs... its$R;own... 'slot'.$R;",
                    "Professor Zinnia|Ah... 'slot' is just... an easy$R;name for it... the principle$R;is... um... a little unusual.$R;",
                    "Professor Zinnia|Um, how should I put it...$R;an ordinary weapon... has$R;no heart, right?$R;",
                    "Automedic|...A weapon doesn't need a$R;heart. I think that's obvious.$R;",
                    "Professor Zinnia|Opening... a slot... is like$R;making... a vessel... for a$R;weapon or armor... without a$R;heart... so it can receive$R;a heart.$R;",
                    "Um, this one would like to$R;actually try it... is that$R;alright, desu?$R;",
                    "Professor Zinnia|Ah... yes, I'm sorry.$R;When it's about my research...$R;Then, please take these.$R;",
                    "Professor Zinnia|The 'weapon'... I just gave you$R;already has... an open slot$R;for an 'IRIS card'. I'll give$R;you... an IRIS card, so please$R;try attaching it.$R;",
                    "|(You received the 'Noble Rod'$R;and the IRIS card 'Enigma Egg'$R;from Professor Zinnia!)$R;",
                    "One Point|Select a piece of equipment in$R;your inventory and right-click$R;to see its item information.$R;$PTo attach a 'Card', select$R;'Card' in the item information$R;to open the card exchange$R;window.$R;$PIn the card exchange window,$R;double-click or drag and drop$R;the card you want from your$R;cards to attach it.$R;$PAn attached card is lost in$R;battle unless you lock it with$R;the 'SLOT LOCK' button at the$R;top centre of the card$R;exchange window.$R;$POnce a card is attached, always$R;lock it with the 'SLOT LOCK'$R;button.$R;",
                    "Professor Zinnia|Um... once you've finished$R;attaching... the IRIS card...$R;please... talk to Automedic$R;and Draki... for me.$R;",
                    "Automedic|Um... is this right?$R;Could you take a look later...$R;",
                ],
            ),
            Stop {
                npc: 18001686,
                name: "Automedic",
                with: &[18001687],
                lines: &[
                    "The weapon Professor Zinnia$R;gave us... they said if we$R;lose it, we can't get a second.$R;",
                    "Could you check my IRIS card$R;attachment...?$R;",
                    "Ah, that helps...$R;Now it's attached.$R;",
                    "Draki|...Somehow it's a warm$R;feeling, desu. If Automedic$R;understands too... this one$R;is happy as well.$R;",
                    "Professor Zinnia|Yes... if you felt something,$R;I'm... happy...$R;",
                ],
                act: Act::Warp(AIRSHIP.0, AIRSHIP.1, AIRSHIP.2),
                not_yet: "",
            },
        ],
        done: "@show 18001687 12 21 1\nWelcome back.$R;Everyone, how did it go?$R;\nAutomedic|The direction of the power of$R;feelings held in an IRIS card$R;is apparently called its$R;'ability vector'.$R;$PAnd the power that shows$R;itself is apparently called a$R;'release ability'. I confirmed$R;it strengthens all sorts of$R;abilities, at least a little...$R;\nDraki|{0}How to put it...$R;it feels like someone is right$R;beside you... that kind of$R;feeling, desu.$R;\nAutomedic|Mm... what Draki is saying,$R;now I understand a little.$R;\n|You, and me, and someone$R;else... probably, this$R;card's...$R;\nHehe... that's right~$R;What you can see as numbers and$R;what you can't see are both$R;correct. It isn't just one$R;or the other.$R;$PThe wish to feed someone a$R;feast won't fill their stomach$R;on its own, but without that$R;wish, even a fine feast ends$R;up tasting bland.$R;$PWhen you have both, that's$R;happiness. ...Still a little$R;difficult, maybe?$R;\nDraki|{0}This one sort of understands$R;what you mean. Sometimes the$R;wish to protect alone can't$R;do anything, desu.$R;\nAutomedic|Even with power, if there's$R;nothing you want to do, you$R;can't do anything... you only$R;end up being used...$R;Sorry for dragging you along.$R;$PUm... ah, w-well.$R;Th... thank you.$R;It's not much as thanks, but$R;this... will you take it?$R;\nDraki|{0}Well then, this one has$R;errands in Downtown, so I'll$R;go ahead, desu. Thank you for$R;today. If anything comes up,$R;see you again... desu.$R;\n@hide 18001687\nNow, there's someone I'd like$R;to introduce~ ...Draki just$R;missed her, didn't she.$R;$PI wanted you all to get closer$R;to IRIS cards, so I asked a$R;craftswoman, and...$R;$PGuess what!$R;She kindly said yes~$R;\nAsh Colchica's Sister|Hello! Amis invited me, so$R;from today I'll handle slot$R;expansion here!$R;$PI also do 'assembling': putting$R;10 of the same card together$R;into one slightly stronger$R;IRIS card!$R;$PAs a token of our friendship,$R;please take this! Using it$R;when you expand a slot raises$R;the chance of success!$R;\n|(You received the '~Slot Drill$R;(Beginner)' from Ash$R;Colchica's Sister!)$R;\nAsh Colchica's Sister|Slot expansion needs all sorts$R;of materials, so please get$R;those yourself. For details,$R;I think asking Professor$R;Zinnia would be good!$R;\nWell then, that's all for$R;today's lesson. Next... I'm$R;slowly running out of things$R;to teach you.$R;$PIt'll be lonely, but your real$R;adventure begins after you$R;graduate from this school.$R;What you want to become from$R;here on, think it over well.$R;\n|{0}...From here on, huh.$R;Are you thinking about$R;anything?$R;$PI always wanted to become an$R;adventurer, but I never really$R;thought past that...$R;It's hard.$R;\nThere's no need to rush your$R;decision. Take your time, find$R;out what you can do, and then$R;decide. ...You too.$R;",
        home: &[18001630, 18001688],
    },
    // 12. Time of Departure (たびだちのとき). Lines and staging: the 2017 recording (docs/trace/amis-tutorial-2017/
    // aster-l12.md), translated from its Japanese text. The partner speaks with an empty name plate, as recorded.
    Lesson {
        step: TutorialStep::Step12Done,
        min_lv: 45,
        reward: (18001631, 60052900),
        navi: &[2, 3, 3],
        intro: &[
            "Welcome~$R;...Oh my, what's wrong?$R;\n|{0}...Mm.$R;Ah, yeah. You know, somehow...$R;I feel like someone called me.$R;Maybe I just imagined it.$R;\nHehe, maybe the Bond Tree over$R;there is calling you.$R;\n|{0}The Bond... Tree...?$R;\nYes. A seed the students of this$R;school found grew into that tree.$R;In only about a year...$R;Strange, isn't it?$R;$PMost students who come to this$R;school are called Alma: monster$R;children who gained a human$R;heart and can take human form.$R;$PAs you both know, they're all$R;good kids, you know?$R;\n|{0}Alma... what's that?$R;Is it different from me?$R;Are there other people who felt$R;called by this tree?$R;\n...This tree called out to the$R;Alma and tried to bloom by$R;itself. Some Alma heard its$R;voice.$R;$POf course, one look at the tree$R;now tells you how it turned out~$R;So maybe you too...$R;$P...Say. Adventuring together$R;with this adventurer, what did$R;you come to feel?$R;What do you want to do next?$R;$PYou have a record now, and the$R;trust of the people in town.$R;If you wish, you could go$R;independent as an adventurer$R;of your own...$R;\n|{0}Um...$R;What do I want to do...?$R;What should I do...?$R;",
            "@ask What will you say?|You have to decide yourself|What do you want to become?",
            "|(You told them: 'It's better to$R;decide your own future$R;yourself.')$R;",
            "|{0}Yeah, you're right...$R;Mmmm... if I think too hard,$R;smoke will come out of my head!$R;\n|{0}The kids at this school were$R;all the same kind of being$R;as me...$R;A human body... huh.$R;\n@show 18001684 11 16 7\n@show 18001685 13 16 1\n???|{0}Teacher Amis, good work today.$R;I'm a little late, but...$R;I came to hand in my homework.$R;\n???|{0}Hehehe, you seem to be in good$R;shape lately, Amis.$R;\nBuch, good work. And welcome$R;back, Death~ Your homework...$R;yes, it's well done. I'll look$R;at it properly later.$R;$PUm, this is the first time you$R;two have met these two, right?$R;\nBuch|{0}Yes, I think so...$R;Nice to meet you, I'm Buch.$R;I look forward to knowing you.$R;\nDeath|{0}I am Death.$R;Treat me well.$R;\nRight away, let me teach you one$R;thing. Have you seen the street$R;stalls? Adventurers often set$R;them up on the drawbridges.$R;$PAs you go on adventuring, a time$R;will come when you want to buy$R;or sell items...$R;$PDeath, here's a question.$R;What is a street stall?$R;\nDeath|{0}Oh, called on the moment I$R;arrive. Still, I can't shame$R;myself in front of these two.$R;$PA stall is a place where$R;adventurers buy and sell what$R;they found on adventures and all$R;sorts of things. An adventurer$R;can open one, too.$R;$PA Merchant-type adventurer may$R;run it alone... but most seem to$R;leave a Golem to mind the shop.$R;\nYes, thank you. That's right~$R;$PMaybe I should explain Golems,$R;Marionettes and stalls in detail$R;here... What shall we do?$R;\nBuch|{0}...Something bugs me. How are$R;Golems and Marionettes$R;different...? A Marionette$R;becomes a Golem, right?$R;",
            "@ask What interests you about stalls?|What's a Marionette?|I'm fine now!",
            "|{0}Hey hey, what's a Marionette?$R;\nThen, about Marionettes.$R;A Marionette lends its power to$R;an adventurer. For example, turn$R;into Marionette Insmouth and you$R;run faster, which is handy...$R;$Pand you even look like an$R;Insmouth, you know?$R;\n|{0}Eh!?$R;Really?$R;\nBut turning into a Marionette is$R;a kind of possession, so it$R;can't last long. About three$R;minutes... after that you need$R;about five minutes of rest.$R;$PMarionettes are made in Tonka,$R;and people of suited races also$R;work as Marionettes. Strictly$R;they may differ, but for users$R;they're the same~$R;$PI don't know much beyond Tonka's$R;Marionettes myself, but I've$R;heard some people work as$R;Marionettes and get paid.$R;$PActually, someone who knows more$R;than me is near the Black Church.$R;A woman called Elina. Have you$R;met her yet? She can also help$R;you get a Marionette~$R;",
            "@ask What interests you about stalls?|What's a Golem?|I'm fine now!",
            "|{0}Then what's a Golem?$R;\nA Marionette is something an$R;adventurer possesses to borrow$R;its power... a Golem is a$R;Marionette given a will, so it$R;does things on its own.$R;$PMaking a Marionette a Golem lets$R;non-Merchant adventurers open$R;stalls too, so they're quite$R;familiar. Most stalls on the$R;drawbridges are run by Golems.$R;$PA Golem is like a little helper$R;who works only while its owner$R;is resting.$R;$PTalk to the representative of$R;the Marionest Guild on the 4th$R;floor of the Guild Palace to$R;learn more. But I hear they're$R;odd, so a plain visit won't do...$R;\nDeath|{0}So go in costume, is that it?$R;Plenty of oddballs among humans$R;too...$R;",
            "@ask What interests you about stalls?|What's a Golem stall?|I'm fine now!",
            "Then, how to use a Golem stall...$R;Buch, could you teach them?$R;\nBuch|{0}Sure~ Double-click the Golem in$R;your bag to start it. Then you$R;can tell it to mind the shop,$R;open storage, buy items$R;and so on.$R;\nOne Point|A Golem works while you are$R;logged out of the game.$R;When logging out, choose$R;'Leave the Golem and quit$R;the game'.$R;$PIf you log in with another$R;character on the same account,$R;the Golem stops working.$R;Please be careful.$R;\nOne Point|Selling and buying at stalls.$R;$PSet your Golem stall to mind$R;the shop to sell spare items.$R;Prices start at '1G', so don't$R;forget to change the price.$R;\nOne Point|To buy, you need one of the$R;item you want in hand. The price$R;you set is how much you pay$R;for each one.$R;$PYou can't buy for more than the$R;money you carry. Please be$R;careful.$R;",
            "Yes, thank you. That's right~$R;Minding the shop and buying only$R;run while you're resting... so$R;don't sit waiting and wonder why$R;nothing in your stall sells.$R;$POnly Merchant-type adventurers$R;can sell by themselves.$R;\nIf there's anything you don't$R;understand later, open [System]$R;from the [Menu] and check [Help]~$R;\nBuch|{0}Marionettes and Golems...$R;there are all sorts of things.$R;I thought they might be like us$R;Alma, but they're quite$R;different.$R;\n|{0}Ah!$R;That, that's it.$R;That's what I was wondering.$R;\nDeath|{0}...What is it? What are you$R;curious about?$R;\n|{0}Hey hey, are you Alma too?$R;How did you get human bodies?$R;\nBuch|{0}Hmm... it was almost by chance...$R;I learned about humans from books$R;people left behind... oh, wait,$R;maybe I took human form first.$R;\nDeath|{0}Hm... You watched adventurers$R;until you wanted to adventure$R;yourself, and so came out?$R;$POnes like you, I thought, almost$R;always come out because someone$R;needs them... What an odd one.$R;$PIf you wish for a human form,$R;then become one. You need only$R;wish strongly. Whether it works$R;is half luck, but perhaps...$R;\n|{0}It's true! I did it!$R;Look, look!$R;I'm the same as you!$R;\n...Don't overdo it, okay?$R;Keeping a human form as an Alma$R;takes more time. You have to go$R;slowly...$R;\n|{0}Huh?$R;Really?$R;Teacher, you know a lot~$R;\nDeath|{0}Hm, it changed more easily than$R;I expected. I didn't even get$R;the chance to act important.$R;$PUntil you're used to it, it$R;drains your spirit and strength$R;badly, so don't push yourself.$R;It once caused a big commotion,$R;you know.$R;\nThat's right. You're still$R;growing too, so until your heart$R;and body are a bit stronger,$R;hold off on transforming.$R;\n|{0}...Hey hey. I'm curious.$R;What are Alma, anyway?$R;\nDeath|{0}...Hm, now that you mention it,$R;I haven't explained that yet.$R;\nDeath|{0}You should listen too.$R;We stand beside you as your$R;neighbours, after all...$R;$PBut it's a long story.$R;Speak to me when you have time.$R;",
        ],
        gift: None,
        go: None,
        stops: &[
            talk(
                18001684,
                "Death",
                &[18001685],
                &[
                    "What are Alma, to begin with...$R;A very difficult question, but$R;let us sum up what we know.$R;Buch, can I count on you?$R;\nBuch|Yes, leave it to me.$R;Recording things is my job.$R;$PFirst, 'Alma' seems to mean$R;'soul' in some language.$R;$PIt's not clear who started saying$R;it... but somehow everyone$R;already knew it, I think?$R;$PIt differs from one to another:$R;Alma were monsters at first, so$R;how much each one knows about$R;humans varies a lot...$R;\nAmis|That's right, at first it was$R;chaos. Don't take other people's$R;things, it's dangerous to jump$R;off an airship...$R;$P...Now it's all just funny$R;stories. They're all good kids,$R;just like you two.$R;\nMany Alma also came to town$R;knowing nothing of human$R;society, only curious about$R;humans. That is why this school$R;was made.$R;$PBefore the school existed, Amis$R;took in the Alma who knew nothing$R;of the world and taught them the$R;ways of human society. That is$R;why we are where we are now.$R;$PAn Alma looks very much like a$R;human. Perhaps you too have seen$R;my kin around town without$R;knowing it.$R;\nBuch|It's not certain, but the power$R;of feelings that fills this world$R;seems to be what led to us Alma$R;being born.$R;$PAlma began to appear in this$R;world at about the same time, so$R;something may have set it off...$R;but for now there seems to be no$R;way to find out.$R;$PSince then, a monster that grows$R;curious about humans and gains a$R;heart close to theirs sometimes$R;suddenly becomes an Alma one day.$R;$PSo I thought that child might$R;too...$R;\n|{0}Hmm... so a lot happened, huh.$R;$PI wanted to look like you, a$R;human, and while listening I$R;went 'Hiyaa!' and it just worked.$R;$PBut it's sooo tiring. I'm hungry$R;too, I'm totally worn out!$R;Human bodies are hard work, huh!?$R;\nAs I said before, your body$R;can't keep up yet. For a while,$R;training heart and body is best.$R;...Now then.$R;\n|{0}Yeah, what?$R;\nAmis tells me you two will soon$R;graduate from this school. I$R;thought I'd ask what you will$R;do from now.$R;$PYour partner, the adventurer,$R;will go on gaining experience$R;as an adventurer.$R;$PBut for you... there is another$R;road too.$R;$PIf you like, you could work at$R;the Quest Counter... or a place$R;like it that I run.$R;$PThere are strange guests, but$R;everyone around is an Alma like$R;you, so it's a good place to get$R;used to an Alma body.$R;$P...Still, I am not the one who$R;chooses. What will you do?$R;\n|{0}Ah...$R;\n|{0}Um... you know. You keep getting$R;stronger and stronger, and$R;sometimes I worried I'm just$R;your tag-along.$R;$PBut... adventuring with you is$R;really fun, I think.$R;$PI'm still like this, so I might$R;cause you trouble. But...$R;will you keep adventuring with$R;me forever?$R;\n|(You answered: 'Of course!$R;Count on me from now on, too!')$R;\n|{0}...!$R;That's right! Adventure!$R;You're my partner, after all!$R;Ehehe, I lost my nerve a bit.$R;\n|{0}...Let's keep going together.$R;Thanks!$R;\nHm, it seems you've decided.$R;Then let me ask again.$R;What will you do?$R;\n|{0}Yeah, I'm staying with my$R;partner from now on too!$R;...Thanks for inviting me.$R;\nIt's nothing. Your partner, too,$R;has a rather tasty-looking soul$R;for a human. A fitting one to$R;follow.$R;$PStill, your problem isn't solved$R;yet. You need much more training$R;to keep an Alma body. Keep$R;training together with your$R;partner.$R;$PLet me see... by the time you$R;both reach level 50, your body$R;and heart should be settled.$R;\nBuch|...Oh right, Teacher Amis. The$R;Mixed Knights asked us to tell$R;the graduates about something.$R;Wouldn't it be just right for$R;these two?$R;\nAmis|Ah, the 'Daily Dungeon'? Well...$R;it may be a little early, but$R;trying it to test their skills$R;could be good.$R;\n|{0}That Daily Dungdong, what is it?$R;Testing skills means...$R;an adventure!?$R;\nAmis|I don't know who runs it either,$R;but I hear it's a training place$R;adventurers enter together with$R;their partner.$R;$PThe dungeon changes by the day,$R;and you can gain lots of$R;experience, deepen your partner's$R;trust or earn money.$R;\nOne Point|The Daily Dungeon is an easy$R;dungeon meant for adventurers$R;to enjoy with their partner.$R;$PEnter by choosing Quest Navi$R;Info from the menu bar on the$R;screen, then Daily Dungeon.$R;$PDEM characters can enter alone;$R;other races can enter only with$R;a partner or ride partner$R;equipped.$R;$PIt has 'Beginner' and 'Advanced':$R;Beginner suits about Lv50,$R;Advanced Lv100 and above.$R;The reward changes by the day:$R;'EXP', 'Trust' or 'Gold'.$R;\n|{0}Ooh, sounds fun!$R;Let's go sometime!$R;\nBuch|And also... this is easy for$R;you two by now, but near the$R;'Job Request Board' beside the$R;White Church in Uptown, there are$R;two girls called Day and Lee.$R;$PThey want to become heroes, so$R;they ask adventurers for all$R;kinds of work. If you like,$R;please hear them out.$R;$PTo ordinary people you're already$R;adventurers they look up to~$R;\n|{0}Adventurers they look up to...$R;that sounds nice...! Let's help$R;those girls out big time too!$R;Right! Right!$R;\nAmis|Once your job level reaches 50,$R;think about changing to the job$R;above it... a second job.$R;$PAsk the guild masters at the$R;Guild Palace or the priests at$R;the churches, and they'll$R;advise you.$R;\nBuch|I heard you can change to a$R;second job fairly early. Is it$R;better to raise your job level$R;all the way first?$R;\nAmis|It's true you can change now,$R;and I won't force you... but you$R;learn handier skills that way.$R;$POnce you change to a second job,$R;you can't go back... so even if$R;it takes a while, it's better to$R;learn the basics properly.$R;\n@fade out\nOne Point|Raise Tiny Zero to level 50$R;and talk to Amis. Also give$R;Tiny Zero snacks to raise its$R;partner rank.$R;$PChanging your character to a$R;second job makes fights$R;smoother.$R;$PTo change to a second job, talk$R;to each guild master and take$R;the test.$R;$PVates change jobs at the 'White$R;Church', Warlocks at the 'Black$R;Church', and other jobs at the$R;'Guild Palace'.$R;\n@fade in",
                ],
            ),
            Stop {
                npc: AMIS_ID,
                name: AMIS,
                with: &[18001684, 18001685],
                lines: &[
                    "Death|Hm... it seems you've grown in$R;heart and body, and settled...$R;It's about time...$R;\nPlease watch over it for us.$R;\nBuch|It feels safest being with you,$R;I think... So please stay$R;with it.$R;\nDeath|Calm your heart... and listen$R;for the voice. The voice welling$R;up from within, the voice$R;calling you from afar.$R;$PThe singing, like a prayer...$R;And picture it. Wish strongly.$R;That new form of yours...!$R;\n|(Tiny Zero became$R;Tiny Zero Alma!)$R;\n|{0}...Oh? Alright, I'm not dizzy$R;like last time! Look! I've got$R;a body like yours!$R;\nBuch|Congratulations~$R;\nDeath|Still, you are unripe. Go with$R;your partner and see this wide$R;world.$R;\n|{0}Yeah! From now on I'll go all$R;out on adventures and studying!$R;Teacher Amis, what's the next$R;lesson?$R;\nYou see... there's nothing left$R;I can teach you two. I told you$R;before, didn't I? Graduation$R;soon...$R;\n|{0}Eh...?$R;\nListen, both of you. This place$R;is like a cradle. Someday you$R;have to set off. The world is$R;much, much wider.$R;$PMy body isn't strong, so I can't$R;fly all around the world, but$R;you two can.$R;$P...Hehe, that doesn't mean you$R;have to fly all around the$R;world, so don't worry.$R;$PYou're already stronger than me$R;and must have seen much of the$R;world. As you wish, go and$R;adventure to your heart's$R;content in the wide world.$R;$P...Come home now and then, and$R;tell me stories from your trips.$R;\nDeath|Hm, a departure...$R;Here, take this as a farewell$R;gift.$R;\nAbout what comes next: if you$R;haven't decided where to go, I$R;have one recommendation.$R;$PThe Guild Council... the council$R;that runs Acropolis City... has a$R;chairwoman called Roulan. A$R;lovely lady~ Her grandchild is an$R;adventurer, a little your senior.$R;$PA girl called Marsha. Right now$R;she seems to be adventuring in$R;Far East with a boy adventurer$R;called Emil.$R;$PIf you like, I'd like you to go$R;along on their adventure and$R;travel around with them.$R;$PI've only talked with Emil a$R;little, but he's a very lively$R;boy. Marsha is very active; she$R;loves remodelling airships and$R;flies far better than me.$R;$P...She tends to go a bit too$R;fast, so be a little careful$R;when you ride her airship.$R;$PThey probably mean to take on$R;the East Dungeon, so it's no$R;wonder her family is worried.$R;$PYou're an adventurer I can trust,$R;and you'll surely gain a lot on$R;the way. If you like, look for$R;Emil in Far East City.$R;$PFrom the town entrance, go$R;straight along the water past$R;the plaza, and the dungeon$R;entrance is at the back. He's$R;probably around there.$R;\nDeath|Now, I shall stay here and chat.$R;...Buch, sorry, but would you$R;go back ahead of me?$R;\nBuch|Yes, understood.$R;...Besides, Death, you have$R;remedial lessons now, don't you?$R;\nDeath|Ah, hey, Buch, not in front$R;of these two...!$R;\nDeath, once we've seen these two$R;off, your remedial lesson starts~$R;\n@hide 18001685\n|{0}Ahahaha~$R;...Hey, you know what?$R;Let's come and visit here again!$R;Well, we're off!$R;\n@fade out",
                ],
                act: Act::TinyZero50,
                not_yet: "Raise Tiny Zero to level 50,$R;then summon it and come to me.$R;",
            },
        ],
        done: "|(The tutorial is complete!)$R;$PBesides the quests and dungeons$R;you tried in the tutorial, there$R;are many more quests and$R;dungeons. Give them a try.$R;$PFirst, try your second job$R;change, or head to Far East City$R;and look for Emil in front of$R;the dungeon entrance.$R;\n@fade in",
        home: &[18001631],
    },
];

/// Items handed over at a stop, besides its act.
struct StopGift {
    step: TutorialStep,
    /// Index into the lesson's stops; `stops.len()` = at the lesson's close.
    stop: usize,
    items: &'static [(u32, u16)],
    /// One of these is picked by the PC.
    choose: &'static [(u32, &'static str)],
}

const fn at(step: TutorialStep, stop: usize, items: &'static [(u32, u16)]) -> StopGift {
    StopGift {
        step,
        stop,
        items,
        choose: &[],
    }
}

/// Mid-lesson gifts, from the chapter write-ups of the July 2014 tutorial (ecopepen.blog.fc2.com
/// "アルマチュートリアル攻略", screenshot logs). Gifts named there without a count are given once.
static STOP_GIFTS: &[StopGift] = &[
    // 2: the Monster Stamp Collection at the Stamp Counter
    at(TutorialStep::Step2Done, 5, &[(STAMP_BOOK, 1)]),
    // 3: the Beginner Quest Counter's Fun BOX 2 (Lv5)
    at(TutorialStep::Step3Done, 3, &[(10073606, 1)]),
    // 4: the West Army soldier's potions and Space Time Keys before Bee Village
    at(
        TutorialStep::Step4Done,
        3,
        &[
            (HEAL_POTION, 10),
            (MAGIC_POTION, 10),
            (STAMINA_POTION, 10),
            (10022900, 3),
        ],
    ),
    // 5: the lost girl's mother, the airship craftsman (Airship Key), the Big Collector Merchant
    at(
        TutorialStep::Step5Done,
        1,
        &[
            (HEAL_POTION, 10),
            (MAGIC_POTION, 10),
            (STAMINA_POTION, 10),
            (10045500, 10),
            (10051009, 1),
        ],
    ),
    at(TutorialStep::Step5Done, 2, &[(10022700, 1)]),
    at(TutorialStep::Step5Done, 3, &[(31130300, 1), (10051010, 1)]),
    // 6: the Frame Merchant's two IRIS frames, Amis' classroom card in her room
    at(TutorialStep::Step6Done, 1, &[(31168300, 1), (31168301, 1)]),
    at(TutorialStep::Step6Done, 3, &[(70263020, 1)]),
    // 7: the Young Green set at each shop, the Reborn Halberd of your choice, the robe from Amis at the close
    StopGift {
        step: TutorialStep::Step7Done,
        stop: 0,
        items: &[],
        choose: &[
            (60046000, "Hammer"),
            (60028000, "Sword"),
            (60063300, "Spear"),
        ],
    },
    StopGift {
        step: TutorialStep::Step7Done,
        stop: 2,
        items: &[],
        choose: &[(50234900, "Long Boots"), (50235000, "Short Boots")],
    },
    at(
        TutorialStep::Step7Done,
        4,
        &[
            (50082600, 1),
            (HEAL_POTION, 10),
            (MAGIC_POTION, 10),
            (STAMINA_POTION, 10),
        ],
    ),
    at(TutorialStep::Step7Done, 5, &[(50128500, 1), (50128600, 1)]),
    at(TutorialStep::Step7Done, 6, &[(50096700, 1)]),
    at(TutorialStep::Step7Done, 7, &[(60152100, 1)]),
    // 8: Rudel's act cube at the close
    at(TutorialStep::Step8Done, 4, &[(68310336, 1)]),
    // 10: Econa's enhancement crystal (the headdress is the lesson's reward)
    at(TutorialStep::Step10Done, 1, &[(90000053, 1)]),
    // 11: Professor Zinnia's Noble Rod and the Enigma Egg IRIS card, the sister's beginner slot drill at the close
    at(TutorialStep::Step11Done, 2, &[(60070300, 1), (70203020, 1)]),
    at(TutorialStep::Step11Done, 4, &[(16001406, 1)]),
    // 12: Tiny Zero's Alma form after Amis' ritual
    at(TutorialStep::Step12Done, 1, &[(TINY_ZERO_ALMA, 1)]),
];

/// The gift of lesson `l` at stop `stop`, if any.
fn stop_gift(l: &Lesson, stop: usize) -> Option<&'static StopGift> {
    STOP_GIFTS
        .iter()
        .find(|g| g.step == l.step && g.stop == stop)
}

/// Bag slots the gift needs.
fn gift_slots(g: Option<&StopGift>) -> i32 {
    g.map_or(0, |g| {
        g.items.len() as i32 + i32::from(!g.choose.is_empty())
    })
}

/// Asks the PC to pick one of gift `g`'s choices; None when it has none.
async fn pick(
    ctx: &mut ScriptCtx,
    g: Option<&StopGift>,
    name: &str,
) -> Result<Option<u32>, ScriptError> {
    let Some(g) = g.filter(|g| !g.choose.is_empty()) else {
        return Ok(None);
    };
    let labels: Vec<&str> = g.choose.iter().map(|c| c.1).collect();
    ctx.say_t(131, "Here, pick the one you like!$R;", name)?;
    let i = usize::from(ctx.select("Which one?", "", &labels).await?);
    Ok(Some(
        g.choose.get(i.saturating_sub(1)).unwrap_or(&g.choose[0]).0,
    ))
}

/// The talking NPC hands something over: its give motion and the item jingle, as the other NPC scripts do.
fn hand_over(ctx: &mut ScriptCtx) -> ScriptResult {
    let npc = ctx.event_id;
    ctx.npc_motion(npc, 112)?;
    ctx.play_sound(2040, false, 100, 50)
}

/// Gives gift `g`'s items and the picked one; no await, so it runs in the segment that moves the sub step on.
fn give_gift(ctx: &mut ScriptCtx, g: Option<&StopGift>, picked: Option<u32>) -> ScriptResult {
    for &(id, n) in g.map_or(&[][..], |g| g.items) {
        // gift: a stop gift, given once per stop (gift bit mask)
        ctx.give_item(id, n, 0, 0)?;
    }
    if let Some(id) = picked {
        // gift: the stop gift the PC picked, given with it
        ctx.give_item(id, 1, 0, 0)?;
    }
    Ok(())
}

/// The first unfinished lesson and its sub step, or None when every lesson is done.
fn progress(pc: &ActorPc) -> Option<(&'static Lesson, i32)> {
    LESSONS
        .iter()
        .find(|l| !pc.c_mask.test_flag(l.step))
        .map(|l| (l, pc.c_int[SUB_STEP]))
}

/// The stop due at sub step `sub`, if the lesson is started and not past its last stop.
fn due(l: &'static Lesson, sub: i32) -> Option<&'static Stop> {
    usize::try_from(sub)
        .ok()
        .and_then(|s| s.checked_sub(1))
        .and_then(|i| l.stops.get(i))
}

/// The script-owned visibility of the lesson NPCs (see `ScriptWorld::npc_visibility`): shown while their stop is
/// due or, for an airship resident, once its lesson is done; hidden otherwise. Other NPCs keep their own state.
pub fn npc_visible(pc: &ActorPc, npc: u32) -> Option<bool> {
    // Amis and the NPCs shown by the NPC data stay as they are
    const ALWAYS: [u32; 4] = [AMIS_ID, 18001791, 18000395, 18000396];
    let cast = LESSONS.iter().any(|l| {
        l.home.contains(&npc)
            || l.stops
                .iter()
                .any(|s| s.npc == npc || s.with.contains(&npc))
    });
    if !cast || ALWAYS.contains(&npc) {
        return None;
    }
    let home = LESSONS
        .iter()
        .any(|l| pc.c_mask.test_flag(l.step) && l.home.contains(&npc));
    let now = progress(pc)
        .and_then(|(l, sub)| due(l, sub))
        .is_some_and(|s| s.npc == npc || s.with.contains(&npc));
    Some(home || now)
}

fn sub_step(ctx: &mut ScriptCtx) -> Result<i32, ScriptError> {
    ctx.pc_mut(|pc| pc.c_int[SUB_STEP])
}

/// Says each line as `name`; a line may hold several pages split by `\n`, each with an optional name
/// prefix ending in `|` (an empty speaker = no name banner, as the system lines).
/// Speakers who stand on the map as their own NPC: their pages play the motion on them (the client plays a page's
/// motion on the speaker's NPC). Several ids: the one on the PC's map.
static SPEAKERS: &[(&str, &[u32])] = &[
    ("Amis", &[18001619]),
    ("Dark Feather", &[18001641, 18001644, 18001646, 18001620]),
    ("Angel Feather", &[18001642, 18001645]),
    ("Primula", &[PRIMULA]),
    ("Tavern Master", &[11000002]),
    ("Joker's Older Brother", &[18000394]),
    ("Bawoo", &[18001789, 18001787, 18001785, 18001621]),
    ("Momo", &[18001784, 18001790, 18001788, 18001786]),
    ("Airship Engineer", &[11000786]),
    ("Cafe Stamp Manager", &[11001258]),
    ("Shabotan", &[18001781, 18001622]),
    ("Necro Armor", &[18001782]),
    ("Beginner Quest Counter", &[18001783]),
    ("Loki", &[18001623, 18001777, 18001778, 18001779]),
    ("Umbrella", &[18001780]),
    ("Entora", &[11004007]),
    ("Troubled West Faction Soldier", &[18000396]),
    ("Balulu", &[18001768, 18001771, 18001773, 18001775, 18001624]),
    ("Cockko", &[18001769, 18001772, 18001774, 18001776]),
    ("Airship Craftsman", &[11000786]),
    ("Seahorse", &[18001721, 18001723]),
    ("Tarantula", &[18001722, 18001724]),
    ("Wrecker Bakia", &[11001975, 11001976]),
    ("Koltika of Ash", &[11001977, 11001978]),
    ("Dr. Zeenya", &[11001972]),
    ("Dreaming Hallelujah", &[11001974, 18001726]),
    ("Frame Merchant", &[13000383]),
    ("Pepen", &[18001711, 18001713, 18001715, 18001717, 18001719]),
    ("Bear", &[18001712, 18001714, 18001716, 18001718, 18001720]),
    ("Weapon Shop Clerk", &[11000004]),
    ("South Side Stall Clerk", &[11000008]),
    ("North Side Stall Clerk", &[11000009]),
    ("Guild Merchant", &[11000055]),
    ("Jeweler", &[11000043]),
    ("Sewing Auntie", &[11000149]),
    ("Salamander", &[18001706, 18001704]),
    ("Flyfish", &[18001707, 18001705]),
    ("Wounded Bawoo", &[18001708, 18001709]),
    ("Wounded Adventurer", &[18001710]),
    ("Minnie Du", &[18001696]),
    ("Tentacle", &[18001695]),
    ("? ? ?", &[18001697, 18001698]),
    ("Suspicious Person?", &[18001697, 18001698]),
    ("Sarto", &[18001697, 18001698]),
    ("White Familiar", &[18001689, 18001692]),
    ("Mummy", &[18001690, 18001693]),
    ("Schmied", &[18001691]),
    ("ECO Ticket Collector", &[18001578]),
    ("Professor Zinnia", &[11001972]),
    ("Automedic", &[18001630, 18001686]),
    ("Draki", &[18001687]),
    ("Ash Colchica's Sister", &[18001688]),
    ("Death", &[18001684, 18001631]),
    ("Buch", &[18001685]),
];

/// Primula, the Event Navi guide: one of the client's NPCs (Coal Mine Town in its npc.csv), shown beside Amis while
/// Amis calls her.
const PRIMULA: u32 = 11004762;

/// The NPC a page of `who` is spoken from: the speaker's own NPC on the PC's map, else the event's NPC.
fn speaker_npc(ctx: &mut ScriptCtx, who: &str) -> Result<Option<u32>, ScriptError> {
    let Some((_, ids)) = SPEAKERS.iter().find(|(n, _)| *n == who) else {
        return Ok(None);
    };
    if ids == &[PRIMULA] {
        return Ok(Some(PRIMULA));
    }
    let map = ctx.pc_mut(|pc| pc.map_id)?;
    let npcs = &lumeris_db::data::gd().npcs;
    let here: Vec<u32> = ids.iter().copied().filter(|&id| npcs.get(id).is_some_and(|n| n.map_id == map)).collect();
    let seen = ctx.pc_mut(|pc| here.iter().copied().find(|&id| npc_visible(pc, id) != Some(false)))?;
    Ok(seen.or(here.first().copied()))
}

/// The direction (0 south, clockwise: 2 west, 4 north, 6 east) from tile `x`,`y` to the NPC being talked to, when it
/// stands on the PC's map: a shown NPC turns to the scene's speaker (Amis on the airship).
fn face_talker(ctx: &mut ScriptCtx, x: u8, y: u8) -> Option<u8> {
    let map = ctx.pc_mut(|pc| pc.map_id).ok()?;
    let n = lumeris_db::data::gd().npcs.get(ctx.event_id).filter(|n| n.map_id == map)?;
    let (dx, dy) = (f64::from(n.x) - f64::from(x), f64::from(n.y) - f64::from(y));
    (dx != 0.0 || dy != 0.0).then(|| dir_to(dx, dy))
}

/// The direction of tile offset `dx`,`dy`: tile y grows southward, the angle turns from south toward west.
fn dir_to(dx: f64, dy: f64) -> u8 {
    (((-dx).atan2(dy).to_degrees().rem_euclid(360.0) / 45.0).round() as u8) % 8
}

/// One scene command page (`@...`): `@show npc x y dir`, `@hide npc`, `@fx x y effect`, `@fade out|in`.
fn scene(ctx: &mut ScriptCtx, cmd: &str) -> ScriptResult {
    let mut it = cmd.split_whitespace();
    let op = it.next().unwrap_or("");
    let n: Vec<u32> = it.filter_map(|v| v.parse().ok()).collect();
    let arg = |i: usize| n.get(i).copied().unwrap_or(0);
    match op {
        "show" => {
            let (x, y) = (arg(1) as u8, arg(2) as u8);
            let dir = face_talker(ctx, x, y).unwrap_or(arg(3) as u8);
            ctx.send_raw(lumeris_map_core::packets::quest::showpict_location(arg(0), x, y, dir))?;
            ctx.show_effect_at(arg(1) as u8, arg(2) as u8, 5601)
        }
        "hide" => {
            let (x, y) = lumeris_db::data::gd().npcs.get(arg(0)).map_or((0, 0), |n| (n.x, n.y));
            if arg(0) != PRIMULA {
                ctx.show_effect_at(x, y, 5601)?;
            }
            ctx.npc_hide(arg(0))
        }
        "fx" => ctx.show_effect_at(arg(0) as u8, arg(1) as u8, arg(2)),
        // fade out/in (1/0), black (0)
        "fade" => ctx.fade(u8::from(cmd.ends_with("out")), 0),
        _ => Ok(()),
    }
}

/// Says `lines`: pages split on `\n`, `who|text` names the speaker (default `name`), `{m}text` gives the page motion
/// `m` (default 131, Speak), and a page `@...` is a [`scene`] command.
fn say_all(ctx: &mut ScriptCtx, lines: &[&str], name: &str) -> ScriptResult {
    for page in lines.iter().flat_map(|l| l.split('\n')) {
        if let Some(cmd) = page.strip_prefix('@') {
            scene(ctx, cmd)?;
            continue;
        }
        let (who, text) = page.split_once('|').unwrap_or((name, page));
        let (motion, text) = match text.strip_prefix('{').and_then(|t| t.split_once('}')) {
            Some((m, t)) => (m.parse().unwrap_or(131), t),
            None => (131, text),
        };
        match speaker_npc(ctx, who)? {
            Some(npc) => ctx.say_npc_t(npc, motion, text, who)?,
            None => ctx.say_t(motion, text, who)?,
        }
    }
    Ok(())
}

/// True when the PC has Tiny Zero (or its Alma form) summoned at Lv50 or higher.
fn tiny_zero_grown(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    ctx.with(|w, h| {
        let partner = w.pc(h.pc).ok().and_then(|p| p.partner);
        partner
            .and_then(|k| w.resolve(k))
            .and_then(|a| a.actor.as_partner())
            .is_some_and(|p| TINY_ZERO_PARTNERS.contains(&p.partner_id) && p.level() >= 50)
    })
}

/// Whether the act's need is met (nothing is taken yet).
fn need_met(ctx: &mut ScriptCtx, act: Act) -> Result<bool, ScriptError> {
    Ok(match act {
        Act::Trade(id, n, _) => ctx.count_item(id)? >= i32::from(n),
        Act::Lv35Armor => {
            let mut held = false;
            for id in LV35_JOB_ARMOR {
                held |= ctx.count_item(id)? > 0;
            }
            held
        }
        Act::TinyZero50 => tiny_zero_grown(ctx)?,
        Act::Kill(quest) => ctx.quest_state()? == Some((quest, QUEST_STATUS_COMPLETED)),
        Act::Give(_, n) => ctx.item_free_slot_count()? >= 1 || n == 0,
        Act::Talk | Act::Warp(..) => true,
        Act::Summoned => ctx.pc_mut(|pc| pc.partner.is_some())?,
    })
}

/// Items handed over with a hunt quest the first time it is given: Angel Feather's set from Amis (lesson 1, the
/// 2020 recording's log). Bit `16 + i` of `Tutorial_Gifts` marks entry `i` as given.
static QUEST_GIFTS: &[(u32, &[(u32, u16)])] = &[(
    DARK_FEATHER_REQUEST,
    &[
        (50001200, 1),
        (60032300, 1),
        (50066300, 1),
        (50210300, 1),
        (50045700, 1),
        (50054100, 1),
    ],
)];

const OTHER_QUEST: &str = "You already have another quest.$R;Finish or cancel it first,$R;then come back to me.$R;";

const TRADE_TIP: &str = "Now, hand it to me.$R;\nOne Point|The trade window will open.$R;Put the requested item in the$R;trade window, then press [OK].$R;$PWhile the trade window is open,$R;double-click the item in your$R;[Inventory].$R;";

/// Gives hunt quest `quest` and, once, its [`QUEST_GIFTS`] items; false (and nothing given) when the bag is short.
fn give_hunt(ctx: &mut ScriptCtx, quest: u32, name: &str) -> Result<bool, ScriptError> {
    let gift = QUEST_GIFTS.iter().position(|g| g.0 == quest);
    let given = ctx.pc_mut(|pc| gift.is_some_and(|i| pc.c_int[GIFTS] & (1 << (16 + i)) != 0))?;
    let items = gift
        .filter(|_| !given)
        .map_or(&[][..], |i| QUEST_GIFTS[i].1);
    if ctx.item_free_slot_count()? < items.len() as i32 {
        say_all(
            ctx,
            &["Your bags are full.$R;Make some room and come back.$R;"],
            name,
        )?;
        return Ok(false);
    }
    // gift: a tutorial hunt quest, given once
    if !ctx.give_quest(quest)? {
        return Ok(true);
    }
    if let Some(i) = gift.filter(|_| !given) {
        for &(id, n) in items {
            // gift: items from Amis with the first hunt quest, given once (gift bit mask)
            ctx.give_item(id, n, 0, 0)?;
        }
        ctx.pc_mut(|pc| pc.c_int[GIFTS] |= 1 << (16 + i))?;
        hand_over(ctx)?;
    }
    say_all(ctx, &["|(You accepted the Quest!)$R;"], name)?;
    Ok(true)
}

/// Opens the NPC trade and keeps `n` of item `id`; everything else goes back. True when `n` were handed over.
async fn trade_in(ctx: &mut ScriptCtx, id: u32, n: u16, name: &str) -> Result<bool, ScriptError> {
    let got = ctx.npc_trade(name).await?;
    let mut need = n;
    for mut it in got {
        if it.id == id && need > 0 {
            let keep = it.stack.min(need);
            need -= keep;
            it.stack -= keep;
        }
        if it.stack > 0 {
            // gift: returns the traded items that were not needed
            ctx.give_item_obj(it)?;
        }
    }
    if need == 0 {
        return Ok(true);
    }
    // a short hand-over goes back whole
    if need < n {
        // gift: a short hand-over goes back whole
        ctx.give_item(id, n - need, 0, 0)?;
    }
    Ok(false)
}

/// Runs the due stop `stop` of sub step `sub`: its need, lines and act, then the next sub step. No await runs
/// between the check and the advance, so a stop's item is taken or given once.
async fn run_stop(ctx: &mut ScriptCtx, l: &Lesson, stop: &Stop, sub: i32) -> ScriptResult {
    // keeps the navigation on the stop being talked to
    navi_point(ctx, l, sub)?;
    // a gather quest is offered (and taken) before the item is asked for
    if let Act::Trade(_, _, quest) = stop.act
        && ctx.quest_state()?.map(|q| q.0) != Some(quest)
    {
        if ctx.quest_state()?.is_some() {
            return ctx.say_t(131, OTHER_QUEST, stop.name);
        }
        let title = format!("Accept {}'s request?", stop.name);
        // gift: the gather quest of this stop, given on Yes
        if ctx.select(&title, "", &["Yes", "No"]).await? != 1 || !ctx.give_quest(quest)? {
            return Ok(());
        }
        say_all(ctx, &["|(You accepted the Quest!)$R;"], stop.name)?;
    }
    let gift = stop_gift(l, usize::try_from(sub - 1).unwrap_or(0));
    if !need_met(ctx, stop.act)? || ctx.item_free_slot_count()? < gift_slots(gift) {
        let line = if stop.not_yet.is_empty() || need_met(ctx, stop.act)? {
            "Your bags are full.$R;Make some room and come back.$R;"
        } else {
            stop.not_yet
        };
        if let Act::Kill(quest) = stop.act {
            match ctx.quest_state()? {
                Some((id, _)) if id != quest => {
                    return ctx.say_t(131, OTHER_QUEST, stop.name);
                }
                None => {
                    // the request first, then the PC chooses to take the quest; `@accept` starts the lines said once
                    // it is taken
                    let (ask, after) = line.split_once("\n@accept\n").unwrap_or((line, ""));
                    say_all(ctx, &[ask], stop.name)?;
                    let title = format!("Accept {}'s request?", stop.name);
                    if ctx.select(&title, "", &["Of course", "Maybe later"]).await? == 1
                        && give_hunt(ctx, quest, stop.name)?
                    {
                        say_all(ctx, &[after], stop.name)?;
                        if let Some(step) = navi_inner(l, sub) {
                            navi_step(ctx, l, step)?;
                        }
                    }
                    return Ok(());
                }
                _ => {
                    // gift: the quest of this stop, given once
                    ctx.give_quest(quest)?;
                    if let Some(step) = navi_inner(l, sub) {
                        navi_step(ctx, l, step)?;
                    }
                }
            }
        }
        let reminder = line.split_once("\n@accept\n").map_or(line, |(_, after)| after);
        return say_all(ctx, &[reminder], stop.name);
    }
    if let Act::Trade(id, n, _) = stop.act {
        say_all(ctx, &[TRADE_TIP], stop.name)?;
        if !trade_in(ctx, id, n, stop.name).await? {
            return say_all(ctx, &[stop.not_yet], stop.name);
        }
    }
    if !say_stop_lines(ctx, stop).await? {
        return Ok(());
    }
    let picked = pick(ctx, gift, stop.name).await?;
    // a pick may wait: the needs are checked again before anything is taken or given (a trade already took its item)
    let traded = matches!(stop.act, Act::Trade(..));
    if (!traded && !need_met(ctx, stop.act)?) || ctx.item_free_slot_count()? < gift_slots(gift) {
        return ctx.say_t(
            131,
            "Your bags are full.$R;Make some room and come back.$R;",
            stop.name,
        );
    }
    match stop.act {
        // gift: once, the sub step advances below in the same segment
        Act::Give(id, n) => ctx.give_item(id, n, 0, 0)?,
        // the handed-over item completes the gather quest, paid below
        // security: only the stop's own gather quest is completed (another quest taken during the waits is left alone)
        Act::Trade(_, _, quest) => ctx.pc_mut(|pc| {
            if let Some(q) = pc.quest.as_mut().filter(|q| q.id == quest) {
                q.current_count[0] = 1;
                q.status = QUEST_STATUS_COMPLETED;
            }
        })?,
        Act::Talk | Act::Lv35Armor | Act::TinyZero50 | Act::Kill(_) | Act::Warp(..) | Act::Summoned => {}
    }
    give_gift(ctx, gift, picked)?;
    if matches!(stop.act, Act::Give(..)) || gift.is_some() || picked.is_some() {
        hand_over(ctx)?;
    }
    ctx.pc_mut(|pc| pc.c_int[SUB_STEP] = sub + 1)?;
    ctx.refresh_npc_states()?;
    navi_point(ctx, l, sub + 1)?;
    match stop.act {
        Act::Warp(map, x, y) => ctx.warp(map, x, y),
        // after the advance: a drop here leaves the completed quest to be reported anywhere, paid once
        Act::Kill(_) | Act::Trade(..) => ctx.complete_quest().await,
        _ => Ok(()),
    }
}

/// Says a stop's lines. A line `@ask title|yes|no` asks, "no" skipping the line after it; a line ending in `\n@wait`
/// ends the talk there with the stop still due (false).
async fn say_stop_lines(ctx: &mut ScriptCtx, stop: &Stop) -> Result<bool, ScriptError> {
    let mut skip = false;
    for &line in stop.lines {
        if std::mem::take(&mut skip) {
            continue;
        }
        if let Some(q) = line.strip_prefix("@ask ") {
            let q: Vec<&str> = q.split('|').collect();
            skip = ctx.select(q[0], "", &q[1..]).await? != 1;
        } else if let Some(text) = line.strip_suffix("\n@wait") {
            say_all(ctx, &[text], stop.name)?;
            return Ok(false);
        } else {
            say_all(ctx, &[line], stop.name)?;
        }
    }
    Ok(true)
}

/// Starts lesson `l`: Amis' lines, the lesson's gift and the first stop. An intro line `@ask title|yes|no` asks;
/// "no" skips the line after it.
async fn start_lesson(ctx: &mut ScriptCtx, l: &Lesson) -> ScriptResult {
    if ctx.pc_mut(|pc| pc.level())? < l.min_lv {
        let line = format!(
            "The next lesson starts at level {}.$R;$PCome back when you've grown$R;a little stronger.$R;",
            l.min_lv
        );
        return ctx.say_t(131, &line, AMIS);
    }
    if l.gift.is_some() && ctx.item_free_slot_count()? < 1 {
        return ctx.say_t(
            131,
            "Your bags are full.$R;Make some room and come back.$R;",
            AMIS,
        );
    }
    let mut skip = false;
    for &line in l.intro {
        if std::mem::take(&mut skip) {
            continue;
        }
        match line.strip_prefix("@ask ").map(|q| q.split('|').collect::<Vec<_>>()) {
            Some(q) => skip = ctx.select(q[0], "", &q[1..]).await? != 1,
            None => say_all(ctx, &[line], AMIS)?,
        }
    }
    // gift: once, the sub step leaves 0 below in the same segment
    if let Some((id, n)) = l.gift {
        // gift: the lesson gift at its close, given once per lesson
        ctx.give_item(id, n, 0, 0)?;
        hand_over(ctx)?;
    }
    ctx.pc_mut(|pc| pc.c_int[SUB_STEP] = 1)?;
    ctx.refresh_npc_states()?;
    navi_point(ctx, l, 1)?;
    match l.go {
        Some((map, x, y)) => ctx.warp(map, x, y),
        None => Ok(()),
    }
}

/// The navigation event of lesson `l`.
fn navi_event(l: &Lesson) -> u32 {
    NAVI_FIRST_EVENT + LESSONS.iter().position(|x| x.step == l.step).unwrap_or(0) as u32
}

/// Points lesson `l`'s navigation at the stop due at sub step `sub`: the steps before it finished, it displayed.
fn navi_point(ctx: &mut ScriptCtx, l: &Lesson, sub: i32) -> ScriptResult {
    let i = usize::try_from(sub - 1).unwrap_or(0).min(l.navi.len() - 1);
    // a hunt whose quest is already held points at the step after it
    let hunt = usize::try_from(sub - 1).ok().and_then(|i| l.stops.get(i)).and_then(|s| match s.act {
        Act::Kill(q) => Some(q),
        _ => None,
    });
    if let Some(q) = hunt
        && matches!(ctx.quest_state()?, Some((id, _)) if id == q)
        && let Some(step) = navi_inner(l, sub)
    {
        return navi_step(ctx, l, step);
    }
    navi_step(ctx, l, l.navi[i])
}

/// The navigation step after the one of sub step `sub`, when the data has one between it and the next stop's (lesson
/// 1: the step "fulfil Dark Feather's request" once her quest is taken, the step whose target marker is on her).
fn navi_inner(l: &Lesson, sub: i32) -> Option<u32> {
    let i = usize::try_from(sub - 1).ok()?;
    let (cur, next) = (*l.navi.get(i)?, *l.navi.get(i + 1)?);
    (cur + 1 < next).then_some(cur + 1)
}

/// Points lesson `l`'s navigation at step `target`: the steps before it finished, it displayed.
fn navi_step(ctx: &mut ScriptCtx, l: &Lesson, target: u32) -> ScriptResult {
    let event = navi_event(l);
    let id = ctx.pc_mut(|pc| {
        let e = pc.navi.event_mut(NAVI_CATEGORY, event)?;
        (1..target).for_each(|s| e.set_step_finished(s, true));
        e.steps.get(&target).copied()
    })?;
    match id {
        Some(id) => ctx.navi_quest_mark_up(id),
        None => Ok(()),
    }
}

/// Chains the lessons' navigation entries: each one shows once the one before is finished. A rule already in the
/// data keeps its other checks.
pub fn chain_navi(navi: &mut NaviDb) {
    // `naviinfo.csv` also holds an older step set for the first two events and the loader keeps the first row of a
    // step, so every lesson's steps are pointed at the current set (id = first id + 10 per step), the one the client
    // shows.
    const FIRST_STEP_ID: [u32; 12] = [
        10201900, 10201980, 10202080, 10202150, 10202220, 10202290, 10202340, 10202410, 10202470,
        10202510, 10202550, 10202610,
    ];
    for (l, (event, first)) in LESSONS.iter().zip((NAVI_FIRST_EVENT..).zip(FIRST_STEP_ID)) {
        let e = navi
            .template
            .categories
            .entry(NAVI_CATEGORY)
            .or_default()
            .events
            .entry(event)
            .or_default();
        for step in 1..=l.navi.last().copied().unwrap_or(1) {
            let id = first + 10 * (step - 1);
            e.steps.insert(step, id);
            navi.template.unique_steps.insert(
                id,
                StepRef {
                    category: NAVI_CATEGORY,
                    event,
                    step,
                },
            );
        }
    }
    for event in NAVI_FIRST_EVENT + 1..NAVI_FIRST_EVENT + LESSONS.len() as u32 {
        let r = navi.requirements.entry((NAVI_CATEGORY, event)).or_default();
        if r.prereq_event == 0 {
            r.prereq_category = NAVI_CATEGORY;
            r.prereq_event = event - 1;
        }
    }
}

/// Closes lesson `l`: the flag, its navigation entry finished, the sub step back to 0, Amis' line.
fn close_lesson(ctx: &mut ScriptCtx, l: &Lesson) -> ScriptResult {
    let gift = stop_gift(l, l.stops.len());
    if ctx.item_free_slot_count()? < gift_slots(gift) {
        return ctx.say_t(
            131,
            "Your bags are full.$R;Make some room and come back.$R;",
            AMIS,
        );
    }
    // gift: once, the flag is set below in the same segment
    give_gift(ctx, gift, None)?;
    if gift.is_some() {
        hand_over(ctx)?;
    }
    let event = navi_event(l);
    ctx.pc_mut(|pc| {
        pc.c_mask.set_flag(l.step, true);
        pc.c_int[SUB_STEP] = 0;
        if let Some(e) = pc.navi.event_mut(NAVI_CATEGORY, event) {
            e.set_finished(true);
            l.navi.iter().for_each(|&s| e.set_step_finished(s, true));
        }
    })?;
    ctx.refresh_npc_states()?;
    let last = ctx.pc_mut(|pc| {
        pc.navi
            .event_mut(NAVI_CATEGORY, event)?
            .steps
            .get(l.navi.last()?)
            .copied()
    })?;
    if let Some(id) = last {
        ctx.navi_quest_completed_up(id)?;
    }
    let amis = ctx.event_id;
    ctx.npc_motion(amis, 133)?; // Joy
    say_all(ctx, &[l.done], AMIS)?;
    // the lesson's Alma hands over her reward at the close; a full bag keeps it for a talk with her on the airship
    let i = LESSONS.iter().position(|x| x.step == l.step).unwrap_or(0);
    let name = lumeris_db::data::gd()
        .npcs
        .get(l.reward.0)
        .map_or_else(String::new, |n| n.name.clone());
    alma_reward(ctx, i, &name)
}

// ---- Amis (18001619), Amis' Airship -----------------------------------------------------------------------------

/// Amis (18001619), Amis' Airship (map 20081002): starts and closes every lesson and is a stop of some.
pub const AMIS_AIRSHIP: EventDef =
    event_def(AMIS_ID, "Script.M20081002.S18001619", EventKind::Npc, amis);

fn amis(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let Some((l, sub)) = ctx.pc_mut(|pc| progress(pc))? else {
            return ctx.say_t(131, "Welcome back!$R;$PHow is your journey going?$R;My airship is always open to you.$R;", AMIS);
        };
        if sub <= 0 {
            return start_lesson(ctx, l).await;
        }
        match due(l, sub) {
            Some(stop) if stop.npc == AMIS_ID => {
                run_stop(ctx, l, stop, sub).await?;
                // a lesson whose last stop is Amis closes on the same talk
                if ctx.pc_mut(|pc| pc.c_int[SUB_STEP])? as usize > l.stops.len() {
                    return close_lesson(ctx, l);
                }
                Ok(())
            }
            Some(stop) => {
                // re-points the navigation of a lesson started before it was tracked
                navi_point(ctx, l, sub)?;
                ctx.say_t(131, &format!("{} is waiting for you.$R;", stop.name), AMIS)
            }
            None => close_lesson(ctx, l),
        }
    })
}

/// Lesson `i`'s Alma on the airship: her reward once the lesson is done, given once.
fn alma_reward(ctx: &mut ScriptCtx, i: usize, name: &str) -> ScriptResult {
    let l = &LESSONS[i];
    let (done, given) =
        ctx.pc_mut(|pc| (pc.c_mask.test_flag(l.step), pc.c_int[GIFTS] & (1 << i) != 0))?;
    if !done || given {
        return ctx.say_t(131, "Good luck on your journey!$R;", name);
    }
    if ctx.item_free_slot_count()? < 1 {
        return ctx.say_t(
            131,
            "Your bags are full.$R;Make some room and come back.$R;",
            name,
        );
    }
    ctx.say_t(
        131,
        "Thank you for everything!$R;$PThis is for you.$R;",
        name,
    )?;
    // once: the bit is set in the same segment as the gift
    // gift: lesson Alma's reward, given once (gift bit mask)
    ctx.give_item(l.reward.1, 1, 0, 0)?;
    ctx.pc_mut(|pc| pc.c_int[GIFTS] |= 1 << i)?;
    hand_over(ctx)
}

// ---- Lesson NPCs ------------------------------------------------------------------------------------------------

/// Every lesson NPC other than Amis: runs its stop while it is due, else a short line.
fn lesson_npc(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let npc = ctx.event_id;
        let sub = sub_step(ctx)?;
        // any NPC of the scene runs it: the navigation marker may sit on one standing beside the stop's NPC
        let in_scene = |s: &Stop| s.npc == npc || s.with.contains(&npc);
        if let Some((l, _)) = ctx.pc_mut(|pc| progress(pc))?
            && let Some(stop) = due(l, sub)
            && in_scene(stop)
        {
            run_stop(ctx, l, stop, sub).await?;
            // the NPC's next stop goes on in the same talk, as one conversation
            let next = sub_step(ctx)?;
            return match due(l, next) {
                Some(stop) if next > sub && in_scene(stop) => run_stop(ctx, l, stop, next).await,
                _ => Ok(()),
            };
        }
        let name = lumeris_db::data::gd()
            .npcs
            .get(npc)
            .map_or_else(String::new, |n| n.name.clone());
        if let Some(i) = LESSONS.iter().position(|l| l.reward.0 == npc) {
            return alma_reward(ctx, i, &name);
        }
        ctx.say_t(131, "Good luck on your journey!$R;", &name)
    })
}

macro_rules! lesson_npcs {
    ($($c:ident = $id:literal, $name:literal;)*) => {
        $(pub const $c: EventDef = event_def($id, $name, EventKind::Npc, lesson_npc);)*
        /// Every lesson NPC other than Amis.
        pub static LESSON_NPCS: &[EventDef] = &[$($c),*];
    };
}

lesson_npcs! {
    DEATH_HOME = 18001631, "Script.M20081002.S18001631";
    DARK_FEATHER_HOME = 18001620, "Script.M20081002.S18001620";
    BAU_HOME = 18001621, "Script.M20081002.S18001621";
    SHABOTAN_HOME = 18001622, "Script.M20081002.S18001622";
    ROKEY_HOME = 18001623, "Script.M20081002.S18001623";
    BARURU_HOME = 18001624, "Script.M20081002.S18001624";
    SEAHORSE_HOME = 18001625, "Script.M20081002.S18001625";
    PEPEN_HOME = 18001626, "Script.M20081002.S18001626";
    SALAMANDER_HOME = 18001627, "Script.M20081002.S18001627";
    MINNIE_DU_HOME = 18001628, "Script.M20081002.S18001628";
    WHITE_FAMILIAR_HOME = 18001629, "Script.M20081002.S18001629";
    AUTO_MEDIC_HOME = 18001630, "Script.M20081002.S18001630";
    DARK_FEATHER_BRIDGE = 18001641, "Script.M10023100.S18001641";
    DARK_FEATHER_DOWNTOWN = 18001644, "Script.M10024000.S18001644";
    DARK_FEATHER_CAFE = 18001646, "Script.M30010000.S18001646";
    MOO_MOO_FOREST = 18001784, "Script.M10015000.S18001784";
    BAU_FAREAST = 18001785, "Script.M10017000.S18001785";
    BAU_ENGINEER = 18001789, "Script.M10017000.S18001789";
    BAU_UPTOWN = 18001787, "Script.M10023000.S18001787";
    SHABOTAN = 18001781, "Script.M10023000.S18001781";
    QUEST_COUNTER = 18001783, "Script.M20081002.S18001783";
    ROKEY_DOWNTOWN = 18001777, "Script.M10024000.S18001777";
    ROKEY_SOUL_STORAGE = 18001778, "Script.M30230000.S18001778";
    WEST_ARMY_MEMBER = 18000396, "Script.M10024000.S18000396";
    KOKKOKKO_PLAINS = 18001769, "Script.M10025000.S18001769";
    BARURU_EAST_CAPE = 18001771, "Script.M10018100.S18001771";
    BARURU_ENGINEER = 18001773, "Script.M10017000.S18001773";
    COLLECTOR_MERCHANT = 18000395, "Script.M10025000.S18000395";
    SEAHORSE_DOWNTOWN = 18001721, "Script.M10024000.S18001721";
    SEAHORSE_CARD_INSTITUTE = 18001723, "Script.M30166000.S18001723";
    PEPEN_WEAPONS = 18001711, "Script.M30012000.S18001711";
    PEPEN_ARMOR = 18001713, "Script.M10024000.S18001713";
    PEPEN_SUPPLIES = 18001715, "Script.M10024000.S18001715";
    PEPEN_JEWELRY = 18001717, "Script.M30021000.S18001717";
    PEPEN_SEAMSTRESS = 18001719, "Script.M30020000.S18001719";
    SALAMANDER_BEACH = 18001706, "Script.M10034000.S18001706";
    WOUNDED_BAU_BEACH = 18001708, "Script.M10034000.S18001708";
    WOUNDED_BAU_CAVE = 18001709, "Script.M20000000.S18001709";
    MINNIE_DU_AIRSHIP = 18001694, "Script.M20081002.S18001694";
    MINNIE_DU_UPTOWN = 18001696, "Script.M10023000.S18001696";
    ENHANCEMENT_TEACHER = 18001691, "Script.M20081002.S18001691";
    MUMMY_UPTOWN = 18001693, "Script.M10023000.S18001693";
    PAPER_THEATER = 18001791, "Script.M50229000.S18001791";
    AUTO_MEDIC = 18001686, "Script.M30166000.S18001686";
    MOO_MOO_FAREAST = 18001786, "Script.M10017000.S18001786";
    MOO_MOO_UPTOWN = 18001788, "Script.M10023000.S18001788";
    MOO_MOO_ENGINEER = 18001790, "Script.M10017000.S18001790";
    NECRO_ARMOR = 18001782, "Script.M10023000.S18001782";
    ROKEY_WEST_ARMY = 18001779, "Script.M10024000.S18001779";
    UMBRELLA_WEST_ARMY = 18001780, "Script.M10024000.S18001780";
    AMIS_PRIVATE_ROOM = 18001725, "Script.M50214000.S18001725";
    HALLELUJAH_HOME = 18001726, "Script.M20081002.S18001726";
    WHITE_FAMILIAR_AIRSHIP = 18001689, "Script.M20081002.S18001689";
    MUMMY_AIRSHIP = 18001690, "Script.M20081002.S18001690";
    WHITE_FAMILIAR_UPTOWN = 18001692, "Script.M10023000.S18001692";
    SARTO_AIRSHIP = 18001698, "Script.M20081002.S18001698";
    DRAKI = 18001687, "Script.M30166000.S18001687";
    DEATH_AIRSHIP = 18001684, "Script.M20081002.S18001684";
    BUCH_AIRSHIP = 18001685, "Script.M20081002.S18001685";
}

// ---- Getting on and off the airship -----------------------------------------------------------------------------

/// Ship's Wheel (18001792), Amis' Airship (map 20081002): takes the PC down to Uptown.
pub const SHIPS_WHEEL: EventDef = event_def(
    18001792,
    "Script.M20081002.S18001792",
    EventKind::Npc,
    ships_wheel,
);

fn ships_wheel(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // a new PC hears Amis' first explanation before leaving the airship
        if ctx.pc_mut(|pc| !pc.c_mask.test_flag(TutorialStep::Step1Done) && pc.c_int[SUB_STEP] == 0)? {
            return ctx.say(0, "It seems Amis wants to talk to you.$R;Listen to her explanation first.$R;");
        }
        if ctx
            .select("What will you do?", "", &["Do nothing", "Leave the airship"])
            .await?
            == 2
        {
            let (map, x, y) = UPTOWN_LANDING;
            return ctx.warp(map, x, y);
        }
        Ok(())
    })
}

/// Amis (18000989), Uptown (map 10023000): takes the PC up to her airship; after the last lesson she also points to
/// the Lv120 weapon quest.
pub const AMIS_UPTOWN: EventDef = event_def(
    18000989,
    "Script.M10023000.S18000989",
    EventKind::Npc,
    amis_uptown,
);

fn amis_uptown(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if let Some((l, sub)) = ctx.pc_mut(|pc| progress(pc))?
            && sub > 0
        {
            navi_point(ctx, l, sub)?;
        }
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(TutorialStep::Step12Done))? {
            ctx.say_t(131, "Ah, you've come about the$R;Divine Artifact Awakening?$R;$RThe path to Lv120 weapons is$R;a long and challenging one.$R;", AMIS)?;
            ctx.say_t(131, "You'll need to have completed$R;the prerequisites first:$R;$P- Defeated the Yellow Storm of Ruin$R;$P- Cleared the Tiny & Kanpani quest$R;$P- Cleared the Flying Workshop quest$R;", AMIS)?;
            ctx.say_t(131, "If you've done all that,$R;then you're ready to begin$R;the Divine Artifact quest chain.$R;$PTalk to Sharon at the Ancient Arc Lobby$R;to start the journey!$R;", AMIS)?;
        }
        if ctx
            .select("Board Amis' airship?", "", &["Board", "Not now"])
            .await?
            == 1
        {
            let (map, x, y) = AIRSHIP;
            return ctx.warp(map, x, y);
        }
        Ok(())
    })
}

/// Amis and the airship exits; the lesson NPCs are in `LESSON_NPCS`.
pub static EVENTS: &[EventDef] = &[AMIS_AIRSHIP, SHIPS_WHEEL, AMIS_UPTOWN];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_stop_points_at_a_later_navi_step() {
        for l in &LESSONS {
            assert_eq!(l.navi.len(), l.stops.len() + 1, "{:?}", l.step);
            assert!(
                // two stops may point at the same step (a second talk at the same place)
                l.navi.windows(2).all(|w| w[0] <= w[1]) && l.navi[0] >= 2,
                "{:?}",
                l.step
            );
        }
    }

    fn pc(done: usize, sub: i32) -> ActorPc {
        let mut pc = ActorPc::default();
        for l in &LESSONS[..done] {
            pc.c_mask.set_flag(l.step, true);
        }
        pc.c_int[SUB_STEP] = sub;
        pc
    }

    #[test]
    fn every_stop_npc_is_registered_once_and_amis_is_handled_by_amis() {
        let ids: Vec<u32> = LESSON_NPCS.iter().map(|e| e.id).collect();
        for l in &LESSONS {
            for s in l.stops {
                assert_eq!(
                    s.npc == AMIS_ID,
                    !ids.contains(&s.npc),
                    "stop npc {}",
                    s.npc
                );
            }
        }
        let mut sorted = ids.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), ids.len());
    }

    #[test]
    fn lesson_npcs_show_only_while_their_stop_is_due() {
        // lesson 1 not started: Dark Feather hidden
        assert_eq!(npc_visible(&pc(0, 0), 18001641), Some(false));
        // stop 1 due: Dark Feather and Angel Feather shown, the Downtown Dark Feather not yet
        assert_eq!(npc_visible(&pc(0, 1), 18001641), Some(true));
        assert_eq!(npc_visible(&pc(0, 1), 18001642), Some(true));
        assert_eq!(npc_visible(&pc(0, 1), 18001644), Some(false));
        // stop 2 (the Kitin) is still at the bridge
        assert_eq!(npc_visible(&pc(0, 2), 18001641), Some(true));
        assert_eq!(npc_visible(&pc(0, 2), 18001644), Some(false));
        // stop 3 due: the bridge pair hidden again
        assert_eq!(npc_visible(&pc(0, 3), 18001641), Some(false));
        assert_eq!(npc_visible(&pc(0, 3), 18001644), Some(true));
        // Amis and NPCs outside the tutorial keep their own state
        assert_eq!(npc_visible(&pc(0, 1), AMIS_ID), None);
        assert_eq!(npc_visible(&pc(0, 1), 11000001), None);
    }

    #[test]
    fn airship_residents_stay_after_their_lesson() {
        // the Quest Counter is a stop of lesson 3 and lives on the airship after it
        assert_eq!(npc_visible(&pc(2, 0), 18001783), Some(false));
        assert_eq!(npc_visible(&pc(2, 3), 18001783), Some(true));
        assert_eq!(npc_visible(&pc(3, 0), 18001783), Some(true));
        // also a stop of lesson 4 after that
        assert_eq!(npc_visible(&pc(3, 3), 18001783), Some(true));
        // Salamander and Fly Fish move onto the airship after lesson 8
        assert_eq!(npc_visible(&pc(7, 0), 18001704), Some(false));
        assert_eq!(npc_visible(&pc(8, 0), 18001704), Some(true));
    }

    #[test]
    fn navi_entries_show_one_after_another() {
        use lumeris_db::navi::{Navi, NaviSubject};
        let mut db = NaviDb::default();
        chain_navi(&mut db);
        let mut navi = Navi::default();
        for e in 6..=17 {
            navi.categories
                .entry(1)
                .or_default()
                .events
                .entry(e)
                .or_default();
        }
        let s = NaviSubject::default();
        assert!(db.is_visible(1, 6, &s, &navi));
        assert!(!db.is_visible(1, 7, &s, &navi));
        navi.event_mut(1, 6).unwrap().set_finished(true);
        assert!(db.is_visible(1, 7, &s, &navi));
        assert!(!db.is_visible(1, 8, &s, &navi));
        assert_eq!(navi_event(&LESSONS[11]), 17);
        // the current step set: lesson 2's second step is 10201990, its last 10202070
        let steps = &db.template.categories[&1].events[&7].steps;
        assert_eq!((steps[&2], steps[&10]), (10201990, 10202070));
        assert_eq!(
            db.template.unique_steps[&10202630],
            StepRef {
                category: 1,
                event: 17,
                step: 3
            }
        );
    }

    #[test]
    fn every_lesson_has_its_own_alma_and_reward() {
        for l in &LESSONS {
            assert!(l.home.contains(&l.reward.0), "{:?}", l.step);
        }
        let mut almas: Vec<u32> = LESSONS.iter().map(|l| l.reward.0).collect();
        almas.dedup();
        assert_eq!(almas.len(), LESSONS.len());
    }

    #[test]
    fn stop_gifts_sit_on_a_stop_or_the_close() {
        for g in STOP_GIFTS {
            let l = LESSONS.iter().find(|l| l.step == g.step).unwrap();
            assert!(g.stop <= l.stops.len(), "{:?} {}", g.step, g.stop);
            assert!(
                g.stop < l.stops.len() || g.choose.is_empty(),
                "a pick needs a stop"
            );
        }
        assert_eq!(gift_slots(stop_gift(&LESSONS[6], 0)), 1);
        assert_eq!(gift_slots(stop_gift(&LESSONS[10], 2)), 2);
    }

    #[test]
    fn direction_rule_matches_actor_direction() {
        let d = [dir_to(0.0, 1.0), dir_to(-1.0, 0.0), dir_to(0.0, -1.0), dir_to(1.0, 0.0), dir_to(1.0, -3.0)];
        assert_eq!(d, [0, 2, 4, 6, 4]);
    }

    #[test]
    fn past_the_last_stop_nothing_is_due() {
        assert!(due(&LESSONS[0], 5).is_none());
        assert!(due(&LESSONS[0], 0).is_none());
        assert_eq!(due(&LESSONS[0], 4).map(|s| s.npc), Some(18001646));
    }

    #[test]
    fn hunts_ask_first_and_lessons_unlock_by_level() {
        let kills: Vec<_> = LESSONS
            .iter()
            .flat_map(|l| l.stops)
            .filter(|s| matches!(s.act, Act::Kill(_)))
            .collect();
        assert_eq!(kills.len(), 5);
        let mut db = QuestDb::default();
        add_quests(&mut db);
        for s in &kills {
            let Act::Kill(id) = s.act else { unreachable!() };
            let q = db.get(id).unwrap();
            assert_eq!(
                (
                    q.npc_source,
                    q.npc_destination,
                    q.time_limit,
                    q.required_quest_point
                ),
                (0, 0, -1, 0)
            );
        }
        assert!(kills.iter().all(|s| !s.not_yet.is_empty()));
        let lv: Vec<u8> = LESSONS.iter().map(|l| l.min_lv).collect();
        assert_eq!(lv, [1, 1, 1, 10, 15, 20, 25, 25, 30, 35, 40, 45]);
    }
}
