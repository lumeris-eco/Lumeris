//! Seasonal events: the Courage Contest vice captain (Uptown), the Easter egg hunt (Uptown), the Fireworks Festival
//! marionettes (Tiny Island) and the Halloween NPCs of Downtown, Utena Lake and the Northern Magic Academy.

use futures::future::BoxFuture;
use lumeris_db::actor::MaskFlags;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::{Easter, Hanabi1, Obake, Wsj};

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

// ---- Courage Contest: Vice Captain Mishia (18000014) ------------------------------------------------------------

const MISHIA: &str = "Vice Captain Mishia";

/// Vice Officer Messia (18000014), Acropolis Uptown (map 10023000): haunted house story end and its two gifts.
pub const VICE_OFFICER_MESSIA: EventDef =
    event_def(18000014, "Script.M10023000.S18000014", EventKind::Npc, vice_officer_messia);

fn vice_officer_messia(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if has(ctx, Obake::SecondRun)? {
            if has(ctx, Obake::Completed2)? {
                let name = pc_name(ctx)?;
                return ctx.say_t(131, &format!("Once I become a captain,$R;I'll welcome {name}$R;into the Mystery Squad$R;with special treatment,$R;so cheer me on!$R;"), MISHIA);
            }
            if has(ctx, Obake::Completed)? {
                ctx.say_t(131, "You have such a$R;refreshed look on your face.$R;What happened to that$R;ghost-like girl?$R;", MISHIA)?;
                ctx.say_npc_t(0, 65535, "(Told her about what happened$R;with that young girl earlier......)$R;", " ")?;
                ctx.say_t(131, "So that's what happened.$R;", MISHIA)?;
                ctx.say_npc_t(0, 65535, "That young girl$R;had a somehow satisfied$R;smile, and$R;said goodbye to me.$R;", " ")?;
                ctx.say_t(131, "I see.$R;What a somewhat sad story.$R;$POh?$R;What's that thing$R;you have in your hand?$R;It's so beautiful.$R;", MISHIA)?;
                ctx.play_sound(2684, false, 100, 50)?;
                ctx.say_npc_t(0, 65535, "(In my hand was$R;a hair ornament that$R;shimmered like a rainbow)$R;$P(When did I start$R;holding this?)$R;$P(Could this be the$R;\"little gift\" she$R;mentioned?)$R;$P(Looking at the rainbow shimmer$R;I'm reminded of that girl's$R;calm eyes)$R;$P(Where did that girl go?$R;Did she mean to another house$R;or......)$R;", " ")?;
                ctx.say_t(131, "Oh my, you're making such$R;a happy face.$R;$P......Did something happen?$R;$P......Well, that's fine.$R;$PIt's better to keep things like$R;that$R;tucked away in your own heart.$R;", MISHIA)?;
                ctx.say_t(131, "The fact that there was a real ghost$R;is great publicity.$R;I don't know if she's still$R;there or not.$R;But I'll make this haunted house$R;a huge success!$R;$PHohoho!$R;$PI'll definitely become$R;a captain!$R;", MISHIA)?;
                let name = pc_name(ctx)?;
                ctx.say_t(131, &format!("Once I become a captain,$R;I'll welcome {name}$R;into the Mystery Squad$R;with special treatment,$R;so cheer me on!$R;"), MISHIA)?;
                // gift: the rainbow hair ornament, guarded by Completed2 set right after it
                ctx.give_item(50100550, 1, 0, 0)?;
                set(ctx, Obake::Completed2)?;
            }
            return Ok(());
        }
        if has(ctx, Obake::FirstRun)? {
            ctx.say_t(131, "If anything happens,$R;feel free to tell me anything.$R;I want to make this haunted house$R;a success no matter what.$R;I don't want$R;weird rumors to spread either.$R;", MISHIA)?;
            ctx.say_t(131, "The younger sister's name is$R;Eris Lily.$R;It seems some really strong feelings$R;are still lingering, you know.$R;", MISHIA)?;
            // gift: one 50057000 for the second run, guarded by SecondRun set right after it
            ctx.give_item(50057000, 1, 0, 0)?;
            return set(ctx, Obake::SecondRun);
        }
        ctx.say_npc_t(0, 0, "......$R;", "")
    })
}

// ---- Easter egg hunt (map 10023000) -----------------------------------------------------------------------------

const MINNIE_DU_ALMA: &str = "Minnie Du Alma";
const DUMPTY: &str = "Dumpty";

/// Minnie (18001580), Acropolis Uptown (map 10023000): first egg guardian, a riddle.
pub const MINNIE: EventDef = event_def(18001580, "Script.M10023000.S18001580", EventKind::Npc, minnie);

