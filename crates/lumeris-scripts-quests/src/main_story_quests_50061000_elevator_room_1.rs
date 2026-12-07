//! Elevator Room (map 50061000) main story scenes, the Christmas event NPCs of Uptown (map 10023000) and the
//! Northern Promenade (map 10065000), and the Courage Contest haunted house (map 20117001).

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::{Obake, Sdj, saga8_01};

const EMIL: u32 = 11001654;
const MARTHA: u32 = 11001655;
const RURIE: u32 = 11001656;
const BELIAL: u32 = 11001657;
const SANTA_TINY: u32 = 13000220;
const CAKE_LOVER: u32 = 13000294;
const WINTER_CHAMPION: u32 = 13000291;
const PALULL: u32 = 18000004;
const ACROPOLIS_UPTOWN: u32 = 10023000;
const INNOCENT_SANTA_TOP: u32 = 60121300;
const INNOCENT_SANTA_BOTTOM: u32 = 50208000;

fn has_saga8(ctx: &mut ScriptCtx, f: saga8_01) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| pc.c_mask.test_flag(f))
}

fn has_sdj(ctx: &mut ScriptCtx, f: Sdj) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| pc.c_mask.test_flag(f))
}

fn has_obake(ctx: &mut ScriptCtx, f: Obake) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| pc.c_mask.test_flag(f))
}

// ---- Elevator Room (50061000) ----------------------------------------------------------------------------------

const TUTORIAL: &str = "Dimensional Reincarnation Tutorial";
const DOMINION_INTRO: &str = "In the Dominion world, your $COLV$CD and $COabilities$CD$R;$CRall return to their initial state$CD.$R;$RBe sure to pay close attention to your$R;$COequipment$CD, $COcapacity$CD, and $COpayload$CD.$R;";

/// Belial (11001657), Elevator Room (map 50061000): explains Dimensional Reincarnation until the PC ends the
/// explanation.
pub const BELIAL_TUTOR: EventDef =
    event_def(BELIAL, "Script.M50061000.S11001657", EventKind::Npc, belial);

fn belial(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if has_saga8(ctx, saga8_01::SecondTalk)? {
            return Ok(());
        }
        ctx.say_t(131, "Listen up. Once we reach the Dominion world,$R;you probably won't be able to use$R;the same strength you've had until now.$R;$PThe flow of time differs slightly between$R;the world of Emir and the Dominion world.$R;So until your body gets used to it,$R;you won't be able to show your true power.$R;", "Belial")?;
        ctx.say_npc_t(RURIE, 131, "We call that \"Dimensional Reincarnation.\"$R;$RIn short, when you cross to a different world,$R;you become weaker.$R;", "Rurie")?;
        ctx.say_t(131, "Until our bodies adjust,$R;our power will be$R;suppressed too.$R;Don't let your guard down.$R;", "Belial")?;
        ctx.wait(990)?;
        ctx.play_sound(2040, false, 100, 50)?;
        ctx.say_npc_t(
            0,
            131,
            "Beginning the Dimensional Reincarnation$R;tutorial.$R;",
            TUTORIAL,
        )?;
        ctx.say_npc_t(0, 131, DOMINION_INTRO, TUTORIAL)?;
        let pick = ctx
            .select(
                "About Dimensional Reincarnation",
                "",
                &[
                    "About the Dominion World",
                    "About Skills",
                    "About Job Change",
                    "About Stats and LV",
                    "End explanation",
                ],
            )
            .await?;
        match pick {
            1 => ctx.say_npc_t(0, 0, DOMINION_INTRO, TUTORIAL)?,
            2 => ctx.say_npc_t(0, 0, "Skills you have learned in the Emir world$R;remain usable.$R;$RHowever, you cannot use them unless you have$R;reached the required $CTjob LV$CD$R;in the Dominion world.$R;$PAlso, you cannot learn new skills$R;in the Dominion world.$R;$PReserve skills become usable$R;by meeting specific conditions.$R;", TUTORIAL)?,
            3 => ctx.say_npc_t(0, 0, "Job changing is not allowed in the Dominion world.$R;$RJob switching with the $CO\"Forbidden Tome\"$CD is also$R;not possible.$R;", TUTORIAL)?,
            4 => ctx.say_npc_t(0, 0, "When you return to the Emir world, your stats and LV$R;revert to your $CTstats and LV in the Emir world$CD.$R;$RIn the Dominion world, your LV starts$R;back at 1, so you can$R;redistribute your stats$R;from scratch.$R;$PThe stats you allocate apply only$R;to the Dominion world.$R;$POnce you return to the Emir world$R;and visit the Dominion world again,$R;your stats and LV will be restored$R;to the $CTstats and LV you trained$CD$R;$CTin the Dominion world$CD.$R;", TUTORIAL)?,
            5 => ctx.pc_mut(|pc| pc.c_mask.set_flag(saga8_01::SecondTalk, true))?,
            _ => {}
        }
        Ok(())
    })
}

