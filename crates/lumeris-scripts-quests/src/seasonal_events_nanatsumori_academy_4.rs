//! Seasonal events: Greedy's Nanatsumori Academy guide (Uptown), the New Year shrine maiden (Uptown), the Summer
//! Festival guide and booth keeper (Uptown and Downtown) and the Valentine NPCs of Uptown.

use std::time::{SystemTime, UNIX_EPOCH};

use futures::future::BoxFuture;
use lumeris_db::actor::MaskFlags;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::{Nanatumori, Natsumatsuri, Newyear, Valentine};

/// Reads one flag of the PC's character mask.
fn has<F: MaskFlags>(ctx: &mut ScriptCtx, f: F) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| pc.c_mask.test_flag(f))
}

/// Sets one flag of the PC's character mask.
fn set<F: MaskFlags>(ctx: &mut ScriptCtx, f: F) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(f, true))
}

/// The PC's character name.
fn pc_name(ctx: &mut ScriptCtx) -> Result<String, ScriptError> {
    ctx.pc_mut(|pc| pc.name.clone())
}

// ---- Nanatsumori Academy: Greedy (18000206) ---------------------------------------------------------------------

const GREEDY: &str = "Greedy";
const ACADEMY_MAP: u32 = 30091007;
const RIGHT_NOW: &str = "Right now is……$R;";
const APPEARS: &str =
    "the time when$R;$DM\"Nanatsumori Academy\"$CD appears, ssu……$R;$PWhat will you do, ssu?$R;";
const GUIDE: &str = "Got it, ssu!$R;Then I'll guide you$R;close to it, ssu!$R;";
const SORRY_EXCITED: &str = "Oh!$R;Sorry, ssu!$R;I got too excited, ssu!$R;Um, right now is……$R;";
const FRAGMENT: &str =
    "S-so,$R;\"Fragment of Calamity\"$R;ssuka!!$R;Something feels really$R;unpleasant, ssu!$R;";
const COMPANIONS: &str =
    "$PMaybe if you have other$R;companions, going together$R;might be more reassuring, ssu!$R;";

/// True in the first half of every hour (minutes 0 to 30), when the academy can be entered. The minute is taken
/// from the system clock, which matches local time in every whole-hour time zone.
fn academy_open() -> bool {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    (secs / 60) % 60 <= 30
}

/// Greedy (18000206), Acropolis Uptown (map 10023000): guides the PC to Nanatsumori Academy in the first half of
/// each hour.
pub const GREEDY_GUIDE: EventDef = event_def(
    18000206,
    "Script.M10023000.S18000206",
    EventKind::Npc,
    greedy,
);

fn greedy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let open = academy_open();
        if has(ctx, Nanatumori::TaskCompleted)? {
            if !open {
                return academy_closed(ctx).await;
            }
            let name = pc_name(ctx)?;
            ctx.say_t(122, &format!("I had no idea Krim and$R;Mishia had such a$R;past, ssu!$R;$PBut I'm so glad$R;they're both safe, ssu!$R;$PThis time,$R;{name},$R;I really owe$R;you a lot, ssu!$R;"), GREEDY)?;
            ctx.say_t(122, &format!("If it weren't$R;for you, {name},$R;Krim and Mishia$R;might have gone$R;missing, ssu!$R;"), GREEDY)?;
            ctx.say_t(122, "Oh!$R;By the way, if it's still$R;within the time, you can$R;go to the school, ssu.$R;", GREEDY)?;
            ctx.say_t(122, "Mishia and Krim$R;stopped by earlier and$R;said they have something$R;to give you, so$R;please drop in on$R;them, ssu!$R;", GREEDY)?;
            academy_offer(ctx).await?;
            return Ok(());
        }
        if has(ctx, Nanatumori::TaskAccepted)? {
            ctx.say_t(122, FRAGMENT, GREEDY)?;
            if !open {
                return academy_closed(ctx).await;
            }
            ctx.say_t(122, SORRY_EXCITED, GREEDY)?;
            if !academy_offer(ctx).await? {
                ctx.say_t(122, &format!("Got it, ssu!$R;When you feel like going to$R;$DM\"Nanatsumori Academy\"$CD,$R;please talk to me, ssu!$R;I'll guide you close to it, ssu!$R;{COMPANIONS}"), GREEDY)?;
            }
            return Ok(());
        }
        if !open {
            return academy_closed(ctx).await;
        }
        let name = pc_name(ctx)?;
        ctx.say_t(122, &format!("{name}!$R;How are you doing, ssu!?$R;$RWere you able to meet$R;Krim and Mishia, ssu?$R;$PI'm super worried,$R;ssu!$R;Mishia is with them, so$R;I think it should be fine……$R;$PThe fact that the school$R;appears and disappears$R;is scary enough, ssu!$R;What in the world is that……$R;"), GREEDY)?;
        ctx.say_t(122, "Oh!$R;Sorry, ssu!$R;Um, right now is……$R;", GREEDY)?;
        academy_offer(ctx).await?;
        Ok(())
    })
}

