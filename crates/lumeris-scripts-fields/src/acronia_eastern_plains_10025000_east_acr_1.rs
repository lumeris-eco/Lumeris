//! East Acronia Plains (map 10025000), the East Plains Beginner School (map 30091001) and the Dye Shop Auntie of the
//! Acronia Forest (map 10015000).

use futures::future::BoxFuture;
use lumeris_db::item::EquipSlot;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, QuestTexts, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::{Beginner02, Neko_03, World_01, mogenmogen};

// ---- East Acronia Plains: Digger (11000096) ---------------------------------------------------------------------

/// Excavator (11000096), East Acronia Plains (map 10025000): hunting advice and transport-quest texts.
pub const DIGGER: EventDef = EventDef {
    texts: QuestTexts {
        transport_dest: "Hehehe$R;Do you have something to deliver to this gentleman?$R;Thank you$R;",
        transport_source: "Could you deliver this to the other party for me?$R;Thanks, hehehe$R;",
        transport_complete_src: "You delivered the item to the other party so quickly?$R;Thanks a lot!$R;$RPlease go to the quest counter to receive your reward!;",
        transport_complete_dest: "Hehehe, what are you up to?",
        ..QuestTexts::DEFAULT
    },
    ..event_def(11000096, "Script.M10025000.S11000096", EventKind::Npc, digger)
};

fn digger(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // intentional: the draw is always 0, so only the first line is ever said
        match ctx.random(0, 0)? {
            0 => ctx.say_t(131, "The monsters around here are weaker,$R;so as a beginner,$R;earning experience points around here$R;is a good choice.$R;", "Excavator"),
            _ => ctx.say_t(131, "Rumor has it that an 'Earth Spirit' exists somewhere,$R;always nurturing the earth.$R;Want to go look for it?$R;", "Excavator"),
        }
    })
}

// ---- East Acronia Plains: East Gate Guards (11000127, 11000128) --------------------------------------------------

/// East Gate Guard (11000127), East Acronia Plains (map 10025000): talks about the road to Faist.
pub const EAST_GATE_GUARD_SOUTH: EventDef = event_def(
    11000127,
    "Script.M10025000.S11000127",
    EventKind::Npc,
    east_gate_guard_south,
);

fn east_gate_guard_south(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "On the road to 'Faist',$R;there are few vicious monsters.$R;$RIt's a very safe road,$R;but you can't let your guard down!$R;", "East Gate Guard")
    })
}

/// East Gate Guard (11000128), East Acronia Plains (map 10025000): points the way to Faist Island.
pub const EAST_GATE_GUARD_NORTH: EventDef = event_def(
    11000128,
    "Script.M10025000.S11000128",
    EventKind::Npc,
    east_gate_guard_north,
);

fn east_gate_guard_north(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "If you follow this road east,$R;you'll reach 'Faist Island'.$R;$RBe careful on the road!$R;",
            "East Gate Guard",
        )
    })
}

// ---- East Acronia Plains: Food Shop Granny (11000122) ------------------------------------------------------------

/// Food Shop Granny (11000122), East Acronia Plains (map 10025000): food shop and cooking synthesis.
pub const FOOD_SHOP_GRANNY: EventDef =
    event_def(11000122, "Script.M10025000.S11000122", EventKind::Npc, food_shop_granny);

fn food_shop_granny(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx.select("Ah, you've come at the right time!", "", &["Buy", "Sell", "Order cooking", "Talk", "Do nothing"]).await? {
            1 => ctx.open_shop_buy(17).await,
            2 => ctx.open_shop_sell(17).await,
            3 => ctx.synthese(2040, 5, false).await,
            4 => ctx.say_t(131, "Foods like eggs...$R;would taste even better if cooked.$R;$RI'll prepare them carefully! Come find me anytime$R;", "Food Shop Granny"),
            _ => Ok(()),
        }
    })
}

// ---- East Acronia Plains: Miss Frances (11000168) ----------------------------------------------------------------

const FRANCES: &str = "Miss Frances";
const CUCKOO_WINGS: u32 = 10018208;
const WING_DECORATION: u32 = 50031400;

/// Miss Frances (11000168), East Acronia Plains (map 10025000): the wing decoration synthesis quest, then talk about
/// her equipment.
pub const MISS_FRANCES: EventDef = event_def(11000168, "Script.M10025000.S11000168", EventKind::Npc, miss_frances);