/// Emil (11001654), Elevator Room (map 50061000): a short exchange with Martha.
pub const EMIL_ELEVATOR: EventDef =
    event_def(EMIL, "Script.M50061000.S11001654", EventKind::Npc, emil);

fn emil(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "Th-this is strange...$R;My body suddenly started trembling...?$R;",
            "Emir",
        )?;
        ctx.say_npc_t(
            MARTHA,
            131,
            "Oh? Is that what they call shivers of excitement?$R;",
            "Martha",
        )?;
        ctx.say_t(
            131,
            "After all this time, I'm starting$R;to feel a little uneasy.....$R;",
            "Emir",
        )?;
        ctx.say_npc_t(
            MARTHA,
            131,
            "Honestly, you're so unreliable.....$R;",
            "Martha",
        )?;
        Ok(())
    })
}

/// Martha (11001655), Elevator Room (map 50061000): a short exchange with Emil.
pub const MARTHA_ELEVATOR: EventDef =
    event_def(MARTHA, "Script.M50061000.S11001655", EventKind::Npc, martha);

fn martha(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "I'm getting kinda excited, Emir!$R;", "Martha")?;
        ctx.say_npc_t(EMIL, 131, "I'm a little uneasy, actually.....$R;", "Emir")?;
        ctx.say_t(
            131,
            "Oh come on, be a man and pull yourself together!$R;",
            "Martha",
        )?;
        ctx.say_npc_t(EMIL, 131, "S-sorry.....$R;", "Emir")?;
        Ok(())
    })
}

/// Rurie (11001656), Elevator Room (map 50061000): after Belial's tutorial, plays the ambush scene and sends the PC
/// on to map 12058000.
pub const RURIE_ELEVATOR: EventDef =
    event_def(RURIE, "Script.M50061000.S11001656", EventKind::Npc, rurie);

fn rurie(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !has_saga8(ctx, saga8_01::SecondTalk)? {
            return Ok(());
        }
        ctx.say_t(
            131,
            "Just wait a bit, I'm setting it up$R;right now... let me see.$R;",
            "Rurie",
        )?;
        for npc in [EMIL, MARTHA, RURIE, BELIAL] {
            ctx.show_effect_on(npc, 4501)?;
        }
        for npc in [11001665, 11001666, 11001667] {
            ctx.show_effect_on(npc, 5148)?;
            ctx.npc_show(npc, 0)?;
        }
        ctx.say_npc_t(EMIL, 112, "Whoaa!?$R;", "Emir")?;
        ctx.say_npc_t(MARTHA, 65535, "What!?$R;", "Martha")?;
        ctx.say_npc_t(
            BELIAL,
            65535,
            "Tch! At a time like this!$R;Rurie!$R;",
            "Belial",
        )?;
        ctx.say_t(131, "I know!$R;Just a little more time!$R;", "Rurie")?;
        ctx.say_npc_t(EMIL, 65535, "Wh-what do we do!?$R;", "Emir")?;
        ctx.say_npc_t(MARTHA, 65535, "Isn't it obvious!$R;We fight!$R;", "Martha")?;
        ctx.say_npc_t(
            BELIAL,
            65535,
            "I suppose so.....$R;$RWe'll handle things here.$R;So you, at least, go on ahead!$R;",
            "Belial",
        )?;
        ctx.say_t(
            131,
            "Looks like that's the plan,$R;so leave this to us.$R;",
            "Rurie",
        )?;
        ctx.say_npc_t(
            BELIAL,
            65535,
            "You guys, don't get$R;in our way, got it?$R;",
            "Belial",
        )?;
        ctx.say_npc_t(EMIL, 65535, "I'll do my best.$R;", "Emir")?;
        ctx.say_npc_t(
            MARTHA,
            65535,
            "Who do you think you're talking to!$R;",
            "Martha",
        )?;
        ctx.say_t(131, "Alright, go on ahead ♪$R;", "Rurie")?;
        ctx.show_effect(5313)?;
        ctx.wait(990)?;
        ctx.wait(1980)?;
        ctx.warp(12058000, 128, 156)
    })
}

// ---- Christmas: Uptown (10023000) ------------------------------------------------------------------------------

const CAKE_OWNER: &str = "Cake Shop Owner";
const TINY: &str = "Santa Tiny";

/// Cake Shop (13000218), Uptown (map 10023000): Santa Tiny eats the cream and the owner asks for Buffalo Milk.
pub const CAKE_SHOP: EventDef = event_def(
    13000218,
    "Script.M10023000.S13000218",
    EventKind::Npc,
    cake_shop,
);