/// The academy is open: offers the trip and warps on "Let's go!". Returns whether the PC went.
async fn academy_offer(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    ctx.say_t(122, RIGHT_NOW, GREEDY)?;
    ctx.play_sound(2236, false, 100, 50)?;
    ctx.say_t(122, APPEARS, GREEDY)?;
    if ctx
        .select("What should I do?", "", &["Let's go!", "I'll pass"])
        .await?
        == 1
    {
        ctx.say_t(122, GUIDE, GREEDY)?;
        ctx.warp(ACADEMY_MAP, 6, 15)?;
        return Ok(true);
    }
    Ok(false)
}

/// The academy is closed: offers the daily schedule.
async fn academy_closed(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(122, SORRY_EXCITED, GREEDY)?;
    ctx.say_t(
        122,
        "……it's outside the time, ssu……$R;The next time you can enter is,$R;!$R;",
        GREEDY,
    )?;
    ctx.say_t(
        122,
        "I looked into the$R;whole day's schedule.$R;Want to hear it, ssu?$R;",
        GREEDY,
    )?;
    if ctx
        .select("What should I do?", "", &["Listen", "Don't listen"])
        .await?
        == 1
    {
        return ctx.say_t(122, "Got it, ssu!$R;Um, according to my$R;notebook……$R;$PThe times you can enter are……$R;00:00-30, 01:00-30$R;02:00-30, 03:00-30$R;04:00-30, 05:00-30$R;06:00-30, 07:00-30$R;08:00-30, 09:00-30$R;10:00-30, 11:00-30$R;12:00-30$R;$PSomething like that, ssu!$R;Then,$R;when it's time you can$R;enter $DM\"Nanatsumori Academy\"$CD,$R;please talk to me, ssu!$R;I'll guide you close to it, ssu!$R;", GREEDY);
    }
    ctx.say_t(122, &format!("Got it, ssu!$R;Then,$R;when it's time you can$R;enter $DM\"Nanatsumori Academy\"$CD,$R;please talk to me, ssu!$R;I'll guide you close to it, ssu!$R;{COMPANIONS}"), GREEDY)
}

// ---- New Year: Yuno (13000305) ----------------------------------------------------------------------------------

const YUNO: &str = "Yuno";
const RICE: u32 = 10009280;
const FIRECRACKER: u32 = 10049400;

/// Yuno (13000305), Acropolis Uptown (map 10023000): New Year shrine visit, fortune, Nian beast, mochi and the red
/// envelope.
pub const YUNO_SHRINE_MAIDEN: EventDef =
    event_def(13000305, "Script.M10023000.S13000305", EventKind::Npc, yuno);

