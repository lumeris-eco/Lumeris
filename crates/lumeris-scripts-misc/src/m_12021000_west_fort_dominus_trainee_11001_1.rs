//! West Fort (map 12021000): the Resistance trainees and their instructor, Doctor Stein, the fortune teller, the
//! junk shop, the merchants and the item refiner.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::World_01;

const GUNBAR: u32 = 11001622;
const DOMINUS: u32 = 11001623;
const MERCURY: u32 = 11001624;
const MORG: u32 = 11001625;
const GUNBAL: &str = "Instructor Gunbal";
const DOMINUS_T: &str = "Dominus Trainee";
const MERCURY_T: &str = "Mercury Trainee";
const MORG_T: &str = "Morg Trainee";

/// Dominus Trainee (11001623), West Fort (map 12021000): training small talk with the instructor.
pub const DOMINUS_TRAINEE: EventDef =
    event_def(11001623, "Script.M12021000.S11001623", EventKind::Npc, dominus_trainee);

fn dominus_trainee(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "......$R;$P............$R;$P................$R;$P(......sorry!$R;I'm in training right now and can't talk.)$R;$R(If I slack off, the instructor......)$R;", DOMINUS_T)?;
        ctx.say_npc_t(GUNBAR, 111, "(......glare.)$R;", GUNBAL)?;
        ctx.say_t(131, "(flinch!)$R;$R(......no, the sergeant$R;will yell at me.)$R;", DOMINUS_T)?;
        ctx.say_npc_t(GUNBAR, 434, "Hey there! What are you whispering about!!$R;$R......Is my training that$R;boring?......Mr. Dominus?$R;", GUNBAL)?;
        ctx.say_t(111, "Sir, no, sir!$R;", DOMINUS_T)
    })
}

/// Dr. Stein (11001609), West Fort (map 12021000): the story of his vanished nail.
pub const DR_STEIN: EventDef = event_def(11001609, "Script.M12021000.S11001609", EventKind::Npc, dr_stein);

fn dr_stein(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if lumeris_scripts_quests::main_story::hook(ctx).await? {
            return Ok(());
        }
        const STEIN: &str = "Doctor Stein";
        ctx.say_t(112, "......muttering......$R;", STEIN)?;
        if ctx.select("Th, that......", "", &["Ignore", "Try talking", "  "]).await? != 2 {
            return Ok(());
        }
        ctx.say_npc_t(0, 131, "Um, excuse me.$R;", " ")?;
        ctx.say_t(112, "......muttering......$R;", STEIN)?;
        ctx.say_npc_t(0, 131, "Excuse me~......, am I bothering you?$R;", " ")?;
        ctx.say_t(112, "......$R;$P......hm?$R;", STEIN)?;
        ctx.say_t(131, "...... what, what is it! It's you!$R;Wh, when did you start standing there!$R;$R......Don't tell me, you heard this old man's$R;muttering......?$R;", STEIN)?;
        if ctx.select("Is it bad if I heard the muttering?", "", &["Heard it", "Didn't hear"]).await? == 1 {
            ctx.say_t(131, "Hm......$R;Eavesdropping......!$R;$R......Well, since you've heard it anyway$R;let's listen to all of it! (grin)$R;", STEIN)?;
            ctx.say_t(131, "The nail mounted on this genius$R;Stein's head!$R;$RIt has high fashion and$R;practicality, just exactly like$R;myself!$R;$P......$R;$P......This nail$R;long ago, there was a strange incident.$R;Listen up.$R;$PThat day, this old man was wearing this nail,$R;doing the things I usually do.$R;I went to bed.$R;$PThat night, this old man had a dream.$R;A dream where unknown people$R;kept attaching this nail to their heads,$R;throwing it in the trash, attaching it again,$R;throwing it in the trash, on and on......$R;$PHaving had such a terrifying dream$R;I was hit with a tremendous shock$R;and woke up......$R;$RAt that moment!!$R;$PSuddenly worried about the nail on my head$R;I tried to touch the nail......$R;$R......it wasn't there!!$R;The nail that should have been on my head$R;was gone......!$R;$PI searched desperately.$R;But, no matter where I looked, I couldn't find it.$R;$RI was at a loss$R;and just as I was about to give up, that night$R;as if nothing had happened$R;this nail was placed$R;by my pillow......$R;$PIn the end, whose doing was it......$R;$RWell, on to the next invention......$R;$P......muttering......$R;", STEIN)?;
        }
        Ok(())
    })
}