fn cake_shop(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "Happy Anniversary$R;And$R;Merry Christmas!$R;$PHow about some delicious cake?$R;Our rich cream is our pride!$R;", CAKE_OWNER)?;
        if ctx
            .select("What will you do?", "", &["No thanks", "I'll buy some!"])
            .await?
            != 2
        {
            return Ok(());
        }
        ctx.say_t(
            131,
            "Our recommendation is the$R;premium cake made with fresh cream.$R;",
            CAKE_OWNER,
        )?;
        ctx.say_npc_t(SANTA_TINY, 131, "...munch, munch!$R;", TINY)?;
        ctx.say_t(131, "It's made from \"Buffalo Milk\",$R;with cream so rich you can cut it$R;with a knife, and we use plenty of it...$R;", CAKE_OWNER)?;
        ctx.say_npc_t(SANTA_TINY, 131, "Lick lick, gobble gobble gulp!$R;", TINY)?;
        ctx.say_t(131, "...Ah, ah, hey!$R;What are you doing!?$R;", CAKE_OWNER)?;
        ctx.say_npc_t(
            SANTA_TINY,
            131,
            "Phew~~!$R;$RAh, that was delicious!$R;This cream is so good.$R;Give me some more!$R;",
            TINY,
        )?;
        ctx.say_t(
            131,
            "Wha, wha, what......$R;Wait a moment! You bear!$R;",
            CAKE_OWNER,
        )?;
        ctx.say_npc_t(SANTA_TINY, 131, "Whaaat?$R;", TINY)?;
        ctx.say_t(131, "Don't you 'whaaat' me.$R;How are you going to make up for this!$R;$RI'll roast you and eat you!$R;", CAKE_OWNER)?;
        ctx.say_npc_t(
            SANTA_TINY,
            131,
            "Wha--?$R;That's, that's terrible---!!!$R;",
            TINY,
        )?;
        ctx.say_t(131, "Sauce or salt, which would you prefer?$R;", CAKE_OWNER)?;
        ctx.say_npc_t(SANTA_TINY, 131, "Wha, wha, what!??$R;", TINY)?;
        ctx.say_t(131, "I'm asking which one you prefer!!$R;", CAKE_OWNER)?;
        ctx.say_npc_t(SANTA_TINY, 131, "He, he, he, help!$R;$RHey there, hu... I mean, master~!$R;This person is being mean!$R;", TINY)?;
        ctx.say_t(131, "Are you this thing's owner?$R;$RTake responsibility$R;and bring me the ingredients for the cream$R;this thing ate!$R;", CAKE_OWNER)?;
        if ctx
            .select(
                "What will you do?",
                "",
                &["No, I'm not the owner", "...Understood."],
            )
            .await?
            != 2
        {
            return ctx.say_npc_t(SANTA_TINY, 131, "Don't abandon me-!$R;", TINY);
        }
        ctx.say_npc_t(SANTA_TINY, 131, "Phew......$R;I, I'm saved......$R;", TINY)?;
        ctx.say_t(131, "I'm glad you're such an$R;understanding owner.$R;$PWhat this mischievous bear$R;ate was cream made from$R;\"Buffalo Milk\".$R;$PBuffalo milk is precious milk$R;that can only be found by the$R;special sense of smell of \"Golems\".$R;$P......$R;$RAh, but recently$R;you can also obtain it from$R;the seeds that person over there has.$R;", CAKE_OWNER)?;
        ctx.show_effect_on(CAKE_LOVER, 4516)?;
        ctx.wait(495)?;
        ctx.say_t(131, "......$R;But they charge way too much$R;for them!$R;$RThe seed cost is no joke!$R;It's terrible! Geez!$R;", CAKE_OWNER)?;
        ctx.show_effect_on(CAKE_LOVER, 4505)?;
        ctx.say_t(131, "......$R;$R............$R;$PAnd when you make cream from that milk,$R;it's just amazing!$R;The richness and sweetness are completely different!$R;", CAKE_OWNER)?;
        ctx.say_npc_t(
            SANTA_TINY,
            131,
            "It really was so, so$R;deliciooous!$R;",
            TINY,
        )?;
        ctx.say_t(131, "Yes, yes, that's right.$R;But that's why it's so precious.$R;$PEvery year for this day$R;my \"Golem Salamandra\"$R;works so hard for me......$R;$RThis bear, this bear, this bear$R;this bear, this bear, this bear......$R;", CAKE_OWNER)?;
        ctx.say_npc_t(
            SANTA_TINY,
            131,
            "Wha, wha, what!??$R;Lady, you're scary!$R;",
            TINY,
        )?;
        ctx.say_t(131, "......20.$R;Bring me 20 of them.$R;$PUntil then, I'll keep this$R;bear's life in my hands.$R;", CAKE_OWNER)?;
        ctx.say_npc_t(SANTA_TINY, 131, "Wha, whaaat---!$R;", TINY)
    })
}

