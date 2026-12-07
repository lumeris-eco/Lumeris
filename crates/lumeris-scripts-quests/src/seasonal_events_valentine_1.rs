//! Valentine and White Day helpers in Downtown and Uptown, Senhime's challenge in her flying garden, and Prosana in
//! Proserpina's prison.

use futures::future::BoxFuture;
use lumeris_db::quest::{QUEST_STATUS_COMPLETED, QUEST_STATUS_OPEN};
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::{Crusade_Pluto, LV75_Clothes, Valentine, Whiteday};

const HEART_ILLUMINATION: u32 = 20050052;
const CHOCOLATE: u32 = 10009200;
const SQUISHY_MARSHMALLOW: u32 = 10050200;
const HEART_MARSHMALLOW: u32 = 10050250;
const UPTOWN: u32 = 10023000;

// ---- Downtown: Cupid (13000065) -------------------------------------------------------------------------------------

/// Cupid (13000065), Downtown (map 10024000): the Valentine event, from five Chocolates to a Heart Chocolate Cake and
/// a reward for the confession.
pub const CUPID: EventDef = event_def(
    13000065,
    "Script.M10024000.S13000065",
    EventKind::Npc,
    cupid,
);

fn cupid(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let mask = ctx.pc_mut(|pc| pc.c_mask.clone())?;

        if mask.test_flag(Valentine::GotReward) {
            return ctx.say_t(131, "Love is in the air!$R;I hope your feelings reached them...$R;$PCome back next Valentine's Day!$R;", "Cupid");
        }

        if mask.test_flag(Valentine::ConfessionSucceeded) {
            ctx.say_t(131, "Congratulations!$R;Your feelings were received!$R;$PHere, take this as a reward$R;for your brave heart!$R;", "Cupid")?;
            if ctx.item_free_slot_count()? < 1 {
                return ctx.say_t(
                    131,
                    "Oh my, your bags are full!$R;Make some room and come back!$R;",
                    "Cupid",
                );
            }
            // gift: once per character, guarded by Valentine::GotReward set right after
            ctx.give_item(HEART_ILLUMINATION, 1, 0, 0)?;
            return ctx.pc_mut(|pc| pc.c_mask.set_flag(Valentine::GotReward, true));
        }

        if mask.test_flag(Valentine::GaveChocolate) {
            ctx.say_t(
                131,
                "Did you deliver the chocolate?$R;$RHow did it go?$R;",
                "Cupid",
            )?;
            if ctx
                .select(
                    "How did it go?",
                    "",
                    &["They accepted it!", "They refused..."],
                )
                .await?
                == 1
            {
                ctx.say_t(
                    131,
                    "Wonderful!$R;$RLove conquers all!$R;Your courage has been rewarded!$R;",
                    "Cupid",
                )?;
                return ctx.pc_mut(|pc| pc.c_mask.set_flag(Valentine::ConfessionSucceeded, true));
            }
            ctx.say_t(131, "Oh no...$R;$RDon't be sad! Love takes many forms.$R;Here, have this to cheer you up.$R;", "Cupid")?;
            // security: the reward flag is read again after the choice, so a second run cannot collect it twice
            if ctx.pc_mut(|pc| pc.c_mask.test_flag(Valentine::GotReward))? {
                return Ok(());
            }
            if ctx.item_free_slot_count()? < 1 {
                return ctx.say_t(
                    131,
                    "Your bags are full!$R;Make some room and come back!$R;",
                    "Cupid",
                );
            }
            // gift: once per character, guarded by Valentine::GotReward set right after
            ctx.give_item(20050051, 1, 0, 0)?;
            return ctx.pc_mut(|pc| {
                pc.c_mask.set_flag(Valentine::ConfessionFailed, true);
                pc.c_mask.set_flag(Valentine::GotReward, true);
            });
        }

        if mask.test_flag(Valentine::MadeChocolate) {
            ctx.say_t(131, "You've made the chocolate!$R;$RNow comes the hard part...$R;You need to deliver it!$R;$PGo find someone special$R;and give them your chocolate!$R;$RTalk to Emil, Titus, or Belial$R;in Uptown to deliver it!$R;", "Cupid")?;
            return ctx.pc_mut(|pc| pc.c_mask.set_flag(Valentine::GaveChocolate, true));
        }

        if mask.test_flag(Valentine::GatheredMaterials) {
            ctx.say_t(131, "Have you gathered the ingredients?$R;$RI need 5 Chocolates to make$R;a special Valentine chocolate!$R;", "Cupid")?;
            let have = ctx.count_item(CHOCOLATE)?;
            if have < 5 {
                return ctx.say_t(131, &format!("You only have {have} Chocolates...$R;I need 5 to make the special one.$R;$PYou can get Chocolates from$R;monsters or from Potato's shop!$R;"), "Cupid");
            }
            ctx.say_t(
                131,
                "Perfect! You have enough!$R;$PLet me work my magic...$R;",
                "Cupid",
            )?;
            ctx.wait(1000)?;
            ctx.say_t(
                131,
                "......$R;$R...Sprinkle some love dust...$R;$P...Add a dash of courage...$R;",
                "Cupid",
            )?;
            ctx.wait(1500)?;
            // security: the Chocolates are taken together with the cake, so a full bag keeps them
            if ctx.item_free_slot_count()? < 1
                || !ctx.exchange(&[(CHOCOLATE, 5)], &[(10049650, 1)])?
            {
                return ctx.say_t(
                    131,
                    "Your bags are full!$R;Make some room and come back!$R;",
                    "Cupid",
                );
            }
            ctx.say_t(131, "There you go!$R;A Heart Chocolate Cake made with love!$R;$PNow go deliver it to someone special!$R;", "Cupid")?;
            return ctx.pc_mut(|pc| pc.c_mask.set_flag(Valentine::MadeChocolate, true));
        }

        if mask.test_flag(Valentine::TalkedToCupid) {
            ctx.say_t(131, "Welcome back!$R;Ready to start making chocolates?$R;$PBring me 5 Chocolates and$R;I'll craft something special!$R;", "Cupid")?;
            return ctx.pc_mut(|pc| pc.c_mask.set_flag(Valentine::GatheredMaterials, true));
        }

        ctx.say_t(131, "Happy Valentine's Day!$R;$RI'm Cupid, the messenger of love!$R;$PThis special day comes but once a year...$R;A day to express your feelings$R;to that special someone!$R;", "Cupid")?;
        ctx.say_t(131, "Would you like to participate$R;in this year's Valentine event?$R;$PI'll help you make a special chocolate$R;to give to someone you admire!$R;", "Cupid")?;
        if ctx
            .select("Participate?", "", &["I'd love to!", "Not interested"])
            .await?
            != 1
        {
            return ctx.say_t(
                131,
                "That's a shame...$R;If you change your mind, come talk to me!$R;",
                "Cupid",
            );
        }
        ctx.say_t(131, "Wonderful!$R;$PFirst, I need you to gather ingredients.$R;Bring me 5 Chocolates!$R;$PYou can find them by defeating monsters,$R;or buy some from Potato's shop nearby.$R;$RCome back when you have them!$R;", "Cupid")?;
        ctx.pc_mut(|pc| {
            pc.c_mask.set_flag(Valentine::Started, true);
            pc.c_mask.set_flag(Valentine::TalkedToCupid, true);
        })
    })
}