const TOP_RANKER: &str =
    "You're a top WRP ranker, aren't you?$R;$PFor someone like you,$R;I have special items prepared.$R;";
const RANKER_OPTS: [&str; 7] = [
    "Shop (For top rankers)",
    "Shop",
    "Sell items",
    "Deposit money in the bank",
    "Withdraw money from the bank",
    "Use the warehouse (100 gold fee)",
    "Nothing",
];

/// The reputation reading offer; the answer is asked but nothing follows.
async fn reputation(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "Very well.$R;Let me divine your reputation......$R;$PHowever, this will cost you accordingly......$R;$R100 gold$R;you'll need to pay,$R;is that all right?$R;", "Fortune Teller")?;
    ctx.select("It costs 100 gold per session......?", "", &["I'll pass.", "Please!"]).await?;
    Ok(())
}

/// Fortune Telling Shop (11001586), West Fort (map 12021000): shop 280, shop 276 for the WRP top ten.
pub const FORTUNE_TELLING_SHOP: EventDef =
    event_def(11001586, "Script.M12021000.S11001586", EventKind::Npc, fortune_telling_shop);

fn fortune_telling_shop(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.wrp_ranking)? <= 10 {
            ctx.say_t(131, TOP_RANKER, "Merchant")?;
            match ctx.select("Anything I can do for you?", "", &RANKER_OPTS).await? {
                1 => ctx.open_shop_buy(276).await?,
                2 => ctx.open_shop_buy(280).await?,
                3 => ctx.open_shop_sell(280).await?,
                4 => reputation(ctx).await?,
                _ => {}
            }
            return ctx.say_t(131, "Hehehe...... satisfied?$R;Come again.$R;", "Fortune Teller");
        }
        let opts = ["Shop", "Sell items", "I want to know my reputation", "Nothing"];
        match ctx.select("Hehehe, can I help you with something?", "", &opts).await? {
            1 => ctx.open_shop_buy(280).await,
            2 => ctx.open_shop_sell(280).await,
            3 => reputation(ctx).await,
            _ => Ok(()),
        }
    })
}

/// Homeless Man (11001607), West Fort (map 12021000): small talk.
pub const HOMELESS_MAN: EventDef = event_def(11001607, "Script.M12021000.S11001607", EventKind::Npc, homeless_man);

fn homeless_man(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(135, "What? ......Come to laugh at me?$R;$RFrom that DEM attack,$R;I lost my house, my money, and my family$R;all at once......$R;$PFunny, isn't it.$R;Everything I'd built up until now$R;turned to ash in an instant.$R;$RHa ha ha!$R;", "Man Who Lost His Home")
    })
}

/// Instructor Gunbar (11001622), West Fort (map 12021000): the seiza demonstration.
pub const INSTRUCTOR_GUNBAR: EventDef =
    event_def(11001622, "Script.M12021000.S11001622", EventKind::Npc, instructor_gunbar);