fn minnie(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !has(ctx, Easter::EggMakingStarted)? {
            return ctx.say_t(131, "Hello! Are you here for$R;the egg hunt?$R;$PTalk to Dumpty first!$R;", "Minnie");
        }
        if has(ctx, Easter::FoundEgg1)? {
            return ctx.say_t(131, "You already found my egg!$R;Good luck with the others!$R;", "Minnie");
        }
        ctx.say_t(131, "Oh! An egg hunter!$R;$RI'm guarding one of the$R;Easter eggs!$R;$PIf you can answer my riddle,$R;I'll give it to you!$R;", "Minnie")?;
        ctx.say_t(131, "Here's my riddle:$R;$P\"I have no wings but I can fly.$R;I have no eyes but I can cry.$R;What am I?\"$R;", "Minnie")?;
        if ctx.select("Answer?", "", &["A cloud!", "A bird!", "The wind!"]).await? == 1 {
            ctx.say_t(131, "Correct! A cloud!$R;$RYou're so smart!$R;Here's your egg!$R;", "Minnie")?;
            set(ctx, Easter::FoundEgg1)?;
            ctx.say_t(131, "That's 1 egg found!$R;Keep going!$R;", "Minnie")
        } else {
            ctx.say_t(131, "Hmm, that's not right...$R;$RTry again next time!$R;Think about something in the sky...$R;", "Minnie")
        }
    })
}

/// Minnie du Alma (18001581), Acropolis Uptown (map 10023000): second egg guardian, a number guess.
pub const MINNIE_DU_ALMA_1: EventDef =
    event_def(18001581, "Script.M10023000.S18001581", EventKind::Npc, minnie_du_alma_1);

fn minnie_du_alma_1(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !has(ctx, Easter::EggMakingStarted)? {
            return ctx.say_t(131, "La la la~$R;I'm guarding an egg!$R;$PTalk to Dumpty to start$R;the egg hunt!$R;", MINNIE_DU_ALMA);
        }
        if has(ctx, Easter::FoundEgg2)? {
            return ctx.say_t(131, "You got my egg already!$R;Go find the others!$R;", MINNIE_DU_ALMA);
        }
        ctx.say_t(131, "La la la~$R;Want my Easter egg?$R;$PYou'll have to play my game first!$R;", MINNIE_DU_ALMA)?;
        ctx.say_t(131, "I'm thinking of a number$R;between 1 and 3!$R;$PGuess it right and the$R;egg is yours!$R;", MINNIE_DU_ALMA)?;
        // the draw stays within the three offered choices, so every round can be won
        let answer = ctx.random(1, 3)?;
        let guess = ctx.select("Pick a number!", "", &["1!", "2!", "3!"]).await?;
        if i32::from(guess) == answer {
            ctx.say_t(131, &format!("Yes! That's it!$R;$RYou guessed {answer}!$R;Here's your egg!$R;"), MINNIE_DU_ALMA)?;
            set(ctx, Easter::FoundEgg2)
        } else {
            ctx.say_t(131, &format!("Nope! The answer was {answer}!$R;$RBetter luck next time!$R;Come try again!$R;"), MINNIE_DU_ALMA)
        }
    })
}

/// Minnie du Alma (18001582), Acropolis Uptown (map 10023000): third egg guardian, trades the egg for a Chocolate.
pub const MINNIE_DU_ALMA_2: EventDef =
    event_def(18001582, "Script.M10023000.S18001582", EventKind::Npc, minnie_du_alma_2);

fn minnie_du_alma_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !has(ctx, Easter::EggMakingStarted)? {
            return ctx.say_t(131, "Bzz... I'm watching this egg...$R;Go see Dumpty first!$R;", MINNIE_DU_ALMA);
        }
        if has(ctx, Easter::FoundEgg3)? {
            return ctx.say_t(131, "My egg is gone!$R;Oh wait, you have it! Hehe!$R;", MINNIE_DU_ALMA);
        }
        ctx.say_t(131, "Bzz bzz! Hello!$R;$PI have an Easter egg but$R;you can only have it$R;if you do something for me!$R;", MINNIE_DU_ALMA)?;
        ctx.say_t(131, "I'm so hungry...$R;Could you bring me$R;something sweet to eat?$R;$PA Chocolate would be perfect!$R;", MINNIE_DU_ALMA)?;
        if ctx.count_item(10009200)? >= 1
            && ctx.select("Give a Chocolate?", "", &["Here you go!", "I'll keep mine..."]).await? == 1
        {
            // security: the Chocolate is taken after the menu; a missing one ends the script before the egg flag
            ctx.take_item(10009200, 1)?;
            ctx.say_t(131, "Yummy! Thank you!$R;$RHere's your egg!$R;You earned it!$R;", MINNIE_DU_ALMA)?;
            return set(ctx, Easter::FoundEgg3);
        }
        ctx.say_t(131, "Bring me a Chocolate$R;and the egg is yours!$R;$PYou can find Chocolates from$R;monsters or shops!$R;", MINNIE_DU_ALMA)
    })
}