// ---- Downtown: Potato (13000066) ------------------------------------------------------------------------------------

/// Potato (13000066), Downtown (map 10024000): sells Chocolates for gold.
pub const POTATO: EventDef = event_def(
    13000066,
    "Script.M10024000.S13000066",
    EventKind::Npc,
    potato,
);

/// Takes `cost` gold and gives `count` of `item`; false, after saying what is missing, when it cannot.
fn buy(ctx: &mut ScriptCtx, item: u32, count: u16, cost: i64) -> Result<bool, ScriptError> {
    if ctx.pc_mut(|pc| pc.gold())? < cost {
        ctx.say_t(
            131,
            &format!("You don't have enough gold...$R;Come back when you have {cost}G!$R;"),
            "Potato",
        )?;
        return Ok(false);
    }
    if ctx.item_free_slot_count()? < 1 {
        ctx.say_t(
            131,
            "Your bags are full!$R;Make some room first!$R;",
            "Potato",
        )?;
        return Ok(false);
    }
    ctx.pc_mut(|pc| pc.set_gold(pc.gold() - cost))?;
    ctx.play_sound(2040, false, 100, 50)?;
    // gift: paid with the gold taken above
    ctx.give_item(item, count, 0, 0)?;
    Ok(true)
}

fn potato(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "Welcome to Potato's shop!$R;$RI've got all sorts of sweets$R;perfect for Valentine's Day!$R;", "Potato")?;
        let choice = ctx
            .select(
                "What would you like?",
                "",
                &[
                    "Buy Chocolates (200G each)",
                    "Buy Choco Chip Biscuit (500G)",
                    "Just looking",
                ],
            )
            .await?;
        match choice {
            1 => {
                ctx.say_t(131, "How many Chocolates would you like?$R;", "Potato")?;
                let (count, cost) = match ctx
                    .select(
                        "How many?",
                        "",
                        &["1 (200G)", "3 (600G)", "5 (1000G)", "10 (2000G)"],
                    )
                    .await?
                {
                    1 => (1, 200),
                    2 => (3, 600),
                    3 => (5, 1000),
                    4 => (10, 2000),
                    _ => return Ok(()),
                };
                if !buy(ctx, CHOCOLATE, count, cost)? {
                    return Ok(());
                }
                ctx.say_t(
                    131,
                    &format!(
                        "Here you go! {count} Chocolate(s)!$R;$RGood luck with your Valentine!$R;"
                    ),
                    "Potato",
                )
            }
            // The other choices open a menu with one empty option, which ends the script through the error path.
            _ => ctx.select("", "", &[""]).await.map(|_| ()),
        }
    })
}

