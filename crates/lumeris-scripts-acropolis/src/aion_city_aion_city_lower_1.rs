//! Iron City lower floor: the appraisal shop, the tavern, the jewelry shop, a residence and the lower-floor NPCs.

use futures::future::BoxFuture;
use lumeris_db::global::PcGender;
use lumeris_db::item::EquipSlot;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, QuestTexts, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::{AYEFlags, FGarden, Job2X_01, Job2X_02, Lv85Clothes, World_01};

// ---- Iron City Appraisal Shop: Appraiser (11000275) ------------------------------------------------------------

/// Appraiser (11000275), Iron City Appraisal Shop (map 30011004): first-talk introduction, then item appraisal.
pub const APPRAISER: EventDef = event_def(
    11000275,
    "Script.M30011004.S11000275",
    EventKind::Npc,
    appraiser,
);

fn appraiser(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let talked = ctx.pc_mut(|pc| pc.c_mask.test_flag(World_01::TalkedToAppraiser))?;
        if !talked {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(World_01::TalkedToAppraiser, true))?;
            return ctx.say_t(131, "Hello! I am the 'Appraiser'.$R;$RThere's a saying: an old horse knows the way.$R;$PI use my long life experience$R;to 'Appraise' unidentified items.$R;$PWhen you find unidentified items,$R;bring them to me.$R;", "Appraiser");
        }
        ctx.identify().await
    })
}

// ---- Iron City Appraisal Shop: Item Refiner (11000274) ---------------------------------------------------------

/// Item Refiner (11000274), Iron City Appraisal Shop (map 30011004): hair tonic tutorial, treasure boxes, synthesis
/// and the repair toolbox shop.
pub const ITEM_REFINER: EventDef = event_def(
    11000274,
    "Script.M30011004.S11000274",
    EventKind::Npc,
    item_refiner,
);

const REFINER: &str = "Item Refiner";

fn item_refiner(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (tonic_done, talked, level) = ctx.pc_mut(|pc| {
            (
                pc.c_mask.test_flag(World_01::HairTonicQuestDone),
                pc.c_mask.test_flag(World_01::TalkedToItemRefiner),
                pc.level(),
            )
        })?;
        if !tonic_done {
            return hair_tonic_quest(ctx).await;
        }
        if !talked {
            return refiner_first_talk(ctx).await;
        }
        let free = if level < 16 { "free" } else { "100 gold" };
        let box_opt = format!("Open Treasure Box ({free})");
        let opts = [
            box_opt.as_str(),
            "Refine Item",
            "Medicine Synthesis",
            "Wood Processing",
            "Buy Repair Toolbox",
            "Cancel",
        ];
        match ctx.select("What to do?", "", &opts).await? {
            1 => {
                // security: the price follows the level after the menu, so a level-up while it is open is charged.
                let paid = ctx.pc_mut(|pc| {
                    let money = if pc.level() < 16 { 0 } else { 100 };
                    if pc.gold() < money {
                        return false;
                    }
                    pc.set_gold(pc.gold() - money);
                    true
                })?;
                if paid {
                    ctx.open_treasure_box().await
                } else {
                    ctx.say(131, "Not enough funds!$R;")
                }
            }
            2 => ctx.synthese(2009, 4, false).await,
            3 => ctx.synthese(2022, 5, false).await,
            4 => ctx.synthese(2020, 3, false).await,
            5 => ctx.open_shop_buy(6).await,
            _ => Ok(()),
        }
    })
}