/// Minnie du Alma (18001583), Acropolis Uptown (map 10023000): fourth egg guardian, make her laugh.
pub const MINNIE_DU_ALMA_3: EventDef =
    event_def(18001583, "Script.M10023000.S18001583", EventKind::Npc, minnie_du_alma_3);

fn minnie_du_alma_3(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !has(ctx, Easter::EggMakingStarted)? {
            return ctx.say_t(131, "Shh! I'm hiding an egg!$R;Go see Dumpty first!$R;", MINNIE_DU_ALMA);
        }
        if has(ctx, Easter::FoundEgg4)? {
            return ctx.say_t(131, "You already found my egg!$R;I'm a terrible hider...$R;", MINNIE_DU_ALMA);
        }
        ctx.say_t(131, "Oh! You found me!$R;$PI'm supposed to be hiding$R;up high like a bird...$R;$PBut I'm scared of heights!$R;", MINNIE_DU_ALMA)?;
        ctx.say_t(131, "Tell you what...$R;If you can make me laugh,$R;I'll give you the egg!$R;", MINNIE_DU_ALMA)?;
        match ctx.select("Make her laugh?", "", &["Tell a joke", "Make a funny face", "Do a silly dance"]).await? {
            1 => {
                ctx.say_t(131, "\"Why did the egg go to school?\"$R;$R\"...To get egg-ucated!\"$R;", "You")?;
                ctx.say_t(131, "Pff...$R;$RAHAHAHAHA!$R;That's terrible! I love it!$R;", MINNIE_DU_ALMA)?;
            }
            2 => {
                ctx.say_t(131, "*Makes the silliest face possible*$R;", "You")?;
                ctx.say_t(131, "Pfft...$R;$RAHAHA! Your face!$R;I can't stop laughing!$R;", MINNIE_DU_ALMA)?;
            }
            3 => {
                ctx.say_t(131, "*Does the chicken dance*$R;", "You")?;
                ctx.say_t(131, "Oh my...$R;$RAHAHAHA!$R;You look like a real chicken!$R;", MINNIE_DU_ALMA)?;
            }
            _ => {}
        }
        ctx.say_t(131, "Hehe... okay okay!$R;You earned it! Here's the egg!$R;", MINNIE_DU_ALMA)?;
        set(ctx, Easter::FoundEgg4)
    })
}

/// Minnie du Alma (18001584), Acropolis Uptown (map 10023000): last egg guardian, keep her company.
pub const MINNIE_DU_ALMA_4: EventDef =
    event_def(18001584, "Script.M10023000.S18001584", EventKind::Npc, minnie_du_alma_4);

fn minnie_du_alma_4(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !has(ctx, Easter::EggMakingStarted)? {
            return ctx.say_t(131, "...Don't mind me...$R;Just hiding an egg...$R;$PGo see Dumpty if you want$R;to join the hunt.$R;", MINNIE_DU_ALMA);
        }
        if has(ctx, Easter::FoundEgg5)? {
            return ctx.say_t(131, "You found the last egg...$R;Congratulations...$R;", MINNIE_DU_ALMA);
        }
        ctx.say_t(131, "...Oh. You found me.$R;$PI'm the last egg guardian...$R;The darkest corner, they said...$R;$PI don't like the dark either...$R;", MINNIE_DU_ALMA)?;
        ctx.say_t(131, "...I'll give you the egg.$R;But only if you promise$R;to keep me company for a moment.$R;", MINNIE_DU_ALMA)?;
        if ctx.select("Keep her company?", "", &["Of course! Let's chat!", "Sorry, I'm in a hurry"]).await? != 1 {
            return ctx.say_t(131, "...I see...$R;Come back when you have time...$R;", MINNIE_DU_ALMA);
        }
        ctx.say_t(131, "...Thank you.$R;$P...$R;$R...It's nice having someone here.$R;", MINNIE_DU_ALMA)?;
        ctx.wait(2000)?;
        ctx.say_t(131, "...You know what?$R;Easter is about new beginnings.$R;$PNew friends, new adventures...$R;$RI think... meeting you$R;is my Easter miracle.$R;", MINNIE_DU_ALMA)?;
        ctx.say_t(131, "...Here. The last egg.$R;You deserve it.$R;$P...Happy Easter.$R;", MINNIE_DU_ALMA)?;
        set(ctx, Easter::FoundEgg5)?;
        ctx.say_t(131, "Go tell Dumpty you found$R;all the eggs!$R;", MINNIE_DU_ALMA)
    })
}