/// Cake-Loving Man (13000294), Uptown (map 10023000): praises the cakes.
pub const CAKE_LOVING_MAN: EventDef = event_def(
    CAKE_LOVER,
    "Script.M10023000.S13000294",
    EventKind::Npc,
    cake_loving_man,
);

fn cake_loving_man(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(65535, "The cakes here are so delicious.$R;I'm getting addicted to them.$R;$PAh......$R;I want to eat them every day.$R;", "Cake-Loving Man")
    })
}

/// Line shared by both Present Box Appraisers, spoken by NPC 13000019.
fn present_box_appraiser(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(
            13000019,
            131,
            "Please ask us to open the$R;limited-time \"Present Box\".$R;",
            "Present Box Appraiser",
        )
    })
}

/// Present Box Appraiser (13000021), Uptown (map 10023000): points to the Present Box opening.
pub const PRESENT_BOX_APPRAISER_1: EventDef = event_def(
    13000021,
    "Script.M10023000.S13000021",
    EventKind::Npc,
    present_box_appraiser,
);

/// Present Box Appraiser (13000022), Uptown (map 10023000): points to the Present Box opening.
pub const PRESENT_BOX_APPRAISER_2: EventDef = event_def(
    13000022,
    "Script.M10023000.S13000022",
    EventKind::Npc,
    present_box_appraiser,
);

/// Salamandra (13000219), Uptown (map 10023000): a warm greeting.
pub const SALAMANDRA: EventDef = event_def(
    13000219,
    "Script.M10023000.S13000219",
    EventKind::Npc,
    salamandra,
);

fn salamandra(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_t(131, "Come close to me.$R;It's warm.$R;", "Salamandra") })
}

/// Santa Tiny (13000220), Uptown (map 10023000): licks the cream.
pub const SANTA_TINY_UPTOWN: EventDef = event_def(
    SANTA_TINY,
    "Script.M10023000.S13000220",
    EventKind::Npc,
    santa_tiny_uptown,
);

fn santa_tiny_uptown(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "Lick lick, gobble gobble gulp!$R;It's sweet and deliciooous!$R;",
            TINY,
        )
    })
}

/// Sleigh Shuttle Staff (13000023), Uptown (map 10023000): the sleigh here is for quest transporters only.
pub const SLEIGH_STAFF_UPTOWN: EventDef = event_def(
    13000023,
    "Script.M10023000.S13000023",
    EventKind::Npc,
    sleigh_staff_uptown,
);

fn sleigh_staff_uptown(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "The sleigh from here is$R;exclusively for transporters$R;carrying present boxes for$R;children living in the countryside.$R;$RIf you wish to use it, please$R;accept the quest at the bar.$R;", "Sleigh Transport Staff")
    })
}

// ---- Christmas: Northern Promenade (10065000) ------------------------------------------------------------------

const APPRENTICE: &str = "Apprentice Santa";

/// Apprentice Santa (13000293), Northern Promenade (map 10065000): swaps the Innocent Santa top and bottom for the
/// recoloured pair.
pub const APPRENTICE_SANTA: EventDef = event_def(
    13000293,
    "Script.M10065000.S13000293",
    EventKind::Npc,
    apprentice_santa,
);

fn has_innocent_santa(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    Ok(ctx.count_item(INNOCENT_SANTA_TOP)? >= 1 && ctx.count_item(INNOCENT_SANTA_BOTTOM)? >= 1)
}

fn apprentice_santa(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !has_innocent_santa(ctx)? {
            return ctx.say_t(131, "If you bring me clothes called$R;\"Innocent Santa\", I'll change$R;the color for you!$R;There are 3 quirky people who$R;love giving out quizzes,$R;go talk to them!$R;", APPRENTICE);
        }
        ctx.say_t(131, "Oh! You have it!$R;Want to change the color?$R;$R$CR* When changing color,$R;the equipment's enhancement value, card slots,$R;and equipped Iris cards will be lost.$CD$R;", APPRENTICE)?;
        if ctx
            .select("Which one?", "", &["Change", "Don't change"])
            .await?
            != 1
        {
            return ctx.say_t(131, "I see, you like it as it is!$R;If you change your mind, just let me know anytime~$R;", APPRENTICE);
        }
        // security: both pieces are counted again after the menu, and the swap is one exchange.
        if !has_innocent_santa(ctx)? {
            return Ok(());
        }
        ctx.say_t(
            131,
            "Yes! All done!$R;Looks great!$R;If you want to change it back, just let me know!$R;",
            APPRENTICE,
        )?;
        ctx.say_npc_t(
            0,
            131,
            "The color of \"Innocent Santa\" top and bottom$R;has been changed.$R;",
            " ",
        )?;
        ctx.exchange(
            &[(INNOCENT_SANTA_TOP, 1), (INNOCENT_SANTA_BOTTOM, 1)],
            &[(60121309, 1), (50208009, 1)],
        )?;
        Ok(())
    })
}