fn miss_frances(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(World_01::WingDecorQuestDone))? {
            return wing_decoration_quest(ctx).await;
        }
        ctx.say_t(131, "I'm cute, right?$R;$RYou can ask me anything!$R;", FRANCES)?;
        let opts = [
            "About 'Weapons'",
            "About 'Shields'",
            "About 'Hair Accessories'",
            "About 'Clothes'",
            "About 'Shoes'",
            "Nothing to ask",
        ];
        match ctx.select("What would you like to ask?", "", &opts).await? {
            1 => ctx.say_t(131, "Ah? This is a 'Spiked Cudgel'.$R;$RHow is it? Pretty good, right??$R;It looks really powerful!$R;$PI bought a 'Cudgel' from the merchant uncle,$R;$Rthen had it fitted with 'Screws' and 'Cloth'.$R;$PSince I couldn't do$R;such difficult work myself.$R;$RSo I asked the 'Blacksmith' in 'Lower City'$R;to help make it.$R;$P'Screws' are sold in 'Lower City',$R;and 'Cloth' is refined from 'Cotton'.$R;$RGathering materials is hard work,$R;but you can show off to others,$R;so it's quite satisfying.$R;", FRANCES),
            2 => ctx.say_t(131, "Ah? This is a 'Wooden Shield'.$R;$RWhat about it?$R;$PThe merchant on the drawbridge sells them.$R;", FRANCES),
            3 => ctx.say_t(131, "You can synthesize many items with 'Cuckoo Wings'!$R;", FRANCES),
            4 => ctx.say_t(131, "Ah? These are 'Work Pants'.$R;$RHow are they?$R;These are sold by the merchants in Faist.$R;$PI hear they're very fashionable workwear in 'Faist'?$R;", FRANCES),
            5 => ctx.say_t(131, "Aren't 'Sandals' what you've been wearing from the start?$R;$RAsk about something else more impressive!$R;", FRANCES),
            _ => Ok(()),
        }
    })
}

/// The wing decoration quest: the offer, or the hints once it has started.
async fn wing_decoration_quest(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.pc_mut(|pc| pc.c_mask.test_flag(World_01::WingDecorQuestStarted))? {
        return make_wing_decoration(ctx);
    }
    ctx.say_t(131, "This 'Wing Decoration' looks nice, right?$R;It's made through synthesis~!$R;$RWould you like to give it a try?$R;", FRANCES)?;
    if ctx
        .select("Want to try it?", "", &["Sure! Challenge!", "No way……"])
        .await?
        == 1
    {
        ctx.pc_mut(|pc| pc.c_mask.set_flag(World_01::WingDecorQuestStarted, true))?;
        ctx.say_t(131, "To make a 'Wing Decoration',$R;first you need to get 'Cuckoo Wings'!$R;$PFollow this road straight and you'll find 'Cuckoo'.$R;$ROnce you get the feathers,$R;come back and talk to me, okay?$R;", FRANCES)?;
    }
    Ok(())
}

/// Hints toward the jeweler. intentional: the closing line needs the done flag, which is never set on this path.
fn make_wing_decoration(ctx: &mut ScriptCtx) -> ScriptResult {
    if !ctx.pc_mut(|pc| pc.c_mask.test_flag(World_01::WingDecorQuestDone))? {
        if ctx.count_item(CUCKOO_WINGS)? > 0 {
            ctx.say_t(131, "After getting 'Cuckoo Wings',$R;go see the 'Jeweler'.$R;$RThe 'Jeweler's Shop' is$R;in 'Upper City' of 'Acropolis'.$R;$PIf you commission them for 'Accessory Crafting',$R;they'll handle it for you right away!$R;", FRANCES)?;
        } else {
            ctx.say_t(131, "To make a 'Wing Decoration',$R;first you need to get 'Cuckoo Wings'!$R;$PFollow this road straight and you'll find 'Cuckoo'.$R;$ROnce you get the feathers,$R;come back and talk to me, okay?$R;", FRANCES)?;
        }
    }
    if ctx.pc_mut(|pc| pc.c_mask.test_flag(World_01::WingDecorQuestDone))? && ctx.count_item(WING_DECORATION)? > 0 {
        ctx.pc_mut(|pc| pc.c_mask.set_flag(World_01::WingDecorQuestDone, true))?;
        ctx.say_t(131, "Hehe~♪Done~!$R;It's exactly like mine!$R;$RWant to make other items too?$R;Then I'll teach you a few more later!$R;", FRANCES)?;
    }
    Ok(())
}

// ---- East Acronia Plains: Mumu (11000135) ------------------------------------------------------------------------

const MUMU: u32 = 11000135;

/// Memo (11000135), East Acronia Plains (map 10025000): the Mogenmogen request's sniffing step.
pub const MUMU_EVENT: EventDef = event_def(MUMU, "Script.M10025000.S11000135", EventKind::Npc, mumu);

fn mumu(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (step, name) = ctx.pc_mut(|pc| {
            let m = &mut pc.c_mask;
            let step = m.test_flag(mogenmogen::AcceptedRequest) && !m.test_flag(mogenmogen::TalkedToMengmeng);
            if step {
                m.set_flag(mogenmogen::TalkedToMengmeng, true);
            }
            (step, pc.name.clone())
        })?;
        if step {
            ctx.say_npc(MUMU, 361, "Gurglegurglegurgle……?$R;Gurglegurgle???$R;")?;
            ctx.say_npc(
                0,
                131,
                &format!(
                    "{name}{}",
                    " is sniffing$R;$RIt feels like there's a Mogenmogen scent$R;"
                ),
            )?;
            ctx.say_npc(MUMU, 361, "Gurglegurglelong~♪$R;")?;
            return ctx.say_npc(0, 131, "Memo says thank you$R;$P…seems to be thinking that$R;");
        }
        ctx.say_npc(11000050, 131, "Ahh!!$RDon't hit our Memo!$R;")
    })
}