fn yuno(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if has(ctx, Newyear::Completed)? {
            return ctx.say_t(
                131,
                "Happy New Year!$R;May this year bring you$R;wonderful adventures!$R;",
                YUNO,
            );
        }
        if has(ctx, Newyear::GotRedEnvelope)? {
            ctx.say_t(131, "You've completed all the$R;New Year traditions!$R;$RAs a special blessing,$R;please accept this gift!$R;", YUNO)?;
            if ctx.item_free_slot_count()? < 1 {
                return ctx.say_t(
                    131,
                    "Your bags are full!$R;Come back with some space!$R;",
                    YUNO,
                );
            }
            let gold = 5000 + ctx.random(0, 5000)?;
            // gift: the red envelope gold, guarded by Completed set below in the same segment
            ctx.pc_mut(|pc| pc.set_gold(pc.gold() + i64::from(gold)))?;
            ctx.play_sound(2040, false, 100, 50)?;
            ctx.say_t(131, &format!("Here's your New Year red envelope!$R;You received {gold} Gold!$R;$PMay fortune smile upon you!$R;"), YUNO)?;
            return set(ctx, Newyear::Completed);
        }
        if has(ctx, Newyear::RiceCakeQuestDone)? {
            ctx.say_t(131, "You made wonderful mochi!$R;$RYou've truly embraced$R;the New Year spirit!$R;$PThere's one last tradition...$R;the New Year red envelope!$R;", YUNO)?;
            return set(ctx, Newyear::GotRedEnvelope);
        }
        if has(ctx, Newyear::RiceCakeQuestStarted)? {
            ctx.say_t(131, "Have you made the mochi?$R;$RI need 3 Rice for$R;the traditional mochi pounding!$R;", YUNO)?;
            let have = ctx.count_item(RICE)?;
            if have >= 3 {
                ctx.say_t(
                    131,
                    "You have enough rice!$R;$PLet me start the mochi pounding...$R;",
                    YUNO,
                )?;
                ctx.wait(1000)?;
                ctx.take_item(RICE, 3)?;
                ctx.say_t(
                    131,
                    "...Pound! Pound! Pound!$R;$P...Flip! Pound! Pound!$R;$R...Almost there...$R;",
                    YUNO,
                )?;
                ctx.wait(1500)?;
                ctx.say_t(131, "Done! Beautiful fresh mochi!$R;$PThe texture is perfect!$R;You're a natural at this!$R;", YUNO)?;
                return set(ctx, Newyear::RiceCakeQuestDone);
            }
            return ctx.say_t(131, &format!("You only have {have} so far...$R;I need 3 Rice for the mochi.$R;$PYou can find them from$R;plant-type monsters!$R;"), YUNO);
        }
        if has(ctx, Newyear::NianBeastDefeated)? {
            ctx.say_t(131, "You drove away the Nian beast!$R;$RThat was so brave!$R;$PNow, for the final tradition...$R;let's make New Year mochi!$R;$PBring me 3 Rice and I'll show$R;you how to pound mochi!$R;", YUNO)?;
            return set(ctx, Newyear::RiceCakeQuestStarted);
        }
        if has(ctx, Newyear::NianBeastAppeared)? {
            ctx.say_t(131, "The Nian beast is still out there!$R;$RUse the firecrackers to scare it!$R;It hates loud noises!$R;$PCome back when it's gone!$R;", YUNO)?;
            if ctx
                .select(
                    "What happened?",
                    "",
                    &["I scared it away!", "It's still there..."],
                )
                .await?
                == 1
            {
                ctx.say_t(
                    131,
                    "Wonderful! You did it!$R;$RThe town is safe thanks to you!$R;",
                    YUNO,
                )?;
                return set(ctx, Newyear::NianBeastDefeated);
            }
            return ctx.say_t(131, "Keep trying!$R;Use the firecrackers!$R;", YUNO);
        }
        if has(ctx, Newyear::DrewFortune)? {
            ctx.say_t(131, "Oh no! I just heard that$R;a terrible Nian beast has appeared$R;near the town gates!$R;$PAccording to legend, the beast$R;is afraid of loud noises!$R;$PTake these firecrackers and$R;drive it away!$R;", YUNO)?;
            if ctx.item_free_slot_count()? < 1 {
                return ctx.say_t(131, "Your bags are full!$R;Make room first!$R;", YUNO);
            }
            // gift: five firecrackers, guarded by NianBeastAppeared set right after
            ctx.give_item(FIRECRACKER, 5, 0, 0)?;
            return set(ctx, Newyear::NianBeastAppeared);
        }
        if has(ctx, Newyear::VisitedShrine)? {
            ctx.say_t(
                131,
                "Have you drawn your fortune?$R;$RLet me read it for you!$R;",
                YUNO,
            )?;
            let fortune = ctx.random(0, 99)?;
            if fortune < 20 {
                ctx.say_t(131, "\"Great Blessing\" - Dai-Kichi!$R;$RAmazing! This is the best fortune!$R;Your year will be filled with luck!$R;", YUNO)?;
                set(ctx, Newyear::GotGreatLuck)?;
            } else if fortune < 50 {
                ctx.say_t(131, "\"Middle Blessing\" - Chu-Kichi!$R;$RNot bad! A solid, steady year$R;awaits you!$R;", YUNO)?;
            } else if fortune < 80 {
                ctx.say_t(131, "\"Small Blessing\" - Sho-Kichi!$R;$RGood things come in small packages!$R;Keep your eyes open for surprises!$R;", YUNO)?;
            } else {
                ctx.say_t(131, "\"Bad Luck\" - Kyo!$R;$ROh no... but don't worry!$R;Bad luck now means good luck later!$R;", YUNO)?;
            }
            return set(ctx, Newyear::DrewFortune);
        }
        if has(ctx, Newyear::Started)? {
            ctx.say_t(131, "Welcome back!$R;Ready to draw your fortune?$R;", YUNO)?;
            return set(ctx, Newyear::VisitedShrine);
        }
        ctx.say_t(131, "Happy New Year!$R;$RI'm Yuno, the shrine maiden!$R;$PThis is a special time of year$R;to pray for good fortune$R;and celebrate new beginnings!$R;", YUNO)?;
        ctx.say_t(131, "Would you like to participate$R;in our New Year celebration?$R;$PThere are many traditions to enjoy:$R;fortune drawing, mochi pounding,$R;and even a Nian beast to drive away!$R;", YUNO)?;
        if ctx
            .select("Participate?", "", &["Sounds fun!", "Maybe later"])
            .await?
            != 1
        {
            return ctx.say_t(
                131,
                "Come back anytime!$R;The shrine is always open!$R;",
                YUNO,
            );
        }
        ctx.say_t(131, "Wonderful!$R;$PFirst, let's do the traditional$R;New Year shrine visit!$R;$PClose your eyes, clap twice,$R;and make a wish!$R;", YUNO)?;
        ctx.wait(2000)?;
        ctx.say_t(131, "......$R;$R...Beautiful! Your prayer$R;has been received!$R;$PNow, shall we draw your fortune?$R;Come talk to me again!$R;", YUNO)?;
        set(ctx, Newyear::Started)
    })
}