const CHRISTMAS_KING: &str = "Christmas Trivia King";

/// One trivia question: the text, three options and the 1-based answer.
type Trivia = (&'static str, [&'static str; 3], u8);

const CHRISTMAS_QUESTIONS: [Trivia; 10] = [
    (
        "How many reindeer pull$R;Santa Claus's sleigh?$R;",
        ["9", "6", "8"],
        3,
    ),
    (
        "What kind of meat is \"Turkey\"?$R;",
        ["Chicken", "Turkey bird", "Duck"],
        2,
    ),
    (
        "Where does Santa live?$R;",
        ["Garbocsa", "Caroletti", "Korvatunturi"],
        3,
    ),
    (
        "What is Santa Claus's name?$R;",
        ["Saint Nicholas", "Saint Andrews", "Saint Louis"],
        1,
    ),
    (
        "What is the title of the first$R;Santa Claus-related book published in Japan?$R;",
        ["Sandakurosu", "Mita Kuro", "Kurisuwasu"],
        2,
    ),
    (
        "In Britain, instead of presents,$R;what do they say Santa leaves bad children?$R;",
        ["Reindeer dung", "Coal", "Salt"],
        2,
    ),
    (
        "Which country did the Christmas tree originate in?$R;",
        ["Germany", "Britain", "Switzerland"],
        1,
    ),
    (
        "Which of the following is a Christmas without snow?$R;",
        ["Gold Christmas", "Green Christmas", "Black Christmas"],
        2,
    ),
    (
        "Which organization actually holds an event$R;to search for Santa Claus on December 24th$R;from the following choices?$R;",
        [
            "American and Canadian observatories",
            "American and Canadian military",
            "American and Canadian airlines",
        ],
        2,
    ),
    (
        "There is a dish at Christmas dinner where a$R;whole chicken is roasted, what is the name of$R;this dish from the following choices?$R;",
        ["Roast Chicken", "Turkey", "Fried Chicken"],
        1,
    ),
];

/// Christmas Trivia King (13000290), Northern Promenade (map 10065000): ten Christmas questions; all correct sets
/// the first trivia flag.
pub const CHRISTMAS_TRIVIA_KING: EventDef = event_def(
    13000290,
    "Script.M10065000.S13000290",
    EventKind::Npc,
    christmas_trivia_king,
);

fn christmas_trivia_king(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if has_sdj(ctx, Sdj::ChristmasTriviaDone)? {
            return ctx.say_t(158, "I've run out of questions......$R;But don't think you've won with this......$R;Can you defeat the remaining trivia kings?$R;", CHRISTMAS_KING);
        }
        ctx.say_t(131, "I am the Christmas Trivia King.$R;I'll give you questions worthy of this night.$R;If you answer them all, I'll give you something special.$R;", CHRISTMAS_KING)?;
        if ctx
            .select(
                "Take the challenge?",
                "",
                &["I'll take you on!", "I have too much to do today!"],
            )
            .await?
            != 1
        {
            return Ok(());
        }
        ctx.say_t(162, "Then, here's the question!$R;", CHRISTMAS_KING)?;
        for (i, (question, options, answer)) in CHRISTMAS_QUESTIONS.iter().enumerate() {
            ctx.say_t(131, question, CHRISTMAS_KING)?;
            if ctx.select("Which one?", "", options).await? != *answer {
                return ctx.say_t(131, "Hehe!$R;It seems I gave you$R;questions too difficult for you.$R;I'll accept your challenge any time!$R;See you later!$R;", CHRISTMAS_KING);
            }
            if i < CHRISTMAS_QUESTIONS.len() - 1 {
                ctx.say_t(
                    164,
                    "Oho!$R;Correct!$R;How about the next question?$R;",
                    CHRISTMAS_KING,
                )?;
            }
        }
        ctx.say_t(158, "Just when I thought, I've run out of questions......$R;To think my questions would all be solved......$R;Now go on and answer the rest of$R;my comrades' questions correctly!$R;", CHRISTMAS_KING)?;
        ctx.pc_mut(|pc| pc.c_mask.set_flag(Sdj::ChristmasTriviaDone, true))
    })
}

const ORDINARY_KING: &str = "Ordinary Trivia King";