/// Troubled Dumpty (18001579), Acropolis Uptown (map 10023000): starts the egg hunt, counts the eggs, gives the prize.
pub const TROUBLED_DUMPTY: EventDef =
    event_def(18001579, "Script.M10023000.S18001579", EventKind::Npc, troubled_dumpty);

fn troubled_dumpty(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if has(ctx, Easter::GotReward)? {
            return ctx.say_t(131, "Happy Easter!$R;Thanks for finding all the eggs!$R;$PThe Easter Bunny is so proud of you!$R;", DUMPTY);
        }
        if has(ctx, Easter::AllEggsFound)? {
            ctx.say_t(131, "You found ALL the eggs!?$R;$RAmazing! You're incredible!$R;$PThe Easter Bunny left this$R;special gift just for you!$R;", DUMPTY)?;
            if ctx.item_free_slot_count()? < 1 {
                return ctx.say_t(131, "Your bags are full!$R;Make some space first!$R;", DUMPTY);
            }
            // gift: one Star Firework, guarded by GotReward set right after it
            ctx.give_item(10048562, 1, 0, 0)?;
            set(ctx, Easter::GotReward)?;
            return ctx.say_t(131, "Here! A special Star Firework!$R;Use it to celebrate Easter!$R;$PHappy Easter, friend!$R;", DUMPTY);
        }
        if has(ctx, Easter::EggMakingStarted)? {
            let eggs = [Easter::FoundEgg1, Easter::FoundEgg2, Easter::FoundEgg3, Easter::FoundEgg4, Easter::FoundEgg5];
            let mut found = 0;
            for e in eggs {
                if has(ctx, e)? {
                    found += 1;
                }
            }
            if found >= 5 {
                ctx.say_t(131, "Let me count...$R;$R...1...2...3...4...5!$R;$PYou found ALL of them!$R;Every single Easter egg!$R;", DUMPTY)?;
                return set(ctx, Easter::AllEggsFound);
            }
            ctx.say_t(131, &format!("How's the egg hunt going?$R;$RYou've found {found} out of 5 eggs!$R;$P{} more to go!$R;", 5 - found), DUMPTY)?;
            if !has(ctx, Easter::FoundEgg1)? {
                ctx.say_t(131, "Hint: One egg is hiding near$R;water in the south...$R;", DUMPTY)?;
            } else if !has(ctx, Easter::FoundEgg2)? {
                ctx.say_t(131, "Hint: Look for one behind$R;something sweet in town...$R;", DUMPTY)?;
            } else if !has(ctx, Easter::FoundEgg3)? {
                ctx.say_t(131, "Hint: One is playing with$R;the animals in the fields...$R;", DUMPTY)?;
            } else if !has(ctx, Easter::FoundEgg4)? {
                ctx.say_t(131, "Hint: One is high up where$R;the birds rest...$R;", DUMPTY)?;
            } else if !has(ctx, Easter::FoundEgg5)? {
                ctx.say_t(131, "Hint: The last one is hiding$R;in the darkest corner...$R;", DUMPTY)?;
            }
            return Ok(());
        }
        if has(ctx, Easter::TalkedToDumpty)? {
            ctx.say_t(131, "Ready to start the egg hunt?$R;$RThe Easter Bunny hid 5 eggs$R;around town!$R;$PEach egg is guarded by one$R;of our helpers. Talk to them$R;to find the eggs!$R;", DUMPTY)?;
            return set(ctx, Easter::EggMakingStarted);
        }
        ctx.say_t(131, "Happy Easter! Happy Easter!$R;$RI'm Dumpty! The Easter Bunny's$R;best helper!$R;$PEvery year, the Easter Bunny$R;hides colorful eggs around town$R;for everyone to find!$R;", DUMPTY)?;
        ctx.say_t(131, "Would you like to join$R;this year's Easter Egg Hunt?$R;$PFind all 5 hidden eggs and$R;you'll get a special prize!$R;", DUMPTY)?;
        if ctx.select("Join the egg hunt?", "", &["Let's do it!", "Not right now"]).await? != 1 {
            return ctx.say_t(131, "Okay! Come back anytime!$R;The eggs aren't going anywhere!$R;$P...Well, I hope not!$R;", DUMPTY);
        }
        ctx.say_t(131, "Yay! Let me explain!$R;$PThe Easter Bunny hid 5 eggs$R;all around town.$R;$PEach one is guarded by a helper.$R;Talk to them and solve their$R;puzzle to get the egg!$R;$RGood luck!$R;", DUMPTY)?;
        set(ctx, Easter::Started)?;
        set(ctx, Easter::TalkedToDumpty)
    })
}