/// The Item Refiner introduces himself and answers questions until "Nothing to ask".
async fn refiner_first_talk(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(World_01::TalkedToItemRefiner, true))?;
    ctx.say_t(131, "I am the 'Item Refiner'$R;dispatched by the 'Guild Council'$R;of 'Acropolis'.$R;$PI'm responsible for handling the 'Refinement' and 'Synthesis' of items,$R;and besides that,$R;also opening 'Treasure Boxes'.$R;$RIf there's a 'Treasure Box' that won't open,$R;bring it to me!$R;", REFINER)?;
    let opts = [
        "What is 'Refinement'?",
        "What is 'Synthesis'?",
        "How to request 'Refinement' and 'Synthesis'",
        "What is a 'Treasure Box'?",
        "Nothing to ask",
    ];
    let mut selection = ctx.select("Anything you'd like to ask?", "", &opts).await?;
    while selection != 5 {
        match selection {
            1 => ctx.say_t(131, "'Refinement'$R;is the process of removing impurities from items,$R;turning them into more useful materials.$R;$PIf you are a 'Production-class job',$R;one day,$R;you'll be able to do this yourself.$R;$PIn addition,$R;it also has the effect of reducing 'weight' and 'volume',$R;so when you want to transport items,$R;learning 'Refinement' will be quite handy!$R;", REFINER)?,
            2 => ctx.say_t(131, "'Synthesis'$R;means using 2 or more items$R;to create a new item.$R;$RWhat I'm in charge of is$R;'Medicine Synthesis' and 'Wood Processing'.$R;$P'Medicine Synthesis' is mixing medicinal$R;powders and liquids together$R;to create medicines with better effects.$R;$R'Wood Processing' is the method of$R;processing wood materials into other shaped parts.$R;$PIf you are a 'Production-class job',$R;by using different skills,$R;you can perform different syntheses,$R;and complete it yourself.$R;", REFINER)?,
            3 => ctx.say_t(131, "The way to request is simple!$R;$RWith the materials in hand,$R;just talk to me.$R;$PWith the materials you carry,$R;I'll tell you the recipes you can$R;'Refine' or 'Synthesize'.$R;$RThen decide what and how many to make,$R;and press 'OK'.$R;$PWhen items are insufficient,$R;I'll tell you what's missing.$R;$RUse that as a reference!$R;$P'Refinement' and 'Synthesis'$R;may both fail.$R;$RTo prevent failure,$R;preparing extra materials$R;will give you peace of mind.$R;", REFINER)?,
            4 => ctx.say_t(131, "A 'Treasure Box'$R;is a box found in fields or dungeons,$R;containing items.$R;$PVarious items are inside,$R;but unless opened,$R;no one knows what's inside.$R;$RAh! You can also sell them unopened!$R;$PThere are three types of 'Treasure Boxes':$R;'Wooden Box', 'Treasure Chest', 'Container'.$R;$REspecially the 'Container',$R;which is a product of the Mechanical Era.$R;$RInside are valuable items called 'Excavated Goods'!$R;$POpening 1 'Treasure Box' costs 100 gold,$R;but there's a special bonus for beginners!$R;$RAll free up to LV16,$R;so feel free to bring them in!$R;", REFINER)?,
            _ => {}
        }
        selection = ctx.select("Anything you'd like to ask?", "", &opts).await?;
    }
    Ok(())
}

/// The beginner hair tonic tutorial: hands out the three ingredients once and offers the medicine synthesis.
async fn hair_tonic_quest(ctx: &mut ScriptCtx) -> ScriptResult {
    let started = ctx.pc_mut(|pc| pc.c_mask.test_flag(World_01::HairTonicQuestStarted))?;
    if started {
        ctx.pc_mut(|pc| pc.c_mask.set_flag(World_01::HairTonicQuestDone, true))?;
        return ctx.say_t(131, "All done, want to take a look?$R;$RBy synthesizing this way,$R;you can make interesting things.$R;$RGo experience various syntheses yourself!$R;", REFINER);
    }
    ctx.say_t(131, "Hello, I am the Item Refiner.$R;$RWe currently have a giveaway event$R;for beginners that hands out items.$R;$PWould you like to try a synthesis?$R;", REFINER)?;
    match ctx
        .select("What will you do?", "", &["Try it", "Don't"])
        .await?
    {
        1 => {
            if !(ctx.check_inventory(10000604, 1)?
                && ctx.check_inventory(10001905, 1)?
                && ctx.check_inventory(10035400, 1)?)
            {
                return ctx.say_t(131, "Hmm?$R;$RI cannot give you the items!$R;Reduce what you're carrying and come back!$R;", REFINER);
            }
            // security: the started flag is read again after the menu, so a second run that waited in the same menu
            // gives nothing
            if ctx.pc_mut(|pc| pc.c_mask.test_flag(World_01::HairTonicQuestStarted))? {
                return Ok(());
            }
            ctx.play_sound(2040, false, 100, 50)?;
            // gift: the tutorial ingredients, once, guarded by `HairTonicQuestStarted` set below in the same segment
            ctx.give_item(10000604, 1, 0, 0)?;
            // gift: the tutorial ingredients, once, guarded by `HairTonicQuestStarted`
            ctx.give_item(10001905, 1, 0, 0)?;
            // gift: the tutorial ingredients, once, guarded by `HairTonicQuestStarted`
            ctx.give_item(10035400, 1, 0, 0)?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(World_01::HairTonicQuestStarted, true))?;
            ctx.say_npc_t(
                0,
                65535,
                "Obtained 'Honey',$R;'Bark Essence',$R;'Resurrection Potion'!$R;",
                " ",
            )?;
            ctx.say_t(131, "What we'll make this time is$R;a mysterious potion that makes hair grow rapidly,$R;'Hair Tonic'.$R;$PThe well-moisturizing 'Honey'$R;dropped by Killer Bees!$R;$RGrowing on small trees,$R;the 'Bark Essence' that makes hair$R;soft and shiny!$R;$PAnd the 'Resurrection Potion'$R;that revives dead hair follicles!$R;$PUse the 'Medicine Synthesis' skill$R;with these items, give it a try?$R;", REFINER)?;
            match ctx
                .select("What will you do?", "", &["Try it", "Just take the items"])
                .await?
            {
                1 => ctx.synthese(2022, 5, false).await,
                2 => {
                    ctx.pc_mut(|pc| {
                        pc.c_mask.set_flag(World_01::HairTonicQuestDone, true);
                        // intentional: fame 0 wraps and `set_fame` turns it back into 0
                        pc.set_fame(pc.fame().wrapping_sub(1));
                    })?;
                    ctx.say_t(131, "How cruel...QAQ!$R;", REFINER)
                }
                _ => Ok(()),
            }
        }
        2 => ctx.pc_mut(|pc| pc.c_mask.set_flag(World_01::HairTonicQuestDone, true)),
        _ => Ok(()),
    }
}

