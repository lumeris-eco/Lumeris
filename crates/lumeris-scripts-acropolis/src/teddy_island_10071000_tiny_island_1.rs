//! Teddy Island (map 10071000), first part: the Acropolis Teddy warp, the Tavern Clerk quest counter, the
//! Teddy-yaki and puppet marionettes, the dark food stands and the island's small talk.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, QuestTexts, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::{Hanabi1, Tinyis_Land_01};

/// The body of an NPC without dialog: the click only ends the event.
fn silent(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

/// Input box kind for a pet rename (free text).
const INPUT_PET_RENAME: i32 = 4;
/// Effect shown when a marionette transformation starts.
const MARIONETTE_EFFECT: u32 = 8015;

/// Transforms the PC into marionette `id` and refills HP, MP and SP.
fn transform(ctx: &mut ScriptCtx, id: u32) -> ScriptResult {
    ctx.marionette_activate(id, false, true)?;
    ctx.show_effect(MARIONETTE_EFFECT)?;
    ctx.heal()
}

/// (no name) (18000167), Teddy Island (map 10071000): no dialog.
pub const S18000167: EventDef = event_def(18000167, "Script.M10071000.S18000167", EventKind::Npc, silent);

/// 1st Anniversary Monument (11001236), Teddy Island (map 10071000): no dialog.
pub const ANNIVERSARY_MONUMENT: EventDef =
    event_def(11001236, "Script.M10071000.S11001236", EventKind::Npc, silent);

/// AD Debodhi (18000176), Teddy Island (map 10071000): no dialog.
pub const AD_DEBODHI: EventDef = event_def(18000176, "Script.M10071000.S18000176", EventKind::Npc, silent);

// ---- Acropolis Teddy (18000001) -----------------------------------------------------------------------------------

const ACROPOLIS_TEDDY: &str = "Acropolis Teddy";

/// Acropolis Teddy (18000001), Teddy Island (map 10071000): warps the PC back to Acropolis.
pub const AGOPOLIS_TEDDY: EventDef =
    event_def(18000001, "Script.M10071000.S18000001", EventKind::Npc, agopolis_teddy);

fn agopolis_teddy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "Huh?$R;$RDo you need something from me?$R;", ACROPOLIS_TEDDY)?;
        let opts = ["I want to return to \"Acropolis\"", "Nothing"];
        if ctx.select("Do you need something from me?", "", &opts).await? != 1 {
            return Ok(());
        }
        ctx.say_t(131, "Why ask me?$R;", ACROPOLIS_TEDDY)?;
        let opts = ["I just don't know why...", "What? You don't know?"];
        if ctx.select("Why ask me?", "", &opts).await? != 1 {
            return Ok(());
        }
        ctx.say_t(
            131,
            "My name?$R;Oh oh~ Did you figure out,$R;that I'm from \"Acropolis\"?$R;$RAlright, I'll take you to \"Acropolis\" specially.$R;$PHow about it?$R;",
            ACROPOLIS_TEDDY,
        )?;
        if ctx.select("Return to \"Acropolis\"?", "", &["Return", "Don't return"]).await? != 1 {
            return Ok(());
        }
        ctx.say_t(131, "Come on!$R;$RThen let's set off for \"Acropolis\"!$R;", ACROPOLIS_TEDDY)?;
        ctx.warp(10023000, 126, 150)
    })
}

/// Anniversary Spirit (11001237), Teddy Island (map 10071000): no dialog.
pub const ANNIVERSARY_SPIRIT: EventDef = event_def(11001237, "Script.M10071000.S11001237", EventKind::Npc, silent);

/// Baby (11000719), Teddy Island (map 10071000): talks with Sweetheart about the sea.
pub const BABY: EventDef = event_def(11000719, "Script.M10071000.S11000719", EventKind::Npc, baby);

fn baby(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(11000719, 131, "How beautiful!$R;", "Baby")?;
        ctx.say_npc_t(11000720, 131, "The sea really is full of romance!$R;", "Sweetheart")?;
        ctx.say_npc_t(
            11000719,
            131,
            "The sea appeared not long after stars formed,$R;It was formed from$R;gases and water vapor rising from the ground.$R;$POver a long time, the heat gradually accumulated,$R;and water vapor in the atmosphere$R;fell as acid rain.$R;$RThe reason the sea is salty$R;is because the rain contained salt components,$R;and the rainwater accumulated on the ground combined$R;with sodium in the rocks and flowed into the sea.$R;",
            "Baby",
        )
    })
}