// ---- Fireworks Festival (map 10071000) --------------------------------------------------------------------------

/// Marionette Beryl (11000729), Tiny Island (map 10071000): gives the festival souvenir fireworks.
pub const MARIONETTE_BERYL: EventDef =
    event_def(11000729, "Script.M10071000.S11000729", EventKind::Npc, marionette_beryl);

fn marionette_beryl(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if has(ctx, Hanabi1::GotFoxHaori)? {
            return ctx.say_t(131, "That fox haori looks$R;wonderful on you!$R;$PEnjoy the rest of the festival!$R;", "Beryl");
        }
        if has(ctx, Hanabi1::GotHanten)? {
            ctx.say_t(131, "You've experienced the whole festival!$R;$RI have one more surprise for you!$R;$PA special souvenir from$R;tonight's celebration!$R;", "Beryl")?;
            if ctx.select("Accept the souvenir?", "", &["Thank you!", "I'm fine"]).await? != 1 {
                return ctx.say_t(131, "Oh, don't be shy!$R;Come back when you want it!$R;", "Beryl");
            }
            // security: the souvenir flag is read again after the menu, so the fireworks are handed out once
            if has(ctx, Hanabi1::GotFoxHaori)? {
                return Ok(());
            }
            if ctx.item_free_slot_count()? < 1 {
                return ctx.say_t(131, "Your bags are full!$R;Make some space and come back!$R;", "Beryl");
            }
            // gift: one Love-Love Fireworks, guarded by GotFoxHaori set right after it
            ctx.give_item(10048554, 1, 0, 0)?;
            set(ctx, Hanabi1::GotFoxHaori)?;
            return ctx.say_t(131, "Here! Special Love-Love Fireworks!$R;$RUse them to light up the sky$R;and remember this night!$R;", "Beryl");
        }
        ctx.say_t(131, "Hello! I'm Beryl!$R;$RI'm here to give out prizes$R;to everyone who enjoys the festival!$R;$POnce you've experienced everything,$R;come back and I'll have something$R;special for you!$R;", "Beryl")
    })
}

/// Marionette Icy (11000727), Tiny Island (map 10071000): festival guide, gives three Tiny Fireworks.
pub const MARIONETTE_ICY: EventDef = event_def(11000727, "Script.M10071000.S11000727", EventKind::Npc, marionette_icy);

fn marionette_icy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if has(ctx, Hanabi1::GotHanten)? {
            return ctx.say_t(131, "The festival was wonderful, wasn't it?$R;I hope you'll come again next year!$R;", "Icy");
        }
        if has(ctx, Hanabi1::FoodEaten)? {
            ctx.say_t(131, "Did you enjoy the food?$R;$RNow it's almost time for$R;the fireworks show!$R;$PTake this festival happi coat$R;and enjoy the display!$R;", "Icy")?;
            if ctx.item_free_slot_count()? < 1 {
                return ctx.say_t(131, "Your bags are full!$R;Make some room!$R;", "Icy");
            }
            // gift: three Tiny Fireworks, guarded by GotHanten set right after them
            ctx.give_item(10048560, 3, 0, 0)?;
            set(ctx, Hanabi1::GotHanten)?;
            return ctx.say_t(131, "Here are some fireworks!$R;Use them to celebrate!$R;$RHappy festival!$R;", "Icy");
        }
        if has(ctx, Hanabi1::SecondTalkDone)? {
            return ctx.say_t(131, "Have you tried the festival food yet?$R;$RTalk to Salamandra for something tasty!$R;", "Icy");
        }
        if has(ctx, Hanabi1::WishLanternLit)? {
            ctx.say_t(131, "Oh, you talked to Teddy!$R;$RDid you see the decorations?$R;We worked really hard on them!$R;$PBy the way, have you tried$R;the festival food?$R;Salamandra is grilling something$R;over there!$R;", "Icy")?;
            return set(ctx, Hanabi1::SecondTalkDone);
        }
        if has(ctx, Hanabi1::FirstTalkDone)? {
            return ctx.say_t(131, "Have you talked to the others?$R;$RGo say hi to Teddy! He's in charge$R;of the lanterns!$R;", "Icy");
        }
        ctx.say_t(131, "Welcome to the Fireworks Festival!$R;$RI'm Icy! We've prepared a$R;wonderful night for everyone!$R;$PThere'll be food, games,$R;and of course... fireworks!$R;", "Icy")?;
        ctx.say_t(131, "First, why don't you$R;look around and meet everyone?$R;$PTalk to Teddy over there,$R;he's setting up the lanterns!$R;", "Icy")?;
        set(ctx, Hanabi1::FirstTalkDone)
    })
}