// ---- Iron City Tavern: Cafe Clerk (11000271), Old Man Feng (11000591) ------------------------------------------

/// Cafe Clerk (11000271), Iron City Tavern (map 30010004): shop and quest counter.
pub const CAFE_CLERK: EventDef = EventDef {
    texts: QuestTexts {
        not_enough_quest_point: "Come take a look.$R;$RThere's nothing to help with right now$R;Why not go on an adventure first?$R;",
        least_quest_point: 1,
        quest_failed: "...$PYou failed?$R;$RThat must be hard$R;I don't know what to say$R;$PThere's nothing for it this time$R;Make sure you succeed next time! Got it?$R;",
        already_has_quest: "Is the quest going well?$R;",
        got_normal_quest: "Then I'm counting on you$R;$RWhen the quest is over$R;come tell me$R;",
        got_transport_quest: "Did you collect them all?$R;",
        quest_completed: "Good work.$R;$RThe quest succeeded,$R collect your reward.$R;",
        transport: "Oh... did you bring them all?;",
        quest_canceled: "I thought if it was you$R;you'd manage it...$R;",
        quest_too_easy: "This might be too easy for you.$R;$RIs that all right?$R;",
        quest_too_hard: "This might be too difficult for you...$R;Is that all right?$R;",
        ..QuestTexts::DEFAULT
    },
    ..event_def(
        11000271,
        "Script.M30010004.S11000271",
        EventKind::Npc,
        cafe_clerk,
    )
};

fn cafe_clerk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx
            .select(
                "Welcome to Tavern No. 2!",
                "",
                &["Buy", "Sell", "Quest Counter", "Do Nothing"],
            )
            .await?
        {
            1 => {
                ctx.open_shop_buy(4).await?;
                ctx.say(111, "Come back again!$R;")
            }
            2 => {
                ctx.open_shop_sell(4).await?;
                ctx.say(111, "Come back again!$R;")
            }
            3 => ctx.handle_quest(6).await,
            4 => ctx.say(111, "Come back again!$R;"),
            _ => Ok(()),
        }
    })
}

/// Old Man Feng (11000591), Iron City Tavern (map 30010004): party quests and the Sword Master / Paladin
/// certificate errand.
pub const OLD_MAN_FENG: EventDef = EventDef {
    texts: QuestTexts {
        already_has_quest: "Is the quest going well?$R;",
        got_normal_quest: "Then I'm counting on you$R;$RWhen the quest is done, come find me again;",
        quest_completed: "Good work$R;$RThe quest succeeded$R Come, collect your reward!;",
        quest_canceled: "Hmm... I believed if it was you, you could do it$R;I was looking forward to it...;",
        quest_failed: "You failed$R;Is that the limit of your ability?$R;",
        least_quest_point: 1,
        not_enough_quest_point: "Hmm...$R;$RThere's nothing in particular to ask of you right now$R;Why not go adventure some more?$R;",
        quest_too_easy: "Hmm... but for you$R;this might be too easy a job$R;$RIs that all right?$R;",
        ..QuestTexts::DEFAULT
    },
    ..event_def(
        11000591,
        "Script.M30010004.S11000591",
        EventKind::Npc,
        old_man_feng,
    )
};

const PARTY_QUESTS: &str = "My quests$R;are designed for parties$R;$RIf someone in the party$R;has the same quest$R;you can share monster kill counts$R;";
const CERTIFICATE_DELAY: &str = "$PI'll write you a certificate$R;wait a moment...$R;$P...$R;$P...$R;$POh, I forgot!$R;Before I give you the certificate$R;you need to give me a report$R;please confirm$R;$PI'll give you a quest$R;could you say it again?$R;";