fn instructor_gunbar(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if lumeris_scripts_quests::main_story::hook(ctx).await? {
            return Ok(());
        }
        ctx.say_t(131, "When you've broken something$R;important to a friend.$R;$RWhen you've broken the prized$R;bonsai of the old man next door.$R;$R......And, when your wife is roaring with anger.$R;$PThe special technique you can use in such situations is$R;seiza (formal sitting).$R;$PSeiza can also be used$R;on the battlefield.$R;$RIt makes enemies hesitate, gaining a momentary opening.$R;It seems heartless, but for survival$R;it's a very effective technique.$R;", GUNBAL)?;
        ctx.say_t(131, "In order to help you Pelulus$R;grow even a little through this training,$R;we will now begin seiza training!$R;$PThis time, as an exception, let me$R;show you the true essence of seiza!$R;$PWatch carefully, very carefully!$R;", GUNBAL)?;
        ctx.show_effect_on(GUNBAR, 5211)?;
        ctx.say_t(153, "Gunbal Style: Seiza!!$R;", GUNBAL)?;
        ctx.say_npc_t(DOMINUS, 131, "......Wo, wow, amazing.$R;$REven though I haven't done anything wrong,$R;I feel guilty......$R;", DOMINUS_T)?;
        ctx.say_npc_t(MORG, 131, "There's more to it......$R;$RDon't you feel it?$R;After doing seiza,$R;Sergeant Gunbal...... how should I say it$R;even seems lovable......$R;", MORG_T)?;
        ctx.say_t(131, "......Phew.$R;How was that, this is seiza.$R;$RAll of you, repeatedly$R;do seiza for me!$R;", GUNBAL)
    })
}

// ---- Item Refiner (11001601) ---------------------------------------------------------------------------------------

const REFINER: &str = "Item Refiner";