/// Broken Circuit Machine (11001239), Teddy Island (map 10071000): no dialog.
pub const BROKEN_CIRCUIT_MACHINE: EventDef =
    event_def(11001239, "Script.M10071000.S11001239", EventKind::Npc, silent);

// ---- Business-Savvy Teddy (13000125) ------------------------------------------------------------------------------

const BUSINESS_TEDDY: &str = "Business-savvy Teddy";
const TEDDY_EFFECT: u32 = 5145;

/// Business-Savvy Teddy (13000125), Teddy Island (map 10071000): the Teddy-yaki stand; the number the PC types
/// picks a marionette transformation. intentional: nothing is charged despite the quoted price.
pub const BUSINESS_SAVVY_TEDDY: EventDef =
    event_def(13000125, "Script.M10071000.S13000125", EventKind::Npc, business_savvy_teddy);

fn business_savvy_teddy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            65535,
            "Welcome, welcome!$R;The mysterious sweets$R;Teddy makes are delicious!$R;$R300 gold each!$R;",
            BUSINESS_TEDDY,
        )?;
        ctx.show_effect(TEDDY_EFFECT)?;
        if ctx.select("Just 300 gold!", "", &["Buy a Teddy-yaki", "Don't buy"]).await? != 1 {
            return Ok(());
        }
        ctx.play_sound(2060, false, 100, 50)?;
        ctx.say_t(
            65535,
            "There are several kinds of Teddy-yaki.$R;Which number Teddy-yaki would you like?$R;Pick a favorite number$R;from 1 to 100.$R;",
            BUSINESS_TEDDY,
        )?;
        ctx.show_effect(TEDDY_EFFECT)?;
        let a = ctx.input_box("Enter a number from 1 to 10 (single-byte)", INPUT_PET_RENAME).await?;
        ctx.wait(1000)?;
        let marionette = match a.as_str() {
            "1" => 10022055,
            "2" => 10022000,
            "3" => 10022050,
            "4" => 10022051,
            "5" => 10022052,
            "6" => 10022053,
            "7" => 10050400,
            "8" => 10050600,
            "9" => 10050602,
            "10" => 10050700,
            _ => return Ok(()),
        };
        transform(ctx, marionette)
    })
}

// ---- Tavern Clerk (11000739) --------------------------------------------------------------------------------------

const TAVERN_CLERK: &str = "Tavern Clerk";

/// Cafe Clerk (11000739), Teddy Island (map 10071000): quest counter for the Teddy quests (group 51).
pub const CAFE_CLERK: EventDef = EventDef {
    texts: QuestTexts {
        least_quest_point: 1,
        not_enough_quest_point: "Oh my, your remaining quest points are 0$R;Come back next time$R;",
        already_has_quest: "Is the quest going well?$R;",
        got_normal_quest: "Then I'll leave it to you$R;$RAfter the quest is done, come find me again;",
        got_transport_quest: "Yes, the items are too heavy$R;so if you can't deliver them all at once$R;you can deliver them in several trips!;",
        quest_completed: "Thanks for your hard work$R;$RThe quest succeeded$RHere! Take the reward!;",
        transport: "Ohh... did you bring them all?;",
        quest_canceled: "Hmm... if it's you, I believe you can do it$R;I'm looking forward to it......;",
        quest_failed: "Failed?$R;$RWhat a pity$R;Be sure to succeed next time$R;",
        quest_too_easy: "Hmm... but for you$R;this might be too easy$R;$RIs that okay?$R;",
        quest_too_hard: "Hmm... this quest$R;might be a bit too hard for you$R;$RIs that okay?$R;",
        ..QuestTexts::DEFAULT
    },
    ..event_def(11000739, "Script.M10071000.S11000739", EventKind::Npc, cafe_clerk)
};