fn old_man_feng(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(10020600)? >= 1 {
            return ctx.say(
                131,
                "Take the certificate$R;and return to Acropolis$R;$RGood work$R;",
            );
        }
        let c = ctx.pc_mut(|pc| pc.c_mask.clone())?;
        if c.test_flag(Job2X_01::JobChangeDone) || c.test_flag(Job2X_02::JobChangeDone) {
            ctx.say(131, "What?$R;You want one of my quests?$R;")?;
            ctx.say(131, PARTY_QUESTS)?;
            ctx.select("What will you do?", "", &["Quest", "Do Nothing"])
                .await?;
            return Ok(());
        }
        if c.test_flag(Job2X_01::GaveBlackVinegar) || c.test_flag(Job2X_02::GaveIceCans) {
            ctx.say(131, PARTY_QUESTS)?;
            if ctx
                .select("What will you do?", "", &["Quest", "Do Nothing"])
                .await?
                == 1
            {
                return ctx.handle_quest(23).await;
            }
            return Ok(());
        }
        if c.test_flag(Job2X_01::CollectingBlackVinegar) {
            if ctx.count_item(10033910)? >= 1 {
                ctx.take_item(10033910, 1)?;
                ctx.say(
                    131,
                    &format!(
                        "Hehe, you brought it?$R;Now I can put it to good use$R;{CERTIFICATE_DELAY}"
                    ),
                )?;
                return ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_01::GaveBlackVinegar, true));
            }
            return ctx.say(131, "Is the 'Black Vinegar' not ready yet?$R;");
        }
        if c.test_flag(Job2X_02::CollectingIceCans) {
            if ctx.count_item(10033904)? >= 1 {
                ctx.take_item(10033904, 1)?;
                ctx.say(
                    131,
                    &format!("You brought it?$R;Things are easier now$R;{CERTIFICATE_DELAY}"),
                )?;
                return ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_02::GaveIceCans, true));
            }
            return ctx.say(131, "Is the 'Ice Can' not ready yet?$R;");
        }
        if c.test_flag(Job2X_01::JobChangeStarted) {
            ctx.say(
                131,
                "Hehe,$R;you want to get a certificate from me$R;to become a 'Sword Master'?$R;",
            )?;
            let opts = [
                "What is a Sword Master?",
                "Yes, I want to become a Sword Master",
                "No",
            ];
            return match ctx.select("Become a Sword Master?", "", &opts).await? {
                1 => ctx.say(131, "'Sword Master' is more offensive than Swordsman$R;a class that masters weapons through practice$R;If you change to 'Sword Master'$R;your accumulated job level$R;as a Swordsman will reset to 1$R;Think it over carefully$R;"),
                2 => {
                    ctx.say(131, "Bring 'Black Vinegar' first$R;otherwise my hands shake too much to write a certificate$R;$RWell then, I'm counting on you$R;")?;
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_01::CollectingBlackVinegar, true))
                }
                3 => ctx.say(131, "I see?$R;"),
                _ => Ok(()),
            };
        }
        if c.test_flag(Job2X_02::JobChangeStarted) {
            ctx.say(
                131,
                "Hehe!$R;You want to get a certificate from me$R;to become a 'Paladin'?$R;",
            )?;
            let opts = [
                "What is a Paladin?",
                "Yes, I want to become a Paladin",
                "No",
            ];
            return match ctx.select("Become a Paladin?", "", &opts).await? {
                1 => ctx.say(131, "'Paladin' has much stronger defense than Knight.$R;An exceptional class that protects our army.$R;If you change to 'Paladin'$R;your accumulated job level$R;as a Knight will reset to 1$R;Think it over carefully$R;"),
                2 => {
                    ctx.say(131, "Then bring me an 'Ice Can', would you?$R;Otherwise it's too hot to write a certificate$R;$RWell then, I'm counting on you$R;")?;
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_02::CollectingIceCans, true))
                }
                3 => ctx.say(131, "...$R;"),
                _ => Ok(()),
            };
        }
        ctx.say(131, "This is still the best$R;Hehe$R;")
    })
}

// ---- Iron City Jewelry Shop: Gem Merchant (11000280) -----------------------------------------------------------

/// Gem Merchant (11000280), Iron City Jewelry Shop (map 30021002): buy and sell shop 99.
pub const GEM_MERCHANT: EventDef = event_def(
    11000280,
    "Script.M30021002.S11000280",
    EventKind::Npc,
    gem_merchant,
);

fn gem_merchant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx
            .select("What would you like?", "", &["Buy", "Sell", "Do Nothing"])
            .await?
        {
            1 => ctx.open_shop_buy(99).await?,
            2 => ctx.open_shop_sell(99).await?,
            _ => {}
        }
        ctx.say(131, "Come back next time!$R;")
    })
}

// ---- Iron City Residence: Arus's Lover (11000282) --------------------------------------------------------------

/// The cursed LV85 armors whose curse Arus's Lover breaks.
pub const CURSED_ARMORS: [u32; 24] = [
    60002951, 60101351, 60101451, 60101551, 60101651, 60101751, 60101851, 60101951, 60102051,
    60102151, 60102251, 60102351, 60102451, 60102551, 60102651, 60102751, 60102851, 60102951,
    60103051, 60103151, 60103251, 60103351, 60103451, 60103551,
];

/// Arus's Lover (11000282), Iron City Residence (map 30071000): LV85 armor curse quest; sends a PC with a +5 cursed
/// armor equipped into the curse-breaking instance.
pub const ARUS_LOVER: EventDef = event_def(
    11000282,
    "Script.M30071000.S11000282",
    EventKind::Npc,
    arus_lover,
);

const LOVER: &str = "Arus's Lover";