/// Marionette Innsmouth (11000728), Tiny Island (map 10071000): lights a wish lantern.
pub const MARIONETTE_INNSMOUTH: EventDef =
    event_def(11000728, "Script.M10071000.S11000728", EventKind::Npc, marionette_innsmouth);

fn marionette_innsmouth(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !has(ctx, Hanabi1::FirstTalkDone)? {
            return ctx.say_t(131, "Oh, hello there!$R;The festival is about to start!$R;$PGo talk to Icy first, she'll$R;show you around!$R;", "Innsmouth");
        }
        if has(ctx, Hanabi1::WishLanternLit)? {
            return ctx.say_t(131, "Aren't these lanterns beautiful?$R;I spent all day hanging them up!$R;", "Innsmouth");
        }
        ctx.say_t(131, "Hey there!$R;$RI'm Innsmouth! I'm in charge of$R;all the decorations tonight!$R;$PSee these lanterns?$R;Each one represents a wish!$R;", "Innsmouth")?;
        ctx.say_t(131, "Would you like to make a wish?$R;", "Innsmouth")?;
        match ctx.select("Make a wish?", "", &["I wish for strength!", "I wish for love!", "I wish for adventure!"]).await? {
            1 => ctx.say_t(131, "Strength! A fine wish!$R;May the fireworks carry it$R;to the heavens!$R;", "Innsmouth")?,
            2 => ctx.say_t(131, "Love! How romantic!$R;I'm sure it will come true!$R;", "Innsmouth")?,
            3 => ctx.say_t(131, "Adventure! You have the spirit!$R;May your journeys be exciting!$R;", "Innsmouth")?,
            _ => {}
        }
        ctx.say_t(131, "I've lit a lantern for your wish!$R;$PNow go talk to Icy again,$R;she'll tell you what's next!$R;", "Innsmouth")?;
        set(ctx, Hanabi1::WishLanternLit)
    })
}

/// Marionette Salamandra (11000730), Tiny Island (map 10071000): serves the festival food.
pub const MARIONETTE_SALAMANDRA: EventDef =
    event_def(11000730, "Script.M10071000.S11000730", EventKind::Npc, marionette_salamandra);

fn marionette_salamandra(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !has(ctx, Hanabi1::SecondTalkDone)? {
            return ctx.say_t(131, "Hey! The grill isn't ready yet!$R;$RGo talk to Icy first!$R;", "Salamandra");
        }
        if has(ctx, Hanabi1::FoodEaten)? {
            return ctx.say_t(131, "Glad you liked it!$R;Nothing beats festival food!$R;", "Salamandra");
        }
        if has(ctx, Hanabi1::FoodGiven)? {
            ctx.say_t(131, "Well? How is it?$R;$RDelicious, right? I'm a genius!$R;", "Salamandra")?;
            return set(ctx, Hanabi1::FoodEaten);
        }
        ctx.say_t(131, "Welcome to Salamandra's$R;Festival Kitchen!$R;$RTonight's special: grilled squid$R;and shaved ice!$R;", "Salamandra")?;
        ctx.say_t(131, "Want something to eat?$R;It's on the house tonight!$R;", "Salamandra")?;
        match ctx.select("What'll it be?", "", &["Grilled squid please!", "Shaved ice!", "Both!"]).await? {
            1 => ctx.say_t(131, "One grilled squid, coming up!$R;$P...Sizzle...sizzle...$R;$RHere you go! Piping hot!$R;", "Salamandra")?,
            2 => ctx.say_t(131, "Shaved ice! Great choice$R;for a summer night!$R;$P...Crunch...crunch...$R;$RHere! Strawberry flavor!$R;", "Salamandra")?,
            3 => ctx.say_t(131, "Oh, hungry are we?$R;I like your style!$R;$P...Sizzle...crunch...$R;$RHere! The full course!$R;", "Salamandra")?,
            _ => {}
        }
        ctx.say_t(131, "Eat up! The fireworks$R;will start soon!$R;", "Salamandra")?;
        set(ctx, Hanabi1::FoodGiven)
    })
}