const ORDINARY_QUESTIONS: [Trivia; 10] = [
    (
        "There's an old European tradition where a bride$R;wears the \"Something Four\" to bring her happiness.$R;\"Something blue\", \"Something old\", \"Something new\".$R;What's left?$R;",
        [
            "Something with lace",
            "Something with floral pattern",
            "Something borrowed",
        ],
        3,
    ),
    (
        "How do you read 仙人掌?$R;",
        ["Shakuyaku", "Saboten (Cactus)", "Zakuro"],
        2,
    ),
    (
        "What is the tool used to hit billiard balls$R;called?$R;",
        ["Cue", "Stick", "Poking stick"],
        1,
    ),
    (
        "Who first made meat-and-potato stew in Japan?$R;",
        ["Sakamoto Ryoma", "Itagaki Taisuke", "Togo Heihachiro"],
        3,
    ),
    (
        "What is the difference between whales and dolphins?$R;",
        [
            "Just the size",
            "Different internal organs",
            "Different living water depths",
        ],
        1,
    ),
    (
        "What is the 6th digit after the decimal point of pi?$R;",
        ["2", "9", "5"],
        1,
    ),
    (
        "What is it called when water collects$R;in a volcanic landform and forms a lake?$R;",
        ["Castella Lake", "Caldera Lake", "Baldera Lake"],
        2,
    ),
    (
        "What country did the board game \"Othello\" originate in?$R;",
        ["Japan", "Britain", "Germany"],
        1,
    ),
    (
        "At what temperature in Celsius does$R;water reach its smallest volume?$R;",
        ["2 degrees", "4 degrees", "0 degrees"],
        2,
    ),
    (
        "How do you read \"百舌\"?$R;",
        ["Momoshita", "Kakitsubata", "Mozu (Shrike)"],
        3,
    ),
];

/// Ordinary Trivia King (13000292), Northern Promenade (map 10065000): ten general questions; all correct sets the
/// second trivia flag.
pub const ORDINARY_TRIVIA_KING: EventDef = event_def(
    13000292,
    "Script.M10065000.S13000292",
    EventKind::Npc,
    ordinary_trivia_king,
);

fn ordinary_trivia_king(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if has_sdj(ctx, Sdj::OrdinaryTriviaDone)? {
            return ctx.say_t(158, "I have no more questions to give you......$R;But I have my comrades!$R;How about the others' questions?$R;", ORDINARY_KING);
        }
        ctx.say_t(164, "Hey there!$R;I'll throw all kinds of questions at you,$R;try to answer them all!$R;Oh!$R;Looks like you crushed the others!$R;But mine won't be that easy!$R;If you answer them all I'll give you something special!$R;", ORDINARY_KING)?;
        if ctx
            .select(
                "Take the challenge?",
                "",
                &["Let's give it a try!", "I have lots to do today!"],
            )
            .await?
            != 1
        {
            return Ok(());
        }
        ctx.say_t(
            162,
            "All right, here come the questions~!$R;",
            ORDINARY_KING,
        )?;
        for (question, options, answer) in ORDINARY_QUESTIONS.iter() {
            ctx.say_t(131, question, ORDINARY_KING)?;
            if ctx.select("Which one?", "", options).await? != *answer {
                return Ok(());
            }
            ctx.say_t(
                164,
                "Oh!$R;Correct!$R;How about the next question?$R;",
                ORDINARY_KING,
            )?;
        }
        ctx.say_t(158, "What, I have no more questions to give!?$R;Ugh......$R;Looks like all my questions have been solved......$R;But you still have to answer the$R;rest of my comrades' questions correctly!$R;Good luck out there~!$R;", ORDINARY_KING)?;
        ctx.pc_mut(|pc| pc.c_mask.set_flag(Sdj::OrdinaryTriviaDone, true))
    })
}

/// Santa Tiny (13000017), Northern Promenade (map 10065000): tells about the Christmas card exchange unless the PC
/// holds item 10049100.
pub const SANTA_TINY_PROMENADE: EventDef = event_def(
    13000017,
    "Script.M10065000.S13000017",
    EventKind::Npc,
    santa_tiny_promenade,
);

fn santa_tiny_promenade(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(10049100)? >= 1 {
            return Ok(());
        }
        ctx.say_t(131, "Merry Christmas!$R;$RRight now you can exchange 3 \"Christmas Cards\"$R;for a wonderful Christmas hat!$R;", TINY)
    })
}

/// Sleigh Shuttle Staff (13000014), Northern Promenade (map 10065000): sleigh ride to Uptown (map 10023000).
pub const SLEIGH_STAFF_PROMENADE: EventDef = event_def(
    13000014,
    "Script.M10065000.S13000014",
    EventKind::Npc,
    sleigh_staff_promenade,
);

fn sleigh_staff_promenade(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "Right now we have a sleigh$R;departing for$R;\"Acropolis City\".$R;$RWould you like to ride?$R;", "Sleigh Transport Staff")?;
        if ctx.select("Ride?", "", &["Don't ride", "Ride"]).await? == 2 {
            ctx.say_t(131, "Then we're off!$R;", "Sleigh Transport Staff")?;
            ctx.play_sound(2707, false, 100, 50)?;
            ctx.warp(ACROPOLIS_UPTOWN, 129, 141)?;
        }
        Ok(())
    })
}

const WINTER: &str = "Winter Trivia Champion";