fn arus_lover(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (arus, lover) = ctx.pc_mut(|pc| {
            (
                pc.c_mask.test_flag(Lv85Clothes::TalkedToArus),
                pc.c_mask.test_flag(Lv85Clothes::TalkedToArusLover),
            )
        })?;
        if arus && !lover {
            let mut cursed = false;
            for id in CURSED_ARMORS {
                if ctx.count_item(id)? > 0 {
                    cursed = true;
                    break;
                }
            }
            if cursed {
                ctx.pc_mut(|pc| pc.c_mask.set_flag(Lv85Clothes::TalkedToArusLover, true))?;
                ctx.say_t(131, "Oh, you want me to break the curse?$R;$ROf course I can$R;but who told you about me?$R;$PArus!?$R;$RHonestly, that guy$R;knows how to break the curse himself$R;what a careless fool!$R;$PSorry to make you come$R;all the way to Iron South.$R;$RAlright, I'll break the curse for you.$R;$PThe curse comes from undead body fluid.$R;$RWhen undead body fluid sticks to gear$R;abilities drop dramatically.$R;$PWiping it off would do it$R;but the solvent is so strong$R;that wiping it off normally$R;destroys the armor along with it.$R;$PSo first, you need to use$R;'Equipment Refine' to boost$R;the armor's own strength.$R;$RYes, if it's been refined 5 times$R;I think I can break the curse.$R;$PEquipment refining is done at the$R;Great Tatara Forge in this town$R;so go to the Great Tatara Forge first.$R;", LOVER)?;
            }
        }
        let (lover, lifted, done) = ctx.pc_mut(|pc| {
            let c = &pc.c_mask;
            (
                c.test_flag(Lv85Clothes::TalkedToArusLover),
                c.test_flag(Lv85Clothes::CurseLifted),
                c.test_flag(Lv85Clothes::QuestDone),
            )
        })?;
        if !lover {
            return ctx.say(131, "My boyfriend went to Acropolis,$R;I wonder if he'll go around flirting with other girls.$R;");
        }
        if lifted && !done {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Lv85Clothes::QuestDone, true))?;
            return ctx.say_t(131, "You were cursed but...$R;that armor is really fine work.$R;$RI'm sure some renowned blacksmith$R;made it with great care.$R;$PBut Arus too$R;makes things just as good.$R;$RHe's still an apprentice now$R;but someday for sure$R;he'll grow up and come back$R;to Iron South. I believe that.$R;$PHehe.$R;$RNext time you see Arus$R;could you tell him the curse is broken?$R;", LOVER);
        }
        ctx.say_t(
            131,
            "Hello.$R;Is there anything I can do for you?$R;",
            LOVER,
        )?;
        if ctx
            .select(
                "What would you like?",
                "",
                &["Nothing", "Break the armor's curse"],
            )
            .await?
            != 2
        {
            return Ok(());
        }
        let ready = ctx.pc_mut(|pc| {
            pc.inventory
                .equipment(EquipSlot::UpperBody)
                .is_some_and(|i| i.refine == 5 && CURSED_ARMORS.contains(&i.id))
        })?;
        if !ready {
            return ctx.say_t(
                131,
                "Then please equip the armor$R;you want the curse broken on.$R;",
                LOVER,
            );
        }
        ctx.say_t(131, "Yes, this is nicely refined.$R;This will work fine.$R;Let's get to work removing$R;the undead body fluid right away.$R;", LOVER)?;
        ctx.say_t(
            131,
            "Alright, I'll go prepare$R;so could you wait a moment?$R;",
            LOVER,
        )?;
        ctx.play_sound(4010, false, 100, 50)?;
        let map = lumeris_scripts::bases::renew_instance(ctx, "LV85_Clothes_Map", 50040000, 30071000, 5, 3)?;
        ctx.wait(990)?;
        ctx.warp(map as u32, 5, 3)
    })
}

// ---- Iron City Lower Floor (map 10066000) ----------------------------------------------------------------------

/// Aion City Guard (11000313), Iron City Lower Floor (map 10066000): turns ordinary people away.
pub const AION_CITY_GUARD: EventDef = event_def(
    11000313,
    "Script.M10066000.S11000313",
    EventKind::Npc,
    aion_city_guard,
);

fn aion_city_guard(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "No idlers allowed here$R;Ordinary people can't enter$R;If you want to come in, get permission from the Council and come back$R;")
    })
}

/// Aion Saus Mother (11000326), Iron City Lower Floor (map 10066000): reads the PC's fame and gives one skill point
/// once.
pub const AION_SAUS_MOTHER: EventDef = event_def(
    11000326,
    "Script.M10066000.S11000326",
    EventKind::Npc,
    aion_saus_mother,
);