/// Item Refiner (11001601), West Fort (map 12021000): hair tonic tutorial, treasure boxes, synthesis and the repair
/// toolbox shop.
pub const ITEM_REFINER: EventDef = event_def(11001601, "Script.M12021000.S11001601", EventKind::Npc, item_refiner);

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
        let (free, money) = if level < 16 { ("free", 0) } else { ("100 gold", 100) };
        let box_opt = format!("Open Treasure Box ({free})");
        let opts =
            [box_opt.as_str(), "Refine Item", "Medicine Synthesis", "Wood Processing", "Buy Repair Toolbox", "Cancel"];
        match ctx.select("What to do?", "", &opts).await? {
            1 => {
                // security: the gold is read and taken in one step after the menu
                let paid = ctx.pc_mut(|pc| {
                    if pc.gold() < money {
                        return false;
                    }
                    pc.set_gold(pc.gold() - money);
                    true
                })?;
                if paid { ctx.open_treasure_box().await } else { ctx.say(131, "Not enough funds!$R;") }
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
    if ctx.pc_mut(|pc| pc.c_mask.test_flag(World_01::HairTonicQuestStarted))? {
        ctx.pc_mut(|pc| pc.c_mask.set_flag(World_01::HairTonicQuestDone, true))?;
        return ctx.say_t(131, "All done, want to take a look?$R;$RBy synthesizing this way,$R;you can make interesting things.$R;$RGo experience various syntheses yourself!$R;", REFINER);
    }
    ctx.say_t(131, "Hello, I am the Item Refiner.$R;$RWe currently have a giveaway event$R;for beginners that hands out items.$R;$PWould you like to try a synthesis?$R;", REFINER)?;
    match ctx.select("What will you do?", "", &["Try it", "Don't"]).await? {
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
            ctx.pc_mut(|pc| pc.c_mask.set_flag(World_01::HairTonicQuestStarted, true))?;
            ctx.play_sound(2040, false, 100, 50)?;
            // gift: the tutorial ingredients, once, guarded by `HairTonicQuestStarted` set above in this step
            ctx.give_item(10000604, 1, 0, 0)?;
            // gift: the tutorial ingredients, once, guarded by `HairTonicQuestStarted`
            ctx.give_item(10001905, 1, 0, 0)?;
            // gift: the tutorial ingredients, once, guarded by `HairTonicQuestStarted`
            ctx.give_item(10035400, 1, 0, 0)?;
            ctx.say_npc_t(0, 65535, "Obtained 'Honey',$R;'Bark Essence',$R;'Resurrection Potion'!$R;", " ")?;
            ctx.say_t(131, "What we'll make this time is$R;a mysterious potion that makes hair grow rapidly,$R;'Hair Tonic'.$R;$PThe well-moisturizing 'Honey'$R;dropped by Killer Bees!$R;$RGrowing on small trees,$R;the 'Bark Essence' that makes hair$R;soft and shiny!$R;$PAnd the 'Resurrection Potion'$R;that revives dead hair follicles!$R;$PUse the 'Medicine Synthesis' skill$R;with these items, give it a try?$R;", REFINER)?;
            match ctx.select("What will you do?", "", &["Try it", "Just take the items"]).await? {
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

/// Junk Shop (11001581), West Fort (map 12021000): shop 285, shop 272 for the WRP top ten.
pub const JUNK_SHOP: EventDef = event_def(11001581, "Script.M12021000.S11001581", EventKind::Npc, junk_shop);

fn junk_shop(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.wrp_ranking)? <= 10 {
            ctx.say_t(131, "Ranking achiever!$R;Come and take a look at these items too!$RThese are things that are$R;very hard to come by in these times.$R;", "Junk Shop")?;
            let opts =
                ["Buy (Ranking achievers only)", "Buy", "Sell", "Exchange 'Failed Synthesis Items'", "Do nothing"];
            match ctx.select("Come, take your time looking.", "", &opts).await? {
                1 => ctx.open_shop_buy(272).await?,
                2 => ctx.open_shop_buy(285).await?,
                3 => ctx.open_shop_sell(285).await?,
                _ => {}
            }
            return ctx.say_t(131, "How was that, in times of war$R;getting hold of these things is$R;very difficult.$R;$RPlease come visit again!$R;", "Junk Shop");
        }
        let opts = ["Buy", "Sell", "Exchange 'Failed Synthesis Items'", "Do nothing"];
        match ctx.select("Welcome! This is the Junk Shop!", "", &opts).await? {
            1 => ctx.open_shop_buy(285).await,
            2 => ctx.open_shop_sell(285).await,
            _ => Ok(()),
        }
    })
}

/// Mary (11001605), West Fort (map 12021000): small talk.
pub const MARY: EventDef = event_def(11001605, "Script.M12021000.S11001605", EventKind::Npc, mary);

fn mary(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(500, "Whimper~......$R;", "Merry")?;
        ctx.say_npc_t(0, 131, "Merry is staring at Nina$R;with a worried look.$R;", " ")
    })
}

/// The West Fort merchant menu: `shop` for everyone, `top_shop` for the WRP top ten, and the bank.
async fn merchant(ctx: &mut ScriptCtx, top_shop: u32, shop: u32) -> ScriptResult {
    if ctx.pc_mut(|pc| pc.wrp_ranking)? <= 10 {
        ctx.say_t(131, TOP_RANKER, "Merchant")?;
        return match ctx.select("Anything I can do for you?", "", &RANKER_OPTS).await? {
            1 => ctx.open_shop_buy(top_shop).await,
            2 => ctx.open_shop_buy(shop).await,
            3 => ctx.open_shop_sell(shop).await,
            4 => ctx.bank(true).await,
            5 => ctx.bank(false).await,
            _ => Ok(()),
        };
    }
    let opts = [
        "Shop",
        "Sell items",
        "Deposit money in the bank",
        "Withdraw money from the bank",
        "Use the warehouse (500 gold fee)",
        "Nothing",
    ];
    match ctx.select("Anything I can do for you?", "", &opts).await? {
        1 => ctx.open_shop_buy(shop).await,
        2 => ctx.open_shop_sell(shop).await,
        3 => ctx.bank(true).await,
        4 => ctx.bank(false).await,
        _ => Ok(()),
    }
}