// ---- Summer Festival: Asagi (18001855) and Rokey (18001854) -----------------------------------------------------

const ASAGI: &str = "Asagi";
const ROKEY: &str = "Rokey";

/// Asagi (18001855), Acropolis Uptown (map 10023000): Summer Festival guide, fireworks show and two fireworks gifts.
pub const ASAGI_FESTIVAL_GUIDE: EventDef = event_def(
    18001855,
    "Script.M10023000.S18001855",
    EventKind::Npc,
    asagi,
);

fn asagi(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if has(ctx, Natsumatsuri::Completed)? {
            return ctx.say_t(
                131,
                "Summer festivals are the best!$R;Let's do this again next year!$R;",
                ASAGI,
            );
        }
        if has(ctx, Natsumatsuri::WatchedFireworks)? {
            ctx.say_t(131, "The fireworks were beautiful!$R;$RWhat a wonderful summer night!$R;$PHere, a final memento$R;of tonight's festival!$R;", ASAGI)?;
            if ctx.item_free_slot_count()? < 1 {
                return ctx.say_t(131, "Your bags are full!$R;Come back with space!$R;", ASAGI);
            }
            // gift: Star Firework (Seven-Color Smoke), guarded by Completed set right after
            ctx.give_item(10048565, 1, 0, 0)?;
            return set(ctx, Natsumatsuri::Completed);
        }
        if has(ctx, Natsumatsuri::FireworksPrepared)? {
            ctx.say_t(
                131,
                "Are you ready for the fireworks?$R;$RLet's count down!$R;",
                ASAGI,
            )?;
            ctx.say_t(131, "3...$R;$P2...$R;$P1...$R;", ASAGI)?;
            ctx.wait(2000)?;
            ctx.say_t(131, "BOOM! CRACKLE! SPARKLE!$R;$R...The night sky explodes$R;in a shower of colors!$R;$PRed, blue, gold, green...$R;Each burst more beautiful$R;than the last!$R;", ASAGI)?;
            ctx.wait(1500)?;
            ctx.say_t(
                131,
                "...Wasn't that amazing?$R;$RThat's the grand finale$R;of our summer festival!$R;",
                ASAGI,
            )?;
            return set(ctx, Natsumatsuri::WatchedFireworks);
        }
        if has(ctx, Natsumatsuri::GotYukata)? {
            ctx.say_t(131, "You look great in that!$R;$RNow we're ready for the$R;main event...$R;$PFIREWORKS!$R;$RTalk to me when you're ready$R;to watch the show!$R;", ASAGI)?;
            return set(ctx, Natsumatsuri::FireworksPrepared);
        }
        if has(ctx, Natsumatsuri::GotMask)? {
            ctx.say_t(131, "Nice fox mask!$R;$RYou know what would go$R;perfectly with that?$R;$PA traditional festival outfit!$R;$PHere, try this on!$R;", ASAGI)?;
            if ctx.item_free_slot_count()? < 1 {
                return ctx.say_t(131, "Your bags are full!$R;Make some space!$R;", ASAGI);
            }
            // gift: Fountain Firework (3-Shot), guarded by GotYukata set right after
            ctx.give_item(10048553, 1, 0, 0)?;
            return set(ctx, Natsumatsuri::GotYukata);
        }
        if has(ctx, Natsumatsuri::GotShavedIce)? {
            return ctx.say_t(131, "Refreshed from the shaved ice?$R;$RNext up, the mask booth!$R;$PTalk to Rokey in Downtown$R;to try your hand at the mask game!$R;", ASAGI);
        }
        if has(ctx, Natsumatsuri::ScoopedGoldfish)? {
            return ctx.say_t(131, "You caught a goldfish!$R;$RNow how about some$R;refreshing shaved ice?$R;$PTalk to the vendor in Downtown!$R;", ASAGI);
        }
        if has(ctx, Natsumatsuri::GoldfishStarted)? {
            return ctx.say_t(
                131,
                "How's the goldfish scooping?$R;$RDid you catch one yet?$R;",
                ASAGI,
            );
        }
        if has(ctx, Natsumatsuri::TalkedToAsagi)? {
            return ctx.say_t(131, "First, try the goldfish$R;scooping game in Downtown!$R;$PTalk to Rokey down there!$R;", ASAGI);
        }
        ctx.say_t(131, "Welcome to the Summer Festival!$R;$RI'm Asagi! I'm here to make sure$R;everyone has the best time!$R;$PThere's so much to do tonight:$R;goldfish scooping, shaved ice,$R;masks, and of course... fireworks!$R;", ASAGI)?;
        ctx.say_t(131, "Want to experience$R;the full festival?$R;$PI'll guide you through$R;all the best activities!$R;", ASAGI)?;
        if ctx
            .select(
                "Join the festival?",
                "",
                &["Let's go!", "I'll explore on my own"],
            )
            .await?
            != 1
        {
            return ctx.say_t(
                131,
                "No problem! Just come$R;talk to me whenever!$R;",
                ASAGI,
            );
        }
        ctx.say_t(131, "Great spirit!$R;$PFirst up: goldfish scooping!$R;Head to Downtown and talk$R;to Rokey at the festival booth!$R;$RIt's so much fun!$R;", ASAGI)?;
        set(ctx, Natsumatsuri::Started)?;
        set(ctx, Natsumatsuri::TalkedToAsagi)
    })
}