fn cafe_clerk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (talked, name) =
            ctx.pc_mut(|pc| (pc.c_mask.test_flag(Tinyis_Land_01::TalkedToCafeClerk), pc.name.clone()))?;
        if !talked {
            cafe_clerk_first_talk(ctx)?;
        } else {
            ctx.say_t(131, &format!("Hello, {name}!$R;"), TAVERN_CLERK)?;
        }

        let opts = ["What kinds of quests are there?", "Take on a quest", "Do Nothing"];
        match ctx.select("What would you like to do?", "", &opts).await? {
            1 => ctx.say_t(
                131,
                "Quest details are actually quite simple!$R;$RThe \"Tavern\" sells food and also offers quests.$R;$PWord of mouth has been good,$R;so many branches have opened$R;around \"Acropolis\".$R;$PQuests include$R;\"Defeat Monsters\", \"Collect Items\"$R;and \"Transport Items\".$R;$ROf course, the rewards vary$R;depending on the quest content!$R;$PDifferent quests have$R;different ways of being completed.$R;$RFor more information, please go to$R;the quest service desk in the$R;\"Acronia Plains\"!!$R;",
                TAVERN_CLERK,
            ),
            2 => {
                ctx.say_t(
                    131,
                    "There's a quest from \"Teddy\".$R;$RWant to take it casually?$R;$PRequires \"1\" quest point.$R;",
                    TAVERN_CLERK,
                )?;
                ctx.handle_quest(51).await
            }
            _ => Ok(()),
        }
    })
}

/// First talk with the Tavern Clerk: marks it and introduces the island counter.
fn cafe_clerk_first_talk(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Tinyis_Land_01::TalkedToCafeClerk, true))?;
    ctx.say_t(
        131,
        "Borrowed the merchant uncle's Flying Garden,$R;had a tough time.$R;$RI usually stay in \"Acropolis\",$R;giving quests to adventurers!$R;$PWell, on this island,$R;I can also issue quests.$R;",
        TAVERN_CLERK,
    )
}

/// Celebrity Impersonator Clone (13000210), Teddy Island (map 10071000): small talk.
pub const CELEBRITY_IMPERSONATOR_CLONE: EventDef =
    event_def(13000210, "Script.M10071000.S13000210", EventKind::Npc, celebrity_impersonator_clone);

fn celebrity_impersonator_clone(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "Hey, I'm Clone.$R;I'm a master impersonator!$R;", "Celebrity Impersonator Clone")
    })
}

/// Cosplay-Loving Girl (11000919), Teddy Island (map 10071000): small talk.
pub const COSPLAY_LOVING_GIRL: EventDef =
    event_def(11000919, "Script.M10071000.S11000919", EventKind::Npc, cosplay_loving_girl);

fn cosplay_loving_girl(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "Daisy~?$R;$PHave you come to see me?$R;$RUmm~ So shy~$R;La la la la!$R;",
            "Cosplay-Loving Girl",
        )
    })
}

/// Crawler Kelio (11000735), Teddy Island (map 10071000): small talk.
pub const CRAWLER_KELIO: EventDef = event_def(11000735, "Script.M10071000.S11000735", EventKind::Npc, crawler_kelio);

fn crawler_kelio(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_t(131, "Moo... moo...$R;", "Carrying Crawler") })
}

/// Dark Okonomiyaki Shop (13000240), Teddy Island (map 10071000): okonomiyaki shop (251).
pub const DARK_OKONOMIYAKI_SHOP: EventDef =
    event_def(13000240, "Script.M10071000.S13000240", EventKind::Npc, dark_okonomiyaki_shop);

fn dark_okonomiyaki_shop(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "This is the ultimate okonomiyaki$R;passed down through my clan!$R;$RConsider yourself honored$R;to be able to taste it!$R;$P...So, how about it,$R;would you like some okonomiyaki?$R;",
            "Shady Okonomiyaki Stand",
        )?;
        ctx.open_shop_buy(251).await
    })
}

/// Dark Takoyaki Shop (13000243), Teddy Island (map 10071000): takoyaki shop (254).
pub const DARK_TAKOYAKI_SHOP: EventDef =
    event_def(13000243, "Script.M10071000.S13000243", EventKind::Npc, dark_takoyaki_shop);

fn dark_takoyaki_shop(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "Welcome, welcome!$R;There's no octopus inside, but it's still takoyaki!$R;Just kidding! It's the real deal, I promise!$R;",
            "Shady Takoyaki Stand",
        )?;
        ctx.open_shop_buy(254).await
    })
}

/// Digikeler (11000977), Teddy Island (map 10071000): small talk.
pub const DIGIKELER: EventDef = event_def(11000977, "Script.M10071000.S11000977", EventKind::Npc, digikeler);