// ---- Uptown: Emil (13000077) ----------------------------------------------------------------------------------------

/// Emil (13000077), Uptown (map 10023000): takes a Heart Marshmallow on White Day and returns a Miracle Marshmallow.
pub const WHITE_DAY_EMIL: EventDef = event_def(
    13000077,
    "Script.M10023000.S13000077",
    EventKind::Npc,
    white_day_emil,
);

fn white_day_emil(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let mask = ctx.pc_mut(|pc| pc.c_mask.clone())?;

        if mask.test_flag(Whiteday::GotReward) {
            return ctx.say_t(
                131,
                "White Day was great this year!$R;I got to thank everyone properly.$R;",
                "Emil",
            );
        }

        if mask.test_flag(Whiteday::GaveGift) {
            if ctx.count_item(HEART_MARSHMALLOW)? >= 1 {
                ctx.say_t(
                    131,
                    "Oh! Is that a Heart Marshmallow?$R;$RIs it... for me?$R;",
                    "Emil",
                )?;
                if ctx
                    .select(
                        "Give the marshmallow?",
                        "",
                        &["Happy White Day!", "Not for you..."],
                    )
                    .await?
                    == 1
                {
                    ctx.say_t(131, "Wow, thank you!$R;$RI'm so touched that you$R;remembered to give me a return gift!$R;$PHere, take this in return!$R;", "Emil")?;
                    // security: the marshmallow is taken together with the return gift, after the choice, so a full
                    // bag or a dropped marshmallow gives nothing
                    if ctx.item_free_slot_count()? < 1
                        || !ctx.exchange(&[(HEART_MARSHMALLOW, 1)], &[(10050251, 1)])?
                    {
                        return ctx.say_t(
                            131,
                            "Your bags are full!$R;Come back with some space!$R;",
                            "Emil",
                        );
                    }
                    return ctx
                        .pc_mut(|pc| pc.c_mask.set_flag(Whiteday::ReturnGiftSucceeded, true));
                }
            }
            return ctx.say_t(
                131,
                "White Day, huh?$R;I need to prepare my return gifts too...$R;",
                "Emil",
            );
        }

        ctx.say_t(131, "Hello! Happy White Day!$R;$RI need to find something nice$R;for everyone who gave me chocolate...$R;", "Emil")
    })
}

// ---- Uptown: Marsha (13000072) --------------------------------------------------------------------------------------

/// Marsha (13000072), Uptown (map 10023000): asks for a flower for her White Day bouquet and pays five Squishy
/// Marshmallows.
pub const MARSHA: EventDef = event_def(
    13000072,
    "Script.M10023000.S13000072",
    EventKind::Npc,
    marsha,
);