const WINTER_QUESTIONS: [Trivia; 10] = [
    (
        "There is a \"Don Juan Pond\" in Antarctica.$R;This pond never freezes,$R;why is that?$R;",
        [
            "It's just called a pond, there's no water",
            "It has 6 times the salinity of seawater",
            "It's in a warm spot in Antarctica",
        ],
        1,
    ),
    (
        "Which is January?$R;",
        ["Mutsuki", "Nagatsuki", "Minazuki"],
        1,
    ),
    (
        "Which of the following does NOT$R;peak in winter?$R;",
        [
            "Number of sunny days",
            "Gasoline purchases",
            "Number of deaths",
        ],
        2,
    ),
    (
        "What happens when you put sugar on ice?$R;",
        [
            "The temperature drops",
            "Nothing in particular happens",
            "The ice becomes cloudy white",
        ],
        1,
    ),
    (
        "On a cold, windless clear morning or evening,$R;sunlight hits diamond dust and refracts,$R;creating pillars of light in the air.$R;What is this phenomenon called?$R;",
        [
            "Brocken phenomenon",
            "Sun pillar phenomenon",
            "Sunpost phenomenon",
        ],
        2,
    ),
    (
        "Which of these is NOT a real$R;snowboarding stance name in winter sports?$R;",
        ["Regular", "Standard", "Goofy"],
        2,
    ),
    (
        "In mythology, the aurora is said to be$R;the gleam of what belonging to the Valkyries$R;as they ride across the night sky?$R;",
        ["Scent", "Armor", "Hair"],
        2,
    ),
    (
        "When traveling in the rain,$R;between running and walking,$R;which one keeps you drier?$R;",
        ["Both are the same", "Running", "Walking"],
        2,
    ),
    (
        "What does the \"ヨ\" part of the kanji 雪 (snow) represent?$R;",
        [
            "Snow falling and piling up on the ground",
            "Hand",
            "Fluffiness",
        ],
        2,
    ),
    (
        "When sending a postcard to Showa Station,$R;how much does it cost?$R;",
        ["10,080 yen", "Cannot be sent", "50 yen"],
        3,
    ),
];

/// Winter Trivia Champion (13000291), Northern Promenade (map 10065000): after both other trivia kings, ten winter
/// questions; all correct gives the Innocent Santa top and bottom once.
pub const WINTER_TRIVIA_CHAMPION: EventDef = event_def(
    WINTER_CHAMPION,
    "Script.M10065000.S13000291",
    EventKind::Npc,
    winter_trivia_champion,
);

fn winter_trivia_champion(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if has_sdj(ctx, Sdj::WinterTriviaDone)? {
            return Ok(());
        }
        if !has_sdj(ctx, Sdj::ChristmasTriviaDone)? || !has_sdj(ctx, Sdj::OrdinaryTriviaDone)? {
            return ctx.say_t(
                158,
                "......$R;Take down the other 2 next to me, then come find me?$R;",
                WINTER,
            );
        }
        ctx.say_t(164, "!?!?$R;You beat those two......$R;Solve mine too......$R;If you win, I'll give you......something special.$R;", WINTER)?;
        // intentional: the second option starts the quiz.
        if ctx
            .select(
                "Take the challenge?",
                "",
                &["I will......", "I won't......"],
            )
            .await?
            == 2
        {
            ctx.say_t(162, "Here I go......$R;", WINTER)?;
            if winter_quiz(ctx).await? {
                // security: the flag is read again after the last answer, so the prize is given once.
                if has_sdj(ctx, Sdj::WinterTriviaDone)? {
                    return Ok(());
                }
                ctx.say_t(158, "Ugh......$R;Everyone's questions have been solved......$R;I'll give you the special......$R;", WINTER)?;
                ctx.say_t(131, "This is the special......$R;", WINTER)?;
                ctx.show_effect_on(WINTER_CHAMPION, 9911)?;
                ctx.show_effect_on(WINTER_CHAMPION, 9916)?;
                ctx.say_npc_t(
                    0,
                    131,
                    "You obtained$R;\"Innocent Santa (Top)\"$R;and \"Innocent Santa (Bottom)\"!$R;",
                    " ",
                )?;
                // gift: quiz prize, guarded by the winter trivia flag set right after.
                ctx.give_item(INNOCENT_SANTA_TOP, 1, 0, 0)?;
                // gift: quiz prize, guarded by the winter trivia flag set right after.
                ctx.give_item(INNOCENT_SANTA_BOTTOM, 1, 0, 0)?;
                return ctx.pc_mut(|pc| pc.c_mask.set_flag(Sdj::WinterTriviaDone, true));
            }
            ctx.say_t(131, "......$R;Wrong......$R;I'll accept the challenge any number of times......$R;Come again......$R;", WINTER)?;
        }
        ctx.say_t(
            112,
            "......$R;You won't do it......$R;I'm here......$R;Come when you're free......$R;",
            WINTER,
        )
    })
}