/// Rokey (18001854), Acropolis Downtown (map 10024000): Summer Festival goldfish scooping (100 gold a try), shaved
/// ice and the mask game.
pub const ROKEY_FESTIVAL_BOOTH: EventDef = event_def(
    18001854,
    "Script.M10024000.S18001854",
    EventKind::Npc,
    rokey,
);

const FISH: [&str; 3] = [
    "The big red one!",
    "The tiny golden one!",
    "The spotted one!",
];

/// Says the catch line for fish choice `fish` (1 to 3); any other choice says nothing.
fn caught(ctx: &mut ScriptCtx, fish: u8) -> ScriptResult {
    let line = match fish {
        1 => "Scoop...!$R;$RGOT IT! A big red goldfish!$R;What a beauty!$R;",
        2 => "Scoop...!$R;$RGOT IT! A tiny golden one!$R;It's shimmering!$R;",
        3 => "Scoop...!$R;$RGOT IT! A spotted one!$R;Rare pattern!$R;",
        _ => return Ok(()),
    };
    ctx.say_t(131, line, ROKEY)
}

fn rokey(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if has(ctx, Natsumatsuri::GotMask)? {
            return ctx.say_t(
                131,
                "Looking good with that mask!$R;Go talk to Asagi in Uptown!$R;",
                ROKEY,
            );
        }
        if has(ctx, Natsumatsuri::GotShavedIce)? {
            ctx.say_t(131, "Had your shaved ice?$R;$RNow try the mask game!$R;$PIt's simple: pick a mask$R;and it's yours!$R;", ROKEY)?;
            ctx.say_t(131, "Which mask catches your eye?$R;", ROKEY)?;
            match ctx
                .select(
                    "Choose a mask!",
                    "",
                    &["Fox mask!", "Cat mask!", "Tengu mask!"],
                )
                .await?
            {
                1 => ctx.say_t(131, "The fox mask! A classic!$R;Very mystical!$R;", ROKEY)?,
                2 => ctx.say_t(131, "Cat mask! Cute and playful!$R;", ROKEY)?,
                3 => ctx.say_t(131, "Tengu mask! Bold choice!$R;You've got guts!$R;", ROKEY)?,
                _ => {}
            }
            ctx.say_t(131, "Here you go! Wear it with pride!$R;$PNow head back to Asagi in Uptown!$R;The fireworks are almost starting!$R;", ROKEY)?;
            return set(ctx, Natsumatsuri::GotMask);
        }
        if has(ctx, Natsumatsuri::ScoopedGoldfish)? {
            ctx.say_t(131, "Nice catch earlier!$R;$RWant some shaved ice?$R;Perfect for a hot summer night!$R;", ROKEY)?;
            if ctx
                .select(
                    "Get shaved ice?",
                    "",
                    &["Strawberry please!", "Blue Hawaii!", "Melon!"],
                )
                .await?
                > 0
            {
                ctx.say_t(
                    131,
                    "Here you go!$R;$R*crunch crunch*$R;$PCold and delicious!$R;",
                    ROKEY,
                )?;
                set(ctx, Natsumatsuri::GotShavedIce)?;
            }
            return Ok(());
        }
        if has(ctx, Natsumatsuri::GoldfishStarted)? {
            ctx.say_t(
                131,
                "Ready to try again?$R;$RThe goldfish are waiting!$R;",
                ROKEY,
            )?;
            ctx.say_t(
                131,
                "Watch carefully...$R;There! Which one do you want?$R;",
                ROKEY,
            )?;
            let fish = ctx.select("Scoop which fish?", "", &FISH).await?;
            if ctx.random(0, 99)? < 60 {
                caught(ctx, fish)?;
                ctx.say_t(
                    131,
                    "Nice catch!$R;You're a natural!$R;$PHow about some shaved ice next?$R;",
                    ROKEY,
                )?;
                return set(ctx, Natsumatsuri::ScoopedGoldfish);
            }
            return ctx.say_t(
                131,
                "Scoop...!$R;$R...Snap! The paper broke!$R;The fish got away!$R;$PTry again!$R;",
                ROKEY,
            );
        }
        if !has(ctx, Natsumatsuri::TalkedToAsagi)? {
            return ctx.say_t(
                131,
                "Hey! Welcome to the festival!$R;$RGo talk to Asagi in Uptown$R;to get started!$R;",
                ROKEY,
            );
        }
        ctx.say_t(131, "Hey hey! Welcome to the$R;goldfish scooping booth!$R;$RWant to try your luck?$R;Just 100G per try!$R;", ROKEY)?;
        if ctx
            .select(
                "Try goldfish scooping? (100G)",
                "",
                &["Let's do it!", "Maybe later"],
            )
            .await?
            != 1
        {
            return ctx.say_t(131, "Come back anytime!$R;", ROKEY);
        }
        // The fee is read and taken in one step after the menu.
        let paid = ctx.pc_mut(|pc| {
            if pc.gold() < 100 {
                return false;
            }
            pc.set_gold(pc.gold() - 100);
            true
        })?;
        if !paid {
            return ctx.say_t(131, "Not enough gold!$R;You need 100G to play!$R;", ROKEY);
        }
        ctx.play_sound(2040, false, 100, 50)?;
        ctx.say_t(
            131,
            "Here's your paper scoop!$R;$PNow... which fish?$R;",
            ROKEY,
        )?;
        let target = ctx.select("Which fish?", "", &FISH).await?;
        if ctx.random(0, 99)? < 60 {
            caught(ctx, target)?;
            ctx.say_t(
                131,
                "Beginner's luck! Amazing!$R;$PHow about some shaved ice$R;to celebrate?$R;",
                ROKEY,
            )?;
            set(ctx, Natsumatsuri::GoldfishStarted)?;
            return set(ctx, Natsumatsuri::ScoopedGoldfish);
        }
        ctx.say_t(131, "Scoop...!$R;$R...Snap! The paper broke!$R;Better luck next time!$R;$PCome try again!$R;", ROKEY)?;
        set(ctx, Natsumatsuri::GoldfishStarted)
    })
}