fn aion_saus_mother(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(AYEFlags::TalkedToIronsausMother))? {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(AYEFlags::TalkedToIronsausMother, true))?;
            ctx.say(131, "Come over here$R;I am Iansaus's mother.$R;$RI can see the flickering of souls.$R;Such people are trustworthy.$R;And the more so, the more famous they become.$R;Often they receive quests$R;")?;
        }
        if ctx
            .select(
                "What is it?",
                "",
                &["Look at my soul's flicker", "Forget it"],
            )
            .await?
            != 1
        {
            return Ok(());
        }
        let (bonus_given, fame) = ctx.pc_mut(|pc| {
            (
                pc.c_mask.test_flag(AYEFlags::IronsausMotherSkillPoint),
                pc.fame(),
            )
        })?;
        if !bonus_given {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(AYEFlags::IronsausMotherSkillPoint, true))?;
            ctx.skill_point_bonus(0, 1)?;
            ctx.wait(2000)?;
            ctx.play_sound(3087, false, 100, 50)?;
            ctx.show_effect(4131)?;
            ctx.wait(2000)?;
            ctx.say(131, "Skill points up by one$R;")?;
            return ctx.say(131, "What was that bright light just now?$R;$P...$R;$RYour soul$R;possesses astonishing power.$R;It seems your power and my power$R;clashed and overflowed.$R;");
        }
        match fame {
            0 => ctx.say(131, "Right now there's no shine at all.$R;Still a no-name beginner adventurer.$R;"),
            1..=99 => ctx.say(131, "The light inside you is small$R;but like wisps of glow$R;shimmering in a spring$R;$RNot many,$R;but there are people who thank you.$R;"),
            100..=399 => ctx.say(131, "A warm and soft glow$R;surrounds you.$R;Hundreds of people thank you$R;they have great expectations of you$R;"),
            400..=999 => ctx.say(131, "A powerful radiance.$R;By now you've helped so many people.$R;You are the people's beacon of hope.$R;There will still be many in hardship$R who need your help$R;"),
            _ => ctx.say(131, "Who are you?$R;Your soul's shine is so beautiful.$R;The number of people who thank and respect you$R;is truly astonishing!$R;"),
        }
    })
}

/// Apprentice Adventurer Pall (11000384), Iron City Lower Floor (map 10066000): takes back the herb voucher for a
/// gift, a skill point or a massage, then sells armor; otherwise talks by level.
pub const APPRENTICE_ADVENTURER_PALL: EventDef = event_def(
    11000384,
    "Script.M10066000.S11000384",
    EventKind::Npc,
    apprentice_adventurer_pall,
);

const VOUCHER: u32 = 10048006;
const PALL_TREASURE: u32 = 10025210;
const MAMA: &str = "What should I do?$R;Mama isn't well.$R;$PThe medicine she needs$R;I already told the tavern,$R;but maybe because the reward is too small,$R;no one will take the quest.$R;$RIf mama dies$R;what will I do?$R;";

fn apprentice_adventurer_pall(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (first, second, talked, level, female, name) = ctx.pc_mut(|pc| {
            let c = &pc.c_mask;
            (
                c.test_flag(AYEFlags::ReturnedPaoerVoucherFirst),
                c.test_flag(AYEFlags::ReturnedPaoerVoucherSecond),
                c.test_flag(AYEFlags::TalkedToPaoer),
                pc.level(),
                pc.gender == PcGender::Female,
                pc.name.clone(),
            )
        })?;
        if ctx.count_item(VOUCHER)? >= 1 {
            if !first {
                ctx.say(
                    131,
                    "Ah, that's the ticket I made.$R;Thank you for bringing me the herbs.$R;",
                )?;
                if ctx.check_inventory(PALL_TREASURE, 1)?
                    // security: the voucher and the treasure trade in one step
                    && ctx.exchange(&[(VOUCHER, 1)], &[(PALL_TREASURE, 1)])?
                {
                    ctx.pc_mut(|pc| {
                        pc.c_mask
                            .set_flag(AYEFlags::ReturnedPaoerVoucherFirst, true)
                    })?;
                    return ctx.say(131, "I found this while playing outside.$R;Shiny and beautiful, isn't it?$R;$RIt's my treasure. Please accept it.$R;");
                }
                return ctx.say(
                    131,
                    "I have something nice for you$R;Organize your inventory and come back$R;",
                );
            }
            if !second {
                ctx.skill_point_bonus(0, 1)?;
                ctx.take_item(VOUCHER, 1)?;
                ctx.pc_mut(|pc| {
                    pc.c_mask
                        .set_flag(AYEFlags::ReturnedPaoerVoucherSecond, true)
                })?;
                ctx.say(131, "Ah, that's the ticket I made.$R;Thank you for bringing me the herbs.$R;$RHere's a thank-you gift for you.$R;")?;
                ctx.wait(2000)?;
                ctx.play_sound(3087, false, 100, 50)?;
                ctx.show_effect(4131)?;
                ctx.wait(2000)?;
                return ctx.say(131, "Skill points up by one$R;");
            }
            ctx.take_item(VOUCHER, 1)?;
            return ctx.say(131, "Ah, that's the ticket I made.$R;Thank you for bringing me the herbs.$R;Let me massage your shoulders.$R;$PPat pat pat pat!$R;Pat pat pat!$R;$RHow's that? Feels good, right?$R;");
        }
        if first {
            ctx.say(131, "Thank you for bringing me the herbs.$R;Mama is sure to get better.$R;$PThis is armor my mama made.$R;$RIt's really sturdy!$R;There's not much left, I'll sell it cheap.$R;")?;
            return match ctx
                .select(
                    "What kind do you want?",
                    "",
                    &["Boy's Clothes", "Girl's Clothes", "No thanks"],
                )
                .await?
            {
                1 => ctx.open_shop_buy(109).await,
                2 => ctx.open_shop_buy(110).await,
                _ => Ok(()),
            };
        }
        if level < 11 {
            return ctx.say(131, "I want to become an adventurer$R;$RWhat?$R;Are you an adventurer too?$R;You don't really look like one.$R;");
        }
        if level < 16 {
            return ctx.say(
                131,
                "Is adventuring fun?$R;I want to go adventuring like you too$R;",
            );
        }
        if level < 21 {
            return ctx.say(131, "Maybe you've seen my dad?$R;$RMy dad is an adventurer too.$R;If you've seen him, please tell me, okay?$R;");
        }
        if level < 26 {
            return ctx.say(131, "You look really strong.$R;How many monsters have you caught so far?$R;$RCan I be like you too?$R;");
        }
        if level < 31 {
            return ctx.say(
                131,
                &format!("You're...$R;{name}?$R;The tavern owner often talks about you$R;"),
            );
        }
        if level < 36 || !talked {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(AYEFlags::TalkedToPaoer, true))?;
            return if female {
                ctx.say(
                    131,
                    &format!("I want to be like you too$R;{name} sis!$R;Can I call you sis?$R;"),
                )
            } else {
                ctx.say(
                    131,
                    &format!("I want to be like you too$R;{name} bro$R;Can I call you brother?$R;"),
                )
            };
        }
        if level < 39 {
            return if female {
                ctx.say(
                    131,
                    &format!("{name} sis!$R;$ROne day$R;I'll be just like you, sis$R;"),
                )
            } else {
                ctx.say(
                    131,
                    &format!("{name} bro!$R;One day$R;I'll be just like you, brother$R;"),
                )
            };
        }
        if female {
            ctx.say(131, &format!("{name} sis!$R;{MAMA}"))
        } else {
            ctx.say(131, &format!("{name} bro...$R;{MAMA}"))
        }
    })
}