fn marsha(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let mask = ctx.pc_mut(|pc| pc.c_mask.clone())?;

        if mask.test_flag(Whiteday::SpecialQuestDone) {
            return ctx.say_t(131, "Thanks for helping me!$R;White Day is really about$R;connecting hearts, isn't it?$R;", "Marsha");
        }

        if mask.test_flag(Whiteday::SpecialQuestStarted) {
            ctx.say_t(131, "Did you find the flower?$R;$RI need a pretty one for my$R;White Day arrangement!$R;", "Marsha")?;
            if ctx.count_item(10009280)? >= 1 {
                ctx.say_t(131, "Oh, it's beautiful!$R;$RPerfect for my White Day bouquet!$R;$PThank you so much!$R;Here, take this as my thanks!$R;", "Marsha")?;
                // security: the flower is taken together with the marshmallows, so a full bag keeps it
                if ctx.item_free_slot_count()? < 1
                    || !ctx.exchange(&[(10009280, 1)], &[(SQUISHY_MARSHMALLOW, 5)])?
                {
                    return ctx.say_t(
                        131,
                        "Your bags are full!$R;Come back with space!$R;",
                        "Marsha",
                    );
                }
                return ctx.pc_mut(|pc| pc.c_mask.set_flag(Whiteday::SpecialQuestDone, true));
            }
            return ctx.say_t(131, "You can find nice flowers$R;in the fields outside town...$R;$PPlease, take your time!$R;", "Marsha");
        }

        ctx.say_t(131, "Oh, hello!$R;$RWhite Day is so busy...$R;I'm making arrangements$R;for all the return gifts!$R;", "Marsha")?;
        if ctx
            .select("Help her?", "", &["Need any help?", "Good luck!"])
            .await?
            == 1
        {
            ctx.say_t(131, "Would you?$R;$RI need a pretty flower$R;to finish my bouquet!$R;$PCould you find one in the$R;fields outside town?$R;", "Marsha")?;
            return ctx.pc_mut(|pc| pc.c_mask.set_flag(Whiteday::SpecialQuestStarted, true));
        }
        ctx.say_t(131, "Thank you!$R;Happy White Day!$R;", "Marsha")
    })
}

// ---- Downtown: Mint (13000067) --------------------------------------------------------------------------------------

/// Mint (13000067), Downtown (map 10024000): the White Day event, from three Squishy Marshmallows to a Heart
/// Marshmallow and a reward for the return gift.
pub const MINT: EventDef = event_def(13000067, "Script.M10024000.S13000067", EventKind::Npc, mint);