// ---- East Acronia Plains: Party Recruitment Plaza (12002030, 12002031) -------------------------------------------

/// Party Recruitment Square (12002030), East Acronia Plains (map 10025000): a sign about recruiting teammates.
pub const PARTY_PLAZA_NORTH: EventDef = event_def(
    12002030,
    "Script.M10025000.S12002030",
    EventKind::Npc,
    party_plaza_north,
);

fn party_plaza_north(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(0, 0, "This place is where you warriors$R;recruit teammates.$R;$RForm a tightly-knit......$R;$R                    'Guild Council'$R;", " ")
    })
}

/// Party Recruitment Square (12002031), East Acronia Plains (map 10025000): a sign about recruiting teammates.
pub const PARTY_PLAZA_SOUTH: EventDef = event_def(
    12002031,
    "Script.M10025000.S12002031",
    EventKind::Npc,
    party_plaza_south,
);

fn party_plaza_south(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(0, 0, "This place is where you warriors$R;recruit teammates.$R;$RForm a tightly-knit......$R;$R                    'Guild Council'$R;", " ")
    })
}

// ---- East Acronia Plains: Signpost (12002019) --------------------------------------------------------------------

/// Signpost (12002019), East Acronia Plains (map 10025000): says nothing and ends the dialog.
pub const SIGNPOST: EventDef = event_def(12002019, "Script.M10025000.S12002019", EventKind::Npc, signpost);

fn signpost(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { Ok(()) })
}

// ---- East Acronia Plains: Suspicious Latent Equipment Enhancer (11002459) ----------------------------------------

/// Suspicious Latent Equipment Enhancer (11002459), East Acronia Plains (map 10025000): opens the master enhance list.
pub const LATENT_ENHANCER: EventDef =
    event_def(11002459, "Script.M10025000.S11002459", EventKind::Npc, latent_enhancer);

fn latent_enhancer(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx.select("Want to draw out the latent ability of your equipment?", "", &["Enhance latent ability", "What is latent enhancement?", "Do nothing"]).await? {
            1 => ctx.item_master_enhance(),
            2 => ctx.say_t(131, "Heh... I can awaken the hidden power$R;sleeping inside your weapons and armor.$R;$PBring a 'Potent Stone' that matches the$R;stat you wish to draw out. You'll also$R;need to carry at least 5000 gold$R;before I'll take a look.$R;$PBe warned: once a piece of equipment$R;has its latent ability awakened,$R;it cannot be enhanced this way again.$R;", "Suspicious Latent Equipment Enhancer"),
            _ => Ok(()),
        }
    })
}

// ---- East Acronia Plains: Traveling Cafe Clerk (11000986) --------------------------------------------------------

const CAFE_CLERK: &str = "Cafe Clerk";
const SKY_CAFE_FEE: i64 = 500;

/// Travelling Cafe Clerk (11000986), East Acronia Plains (map 10025000): warps to the Sky Cafe for 500 gold.
pub const TRAVELING_CAFE_CLERK: EventDef = event_def(
    11000986,
    "Script.M10025000.S11000986",
    EventKind::Npc,
    traveling_cafe_clerk,
);

fn traveling_cafe_clerk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(302, "Welcome~~ ♪$R;", CAFE_CLERK)?;
        ctx.say_t(
            302,
            "Our shop is the 'Sky Cafe' 1000m above Acrunia$REntrance fee 500G;",
            CAFE_CLERK,
        )?;
        if ctx.select("Want to go in?", "", &["Go in", "Don't go in"]).await? != 1 {
            return Ok(());
        }
        let paid = ctx.pc_mut(|pc| {
            let ok = pc.gold() >= SKY_CAFE_FEE;
            if ok {
                pc.set_gold(pc.gold() - SKY_CAFE_FEE);
            }
            ok
        })?;
        if !paid {
            return ctx.say_t(302, "Sorry, you don't have enough money~~ ♪$R;", CAFE_CLERK);
        }
        ctx.say_npc_t(0, 131, "Paid 500G.$R;", " ")?;
        ctx.say_t(302, "Yes.$R;One customer!$R;", CAFE_CLERK)?;
        ctx.warp(20081000, 11, 21)
    })
}

// ---- East Plains Beginner School: Novice Adventurers (11000990, 11000991) ----------------------------------------

const NOVICE: &str = "Beginner Adventurer";

/// Beginner Adventurer (11000990), East Plains Beginner School (map 30091001): tips about dyeing and hair styles.
pub const NOVICE_ADVENTURER_GIRL: EventDef = event_def(
    11000990,
    "Script.M30091001.S11000990",
    EventKind::Npc,
    novice_adventurer_girl,
);

fn novice_adventurer_girl(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(Beginner02::TalkedToFemaleNovice))? {
            return novice_girl_first_talk(ctx).await;
        }
        ctx.say_t(0, "Oh, hello!$R;$RAre you familiar with 'Acropolis' now?$R;", NOVICE)
    })
}