// ---- Valentine (map 10023000) -----------------------------------------------------------------------------------

const HEART_CAKE: u32 = 10049650;

/// The lines of one Valentine NPC who takes a Heart Chocolate Cake for a gift.
struct Confession {
    speaker: &'static str,
    done: &'static str,
    ask: &'static str,
    seen: &'static str,
    give: &'static str,
    moved: &'static str,
    thanks: &'static str,
    full: &'static str,
    bye: &'static str,
    declined: &'static str,
    empty: &'static str,
    idle: &'static str,
    gift: (u32, u16),
    /// Titus pauses for a second between his two thank-you lines.
    pause: bool,
}

/// Shared flow of Belial, Emil and Titus: the Heart Chocolate Cake for their gift, which sets ConfessionSucceeded.
async fn confession(ctx: &mut ScriptCtx, c: &Confession) -> ScriptResult {
    if has(ctx, Valentine::GotReward)? {
        return ctx.say_t(131, c.done, c.speaker);
    }
    if !has(ctx, Valentine::GaveChocolate)? {
        return ctx.say_t(131, c.idle, c.speaker);
    }
    ctx.say_t(131, c.ask, c.speaker)?;
    if ctx.count_item(HEART_CAKE)? < 1 {
        return ctx.say_t(131, c.empty, c.speaker);
    }
    ctx.say_t(131, c.seen, c.speaker)?;
    if ctx
        .select(
            "Give the chocolate?",
            "",
            &[c.give, "Actually, never mind..."],
        )
        .await?
        != 1
    {
        return ctx.say_t(131, c.declined, c.speaker);
    }
    // security: the cake stays with the PC when the bags are full, and is traded for the gift in one step after
    // the menu
    let traded = ctx.item_free_slot_count()? >= 1 && ctx.exchange(&[(HEART_CAKE, 1)], &[c.gift])?;
    if !traded && ctx.count_item(HEART_CAKE)? < 1 {
        return Ok(());
    }
    ctx.say_t(131, c.moved, c.speaker)?;
    if c.pause {
        ctx.wait(1000)?;
    }
    ctx.say_t(131, c.thanks, c.speaker)?;
    if !traded {
        return ctx.say_t(131, c.full, c.speaker);
    }
    set(ctx, Valentine::ConfessionSucceeded)?;
    ctx.say_t(131, c.bye, c.speaker)
}