fn mint(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let mask = ctx.pc_mut(|pc| pc.c_mask.clone())?;

        if mask.test_flag(Whiteday::GotReward) {
            return ctx.say_t(131, "White Day is all about gratitude!$R;I hope your gift made someone smile!$R;$PSee you next year!$R;", "Mint");
        }

        if mask.test_flag(Whiteday::ReturnGiftSucceeded) {
            ctx.say_t(131, "You delivered the marshmallow!$R;How wonderful!$R;$PHere's a reward for being$R;such a thoughtful person!$R;", "Mint")?;
            if ctx.item_free_slot_count()? < 1 {
                return ctx.say_t(
                    131,
                    "Your bags are full!$R;Come back with some space!$R;",
                    "Mint",
                );
            }
            // gift: once per character, guarded by Whiteday::GotReward set right after
            ctx.give_item(HEART_ILLUMINATION, 1, 0, 0)?;
            return ctx.pc_mut(|pc| pc.c_mask.set_flag(Whiteday::GotReward, true));
        }

        if mask.test_flag(Whiteday::GaveGift) {
            ctx.say_t(
                131,
                "Did you deliver the marshmallow?$R;$RHow did it go?$R;",
                "Mint",
            )?;
            if ctx
                .select(
                    "How did it go?",
                    "",
                    &["They were happy!", "I haven't yet..."],
                )
                .await?
                == 1
            {
                ctx.say_t(131, "That's wonderful!$R;$RReturning kindness is so important!$R;You've made the world a better place!$R;", "Mint")?;
                return ctx.pc_mut(|pc| pc.c_mask.set_flag(Whiteday::ReturnGiftSucceeded, true));
            }
            return ctx.say_t(131, "Don't be shy!$R;Go find Emil, Titus, or Marsha$R;in Uptown and give them$R;your marshmallow!$R;", "Mint");
        }

        if mask.test_flag(Whiteday::MadeMarshmallow) {
            ctx.say_t(131, "You've made a lovely marshmallow!$R;$RNow go deliver it to someone!$R;Find Emil, Titus, or Marsha$R;in Uptown!$R;", "Mint")?;
            return ctx.pc_mut(|pc| pc.c_mask.set_flag(Whiteday::GaveGift, true));
        }

        if mask.test_flag(Whiteday::GatheredMaterials) {
            ctx.say_t(131, "Have you gathered the ingredients?$R;$RI need 3 Squishy Marshmallows$R;to make a special Heart Marshmallow!$R;", "Mint")?;
            let have = ctx.count_item(SQUISHY_MARSHMALLOW)?;
            if have < 3 {
                return ctx.say_t(131, &format!("You only have {have} Squishy Marshmallows...$R;I need 3 to make the special one.$R;$PYou can get them from$R;sweet-loving monsters!$R;"), "Mint");
            }
            ctx.say_t(
                131,
                "Wonderful! You have enough!$R;$PLet me craft something special...$R;",
                "Mint",
            )?;
            ctx.wait(1000)?;
            ctx.say_t(131, "...A pinch of sugar...$R;$P...Shape it with care...$R;$R...And a sprinkle of gratitude!$R;", "Mint")?;
            ctx.wait(1500)?;
            // security: the marshmallows are taken together with the Heart Marshmallow, so a full bag keeps them
            if ctx.item_free_slot_count()? < 1
                || !ctx.exchange(&[(SQUISHY_MARSHMALLOW, 3)], &[(HEART_MARSHMALLOW, 1)])?
            {
                return ctx.say_t(
                    131,
                    "Your bags are full!$R;Make some room and come back!$R;",
                    "Mint",
                );
            }
            ctx.say_t(131, "Done! A Heart Marshmallow!$R;$PNow go deliver it to the person$R;who gave you chocolate on Valentine's!$R;", "Mint")?;
            return ctx.pc_mut(|pc| pc.c_mask.set_flag(Whiteday::MadeMarshmallow, true));
        }

        if mask.test_flag(Whiteday::TalkedToMint) {
            ctx.say_t(131, "Welcome back!$R;Bring me 3 Squishy Marshmallows$R;and I'll make something wonderful!$R;", "Mint")?;
            return ctx.pc_mut(|pc| pc.c_mask.set_flag(Whiteday::GatheredMaterials, true));
        }

        ctx.say_t(131, "Happy White Day!$R;$RI'm Mint, the gratitude fairy!$R;$PWhite Day is the day to return$R;the kindness you received on Valentine's!$R;$RDid someone give you chocolate?$R;Then it's time to say thank you!$R;", "Mint")?;
        ctx.say_t(131, "Would you like to participate$R;in this year's White Day event?$R;$PI'll help you make a special marshmallow$R;to give as a return gift!$R;", "Mint")?;
        if ctx
            .select("Participate?", "", &["Sure, I'd love to!", "Not today"])
            .await?
            != 1
        {
            return ctx.say_t(
                131,
                "That's okay!$R;Come back if you change your mind!$R;",
                "Mint",
            );
        }
        ctx.say_t(131, "Great!$R;$PFirst, gather 3 Squishy Marshmallows!$R;You can find them by defeating$R;sweet-loving monsters.$R;$RCome back when you're ready!$R;", "Mint")?;
        ctx.pc_mut(|pc| {
            pc.c_mask.set_flag(Whiteday::Started, true);
            pc.c_mask.set_flag(Whiteday::TalkedToMint, true);
        })
    })
}

// ---- Senhime's Flying Garden: Senhime (11001205) --------------------------------------------------------------------

const PHOENIX_QUEST: u32 = 10031701;

/// Senhime (11001205), Senhime's Flying Garden (map 50011000): judges the phoenix quest; on a failed hunt she opens the
/// second garden as a private map instance and warps the PC in, otherwise she sends the PC back to Uptown.
pub const SENHIME_CHALLENGE: EventDef = event_def(
    11001205,
    "Script.M50011000.S11001205",
    EventKind::Npc,
    senhime_challenge,
);