fn digikeler(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "Daisy?$R;$PCan't sell them right now~$R;Just looking around~$R;La la la la~~!$R;",
            "Diki Keller",
        )
    })
}

/// Downtown Excellent Auntie (11001243), Teddy Island (map 10071000): no dialog.
pub const DOWNTOWN_EXCELLENT_AUNTIE: EventDef =
    event_def(11001243, "Script.M10071000.S11001243", EventKind::Npc, silent);

/// Dr. Quark (18000170), Teddy Island (map 10071000): no dialog.
pub const DR_QUARK: EventDef = event_def(18000170, "Script.M10071000.S18000170", EventKind::Npc, silent);

/// Dreamer (18000168), Teddy Island (map 10071000): no dialog.
pub const DREAMER: EventDef = event_def(18000168, "Script.M10071000.S18000168", EventKind::Npc, silent);

/// Ebony (11001203), Teddy Island (map 10071000): Imp Gabri talks about Teddy's clothes.
pub const EBONY: EventDef = event_def(11001203, "Script.M10071000.S11001203", EventKind::Npc, ebony);

fn ebony(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(
            11000722,
            131,
            "The clothes this little fellow is wearing,$R;were taken from 'Teddy'!$R;",
            "Imp Gabri",
        )?;
        ctx.show_effect_on(10005, 4516)
    })
}

// ---- Event puppets ------------------------------------------------------------------------------------------------

/// What one event puppet says and turns the PC into.
struct Puppet {
    hello: &'static str,
    greeted: Tinyis_Land_01,
    intro: &'static str,
    ask: &'static str,
    marionette: u32,
}

/// Greets the PC (the long intro only once, marked by `greeted`) and offers the transformation.
async fn puppet(ctx: &mut ScriptCtx, p: &Puppet) -> ScriptResult {
    ctx.say(131, p.hello)?;
    if !ctx.pc_mut(|pc| pc.c_mask.test_flag(p.greeted))? {
        ctx.say(131, p.intro)?;
        ctx.pc_mut(|pc| pc.c_mask.set_flag(p.greeted, true))?;
    }
    ctx.say(131, p.ask)?;
    if ctx.select("What to do?", "", &["I want to transform", "Give up"]).await? == 1 {
        transform(ctx, p.marionette)?;
    }
    Ok(())
}

const CIRCUIT_MACHINE: Puppet = Puppet {
    hello: "Beep beep$R;I'm Marionette Circuit Machine$R;",
    greeted: Tinyis_Land_01::GreetedPuppetTai,
    intro: "I'm made of machinery,$Ra marionette with divine wind power$R;$PBecome me,$Ryou can use the 'Thunder Strike' skill,$Rcreating an anti-static barrier around you.$R;$PAlso, during transformation 'HP' recovers naturally$R;$RAnd in water or vacuum, no changes occur$R;",
    ask: "How is it? Want to try becoming a beep-$Rbeep me?$R;",
    marionette: 10030001,
};

/// Event Puppet Circuit Machine (11000733), Teddy Island (map 10071000): offers the Circuit Machine marionette.
pub const EVENT_PUPPET_CIRCUIT_MACHINE: EventDef =
    event_def(11000733, "Script.M10071000.S11000733", EventKind::Npc, event_puppet_circuit_machine);

fn event_puppet_circuit_machine(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(puppet(ctx, &CIRCUIT_MACHINE))
}

const HUMURA: Puppet = Puppet {
    hello: "I'm Marionette Flame Phoenix$R;$RKing of fire spirits$R;",
    greeted: Tinyis_Land_01::GreetedPuppetHumra,
    intro: "I'm made of fire,$Ra marionette with the power of flame$R;$PBecome me,$Ryou can use the 'Vortex' skill,$Rburning the surroundings with fire$R;$PAlso, during transformation 'HP' recovers naturally$R;$RIn hot places, your stamina won't decrease either$R;",
    ask: "How is it? Want to try becoming me?$R;",
    marionette: 10021700,
};

/// Event Puppet Humura (11000732), Teddy Island (map 10071000): offers the Humura marionette.
pub const EVENT_PUPPET_HUMURA: EventDef =
    event_def(11000732, "Script.M10071000.S11000732", EventKind::Npc, event_puppet_humura);

fn event_puppet_humura(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(puppet(ctx, &HUMURA))
}