// ---- Halloween ----------------------------------------------------------------------------------------------------

const MESSENGER: &str = "Halloween Messenger";

/// Halloween Envoy (13000007), Acropolis Downtown (map 10024000): hands out one Secret Candy.
pub const HALLOWEEN_ENVOY: EventDef =
    event_def(13000007, "Script.M10024000.S13000007", EventKind::Npc, halloween_envoy);

fn halloween_envoy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if has(ctx, Wsj::GotCandy)? {
            ctx.say_t(131, "Hee hee hee hee hee!$R;Happy……Halloween!$R;$RIt seems you've given out the candy?$R;Which child did you give it to?$R;No, I won't ask……$R;$PNow, I'll give you this candy too.$R;Hold out your hand.$R;", MESSENGER)?;
            return ctx.say_t(131, "This is your share.$R;$ROf course, you can also give it$R;to a precious person you wish to protect.$R;$PNow, thanks to you,$R;one child of the town has been saved.$R;$RIf you put that candy in your mouth too,$R;you can be safe for the time being.$R;$PHowever, never let your guard down!$R;Evil spirits are always after you.$R;$RDuring Halloween, perhaps you should$R;wear that mask……$R;$PMaybe the townspeople$R;will mistake you for$R;a real ghost!$R;$RHee hee hee hee hee!$R;", MESSENGER);
        }
        ctx.say_t(131, "Hee hee hee hee hee!$R;Halloween is the festival of the dead.$R;$RScary, isn't it? Frightening, isn't it!$R;Evil spirits come to snatch children!$R;They'll play tricks on your soul!$R;$PThere's only one way to protect yourself from evil spirits.$R;Eating the \"Secret Candy\".$R;$RHere, I'll give you one of these candies.$R;Give it to a child you fancy.$R;$PHee hee hee hee.$R;Only one candy will be given……$R;$ROnly one child can be saved……$R;", MESSENGER)?;
        // gift: one Secret Candy, guarded by GotCandy set right after it
        ctx.give_item(10001080, 1, 0, 0)?;
        set(ctx, Wsj::GotCandy)
    })
}

/// Devoted Son (13000010), Utena Lake (map 10032000): one line about his mother.
pub const DEVOTED_SON: EventDef = event_def(13000010, "Script.M10032000.S13000010", EventKind::Npc, devoted_son);

fn devoted_son(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(135, "I came to see my mother.$R;$RI'm doing well,$R;so Mom, you stay well too……$R;", "Boy Who Loves His Mother")
    })
}

/// Emily (13000009), Utena Lake (map 10032000): a praying girl, narration only.
pub const EMILY: EventDef = event_def(13000009, "Script.M10032000.S13000009", EventKind::Npc, emily);

fn emily(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_npc_t(0, 131, "She seems to be praying$R;and hasn't noticed me.$R;", " ") })
}

/// Emma (13000008), Utena Lake (map 10032000): explains the Pumpkin Stamp Rally.
pub const EMMA: EventDef = event_def(13000008, "Script.M10032000.S13000008", EventKind::Npc, emma);

fn emma(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(190, "Hello.$R;This is the place where Halloween$R;begins and ends.$R;$REvery year around this time, an$R;incredible amount of pumpkins$R;flow from the lake.$R;$PThe pumpkins reach all sorts of$R;places on the continent and$R;play pranks while people sleep.$R;$PSo, with that in mind……$R;Let's search where they pulled pranks!$R;$R\"Pumpkin Stamp Rally\" is being held!$R;Entry fee is 100 gold!$R;Wouldn't you like to try it too?$R;", "Emma")?;
        if ctx.select("Pumpkin Stamp Rally!", "", &["Not interested!", "I'll try if it's 100 gold!"]).await? == 2 {
            ctx.say_t(190, "Stamp rally members are at$R;places that look different from usual.$R;$RTalk to them and have them$R;stamp your card.$R;$PWe'll give you wonderful prizes$R;based on the number of stamps!$R;$RThere are 6 members in total,$R;so search them out!$R;", "Emma")?;
            ctx.say_npc_t(0, 131, "Got the \"Stamp Card\"!$R;", " ")?;
        }
        Ok(())
    })
}

/// Apprentice Boy (13000273), Northern Magic Academy (map 10069001): points to the pumpkin field.
pub const APPRENTICE_BOY: EventDef =
    event_def(13000273, "Script.M10069001.S13000273", EventKind::Npc, apprentice_boy);

fn apprentice_boy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "Above here is the pumpkin field.$R;$RYou can get pumpkin seeds,$R;but it might be hard$R;without a specialist?$R;", "Apprentice Boy")
    })
}