/// The first talk: a chat menu that repeats until "No thanks".
async fn novice_girl_first_talk(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Beginner02::TalkedToFemaleNovice, true))?;
    ctx.say_t(0, "Oh, hello!$R;$RIs this your first time at 'Acropolis'?$R;$PI only arrived a little earlier$R;at 'Acropolis' than you.$R;$RThough I may not have met other beginners.$R;$PBut here, you can easily find$R;people of similar level to form a party.$R;That's why I ended up here too.$R;", NOVICE)?;
    let mut n = ctx
        .select(
            "Want to keep chatting?",
            "",
            &["Your clothes are cute!", "How did you do your hair?", "No thanks"],
        )
        .await?;
    while n != 3 {
        match n {
            1 => ctx.say_t(0, "Really? Thanks!$R;$PThis T-shirt was dyed for me by the$R;'Dye Shop Auntie' in the 'Lower City' of 'Acropolis'.$R;$RIf you bring her a 'Smock (Male)' or 'Smock (Female)',$R;she'll dye it for free.$R;$PShe seems like a... slightly... unpredictable auntie!$R;What color she dyes depends on her mood?$R;$RWhen you're at the 'Lower City' with some free time, go check it out!$R;$PIf you don't know where the auntie is?$R;Check the mini-map, red dots are NPCs,$R;use that as reference!$R;", NOVICE)?,
            2 => ctx.say_t(0, "I got this hairstyle at the$R;'Niebelungen Hair Salon' in the 'Upper City' of 'Acropolis'!$R;$PThere's a hairstylist there with a strange way of speaking,$R;he can cut hair and design styles!$R;$PAh! This hairstyle is special!$R;It's because I used a 'Hair Salon Referral'!$R;$ROnly with a referral$R;will he design a special hairstyle for you.$R;$PHmm? How do you get a 'Hair Salon Referral'?$R;$PI broke wooden boxes in the plains and got a 'Wooden Box',$R;then asked the 'Item Refiner' to open it for me.$R;That's when I found the referral inside.$R;$RThere are other ways too!$R;", NOVICE)?,
            _ => {}
        }
        n = ctx
            .select(
                "Want to keep chatting?",
                "",
                &["Your clothes are cute", "How did you do your hair?", "No thanks"],
            )
            .await?;
    }
    Ok(())
}

/// Beginner Adventurer (11000991), East Plains Beginner School (map 30091001): talks about Teddy Island.
pub const NOVICE_ADVENTURER_BOY: EventDef = event_def(
    11000991,
    "Script.M30091001.S11000991",
    EventKind::Npc,
    novice_adventurer_boy,
);

fn novice_adventurer_boy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(Beginner02::TalkedToMaleNovice))? {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Beginner02::TalkedToMaleNovice, true))?;
            ctx.say_t(0, "Ah, hello!$R;$RIs this your first time at 'Acropolis' too?$R;$PI just arrived a short while ago,$R;so I'm listening to the teacher's explanations!$R;$RAs the teacher said,$R;we newcomers who just arrived at$R;'Acropolis'$R;should ask veteran adventurers$R;for advice on adventuring methods.$R;$PIf you have any questions you don't know,$R;just ask the teacher!$R;", NOVICE)?;
            if ctx
                .select(
                    "Want to keep chatting?",
                    "",
                    &["Your clothes look great!", "...I'm good"],
                )
                .await?
                == 1
            {
                ctx.say_t(0, "Ah, really?$R;Thanks for the compliment!$R;$PI bought this on 'Teddy Island'.$R;$RHmm? ...What's 'Teddy Island'?$R;$PActually... though it's hard to believe$R;in the 'Upper City'$R;a teddy doll spoke to me.$R;$RAfter answering, I felt dazed,$R;and woke up to find myself on an island to the south.$R;$PIt's true! It wasn't a dream!$R;$RI bought these clothes from a merchant on that island!$R;$PI didn't have much money at the time.$R;$RBut I followed what that merchant said,$R;and sold the items I got from$R;the rocks and grass scattered across the island,$R;earning some money.$R;$PWith that money, I returned to the city,$R;and could buy all sorts of items.$R;", NOVICE)?;
            }
            return Ok(());
        }
        ctx.say_t(0, "Ah, hello!$R;", NOVICE)
    })
}

// ---- East Plains Beginner School: Teacher (11000978) -------------------------------------------------------------

const TEACHER: &str = "Teacher";
const MOMOKO: u32 = 10017900;
const SUMIREKO: u32 = 10017902;
const AIKO: u32 = 10017903;
const YAMABUKI: u32 = 10017905;
const MOMOKO_TITLE: &str = "\"Cat Spirit (Momoko)\"";
const MOMOKO_MEMORY: &str = "Hmm, very vaguely$R;$RBig...soft...$Rreally warm...$R;$RThat's all I can remember$R;";
const HOME_TITLE: &str = "What would you like to ask?";
const HOME_OPTS: [&str; 9] = [
    "What should I do at the start?",
    "How to get to the Upper City",
    "Benefits of joining the army?",
    "Which class is better?",
    "How to make lots of money...",
    "How to open the 'Wooden Box'",
    "Jump to question page",
    "Difficult things... to...",
    "Nothing",
];
const QUESTION_OPTS: [&str; 8] = [
    "I want to make friends...",
    "How to form a party??",
    "What is the Knight Order Drill?",
    "I want to raise a pet!",
    "I want my own animated puppet",
    "Back to home page",
    "About difficult things...",
    "Nothing",
];
const HARD_OPTS: [&str; 8] = [
    "Can't use skills",
    "Can't walk because of statues and bulletin boards...",
    "Equipment broke",
    "Pet entered sleep state",
    "Too much luggage to carry",
    "Back to home page",
    "To question page",
    "Nothing",
];