fn senhime_challenge(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let quest = ctx.pc_mut(|pc| pc.quest.as_ref().map(|q| (q.id, q.status)))?;
        if let Some((PHOENIX_QUEST, status)) = quest {
            if status == QUEST_STATUS_OPEN {
                return ctx.say(
                    131,
                    "Phoenix! Come!$R;Show this little crocodile your true form!$R;",
                );
            }
            if status == QUEST_STATUS_COMPLETED {
                ctx.say(131, "Defeated it!? Wow!$R;$PWaa... you must be lying! You must be lying!$R;How could that be possible!$R;That was supposed to be a really difficult quest$R;It's the strongest demon, you know!$R;$RI'll redo it!$R;Was this one already a redo?$R;")?;
                ctx.handle_quest(31).await?;
                return ctx.warp(UPTOWN, 95, 165);
            }
            ctx.say(
                131,
                "Hmph$R;My phoenix hasn't even raised a hand yet!$R;$RYep! That's right!$R;",
            )?;
            ctx.handle_quest(31).await?;
            ctx.say(131, "It might seem like just defeating 999 monsters$R;but at any rate, hunting around Pluto$R;is pretty fun, isn't it!$R;")?;
            ctx.show_effect_on(11001205, 8013)?;
            ctx.play_sound(2430, false, 100, 50)?;
            ctx.say(131, "Hm!? Who's there?$R;")?;
            let map = lumeris_scripts::bases::renew_instance(ctx, "LV75_Clothes_Map_02", 50012000, UPTOWN, 95, 165)?;
            return ctx.warp(map as u32, 7, 11);
        }
        ctx.say(131, "You may take your leave.$R;")?;
        ctx.warp(UPTOWN, 95, 165)
    })
}

// ---- Senhime's Flying Garden: Trembling Phoenix Baby (11001208) -----------------------------------------------------

/// Trembling Phoenix Baby (11001208), Senhime's Flying Garden (map 50011000): a frightened chick.
pub const TREMBLING_PHOENIX_BABY_1: EventDef = event_def(
    11001208,
    "Script.M50011000.S11001208",
    EventKind::Npc,
    trembling_phoenix_baby_1,
);

fn trembling_phoenix_baby_1(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "............$R;")?;
        ctx.say_npc_t(0, 131, "(It seems very frightened......)$R;", " ")
    })
}

// ---- Senhime's Flying Garden: Old Grandpa (11001207) ----------------------------------------------------------------

/// Old Grandpa (11001207), Senhime's Flying Garden (map 50012000): scolds Senhime, finishes the LV75 armor quest and
/// sends the PC back to Uptown.
pub const OLD_GRANDPA: EventDef = event_def(
    11001207,
    "Script.M50012000.S11001207",
    EventKind::Npc,
    old_grandpa,
);