/// Merchant (11001584), West Fort (map 12021000): shop 278, shop 275 for the WRP top ten, and the bank.
pub const MERCHANT_11001584: EventDef =
    event_def(11001584, "Script.M12021000.S11001584", EventKind::Npc, merchant_11001584);

fn merchant_11001584(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(merchant(ctx, 275, 278))
}

/// Merchant (11001599), West Fort (map 12021000): shop 279, shop 277 for the WRP top ten, and the bank.
pub const MERCHANT_11001599: EventDef =
    event_def(11001599, "Script.M12021000.S11001599", EventKind::Npc, merchant_11001599);

fn merchant_11001599(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(merchant(ctx, 277, 279))
}

/// Mercury Trainee (11001624), West Fort (map 12021000): small talk.
pub const MERCURY_TRAINEE: EventDef =
    event_def(11001624, "Script.M12021000.S11001624", EventKind::Npc, mercury_trainee);

fn mercury_trainee(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "......$R;$P............$R;$P................$R;(......I'm in training right now.$R;Could you not talk to me?)$R;", MERCURY_T)
    })
}

/// Morgue Trainee (11001625), West Fort (map 12021000): the instructor renames the trainees.
pub const MORGUE_TRAINEE: EventDef =
    event_def(11001625, "Script.M12021000.S11001625", EventKind::Npc, morgue_trainee);