/// Bell (11000900), Iron City Lower Floor (map 10066000): asks for test subjects; the quest menu gives nothing.
pub const BELL: EventDef = EventDef {
    texts: QuestTexts {
        least_quest_point: 3,
        not_enough_quest_point: "I don't need test subjects right now,$R;come back next time$R;",
        quest_failed: "Failed?$R;$RTurns out you can't handle accidents$R;Saving your life$R is already a fortunate thing in misfortune$R;",
        quest_too_hard: "It's too much for your current strength.$R;Even if you don't take the quest$R;you can still go take a look as a party member$R;Want to go take a look?$R;",
        quest_too_easy: "You look very strong,$R;as long as you have courage$R;you shouldn't fall$R;",
        got_normal_quest: "There's a player limit here$R;up to 8 people can enter$R;$RIf party members take the same quest$R;they can share monster kill counts$R;$PIf you exceed the time limit$R;you'll automatically return here$R;so don't worry$R;",
        ..QuestTexts::DEFAULT
    },
    ..event_def(11000900, "Script.M10066000.S11000900", EventKind::Npc, bell)
};

fn bell(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(AYEFlags::TalkedToHibiki))? {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(AYEFlags::TalkedToHibiki, true))?;
            ctx.say(131, "I really am a genius$R;Being able to make something like this is amazing, right?$R;$ROh?$R;Just in time! You over there!$R;Want to be a test subject?$R;$PWhat experiment?$R;Just briefly going to$R;a virtual space experiment. Don't worry!$R;$RHow about it? Sounds fun, right?$R;")?;
        } else {
            ctx.say(
                131,
                "Heh heh, you're amazing$R;$RTest subjects are always welcome$R;",
            )?;
        }
        ctx.say(131, "How about it? Want to give it a try?$R;")?;
        ctx.select("What will you do?", "", &["Quest Counter", "Do Nothing"])
            .await?;
        Ok(())
    })
}

/// Biki (11000318), Iron City Lower Floor (map 10066000): one line of talk.
pub const BIKI: EventDef = event_def(11000318, "Script.M10066000.S11000318", EventKind::Npc, biki);

fn biki(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "Boo boo...$R;") })
}

/// Cisle (11000322), Iron City Lower Floor (map 10066000): one line of talk.
pub const CISLE: EventDef = event_def(
    11000322,
    "Script.M10066000.S11000322",
    EventKind::Npc,
    cisle,
);

fn cisle(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "One day, I will unify the whole world!$R;") })
}

/// Dark Merchant (11000803), Iron City Lower Floor (map 10066000): opens shop 159 once the PC has met the flying
/// garden craftsman and agreed.
pub const DARK_MERCHANT: EventDef = event_def(
    11000803,
    "Script.M10066000.S11000803",
    EventKind::Npc,
    dark_merchant,
);