/// Asks the ten winter questions; `true` when every answer is right.
async fn winter_quiz(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    for (question, options, answer) in WINTER_QUESTIONS.iter() {
        ctx.say_t(131, question, WINTER)?;
        if ctx.select("Which one?", "", options).await? != *answer {
            return Ok(false);
        }
        ctx.say_t(164, "Correct......$R;Next......$R;", WINTER)?;
    }
    Ok(true)
}

// ---- Courage Contest: Main Building (20117001) -----------------------------------------------------------------

const PARURU: &str = "Mystery Squad Member Paruru";

/// Mystery Group Member Palull (18000004), Main Building (map 20117001): offers the emergency exit back to Uptown.
pub const PALULL_EXIT: EventDef =
    event_def(PALULL, "Script.M20117001.S18000004", EventKind::Npc, palull);

fn palull(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(138, "Eeeek!$R;$PW-w-who's there!?$R;", PARURU)?;
        ctx.say_npc_t(0, 65535, "Whoa!$R;$P(I got startled too$R;......)$R;$PCould it be that Paruru$R;is also scared of haunted houses?$R;", " ")?;
        ctx.say_t(
            131,
            "U-uhh hehe.$R;I-I'm$R;not scared.$R;R-really!$R;",
            PARURU,
        )?;
        ctx.show_effect_on(PALULL, 4508)?;
        ctx.say_t(131, "Um, you can also exit$R;through this emergency exit.$R;$PIf you go outside,$R;it counts as giving up$R;and you'll have to start over,$R;but want to leave?$R;", PARURU)?;
        ctx.say_t(
            134,
            "If I could, I'd want$R;to go outside too$R;with all my heart......$R;",
            PARURU,
        )?;
        if ctx
            .select("Give up?", "", &["Give up!", "Still got plenty of nerve"])
            .await?
            == 1
        {
            ctx.warp(ACROPOLIS_UPTOWN, 177, 101)
        } else {
            ctx.say_t(
                131,
                "Ugh, you're brave......$R;Good luck out there.$R;I-I'll do my$R;best too......$R;",
                PARURU,
            )?;
            ctx.show_effect_on(PALULL, 4505)
        }
    })
}

/// Voice (18000054), Main Building (map 20117001): plays a scare sound.
pub const VOICE_54: EventDef = event_def(
    18000054,
    "Script.M30154002.S18000054",
    EventKind::Npc,
    voice_54,
);

fn voice_54(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.play_sound(3261, false, 70, 50) })
}

/// Voice (18000055), Main Building (map 20117001): plays three scare sounds.
pub const VOICE_55: EventDef = event_def(
    18000055,
    "Script.M30154002.S18000055",
    EventKind::Npc,
    voice_55,
);

fn voice_55(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.play_sound(2429, false, 70, 50)?;
        ctx.play_sound(2514, false, 70, 50)?;
        ctx.play_sound(2420, false, 70, 50)
    })
}

/// Voice (18000056), Main Building (map 20117001): on the second run, plays a moving scare sound.
pub const VOICE_56: EventDef = event_def(
    18000056,
    "Script.M30154002.S18000056",
    EventKind::Npc,
    voice_56,
);

fn voice_56(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if has_obake(ctx, Obake::SecondRun)? {
            ctx.play_sound(2446, false, 70, 80)?;
            ctx.wait(990)?;
            ctx.play_sound(2446, false, 70, 30)?;
        }
        Ok(())
    })
}

/// Voice (18000057), Main Building (map 20117001): on the first run, plays a scare sound sequence.
pub const VOICE_57: EventDef = event_def(
    18000057,
    "Script.M20117001.S18000057",
    EventKind::Npc,
    voice_57,
);

fn voice_57(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if has_obake(ctx, Obake::SecondRun)? {
            return Ok(());
        }
        ctx.play_sound(2410, false, 70, 80)?;
        ctx.wait(990)?;
        ctx.play_sound(2410, false, 80, 20)?;
        ctx.play_sound(2411, false, 60, 50)
    })
}

pub static EVENTS: &[EventDef] = &[
    BELIAL_TUTOR,
    EMIL_ELEVATOR,
    MARTHA_ELEVATOR,
    RURIE_ELEVATOR,
    CAKE_SHOP,
    CAKE_LOVING_MAN,
    PRESENT_BOX_APPRAISER_1,
    PRESENT_BOX_APPRAISER_2,
    SALAMANDRA,
    SANTA_TINY_UPTOWN,
    SLEIGH_STAFF_UPTOWN,
    APPRENTICE_SANTA,
    CHRISTMAS_TRIVIA_KING,
    ORDINARY_TRIVIA_KING,
    SANTA_TINY_PROMENADE,
    SLEIGH_STAFF_PROMENADE,
    WINTER_TRIVIA_CHAMPION,
    PALULL_EXIT,
    VOICE_54,
    VOICE_55,
    VOICE_56,
    VOICE_57,
];