/// Teacher (11000978), East Plains Beginner School (map 30091001): the beginner help pages and the lost boy of the
/// Sumireko quest.
pub const TEACHER_EVENT: EventDef = event_def(11000978, "Script.M30091001.S11000978", EventKind::Npc, teacher);

fn teacher(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Hello$R;$RIs there anything you want to know?$R;")?;
        let lost_boy = ctx.pc_mut(|pc| {
            let step = pc.a_mask.test_flag(Neko_03::SumirekoQuestStarted)
                && !pc.a_mask.test_flag(Neko_03::SumirekoQuestDone)
                && pc.c_mask.test_flag(Neko_03::AcceptedDowntownAuntTask)
                && !pc.c_mask.test_flag(Neko_03::TalkedToNoviceTeacher);
            if step {
                pc.c_mask.set_flag(Neko_03::TalkedToNoviceTeacher, true);
            }
            step
        })?;
        if lost_boy {
            ctx.say_npc(0, 131, "I asked the teacher about a little boy$R;")?;
            ctx.say(131, "Ahh!$R;$RAre you talking about that child?$R;$PAh, I think it was yesterday morning...$RA little boy asked me about the road to the East Cape$R;$RBecause Coo Coo is dangerous$RI tried to dissuade him from going, but...$RIn a blink, he ran out of the school$R;$P...He's pitiful too, his mother died of illness...$R;$RSo he's now living with relatives$Rin an eastern country$R;$PCould I ask you a favor?$RFor a child, the road to Faist$Ris very dangerous$R;$RPlease help find that child$R;")?;
            if holds(ctx, MOMOKO)? {
                return cat_spirits(ctx);
            }
            return Ok(());
        }
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(Beginner02::TalkedToTeacher))? {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Beginner02::TalkedToTeacher, true))?;
            return ctx.say_t(131, "Hello!$R;$RIs this your first time here?$R;$PThis is the 'Beginner School'$R;established to help beginners$R;who come to 'Acropolis'!$R;$PIf you need help too,$R;please come here!$R;", TEACHER);
        }
        let mut n = ctx.select(HOME_TITLE, "", &HOME_OPTS).await?;
        while n != 9 {
            match n {
                1 => ctx.say_t(131, "Hmm! When you're just starting,$R;doing about 3 'Quests' is a good idea!$R;$RBecause you can get experience and gold!$R;$PAlso, chat with people in the city,$R;and visit places you can go...$R;$RThese two points are also very important!$R;$POn the mini-map, 'red dots' are NPC locations,$R;'blue dots' are warp point locations.$R;$RUse them as reference!$R;", TEACHER)?,
                2 => ctx.say_t(131, "Were you stopped by the guard$R;at the 'Upper City' entrance?$R;$RYou must find it strange, right?$R;'Acropolis' is a free trade city,$R;yet why can't you enter freely...$R;$P...Go ask the$R;'Know-it-all' in the 'Lower City'$R;$RHe'll tell you$R;how to get an 'Acropolis Pass'.$R;", TEACHER)?,
                3 => ctx.say_t(131, "Are you talking about the 'Acrunia Mixed Knights Order'?$R;Were you recruited at the 'Knights Palace'?$R;$RHmm... in terms of benefits,$R;I'd say...$R;you can freely enter the country your army belongs to?$R;$PIn addition,$R;you can take on special army 'Quests'.$R;In your home country,$R;there are also army-only special shops!$R;$PAnd even at 'Knight Order Drills',$R;your assigned army and other armies can participate,$R;and you can still enter other countries,$R;so don't worry!$R;$PAs for drawbacks... hmm...$R;$RSome residents in the cities$R;don't really like the 'Acrunia Mixed Knights Order'!$R;", TEACHER)?,
                4 => ctx.say_t(131, "If you haven't decided on a class yet...$R;$RAt the start,$R;I recommend choosing a warrior-type class$R;like 'Swordsman' or 'Knight'!$R;It's easier to adapt to the environment.$R;", TEACHER)?,
                5 => ctx.say_t(131, "Done with 3 'Quests' already?$R;Hehe!$R;$RFirst, break the 'Wooden Boxes' in the$R;East, South, West, and North plains of 'Acropolis'!$R;$PAfter breaking the boxes, you'll get 'Wooden Boxes'!$R;Anything that can be sold to merchants for high prices$R;must be a good item!$R;", TEACHER)?,
                6 => ctx.say_t(131, "You probably haven't seen a 'Wooden Box'?$R;$RBut 'Treasure Boxes' and 'Containers'$R;also contain various items inside!$R;$PIf you ask the 'Item Refiner' for help,$R;he'll open the box for you.$R;$RWalk towards the city for a bit,$R;and you should see someone wearing glasses.$R;Looks like a craftsman, right?$R;$P'Wooden Boxes', 'Treasure Boxes',$R;and 'Containers'$R;occasionally contain very precious items!$R;$PYou may not know the value of items inside yet?$R;$ROnce you know the potential value,$R;don't sell the 'Wooden Box',$R;asking the refiner to open it might be better!$R;", TEACHER)?,
                7 => return question_page(ctx).await,
                8 => return hard_page(ctx).await,
                _ => {}
            }
            n = ctx.select(HOME_TITLE, "", &HOME_OPTS).await?;
        }
        Ok(())
    })
}