const SAKUYA_ID: u32 = 13000287;

/// Baldo (13000287), Northern Magic Academy (map 10069001): Sakuya scolds Baldo.
pub const BALDO: EventDef = event_def(13000287, "Script.M10069001.S13000287", EventKind::Npc, baldo);

fn baldo(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(SAKUYA_ID, 131, "Honestly~$R;You really are a handful.$R;", "Sakuya")?;
        ctx.say_t(153, "I'm really sorry!$R;", "Baldo")?;
        ctx.say_npc_t(SAKUYA_ID, 131, "Hmm~$R;Are you really reflecting?$R;", "Sakuya")?;
        ctx.say_t(153, "I am, I am!$R;$RDear god, dear buddha, dear Lady Sakuya$R;please have mercy!!!$R;", "Baldo")?;
        ctx.show_effect_on(SAKUYA_ID, 4506)?;
        ctx.say_npc_t(SAKUYA_ID, 131, "It can't be helped.$R;Just this once, okay!$R;$PI'll let your assignment failure$R;slide just this once,$R;but there won't be a next time!$R;", "Sakuya")?;
        ctx.say_t(153, "Yes ma'am!!!$R;$RStill, thanks to my excellent childhood friend$R;becoming a prefect,$R;I'm saved in many ways……$R;", "Baldo")?;
        ctx.show_effect_on(SAKUYA_ID, 4516)?;
        ctx.say_npc_t(SAKUYA_ID, 131, "Hm?$R;Did you say something?$R;", "Sakuya")?;
        ctx.say_t(153, "N-no$R;Nothing at all!!$R;", "Baldo")
    })
}

/// Blocking Boy (13000259), Northern Magic Academy (map 10069001): lets the PC past for one bait item.
pub const BLOCKING_BOY: EventDef = event_def(13000259, "Script.M10069001.S13000259", EventKind::Npc, blocking_boy);

fn blocking_boy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let baits = [
            (10031800, "Zombie Powder was taken away.$R;$PBlocking Boy is$R;absorbed in the Zombie Powder!!!$R;"),
            (10031909, "Bat Wings were taken away.$R;$PBlocking Boy is$R;absorbed in the Zombie Powder!!!$R;"),
            (10024009, "Poison Spider Silk was taken away.$R;$PBlocking Boy is$R;absorbed in the Zombie Powder!!!$R;"),
        ];
        for (item, taken) in baits {
            if ctx.count_item(item)? > 0 {
                ctx.say_t(131, "Found something good~!$R;", "Blocking Boy")?;
                ctx.say_npc_t(0, 131, taken, " ")?;
                ctx.take_item(item, 1)?;
                let name = pc_name(ctx)?;
                ctx.say_npc_t(0, 131, &format!("{name}$R;quietly slipped past$R;behind the Blocking Boy.$R;"), " ")?;
                ctx.warp(10069001, 110, 82)?;
                return ctx.show_effect_on(10405, 4539);
            }
        }
        ctx.say_t(131, "Ihihi, ihihi!$R;I'm the mean Blocking Boy.$R;$RI'll block your way!$R;", "Blocking Boy")
    })
}

/// Citrouille (13000281), Northern Magic Academy (map 10069001): misses the Halloween Feast dish.
pub const CITROUILLE: EventDef = event_def(13000281, "Script.M10069001.S13000281", EventKind::Npc, citrouille);

fn citrouille(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.show_effect_on(13000281, 4510)?;
        ctx.say_t(131, "……How troubling.$R;$RI prepared various things$R;for dinner with Lady Curubis,$R;$Pyet I forgot about$R;the most important dish……$R;", "Citrouille")?;
        ctx.say_t(131, "Sigh~$R;It's not as if a \"Halloween Feast\"$R;would be conveniently available$R;anywhere……$R;", "Citrouille")
    })
}

pub static EVENTS: &[EventDef] = &[
    VICE_OFFICER_MESSIA,
    MINNIE,
    MINNIE_DU_ALMA_1,
    MINNIE_DU_ALMA_2,
    MINNIE_DU_ALMA_3,
    MINNIE_DU_ALMA_4,
    TROUBLED_DUMPTY,
    MARIONETTE_BERYL,
    MARIONETTE_ICY,
    MARIONETTE_INNSMOUTH,
    MARIONETTE_SALAMANDRA,
    HALLOWEEN_ENVOY,
    DEVOTED_SON,
    EMILY,
    EMMA,
    APPRENTICE_BOY,
    BALDO,
    BLOCKING_BOY,
    CITROUILLE,
];