fn morgue_trainee(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        const ALL: &str = "All Trainees";
        ctx.say_t(131, "......$R;$P............$R;$P................$R;$P(......wh, what is it!$R;Please go away.$R;Talking during training is forbidden!$R;$RIn, instructor will$R;have his eye on me!)$R;", MORG_T)?;
        ctx.say_npc_t(GUNBAR, 442, "Hey! You!$R;$RWhat did you just say?$R;Say it again!$R;", GUNBAL)?;
        ctx.say_t(131, "Eh, u, um......$R;Se, 'Sergeant', S, sir!$R;", MORG_T)?;
        ctx.say_npc_t(GUNBAR, 131, "......That's strange.$R;$RTo my ears it definitely$R;sounded like 'Instructor', didn't it?$R;$ROr is it......$R;are my ears playing tricks on me?$R;Trainee! Answer!$R;", GUNBAL)?;
        ctx.say_t(131, "Are, are your ears playing tricks?$R;", MORG_T)?;
        ctx.say_npc_t(GUNBAR, 442, "It's my job to ask the questions$R;around here, you punk!$R;", GUNBAL)?;
        ctx.say_t(131, "S, sir, yes sir!$R;", MORG_T)?;
        ctx.say_npc_t(GUNBAR, 131, "May I get back to the topic?$R;", GUNBAL)?;
        ctx.say_t(131, "Sir, yes sir!$R;", MORG_T)?;
        ctx.say_npc_t(GUNBAR, 131, "Do not call me 'Instructor'$R;but 'Sergeant'!!$R;Don't ever get it wrong again!$R;$RIf you call me wrong again$R;I'll lock you up in the same cage$R;as a wild Skink!$R;", GUNBAL)?;
        ctx.say_t(131, "Sir, yes sir!$R;", MORG_T)?;
        ctx.say_npc_t(GUNBAR, 131, "......You, what's your name?$R;", GUNBAL)?;
        ctx.say_t(131, "Mo, Morg, sir.$R;", MORG_T)?;
        ctx.say_npc_t(GUNBAR, 442, "Don't kid around! I will give you$R;a name that suits you perfectly!$R;It's an honor, be grateful!$R;$R......Right, from today you are$R;'Crawler'.$R;A perfect name for a slow$R;and useless person like you. Like it?$R;", GUNBAL)?;
        ctx.say_t(131, "Sir......$R;", MORG_T)?;
        ctx.say_npc_t(GUNBAR, 442, "Don't kid around! Speak louder!$R;", GUNBAL)?;
        ctx.say_t(131, "Sir, yes sir!$R;", MORG_T)?;
        ctx.say_npc_t(GUNBAR, 131, "Good opportunity, while I'm at it I'll give$R;the other trainees names too.$R;$RBe grateful!$R;$PHere, ladies first.$R;......starting with you.$R;$R......Your name?$R;", GUNBAL)?;
        ctx.say_npc_t(MERCURY, 131, "......Mercury Trainee, sir.$R;", MERCURY_T)?;
        ctx.say_npc_t(GUNBAR, 442, "......Hmm, a fine name.$R;But it's a name wasted$R;on a mere Pelulu.$R;$R......From today you are$R;'Zeliko'.$R;", GUNBAL)?;
        ctx.say_npc_t(MERCURY, 131, "......Wha!$R;", MERCURY_T)?;
        ctx.say_npc_t(GUNBAR, 442, "Disobeying my orders is$R;the same as disobeying the Resistance.$R;$R......Your reply, Zeliko?$R;", GUNBAL)?;
        ctx.say_npc_t(MERCURY, 131, "Sir, yes sir!$R;", MERCURY_T)?;
        ctx.say_npc_t(GUNBAR, 131, "Why did you become a Resistance fighter?$R;", GUNBAL)?;
        ctx.say_npc_t(MERCURY, 131, "To defeat DEM, sir!$R;", MERCURY_T)?;
        ctx.say_npc_t(GUNBAR, 131, "Revenge for your parents?$R;", GUNBAL)?;
        ctx.say_npc_t(MERCURY, 131, "!!$R;", MERCURY_T)?;
        ctx.say_npc_t(GUNBAR, 131, "Hehehe......$R;Hopefully you don't run away crying$R;from my training before getting your revenge......$R;", GUNBAL)?;
        ctx.say_npc_t(MERCURY, 131, "......$R;", MERCURY_T)?;
        ctx.say_npc_t(GUNBAR, 442, "Now, next is you in the middle!$R;......Your name?$R;", GUNBAL)?;
        ctx.say_npc_t(DOMINUS, 131, "Dominus Trainee, sir!$R;", DOMINUS_T)?;
        ctx.say_npc_t(GUNBAR, 131, "Oh, full of energy, that's good!$R;But a bit overbearing.$R;$RRight......, from today you are$R;'Ins'.$R;$POverbearing, perfect for you.$R;It'll cool things down a bit, won't it?$R;", GUNBAL)?;
        ctx.say_npc_t(DOMINUS, 131, "......Sir, yes sir!$R;", DOMINUS_T)?;
        ctx.say_npc_t(GUNBAR, 131, "Oh? Oh?$R;What happened to that overbearing energy?$R;", GUNBAL)?;
        ctx.say_npc_t(MERCURY, 131, "Sir, yes sir!$R;", MERCURY_T)?;
        ctx.say_npc_t(GUNBAR, 442, "Don't kid around!$R;", GUNBAL)?;
        ctx.say_npc_t(0, 131, "Sir! Yes sir!!!$R;", ALL)?;
        ctx.say_npc_t(GUNBAR, 442, "......$R;$P......Listen up, listen well.$R;$RFrom now until you go from being Pelulus$R;to being Resistance fighters$R;I will love you all thoroughly.$R;I'll make it so you can neither laugh nor cry!$R;", GUNBAL)?;
        ctx.say_npc_t(0, 131, "Sir! Yes sir!!!$R;", ALL)
    })
}

pub static EVENTS: &[EventDef] = &[
    DOMINUS_TRAINEE,
    DR_STEIN,
    FORTUNE_TELLING_SHOP,
    HOMELESS_MAN,
    INSTRUCTOR_GUNBAR,
    ITEM_REFINER,
    JUNK_SHOP,
    MARY,
    MERCHANT_11001584,
    MERCHANT_11001599,
    MERCURY_TRAINEE,
    MORGUE_TRAINEE,
];