/// The question page; "Back to home page" ends the talk.
fn question_page(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let mut n = ctx.select(HOME_TITLE, "", &QUESTION_OPTS).await?;
        while n != 6 {
            match n {
                1 => ctx.say_t(131, "Don't be shy, just say it!$R;$PThat said, it does take courage, doesn't it?$R;$PIf you're afraid to talk to people,$R;I can introduce a feature to you!$R;$RYou can try using$R;the 'Bulletin Board' and 'Ad Catalog'!$R;$PThe 'Bulletin Board' is in the 'Upper City'$R;and various other places.$R;$RBy posting friend recruitment$R;or asking questions on the bulletin board,$R;others will kindly answer you!$R;$PAs for the 'Ad Catalog',$R;right-click on yourself, and a menu will appear,$R;select 'Ad Catalog' from the menu.$R;$PThe ad catalog window will open,$R;select 'Recruitment Ad Registration',$R;and enter what you want to say.$R;", TEACHER)?,
                2 => ctx.say_t(131, "If you want to invite someone to your party,$R;right-click on them,$R;and select 'Invite to Party'!$R;$RA party invite window will appear for them,$R;but suddenly inviting them might startle them.$R;So before inviting,$R;talk to them first to get permission,$R;then invite them, that's better!$R;$POnce they accept the invitation,$R;the two of you form a party!$R;$RAt this time, the one who invited$R;becomes the 'Party Leader'.$R;So you'd be the leader, right?$R;$PThe leader can$R;'Change Party Name' and 'Disband Party'!$R;$PIf you receive an invitation,$R;you become a 'Party Member'.$R;$PWhen you don't want to be in a party,$R;you can 'Leave Party'!$R;$RNo matter which side,$R;if you want to join a party, just click on yourself,$R;and select from the menu.$R;", TEACHER)?,
                3 => ctx.say_t(131, "Did you hear the broadcast?$R;$RThe 'Knight Order Drill'$R;in simple terms,$R;is when players are divided into East, South, West, North armies,$R;and conduct simulated battles.$R;$PRegardless of whether you've joined the knight order or not,$R;you can choose any of the 4 groups (East, South, West, North)$R;to participate!$R;$PEquipment durability won't decrease,$R;death has no penalty,$R;so don't worry, go play!$R;$PIn the 'Lower City' of 'Acropolis'$R;to the north there's a 'Fortune Telling Shop'!$R;$RIn front of the warp point right of the 'Fortune Telling Shop',$R;you can sign up!$R;$RNext time you hear the broadcast, go check it out!$R;", TEACHER)?,
                4 => ctx.say_t(131, "Hmm, there are many types of pets...$R;$RBut buying from the 'Player Shop'$R;is the simplest.$R;$PIf you want to buy from a shop,$R;go to the 'Pet Shop' in 'East Cape'.$R;$PThey sell puppies there!$R;Some pets are also rare.$R;$RIf you see someone on the road$R;with a pet type you like,$R;ask them how to get one!$R;", TEACHER)?,
                5 => ctx.say_t(131, "I heard that in the 'Upper City' of 'Acropolis'$R;there's a girl who distributes animated puppets...$R;$PI think her name is... Elena?$R;I heard she's a cute Tedania girl,$R;$RGo check it out next time!$R;", TEACHER)?,
                7 => return hard_page(ctx).await,
                8 => return Ok(()),
                _ => {}
            }
            n = ctx.select(HOME_TITLE, "", &QUESTION_OPTS).await?;
        }
        Ok(())
    })
}