const BELIAL_LINES: Confession = Confession {
    speaker: "Belial",
    done: "Ah, what a splendid day...$R;Valentine's Day truly brings out$R;the beauty in everyone.$R;",
    ask: "Oh my... Have you come$R;to confess your love to me?$R;",
    seen: "A Heart Chocolate Cake...$R;$RHow exquisite! The craftsmanship,$R;the aroma... truly a work of art!$R;",
    give: "I made this especially for you!",
    moved: "I am deeply moved!$R;$RTo receive such a heartfelt gift...$R;You have excellent taste, my dear.$R;",
    thanks: "Allow me to reciprocate$R;with a small token of my affection.$R;",
    full: "Oh dear, your bags are full.$R;Do come back with some space!$R;",
    bye: "May love continue to bless you!$R;Do give Cupid my regards!$R;",
    declined: "Playing hard to get?$R;How delightful! I'll be waiting...$R;",
    empty: "You wish to confess but$R;bring no offering?$R;$PSee Cupid in Downtown for help!$R;",
    idle: "Greetings, beautiful soul!$R;$RValentine's Day is the perfect time$R;to express one's deepest feelings...$R;$PDon't you agree?$R;",
    // Miracle Chocolate Cake (by Tita)
    gift: (10049652, 1),
    pause: false,
};

/// Belial (13000056), Acropolis Uptown (map 10023000): takes a Heart Chocolate Cake for a Miracle Chocolate Cake.
pub const BELIAL: EventDef = event_def(
    13000056,
    "Script.M10023000.S13000056",
    EventKind::Npc,
    belial,
);

fn belial(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(confession(ctx, &BELIAL_LINES))
}

const EMIL_LINES: Confession = Confession {
    speaker: "Emil",
    done: "Ah, hello again!$R;Valentine's Day sure is exciting!$R;$RI got so many chocolates this year...$R;I don't know what to do with them all!$R;",
    ask: "Oh? Is that...$R;$R...a chocolate? For me!?$R;",
    seen: "Wow! A Heart Chocolate Cake!$R;$RSomeone actually made this for me...$R;I'm so happy!$R;",
    give: "Here, I made this for you!",
    moved: "Thank you so much!$R;$RI'll treasure this forever!$R;$P...Well, I'll eat it eventually,$R;but I'll treasure the memory!$R;",
    thanks: "Here, please take this$R;as a token of my gratitude!$R;",
    full: "Oh, your bags seem full...$R;Come back with some space!$R;",
    bye: "Happy Valentine's Day!$R;Go tell Cupid the good news!$R;",
    declined: "Oh... I see...$R;Well, if you change your mind!$R;",
    empty: "Hmm? You don't seem to have$R;a chocolate to give me...$R;$PTalk to Cupid in Downtown$R;if you need help making one!$R;",
    idle: "Hello there!$R;$RWhat a lovely Valentine's Day!$R;The whole town feels so warm...$R;",
    // Emil Chocolate x3
    gift: (10009203, 3),
    pause: false,
};

/// Emil (13000063), Acropolis Uptown (map 10023000): takes a Heart Chocolate Cake for three Emil Chocolates.
pub const EMIL: EventDef = event_def(13000063, "Script.M10023000.S13000063", EventKind::Npc, emil);