fn old_grandpa(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        const SENHIME: u32 = 11001206;
        let name = ctx.pc_mut(|pc| pc.name.clone())?;

        ctx.say(
            131,
            "What is this!?$R;What are you doing with the phoenix that was bestowed upon you!?$R;",
        )?;
        ctx.say_npc(
            SENHIME,
            131,
            "The font seems pretty big!$R;Daiichi!$R;$P......Why have you come here?$R;",
        )?;
        ctx.say(131, "Answer my question first!$R;")?;
        ctx.say_npc(
            SENHIME,
            131,
            "Hahaha! Yes!$R;There were lots of bad guys......$R;$RSo many kinds......$R;",
        )?;
        ctx.say(131, "The answer is Saki!$R;")?;
        ctx.say_npc(SENHIME, 131, "Mmhm!$R;$RHave you seen the phoenix's true power?$R;I was fighting against a strong adventurer!$R;")?;
        ctx.say(131, "$RYou've seen the phoenix's power? And what else?$R;")?;
        ctx.say_npc(SENHIME, 131, "Two......$R;Isn't that asking too much?$R;$RIts flames can scorch the heavens$R;and so... the Sixth Princess and the others......$R;wanted to show off to their younger sisters$R;$PBut normally she has to act all cool......$R;and doesn't seem strong at all$R;$RWhen fighting a stronger foe$R;she should show her true nature......$R;")?;
        ctx.say(131, "Just that!$R;$RShould someone as feeble as you$R;really have a place in the adventurer's chronicles?$R;")?;
        ctx.say_npc(SENHIME, 131, "Uu uu......$R;")?;
        ctx.say(131, "This phoenix is the guardian deity of our clan$R;$RWhen your body is in danger$R;it will unleash that power!$R;$PBut to use it for your own amusement$R;every fight is wasted!$R;$PNag nag nag nag......$R;")?;
        ctx.say_npc(
            SENHIME,
            131,
            "Red bean dipping sauce, red bean dipping sauce!$R;I'm sorry, alright!$R;",
        )?;
        ctx.say(
            131,
            "Nag nag, nag nag......$R;Nag nag, nag nag......$R;$P......$R;",
        )?;
        ctx.say_npc_t(0, 131, "After a while......$R;", "")?;

        ctx.say(131, &format!("Let's add your name to the adventurer's chronicles!$R;{name} is your name, correct?......$R;"))?;
        ctx.say(131, &format!("{name}'s tale$R;I'm truly sorry for the trouble$R;our granddaughter has caused you$R;$PFrom now on, please be careful$R;and please find it in your heart to forgive (allow) her......$R;$RHey, you too!$R;"))?;
        ctx.say_npc(SENHIME, 131, "I'm sorry, adventurer's chronicles$R;")?;
        ctx.say(131, "Then why didn't you defeat the phoenix?$R;")?;
        match ctx
            .select(
                "Why didn't you defeat the phoenix?",
                "",
                &["Because it seemed like a trap......", "Seeing it protect its child......", "Didn't know where it was......"],
            )
            .await?
        {
            1 => ctx.say(131, "Such a cautious nature!$R;$RTruly excellent!$R;An adventurer must be like that$R;")?,
            2 => ctx.say(131, "Seeing it protect its child$R;you couldn't bring yourself to strike it down$R;$RTruly excellent!$R;Any way you look at it, you are a kind soul!$R;")?,
            3 => ctx.say(131, "Such keen intuition!$R;$RTruly excellent!$R;A talent you must have had from the very start!$R;")?,
            _ => {}
        }
        ctx.say(
            131,
            "Senhime$R;Is this person a fitting candidate$R;to receive our clan's secret arts?$R;",
        )?;
        ctx.say_npc(SENHIME, 131, "Ah... well, in that case$R;it does seem so!!$R;$RBoth strong and kind$R;and not bad-looking either!$R;")?;
        ctx.say(131, "The face... is round, isn't it......$R;$RVery well$R;this is no coincidence! The fine adventurer's chronicle$R;you have found is splendid!$R;")?;
        ctx.say(131, &format!("Lord {name}.$R;$RWe are an armor shop$R;that has crafted armor since ancient times$R;$PThis is made with sincere devotion$R;for adventurers who fight bravely against monsters$R;$PNot only does it have high defense, it is easy to use$R;$RIt is armor of the finest quality,$R and the praise from its wearers is great as well$R;Before we knew it, we were called legendary craftsmen$R;$PAs our renown grew$R;the market value of our work rose as well$R;$RSome wealthy nobles waiting in line$R;would buy in great excess$R;$PYet to display such armor in their homes as mere decoration$R;with no actual purpose$R;$Ris simply outrageous!$R;$PSo we sell only to those who truly need it$R;We seek out adventurers and sell directly to them$R;"))?;
        ctx.say_npc(SENHIME, 131, "That's been the duty of the women in our family for generations$R;$RIt is my role$R;to seek out worthy adventurers$R;")?;
        ctx.say(
            131,
            "You must promise to use it well$R;before we will entrust our armor to you$R;",
        )?;
        ctx.say_npc(SENHIME, 131, "I'll have a member of staff bring it to the warehouse$R;Since the armor needs to be made$R;let's return to Acropolis first$R;")?;
        ctx.say(
            131,
            "Senhime!$R;I haven't finished my lecture, have I?$R;$RPlease, sit down over there!$R;",
        )?;
        ctx.say(131, "Hmm! It really is big, isn't it!$R;")?;
        ctx.say_npc(SENHIME, 131, "Nag nag nag nag......$R;")?;
        ctx.say(131, "(Better head back to Acropolis!)$R;")?;
        ctx.pc_mut(|pc| pc.c_mask.set_flag(LV75_Clothes::QuestDone, true))?;
        ctx.warp(UPTOWN, 95, 165)
    })
}

// ---- Senhime's Flying Garden: Phoenix (11001210) --------------------------------------------------------------------

/// Phoenix (11001210), Senhime's Flying Garden (map 50012000): silent.
pub const PHOENIX: EventDef = event_def(
    11001210,
    "Script.M50012000.S11001210",
    EventKind::Npc,
    silent,
);

fn silent(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "............$R;") })
}

// ---- Senhime's Flying Garden: Senhime (11001206) --------------------------------------------------------------------

/// Senhime (11001206), Senhime's Flying Garden (map 50012000): one line while her grandfather lectures her.
pub const SENHIME_SCOLDED: EventDef = event_def(
    11001206,
    "Script.M50012000.S11001206",
    EventKind::Npc,
    senhime_scolded,
);

fn senhime_scolded(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "Ah! Ah! I can see them......$R;") })
}