/// The troubleshooting page; "Back to home page" ends the talk.
fn hard_page(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let mut n = ctx.select(HOME_TITLE, "", &HARD_OPTS).await?;
        while n != 6 {
            match n {
                1 => ctx.say_t(131, "Can't use a skill?$R;$RThere could be three reasons.$R;$PFirst,$R;the MP or SP needed for the skill is insufficient.$R;$PSecond,$R;you don't meet the skill's 'usage requirements'.$R;$RFor example, without even a weapon,$R;trying to use a skill like 'Whirlwind Sword',$R;is of course impossible!$R;$PFinally, the third,$R;you don't have the 'Catalyst Item' required when using the skill.$R;$RAmong skills, some require a 'Catalyst Item'$R;every time they're used.$R;Among 'Catalyst Items',$R;there are 'Poison', 'Time Bomb', and others.$R;$PRegarding 'usage requirements' or 'Catalyst Items',$R;right-click on the skill icon,$R;and the 'Skill Window' will have explanations,$R;go check it out when you have time!$R;", TEACHER)?,
                2 => ctx.say_t(131, "Ah...!$R;'Acrunia East Plain'$R;has many statues and bulletin boards,$R;so it's very hard to walk.$R;$PJust go to the third item in the system window$R;and set 'Statue Display' to 'Don't Display'.$R;$PYou can also set bulletin boards to not display,$R;or use the mouse to set other people's bulletin boards,$R;or whether to show ads.$R;$POr set pet speech$R;to not display in the chat log, etc.$R;$RSet it according to your preferences!$R;", TEACHER)?,
                3 => ctx.say_t(131, "When equipment durability drops to 0,$R;the icon becomes semi-transparent and you can't equip it.$R;$RThat means the item is 'broken'.$R;$PBut it doesn't mean$R;you can never use that item again.$R;When an item is 'broken',$R;you can repair it with a 'Repair Tool'.$R;$PDepending on the equipment,$R;there are different types of 'Repair Tools'.$R;$RAlso based on 'Equipment Grade',$R;they're divided into 'Gold', 'Silver', 'Bronze',$R;be careful not to mix them up!$R;$PIn the equipment's 'Item Information' window,$R;the 'Details' explain$R;the names of repair tools that can repair the item,$R;please check it out!$R;", TEACHER)?,
                4 => ctx.say_t(131, "What... if the pet's icon$R;becomes semi-transparent,$R;you can't take it out?$R;$RDon't worry, that doesn't mean the pet died.$R;$RIt just means 'Affection' has dropped to 0!$R;$PWhen affection drops to 0,$R;the pet enters a 'sleep' state!$R;$RJust restore the affection,$R;and you can adventure together like before.$R;$PTo restore affection,$R;feed the pet 'Four-Leaf Clover Candy' or$R;'Four-Leaf Clover Bean'!$R;$RDouble-click the item,$R;select the pet, and you're done.$R;$POr you can have the$R;'Pet Doctor' treat them to restore affection.$R;", TEACHER)?,
                5 => ctx.say_t(131, "'Weight' and 'Volume'$R;always feel insufficient.$R;$R'Weight' and 'Volume'$R;are determined by class and race!$R;$PWhen items to carry$R;exceed the limit,$R;$Requip a 'Backpack'$R;or bring a 'Pet' that can transport,$R;and that should work.$R;$PSome classes can use 'Skills'$R;to carry large amounts of luggage!$R;$PAlso, are you using the 'Warehouse'?$R;$RWhen talking to merchants,$R;you can ask them to use a personal warehouse$R;to store items!$R;", TEACHER)?,
                7 => return question_page(ctx).await,
                8 => return Ok(()),
                _ => {}
            }
            n = ctx.select(HOME_TITLE, "", &HARD_OPTS).await?;
        }
        Ok(())
    })
}

/// Whether the cat spirit `item` is the equipped pet or carried.
fn holds(ctx: &mut ScriptCtx, item: u32) -> Result<bool, lumeris_map_core::script::ScriptError> {
    if ctx.pc_mut(|pc| pc.inventory.equipment(EquipSlot::Pet).is_some_and(|i| i.id == item))? {
        return Ok(true);
    }
    Ok(ctx.count_item(item)? >= 1)
}

/// Momoko asks for her mother; the first other cat spirit held answers.
fn cat_spirits(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_npc_t(0, 131, "Mom...$RMom...mama...$R;", MOMOKO_TITLE)?;
    if holds(ctx, SUMIREKO)? {
        ctx.say_npc_t(
            0,
            131,
            "Momoko...$RDo you still remember your mother?$R;",
            "\"Cat Spirit (Sumireko)\"",
        )?;
        return ctx.say_npc_t(0, 131, MOMOKO_MEMORY, MOMOKO_TITLE);
    }
    if holds(ctx, YAMABUKI)? {
        ctx.say_npc_t(
            0,
            131,
            "Momoko...$RDo you still remember your mother?$R;$RI can't remember anything$R;",
            "\"Cat Spirit (Yamabuki)\"",
        )?;
        return ctx.say_npc_t(
            0,
            131,
            "Hmm, Midori was very young then$R;$RBig...soft...$Rreally warm...$R;$RThat's all I can remember$R;",
            MOMOKO_TITLE,
        );
    }
    if holds(ctx, AIKO)? {
        ctx.say_npc_t(
            0,
            131,
            "...Momoko$RDo you remember anything about mother?$R;",
            "\"Cat Spirit (Aiko)\"",
        )?;
        return ctx.say_npc_t(0, 131, MOMOKO_MEMORY, MOMOKO_TITLE);
    }
    Ok(())
}

// ---- Acronia Forest: Dye Shop Auntie (11000264) ------------------------------------------------------------------

const BERET: u32 = 50024100;
const DYED_BERETS: [u32; 5] = [50024101, 50024103, 50024105, 50024107, 50024150];
const RANDOM_DYE_COST: i64 = 1500;
const CHOSEN_DYE_COST: i64 = 3000;
const BAG_FULL: &str = "Your bag is too full$R;";
const CHOOSE_COLOR: &str = "Choosing the color costs 2x!$R;Come back with 3000 gold~♪$R;";