const MANDRAKE: Puppet = Puppet {
    hello: "Hello$R;I'm Marionette Mandrake$R;",
    greeted: Tinyis_Land_01::GreetedPuppetMandragora,
    intro: "My body is made of plants,$RI'm a marionette with the power of earth$R;$PBecome me$Rand you can use the 'Scream' skill,$Rcausing confusion to monsters around.$R;$PAlso, during transformation 'MP' recovers naturally$R;",
    ask: "How is it?$RWant to try becoming me?$R;",
    marionette: 10019200,
};

/// Event Puppet Mandrake (11000731), Teddy Island (map 10071000): offers the Mandrake marionette.
pub const EVENT_PUPPET_MANDRAKE: EventDef =
    event_def(11000731, "Script.M10071000.S11000731", EventKind::Npc, event_puppet_mandrake);

fn event_puppet_mandrake(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(puppet(ctx, &MANDRAKE))
}

const PINO: Puppet = Puppet {
    hello: "Hello$R;I'm Marionette Pino$R;",
    greeted: Tinyis_Land_01::GreetedPuppetPino,
    intro: "My body is plant-like,$Ra marionette with the power of earth$R;$PBecome me,$Ryou can use the 'Climbing Vine' skill,$Rmaking nearby monsters$Runable to move$R;$PAlso, during transformation,$R'MP' recovers automatically$R;",
    ask: "How is it? Want to become like me?$R;",
    marionette: 10027000,
};

/// Event Puppet Pino (11000740), Teddy Island (map 10071000): offers the Pino marionette.
pub const EVENT_PUPPET_PINO: EventDef =
    event_def(11000740, "Script.M10071000.S11000740", EventKind::Npc, event_puppet_pino);

fn event_puppet_pino(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(puppet(ctx, &PINO))
}

// ---- Fallen Tiny (13000236) ---------------------------------------------------------------------------------------

const FALLEN_TINY_NAME: &str = "Fallen Tiny";

/// Fallen Tiny (13000236), Teddy Island (map 10071000): fireworks story step; marks the Teddy talk after the first
/// talk.
pub const FALLEN_TINY: EventDef = event_def(13000236, "Script.M10071000.S13000236", EventKind::Npc, fallen_tiny);

fn fallen_tiny(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (second, first) = ctx.pc_mut(|pc| {
            (pc.c_mask.test_flag(Hanabi1::SecondTalkDone), pc.c_mask.test_flag(Hanabi1::FirstTalkDone))
        })?;
        if second {
            return ctx.say_t(
                363,
                "The skinks...$R;Ugh... I feel sick...$R;$PCome to think of it, that girl$R;said she wanted lots of$R;fireworks...$R;$RI wonder if she'll use them for pranks...$R;",
                FALLEN_TINY_NAME,
            );
        }
        ctx.say_t(363, "T-tricked... deceived... *thud*!$R;", FALLEN_TINY_NAME)?;
        if first {
            ctx.say_npc_t(0, 363, "No response.$R;There seems to be some complicated situation.$R;", " ")?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Hanabi1::WishLanternLit, true))?;
        }
        Ok(())
    })
}

/// Geir (12001121), Teddy Island (map 10071000): no dialog.
pub const GEIR: EventDef = event_def(12001121, "Script.M10071000.S12001121", EventKind::Npc, silent);

pub static EVENTS: &[EventDef] = &[
    S18000167,
    ANNIVERSARY_MONUMENT,
    AD_DEBODHI,
    AGOPOLIS_TEDDY,
    ANNIVERSARY_SPIRIT,
    BABY,
    BROKEN_CIRCUIT_MACHINE,
    BUSINESS_SAVVY_TEDDY,
    CAFE_CLERK,
    CELEBRITY_IMPERSONATOR_CLONE,
    COSPLAY_LOVING_GIRL,
    CRAWLER_KELIO,
    DARK_OKONOMIYAKI_SHOP,
    DARK_TAKOYAKI_SHOP,
    DIGIKELER,
    DOWNTOWN_EXCELLENT_AUNTIE,
    DR_QUARK,
    DREAMER,
    EBONY,
    EVENT_PUPPET_CIRCUIT_MACHINE,
    EVENT_PUPPET_HUMURA,
    EVENT_PUPPET_MANDRAKE,
    EVENT_PUPPET_PINO,
    FALLEN_TINY,
    GEIR,
];