fn dark_merchant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (open, craftsman) = ctx.pc_mut(|pc| {
            (
                pc.c_mask.test_flag(AYEFlags::DarkMerchantShopOpen),
                pc.a_mask.test_flag(FGarden::FirstTalkWithCraftsman),
            )
        })?;
        if open {
            return ctx.open_shop_buy(159).await;
        }
        if !craftsman {
            return ctx.say(135, "...$R;");
        }
        ctx.say(135, "...$R;$RInterested in the Flying Garden? Come on!$R;")?;
        match ctx
            .select("Interested in the Flying Garden?", "", &["Yes!", "No!"])
            .await?
        {
            1 => {
                ctx.pc_mut(|pc| pc.c_mask.set_flag(AYEFlags::DarkMerchantShopOpen, true))?;
                ctx.say_t(
                    135,
                    "Please take a look!$R;$RFair prices! No haggling$R;",
                    "Dark Merchant",
                )?;
                ctx.say_npc(0, 0, "This guy looks like he was beaten up badly$R;")?;
                ctx.open_shop_buy(159).await
            }
            2 => ctx.say(135, "Take care! Take care!$R;"),
            _ => Ok(()),
        }
    })
}

/// Dispatch Unit (11000321), Iron City Lower Floor (map 10066000): city guide that points the navigation arrow at
/// the shops and factories.
pub const DISPATCH_UNIT: EventDef = event_def(
    11000321,
    "Script.M10066000.S11000321",
    EventKind::Npc,
    dispatch_unit,
);

const GUIDE_OPTS: [&str; 8] = [
    "Weapon Shop",
    "Tavern",
    "Appraisal",
    "Shop",
    "Smithy",
    "Antique Shop",
    "Next Page",
    "Forget it",
];

fn dispatch_unit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.navigate_cancel()?;
        ctx.say(131, "We are the Reception and Dispatch Squad.$R;We have all the information about this city.$R;")?;
        let mut selection = ctx.select("Want an introduction?", "", &GUIDE_OPTS).await?;
        while selection != 8 {
            match selection {
                1 => {
                    return ctx.say(
                        131,
                        "The shop with the big entrance next door$R;is the weapon shop$R;",
                    );
                }
                2 => {
                    ctx.say(
                        131,
                        "Now introducing the tavern$R;$RFollow the arrow to reach the tavern$R;",
                    )?;
                    return ctx.navigate(135, 145);
                }
                3 => {
                    ctx.say(131, "Now introducing the appraisal shop$R;Follow the arrow to reach the appraisal shop$R;")?;
                    return ctx.navigate(139, 145);
                }
                4 => {
                    ctx.say(
                        131,
                        "Now introducing the shop$R;Follow the arrow to reach the shop$R;",
                    )?;
                    return ctx.navigate(121, 156);
                }
                5 => {
                    ctx.say(
                        131,
                        "Now introducing the smithy$R;Follow the arrow to reach the smithy$R;",
                    )?;
                    return ctx.navigate(135, 62);
                }
                6 => {
                    ctx.say(131, "Now introducing the antique shop$R;Follow the arrow to reach the antique shop$R;")?;
                    return ctx.navigate(139, 62);
                }
                7 => {
                    let opts = [
                        "Steel Factory",
                        "Great Factory",
                        "Southern Dungeon",
                        "Power Control Center",
                        "Back",
                    ];
                    match ctx.select("Want an introduction?", "", &opts).await? {
                        1 => {
                            ctx.say(131, "Now introducing the Steel Factory$R;There are two entrances, you can enter from either side$R;$RFollow the arrow to reach the Steel Factory$R;")?;
                            return ctx.navigate(155, 59);
                        }
                        2 => {
                            ctx.say(131, "Now introducing the Great Factory$R;There are two entrances, you can enter from either side$R;Follow the arrow to reach the Great Factory$R;")?;
                            return ctx.navigate(156, 148);
                        }
                        3 => {
                            ctx.say(131, "Now introducing the Southern Dungeon$R;There are two entrances, you can enter from either side$R;Follow the arrow to reach the Southern Dungeon$R;")?;
                            return ctx.navigate(200, 81);
                        }
                        4 => return ctx.say(
                            131,
                            "Sorry$R;Ordinary people$R;cannot enter the Power Control Center$R;",
                        ),
                        _ => {}
                    }
                    selection = ctx.select("Want an introduction?", "", &GUIDE_OPTS).await?;
                }
                // security: any other answer ends the guide instead of spinning in the loop without waiting
                _ => return Ok(()),
            }
        }
        Ok(())
    })
}

pub static EVENTS: &[EventDef] = &[
    APPRAISER,
    ITEM_REFINER,
    CAFE_CLERK,
    OLD_MAN_FENG,
    GEM_MERCHANT,
    ARUS_LOVER,
    AION_CITY_GUARD,
    AION_SAUS_MOTHER,
    APPRENTICE_ADVENTURER_PALL,
    BELL,
    BIKI,
    CISLE,
    DARK_MERCHANT,
    DISPATCH_UNIT,
];