// ---- Senhime's Flying Garden: Trembling Phoenix Baby (11001209) -----------------------------------------------------

/// Trembling Phoenix Baby (11001209), Senhime's Flying Garden (map 50012000): silent.
pub const TREMBLING_PHOENIX_BABY_2: EventDef = event_def(
    11001209,
    "Script.M50012000.S11001209",
    EventKind::Npc,
    silent,
);

// ---- Proserpina's Prison: Prosana (11000780) ------------------------------------------------------------------------

/// Prosana (11000780), Proserpina's Prison (map 30141003): tells of the escaped King of Hades and asks the PC to hunt
/// it.
pub const PROSANA: EventDef = event_def(
    11000780,
    "Script.M30141003.S11000780",
    EventKind::Npc,
    prosana,
);

fn refuse(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Crusade_Pluto::RefusedToHelp, true))
}

fn prosana(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let mask = ctx.pc_mut(|pc| pc.c_mask.clone())?;
        if mask.test_flag(Crusade_Pluto::RefusedToHelp) {
            return ctx.say(
                131,
                "$RHey! Use that warp point to$Rreturn to where you came from!$R;",
            );
        }
        if mask.test_flag(Crusade_Pluto::AgreedToHelp) {
            return ctx.say(
                131,
                "Please, if you find the King of Hades$Rdestroy it for me$R;",
            );
        }
        ctx.say(131, "Who are you...?!$RWhere did you come from?$R;$PAh, here we go again...$R;$PIt's dangerous here! Get back to where you came from!$R;$RCome on! Use that warp point$Rto return to your original place!$R;")?;

        match ctx
            .select(
                "What to do?",
                "",
                &[
                    "Don't know what to say, just go back",
                    "...What is this place?",
                ],
            )
            .await?
        {
            1 => return refuse(ctx),
            2 => {}
            _ => return Ok(()),
        }
        ctx.say(131, "...This is the place where the underworld beast$R\"King of Hades\" is sealed away...$R;$PMy name is Prosana,$RI am a divine angel of Dominion$R;$RI am charged with watching over this prison$R;$PI sense the dark waves of the$R\"Red Copper Orb\" emanating from you$R;$RIt is those waves that draw the monsters here$R;")?;
        match ctx
            .select(
                "What to do?",
                "",
                &[
                    "Don't know what to say, just go back",
                    "...What is the King of Hades?",
                ],
            )
            .await?
        {
            1 => return refuse(ctx),
            2 => {}
            _ => return Ok(()),
        }
        ctx.say(131, "The King of Hades is the underworld beast of this world$R;$PMy clan punished me by making me watch over$Rthe prison sealing the King of Hades$R;$PThis prison was built between dimensions$Rand connects to no other world$R;$PYet through a rift in the dimensions, the King of Hades escaped$Rlike a kite with its string cut, vanishing without trace$R;$R...Perhaps it has gone to the world of Emir$R;$PYou possess the power of the \"Red Copper Orb\"$Rwhich only the apostates of our clan hold$R;$PCould you go in my place$Rand search for the King of Hades?$R;")?;
        match ctx
            .select("What to do?", "", &["Help him", "Forget it"])
            .await?
        {
            1 => {
                ctx.say(131, "...Thank you for accepting my request$R;$RThe King of Hades favors dark and damp caverns$R;")?;
                ctx.say(
                    131,
                    "I beg you, if you find the King of Hades$Rdestroy it for me$R;",
                )?;
                ctx.pc_mut(|pc| {
                    pc.c_mask.set_flag(Crusade_Pluto::RefusedToHelp, false);
                    pc.c_mask.set_flag(Crusade_Pluto::AgreedToHelp, true);
                })
            }
            2 => {
                ctx.say(131, "...I see. Forgive me for asking such an unreasonable thing$R;$RCome! Use that warp point$Rto return to where you came from!$R;")?;
                refuse(ctx)
            }
            _ => Ok(()),
        }
    })
}

pub static EVENTS: &[EventDef] = &[
    CUPID,
    POTATO,
    WHITE_DAY_EMIL,
    MARSHA,
    MINT,
    SENHIME_CHALLENGE,
    TREMBLING_PHOENIX_BABY_1,
    OLD_GRANDPA,
    PHOENIX,
    SENHIME_SCOLDED,
    TREMBLING_PHOENIX_BABY_2,
    PROSANA,
];