fn emil(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(confession(ctx, &EMIL_LINES))
}

const FAN_GIRL: &str = "Emil Fan Girl";
const RIBBON: u32 = 10009280;

/// Emil Fan Girl (13000059), Acropolis Uptown (map 10023000): a ribbon for three Chocolates.
pub const EMIL_FAN_GIRL: EventDef = event_def(
    13000059,
    "Script.M10023000.S13000059",
    EventKind::Npc,
    emil_fan_girl,
);

fn emil_fan_girl(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if has(ctx, Valentine::FanQuestDone)? {
            return ctx.say_t(
                131,
                "Thanks to you, I managed to$R;give Emil my chocolate!$R;$RHe seemed so happy!$R;",
                FAN_GIRL,
            );
        }
        if has(ctx, Valentine::FanQuestStarted)? {
            ctx.say_t(
                131,
                "Did you find a pretty ribbon?$R;$RI need it to wrap my chocolate!$R;",
                FAN_GIRL,
            )?;
            if ctx.count_item(RIBBON)? >= 1 {
                // security: the ribbon stays with the PC when the bags are full, and is traded for the Chocolates
                // in one step
                let traded = ctx.item_free_slot_count()? >= 1
                    && ctx.exchange(&[(RIBBON, 1)], &[(10009200, 3)])?;
                if !traded && ctx.count_item(RIBBON)? < 1 {
                    return Ok(());
                }
                ctx.say_t(131, "Oh, this is perfect!$R;$RNow I can wrap my chocolate$R;and give it to Emil!$R;$PThank you so much!$R;Here, take this as thanks!$R;", FAN_GIRL)?;
                if !traded {
                    return ctx.say_t(
                        131,
                        "Oh, your bags are full...$R;Come back later for your reward!$R;",
                        FAN_GIRL,
                    );
                }
                return set(ctx, Valentine::FanQuestDone);
            }
            return ctx.say_t(
                131,
                "You can find ribbons by$R;defeating monsters around town...$R;$PPlease hurry!$R;",
                FAN_GIRL,
            );
        }
        ctx.say_t(131, "Kyaaah! Emil is so dreamy!$R;$RI want to give him chocolate,$R;but I'm too nervous...$R;", FAN_GIRL)?;
        if ctx
            .select("Help her?", "", &["Want me to help?", "Good luck!"])
            .await?
            == 1
        {
            ctx.say_t(131, "Really!? You'd help me!?$R;$PI made chocolate, but I need$R;a pretty ribbon to wrap it!$R;$PCould you find one for me?$R;I think monsters sometimes drop them...$R;", FAN_GIRL)?;
            return set(ctx, Valentine::FanQuestStarted);
        }
        ctx.say_t(131, "Th-thanks...$R;I'll try my best!$R;", FAN_GIRL)
    })
}

const TITUS_LINES: Confession = Confession {
    speaker: "Titus",
    done: "Hmph... Valentine's Day, huh?$R;I suppose it's not bad...$R;...getting all these chocolates.$R;",
    ask: "What do you want?$R;$R...Huh? A chocolate?$R;",
    seen: "...Is that handmade?$R;$RI can tell from the shape...$R;Someone put their heart into this.$R;",
    give: "Please accept this!",
    moved: "......$R;$R...Fine. I'll accept it.$R;$PDon't get the wrong idea!$R;I just... don't want it to go to waste.$R;",
    thanks: "...Here. Take this.$R;It's not a big deal or anything.$R;",
    full: "...Your bags are full.$R;Come back with space.$R;",
    bye: "...Now go.$R;And... thanks.$R;",
    declined: "Tch. Make up your mind.$R;",
    empty: "You came empty-handed?$R;Don't waste my time.$R;",
    idle: "What are you staring at?$R;$R...Valentine's Day? So what?$R;It's just another day.$R;",
    // Miracle Chocolate Cake
    gift: (10049651, 1),
    pause: true,
};

/// Titus (13000055), Acropolis Uptown (map 10023000): takes a Heart Chocolate Cake for a Miracle Chocolate Cake.
pub const TITUS: EventDef = event_def(
    13000055,
    "Script.M10023000.S13000055",
    EventKind::Npc,
    titus,
);

fn titus(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(confession(ctx, &TITUS_LINES))
}

pub static EVENTS: &[EventDef] = &[
    GREEDY_GUIDE,
    YUNO_SHRINE_MAIDEN,
    ASAGI_FESTIVAL_GUIDE,
    ROKEY_FESTIVAL_BOOTH,
    BELIAL,
    EMIL,
    EMIL_FAN_GIRL,
    TITUS,
];