/// Dye Shop Auntie (11000264), Acronia Forest (map 10015000): dyes a Star-pattern Beret for gold, randomly or in a
/// chosen color.
pub const DYE_SHOP_AUNTIE: EventDef =
    event_def(11000264, "Script.M10015000.S11000264", EventKind::Npc, dye_shop_auntie);

fn dye_shop_auntie(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(BERET)? < 1 {
            return ctx.say(131, "Lalala~♪$R;I'm the lady from the dye shop$R;A handsome lady who can dye anything$R;$RDo you have a 'Star-pattern Beret'?$R;");
        }
        ctx.say(131, "Lalala~♪$R;I'm the lady from the dye shop$R;A handsome lady who can dye anything$R;$RWould you like to dye your 'Star-pattern Beret' for 1500 gold?$R;")?;
        match ctx
            .select(
                "Dye it for 1500 gold?",
                "",
                &["Yes! Dye it!", "I want to choose the color", "Don't dye"],
            )
            .await?
        {
            1 => random_dye(ctx),
            2 => chosen_dye(ctx).await,
            _ => Ok(()),
        }
    })
}

/// Takes 1500 gold, then swaps the beret for one of the first four dyed berets.
fn random_dye(ctx: &mut ScriptCtx) -> ScriptResult {
    if !ctx.check_inventory(BERET, 1)? {
        return ctx.say(131, BAG_FULL);
    }
    if ctx.pc_mut(|pc| pc.gold())? <= 1499 {
        return ctx.say(131, "Not enough gold~♪$R;");
    }
    // security: the beret is checked again after the menu, so a PC who dropped it meanwhile pays nothing.
    if ctx.count_item(BERET)? < 1 {
        return Ok(());
    }
    // intentional: the draw is 1..=4, so the fifth beret is never drawn
    let a = ctx.random(1, 4)?;
    ctx.pc_mut(|pc| pc.set_gold(pc.gold() - RANDOM_DYE_COST))?;
    ctx.say(131, "I wonder what color it'll turn out$R;")?;
    // security: the beret is swapped in one step; a swap that does not fit gives the gold back.
    if !ctx.exchange(&[(BERET, 1)], &[(DYED_BERETS[a as usize - 1], 1)])? {
        return ctx.pc_mut(|pc| pc.set_gold(pc.gold() + RANDOM_DYE_COST));
    }
    ctx.play_sound(2215, false, 100, 50)?;
    dyed(ctx)
}

/// Offers the five colors for 3000 gold when the PC holds more than 2999 gold.
async fn chosen_dye(ctx: &mut ScriptCtx) -> ScriptResult {
    if !ctx.check_inventory(BERET, 1)? {
        return ctx.say(131, BAG_FULL);
    }
    if ctx.pc_mut(|pc| pc.gold())? <= 2999 {
        return ctx.say(131, CHOOSE_COLOR);
    }
    ctx.say(131, CHOOSE_COLOR)?;
    let opts = [
        "Dye it red!",
        "Dye it blue!",
        "Dye it green!",
        "Dye it yellow!",
        "Dye it brown!",
        "Don't dye",
    ];
    let n = ctx.select("Pay 3000 gold to dye?", "", &opts).await?;
    let Some(&item) = DYED_BERETS.get(usize::from(n).wrapping_sub(1)) else {
        return Ok(());
    };
    // security: gold and beret are checked again after the menu and the beret is swapped in one step, so a PC who
    // spent the gold or dropped the beret meanwhile gets no dyed beret.
    if ctx.pc_mut(|pc| pc.gold())? < CHOSEN_DYE_COST || !ctx.exchange(&[(BERET, 1)], &[(item, 1)])? {
        return Ok(());
    }
    // the red and yellow choices play the sound before the gold changes
    if matches!(n, 1 | 4) {
        ctx.play_sound(2215, false, 100, 50)?;
        ctx.pc_mut(|pc| pc.set_gold(pc.gold() - CHOSEN_DYE_COST))?;
    } else {
        ctx.pc_mut(|pc| pc.set_gold(pc.gold() - CHOSEN_DYE_COST))?;
        ctx.play_sound(2215, false, 100, 50)?;
    }
    dyed(ctx)
}

/// The pause and the closing line after a dye.
fn dyed(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.wait(2000)?;
    ctx.say(131, "It's easy to do, so it's really fun$R;")
}

pub static EVENTS: &[EventDef] = &[
    DIGGER,
    EAST_GATE_GUARD_SOUTH,
    EAST_GATE_GUARD_NORTH,
    FOOD_SHOP_GRANNY,
    MISS_FRANCES,
    MUMU_EVENT,
    PARTY_PLAZA_NORTH,
    PARTY_PLAZA_SOUTH,
    SIGNPOST,
    LATENT_ENHANCER,
    TRAVELING_CAFE_CLERK,
    NOVICE_ADVENTURER_GIRL,
    NOVICE_ADVENTURER_BOY,
    TEACHER_EVENT,
    DYE_SHOP_AUNTIE,
];
